# Research questions closed

The lines [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) has closed, each with its
answer, its counts and its control, and a link to the doc that now holds it —
under the same sections the queue keeps. A remainder a closed line names is
queued there as a line of its own. The file opens with the record of the rounds
that closed them: what each took, its negatives and their controls, where the
engine changed, and every premise of an earlier round it corrected.

## The rounds

The two files were one until 2026-09-30, so where a round below says *this
file* it means the queue as it then stood, closed lines and all.

The console's three commands were worked on **2026-09-30**, raised by checking Campaign 2
Mission 02 against a recording. All three closed, with the engine made to answer function 57:
`create` makes a unit the way the mission loader does and files it with its clan before the script
goes on; `bcreate` makes a building standing finished; `death` fells scenery. The negatives each
carry their control. `bcreate` runs no construction sphere, against the builder's call that passes
create bit 1 and gets one. `death` kills no unit or building, against the construction sphere's
kill, whose `0x414` takes units through the same query. And the two dropped fields are read nowhere,
against the four fields beside each that are read. **This work corrects two premises.**
[04-missions](docs/04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)
closed the start flag on 2026-09-18 as changing nothing, from a pass that found no caller of
`IBuilding` slot 13. The landscape insertion calls it twice through an answer it keeps on the stack,
and the flag keeps a building at its file height, which accounts for 12 of the 16 buildings
[03-terrain](docs/03-terrain.md) had standing off their contour's mean. The earlier entry is rewritten
where it stands. And [34-progression](docs/34-progression.md)'s table of every clan-table read
followed by a slot-4 filing was two short, the console's own. A sweep of all 17 reads finds ten, the
eight it had among them. [36-factory](docs/36-factory.md)'s *derived* "the construction is the only
robot the game adds at run time" was wrong for the same reason, and what raises its ready voice is
now read as a building's own callback. One thing ran the other way. The engine's `place_building`
gave every building a builder puts up the same logical id, `0x80000000`, since scenery's −1 topped
its count. It now counts past it.

A round of twelve was worked on **2026-09-18**, four areas of three. Seven
closed outright, four are answered as far as the shipped files allow — each
with a control showing the search that found nothing would have found
something — and one narrowed. A thirteenth, contact flag 2, closed as a side
effect. The engine changed in two places: a tracked warbot's belts now lie
along the ground under them, and seven of the formula evaluator's thirteen
operators were wrong and are fixed. Three doc corrections came out of it —
the `.fml` operator table's address, the Large builder's module socket, and
the eight `b?` prefixes, which are rounds and never were buildings — and two
premises in this file were wrong and are rewritten above: the six turrets'
gate is measured over 17 player trees, not 11, and the "five labels and the
label inside a block" is five plus one, the one being no anomaly.

A second round of twelve, the same four areas of three, was worked the same
day. **All twelve closed**, one of them because an earlier round had already
answered it and this file was never ticked. Three are negatives carrying their
controls: no module outside `Terrain.dll` reads `ForceSWFog`, not one of the
275882 shipped land faces carries either bit the ground search excludes, and
nothing reads an `.exp`'s two 1.0 floats. The engine changed in five places,
and elsewhere it was already right, which the docs now record as read rather
than assumed: a tree and a stone carry node life like any other
agent and are built at their placement scale, so a stone scaled 21 holds
billions rather than thousands; a vital node's death now takes node 0 with it;
a mine's lode and its total meet half way, so a lode of 600 yields 350; a chord
falls through to the plain row by the read rule rather than by luck; and a
walker's feet are laid along the ground by the pose its state ends in.

That last one **corrects a premise of the round before it**, and both entries
are rewritten where they stand. `CONTACT_PLACE` is not only the authored flag 2 on twelve
belt contacts: flag `0x20` makes the engine work the flag out afresh ~~each time
a machine takes a state~~ once, for every state, as the machine is attached
(corrected 2026-12-13), from the contact's own axis in the state's end pose,
and it comes out set on **2229 of the install's 2634 contacts** rather than
twelve. Every walker's feet conform to the terrain, not just the tracked
chassis' belts. Two smaller corrections came out of the round: the flag is
worked out ~~at each state, not at load~~ ([13-control](docs/13-control.md)) at the
attach over all of them, which is as good as at load (2026-12-13) — the
*ground contact's* own pass runs once a frame, as the round after this one
established — and the
derivation behind "a clan orders a bot it has no mind for" was reading `op5` as
`==` when it is `!=` ([23-economy](docs/23-economy.md)).

A third round of twelve was worked the same day, the same four areas of three.
**All twelve closed**, one of them — how the shade lights a type-1 light — leaving
a named remainder that is now a line of its own. Three carry negatives with their
controls: an effect light's attenuation triple is read by nothing, a SuperAI's
object list has no erase and no clear, and three of the four bits a round's ground
query excludes are on no shipped face. Four more queue lines went with them, all
four **stale** rather than researched — the message box, `info_system`, the hero's
death and the sound falloff were answered in the docs and never ticked here; the
first three are struck, and the fourth is rewritten to the one thing still open,
how DirectSound pans. The engine changed in a dozen places across four crates, and
the largest is not a stand-in at all: the ground contact's second sphere r₂ had
been taken as r and is the node sphere's, which differs from r on **all 148** unit
models the campaign places, so the up pass was wrong on every unit in the game.

Two premises of earlier work are corrected where they stand.
[20-resources](docs/20-resources.md) read a sound descriptor's `type` as *streamed
against sampled*: it is not, and the withdrawal came with a replacement — types 4,
5 and 7 build the same object and differ only in the flags their binding is made
with, `0`, `2` and `0x200`, of which bit 1 survives into
`IDirectSoundBuffer::Play` as `DSBPLAY_LOOPING`, so an ambient theme loops
**because** its descriptor is type 5 and a variation does not because it is type 4.
And [29-weapons](docs/29-weapons.md)'s charge level of a gun with no capacity was
said to be set by a shot; **nothing** sets it, all three writers sitting behind a
`value 1 > 0` gate, so the five such components keep their constructor's 0.

Two of this round's own claims were overturned **before they landed**, both by the
coordinator's spot-checks rather than by the agent that made them. The ambient
count was reported as 170 variations and is **171 lines binding 170 names**,
because `Single.02` writes `DAY_VARIATION1` twice and the loader keeps the later;
and chasing that duplicate through the loader is what turned up the type-5 loop
flag above, which had been published as a negative — *"type 5 does not loop"* — on
a read that had stopped one table too early. Which way that ran is worth recording:
the negative was not wrong for want of evidence but for want of a second question,
and it is the spot-check, not the research, that asked it.

One earlier reading is **refined rather than corrected**. The round before this
established that `CONTACT_PLACE` is worked out from the state's end pose, and that
stands — but it happens once per state, while the ground contact's own pass runs
once a frame, on message `0x1c`, with the frame's milliseconds for dt, and reads
each point at the frame's **interpolated** pose.

A fourth round of twelve was worked on **2026-09-19**, the same four areas of three.
**Eleven closed and one narrowed**, and five further queue lines went with them, all
five **stale** — the `0x25` push, the active-row handler, the mount vector, the
AI-set target and the AI turret's `0x400` were answered in the docs and never ticked
here. Four carry negatives with their controls: **nothing** reaches `Ngi32.dll`'s
`SetLight`, where the same sweep one slot over finds `LightEnable` four times;
**nothing** calls the controls manager's slot 11, against an enumeration at three
other slots of the same vtable that finds their callers; **nothing** sets a collision
entry's skip flag; and header flag `0x10000` has no reader, against the sweeps that
find bits 11, 12, 13 and 15. The engine changed in four places, the largest being a
pair of units sharing a push by mass squared rather than the mover taking it whole.

The round's own **largest result overturns a premise this file has carried since M1:
the sun does not stand still, it travels.** `CSun`'s takt lerps an angle from −0.1π to
1.1π across the body's lifetime and writes `(cos θ, 0, −sin θ)`, so the two constant
angles place an **arc** and the directions [10-sky](docs/10-sky.md) had documented are
its **top**; at its ends the sun is 15.5° and the moon 11.5° below the horizon. The
light record's `+0x24`, which this file said nothing wrote, is written twice a takt by
`CLightManager` slot 9 — the earlier round had mis-assigned that slot. Both entries are
rewritten where they stand.

Three more premises of earlier rounds are corrected in place. `Terrain.dll:0x1001f178`
is **not a call into the effect manager** and there is no stack mismatch: it belongs to
a different interface entirely, whose slot 3 takes exactly the arguments pushed, so the
"one argument fewer" this file asked about for two rounds was a phantom. `SetLight` is
at the render interface's `+0x94`, not slot 29 — the vtable base had been read eight
slots off, at `0x10031600` where the bytes are data rather than code pointers. And the
skip flag's setter and clearer were recorded as slots 7 and 6, counted from the wrong
vtable base; they are 4 and 3.

**Which way this round's own correction ran is worth recording.** The guns agent
published *"the vector the outer camera adds 0.75 of is the struck face's normal"*, and
fixed the engine to lift along it. The coordinator's spot-check could not follow two of
its addresses: one instruction wrote a field the chain did not name, and the plane-
equation proof stood on a record whose offsets did not match. Sent back, the agent
**repaired both links** — each was a missing base, one routine returning `this+0xd4`
and another `this+0x18`, so the two offset pairs were one record seen twice — and then
**withdrew the claim anyway**, for a reason neither it nor the coordinator had raised:
**nothing writes `+0x34`**, so the pointer whose floats make that plane equation is
itself unread, and the face's own normal is demonstrably built elsewhere in the same
block. The engine is reverted to its stand-in. That is the third round running in which
a spot-check, not the research, asked the second question — and the first in which the
answer to the coordinator's objection was *"you are right, and it does not save the
claim"*.

A fifth round of twelve was worked on **2026-09-20**, the same four areas of three.
**Ten closed, two narrowed**, and two further queue lines went with them, both **stale** —
the map and radar display and the four writers of `+0xa2` were answered in the docs and
never ticked here, and both were caught by the coordinator's own check rather than spent
on an agent. Three carry negatives with their controls: the effect view test's interval
float `0x10026a7c` has **two references in its module and both are reads**, against a
generator state three instructions away that the same sweep finds written twice; a
particle's **place jitter is `(0,0,0)` on all 923** effects, against the time jitter in the
same header non-zero on 56 of its 58; and **no shipped object answers world class 2** under
three separate sweeps, though a class computed at runtime would still escape them. The
engine changed in seven places, the largest being that **every celestial body was drawn at
43 % of its size** — camera slot 27 is pixels per radian, so a body's half-width is
`extent × 0.1625` radians and not the guessed 8° at extent 1 — and that **clan attitudes are
modelled for the first time**.

**This round corrects two premises of the fourth round, and they run in opposite
directions.** The sky's pass descriptor at `0x100a3828` was published as *read by nothing*;
it is read, from a live duplicate at `0x100a1d68` that `CShade` hands both prim buffers, and
the copy that round found is the dead one. That negative failed for a reason worth keeping:
**its control was the wrong kind of object** — `0x100a3800` is the quad's vertex format, not
a camera descriptor — and a control that is not the same kind of thing as its subject proves
nothing about it. Running the other way, the face record's `+0x34`, whose claim the fourth
round published, defended, and then **withdrew** on the ground that nothing writes it, is
**reinstated**: the landscape's constructor writes it, in the most-derived object's
coordinates rather than the interface's, which is why the sweep for it came back empty. Both
entries are rewritten where they stand, and the coordinate-space trap is now a bullet in
[09-method](docs/09-method.md)'s *Searches that do not discriminate*.

**Which way this round's corrections ran is worth recording**, because it breaks a run of
three. The last three rounds each turned on a coordinator spot-check asking the second
question; this time the **agents' own research** overturned both premises, and the
coordinator's checks confirmed rather than broke them — the pass tables re-read off a
continuous decode of `0x10040b10`, the `+0x34` writer off one decode from the constructor's
entry to its first `ret`, the attitude constant off `ai.dll:0x10001fe0`, and the generator's
cycle of **1 065 353 089** recomputed from its recurrence rather than taken. Two smaller
corrections came out of the round: [29-weapons](docs/29-weapons.md) had a round passing a
lake by its excluded world flags `0x208` when it is the excluded **class** `0x24` that
carries the water (the flags fall on 0 of the 275882 faces, the class on 3630), fixed here;
and this page's own "the 33 missions place 864 objects" mis-attributes a count — the install
has **33 maps but 29 missions**, and it is the 29 that place them.

A sixth round of twelve was worked on **2026-09-20**, four areas of three: the font, the AI
and clan brain, files and formats, and motion and controls. **Eleven closed and one is partly
answered**, and two further queue lines went with them, both **stale** and both caught by the
coordinator's check rather than spent on an agent — the retaliation messages, read out in
[31-packages](docs/31-packages.md), and `TRF1`'s directory flag, already narrowed in
[16-research](docs/16-research.md) to a near-settled negative. The whole of **milestone M5's
text** closed: four stand-in rows became one, and the engine's text was wrong in three separate
ways at once — it mapped every character through CP866 and drew `?` for the rest, it moved the pen
by the advance alone so glyphs overlapped by a pixel, and it keyed the atlas on black with alpha
blending instead of alpha-testing it and modulating.

Five results are **negatives carrying their controls**, and two of them are doubles. Nothing reads
the fire control's 0.5 and **neither fire-mode lock can ever be set** — `0x10023fd0` has no caller
anywhere, and the three hits a byte sweep does return are **image-base collisions**, every module
being based at `0x10000000`, one of them a string that genuinely lives at that address in another
DLL. Nothing reads class 3's value 0, the camera's values 3–5 or the section-5 record's int 8,
each against a control that finds the neighbouring ids' readers in the same sweep. The texture
**exporter is not identifiable**: the one writer of a `Texm` header the install contains is the
engine's own, which zeroes the two fields in question. And **nothing in the install opens
`gamefont.rlb` or `sprites.lib`**, against the control that every one of the other twenty
archives' names occurs somewhere — they are the software renderer's 2D half.

**The engine changed in four places**, the largest being the font. A hall-way vertex now gates a
unit by its size class, which measured out at 165 vertices open to any size, 7 to the building's
own and **884 to size class 2 or less, all 21 control pods among them**; an object's strength is
now priced by the read formula `(guns + 0.8) × hit points × 1e-5` rather than counted; and the
walker's path search filters shut and flyer-only links. Notably the hall-way fix **changes nothing
about the shipped game** — the engine feeds only bridges' hall ways into the search and all 37 of
their vertices are open to any size — which is itself the result that the stand-in was right *for
what the engine models*.

**Three premises are corrected.** [21-briefing](docs/21-briefing.md) had the byte the briefing
tests before running as *a saved game being loaded*; it is **mode 3, the attract-mode demo**, which
plays its mission with no briefing — and game mode 4, a long-standing *guess*, is read as **a
mission of campaign 0, the training campaign**, from five branchless instructions. An earlier
round's **recording measurement of the pen advance was miscalibrated**, having assumed a 640 × 480
frame where the recording is 1024 × 768; refitting at the right size puts every run within 0.56 px
with `advance + 1`, where the advance alone is out by up to 4 px. And [02-texm](docs/02-texm.md)
said *"no texture sets either bit"* when the measurement behind it had been taken over
`Textures.lib` alone: **all eleven font atlases set the alpha-surface bit**, and that colour key is
exactly how a glyph's background is cut out. The scope was the error, not the count — a failure
mode worth naming beside the "control of the wrong kind" the round before.

Two smaller corrections: the toolkit claimed a hall-way link's eight tail words are `0xFFFFFFFF`
throughout the shipped data, and **62 of the 1096 links** carry one that is not; and the 65
textures whose payload exceeds their mip pyramid are **not truncated tails**, the leftover being
the `Page` chunk to the byte. **Which way this round's corrections ran**: all four agents found
their own, and the coordinator's spot-checks confirmed rather than broke them — the strength
constants, the 1251→866 table round-tripped through Python's own codecs, the font metrics over
every archived font, the mip box filter over all 81 marked textures, the hall-way counts, and the
mode-4 arithmetic all re-derived independently. One agent reported an error of its own unprompted:
its first sweep missed a `dCurrentProblem` setter by skipping `ebp` operands, and the doc records
that rather than quietly fixing it. Finally, **the merged tree failed `ruff` where all four
branches had passed on their own** — two lint errors that exist only in combination — which is
what verifying the merge is for.

One methodological note, since it has now cost two agents a wrong address: **a
disassembly started at a guessed boundary decodes garbage**, and garbage that looks
like plausible instructions. Both slips this round came from listings that did not
start at a function entry; both dissolved on a continuous decode. The controls agent,
warned mid-round, re-decoded all 78 addresses in its write-ups and found one of its own
bookkeeping errors.

A seventh round, on **2026-09-21**, was an **audit rather than a batch**: the whole of the
**Mission 02** section, 27 open lines in four areas — the factory screen, the designer,
boarding and the medusas, and walking into the Large Factory — each checked first for an
answer already on record before anything was researched. **Two were stale outright**: the
capture and the factory screen on one frame, read in [27-ownership](docs/27-ownership.md)
the day before the line was queued, and what commander pages 1–4 and 6–8 show, which
[41-commander](docs/41-commander.md) had. **Seven more were stale in part** — `regener`,
the recent projects' count, the medusas' attack circle, the ray walker's batch word, what
joins a hall way's groups, the bot's escape before 236 s and a detached hero's collision
manager. With research on top, **nineteen closed and eight narrowed or are partly
answered**, and Mission 04's *which unit holds no mind* closed with them: every placed
robot takes a mind as it is made and a unit the hero's Enter takes holds none, so it is
the HQ.

Five results are **negatives carrying their controls**. The pause byte `+0xe8` has two
writers and neither is on the factory screen's or the designer's path, against the scan
finding the setter's own store; `Movement_FlyHeight`'s only reader is **called by
nothing**, against all 7 calls of the ground routine beside it; batch flag `0x200` is on
**none of the 15153** batches where 8 is on 633; **no module** sets `SPECULARENABLE`,
against state 28 at 15 sites; and no receiver of `0x3f1` or `0x3f2` is found, against the
four senders. **The engine changed in some twenty places**, most of them where an earlier
stand-in had been chosen to match a recording: boarding reads the turret's body, node 1,
not its 1-hit-point socket; the hero leaves a bot facing the read (F.x, −F.y) rather than
the bot; the medusas graze their pasture; a building's screen draws the ARROW cursor and
its production bar; the designer prints `%6.1f` and its real `Epower`, keeps a row per
tab and lights its previews in the model's own frame; doors, portals and passable faces
are found by the batch word and a door is reached by its capsule; a walker's route drops
flyer-only links; and a door's sound plays at its node's origin, as the game plays it —
30.8 m from the factories' side doors, and so all but inaudible there.

**This round corrects six premises, and most of the corrections came from the triage, not
the research.** The largest is this file's own: the README's *Read since* table held **61
stand-ins**, M6 to M15, appended to the wrong table since 2026-09-14, and the rule above
kept most of them out of the queue — 19 of a sample of 24 have no line here. They are
refiled (`78e745f`), and one row among them was stale, `fDifficulty`'s, which `72c72aa`
had replaced without removing. [27-ownership](docs/27-ownership.md) had a captured unit
taking a mind "the way any placed or captured bot takes one"; it takes none.
[16-research](docs/16-research.md) had the robot `Type`s' roles shuffled and
[22-settings](docs/22-settings.md) called `ROBOT_TRANSPORT` the hero, both corrected
against `varset.var` — the second is why that unit's default order is 6,
`ORDER_ROBOT_TRANSPORT`. The designer's *"driven unit's property flag `0x8`"*, in this
file and in [37-designer](docs/37-designer.md), is the game camera's flag word, and its
bit 8 pauses nothing: it draws no world behind the designer. And two lines stood on
recordings that **did not discriminate**: the hero's leaving heading, whose recorded exit
is from the one place where facing the bot and the read agree, and the Large Factory's
front door, where the engine's west-door way was right for a walker but its search had
ignored the gates that make it so. The medusas' *not modelled* is now *modelled, and
stuck*: the walk asks 13 m/s of a hover whose moving states stop at 10.

**Which way this round's checks ran**: the coordinator's spot-checks confirmed rather than
broke — the uncalled reader re-swept for a pointer in every shipped DLL, the facing's
elements 1, 5 and 9 and the unchanged sixteen-word copy re-decoded, the 633 of 15153
recounted by material, `"%6.1f"`'s one reference and the `+0x30` store re-read. What the
coordinator found instead came from checking the queue itself against the README and the
docs, which is where the stale table was. And again **the merged tree failed `ruff`**: two
long lines came from the one branch whose checks left the linter out, and an unused
variable had stood on `main` since `619e948`, before the round began.

An eighth round, on **2026-09-22**, took **the nine lines the audit left open in Mission 02**,
in four areas — flyers and the ground, the designer, who sends and who receives, and how
`Terrain.dll` lays a building down and draws it. **Seven closed and two narrowed**, and four
new lines hold what the answers left. It began with a bug the user met in play: the warbot
the Large Factory built escaped onto the factory's roof and would not answer Follow me,
because the walk planner took a unit on the roof for one inside and sent it every second to
a hall-way vertex 32 m below (`0715e11`, pinned by a test in the user's own words). The
round then found why it was on the roof at all: the engine's flyer heights were a stand-in,
and the read ones climb it clear. Three of the four agents stalled on the stream watchdog
mid-change and were resumed from their worktrees with nothing lost.

Five results are **negatives carrying their controls**: no unit in play loses a part from
its list — five senders of the removal, all the designer's, against the 7 part loads and 21
sends of 6/7 the same sweep finds; no file in the install names a `diff_*` profile, against
`prof_war` and `chas_fly` found by the same byte search; nothing opens the `fr_` and `a_`
designers, against the holder's constructor found once; the camera flag's bit 1 has one
reader, against the other bits' tests; and flags `0x8000` are on 0 of 275,882 landscape
faces, against `0x2000` on 6,102. **The engine changed in eleven places, every one where it
had been wrong**: a boarded hero is reported to the routes from the bot less its node
sphere in y, and put out once the bot's turret body is gone; the designer's preview turns
clockwise about its own centre, the designer takes no input once the mission is decided,
and save and load are built — saving to the player's own folder, never the install, at the
user's asking (`03e9eb3`, and `parkan_formats::userdir` for all such files, `6f57c55`); the
basement is the read constrained Delaunay triangulation; portal quads fade by distance, and
the recording's green signs to the pod now show; a flyer's walk points stand 15 over the
ground and 100 over a building's top; the Wizard steers by its read heading curve; the
slope brake passes over a building's floors, so the hero climbs Mission 04's chamber; and
the repair thresholds are the compiled 0.5 and 1.

**This round corrects five premises.** [39-boarding](docs/39-boarding.md) had a boarded
hero *not ticked* and its position *frozen*; the game frame writes the bot's matrix into it
every frame and its behaviour reports on. [24-motion](docs/24-motion.md) had `PortalNearDist`
and `PortalFarDist` *read by nothing*; they are settings entries the portal fade reads. The
engine's M14 repair row stood on *which difficulty profile a unit holds*, with
`diff_strong`'s 0.8 and 0.9; no unit holds one. [37-designer](docs/37-designer.md) had the
load list skip names *beginning* with the designer's own prefixes; the test is `strstr`. And
the M11 line's own framing — a flyer *pushed onto the roof* by the floors — was the old
height stand-in's doing as much as the floors'. The coordinator added one carry-over the
agents did not: the unit record's `+0x94`, open since M5 in
[25-sensors](docs/25-sensors.md), had been read in docs/39 all along.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the
component test's sense and the matrix's element 7 less `+0x94`, the designer's state-4
gate, the portal settings' writes and reads, the 15 and the 100 in `Behavior.dll`, the
brake gate's class bit and the batch record's first dword. The merged tree passed every
check at once, `ruff` included: 387 tests, 981 of 981 checks, and 139 install tests.

A ninth round, on **2026-09-22**, took **twelve of Mission 03's thirty open lines**, all
[M12] stand-ins or the recording's, in four areas — the construction sphere and the site
test, command mode and the commander, the pick and what the cockpit marks and names, and
the economy. **All twelve closed**; six new lines hold what the answers left, among them a
consequence of the site test's own fix: Mission 04 has no Small Research Center site at all,
which no play depends on because the mission captures its centre — **corrected by the
eleventh round**: the 20 m grid was too coarse, and a 5 m grid at 64 turns finds twelve. A
thirteenth line, the bunker roof's `PLACE`, narrowed on the pick's read — *inferred* to be
the ray passing outside 0.7 of the bunker's radius, which **the eleventh round overturned**:
the ray passed well inside it, and the eye stood inside the bunker's sphere.

Four results are **negatives carrying their controls**: nothing in `Control.dll` calls an
effect's slot `0x1c`, against 22 calls at 13 slots the same sweep finds through the
controller's manager; no placed object carries logical id 0, which is what lets the takt's
sweep free a reservation, against 401 carrying −1; property `0x208` is none of the 15
names the 864 objects carry, so it is a word, not data; and on Mission 03 the site test's
path refuses no storage site the exit test does not, against the posing putting Tut_2's
exit 67 where docs/24 has it. **The engine was wrong on all twelve and changed on all
twelve**: the pick, the markers and the building names; the site test, the sphere's codes,
frame and kill, and its effects' time; Esc's order, telepresence's levels and the Upgrade
row; a build's mind, a building's batteries and the timers' random sources, and the ore a
place moves by itself.

**This round corrects six premises.** [42-selection](docs/42-selection.md) and the engine
had the pick's shares the wrong way round — it is a *building* taken at 0.7 of its radius
and a unit at all of it — and the nearest centre is nearest the eye, not along the ray. The
engine held a factory build's mind for the whole build; it lasts until the clan's next takt,
which is the recording's return to 4 at 221.5 s. [23-economy](docs/23-economy.md)'s
building batteries, the root's 19.5 to 20 held and 50 to 52 a second, are on 53 of 76
assemblies the fitted `i_pws_f_*` parts' 16 to 32 and 1,000 to 2,000 — resting on an
*inferred* step, which the engine now marks and a new line holds. The engine named buildings
by the size letter of their path, wrong on 31 of 167. [31-packages](docs/31-packages.md)
had Esc leave the wingman menu open; it closes it (`0x10070f81`, 740), and the handler six
docs called the *character* handler takes key-downs. And [13-control](docs/13-control.md)'s
action 21 killed *every unit*; it takes classes 2, 4 and 10, trees and stones among them,
and spares the invulnerable. One derivation was **confirmed rather than corrected**: the
Upgrade row's demand that the next level be researched whole, derived from the recording, is
now read.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the pick's
0.7 and 1.0 on classes 3 and 4, the kill mask's `1 << k` table, the Upgrade row's five
refused Types and `BUILDING_MAINTELEPORT`, `Behavior.dll`'s `rand()` constants and the Esc
case's 740. One labelling gap was the coordinator's to close: the economy branch dropped the
batteries stand-in with the root-only one while its basis is inferred, and it is restored in
`47bd99e` with the cross-doc corrections. Three branches conflicted only in the engine's
stand-in table, each resolved by keeping the newer row. The merged tree passed every check:
387 tests, 986 of 986 checks, 490 engine tests and 148 install tests, `ruff` after one
renamed loop variable.

A tenth round, on **2026-09-28**, took **twelve more of Mission 03's lines**, seven of them
[M12] stand-ins and an eighth the engine's own, in four areas — the pick, the construction
sphere and the site, a building's parts and guns, and command mode's panel. **All twelve
closed**, and two lines went with them, both **stale**: what an unfinished building shows
before the dome (`85c6f00`) and the held `,` or `.` (`de98f00`), each answered on
2026-09-22 after the ninth round's write-up and never ticked. A third batch line was stale in
the same way: [29-weapons](docs/29-weapons.md#how-the-ai-fires--read) had read a building's
fight-module bar on 2026-09-19, and only the engine's stand-in and this file still asked it.
Six new lines hold what the answers left.

Two results are **negatives carrying their controls**: the attack-target mode and Capture
building are never opened — no 2 among the ten stores to a pending kind, and no command 4 or
5 among the HQ table's 22 rows, against the executor's own stores of 1, 5, 4 and 3; and no
object of the shipped game answers class 2 — none of the 864 placed objects is a `WPNS`
agent and the five `WPNS` records name `weapon.rlb` members that are not there, against the
same byte search finding the `BULL` record `bld_l_01`. **The engine was wrong on eight and
changed on eight**: the cursor's ray, the hero's pick and Guard's radius; the sphere's
timing, its hiding and showing of the building, and its kill; a slow unit's fire bar; the
auto-driver level, the panel's icons and the commander's map. It was **right on four** — a
building's parts, the `+0xe4` rule, when a built mine is counted, and a fixed seed as a fair
model of one no two runs share — and those stand-ins became notes.

**This round corrects seven premises.** The queue's own fire-bar line had the Small Bunker's
flamers never firing at a hovering flyer; the flame's frame flag 8 scores 1 before the
height term (there is none, as the thirty-fourth round found: it is the target's speed across the line), and the bunker does fire at one — in the engine too since before this round, so
the line described an M12 engine that had moved on. The ninth round's "65 other callers" of
`Behavior.dll`'s `rand()` are **111 sites in 41 functions**. The ninth round's sphere entry,
and the engine, called actions 1 and 2 properties `0x200` and `0x201`; they hide and show
the building's node tree, which is also what keeps an unfinished building out of the draw.
[30-turrets](docs/30-turrets.md#what-the-outer-cameras-line-meets--read)'s two-round
negative on class 2 was **the wrong kind of search**: the class is stored from a tag, which
neither a comparison sweep nor a return-stub sweep can see, and
[09-method](docs/09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them) now
says so. [42-selection](docs/42-selection.md) called the game's `+0xe5` a pause; it is the
auto-demo byte, mode 3, written beside `+0xe4`'s mode 2 (`0x1005c75a`), and docs/42 and the
engine had the cursor's ray stop on units. [11-effects](docs/11-effects.md) wrote an
effect's view-test mask `0x40a` in three places while listing the four classes it ORs; the
entries give `0x41a`. And [31-packages](docs/31-packages.md) said the Route row does not
chain waypoints and nothing fills a unit's point list, stale since docs/42 read the Route
pick on 2026-09-15. Two were **confirmed rather than corrected**: the ninth round's
*inferred* attach of a building's parts is read, and docs/34's *derived* network game is
read.

**Which way this round's checks ran**: the coordinator's spot-checks confirmed the pick's
`[0xa, 0 × 7]` and its slot-7 call, `ngiGetClocks` behind ordinal 52 and `Control.dll`'s
thunk to it, the icon tints' two jump tables and the `+0x30` store from property `0x201`,
the `WPNS` → 2 store beside `BULL` → 9, and `+0xe4` as mode == 2. **One ran the other way**:
the selection branch reported docs/11's `0x40a` as proof that an effect's ray passes units,
reading the hex rather than its entries; `Effect.dll:0x10007f14`–`0x10007f47` ORs to
`0x41a`, which admits them, so the correction went to the hex (`0c04b53`), not the prose.
One branch conflicted, in the engine's stand-in table alone, resolved by keeping its new row
and dropping the two rows answered. The merged tree passed every check: 387 tests, 999 of 999
checks, 498 engine tests and 190 install tests, `ruff` after three wrapped lines.

An eleventh round, on **2026-09-29**, took **the rest of Mission 03's lines**, seventeen,
in four areas of four — command mode and telepresence, the commander's panel and the Build
row's site, selection, and Mission 03's patrol, hints and doors. One was **stale**: the
designer's save field and load list, read and built on 2026-09-22 (`6bed1b9`, `03e9eb3`)
and never ticked. **Fifteen closed and one narrowed** — the joined byte, network play
only, where nothing but the network rule reads the byte and what is left is why the game
spares a joined clan. Five new lines hold what the answers left: the game menu's save page
and shell, a *Tiny Tower*'s −1 battery, what still reaches a building going up, the HQ
camera's ride under a patrol, and a debug key.

Four results are **negatives carrying their controls**: no double click reaches the game —
its one window class lacks `CS_DBLCLKS` and every dispatcher sends `0x203` and `0x206` to
its default, against the same dispatchers routing `0x201`, `0x202`, `0x204` and `0x205`;
nothing but the network rule reads the joined byte, against the sweeps finding its writer
and that reader; a building's sphere reads no node flag, against the sweep finding the
draw's two tests; and nothing on the way into a bunker's command view sends the bunker the
Wizard's pair, against the four entries into a tower's *Manual* that do. The hero never
stood in routes 4 or 5, measured off the radar's two still marks, which agree within 6 m.
**The engine changed on nine lines**: the command-mode pick's sphere; a lone go's patrol;
the Guard pick a band leaves open; a flying follower's height, beside a patrol's that was
right; the map's line; the *Tiny Tower* icons and a clan's unit count; the view after the
hero dies, and the press and the edge turns under a band; a level-0 hit; and the game menu
and tooltips, now built. It was **right on six** — the route reports, the shot door,
property `0x200`, the site test, what a hidden building is left out of, and a bunker's
guns — and in part on three more: the patrol's height, the band and double clicks, and the
Guard's place. The go task's 30 m across the ground, a stand-in no branch owned, is now
read.

**This round corrects seven premises.** The ninth round *inferred* that the bunker's roof
showed `PLACE` because the ray passed outside 0.7 of its radius; it passed 11.6 from the
centre, well inside, and **the eye stood inside the bunker's sphere** — which the engine
had as the box over its node spheres, 87.23 against the agent's own 52.58. The ninth
round's Mission 04 had **no** Small Research Center site; it has **twelve**, on a grid the
first count was too coarse to meet. The tenth round *derived* that a Guard pick could
inherit another pick's points; the executor's tail **empties the list** before every
pick. This file's patrol line still carried the chassis's authored speed, which
[31-packages](docs/31-packages.md) had already replaced, and docs/34 with it; the 85 s is
84. [24-motion](docs/24-motion.md) put the hero at the bunker ramp's top at 164.0 s,
where it stood at the exit, and said the recording could not tell the shot from the
approach; it can, and the hero shot both doors open before reaching them.
[13-control](docs/13-control.md) gave argument 1 to six of the mode handlers' sends
where four carry it, and its table of 21 sites listed 14. And this file had a building
going up kept "out of everything"; the pick still takes it, as kind 2, in the engine and
the game alike. One was **confirmed rather than corrected**: docs/40's *guess* that the
pair a bunker is sent as it is left hands its guns to the AI — they were never taken from
it, and the pair says so again.

**Which way this round's checks ran**: the coordinator's spot-checks confirmed the lone
go's `PATROL` of `0x96` at `0x1002b8a8`, property `0x200`'s `+4` at `0x1002bc1f`, the
capacity loop's early answer at `0x1002b519`, the install's `FORCE_SOFTWARE_CURSOR=1` and
the setter's 7 and 8, and the go task's length helper as the root of x² + y² alone, which
closed a stand-in no branch owned. **One ran further than the branch**: the command-mode
branch's correction to docs/13 was right, and the coordinator's byte scan found the table
three sites short of its own 21 besides. One branch conflicted, in the engine's stand-in
table alone, resolved by keeping both sides' rows. The merged tree passed every check: 387
tests, 1015 of 1015 checks, 509 engine tests and 201 install tests, `ruff` clean.

A twelfth round, on **2026-10-01**, was not picked from the queue: it took **what setting C03
M02 against its two recordings had left**, a list of some thirty lines, and its runs raised
five more questions than it began with. Eleven branches: the blast and its firer, the quick
save, the effect lights, the type-9 dome, the weather and the insignia from the list; and, out
of the day's own runs on the easy level, the collision's sphere, the AI's design store, the
camera's mode 2, the haze with the ground and the clouds, and the AI's clear line. **Seven
queue lines closed** — who writes the material track, how the weather is drawn, the Small
Bunker's walker, the sprite draw's eye, a blast and its firer, the quick save, the game menu's
save page — **four narrowed** — the low ceiling, the Light Tower's death, a node hidden by
action 1, the hero's panel in the pod room — and **eight were raised and closed the same day**:
a light's jitter, an object under an effect's light, the dome's pole and a sprite's mode, a
single-point frame's axes, the design pick's candidates, the clear line, mode 2's colour, and
the haze. Sixteen new lines hold what the answers left.

Five results are **negatives carrying their controls**: no batch word carries `0x800` and no
call maps the archive writable, against 633 batches with 8 and 2953 with `0x100`; a blast asks
no line and no occlusion, against the same enumeration finding the world's segment query once,
at the gun's sight ray; nothing excludes a pair inside a building, the dispatcher's one
exclusion being a round against its firer; a quick save does not pause, against the sweep
finding both of `World3D`'s pause exports; and the clear line asks no round flag and no target
class. **The engine changed on every branch but the quick save's read**, and that one it took
as a stand-in: the play kept in memory. The largest change is the frame itself, which now
holds stored values, floors a lit vertex at the scene colour and fogs on the squared distance,
so every mission looks different from the day before.

**This round corrects twenty premises.** [07-objects](docs/07-objects.md) had *no caller of
slot 16*; there are three, found by searching from the `QueryInterface` request rather than
from a stored pointer. [11-effects](docs/11-effects.md) had kinds 6 and 7 *lighting nothing*,
the attenuation triple *dead data*, `UseDXLighting`'s default as 2, where 2 is its descriptor's
type word and the default is 0, and a sprite's `+0xc` *never written*, where it is the mode.
[15-behaviour](docs/15-behaviour.md) had `SELECT_SMALLEST` as the last of the ranking, the
byte at `+0x104` as "set" with no word on what sets it, and "the divide never happens" in
property 54. [24-motion](docs/24-motion.md) had the pair pushing out the agent sphere, and a
default request read as zeros from bytes a static initialiser writes. [26-damage](docs/26-damage.md)
had a hit on one's own side dropped in the hit queue; no clan is asked anywhere.
[29-weapons](docs/29-weapons.md) had the gate and the seeker asking the object's node sphere.
[10-sky](docs/10-sky.md) had the world's view as mode 1 and the cap's `+0x3c` stream as the
clouds' colours. [03-terrain](docs/03-terrain.md) had the UV unit as 256 and the second
material's mix the wrong way round. [36-factory](docs/36-factory.md) had `SetTarget` as the
construct task's start. And the first pass's own feedback had the mine's violet as *not the
effect lights*, the load after the loss as the panel's L, and the enemy at the bunker before
the warning as a script's raid, where it is a chase.

**The round corrected itself twice, and which way those ran is worth recording.** The weather
branch read the Direct3D light builder and took an effect's light for a device light; the
lights branch had read the setting that keeps that builder from ever running, and the weather
branch withdrew the claim after checking the address itself. Then the lights branch's own
sentence, a lit vertex as *scene colour plus ambient plus the lights' sum*, was corrected by the
mode-2 branch, which read the routine it cites and found a maximum where the sentence has a sum
— and it was a recording that settled it, a patch of the hero's figure whose green is the
node's own 127 where a sum would give 167. One branch's fix also **broke a matched behaviour**:
with the pair's sphere right, other units moved a few metres and the raider's first missile
left from 106 m, not the recording's 345 to 292; the earlier 363 m had been one lucky moment
on a wrong line, and the clear line was read because of it.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the firer's
compare at `Control.dll:0x1000ed4e`, the quick load's `push 4`, the 7.5 at `0x1001df99`, the
size-2 compare in the smallest pick at `ai.dll:0x10010b82`, the line's 0.7 at
`Behavior.dll:0x10059968`, `addps` then `maxps` at `Ngi32.dll:0x1001d980`, and the UV unit's
initialiser dividing by 1024 at `Terrain.dll:0x10035079`, whose static reads 0 in the file.
The coordinator's own work was the runs: `--level`, `--log` and `--tap`, the target panel's
names read off both recordings, which is what showed the enemy building only wheeled and
tracked warbots, and the count of quick loads, which accounts for the 50 s by which one
recording's raid trails the other's. Two branches conflicted, one in `verify.py`'s registry
and one in a test written against a signature another branch changed; three agents stalled on
a stream timeout and were resumed where they stood; and a worktree made late in a session
starts at the session's first commit, which three briefs got wrong. The merged tree passed
every check: 390 tests, 1050 of 1050 checks, 588 engine tests and 237 install tests, 207 of
them `parkan-world`'s, the golden dumps 511 of 511, `ruff` after one wrapped line.

A thirteenth round, on **2026-10-03**, took **two sections whole**: every line of *Sky and
rendering* and of *Effects and sound*, fifteen, in five branches of three — the sky's frame,
objects, light and colour, particles, and draw order with the sound and a unit's manager.
[10-sky](docs/10-sky.md) and [11-effects](docs/11-effects.md) hold eleven of the fifteen, so a
branch owned sections of a doc and not the doc, and the lists at their ends merged without a
conflict; what conflicted was code. **Fourteen closed and one was narrowed** — C03 M01's lava.
Two of the fourteen were **stale as asked**: what lies below the dome's rim and which views
carry mode 1 had been answered by the twelfth round's weather branch, and the colour filter's
slot 5 on 2026-09-22; each had left a stand-in behind — the quad never drawn, the infrared a
switch only its lamp read — and the round took those in their place. Eighteen new lines hold
what the answers left.

Seven results are **negatives carrying their controls**. The colour buffer is never cleared,
against a sweep that finds the device's one `Clear` among `Ngi32.dll`'s three calls through
`+0x28`. Nothing but the push-out hands a face query triangle flag 2 or 16, against an
enumeration of 31 filters that lists the round's inline one and the collision pair's three.
No speaker configuration, cone or buffer mode is ever set, against the same tally finding
`SetCooperativeLevel` and `CreateSoundBuffer`. Nothing but a unit's own mesh draws its effect
manager, one site of 57, against the listener's one setter call. `Effect.dll` flags no light
against a highlight, against 91 calls through the manager's other two slots. Nobody but
`CCamera` gives a camera its type, one call of 38, against slot 24's 8 of 65. And **nothing
slows an ambient stream**: every manager is handed the one game clock on every pass, and the
recording measured again agrees, by a measure that tells the engine's two paces apart by
their factor of two. An eighth is a negative by measure alone: no point light reaches the
clouds, the largest range 300 against a cap 4580 up.

**The engine changed on every branch.** The see-through batches draw far to near, each an
item of its own; a sound pans in the listener's level plane and a loop past its far distance
is paused; an effect sprite fogs on the squared distance; the sun's second light leaves no
highlight and an effect's light does, and every vertex colour reaches the device as a byte;
the camera's infrared is drawn; the rain and the snow are not drawn in a room, and a
lightning strike lands on a lake's bed; a stream's first particle leaves an interval late, a
burst's groups leave one after another and fall, and an instance's level thins its particles;
the half pace of the twelfth round is gone; and a camouflaged hero wears the ground. Two
things read are **not** in the engine and are tabled: the camera's own unit's sprites in a
layer under the cockpit, and the `0x800` effects of an owner nobody sees.

**This round corrects twenty-one premises.** [10-sky](docs/10-sky.md) had the sky's quad
painting the scene colour, derived from a material block an unlit item never takes; the
weather falling indoors; the infrared's `0xff00ff00` as a colour mask, where it is the sky's
white through the filter; a camera's *mode* with no caller for its setter, where it is a type
made of the camera's name and set at one site; and C03 M02's lavender face as the Outpost's,
where the building is Enemy 1's Medium Mine. [03-terrain](docs/03-terrain.md) had `CShade
+0xbcc` as always 0 for want of a setter, missed for being read in the wrong coordinates, and
an accessor *no call reaches* that is `CShade`'s slot 3. [11-effects](docs/11-effects.md) had
the masts' yellow as the small lamps'; a sound's +80 as its buffer's mode, the listener's
setter without a caller and a loop past its far distance playing on; the manager's draw
reached through interface `0x204`, an offset taken in the object's coordinates, and *nothing
anywhere* passing the pass 0; every instance updating once in 100 ms, which is an unseen
effect's pace, and with it every jittered light stepping ten times a second; the settings'
detail number as *never read*, a confusion of a stream's two per-particle arrays; and a
burst's phase dividing by +32 after its life. [07-objects](docs/07-objects.md) had the
visitor testing a triangle against its filter's `+4` and `+8`, which are the node's masks, and
a palm's leaves as ordinary items that write depth — and the engine's M14 answer to the
feedback's leaf layering went with it. This queue had *no recording looked at shows
camouflage on*, where the lamp is lit on 279 of 299 cockpit samples of the first training
mission. And the twelfth round's own stand-in, the half pace, rested on one measure of the
volcano in a view where the flame's slower puffs share the strip.

**Which way this round's corrections ran is worth recording.** One branch **departed from
its brief**: told to leave the half pace reworded if no slowing mechanism was read, the
particles branch found none, measured the recording again and removed it, in a commit of its
own so that it could be taken back alone. The coordinator kept it, on a control the branch
had not run: one measure — how long a billow takes to cross the plume as far as it is seen —
on the recording and on the engine at both paces, 1.40 s against 1.41 s and 3.06 s. Two
branches **contradicted each other across a section boundary**: the particles' read of the
update gate made the light's page wrong about how fast a lamp flickers, each left the other's
section alone as briefed, and the coordinator re-read the gate, corrected the page and marked
the engine's hold a stand-in. One branch **corrected itself**: the objects' first commit had
five stores into a clan's sign as all of them, and its fourth found three more, reached by the
record's own address. One branch **took back an earlier fix**: with the palm's batches read
as see-through, its leaves stop writing depth, where `ff28d5c` had made them write it to
answer the feedback; the coordinator rendered both and the nearer leaves still lie over the
farther. And two branches **reached one address independently**, the sky's and the light's at
`Terrain.dll:0x10085365`, each from its own question.

**Which way this round's checks ran**: every coordinator spot-check confirmed — slot 5's 0.33
and 7.0 at `Terrain.dll:0x1009b360` and `0x1009b35c`; the quad's gate at `0x1007a325`; the
device's `Clear` pushing 2 at `Ngi32.dll:0x10007d2d`; the fog colour stored at `0x10079b3f`
after render state `0x22`; the weather's gate on `0x200` at `0x10084796`; the sorted layer's
binary search at `0x1003e0fa` and the mesh draw's `0x100` at `0x10045583`; a water batch's
layer, 12 or 1, at `0x1004452f`; the second light's slot-18 call at `0x1007d03b`, its `or
ecx, 2` at `0x10080aea` and the shade's test of it at `0x1004ed9a`; the level's eight
thresholds at `0x1009b2bc`–`0x1009b2d8`; the stream's unset stamp at `Effect.dll:0x10011668`
and the instance's gate, 50 and 100, at `0x10008185` and `0x100081b1`; the building walk's
clan test at `iron3d.dll:0x1007db61`; and the batch's swapped material at
`AniMesh.dll:0x10013595`. The coordinator's own work was the frames: the palm before and
after, 1274 of 786,432 pixels apart in a crown's close-up; the briefing's pairs at 54 s and
61.8 s, the mine's slope red and the masts' south side orange in both; the recording's
infrared beside the engine's, green with the radar's dots their own colours; the camouflaged
hero in both; and the plume. The light's and the sky's branches conflicted in two shaders —
the highlights against the infrared — and in the stand-in table, resolved by keeping both;
after that rebase one of the sky's tests failed by 0.0012, the light's branch having begun to
round a cloud's colour to a byte, and took a tolerance of half a byte. The row the infrared
and the camouflage share was merged by hand by the branch that landed second. The merged tree
passed every check: 394 tests, 1066 of 1066 checks, 614 engine tests and 242 install
tests, `ruff` clean.

A fourteenth round, on **2026-10-10**, took twelve lines in four branches of three, each
owning whole docs: the sky's light, a building's rooms and the camera
([10-sky](docs/10-sky.md), [03-terrain](docs/03-terrain.md)); a building's moving parts and
what a mover meets on it ([24-motion](docs/24-motion.md), [28-chassis](docs/28-chassis.md),
[26-damage](docs/26-damage.md), [13-control](docs/13-control.md)); the AI clan's planner
([15-behaviour](docs/15-behaviour.md), [23-economy](docs/23-economy.md),
[16-research](docs/16-research.md), [36-factory](docs/36-factory.md)); and a unit record's
bound with the lights of a unit shown on its own ([25-sensors](docs/25-sensors.md),
[30-turrets](docs/30-turrets.md), [35-hud](docs/35-hud.md), [37-designer](docs/37-designer.md),
[40-command-mode](docs/40-command-mode.md)). Seven of the twelve stood behind a stand-in in
the engine. **Eleven closed and one was narrowed** — why Enemy 1's first builds on C03 M02
are medium tracked — and four further lines went with them, none of them asked: who calls
`CCamera`'s slot 14, which light manager a gather passes over, Mission 04's own copy of the
record's `+0x98`, and the sphere behind `IBuilding` slot 15. One was **half stale as asked**:
[37-designer](docs/37-designer.md) had held camera flag 8's writer while
[10-sky](docs/10-sky.md) queued it. Nine new lines hold what the answers left.

Five results are **negatives carrying their controls**. No scaled object carries its scale in
the frame it is lit in — 216 of 864 placements are scaled and none in a matrix — and of 34049
pose keys one alone gives a matrix that is no rotation, against the same formula on a
quaternion of squared length 4. One call of the install's 375 through `+0x34` hands the
camera's flag setter a constant carrying 8, against the same sweep for `0x200` finding its
one known writer among eight. One routine reads a problem's action list, of twelve sites that
name its `+0x34`, against ten adds of the group list's `+0x4c`. Nothing lowers a tower's
mast: a 29 is pushed three times across the 21 modules and two go to a find-by-class, against
the same search for 25 and 15 finding their neighbours, and the setter's stowing arm has no
caller. And nothing drops a face flagged `0x20` for a mover — batch word, node words and
loader each ruled out — which the bridge turns out not to need. A sixth is a negative by
measure: a room's line could run along any axis, the two readings agreeing on all 22125
points in 177 rooms, against 201 points parting once each room loses its most level face.

**The engine changed on every branch.** A clan's problem ends where the game ends it — an
action come true, its units gone, a critical one lost — and lets its units go with order 9; a
heavier want takes a standing problem over, weight and third parameter; the `_Start` pass
stops at the first handler that will not start. One figure, the cylinder in the box of all a
unit's parts, serves the outer camera, an HQ's command camera and the right button's ray,
and the pick's margin went in with it. Every shown unit takes two pairs of view lights, the
one-part dummy too, and a preview's two lights stand still in the view while its model
turns. A mover standing on a building is paired with that building alone; a control pod
waits with its canopy up; a building's bubble is its construction sphere, 46.7 on a Small
Tower where its agent's sphere is 37.8; and a tower's mast is switched by its class. A wheel of the
Medium chassis no longer flips half a turn at one frame of its roll. Nine stand-in rows are
gone, 157 to 148, and three are reworded to the smaller thing left: the one stretched key, a
pod's canopy against a unit too tall for it, and what a building makes of order 9.

**This round corrects sixteen premises.** This queue had a scaled item taking *s* times the
light, where the scale is kept beside the frame's rotation; the room test's `+0x150` as a
direction with an unread writer, where it is the mesh's scale; nothing but a handler ending
a problem left `ST_SOLVING`, where the drain's step ends one on its units; the recording
favouring 61 m behind Mission 04's HQ, read off its width, where its height in the frame
gives 53; the one-part dummy matching one pair of lights, by the wrong face of a flat board;
a tower's mast *stowed once its turret is lost*, where the tower's own drum hides it from
the side the hero had run to; and the hero stopping 183.8 m along the energy bridge *taken
as read*, which was the engine of 2026-09-20 and not the read.
[15-behaviour](docs/15-behaviour.md) had the `_Start` pass's flag backwards, repeating while
a handler left its problem unstarted, where it repeats while none did; and the engine with
it kept an unsolved problem that `fn8` retires. [07-objects](docs/07-objects.md) and both
readers had a key that is no unit quaternion *repaired on read*, which turned one wheel half
round. [35-hud](docs/35-hud.md) had the second pair of lights waiting on a second part.
[37-designer](docs/37-designer.md) had the preview's lights turned through the model's
matrix, the camera field's accesses as 18 where eight are its, and three closers beside four
clears. [10-sky](docs/10-sky.md) had a light set in space 2 turned *through* its owner's
placement, where it is brought into the owner's frame. And [24-motion](docs/24-motion.md)
had a collision entry's `+0x40` as the manager it joined, where it is the object's own.

**Which way this round's corrections ran is worth recording.** The coordinator's own stale
check **found a contradiction before any agent ran**: two docs cited
`Control.dll:0x1002c500` for different things, the second sphere and the bubble's being up,
and the branch that was handed both found each right about half of one routine. Two
branches **corrected a doc from outside it**: the sky's found [37-designer](docs/37-designer.md)'s
count wrong and its list one short, the camera's found [10-sky](docs/10-sky.md)'s space 2
the wrong way round, and each reported the fact rather than edit a neighbour's file; the
coordinator re-read both and wrote them. One branch **corrected a sighting, not a read**:
the mast *sunk to a stub* was this file's own, made from one silhouette on 2026-09-30, and
the feedback list carried it. One **corrected a measure by choosing one that discriminates**
and then asked for the check it could not make itself: the engine's command view at 80 s
beside the recording's at 80.5 s, which the coordinator rendered, the HQ's width, foot and
the rocks behind it in place. Two branches **reached one address independently**, as two did
last round: `World3D.dll:0x10007e6e`, the sky's as slot 14's caller and the camera's as the
attach at which a mesh makes its lights. One branch **narrowed by finding a difference
between installs**: the recordings' builds are this install's ranking without its ten
`AI_*` files, two of which are byte for byte copies of designs beside them, and that the
recorded game lacks them is *inferred*, since the install cannot answer for another build.
And one **departed from its brief in form**: three questions in one commit, their changes
sharing five files.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the census
of keys run again, 435 meshes, 34049 keys, 9 zero and the same two odd; the designer's
`push 9` at `iron3d.dll:0x10055c9b`; the static at `AniMesh.dll:0x10026b40` filled with
(1, 1, 1) at `0x100121f0` and `SetScale`'s store at `0x100147ca`; the pass's byte cleared at
`ai.dll:0x10001bf8`, set at `0x10001e22` and tested for clear at `0x10001e3d`; the setter's
two retires at `0x10005710`; the evaluator's one call at `0x10004f67`; order 9 stored at
`0x10003ecd` beside `0x204`; `AI_L1.dat` and `AI_L2.dat` by their digests; `return 7` at
`Terrain.dll:0x1006faa0`, the twelfth entry of the vtable at `0x1009bab0`; the clock's word
handed through `+0x38` at `World3D.dll:0x10007e6e`, and loaded again at `0x1000809f`; the radius
stored at `AniMesh.dll:0x10009e47`; `Ngi32.dll:0x100240a0` and `0x10024260` differing in six
bytes of 83; the setter's `+0x8c` at `Terrain.dll:0x1008060f` and the gather's `+0x1c` at
`0x100803e4`; the `push 0x1d` at `Behavior.dll:0x100187e1` and the latch and the 1 at
`0x1001982f`–`0x1001985e`; and interface `0x17` asked at `Control.dll:0x1002c51a`, slot 15 or
the agent's slot 9 after it. The coordinator's own work was the frames — the HQ's view, and
the mast's silhouette cut at 21:20, 21:32, 21:37 and 21:40 of Part 4, and the tower's pod at
a tenth of a second, its pad bare at 21:46.05 and a red ring low about the hero by 21:46.35,
with no canopy caught crossing the view on its way down — and two sweeps for
[37-designer](docs/37-designer.md): the eighteen uses of `0x164` in `Terrain.dll`, and the
four sites in `iron3d.dll` that clear bit 8, of which one routine has one caller. All the
conflicts were `verify.py`'s: every branch appends a check to the one tuple's tail, and the
branch that landed third met it once for each of its three commits, resolved by keeping
both. The merged tree passed every check: 401 tests, 1094 of 1094 checks, 625 engine tests
and 247 install tests, 216 of them `parkan-world`'s, `ruff` clean.

A fifteenth round, on **2026-10-31**, took twenty-four lines in eight branches of three, each
owning whole docs: the sky's bodies, a pose's stretch and a query's filters
([10-sky](docs/10-sky.md), [07-objects](docs/07-objects.md)); what an effect draws and whether
its owner is seen ([11-effects](docs/11-effects.md)); the walker's path, its hall way and a
slope ([24-motion](docs/24-motion.md), [08-arealmap](docs/08-arealmap.md)); where the frame is
drawn and what a building's own nodes drive ([28-chassis](docs/28-chassis.md),
[13-control](docs/13-control.md)); a damaged node and a building's places
([26-damage](docs/26-damage.md), [27-ownership](docs/27-ownership.md),
[31-packages](docs/31-packages.md)); the AI's aim, the player's contacts and the fire line
([29-weapons](docs/29-weapons.md), [30-turrets](docs/30-turrets.md),
[25-sensors](docs/25-sensors.md), [35-hud](docs/35-hud.md)); the clan's planner
([15-behaviour](docs/15-behaviour.md), [34-progression](docs/34-progression.md)); and research
with a building's takt ([16-research](docs/16-research.md), [23-economy](docs/23-economy.md),
[36-factory](docs/36-factory.md), [41-commander](docs/41-commander.md)). Twenty-two of the
twenty-four stood behind a stand-in. **Twenty-two closed and two narrowed** — the stretched key
to the frame a scaled object is lit against, and the walker's long line to scenery's gate and a
building's walls — and two more went with them, not sent to an agent: the HUD's line, stale
since 2026-09-15 and closed as already in the engine, and what marks an item researched.
Twenty-one lines hold what the answers left.

Eight results are **negatives carrying their controls**. Nothing lowers function 11's seven counts,
against `+0x3d8`'s 65 sites. None of the 20 values loaded from a field is a face filter, against 23
of the 28 known blocks taken in `ecx` and none pushed. No controller reaches a stretched key, 0 of
15, against the frame before it on 15 of 15. No aiming call of the AI's moves a turret's lead,
against the two of `World3D.dll`'s found by the same reading. Nothing reads a placed unit's `+0xc30`
or `+0xc38`, against the readers of `+0xc28` and `+0xc2c`. Queue 3 takes nothing out but on a delete,
against slot 13's 21 callers. Nothing marks an item researched from a script, against slot 3's
callers; and no fading block ends outside 0..1, 0 of 3571.

**The engine changed on every branch, and it plays differently.** A mission opens with the hero's
sight 24.4° up, which both recordings show. Research
runs on a building's takt and burns what it does not take, so a small centre collects 0.44 ore a
second however much the clan holds. A clan orders research by function 41. A radar weighs a target's
signatures, and camouflage really hides the hero. A building's faces follow its rotors and rings.
**A building has its nodes' lives**, which none had since M4. A round is held to its top speed, so
every round of every shooter flies differently — a misread, the seventeenth round found: every
round's state carries the bit the clamp tests first. The driven brake is gone, the areals doing that work;
a walk into a building is one search; and a sun's disc is multiplied by slot 17. Fifteen stand-in rows
are gone, 148 to 133.

**The merged tree found what no branch could.** Every branch passed its own suite, and on the merged
tree two install tests failed. Three branches had each loosened one bar of the C03 M02 raid test from
one missile short to two, each crediting its own change: a bisect across every landed commit had the
strike walk from 314 m to 263, 252 and 240 against the recording's 292, and a toggle had **the bar
never measuring what it said**, the rule that moved it changing only how many draws the guns take from
the behaviour's one stream. Asked why, instead of for a fourth loosening, the branch found the bug
above, and the bar is now tighter than it was: first leaves 390–430 m, strike 270–300, none short,
three draws of 32 failing them, a caution the test's comment carries. C02 M03's factory made a fourth
warbot because a placed unit's new route past a clan-4 gun, which 520 of 1000 plans take, gets it shot
and frees a mind, which the test had not allowed for. Behind that stood a real regression: **a built
unit walking in place at 14 m/s for over a minute**, planning again every 5 s the same way into a wall
that cuts no areal. Over 14 missions those units went from 2 to 6 with the walker's commit; the way
round the ground contour, a stand-in, makes it 3, and one of the three, C02 M04's walker 10, stands
90 s where it stood 30 without it. That is queued as such, and its test allows it by name.

**This round corrects sixteen premises.** The fourteenth round's *the factory is among those given
order 9*: a building is given no order, by a sign test. [15-behaviour](docs/15-behaviour.md) had the
seven counts at the brain's `+0x3e0`, which are the SuperAI's, and a re-raise resetting a problem's
life, which adds to it. This queue took a type-10 particle to draw a fade, and it reads none.
[11-effects](docs/11-effects.md) had an unseen owner's `0x800` effects doing none of the three,
where its lights and sounds go on, and the one manager call in `AniMesh.dll`, of which there are two.
[24-motion](docs/24-motion.md) and [26-damage](docs/26-damage.md) had the ground contact before the
push, and it comes after. [29-weapons](docs/29-weapons.md) had nothing on the player's side changing
the turret's state word; [35-hud](docs/35-hud.md) had a dummy giving off no signature. **The raid's
365–390 m launch was derived with both speeds wrong, so its 25 to 50 m were never there.**
[16-research](docs/16-research.md) had 35 ore in 5 s. [24-motion](docs/24-motion.md) had
`ClearMoverReachedPoint` as the walker's way, the branch the shipped game does not take; and *the
engine's AI units walk up 40° faces* and *a warbot never reaches its dock* as what the brake was for,
neither a real walk. [31-packages](docs/31-packages.md) had a unit placed inside a building given a
patrol. [27-ownership](docs/27-ownership.md) had a place's byte never changing. And the engine's own
account had buildings with no damage table. One count did not come out and stands unresolved: slot
17's black keyframes, queued. The agents' first accounts moved too and are recorded for it: the
raid's short pair was reported as chaos at 0.2 m clearance before it was found to be the round's
speed, and a generator's death as impossible before the wreck's burn was found.

**The coordinator's own checks**: `0x100026f0`'s bare `ret`, its 24 pointers, and the lump's vtable;
the sign test before order 9, and a byte sweep of the seven counts in both coordinates, from which
the constructor's zeros were first missing, read in the brain's; `call [edi+0x20]` carrying the `0x1b`
and `World3D.dll:0x10006ce1` the `0x1c`; `(0.5, 0.5, 0)` at `0x1000ee71`–`0x1000ee8e`, and the sky
filling the frame at both recordings' openings; slot 17's disc measured again in Part 4's frame,
brightest (163, 192, 45) against the doc's (162, 192, 44); `UseWizard = 1` in the shipped ini; the raid's
panel at four moments, 462, 418, 351 and 299 m. One suspicion was wrong and is recorded with them: the
centre's write looked as if it kept the remainder, the float beside it being the request, until
the setter at `0x100269e0` showed the 0 is the value. **Not confirmed by any frame**: that a building
loses health as the read now has it. Part 6's Light Tower keeps its teal arc nearly full across 40 s
of fire, which fits 5% and does not show it. Install tests that were changed rather than held, each
named in its commit: the wingmen's follow, now with the enemy's units removed, which hides that fights
changed, and relaxed from 40 m to the order's own 50; C02 M01's warbots crossing, to a goal reached
and not stood at, since a go ends in a patrol; the Small Bunker's, its flyer set 20 m off, since the
read's θ lets the bunker fire at once at 80; a taken tower's turn, totalled tick by tick where the old
sum passed by an accident of the wrap; the Light Tower's, its repair switched on by hand; the bridge's
*takes no damage*, gone; and the factory's and the raid's, above. The merged tree passed every check: 404 tests, 1112 of 1112 checks, 655 engine tests and 271 install tests, 240 of them `parkan-world`'s, `ruff` clean, once nine lint errors the branches' `verify.py` checks brought in were fixed.

The sixteenth round was worked on **2026-11-10**, twelve lines in four areas of three: the sky and
the draw ([10-sky](docs/10-sky.md), [07-objects](docs/07-objects.md)); effects
([11-effects](docs/11-effects.md), [13-control](docs/13-control.md)); damage and construction
([26-damage](docs/26-damage.md), [32-builder](docs/32-builder.md), [24-motion](docs/24-motion.md));
and power and the cockpit's figures ([23-economy](docs/23-economy.md),
[41-commander](docs/41-commander.md), [35-hud](docs/35-hud.md), [12-rsli](docs/12-rsli.md)). Seven of
the twelve stood behind a stand-in row, four of those rows with no line in this queue. **Eleven
closed and one narrowed** — a type-10 lump, whose material is read and in the engine and whose
lighting and tumble are not — and two more went with them, not sent to an agent, both **stale**: the
design state's `+0x370`, answered in [38-designs](docs/38-designs.md) since 2026-09-21, and the
constructor's page item names, answered there since 2026-09-14, which
[28-chassis](docs/28-chassis.md)'s own list still asked and which the coordinator re-read and struck
(`a32487d`). Seven lines hold what the answers left.

Seven results are **negatives carrying their controls**. The bits `0x8008` maps to are on 0 of
275882 land faces, against the water's `0x02` on 3630 and the bed's `0x2000` on 6102. No sprite block
names a mode-0 or mode-1 material, against the 78 lump blocks the same scan finds at mode 0. None of
`static.rlb`'s 72 damage tables carries running gear, against 12 of `bases.rlb`'s 24. The blast's
one-node path reads no shown flag, against the sweep's 9 sites, the draw's two among them. None of
the four hall-way searches reads `0x20c` itself, against the refit's source and the transport's
route, which do. No design of 458 carries the one non-round node that names a blast, the node itself
the control. And 3 of 345 draws pass `0x400`, against `CCamera::Render`'s two for `0x800` and
`0x1000`.

**The engine changed on every branch.** The sun's ray reaches half the camera's far plane, 500 or
350 where it asked 10000. An opaque effect draw writes its whole quad, and every lump draws so. A
unit indoors takes no sunlight. A plant shot under three tenths of its life catches fire, and a fire
burns on its owner's life fraction. A nameless lump wears its owner's own skin. A building's sphere
stands where the read has it and its bubble takes no round under its lowest corner, a transport waits
for a mine going up, a blast sets off the rounds in its reach, and a node's own blast deals its hit.
A −1 battery is an endless source, a store pays for what it gives at its condition, and a building's
guns run on its batteries. The reticle's dot stands off the middle, as every recorded frame has it,
and stacked lines stand a pixel closer. Six stand-in rows are gone and four came in — a robot's
shadow, the spin, the life update's pace and a round a blast takes in flight — 133 to 131.

**This round corrects twelve premises.** [10-sky](docs/10-sky.md)'s 31 of 576 black keyframes
inside a body's window was the verifier's own count over every start opcode's window, the weather's
included, and this queue's recount, 12 of 541 by start and lifetime, took the wrong window too: a
body is up from its start to its stop, and the lifetime only paces its arc. Every doc had a camera's
values 0 and 1 as near and far by guess, [30-turrets](docs/30-turrets.md) saying so, and they are
read. [35-hud](docs/35-hud.md) had the dot's two coordinates swapped. [11-effects](docs/11-effects.md)
and the lump's stand-in row had a nameless block picking at random from its manager's whole list: it
counts its owner's own list 0 and lands on the last a little under half the time. The engine drew a
lump in its material's blend, and all 160 draw opaque. The time modes' row had nothing burning and a
shot tree never catching fire. The engine's store drained over its capacity alone, so the hero's idle
draw at half life cost 2.40 a second where it costs 4.80; it dropped a −1 battery, and its battery arc
followed a Tiny Tower's fitted 31,000. [29-weapons](docs/29-weapons.md) had a building's guns on its
clan's power, and they are on its own batteries. The engine took the font's height for the glyph
cell, which stood every line it stacks a pixel too far from the last. The wreck's burn's row had its
rate read only in outline. And [26-damage](docs/26-damage.md) had the hall-way searches passing over
a building only by its hidden node: the refit's passes over one going up for its whole 41 s, and the
transport's takes it and waits.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the camera's block
fetched to `ebp − 0x61c`, its 0.5 and the outer camera's 700; the dot's `[+0]` and `[+0x10]` and its
24.0, and Part 1's frame at 700 s with the dot about (−14, −19) from the middle; the 273 interior
nodes, counted again from the raw stream-1 words; the bubble floor's minimum loop and its
constructor's 100,000; and the page rows' `+0xc4`. One looked wrong first and is recorded with them:
`IBasement` slot 7 reads `+0xdc` where the constructor writes `+0xe0`, until the vtable's store at
`+4` put the interface four bytes in. Two branches came at the lump from either side, the sky's
keying its blend and the effects' its material, both in `parkan_world::fx`, and merged without a
conflict on a note from the coordinator; the damage branch folded in two of its neighbours' facts,
the store's condition and the wreck's burn, on another. One branch reported no rebase needed while
`main` had moved, and rebased cleanly. **Not confirmed by any frame**: a robot's shadow, which the
engine does not draw, and the dot's side for each strafe key. Outside the briefs' docs, a sentence of
[30-turrets](docs/30-turrets.md) and one of [29-weapons](docs/29-weapons.md) moved. The merged tree
passed every check: 404 tests, 1121 of 1121 checks, 673 engine tests and 284 install
tests, `ruff` clean.

The seventeenth round was worked on **2026-12-05**, twenty-four lines in eight branches of three,
the fifteenth round's shape, each owning whole docs: what an effect redraws, fogs and is cut by
([11-effects](docs/11-effects.md)); the wreck's burn, a dead building and a round a blast takes
([26-damage](docs/26-damage.md), [13-control](docs/13-control.md)); a round's flight, a building's
weight and the dummies ([29-weapons](docs/29-weapons.md), [25-sensors](docs/25-sensors.md),
[35-hud](docs/35-hud.md)); the refit's dock and the roam ([31-packages](docs/31-packages.md),
[27-ownership](docs/27-ownership.md)); scenery, doors and the world search's hall ways
([24-motion](docs/24-motion.md), [08-arealmap](docs/08-arealmap.md)); a clan's count, function 15
and a strength ([15-behaviour](docs/15-behaviour.md), [34-progression](docs/34-progression.md)); an
upgrade's point, a turned-away transport and a captured centre's research
([32-builder](docs/32-builder.md), [16-research](docs/16-research.md),
[23-economy](docs/23-economy.md)); and the water's mirror ([03-terrain](docs/03-terrain.md),
[10-sky](docs/10-sky.md)). Nineteen of the twenty-four stood behind a stand-in row, thirteen of
those named nowhere in this queue. **Twenty-two closed and two narrowed** — which hall ways the world
search holds, to what links Mission 04's exit 67 in, and the water's bump, to how a device reads a
signed byte — and two more went with them, not sent to an agent: whether scenery is among a radar's
contacts, closed by the dummies' read, and the class of `iron3d.dll`'s sixth `AddNewObjectToGame`,
which the motion branch's load order named and the coordinator re-read. Eight lines hold what the
answers left, and eight more are rewritten to what is left of them.

Four results are **negatives carrying their controls**. No draw sets the cull mode but by its own
flag 4: render state 22 is set in four places, against the same sweep finding exactly the reflection
draw's two `CLIPPLANEENABLE` sets for state 152. Nothing on the walk-face query's path asks about a
door, against the push-out's door test, which the same listing finds. No strength handler leaves a
script a float's bit pattern, against functions 3 and 12, which store one, and 66, which takes the
float setter. And no tree or rock is a radar's contact, the player's mask `0x18` and the AI's `0x10`
asking for classes 3 and 4 against scenery's 10.

**The engine changed on every branch, and it plays differently.** A drawn lamp shimmers on every
frame, and an effect sprite takes one fog. A building under a fifth of its life burns out, its own
repair off; a building whose node 0 dies is nobody's; and a round a blast takes goes off at once and
flies on dead. No round is held to its top speed, and fourteen thrust from their shooter's speed,
which sends C03 M02's raid missiles into the rise again. A radar weighs a building through its agent,
where every bunker and tower weighed nothing and was on no radar. A refit takes its clan's cheapest
ground-level dock at an Outpost, a factory or a generator, a refused walk no longer stands a unit
still for ever, and a capture with nothing to take retreats. A building's portal quads are not
ground to the contact. A dead or captured object leaves its clan's count at that clan's next takt,
function 15 can answer 0, and a strength truncates as `_ftol` does. An upgrade's builder walks 30 to
65 past the sphere, a turned-away transport waits by its mine's first exit, and a captured centre
drops its research. Nothing is culled, and the mirror holds no robot and no round. Thirteen stand-in
rows are gone, 131 to 118.

**This round corrects twelve premises.** This file's 2026-09-18 answer that a destroyed or captured
unit never leaves function 31's list: its clan's takt marks the entry lost, a store the old sweep
could not see from the coordinates it searched; the entry is rewritten where it stands. **The
fifteenth round's "a round is held to its top speed"** (`af7ab28`): every one of the 70 round states
carries `0x40000`, which the clamp tests first, so the raid's first pair is lost to the rise on 15 of
24 draws, as on 16 of 24 before that round's clamp, where the recording's one raid lost none; the
raid test now pins the read's draw, what the game's raider does as it tops the rise is queued, and
that round's entry and paragraph are rewritten where they stand. The 2026-10-31 count that 71 of the
76 buildings weigh 20,000 kg or more: 74 weigh 75.8 million or more. The queue's dummies missing from
the radar: they are on it, the recording's 128 s frame standing 613 m from them.
[03-terrain](docs/03-terrain.md)'s mirror drawing the beds alone while its eye is under a liquid: it
never sets its under-water flag. [11-effects](docs/11-effects.md) and [10-sky](docs/10-sky.md) had
the 1.7 rad at `0x1001ffd7` as the game's field, and it is the reflection camera's, the hero's being
1.3; this file's 2026-09-20 entry is rewritten with them. [24-motion](docs/24-motion.md) had the life
update 125 ms either side of 250, and it is 31.25. [26-damage](docs/26-damage.md) had a dead
building's other nodes still to be shot apart, and they go with node 0, 0 of 30 meshes rooting
elsewhere. This queue had a round a blast takes going off after a life update, and it goes off in
the blast's own walk. [32-builder](docs/32-builder.md) and its stand-in had a turned-away transport
waiting by the storage, and it waits by the mine's first exit, 100.6 and 107.8 m off on the two
larger mines. The refit's stand-in picked the nearest dock its size fit and arrived in the place's
cylinder; the game reads no size, weighs the walk, ends at an ally's dock and is there when its
walker is. And the capture's retreat, taken to lie off the map, is counted from the map's corner
and finds ground on 7 of 33 maps.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the 50 and the 100
of the effect's gate and its `or al, 0x40`; `GetSystemArealMap` behind the scenery's gate and the
link pass's three calls, its address nowhere as data; the upgrade's six floats and the transport's
two loads from the mine pick; the two stores of −1 and function 44's `_ftol`; the cull taken from
flag 4 and the mirror's `0x48a`; the burn's `push 0x600` and the round's tick; the clamp's bit test
at `0x100158c4` and the two radar masks; and the refit's clan compare and its unread size test. Two
were the coordinator's own: the damage branch's note that docs/24 misread the life update's spread,
re-read off `0x10006364`'s 250.0 and the three constants, and the sixth `AddNewObjectToGame`'s
class. Install tests changed rather than held, each named in its commit: C03 M02's raid, now pinning
the first pair lost to the rise; the blast-light test, its missile dropped at 45 m/s; C02 M01's
wingmen, whose stilled enemies keep their weight; Mission 03's refit, now to the factory's
ground-level dock; and seven count tests, which play on to the losing clan's takt and first hold the
object counted. One process slip is recorded with them: the weapons branch once ran `pkill -f
"openparkan verify"`, which matches every worktree's run; every branch's reported verify passed
after it. The damage, weapons and refit branches each touched `combat.rs`, `play.rs` or
`behaviour.rs` beside another, and each was rebased and run whole before it landed, 260 and 261
install tests. **Not confirmed by any frame**: a building burning out, the refit's dock, and the
turned-away transport. Outside the briefs' docs, [09-method](docs/09-method.md) took the scripts
branch's trap and [02-texm](docs/02-texm.md) the bump map's format, and the coordinator moved a
sentence each of [35-hud](docs/35-hud.md), [27-ownership](docs/27-ownership.md),
[10-sky](docs/10-sky.md) and [24-motion](docs/24-motion.md). The merged tree passed every check: 404
tests, 1128 of 1128 checks, 697 engine tests and 294 install tests, 263 of them `parkan-world`'s,
`ruff` clean once six long lines the branches' `verify.py` checks brought in were wrapped.

The eighteenth round was worked on **2026-12-13**, and was the first to take one section whole: the
22 lines of *Mission 04*, in six branches, each owning whole docs but for
[24-motion](docs/24-motion.md), which two shared by section. The ground and flight
([24-motion](docs/24-motion.md), [30-turrets](docs/30-turrets.md)); hall ways and the capture walk
([24-motion](docs/24-motion.md), [31-packages](docs/31-packages.md)); the teleport's look
([13-control](docs/13-control.md), [28-chassis](docs/28-chassis.md), [10-sky](docs/10-sky.md),
[11-effects](docs/11-effects.md)); its rules and the AI's camouflage
([27-ownership](docs/27-ownership.md), [25-sensors](docs/25-sensors.md)); the maps and panels
([35-hud](docs/35-hud.md), [41-commander](docs/41-commander.md)); and the HQ, its orders and a
centre's research ([40-command-mode](docs/40-command-mode.md), [39-boarding](docs/39-boarding.md),
[16-research](docs/16-research.md)). **Eighteen closed and four narrowed**: the briefing's route, a
selected unit's route on the maps, the helicopter's pace, to 7 s, and the hero's panel in the pod room,
to what turns a unit's lights down. Two of the lines were part stale as the round began, their reads
in since 2026-10-31. The effect's spin went with them, and the walker's line lost two of its three
parts. Nine lines hold what the answers left or raised.

Four results are **negatives carrying their controls**. `pTeleFunc` is never set, the same runs of
calls filing functions under numbers 2, 4 and 5. Nothing seeds, saves or loads `Behavior.dll`'s
`rand()`, whose state two instructions name, both the generator's. Nothing weighs an exit's height, the
flyer-only links doing the work it was taken for. And no recording but Parts 6, 6.5 and 9 and Mission
04 shows a research page, over all 19, a match scoring 0.97 or more and the rest 0.42 or less.

**The engine changed on every branch, and it plays differently.** A building is a hole of the areals,
so a walk goes round it, waits at its doors, and leaves 20 to 70 m past it; a flyer that has taken one
building walks straight into the next. The ground contact runs once a frame from faces it holds, and a
sinking door no longer presses a hero down. Every unit runs its own controllers, its lamps, jets,
sounds and dust; the lamps go out by day; and buildings go on under a briefing. An AI's machine
camouflages itself. A unit taken at level 0 has no order after. A building taken is selected, the Main
Teleport too. The maps draw a selected unit's outline and route and take a bunker's radar in. Stand-in
rows go from 118 to 104.

**This round corrects sixteen premises.** The seventeenth round's *only a tree or a stone relinks an
exit*, and docs/24's *buildings cut no areal* behind it. The node sphere of docs/24, which left node 0
out and took the boxes' diagonals for the nodes' own spheres: the request it passes is 0 in the file
and 1 after a static initialiser (`AniMesh.dll:0x1000c7c0`), and every unit's moves a little, the
L-2f's from 11.84 to 11.65. The 2026-09-18 *at each state a machine takes*, for `CONTACT_PLACE`: once,
at the attach. docs/40's and this queue's *nothing pops mode 3*, and the README's the same of mode 6.
This queue's HQ *standing* at 94 s, and docs/39's bot let go that carries on with its order.
docs/21's briefing that pauses every object. docs/27's main teleport that selects nothing. docs/41's
clip of 5. docs/35's contact list as the units' alone. docs/31's `LeaveOut` past the bounding sphere
and its landing flag reset after each capture. docs/25's 10 s from the target handed, which run from
the shot. The `+0xa04` bit 4 that docs/25, 31 and 40 had as a network game's: it is the editor's, and
nothing imports what sets it. The 2026-10-01 dimming of the hero's panel put down to the clock. And
this queue's 26 dust records, of which 4 are a foot's.

**Which way this round's checks ran**: every coordinator spot-check of a read confirmed — the mirror's
log and the generator's two references; the camouflage check's 150.0 and 10000, and the shield's
shortfall, whose sign looked wrong until the draw was seen to be negative; the selection before the
switch on Type; the initialiser's 1; the mode setter's two clears; the sun's 1.1; `OnAddStatic` in slot
44 of the table the areal map is built with; and cos 80° in both walks. The coordinator looked at four
moments itself: the Teleport's icon at 410.4 s, the HQ's five states from 89 to 161 s, C02 M04's
briefing at 12 and 49.5 s beside the engine's, and Part 3's altitudes. **Two things ran the other
way.** The coordinator's brief had 102 of 382 designs without a camouflage, and 102 are those that have
one that cuts. And the raid's test: each branch's figures were measured on a tree without the other's
work, and on the merged tree the first pair lands on 7 of 24 draws, not 11, and 5 of the 24 would have
failed the test, which passed by the draw it holds. Its spans are now the 24 draws', **wider than they
were**. One branch blamed a red lamp on a float's last bits and found the sun two commits later; its
message was reworded before it landed. One commit did not compile by itself and was mended in the
rebase, and every commit of that branch was then built.

The maps' branch failed four install tests alone and the ground's four, and the two landed as one after
the hall ways', which they needed. **The count of AI units that stand told to move was taken again**: 3
before the round and 3 after, two of them new, queued. **Not confirmed by any frame**: an enemy
camouflaged, a lost HQ's view, a route drawn on the maps, a destroyed building's hole, and an ore
place's glow stopped within 3 s of its start. The merged tree passed every check: 404 tests, 1146 of
1146 checks, 712 engine tests and 317 install tests, 286 of them `parkan-world`'s, `ruff` clean.

**The README's stand-ins were set against this queue row by row on 2026-12-13**, before a nineteenth
round: 104 rows, 92 of them under *what is unknown*. Nothing the engine does changed. **Of the 92, 39
are unknown**: 21 had a line in the queue and 18 had none. 36 are read and wait on the engine, and
moved to *Read since*. 13 can never close, what they stand for being a shared random stream, a clock,
memory the game never fills or another vendor's mixer, and have a table of their own, *Settled*. 4 went:
3 where the engine already does as read, and one said twice. Of the 126 markers in the code, ten had no
row: three marked nothing any more and were taken out, and seven have one now. Four rows had no marker
and have one. The tables hold 41, 53 and 14 rows, every row of the first has a line in the queue, and
the queue stands at 90 lines where it stood at 72.

**Of the 36, about thirty had been read in an earlier round and the row never moved.** Eight rows
were settled here by a short look at the binary: every task's answer to an engagement and to a refit,
the voice picker, what starts the behaviour's generators, `getTimer`'s clock, `SUBTITLES`' default,
string 6223's key and what a dock does with a part in the air. **Two of the 36 change what the player
sees**, and are in the engine from the same day (below): a wingman on Follow me takes up fights of its
own in the game, and a contact is scored by its wounds and its guns over its distance, where the engine
took the nearest. ~~A third, that a building's footing takes no light~~, was the read's mistake and not
the engine's. **Two premises are corrected**: [31-packages](docs/31-packages.md) had the acknowledgements
drawn by a 16-bit xorshift, which is the ambient variations' pair of words; and two lines of this queue
still gave the engine's camouflage and a flyer's floor as they stood before the eighteenth round.

**The engagement went into the engine on 2026-12-13, and the footing's light came back out of the
docs.** A unit's check now comes round on the game's timer, 1 to 2 s, where it had been asked every
tick, and takes the contact that scores best; an attack it made itself turns to one that scores a fifth
more; Seek and destroy's is held to 1,000 of where it stood; and an armed follower fights within 2 ×
radius + 20 of its leader. *Measured* over 20 missions, five minutes each with the hero idle: 88
engagements, 26 of them with more than one contact to choose from, 4 of those not the nearest, and 19 an
attack turning to another. The task beneath an attack starts again however the attack ended, which the
engine did only for a limit, and only for a patrol and an animal: without it a wingman back on Follow me
flew on to 147 m off before it turned. No recording looked at shows a follower leave its leader for an
enemy, so that is *read* and not *seen*. **This work corrects three premises.** The morning's third
finding above had the engine wrong for lighting a footing by its faces, on a docs/03 read of a zero
normal. The fix was written and set against Tut_3's briefing before it landed, and the recording has the
footing lit on nine moments of nine: the engine keeps its facets, docs/03 is corrected, and what lights
them is queued. [14-controls](docs/14-controls.md) had a gun that has not fired answer 0 for its damage,
where the link that fills the figure runs as the object loads. And [31-packages](docs/31-packages.md) had
an attack answer a firer with its score, where it answers 1 or 0.

The nineteenth round was worked on **2026-12-15**, and took three sections whole: every open line of
*Mission 02*, *Mission 03* and *Mission 04*, 21 in all, in seven branches of three, each owning whole
docs but for [24-motion](docs/24-motion.md), which two shared by section. The medusas and the
briefing's route ([34-progression](docs/34-progression.md), a flyer's walk points in
[24-motion](docs/24-motion.md)); a building's floors, cells and hole ([24-motion](docs/24-motion.md),
[08-arealmap](docs/08-arealmap.md)); Mission 04 against its recordings ([35-hud](docs/35-hud.md),
[31-packages](docs/31-packages.md), [10-sky](docs/10-sky.md)); boarding and the saves
([39-boarding](docs/39-boarding.md), [17-saves](docs/17-saves.md), [25-sensors](docs/25-sensors.md));
command mode and the network ([40-command-mode](docs/40-command-mode.md),
[32-builder](docs/32-builder.md)); factories, transports and research
([36-factory](docs/36-factory.md), [23-economy](docs/23-economy.md), [16-research](docs/16-research.md),
[26-damage](docs/26-damage.md)); and a building's screens, the designer and a building's set-down
([27-ownership](docs/27-ownership.md), [37-designer](docs/37-designer.md),
[03-terrain](docs/03-terrain.md)). **Fifteen closed and six narrowed**: a boarded hero's place, to what
its own control system writes; a flyer's way to a pod under a floor, to why keeping the floors loses C04
Mission 02's command view; the transport's round, from 13 s to the 8 s of one approach; the briefing's
route; Part 6's slow research; and what dims a unit's own lights, to a writer through their manager. A
remainder of the medusas', whether the game's flies to its pasture unprovoked, was settled in the round
by the player's choice (below). Four lines hold what the answers left or raised, and the queue stands at
85 where it stood at 96.

Five results are **negatives carrying their controls**. Nothing takes a destroyed building's hole out of
the areals, the sweep for slots 44 and 45 over every module finding the four known calls and no other.
No radar lists a hero aboard, the same radar listing both once the hero is out beside the bot. Only one
site in `World3D.dll` raises a joining player's 5, the same sweep finding docs/34's five 3s and two 2s.
Nothing read carries a colour to a unit's own two lights, the displacement sweep finding both `lea` of
their handles. And Alt+F's monitor has no reader but the draw, its accessor's 11 calls all found and its
address never data.

**The engine changed on five branches.** The medusas hang 25 to 48 m up before anything provokes them
and fly to their clan's pasture unprovoked. A save made aboard a bot loads aboard it. The save page
marks no slot and its caret holds still under the menu. A factory still under its construction sphere
refuses a build, and an upgrade drops the one under way and frees its mind. Each designer preview is
the model its takt last made, and a fit drops it. A unit driven from a command view opens a plant's
screen, a tower's guns or a bunker's view at their pods, and the hero stays in the building while it is
not boarded. A building draws only the cells its portals reach from the eye, and its 57 `DEFAULT`
batches with no portal bit black. **The engine was already right** on the HQ camera through a patrol,
the route lines on the maps, the helicopter's walk out at the factory's corner, the transport's round,
a placed building's height, a destroyed building's hole, the L-2f's speeds, and a flyer's way into a
building. Stand-in rows go from 107 to 101, 40 of them unknown, and the code's markers from 121 to 115.

**This round corrects seven premises.** The player's account of 2026-09-22, which had kept the
medusas low by a stand-in: the recording has the farther at least 42 m up before the first shot, and
the *"dark dome low over the valley floor"* is a tree; shown that and the read's migration, the player
chose the read on 2026-12-15, the flight to the pasture with it. This queue's *Mission 03's* HQ ride
test, which is Mission 04's; and its camera 14 m behind the ride's figure, which was the HQ jumping 14.8
m in one tick on an engine since mended. docs/23's 13 s, which was its own table's 429 m from the lode
to the warehouse's origin, and its 91.5 s round, which came from samples 2 s apart. docs/31's capture
pace of 81.3 to 83.3 s, which was a helicopter that stopped outside the ring, where the recording's
stops inside and walks out. This queue's Part 9 as the place to look for a warehouse a research draws
down: nothing is stored there. And the round's own medusa fix (`d3298e4`), which gave the walker's 45
to 95 m to every animal: the height call has no `CanFly` test, so as read a walking animal's walk out
of a stop is all climb.

**Which way this round's checks ran**: every coordinator spot-check of a read confirmed — Alt+F's
accessor's 11 calls and no data; the save writer's three callers and its `ret 4`; the mode table's row
2; `MakeNewOrder`'s gate on order 18; the field of view's store at `+0xbb4` and the doorway fade's read
of it; and `0x10040f52`'s exact compare with `0x20000000`. The coordinator looked at three moments
itself: Mission 02's medusas at 197 and 203.5 s and Part 9's routes at 17:30. **The merged tree found
what no branch had.** The machine ran short of memory early in the round, the branches' own helpers
three deep and 17 recording decoders at once, and the branches were held from then on to install
tests they filtered. So the medusa branch passed its own and broke five others: three save tests whose
pictures differed after a load, C02 M03's tushkan standing for good, and C04 M01's hard win, its
lobster's walk changing a fight the neutral warbot then lost. Bisected to `d3298e4`, it was mended
by giving a walking animal every walker's 15 over the ground, a stand-in, queued (which, the
twenty-first round found, only put the tushkan's stand off past the test's window); the save pictures'
draw-side cause was not found, and is noted in [TODO.md](TODO.md). Two faults older than the round
were found too: a program test read the player's own wins and failed on any machine that had won a
campaign mission, mended in `f3ea4b3`; and C03 M02's save test fails in a debug build at `aee5268`
and passes in release. The merged tree passed every check: 404 tests, 1158 of 1158 checks, 809 engine
tests and 416 install tests, 370 of them `parkan-world`'s, `ruff` and `rustfmt` clean.

The twentieth round was worked on **2026-12-15**, the same day, to clear the three mission sections the
nineteenth had left: their 9 lines, in three branches of three, each owning whole docs. They were
- the boarded hero and a building's floors and cells ([39-boarding](docs/39-boarding.md),
  [24-motion](docs/24-motion.md));
- Mission 03's transport, the debug keys and a unit's own lights ([23-economy](docs/23-economy.md),
  [40-command-mode](docs/40-command-mode.md), [10-sky](docs/10-sky.md), [35-hud](docs/35-hud.md),
  [11-effects](docs/11-effects.md));
- Mission 04 against its recordings ([16-research](docs/16-research.md),
  [34-progression](docs/34-progression.md)).

The briefs held each branch to no helpers, one recording decoder at a time, and its own install tests,
filtered by name. **All 9 closed**, and *Mission 02*, *Mission 03* and *Mission 04* leave the queue.
Three remainders the answers name are queued in the sections their subjects belong to.

**Two negatives carry controls.** Nothing writes a unit's two light records after their set-up: all 72
index computations by the record's stride are the light manager's own and five readers', and the
control is the two colour calls an earlier search missed, which this one lists. No recording on hand
sets a bot down on a plateau, and the control is the two set-downs known before.

**The engine changed in three places**:
- every flyer, and every mover's segment test and wall test, keeps a building's floors as read;
- a doorway tied to a shut door names no room (102 of 625 portal batches are tied to the install's 56
  doors), and only the cockpit's camera and a unit's outer camera stand in a building;
- a boarded hero's own target list is asked from the ground under the bot, where its control sets it
  down every calculation.

The M11 and M14 stand-ins' rows are gone. The other six lines closed with the engine right, four of
them pinned by new install tests.

**Three premises were corrected, two of them the nineteenth round's**:
- C04 Mission 02's bunker was not standing when its command view was left. The mission's monster raid
  had bombed it flat, and a test that polled every 5 s had pressed Esc on either side of the bombs.
- The transport's 8 s on its second approach was timed from 20 m short of the mine's exit. From the
  exit it took 5.3 s, against the first approach's 4.8.
- docs/16's 60 kph for Mission 04's tuned design, read off the recording on 2026-09-15 (`797df31`), is
  68. The designer's sum gives all nine boxes the recording shows.

The two entries of the nineteenth round are corrected where they stand.

The coordinator counted the 72 stride computations again, read the command view's camera parent at
`iron3d.dll:0x10036dcc`, saw the LEng3 fitted at 344.5 s, and checked `Behavior.ini`'s `UseDebugKey`. It
wrapped two long lines in a branch's verify check. It also marked as a stand-in one gap a branch found
and left: a building's KPD leaves out its efficiency part's life (`08f0c7a`). The merged tree passed
every check: 404 tests, 1159 of 1159 checks, 809 engine tests and 423 install tests, with `ruff` and
`rustfmt` clean.

The twenty-first round was worked on **2026-12-15**, the same day, and into the 16th, on every line of
*Motion, ground and controls*: 14, in four branches, each owning whole docs or whole sections of docs/24. They were
- the walker: the walking animals' heights, the local path, the units that stood and the west bridge
  (docs/24's walk sections);
- the ground contact and collision: the landscape under a footing, the drawn place of a stride and the
  pod's canopy (docs/24's ground sections, [03-terrain](docs/03-terrain.md));
- the devices: the mast's stowing arm, `CBuilding`'s cell walk and a device's countdowns and byte 0
  ([28-chassis](docs/28-chassis.md));
- the control system, the hero's input and the transport ([13-control](docs/13-control.md),
  [31-packages](docs/31-packages.md), [23-economy](docs/23-economy.md)).

**Ten closed and four narrowed**, and the section goes from 14 lines to 7: the four, rewritten to say
what is left, and three remainders the answers name — the engine to follow `CBuilding`'s cell walk, the
life update on every tick for the unit the player looks out of, and whether the hull turns past the
Wizard's heading, noticed and not followed.

**Four negatives carry controls.** Nothing reaches the mast setter's stowing arm, and the control is the
same scan finding the camouflage and repair setters' callers, which use their off halves. Nothing stops
on C02 M03's west bridge in 30 minutes at any level, and the control is the east bridge, where the same
measure finds one stand of 26 s on an escape, and the map-wide search that finds the tushkans. No sender of message 7 is left untraced, and the control is
the same push-pair search finding message 12's sends. And today's
engine leaves no unit standing at speed on the 14 missions, and the control is the account of an
animal's walk from before 2026-12-15, which finds the same three.

**The engine changed in six places**:
- every building's insertion cuts the landscape faces its contour runs through and links the pieces and
  the footing edge to edge, and the ground walk goes face to face over them (2028 faces taken out, 5312
  pieces and 6228 footing faces laid over the 167 placed buildings);
- a state without bit `0x10000`, 801 in 12 controllers, is drawn where node 0's own animation has
  carried it;
- the 24 byte-0-of-1 channels, the suspensions of five wheeled and tracked chassis, ride their contacts'
  ground gap;
- the Wizard samples its heading and velocity past a short segment's end, as read, and counts whole
  milliseconds, as read, which the merged tree showed it must;
- the open wingman menu shuts the hero's gun selection until two updates after it closes, and every key
  goes through one routing;
- a foot's plant is decided at frame 0 by name, which changes no answer.

Four rows leave the unknown stand-ins, 38 to 34, and the *Read since* table goes from 48 to 49, the two
M3 rows out and three in: the cell walk, the life update's pace, and a device's channels off the screen.
The M14 walking-animal and M15 canopy stand-ins stay.

**Eight premises were corrected**, each where it stands:
- `Control.dll` does not treat message 7's 0 and 1 alike, only a round's base class does (the entry of
  2026-09-20); and docs/13's `+0x50`, read as the current state, is the agent's kind.
- A building's collision faces come from `CBuilding`'s own cell walk, not its agent's mesh, as docs/28
  had it since 2026-10-31.
- docs/28's *held* wheels and rollers are suspensions.
- docs/03's *OUTER LINK* links a piece to the landscape round the cut, not to the basement.
- 15 control pods hang their canopy up while they wait, not 16: the Small Mine's waits down.
- The twentieth round's transport remainder: the land crossings agree, and about 2 s of the round is the
  transport standing longer at its places.
- The nineteenth round's mend for the walking animals: at every walker's 15 C02 M03's tushkans stand
  too, at 252, 953 and 391 s, past the 150 s test's window; and the three units that stood on
  2026-12-13 were all the engine's own, under its older account of an animal's walk.
- The heading stand-in's reason, that the engine turns the hull once a state step: the game does too.

**The merged tree found what no branch had**, in three full runs of the install suite, each failure
passed by its branch's own filtered tests:
- the control branch's new install test built a walker's feet with a plain mesh, which the contact
  branch had made shared; mended in `bdb4980`;
- Mission 03's building-ambience test heard two idle `r_l_02`'s engines start and stop. The walker
  branch's samples past a segment's end met the engine's own clock, a sum of 60 Hz frames that stood
  10⁻¹² ms short of a stop due at 1000, and a segment 10⁻¹² s long swung both units round. The game's
  Wizard counts whole milliseconds (`Wizard.dll:0x10001000`'s `fistp`, a segment's time the difference
  of two integers at `0x10002f3e`), so its shortest segment is one; the engine's clock is rounded
  since (`620b49c`), and the walker's figures were measured again on it;
- C04 M02's win lost its race. Bisected to the drawn stride, which moves the enemy's `42_trans` by up
  to 0.59 m and so re-rolls the mission, clan 2's SFW Warriors retook generator 14 during the hero's
  76 s walk to the arc on all five tries. Nothing holds the hero there: a new test puts him on the
  landing once every generator is his. The long test now hunts every capturer sent after either
  generator and wins on its fourth try (`c77b0ee`), a margin the next re-roll may take away;
  destroying clan 2's factory, as a player would, is the sturdier way and is not written;
- the whole-millisecond clock re-rolled two more. A wingman on C02 M01's bridge stood 4.5 s on the
  deck: the read's corner rule at the joint between its halves times 1.24 m over 8.24 m and writes
  3 m/s backwards, and a state step begun as that crosses zero lasts up to its 5 s cap, on either
  clock (1 of 21 nearby starts past the old 12 s on the old clock, 3 of 25 on the new). The test now
  asserts what its comment always meant, that every follower crosses and none stands on the deck
  longer than a state step can last. And C03 M03's tank, 190 m off, never closed on a crippled
  transport creeping at 0.25 m/s from rest; it hunts from 120 m (`b4166a1`).

The coordinator re-read the turret lock's write (`Control.dll:0x10031a38`–`0x10031a4b`), the three
render calls to slot 8 and slot 8 itself, `0x10040f52`'s compare, the Wizard's rounding and segment
time, and the local path's calls into `Behavior.dll:0x10022540`, and counted the 801 states again
(1689 states in all by its count, against the branch's 1690). It corrected a comment still giving 16
pods. The merged tree passed every check: 405 tests, 1160 of 1160 checks, 817 engine tests and
430 install tests, with `ruff` and `rustfmt` clean.

The twenty-second round was worked on **2026-12-17** on twelve stand-ins of the drawing: eight of
*Sky and rendering*'s nine, all but camouflage's, and four of *Effects and sound*'s that are drawn. Four
branches, each owning whole docs or whole sections:
- the water and its mirror: the liquid's draw, what the mirror holds, a liquid's microtexture
  (docs/03's water sections);
- what lies on the ground under a building or a robot: a building made in play, a footing's light,
  a robot's shadow (docs/03's insertion sections, docs/07's shadow);
- how a material's track and a sprite's page reach the device: the start stamp, an effect sprite's
  cell, the 2D layer's stage sets ([07-objects](docs/07-objects.md)'s material sections,
  [35-hud](docs/35-hud.md));
- the effects' lights, lumps and streams ([11-effects](docs/11-effects.md)).

**Nine closed and three narrowed**: the liquid's draw to which reflection mode the recordings' machine
ran, the robot's shadow to how its cell is laid and blended, and the type-10 lump to its tumble, its
fall's clock and whose lights light it. Two remainders are queued, whether the mirror ever shows a
bit-8 sprite and what a footing face's uninitialised UV pair holds, and the queue goes from 72 lines
to 65.

**Four negatives carry controls.** Nothing calls the material manager's slot 4, and the control is the
same searches for slots 3 and 5, which find `CShade`'s three calls. No store in `Terrain.dll` clears a
face's `0x200`, and the control is the same sweep finding the insertion's two `or …,0x80`. No shipped
material is drawn in mode 3, and the control is the scan that finds `DEFL_G`'s name in `Material.lib`
finding `HLP_RAY_R` in `static.rlb`. And the count that finds `0x200` on all 275,882 landscape faces
finds `0x004`, `0x008` and `0x2000` on 32,450, 3,630 and 6,102.

**The engine changed in eight places**:
- the water's mirror draws the sky's three layers and the liquid itself, a tenth of it over nine
  tenths of what it mirrors, where it had drawn the gradient alone and left the water out;
- a liquid drawn without its reflection takes its twin, `WATER_M` or `ENV_NLAVA_M`, doubled over it;
- a building made in play cuts the drawn landscape and lays its footing as each one is made, and as
  a load brings it back;
- a footing corner takes the unit sum of the normals of the faces that share its record, tile by tile;
- a type-10 lump's corners are lit once, at its first draw, through the shade's lighter, by its table
  vertex made unit;
- a stream particle's matrix is orthonormal and carries no scale, and a point light's disc is laid
  over the footings' bands too;
- an effect sprite shows the ambient its track glides to between two keys, and a material's phase is
  cut to whole milliseconds;
- the interface's pages are sampled linearly, each sprite held to its own cell.

Eight rows leave the unknown stand-ins, 34 to 26, and the *Read since* table goes from 49 to 51: the
landscape's disc over the cut faces, and a model's track start, which the coordinator moved there,
the material branch having read it and left it among the unknown.

**Seven premises were corrected**, each where it stands:
- The microtexture line's "within 260 units of the eye, at an alpha of at most 0.3" (queued
  2026-12-13) is the ground's own passes on a device without phase 9; a liquid's is one item, whole.
- docs/03's table had `CShade+0x1930` at translate index 1, mode 4; it is index 4, mode 5,
  `DESTCOLOR`/`SRCCOLOR`.
- The mirror's stand-in of 2026-12-05 kept the water out because, drawn as read, it hid what it
  mirrored; the cell draw's own write of 0.1 and mode 4 for the mirror's camera lets the image through.
- The footing's line of 2026-12-13 had a corner's zero normal leave the band at the scene colour; the
  insertion fills every zero in from the faces at the corner. And docs/03 had the builder match
  corners by height; it matches by the UV words and the blend.
- The stream matrix's read of 2026-10-03 took `g_FastProc`'s `+0x98` for a length; it normalises in
  place and returns the length.
- The start stamp's setter is the manager's slot 4, not slot 10.
- The made-in-play stand-in drew a made building "without a lightmap"; node models carry their page.

**The merged tree needed three hand merges**, none of them caught by a branch alone: the materials
branch's glided looks and the effects branch's lit lumps both rewrote the look table's build in
`fx.rs`, merged as the effects branch's `Look::of` with a white ambient for the glides; the lump quad's
tint took the sprite's colour once, as the materials branch multiplies it in, over the effects branch's
per-corner shading; and the effects branch's new scene test built a `Sprite` without the materials
branch's `colour`. The ground branch's report also answered a line in docs/11 the effects branch
owned, `0x10051020`'s caller, which that branch struck before it landed.

The coordinator re-read the mirror liquid's 0.1 (`0x3dcccccd` at `Terrain.dll:0x100447d9`) and its
mode 4, the footing normal's pack by 127.0 (`0x1009a1ec`), the material manager's vtable with
`0x10003ae0` in slot 4, and `Ngi32.dll:0x10024a50`'s reciprocal square root. The merged tree passed
every check: 405 tests, 1166 of 1166 checks, 831 engine tests and 434 install tests, with
`ruff`, `rustfmt` and `clippy` clean.

The round also timed its commands, to find where an agent's hour goes. Each branch took 38 to 51
minutes. Of the four transcripts' 2.9 hours, commands held 19% and the model the rest, with no idle
gap over a minute; the one long command was `openparkan verify`, 3.7 to 4.6 minutes with four branches
running and 3.9 alone, all of it on one core (225 s of CPU in 232 s). Cold builds took 27 to 56 s, and
filtered install tests 17 to 112 s; the whole install suite took 10.1 minutes, 9.2 of them in one
binary of 385 tests.

The twenty-third round was worked on **2026-12-18** on all twelve of *Sky and rendering*'s lines,
four of them stand-ins. Four branches, each owning one doc:
- the water and the ground's faces: the recordings' reflection mode, a bit-8 sprite in the mirror,
  a footing face's second UV pair ([03-terrain](docs/03-terrain.md));
- what a machine wears and casts: camouflage's remainders, a loaded game's emblems, a robot's shadow
  ([07-objects](docs/07-objects.md));
- what light does to a surface: the landscape's answer to an attach, C03 M02's roofs and mine glow,
  the prologue's ground ([11-effects](docs/11-effects.md));
- the lit colour, the fog and the scene floor: a scaled object's light, the pod room's panel figure,
  C02 M03's briefing plant ([10-sky](docs/10-sky.md)).

**Eleven closed and one narrowed**: camouflage, to what draws the hero's back dark and which of two
setters puts it out in the bunker's shaft. Four remainders are queued: the lake's brightness under
`REFLECTION`, what the mirror's answer to a bit-8 sprite does to the scene's own draw, the prologue's
sky, and the shadow's four smaller unknowns. The queue goes from 65 lines to 58.

**Six negatives carry controls.** None of the 1978 effects the placed buildings, trees and stones of
the 11 liquid missions start carries bit 8, and the control is the units of the same missions, 141 of
whose 670 do. No attach but the ground contact's names a node, and the control is the sweep finding
the two attaches already read. No matrix a unit's control is handed has an axis longer than 1, and
the control is the frame itself, where a scale left in the normal would draw C02 M03's leaf
(89, 98, 6) against the recording's (54, 64, 5). The backpack patch is none of the 37 see-through
batches. Neither the bunker's pod nor its capture puts camouflage out, and the control is the Small
Generator's capture at its pod in "Tricky Tellus mission 2", the lamp lit throughout. And no load
comes before Part 6's captured warbot, and the control is the same brightness measure finding Part
2's quick load.

**The engine changed in four places**, and three more tests pin it where it was right:
- a robot casts its own silhouette on the ground, where no object cast one;
- the water sheet is struck from either side, so a line from under a lake stops on it;
- a sky stamp is scaled in 32 bits, as the game scales it, so the two 24-hour skies' late keyframes
  wrap, and C01 M01's briefing has its second sun, low and setting;
- a screenshot is the window's picture, every alpha 255.
The tests pin C03 M02's roofs under the deflectors' blue light, the camouflaged hero's flat panel
figure in the pod room, and C02 M03's plant fogged into the sky. The unknown stand-ins go from 26 to
25, the mirror's bit-8 row leaving it, and *Read since* from 51 to 54: the mirror's sprite, which
waits on explosions filed on their object's manager; a footing corner's sharing, marked again; and a
lamp's push on a shadow.

**Six premises were corrected**, each where it stands:
- The closing of 2026-12-17 had a footing corner share its record with every face of its tile at its
  place; the match compares the uninitialised pair at `+0x18` too, so within a tile first corners
  share with first, second with second and an apex with none, and the engine's sums are a stand-in
  again.
- The entry of 2026-11-10 and docs/10 had the two 24-hour skies' 24:00 stop never fire, and their
  second sun start find no stop; the stamps wrap, the stop fires at 10:11:29, and every shipped start
  finds its stop.
- The twentieth round had nothing read carry a colour from a unit's floor, and left the panel
  figure's dimming to a device stage after the lighter; under camouflage the floor's material is the
  batch's, the dimming is inside the lighter, and the render that lit the figure the same everywhere
  had camouflage off.
- The sighting of 2026-10-31 had the engine draw C02 M03's plant pale white; the engine fogged it as
  the game does, and the screenshot wrote the frame's alpha, which a viewer laid over white. A
  picture the engine wrote before `21e0ac9` can show what the window never drew, wherever it was
  looked at rather than measured by its colour channels.
- The narrowing of 2026-12-17 left Mission 01's soft, streaked lake leaning to `REFLECTION_SHIFTED`;
  the same recording mirrors the hero's rounds bursting on a target, which only `REFLECTION` takes.
- The queue had camouflage put out at the bunker's pod; it goes out in the shaft below, 15 s before
  the capture. And docs/11 had Part 6's briefing 42.7 s into the recording; it is 42.4 ± 0.1.

**The branches landed with no hand merge**, each rebasing cleanly onto the one before, though three of
them touched `parkan-render`'s `lib.rs` and two `engine/README.md`'s tables. The effects branch wrote
one paragraph and three one-sentence corrections into docs/10, the sky branch's, on the keyframe
clock, which the sky branch did not touch.

The coordinator re-read the shade's dot product into the shadow block's ambient alpha (`+0x15b4`),
the `and ecx, 8` that turns the landscape's test two-sided (`Terrain.dll:0x1001dd59`) with the new
check's 3630 of 3630, the `imul` and unsigned `div` of the sky's stamp (`0x1006d545`–`0x1006d553`)
with 20:00 coming out at 06:11:29, and `IControl` slot 12's three stores by kind. The merged tree passed every check: 406 tests, 1167 of 1167 checks
and 1282 engine tests, 1206 in `quick` in 26 s, the other 63 slow ones in 213 s and `winnable::`'s 13
in 557 s beside them, with `ruff` and `rustfmt` clean. Clippy 1.100 refused the opaque pass's
`chunks_exact_mut(4)`, a lint 1.98 does not have, and the coordinator wrote it and its test's
`chunks_exact(4)` as `as_chunks`, as the engine does elsewhere; clippy 1.98, the workspace's floor,
run in a container as the CI runs it, was clean too.

The round kept `winnable::` from its agents, which no tier they ran reaches, and played it once on the
merged tree: 557 s at a 5.7 GB peak, against 476 s and 4.9 GB alone the day before, with `slow`,
`verify`, `quick` and clippy running beside it; the peak was not followed. The branches took 44, 44, 49 and 63 minutes, the last waiting on two passes of ffmpeg
over 7.8 minutes of Part 6 at 4K, 2 minutes each. An agent's longest commands were a cold release build,
59 to 68 s, `suite.py changed`, 74 to 110 s, and `slow saves::`, 127 to 170 s, mostly building the
workspace's test binaries.

The twenty-fourth round was worked on **2026-12-18** on every line of two sections, *Turrets,
weapons and camera* and *AI, scripts, packages and economy*: 21, ten of them stand-ins. Four
branches, each owning whole docs:
- damage and ownership: a building's damage as remembered, the round that killed the hero in C02
  M04's Light Tower, a blast on a round's other nodes, repair after the burn, a knocked-off part's
  flight and the refit's dock pick ([26-damage](docs/26-damage.md), [27-ownership](docs/27-ownership.md),
  [13-control](docs/13-control.md));
- weapons, turrets and the HUD: the fire line's angle routine and report codes, the guided lock's
  point, world class 2, the reticle's dot and the view lights ([29-weapons](docs/29-weapons.md),
  [30-turrets](docs/30-turrets.md), [35-hud](docs/35-hud.md), [37-designer](docs/37-designer.md));
- the AI's scripts: the single missions' towers, function 11's counts after a load, a `varset.var`
  default, the formula parser's four flagged operators and the recorded game's `AI_*` designs
  ([15-behaviour](docs/15-behaviour.md));
- the economy and the missions as the engine plays them: Ballen's Crossing's L-2f, C04 M02's
  landing flyer, a researched design built, a built mine's order 10 and an animal's turret
  ([16-research](docs/16-research.md), [23-economy](docs/23-economy.md),
  [31-packages](docs/31-packages.md), [34-progression](docs/34-progression.md)).

**Fifteen closed, one of them stale, and six stayed**, rewritten to say what is left: the raider's
swing across its aim, the valley tower's own loss and a burnt-out generator's teleport, which round
killed the hero, how an animal's gun aims, the `AI_*` designs, and what held C04 M02's capturer 66
m out. Three remainders are queued: whether a round's knocked-off node stays drawn, the rest of a
SuperAI made anew at a load, and function 40, where a clan's next mine goes. The queue goes from 58
lines to 46. **World class 2 had been closed on 2026-09-28** with the construction sphere's
remainder and its queue line never moved; the round found it already answered and added nothing.

**The single missions' enemies now build and defend.** `scream`'s upgrade loop ends at function
58's `ERROR`, function 18 puts the tower it wants on a spiral about the base, and the base radius,
100 past the farthest building inside 700 and taken at every takt's head, gives function 47 the
radius its margin is added to; the four scripts that pass it a margin of 0 never defended their
base. The same radius moved **C04 M02**: the hero on generator 14's pod stands inside clan 2's
defence, 579 + 80, and the clan sends its one free bot at him where it sent a capturer, so the
long `winnable::` run won the mission in 1148.6 s of play, against 1 h 49 min before, one capturer
hunted down where there had been a stream of them.

**Three negatives carry controls.** Nothing reads the refit pick's timer at `+0x28`: none of the 30
calls to the module's timer check is handed it, against the same sweep finding the radar module's
and the interrupt gate's timers at `+0x28` of their own objects. Nothing but the sender and the
constructor writes the repair latch `+0xaf`, nor a word over `+0x47c`–`+0x47f`, against the sweep
finding those two. And none of the 231 shipped `varset.var` defaults tells the C runtime's readings
from the engine's old ones, 100 hex, 66 zero and 34 decimal `DWORD`s and 31 floats, while the
runtime's octal, partial and overflowing readings, in the engine's own tests, do.

**The engine changed in twelve places**: a turret traces from its rest through the read angle
routine; a gun's report is the word its takt last stored; the guided lock closes on its target's
origin; an animal's channels pose its own mesh, the body on its state; a repair the burn switched
off stays off until a task starts; a knocked-off part flies as read, and a dead unit waits for its
parts to land; a blast that ends a round's other node knocks it off for good; a refitted unit walks
off only where the walker's search finds a way; functions 58 and 18, the base radius and function
47's margin; a load counts function 11's buildings again; a `varset.var` default goes through the C
runtime; and a formula is the game's shunting-yard in 4-byte floats. It was right on six: the
reticle's dot, both view-light reads, a mine's order 10, a researched design built once a mind is
free, the L-2f on Ballen's Crossing, and the valley tower not repairing after its turret (no
longer shown, the thirtieth round found: the panel's arc falls from 1295.4 s, its hull near half,
so the turret's absence does not say). The
unknown stand-ins go from 25 to 16: the angle routine, the report codes' two rows, the lock's point,
the knocked-off part, the mine's order 10, repair after the burn, the refit's walk-off, a `varset.var`
default and the four flagged operators leave, the animal's row comes down to its aim, and the blast's
asks only how a knocked-off node is drawn. *Read since* goes from 54 to 55 with the trace's lead on a
moving target (`Control.dll:0x10028933`), read in docs/29 long since, which the weapons branch saw the
engine does not take and nothing marked; *Settled* from 14 to 17, with function 18's ring of recent
sites timed on the game's clock where the game's is `timeGetTime`, a `BOOL` default neither `TRUE`
nor `FALSE`, and a formula the game could not evaluate, which the engine refuses at load.

**Five premises were corrected**, each where it stands:
- The twentieth round had the engine's L-2f stop about 100 m short of C02 M02's enemy; it is shot
  down there, 117.5 m short, by a `23tower`'s missile on a shield sector the patrol had emptied, as
  the read would have it. (The twenty-fifth round's Wizard dt moved the figure: 45.2 m short, at 17.3 s.)
- The queue had `Enm2`'s store still unmarked at 900 s with no build after its research; that was
  the engine's factory copy of the design bytes, synced from the book only at a build order. In the
  game they are one record, and the clan builds the researched design once a mind is free.
- docs/35 had a locked gun's share stop just short of 1; slot 10 runs after the wake that takes the
  lock to 0, so it reaches 1, and a locked gun's corners stand in full green.
- docs/15's table had function 47 look for an enemy within its range of the base, which the engine
  measured from the clan's centre alone; the range is a margin on the base radius, 100 past the
  farthest building inside 700.
- The missions branch's own figures for C04 M02's capturer, 42 takes and a stall by the pod to 630
  s, were measured on an engine without the base radius; the scripts branch measured them again on
  the merged tree, and docs/31 carries both, the first struck.

**The merged tree failed three install tests that no branch had failed**, and two branches went back
once each. The missions branch's C04 M02 test, a capturer landing by the generator's pod while the
hero stands on it, no longer found a capturer: the scripts branch's base radius puts the hero there
inside clan 2's defence, and the scripts agent rewrote the test to pin that, keeping the walk in
that is never timed out in a unit test of its own. The saves test of parts in flight waited for a
flight that never came: its helper killed nodes with no hit, and as the damage branch read, only a
hit offers a node to the knock-off; the helper strikes them with a blast now. And C03 M02's raid
fell outside its spans, one pair lost and the next landing with the raider 293 m off: the missions
and weapons branches together had moved the raider's stream, and the damage agent measured the 24
draws again, 8 landing and 16 losing one where there had been 7 and 17. The coordinator first laid
the raid on the damage branch; that agent's own runs, its four engine commits taken out together
and one by one, put it on the other two. `engine/README.md`'s stand-in table conflicted five times
as the branches rebased, each a row two branches had both closed or both rewritten, and one
install test file once, two tests added at its end.

The coordinator re-read the mine's order 10 and the `push 2` before order 18 (`iron3d.dll:0x10032e42`,
`Behavior.dll:0x1001e02c`), the guided lock's three loads (`iron3d.dll:0x1009ce4c`–`0x1009ce55`),
`+0xaf`'s two writers and `StartTask`'s call at `0x10034976`, the `strtoul` and `atol` wrappers
(`ai.dll:0x10020fe0`, `0x10020c70`), and the base radius's `fadd` of 100.0 at `ai.dll:0x100067ca`.

The merged tree passed every check: 406 tests and 1167 of 1167 checks, and 1308 engine tests, 1232
in `quick` in 27 s, the other 63 slow ones in 209 s at a 2.9 GB peak, and `winnable::`'s 13, run once
on the merged tree, in 153 s at 1.8 GB, against 557 s and 5.7 GB the day before. The fall is C04
M02's long run, won in 1148.6 s of play where it took 1 h 49 min; that the peak the twenty-third
round saw and did not follow grows with the play's length is *inferred* from it, and not followed. `rustfmt`, `ruff` and clippy 1.100 were clean,
and clippy 1.98, the workspace's floor, with `-D warnings` in a container as the CI runs it. The
branches took 56, 56, 60 and 60 minutes.

The twenty-fifth round was worked on **2026-12-18** on every line of three sections, *Mission
progression*, *Motion, ground and controls* and *C03 Mission 02, The Convoy*: 21, twelve of them
stand-ins. Four branches, each owning whole docs:
- the progression: message 6, a dead unit in its route, `AddOrder`'s float test, the ambient
  variations' night, the order sound names are looked up in, and a message heard before
  ([34-progression](docs/34-progression.md), [15-behaviour](docs/15-behaviour.md),
  [20-resources](docs/20-resources.md));
- how things walk: the tushkan in its stand anchor, the local path, the hull's turn and Mission 03's
  transport at its places ([24-motion](docs/24-motion.md), [23-economy](docs/23-economy.md));
- collision, the player's tick and two screens: `CBuilding`'s cell walk, a pod's canopy, the life
  update of the unit the player looks out of, the keys in a briefing and the help screen's *Controls*
  page ([28-chassis](docs/28-chassis.md), [13-control](docs/13-control.md),
  [21-briefing](docs/21-briefing.md), [35-hud](docs/35-hud.md), and two sections of docs/24);
- *The Convoy* set against Parts 6, 6.5 and 3: the second raid's warning, the Light Tower's shield, the
  sparkles, the effect light, the builder's upgrade and Campaign 02's Outpost
  ([26-damage](docs/26-damage.md), [32-builder](docs/32-builder.md), [10-sky](docs/10-sky.md),
  [playthrough-feedback](playthrough-feedback/feedback.md)).

**Fourteen closed and seven stayed**, rewritten to say what is left: the walking animals' heights,
the local path's areals, what holds a mover at a door the cell walk leaves out, the canopy, whether
*The Convoy*'s unit 14 was dead or only held, an engine frame of the stars about a shot, and the effect
light, the one line not advanced. Four remainders are queued: the rest of Mission 03's transport
round, the callers of `IControl` slot 8 not followed, what a mouse button does in a briefing, and
whether the resource manager's match ignores case. The queue goes from 46 lines to 36.

**Five negatives carry controls.** No script can see message 6: `dCurrentSender`'s value is read only
in `Fort_Captured`, 23 calls in 14 scripts, each straight after its own write, against `c2m3e`'s three
switches that take its index. No shipped sound name turns on the lookup order: the missions bind 415
and none twice, against `ui/game_resources.cfg` and `ui/menu_resources.cfg`, which the same count finds
binding 3 names both. Nothing in `ArealMap.dll` takes a dead unit out of a route but slot 18 at its
deletion, against the sweep finding the report's own removal at `0x1001fbaa`. Nothing but the control
system's setter stores the player's countdown at a shifted offset, against the same sweep finding the
node table `+0x55c` at `+0x558` and `+0x54c`. And no recording on hand takes a Small Mine at its pod,
against the panel OCR that finds a *Small Mine* in Part 6.5 at 3:54 and a *Medium Mine* in Part 6 at
65:24.

**The engine changed in ten places**: a shield's flash is loaded with the play, so it is drawn from
the first hit; a dead unit stays in its route until it is deleted; a Tiny Tower is refused every order,
and function 15's order is held at its unit's head from the call on; night for the ambient variations
is the atmosphere's test, the moon up or the sun dim; `ui/game_resources.cfg` is asked first; a message
heard before is a box with a footer, not a joined line; the Wizard's dt is the machine's last state
step; a transport's task runs on its unit's takt; the unit the player looks out of runs its life update
and power tick every tick; and the help screen's keys stand at x 265, under the three frequently used.
It was right on five: message 6, the keys in a briefing, the builder's upgrade, the Outpost's colours,
and the second raid falling silent for a lost raider, now pinned. The unknown stand-ins go from 16 to
10: the dead unit's routes, the lookup order, the night flag, `AddOrder`'s float test, the help screen
and the two strings leave, and the briefing's row comes down to a mouse button. *Read since* goes from
55 to 58: `AddOrder`'s two refusals not built and the ambient picker's two words come over from the
first table, and two new rows, the planner reading the step's turn as a rate where the game reads a
fraction, which strands C02 M03's capturer 55 m short of its pod, and the help screen's four sets; the
player's tick row leaves it. *Settled* stays at 17.

**Six premises were corrected**, each where it stands:
- The twenty-fourth round had Ballen's Crossing's L-2f shot down 117.5 m short at 14.0 s. The figure
  was the engine's of that morning: with the Wizard's dt the machine's step, the same missile brings it
  down 45.2 m short at 17.3 s. docs/34 and the three entries here carry both.
- The queue had the engine playing the Light Tower's shield flash. It played it and drew nothing, ever:
  the flash's effect was loaded at its first hit, after the frame's looks were resolved.
- docs/34 had message 6 the behaviour sends itself; it goes to its clan's SuperAI and to `iron3d.dll`.
- The queue and the engine had strings 6170 and 6223 joined on one line; they are a box's body and its
  footer, under the message's own sender.
- The hull-turn line offered two answers, an overshoot or a piece of the read missing; the piece was
  the Wizard's dt, the machine's last step and not the frame.
- docs/13 had the life update's jitter drawn once an update; it is drawn at every tick.

The coordinator re-read property 101's push and the step's two `fst`s to `+0xf0`, which the index's
field query had not listed (it lists no x87 store), `AddOrder`'s ask for value 2 and its `fcomp`
against 0, the atmosphere's 1.1 (`Terrain.dll:0x10070747`), function 15's 5 for no object
(`ai.dll:0x10008376`), the help pair's `add ecx, 0xfa` and the bindings' state-5 return.

**The merged tree failed two `winnable::` missions**, both moved by the walking branch's step dt; the
coordinator bisected each to it, passing at the progression branch's tip and failing at the walking
branch's, and that agent went back once. Neither change is the engine's. In C05 M01's loss the monster,
`51_alien`, turning at 0.31 rad/s, opens each walk from rest with a turn on the spot of 2A ÷ its rate,
up to 20 s (`Behavior.dll:0x1003a989`), while its attack on a building picks a fresh point every 5 to
14 s (`0x10027783`). Timed by the step it comes to rest at its points and is re-picked there, and the
player's three transformers shot it down at about 240 s with the generator at 94%, where under the
frame's dt it destroyed the generator 108 s after it was sent; that the game's would stall so is
*derived*. The test has the player shut the transformers down as they are made now, and the generator
falls some 72 s after the monster is sent. In C04 M01 on hard the last monster, `41_mons`, a flyer,
keeps moving between its points 42 to 173 m up, and from 150 m the neutral warbot's fire took 26,000
of its 75,000 in 40 rounds; the hunt on hard closes to 80 m.

The merged tree passed every check: 406 tests and 1169 of 1169 checks, and the engine's 1244 tests in
`quick`, run beside the other two tiers in 208 s, its 62 slow ones in 533 s at a 2.3 GB peak, and
`winnable::`'s 13, run again once the two had changed, in 210 s at a 1.3 GB peak. `rustfmt`, `ruff` and
clippy 1.100 were clean, and clippy 1.98 with `-D warnings` in a container as the CI runs it. The
branches took 73, 79, 80 and 93 minutes, and the walking agent 32 more for the two missions.

The twenty-sixth round was worked on **2026-12-18** on every line of four sections, *Sky and
rendering*, *Effects and sound*, *Turrets, weapons and camera* and *Motion, ground and controls*: 21,
eight of them stand-ins. One, *lasers, Tesla guns and flamers make no shot sound*, was found stale as
the batch was picked, answered by `6bfb65b` three hours after the eighteenth round's record queued it,
and the coordinator closed it; *The Convoy*'s effect light went to the effects branch in its place.
Four branches, each owning whole docs:
- the sky: camouflage, a robot's shadow, the lake under `REFLECTION`, the mirror's answer to the
  scene, and the prologue's sky ([07-objects](docs/07-objects.md), [03-terrain](docs/03-terrain.md),
  [10-sky](docs/10-sky.md));
- effects and sound: the type-10 lump, *seen*, the hero's breath, the volcano's flame and the effect
  light ([11-effects](docs/11-effects.md));
- turrets and weapons: the raider over the rise, a building's damage, the round that killed the hero
  in C02 M04's valley tower, an animal's gun and a blown round's knocked-off nodes
  ([26-damage](docs/26-damage.md), [29-weapons](docs/29-weapons.md), [30-turrets](docs/30-turrets.md),
  and docs/34's medusas);
- motion: the walking animals' heights, the local path, a mover at a shut door, the player's
  countdown, the canopy and Mission 03's transport ([24-motion](docs/24-motion.md),
  [28-chassis](docs/28-chassis.md), [23-economy](docs/23-economy.md)).

**Nine closed and twelve stayed**, rewritten to say what is left; three of the twelve were not
advanced, camouflage, the lump and the effect light. Three closed lines leave a remainder in their
place, the breath (whether it stays silent, the player's to say), what turns an animal's body, and a
burnt-out generator's teleport; two more are queued, a lamp whose reflection falls on the water and
whether the engine's cockpit counts the briefing on the sky's clock. The queue goes from 36 lines to
32.

**Five negatives carry controls.** The hero's breath cannot be heard in Mission 01's recording at the
gain its effects reach it with, mixed in whole, by six detectors and a seventh that follows the loop,
against that seventh finding it at the voices' level. Nothing but the two renders' reaches a control
system's countdown among 80 two-word calls through `+0x20`, against the same sweep placing the other
78 on their receivers. Nothing on the map comes within 50 m of Mission 03's transport while it stands
short of the storage, against the same tracking finding five other marks, the nearest 56 m off; and
none of the engine's 24 walks to the storage rests between 4 and 40 m of its exit, against each
resting at its approach 3 m beyond it. No other nebula fits the prologue's sky as closely as
`NEBULA_1` turned, against the engine's own frame, which samples back to within 6 levels (slid, the
twenty-seventh round found, and not turned).

**The engine changed in seven places**: a robot's shadow is cast about the agent's sphere, on every
face of the squares under a large robot but a bed's, from the page's own cells, and not from a
building's guns; a sound stands where its block puts it in its frame, the breath 3 m under the mouth;
a blown round draws its knocked-off nodes riding on with it; an animal's turret is traced as any
turret is; the walker raises the walking animals' points 45 to 95 m; a mover's pair walks a
building's cells and the push-out holds it at a shut door the walk leaves out; and a waypoint and an
exit's approach carry the areal the walk leaves. It was right on four: the valley tower's repair
(not shown after all, the thirtieth round found), the
countdown, the prologue's sky as read (wrong after all, the twenty-seventh round found: its layers
slide), and the raider, whose swing is late and not wrong (neither, the twenty-eighth round found: it
swings where the game's does, and its first pair leaves early; nor early, the twenty-ninth found, the
recording's launch being one of the engine's draws). The unknown
stand-ins go from 10 to 7: the shadow, the knocked-off node and the walkers' heights leave, the
breath's row now rests on the player's account alone, and the animal's row comes down to what turns
its body. *Read since* goes from 58 to 57, the door's row leaving and the mirror's growing; *Settled*
from 17 to 18, with the order of a frame's twenty shadows, which is the allocator's.

**Seven premises were corrected**, each where it stands:
- The twenty-fourth round had the plateau tower's turret and guns at "about 5%" of `mtow02`; it counted
  the hull alone and left the radar dish out. The tower loses 7.2%, the valley tower 8.3%.
- The twenty-fourth round's entry and docs/29 had C03 M02's animals keeping the nudge, their two yaw
  points in one place; only the two spiders' are, and all five are traced since.
- The twenty-fifth round *derived* that a bit-8 sprite the mirrored eye cannot see is drawn in neither
  the mirror nor the scene; the scene draws it, depth-tested, and only a `0x400` beacon is lost.
- The check of 2026-09-15 mixed the breath into Mission 01's recording at the voices' level and found
  it nowhere; effects reach that recording 6.6 dB lower, where even whole it cannot be found, so the
  recording never showed it absent.
- The volcano's line had the engine's flame flickering three times the recording's, with almost
  nothing at 12.5 Hz in the recording; at a matched hour it is 1.3 times, and the recording carries a
  line at 12.46 Hz with 38 % of its width's power.
- The twenty-fifth round had Mission 03's stand 1.9 s, 20 m short, at 387.3–389.2 s; read again at ten
  frames a second it is about 2 s, 26 m short, at 387.6–389.6 s. docs/23 and the entry carry both.
- The prologue's sky was queued as a colour; it is where the nebula sits, turned about 21° and drawn
  in toward the apex. *Corrected by the twenty-seventh round*: it is slid along its diagonal, the
  layers drifting on the sky's clock, and the turn was that slide seen through a thin arc of sky.

The twenty-fifth round counted 86 two-word calls through `+0x20` and this one 80, by the pushes since
the last call, jump or return; the counts differ by their rule, and this round's were each followed.
The walking animals' two blockers of 2026-12-15, C04 M01's hard fight and two quick loads on C03 M02,
do not come back on today's engine, and what made them is not followed.

The coordinator re-read both mesh-draw loops' test of a node's flag 1, the child walk's `fld`/`fchs`
of a destroyed node's child, the tower's sums, the sound block's `+0x1c` less `+0x10`,
`0x10004d50`'s two clears, the door walk's `and edx, 8`, the pair's `or edi, 8` and a waypoint's seven
types, and corrected docs/29's line on the animals and docs/23's earlier figures for the stand.

**The merged tree passed every check**, `winnable::`'s 13 in 184 s at a 1.8 GB peak among them,
*Brute Force* on medium included: the motion agent's own copy of its flow, with the waypoints' areals,
had lost medium, the warbot's guns running dry with `41_mons` at 182,499 of 245,462, and the test's
flow did not. The engine's 62 slow tests passed in 221 s at a 2.3 GB peak, and its 1254 in `quick` once
a race in a briefing test was mended: going on from standing still moves the briefing's clock on by
the whole wait, so a reading after it could come out a few microseconds under one taken before, and
on a loaded machine did. 406 tests and 1169 of 1169 checks passed, `rustfmt` and `ruff` were clean,
and clippy 1.98 with `-D warnings` in a container as the CI runs it. The branches took 40, 48, 48 and
62 minutes.

Asked after the round, the player chose the read for the hero's breath: it sounds, 3 m under the
mouth at a third of whole, its stand-in gone, and the unknown stand-ins stand at 6 and the queue at 31.

The twenty-seventh round was worked on **2026-12-18** on 16 lines from seven sections, the player
leaving the network protocol out: four of them rows of the README's unknown stand-ins and two of its
*Read since*. None was found stale. Four branches, each owning whole docs:
- the sky: the sky's clock under the briefing, what turns the prologue's nebula, a lamp whose
  reflection falls on the water, and *The Convoy*'s sparkles ([10-sky](docs/10-sky.md),
  [03-terrain](docs/03-terrain.md));
- effects and camouflage: the type-10 lump, *seen*, the volcano's glow and camouflage
  ([11-effects](docs/11-effects.md), [07-objects](docs/07-objects.md));
- motion and turrets: the local path, the player's countdown, what turns an animal's body and a
  burnt-out generator's teleport ([24-motion](docs/24-motion.md), [28-chassis](docs/28-chassis.md),
  [34-progression](docs/34-progression.md), [27-ownership](docs/27-ownership.md));
- the AI, the briefing and the resources: a SuperAI made anew at a load, function 40, a mouse button
  in the briefing and the case of a resource's name ([15-behaviour](docs/15-behaviour.md),
  [21-briefing](docs/21-briefing.md), [20-resources](docs/20-resources.md)).

**Ten closed and six stayed**, rewritten to say what is left; one of the six, the sparkles, was not
advanced, and the volcano's line now asks what lets the recording's glow stand on the peak. Three
closed lines leave a remainder in their place: the sky's `+8` stamp, with the loading the game's
clock was taken to count and the engine's does not (nothing writes the stamp, the twenty-eighth
round found, and the slide's phase is the machine's); what a pod does with a burnt-out shell, whose clan the engine
hands its taker; and `iron3d.dll`'s game-message callback, the one caller the animal's read did not
follow. *Mission progression* has no line left. The queue goes from 31 lines to 24.

**Three negatives carry controls.** No block copy in `Control.dll` lands on a control system's
countdowns, all 277 followed, against nine that cover the window in their own pointer's terms, each
placed by what the pointer is. No name in the install is bound twice a case apart or asked in a case
it is not bound in, over 751 bindings, 916 `.cfg` values and 66 strings, against `splash`, the one
string that matches only ignoring case, found. Nothing the AI runs aims an animal's body, over every
call at `+0x10` and `+0x48` that may reach an `IControl` in its three modules, against the Wizard's
spin found by the same sweep. A fourth was looked for and is not a negative: no recording shows a
burnt-out generator, Part 10's keeping both its flames through the fight beside it.

**The engine changed in eight places**: an object's effects are drawn only from the cells the
landscape walks about the camera's eye and its far corners 700 off; the sky's three layers slide on
its clock, and the stars, drawn at last, ride the nebula's draw; an effect the water's mirror draws
is seen in the scene as the mirror answered; a walk's goal carries the areal under it; a sightless
gun spits along its barrel, and an animal's attack goes straight at its target three picks in ten,
on its own timers; a load builds every clan's SuperAI anew; function 40 answers both its passes; and
the resource manager matches a name byte for byte, the toolkit as the engine. It was right on six:
the sky's clock under the briefing, a merged part's list, the volcano's depth test and place, the
countdown, the burnt-out generator and the mouse in the briefing. The unknown stand-ins go from 6 to
4, the animal's body and the briefing's mouse leaving; *Read since* from 57 to 58, *seen*'s row
leaving and two coming in, the far plane of 700 the engine does not clip at and the order a load
refiles a SuperAI's list in, and the row of a script's other calls no longer naming function 40;
*Settled* stays at 18.

**Five premises were corrected**, each where it stands:
- The twenty-sixth round had the prologue's nebula turned about 21° and drawn in toward the apex, and
  the engine right on its sky as read; it slides, on the sky's clock, a tile along its diagonal every
  five minutes, and the turn was that slide seen through a thin arc of sky.
- docs/10 had had the stars "built and never drawn" since 2026-09-20; they are drawn, the nebula's
  second texture, which is what `ENV_STARS`'s blend bit 0 is for.
- docs/34's table had a unit filed at `0x1006058d` in a network game alone; it files a load's units
  too, the flag that skips it set only on a fresh single-player start.
- The toolkit and the engine looked a resource's name up ignoring case when the exact match failed;
  the game never does, and in this install it decided nothing.
- docs/03 had a game renderer that "would switch per cell by distance"; the switch is read, to level 1
  from three squares off the eye's.

The coordinator re-read World3D's append answering its count less one, `GetFrustum`'s near and far
taken through the prim buffer, the `repe cmpsb` of a name and its 106 callers, the animal's straight
pick against 0.3, the setter's two compares with `0xfffe`, the nebula's divide by 300000 and the
load's filing condition, and moved the agents' facts for docs they did not own into docs/34, docs/17
and docs/03.

**The merged tree passed every check but one at first.** `winnable::` passed 12 of its 13 in 225 s at
a 1.8 GB peak; *Brute Force* on easy lost its last monster. Played in release at each step of the
motion branch, the tree before it and the animal's change alone brought the flyer `41_mons` down at
397.9 and 387.4 s; with a walk's goal carrying its areal the other two monsters' fight ends at 135.6
s, not 145.6, and the hunt's 40 rounds from 150 m do not bring the flyer down. The test hunts it
from 80 m now whichever level leaves it, as it did on hard, and all three levels pass. The same test
plays differently built for debug and for release, two of the three monsters down at 125.6 s against
165.6 s before the motion branch, which is not followed. The engine's 62 slow tests passed in 270 s
at a 2.7 GB peak and its 1269 in `quick`; 407 tests and 1172 of 1172 checks passed, `rustfmt` and
`ruff` were clean, and clippy 1.98 with `-D warnings` in a container as the CI runs it. The branches
took 36, 42, 44 and 54 minutes.

The twenty-eighth round was worked on **2026-12-18** on 16 lines from seven sections, the player
leaving the network protocol out; four of them were rows of the README's table of unknowns (the
type-10 lump, the local path, saves and the canopy). None was stale, though the oldest, what the three constructors read, was found
written almost whole in the docs of the objects themselves. Four branches, each owning whole docs:
- the sky and effects: the sky's `+8`, the lamp under the mirror, the type-10 lump and the volcano's
  peak ([10-sky](docs/10-sky.md), [03-terrain](docs/03-terrain.md), [11-effects](docs/11-effects.md));
- motion and turrets: the local path's sub-areals, the canopy, Mission 03's transport and the
  Convoy's raider ([24-motion](docs/24-motion.md), [23-economy](docs/23-economy.md),
  [29-weapons](docs/29-weapons.md));
- ownership, the AI and progression: a pod in a shell, `iron3d.dll`'s game-message callback, C04
  M02's capturer held at its landing and the Convoy's second raid
  ([27-ownership](docs/27-ownership.md), [26-damage](docs/26-damage.md),
  [34-progression](docs/34-progression.md), [31-packages](docs/31-packages.md));
- files and formats: saves, the twelve clip-less guns, the three constructors and the text-out
  callers ([17-saves](docs/17-saves.md), [19-descriptions](docs/19-descriptions.md),
  [22-settings](docs/22-settings.md), [12-rsli](docs/12-rsli.md)).

**Six closed and ten stayed**, rewritten to say what is left: the saves' line closed four of its five
parts and stays for its chunks, and the volcano's now asks only where the recording stood. Four
remainders are queued as lines of their own: which squares a building's patch lists, a new row of
unknowns; what a burnt-out shell's turret and running parts do on their nodes of 0 hit points; what
the landscape does with the managers its constructor makes; and which centred rows round across to
even. The queue goes from 24 lines to 22.

**Five negatives carry controls.** Nothing writes the sky's `+8`, none of `Terrain.dll`'s 1159 stores
to `[reg + 8]` reaching it, against the constructor's `+0xc` the same search finds. The game-message
callback turns no unit, against the Wizard's spin the same sweep finds. Nothing in the install grades
the twelve clip-less guns, against the round's letter grading the 40 other guns that fire one and the
own letter the 275 parts that are not armament. A mind list's ids are not world serials, 9 of 58
matching as such, against 32 of 58 matching as the mission's logical ids. And no recording on hand
drives a unit into a pod: the seven training and *Tricky Tellus* recordings place no Small Mine,
against the same scan finding `smine01` on four missions.

**The engine changed in five places.** A burnt-out building's pod fires and its taker gets the record
and the emblem, the owner word staying `0xfffe` (`Play::shell_clans`), where the engine handed the
shell its taker's clan (overturned by the twenty-ninth round: the pod's node copies its hull's, so a
shell's pod never opens). The water's mirror draws only after a frame whose scene met a liquid's face,
on Mission 01 after 1222 of 2328 land views, and its lamps are asked from the scene's eye in the
others (`Sight::meets_liquid`). The landscape is drawn square by square at the level the game's draw
picks (`terrain::Levels`), and C03 M01's volcano comes to the point its recording shows. A sub-areal
keeps every point its tracer passes and is measured from their mean, or from the first point drawn
about it that lies inside, which moves 1041 of 1589 sub-areals a median 12 m and every search across
a broken areal. And a row's words stand half its height less the font's height down, 6 units in
every 19-high piece, where the engine took the cell's middle. It was right on the sky's clock, the
callback, the second raider, which the engine's own play has alive and ordered on a standing bunker,
and the canopy, which nothing lowers for a unit outside.

**Seven premises were corrected**, each where it stands:
- the twenty-seventh round's loading: the 3.5 to 4.0 s the prologue measured past the briefing's camera
  was that run's phase on the machine's clock, nothing writing the `+8` it was measured from;
- the twenty-sixth round's raider: its swing is neither late nor wrong, coming at its path's corner
  within 5 m of the recording's, and its first pair leaves early, at 417.8–419.3 m where the game's
  leaves at about 405 m (corrected in turn by the twenty-ninth round: those seven plays drew the same
  two waits, and over 24 draws of the raider's own stream its first pair leaves 404.5 to 438.8 m off,
  the recording's 405 m among them);
- the canopy's *small wheeled warrior of 5.84 m*: the engine's figure of 2026-10-10; `24swele1` stands
  3.56 m today, and every tiny and small ground model the missions place stands 2.56 to 4.07 m, under
  every canopy;
- the AI state's *2000 bytes*: no state at all, 2020 bytes the writer allocates and never writes, the
  debug heap's `0xCD` in all 20;
- docs/26's *every node goes with node 0*: only every node with hit points, 221 of `fortif.rlb`'s 516
  carrying none and never damaged;
- the twenty-seventh round's volcano: the engine flattened nothing, its rounded top being level 0, and
  the pointed summit the recording shows is level 1, seen from about 20° west of where the recording
  was *inferred* to stand (and of another volcano, the thirtieth round found: at 4:19 the
  recording looks at the map's second);
- and, outside the queue, docs/35's yellow squares on the satellite map, a guess at *ore deposits*,
  are the found lodes a save keeps, and docs/22's *what a shader component is* had been read in
  docs/10 all along.

The unknown stand-ins go from 4 to 5, the patch's squares joining and the lump's row coming down to
whose lights light it; *Read since* from 58 to 59, with the lump's clocks stepped at each draw of its
instance; *Settled* from 18 to 20, with the frame rate the lump turns at and the sky's slide's phase,
both the machine's.

The coordinator re-read the capture callback's compare with the record's `+0x24`, the life change's
early return on an unchanged life, the AI state's two additions to its size, the loader's write of the
clan word, the mirror's flag and its three writers, the sky's empty slot 2, the canopy's one switch
and the sub-areal centre's caller, and moved two facts for docs the agents did not own: that a load is
what calls the sky's `SetObjectState`, into docs/10, and the flip's read into the frame rate's
*Settled* row.

**The merged tree passed every check but two at first.** `winnable::` passed 12 of its 13 in 173 s:
*Foggy Island*'s hero, hunting the generator's guard from 60 m, never brought warbot 19 down. Played
in release before the motion branch, it passed, warbot 19 taking seven rounds of eight seconds from
53.8 m where the first of the guard took two; with the sub-areals measured as read the hero's walk
ends 12 m further round, at (1614.4, 2123.3), and twelve rounds bring nothing down. The test hunts
the guard from 30 m now, the three down in 17 s, and the mission is won. And clippy 1.98 in its
container refused the level-of-detail loop indexing by its counter, which clippy 1.100 had let by; it
walks the cells level by level now, filing the same faces in the same order. The engine's 62 slow
tests passed in 220 s and its 1282 in `quick`; 409 tests and 1178 of 1178 checks passed, `rustfmt`
and `ruff` were clean, and clippy 1.98 with `-D warnings`. The branches took 39, 41, 45 and 57
minutes.
The twenty-ninth round was worked on **2026-12-20** on all 21 lines but the network protocol, which
the player left out; five were rows of the README's table of unknowns (the patch's squares, the
type-10 lump, the local path, saves and the canopy). None was stale, the queue having been set
against the engine two days before. Four branches, each owning whole docs:
- the sky, the water and the ground's draw: camouflage, the lake's red, the lamp under the mirror, the
  patch's squares and the landscape's managers ([07-objects](docs/07-objects.md),
  [03-terrain](docs/03-terrain.md), [22-settings](docs/22-settings.md));
- effects and the screen: the type-10 lump, the volcano's place, the sparkles, the effect light, the
  text box and `data.tma`'s word ([11-effects](docs/11-effects.md), [10-sky](docs/10-sky.md),
  [12-rsli](docs/12-rsli.md), [04-missions](docs/04-missions.md));
- motion and the AI: the local path, the canopy, Mission 03's transport, the `AI_*` designs and C04
  M02's capturer ([24-motion](docs/24-motion.md), [08-arealmap](docs/08-arealmap.md),
  [23-economy](docs/23-economy.md), [15-behaviour](docs/15-behaviour.md),
  [31-packages](docs/31-packages.md));
- combat, the Convoy and the saves: the raider, the hero's death in C02 M04, a shell's nodes of 0 hit
  points, the second raid and the saves' chunks ([29-weapons](docs/29-weapons.md),
  [26-damage](docs/26-damage.md), [27-ownership](docs/27-ownership.md), [17-saves](docs/17-saves.md)).

**Nine closed and twelve stayed**, rewritten to say what is left. Closed: which squares a building's
patch lists, what the landscape does with its managers, the type-10 lump, the text box, `data.tma`'s
word, the raider's launch, a shell's nodes of 0 hit points, the `AI_*` designs and C04 M02's capturer,
the last not reproduced. Two remainders are queued as lines of their own: how the game rounds at a
square's edge when the patch asks of a square a face only touches, and what a walker waits for at a
door whose node is gone, a new row of unknowns. Three did not move: the lamp under the mirror, the
hero's death in C02 M04 and the second raid. The queue goes from 22 lines to 15.

**Six negatives carry controls.** Nothing in the read moves the lake's red alone (nor need it,
the thirtieth round found: the 0.9 was measured in a frame a dummy's explosion lit), every term of the
sum checked — the material's specular, the textures' channels, the blend, the fog and the mirror's
sky — and the green the same fog would move is the control. `ArealMap.dll`'s `rand()` is never seeded,
its state having only the routine's two references, against `Terrain.dll`'s and `iron3d.dll`'s, which
have a third, their `srand`. The game never draws `splash5`, no file but the effect library naming the
six effects that wear it, against `exp_b_bul`, `gunf_builder` and `hero_prifle` found where they are
named. No node outside `fortif.rlb`'s 221 of 0 hit points carries the loader's statuses 4 or 8, 0 of
the install's other 1,691. No recording names a stored design, the one design screen naming parts,
*the control*, and the design only by its class. And no single-threshold rule over 19 counts of a
`data.tma` gives its word on more than 28 of 29 missions.

**The engine changed in seven places.** A building's nodes of 0 hit points take no hit and copy their
parents' fraction or stage, so a building's interior goes with its hull at half its life, a shell's
doors, pods and masts stop, and a shell's pod never opens. A walker's local path makes for the corner
of a contour its start sees past (`local.rs`), as `Behavior.dll`'s generator does, and an areal whose
record's centre lies outside it is measured from the point the map's load draws inside it, 1029 of
34,662. A building's patch lists every square whose closed box one of its laid faces meets, asked in
single floats, 761 squares where the engine kept 516 (766, the thirtieth round found, the
export's edge path read). A lump falls and turns at each draw that reaches
its instance, standing still out of view and stepping twice when the mirror draws it too, and a
node's explosion's lumps take its object's own lights. A text box rounds its words' half-room to even
and a bar truncates it, at 30 sites. A headless run given a screenshot draws it, which it never had.
And an effect passes over a stream, a burst or a sound whose emitter is gone. It was right on the
landscape's managers, the raider, whose first pair leaves after its hull has come round, as the
recording's does, on 7 of 24 draws, and the capturer.

**Eight premises were corrected**, each where it stands:
- the twenty-eighth round's *a shell's pod fires*: the pod's node of 0 hit points copies its hull's
  stage, which a shell has lost, so the pod never opens and no clan takes a shell, and its engine
  change goes with it;
- the twenty-eighth round's *the raider launches early*: its seven plays stepped the walker's search
  and drew the same two waits, and over 24 draws of the raider's own stream its first pair leaves 404.5
  to 438.8 m off, the recording's 405 m among them;
- the twenty-eighth round's *inferred*, that the walk about the storage's ring holds Mission 03's
  transport: the leg in clears the ring, and the generator queues nothing on it;
- docs/24's *a corner outside the outline is logged and not moved*: the generator queues the first
  crossing, the corners between and the last, and walks again from 1 mm past it, and the twenty-eighth
  round's winding sum lacked its third term;
- the stars about a shot at 48:05, taken for `splash5`'s four-point bursts of `DUST.0`: they are
  six-rayed, as the plasma streams' cells are (thrown by every round a shield stops, the thirtieth
  round found, and the gun the player's cannon), `splash5` is never drawn, and the crash the
  twenty-seventh round met rendering it was its probe's own;
- the twenty-sixth to twenty-eighth rounds' *the outer frames never left the cockpit*: a headless run
  wrote no picture, and three rounds looked at an old one;
- the canopy's *the view leaves the cockpit at 21:47.5*: it does not, and the red stays across the
  foot of the view as the hero turns, going as he walks off the pad;
- and the patch's stand-in, every square holding a level-0 face the outer contour meets: the game asks
  its laid faces of each square's closed box, which lists 245 more.

The unknown stand-ins stay at 5: the lump's row leaves, its lights read, and the door's joins; the
patch's comes down to the rounding and the saves' to the fields left unnamed. *Read since* goes from
59 to 58, the lump's lights joining and its clocks and the loader's statuses leaving, both in the
engine; *Settled* from 20 to 19, the frame rate the lump turns at leaving now the engine turns it at
its own.

The coordinator re-read export 203's name, address and bounds and the 0.0001 the patch hands it, the
loader's tests for statuses 4 and 8 and the stage's copy of the parent's fraction and stage,
`ArealMap.dll`'s `rand()` state and the load's draw, the network list's `missions/multi.` and the text
box's halving, and relabelled `analysis/known.toml`'s `0x10019400`, the landscape's release, named
after an assertion it holds.

**The merged tree passed every check at once.** `winnable::` played its 13 missions to their ends in
216 s, the building's interior going with its hull and the walk about a contour in; the engine's 62
slow tests passed in 218 s and its 1301 in `quick`; 410 tests and 1180 of 1180 checks passed,
`rustfmt` and `ruff` were clean, and clippy 1.98 with `-D warnings`. The branches took 49, 58, 69 and
74 minutes.
The thirtieth round was worked on **2026-12-20** on all 14 lines but the network protocol, which the
player again left out, one agent to a line, the player asking that each be worked until it was
solved; the transport went with the local path, the two being one piece of `Behavior.dll`, so
thirteen branches. Five lines were the rows left in the README's table of unknowns: the square's
edge, the local path's legs, a door whose node is gone, a save's unnamed fields and the pod's canopy.
None was stale, the queue having been set against the engine that morning. Each agent was sent back
once or twice where its first report left a way untried, and a shared gate (`.cache/bin/gate`, five
heavy slots and four decoders for the whole machine) kept thirteen of them under the Mac's memory.

**Twelve closed and two stayed.** Closed: camouflage's remainders, the lake's red, the lamp under the
mirror, the square's edge, the volcano, the local path's legs, the canopy, the door whose node is
gone, the hero's death in C02 M04, a save's fields, the second raid's warning and the sparkles at
48:05. Stayed, rewritten: Mission 03's transport, its stand's mechanism found, and the effect light
on the ground, its sighting overturned and its light found elsewhere. Seven remainders are queued as
lines of their own: what lights the hero's cockpit red in Part 4, whether a burst's particle faces the
eye as a stream's does, what a round blown in the air plays, whether C02 M04's valley tower repaired,
what reads an order packet's `+8`, how C01 M02's briefing leaves its stop 5, and the red under Part
6's *MWW-24* at 48:23. The queue goes from 15 lines to 10, and **the table of unknown stand-ins is
empty** for the first time.

**The recordings were better than the queue said.** The Let's Play `.webm` Parts are 3840 × 2160 at
60 frames a second and 11 to 15 Mbit/s, ten times the `.mkv`s' rate, which is all the twenty-ninth
round looked at; and their sound was used as never before, the install's own sounds matched against
it, which named a gun, a building's explosion, a dummy's blast, a raid's message never said and a
unit's death. Five closings rest on that.

**Seven negatives carry controls.** The recording's colour lifts no red, a saturated green of the
panel decoding to the read's, and no module touches a gamma ramp, against DirectDraw 7's and
Direct3D 7's ids pushed twice each; nothing between the mirror's pass and the scene's sprites asks a
lamp again, message 28 pushed at one site against the takt's own `send(6, 1)` found the same way;
neither camouflage setter put it out in the shaft, the one search finding all three senders; no task
method reads a packet's `+8`, where it finds the limit's `+0x2c` read; Part 6.5 never says I02, where
its I01 and I03 are found; `RAILGUN_HIT` is never drawn, against `gun_rail_fx` found; and no elevator
ships, 0 of 1066 components against the 56 doors.

**The engine changed in ten places.** A door's item asks its node before it steps, and a gate passes
a door whose node is gone. A building's patch asks its squares in single floats in the export's own
order, 766 squares. A round a bubble stops plays its explosion's shield slot, the stars, along the
bubble's normal. A stream's particle faces the eye in its own matrix, stretched by its size. A step
queues a point either side of an edge two areals share and never its waypoint, so the local path
runs on every leg inside an areal; overlapping footprints are one hole; and a walker books a
building's run exclusively and waits for a clan mate's. Function 15 refuses a unit whose drive is
under 0.5 m/s. A pod's canopy is a wall to a mover, as read. A node whose stage changes kills every
unit hung at it. And a camouflaged machine on a building's footing wears the map's layer-1 slot 0.
It was right on the lake, the lamp, the deflector's box, the effect light's size and falloff, the
second raid and an enemy's camouflage.

**Eleven premises were corrected**, each where it stands or in the line it ends:
- the twenty-ninth round's *the recording keeps 0.9 of the sky's red*: measured in a frame a dummy's
  explosion lit; unlit, the lake keeps the read's 0.7;
- the twenty-ninth round's *no recording at a better rate*: it looked at the `.mkv`s alone;
- the twenty-seventh round's sweep of 560 changed answers about Mission 01's bridges: taken 83 ms in,
  the lamps' rims open; fully open, 8532, for all ten lamps;
- the twenty-ninth round's 761 squares, 247 at an edge and 47 no corner decides: 766, 252 and 52 of
  89, the export's edge path read and single precision set, not inferred;
- every round's volcano: at 4:19 Part 5 looks at the map's second `s_tree_33`, from where the
  engine's glow was already the recording's within a third, and the *ten times* was the wrong one;
- the twenty-ninth round's plasma cannon at 48:05: the stars are thrown by every round a shield
  stops, and the gun is the player's Medium Cannon;
- the twenty-sixth to twenty-ninth rounds' *an orange pool about a hit warbot at 11:14*: the flyer's
  own red laser bolt;
- four rounds' *a rocket or a laser through the door* killed C02 M04's hero: the tower did, its hull
  passing half and the floor he was hung at stepping with it; and with it the twenty-fourth and
  twenty-sixth rounds' *the valley tower did not repair after its turret*, which the panel no longer
  shows;
- the twenty-ninth round's *the deflector's box keeps out of the ground's material*: it wears it,
  unlit, compared at the mission's first second with the sun under the horizon;
- docs/24's *booking a vertex stops nobody but an escape*: it stops everybody but an escape;
- and the pods' *15 of 21 wait with the canopy up*: 19 of 21, the Small Mine's channel inverted and
  the factories' canopy their pod's second entry.

The unknown stand-ins go from 5 to 0. *Read since* goes from 58 to 60, a save's own bytes and a broken
areal's pieces joining; *Settled* stays at 19.

The coordinator re-read the door test's zero at `0x10009bab`, the order records' copy, the
end of frame's `fldcw`, the faceless record's surface 10, the stream's mode, the material override
at `AniMesh.dll:0x10013595`, message 28's one site, the leave in the behaviour's constructor and the
kill of what hangs at a stepping node; re-measured the lake lit and unlit; and saw the bridge's green
go dark and *LWW-3* named under the map.

**The merged tree failed four tests the branches' own checks had passed**, all of them plays
the walk's and the kill's changes moved. The step's change broke the capture round C02 M03's mine,
C04 M01 on hard and C03 M03, and each was found to be chance, not a departure from the read: a
probe's search drawing on the walk's random, a tank left on an areal no link leaves, a monster
whose last vital part the warbot's hits no longer found. The kill broke C04 M02, the monster's bomb
taking the bunker from whole to its last stage while the hero stood on its hull, as the game would.
Their plans were set again, C04 M01's on hard a lottery its comment owns; and every way the winnable
harness looks up draws on the play's walk random, so the harness itself moves these runs, which is
left for the player to decide. Then `winnable::` played its 13 missions to their ends in 176 s, the
engine's 62 slow tests passed in 225 s and its tests in `quick` in 155 s; 414 tests and 1187 of 1187
checks passed, `rustfmt` and `ruff` were clean, `ruff` having caught the canopy's check, and clippy
1.98 with `-D warnings`. The thirteen agents ran from 38 minutes to about four hours, sent back
ten times in all.

Between the rounds the player played *The Field Base* and saw a neutral generator's indoor dock light
the hero, steadily and with no sound (**2026-12-21**). The engine stood a light at every dock, a
stand-in, and the question was queued.

The thirty-first round was worked on **2026-12-23** on all nine lines but the network protocol, which
the player again left out, by four agents: the briefing and the order's word, the two bursts and the
cannon's red, the two lights, and Mission 03's yard with the valley tower.

**Eight closed and one stayed.** Closed: the dock's light, the burst's particle, the round blown in the
air, the valley tower's repair, the order's `+8`, the briefing's stop 5, the effect light on the ground
and the red under the *MWW-24*. Stayed, rewritten: Mission 03's transport, down to what holds a walker's
hand-over a second time. One remainder is queued, the last tenth of the explosion's red, and one new
question, what stands a target dummy on the ground, which the lights' agent saw in passing. The queue goes
from 10 lines to 4, and the table of unknown stand-ins is empty again.

**The engine changed in five places.** A building's rooms light whoever stands in them with their own
glowing faces, and no light stands at a dock. A burst's particle faces the eye, or lies along its own
travel. A round a blast takes throws the shield's stars. A briefing's spline arrives at a stop left by a
spline the way it came. And a walker's takt spends two tries on a place and one on a place passed over,
which moves Mission 03's round by nothing that can be measured. It was right on the order's word, the
tower's repair, the effect light and the cannon's flash.

**Three negatives carry controls.** Nothing in the game sets an order's `+8`, over 59 places that build a
packet, where the same sweep finds the order and the parameter they do set; no task reads its copy, where
the same 300 functions read the word beside it 15 times; and the recording can show neither the tower's
repair nor its absence, worth 0.0023 of the hull between two hits against a roof no hit touches that drifts by
up to 0.009.

**Eleven premises were corrected**, each where it stands or in the line it ends:
- [21-briefing](docs/21-briefing.md)'s spline tangent *shared with the stop after*: the read's second term
  is the destination's own camera and comes to 0;
- the thirtieth round's *none of the 195 methods reads* an order's `+8`: the search began past the task
  factory, beyond the behaviour's own reader;
- the stand-in's premise that *no light is made outside the effects but the sun's two*: the mesh was on
  that search's list, and makes six for every unit;
- *a fifth green and blue* in the dock's red, the share of the glow's (3, 0.6, 0.6): the light is pure
  red, and the green and blue were the frame's own, still coming up while red was held at the top;
- *not the dock's glow, but the dock*: the dock's room;
- the thirtieth round's effect light, *1.1 to 2.5 times* the recording's: the wrong dummy, the wrong one of
  the two effects and the hero 50 m from his place; it is 1.1 to 1.3;
- the red under the *MWW-24* taken for a light on the ground, and its turret for one without struts: a sprite
  seen through a zoom, and the Medium Battle Turret with its struts outside the view;
- bursts whose particle is *a streak along its frame's first axis*: along its own travel, or facing the eye;
- the thirtieth round's life arc, *91% and 84%*: 87% and 78%, its height not being its scale;
- the satellite map *redrawn twice a second*: it is drawn every frame and steps 7.8 m, which had blurred
  every time read off it by half a second;
- and with it the transport's stand *26 m short at (681.9, 867.6)*, *one recorded crossing in three*: 20 to
  22 m, at (678.4, 861.6), and one of the two that go to the storage.

The unknown stand-ins stay at 0. *Read since* goes from 60 to 61, a burst's streak drawn
twice at one time, by the water's mirror and then the scene, joining, and *Settled* stays at 19.

The coordinator re-read both of the briefing's functions, the order's compare and its list, the sprite
mode's write, the faceless record's fill, the unit's ask of its building, the takt's six tries and the
repair's decision and rate; counted stream 20 apart; and measured the dummies' placements and their models'
feet.

The yard's agent changed how one test measures, which the coordinator read before landing it: a unit's
speed is now taken across the ground, all a walker's machine is asked for, and a tushkan is held by its two
turns on the spot, 45 and 46, as by its stand. Both came up on new draws of C02 M02, a tushkan so held
on 4 of 12 draws of the engine before as well, and no expected figure moved. A guard whose point lies under
a tree stands 33 s on one draw in twelve, which is the read's own consequence and has not been seen in a
recording.

**The merged tree passed every check at once.** `winnable::` played its 13 missions to their ends in 139 s,
none moved by the walk's or the shield's changes; the engine's other slow tests passed, 62 in two runs side by
side, and its 1332 in `quick`; 416 tests and 1189 of 1189 checks passed, `rustfmt` and `ruff` were clean, and
clippy 1.98 with `-D warnings`.
**Three of the four lines it left were taken up the same day**, with the player, and only the network
protocol stays. Two were engine bugs. The explosion's red was the scene colour, added to a light's disc
where the game holds the disc up to it; the round had one number a flash where one a channel told what it
was. The target dummies had no body. Mission 03's transport was closed unanswered at the player's word. The
engine's saves take version 2, since a play now holds the dummies' bodies, and refuse those made before.
*Read since the stand-in was written* goes to 62 with the push a dummy does not take.

The thirty-second round was worked on **2026-12-24** on all three lines but the network protocol, which the
player left out, by three agents with a line each.

**One closed, one is half answered and one narrowed.** Closed: what keeps TSW-6 by the bunker of C01 M03, its
clan's own guard. Half answered: C04 M02's monster, held at 4 and 5 m/s as it sets off on a leg. Narrowed: the
flame of `tree_light_34`, down to one shot of one briefing. Three new lines came out of it: a flyer that
heads into a pod room's wall for good, the side of a roof's seam Mission 04's helicopter is on, and how far a gun tower
fires. The queue goes from 4 lines to 6.

**The engine changed in three places**, each in how the AI's units behave everywhere:
- a place is held by the units about it and by no building, in every script figure of a place's strength;
- a unit that is hit calls its clan's warriors within 400, which had been read and not modelled;
- the Wizard's takt runs before each step of a machine's states, and the planner tests what it asks for
  before the step holds that to the live top speed.

It was right on the flame as far as anything read goes. The saves take version 6 and refuse those made before.

**Two negatives carry controls.** Nothing sets a plant down a second time under a briefing, since it hangs on
the landscape from before the first: all 37 trees and stones of the six installed saves do, where 4 units
hang on a building's node. And no general flicker stands flames up: `tree_light_45b` in C04 M01's briefing is
within a standard deviation of the read on four measures and outside all twelve seeds of one particle in three
upright.

**Six premises were corrected**, each where it stands:
- [15-behaviour](docs/15-behaviour.md)'s strength of *every object standing within f*: its units;
- the queue's *own strength 19* of C01 M03's generator, which was the building itself;
- [24-motion](docs/24-motion.md) of 2026-12-15, *the step holds the velocity the planner tests to the live top
  speed*: the planner tests it first, and [34-progression](docs/34-progression.md)'s medusas with it;
- the queue's first leg of the monster's second raid that *agrees within about 2 s*: it was 5 to 7 s slow;
- the flame's *nearest in kind*, a first axis straight up: over the whole shot it draws 202 yellow pixels for 75;
- and *a difference that belongs to the briefing*, the flame's agent's own first answer: to one shot, once
  another briefing's flame was seen to burn as read.

The coordinator was wrong twice besides: in a brief that had a patrol not answer a call for help, which
[31-packages](docs/31-packages.md) had right, and in taking the plant to be set down on every tick of a briefing.

*Read since the stand-in was written* goes from 59 rows to 60: the call for help leaves its row, a driven machine's spin
leaves another, and a tower that takes up fights the game refuses it joins. *Settled* stays at 20.

The coordinator re-read the strength's sum and function 35's walk beside it, the call for help, the factory of
interrupts, the machine's tick, its planner and its clamp, `SetTangSpeed`, a stream's test and its third channel
and the calls that hang a plant and set it down; counted the 237 streams apart; and put the buildings back into the
sum, which fails TSW-6's test.

**The merged tree failed three tests at first**, which no branch had reported, all three on units that move otherwise since the
planner's change, and none on a fault of it:
- C04 M01 on hard, on the play's own seed. Over the seven walk seeds and three levels its plan won 19 plays of
  21 before the round and 20 with it. The one lost put 195 rounds into a stone between the warbot and the
  monster. The plan drives round now what it does no harm through, and wins 21;
- C03 M02's lightning, which hurts nobody, had the hero stand a minute among two spiders. They hit him in 5 plays of
  10 on either engine, and killed him in 1 against 0. The test plays without them, and holds the hero to his whole life;
- C02 M03's factory counted a mind twice where a unit was lost in the last build's time. It counts the
  reservation now.

**Then the tree passed every check at once.** `winnable::` played its 13 missions to their ends in 125 s; the
engine's 62 other slow tests passed, and its 1418 in `quick`; 417 tests and 1192 of 1192 checks passed,
`rustfmt` and `ruff` were clean, and clippy 1.98 with `-D warnings`.

The thirty-third round was worked on **2026-12-24**, the same day as the one before it, on all five lines but the
network protocol, which the player left out, by three agents: the flame, the gun towers, and the three
flyers' lines together, since the last round's mending of one of them had moved another.

**Four closed and one narrowed.** Closed: what stands the flame of `tree_light_34` up, in its third round; the
seam under Mission 04's helicopter; the flyer beside the pod room's wall; and how far a gun tower fires, for the
cannon ones. Narrowed: C04 M02's monster, the loss on its second raid now placed to the metre and its first raid's
not in its set-offs. Three new lines came out of it: what paces that flame in the briefing, why a Light Tower
waits for 121 m, and whether a recording shows the AI's two aims as read. The queue goes from 6 lines to 5.

**The engine changed in six places**, and the last two reach every mission with a warbot or an animal in it:
- a stream's stamped place steps as read, so a still effect's particles turn about and now and then stand up;
- a control point's direction carries the placed scale, as its position did;
- an escape's 20 s are asked in the unit's own takt, and start over in the same tick;
- a gun tower takes up no fight, and fires by its bar;
- a go, an attack and a search fire freely only on a building;
- an animal fires only at what it faces, within 31.8°.

**One negative carries its control**: nothing frees a flyer shut out of the pod room, and the reset that would puts
the same flyer at the same place on vertex 8 in 0.6 s once the last walk's points are left in its hands.

**Six premises were corrected**, each where it stands:
- [11-effects](docs/11-effects.md)' of this same day, *a still effect passes the test for nothing*: once in a while;
- the flame's *in play the same plant burns flat*: but for one particle in forty;
- [24-motion](docs/24-motion.md)'s, that the seam cost Mission 04's helicopter 70 s: the engine's walk out did;
- [31-packages](docs/31-packages.md)'s, that the recording's helicopter starts from a place of its own: its
  escape ended there;
- [29-weapons](docs/29-weapons.md)'s *order record*, whose id is the building a unit stands on, and its animal's
  test, which is the only one an animal is asked and no second chance;
- and [35-hud](docs/35-hud.md)'s, that no recording names a *Tiny Tower*: Part 1 does.

**One mending of the round's own was wrong and was caught before it closed.** The flame's first pace, an update on
every whole millisecond, went in everywhere. The coordinator had the agent set the construction ray's
clouds, which the same rule turns, against a recording, and the engine sent up ten where two recordings show
five. It holds in a briefing alone now, a stand-in.

*Read since the stand-in was written* stays at 60 rows: the gun towers' leaves and a stream's pace joins. *Settled*
stays at 20.

The coordinator re-read the stream's test, its write and its step, and the scaling of a control point's six
numbers; ran the recurrence apart from the engine; read the unit's takt with its two walk-out checks and the
escape's start, the reset's write-back, the fire control from its scores to its bar, the record's `+0x30` and the
landscape's refusal; looked at the ray's strips, the escape's panel and the second tower's 1155 to 1159.6 s; and
drew four scaled plants on both engines, which look alike.

**The merged tree failed two missions at first**, both on plans of the harness's and both since the free fire
went:
- C03 M03 by the tank's fire, on 2 walk seeds of 7 where it had won all 7. The plan drove to where a transport had
  been and passed it on the road, and fired from 60 m, where most rounds miss its hull. It follows the
  transport now and closes to 25 m, and wins 7 of 7. (With other distances tried on the way one play of 28
  lost its hero on a hill on his walk to the third transport, a weakness of the harness's walk that is left);
- C01 M04, on 1 seed of 7 as before the change, though another. An enemy takes a generator back while the hero is at
  the Teleport, and the arc holds him up, as it should. He takes it again, and wins 7 of 7.

The thirty-fourth round was worked on **2026-12-26 and 27** on all four lines but the network protocol, which the
player left out, by four agents with a line each.

**Three closed and one is half answered.** Closed: what moves the flame of C03 M03's briefing on every 4 ms, why its Light Tower
waits for 121 m, and what else holds C04 M02's monster back, both halves. Half answered: the AI's two aims, the first seen in three units
and the second hidden behind a gun's own gate. Two new lines came out of it: what else goes by the machine's uptime in a single, and
whether any other read takes one stack slot for two. The queue goes from 5 lines to 4.

**The engine changed in five places**, and all but the first reach every mission with a fight or a flyer in it:
- a stream goes by the machine's uptime in a single, in a briefing and in play alike, and the briefing's own pace is gone;
- an AI gun's score takes off the target's speed across its line, and no height;
- a machine leans, and the lean steers one the AI drives;
- a flyer's points stand over a scaled tree or stone at its model's own size;
- a unit's turret and guns keep their target, and a held order, through a pass that finds none.

It was right on the first aim. The saves take version 7 and refuse those made before.

**One default is the player's word.** How long a machine had been on is in no file, so the engine counts from 0, and the
crater of that briefing burns flat where the recording's leaps; `--uptime 24` has it leap. Put to the player on 2026-12-27, who kept 0:
at a day a construction ray sends up seven clouds or more, where two recordings show five.

**Two negatives carry controls.** No clock step but 8 ms gives the flame's ten: none of 192,000 starts at six other steps comes
within two places, where 451 of 32,000 at 8 have all ten. And the first raid's soundtrack tells nothing of the monster, 0.07 to 0.17 of a
match, where a door's sound in the same stretch has 0.97; a sound the game pitches need not match its file, so that is weak.

**Seven premises were corrected**, each where it stands:
- the queue's *a pass every 4 ms or less*, which was reckoned on a clock that tells every millisecond;
- [29-weapons](docs/29-weapons.md)'s height in the score, there since 2026-09-13, with the 163 m of the Light Tower's own line and the gun
  towers' 237 and 279 m that came of it: a store with two arguments pushed was read as another slot;
- [24-motion](docs/24-motion.md)'s *only the drawn body takes the lean*;
- the same doc's *it is not in the set-offs*, of the first raid: it is in the slow anchors;
- and its *no one height over a stone will do*: the stone's outline was wrong, and not the height;
- [29-weapons](docs/29-weapons.md)'s waits of a `12wel2`'s launchers, 1.67 to 3.33 s by their clip's 18 rounds and not 3.3 to 6.7, so that C01 M03
  does tell the first aim;
- and [30-turrets](docs/30-turrets.md)'s −1 behind a turret's 1.1, *inferred* and now read as no network session.

The coordinator's briefs handed out the height as read, to the agent that overturned it and to the one weighing the aims, which worked
its distances out again.

*Read since the stand-in was written* goes from 60 rows to 58: a stream's pace and the lean leave it. *Settled* goes from 20 to 21 with the
machine's uptime.

The coordinator re-read the score's slot from its first store to its use, the clock's load and store, the height query's two visitors
and the push-out's, the posed matrix and the step's, the Wizard's two sites, and the fight module's pass with no target; wrote the flame's
recurrence again from the doc's prose, which has the recording's nine gaps in 12 of 1000 starts at 8 ms and in none of 1250 at five other steps;
and looked at the monster's first way in on the hero.

**The merged tree passed every check at the first run**: `winnable::` played its 13 missions to their ends in 149 s, on the play's own seed
alone; the engine's 86 slow tests passed, and its 1417 in `quick`; 417 tests and 1193 of 1193 checks passed, and `rustfmt` and `ruff` were
clean. Clippy 1.98 with `-D warnings` stopped at a 6.28 in a new unit test, which no branch had been linted for, and is clean since.

**What the round leaves worse than it found**: 40 of 156 draws of the monster's open leg now creep on past its first metres, where 8 did,
and 14 of 150 opening escapes of Mission 04's helicopter take over a minute, where 3 did. The recordings have one flight of each,
which cannot tell how common either is.

The thirty-fifth round was worked on **2026-12-28** on all three lines but the network protocol, which the player left out, by four agents: one each for the
uptime and the stack slots, and two for the AI's aims, whose footage was split between them.

**All three closed**: what else goes by the machine's uptime in a single, whether any other read takes one stack slot for two, and whether a recording shows the
rest of the AI's aims. Four new lines came out of it: which speeds read off a recording carry its computer's clock, whether a turret follows a lost target or the place it was last seen,
the functions the slots' sweep could not vouch for, and whether a flyer goes down with the building it flies over. The queue goes from 4 lines to 5.

**The engine changed in four places**, and all but the last reach most missions:
- an attack weighs the way to its target against 200 m, and not to the point it has drawn;
- a gun with no magazine waits for nothing but its stroke and its interval, 258 of the 551 guns the missions place;
- ~~a unit's unguided guns have no range gate on the first target it takes~~ (overturned by the thirty-sixth round: a building's have none; a unit's have);
- with `--uptime` every machine, gun and round adds up its steps on the clock the effects go by. The default, a computer just switched on, is the player's word and plays as before.

It was right on all three aims.

**One negative carries its controls**: free fire on a building is in no recording on hand. The map has an enemy on C03 M02's bridge in 19 passages, and the deck is in view in none; a wingman's rocket is plain
from over 200 m. And the slots' sweep finds none of 836 claims wrong, with the pair it was made for coming out.

**Seven premises were corrected**, each where it stands:
- [31-packages](docs/31-packages.md)'s 200 m, which was the way to the drawn point: a call's out block read under pushes, the round before's trap in another shape;
- the same page's fire of an animal by a rule of its own within 200;
- [29-weapons](docs/29-weapons.md)'s wait of 0.5 to 2 s for a gun with no magazine, and with it the waits the last round weighed two silences by, which are the stronger for having none;
- the same page's *an AI unit's unguided guns keep their range gate*;
- its lead, which takes the unit's own velocity off;
- the queue's *an animal whose round has no seeker*: one of 3.0 rad holds nothing either, and it was the large spider that told;
- and [11-effects](docs/11-effects.md)'s *a unit's motion may step*: it goes at another speed.

The coordinator's brief gave the calls of `timeGetTime` in two modules as 7 and 9, which are 4 and 2, the others being another clock's.

*Read since the stand-in was written* stays at 58 rows and *Settled* at 21, the uptime's row widened; the departures gain one, for a hang of the game's that is not copied.

The coordinator re-read the attack's slots with both callees' pops, the state clock's sum and the length beside it, the −1's load, the two hand-overs of a target and its setter; worked the uptime's steps out again from the
rule; found the hero's cycle in three recordings by the beat of the sound alone; and looked at the medusa's spits and at the large spider's silence, where a ball of fire in the middle of it had gone unsaid and is a second warbot's.

**The merged tree failed one mission at first**, and not by a fault of the round's: C05 M01's *loss*, which was a matter of the draw. It was lost as it should be on 4 of the 7 walk seeds before the round and on 5 after, and the play's own
had changed sides. The three transformers the test held back were sent off again by the player's own script; and in 3 plays of 7 the monster dies over the generator it bombs. The player calls them back now, and saves and loads, and
loses on all 7. **Nobody had played the seven seeds since 2026-12-24.** Played now over every plan, three lose one seed each: Brute Force on hard (3), Dead City (2) and The Last Gate's win (12345), 18 plays of their 21, as before the
round on other seeds. They are left, and their comments say so.

**Then the tree passed every check**: `winnable::`' 13 missions, 12 at the first run and the thirteenth with its plan mended; the engine's 86 slow tests and its 1425 in `quick`; 417 tests and 1193 of 1193 checks; `rustfmt`, `ruff`, and
clippy 1.98 with `-D warnings`.

The thirty-sixth round was worked on **2026-12-28 and 29**, on all four lines but the network protocol, which the player left out, by five agents: one each for the recordings' clocks, the flyer and the turret, and
two for the functions the slots' sweep could not vouch for, `iron3d.dll`'s and the other modules'.

**All four closed.** Three new lines came out of them: what becomes of a unit hung on a building that is taken out of the world, why a missile of Part 6's raid strikes half a second early, and whether a recording shows the two rules of
an unguided gun's range. The queue goes from 5 lines to 4.

**The engine changed in eight places**, the first three in most missions:
- the fire control picks a target every 1.98 to 2.94 s, and not at every takt;
- a unit's unguided guns have their range from its first target on, which the round before had taken away, and a gun no follower takes has none;
- a turret looks ahead once its target is dead, gone or taken back, and follows the hero aboard a bot;
- **a flyer hangs on a building only down inside its sphere**, so a bomber over what it bombs flies on;
- a lode's plume is a column of light 350 m tall, and a found lode is on the maps;
- the frame about a far target is held to a scale of 0.025 and does not jump to 0.1;
- a lightning strike and a knocked-off part in the air meet every face over the point;
- with `--uptime` a gun wakes by the clock's own time.

**What was negative carries its controls**: of 662 functions one page had named a stack slot by its print, with the planted pair coming out and twenty claims passed as right going over again; no constant was fitted to a recording whose clock skews it, over 49
measurements, with two parts' clocks known beforehand; no recording has a flyer over a building as its stage goes, with Part 4's valley tower found by the same sound; and none shows a turret's lost target 25° off where it was last in reach.

**Three premises of the round before were overturned**, each where it stands:
- *a flyer goes down with the building it flies over*, which was *derived* from two reads with an unread third between them, marked unread in the ledger all the while;
- *a unit's unguided guns have no range gate on the first target it takes*, which its coordinator had re-read: the reset that runs before the first target was not looked for;
- and the plan of C05 M01's loss, which saved and loaded its way round the first of these. **The test was right and the engine wrong**, and a workaround had been written in place of asking why.

And of earlier ones: [32-builder](docs/32-builder.md)'s property `0x202`; the slope limit of a query that has none ([24-motion](docs/24-motion.md)); [35-hud](docs/35-hud.md)'s square and scale; the medusas' late first spits as a sign that they turn first; and Part 6.5's clock.
A `CC CC CC` inside a constant had cut one function in two.

*Read since the stand-in was written* goes from 58 rows to 59, for the marker over a building; *Settled* stays at 21.

The coordinator re-read the sphere's radius, the placement's test, the frame's floor, the plume, the square, the turret's reset and what its bind asks, the pick's timer and the gun's driver; timed the hero's cannon by its own sound with no period assumed;
looked at the plume and the lode in their recordings; built the slots' sweep again on the merged tree; and found the seventh of the engine's changes by asking which query a corrected page was about.

**The merged tree failed two tests at first**, neither on any branch alone. The flyer's new test had its monster over the generator by luck, and with the pick on its timer it went another way: it starts over the middle now, counts the stages broken *under* it, and fails on the
rule of before. And Brute Force on easy waited for a fight that could not end: the Transformer had lost its eight guns and the flyer its two best, and they circled each other for thirteen minutes. The hero steps in now where a minute goes by with nobody hurt. **All plans
were played on the seven seeds**: 88 plays of 91 are won, Brute Force lost on hard (3735928559) and medium (12345) and Dead City on 2; The Last Gate, which lost one before, wins all seven.

**Then the tree passed every check**: `winnable::`' 13 missions, 12 at the first run and all 13 with Brute Force's plan mended; the engine's 86 slow tests and its 1437 in `quick`; 417 tests and 1193 of 1193 checks; `rustfmt`, `ruff`, and
clippy 1.98 with `-D warnings`.

## Sky and rendering

[10-sky](docs/10-sky.md#not-resolved), [02-texm](docs/02-texm.md),
[07-objects](docs/07-objects.md), [06](docs/06-open-questions.md)

- [x] ~~[M1] Where the sun object's two lights point: nothing writes the light record's `+0x24`.~~ —
  closed 2026-09-19, and it **overturned a premise of this page**: the sun *travels*. `+0x24` has a
  writer after all — `CLightManager` slot 9 (`Terrain.dll:0x10080550`), a `SetDirection(id, space, x,
  y, z)` whose space-0 arm writes the record's `+0x24` from its three arguments (`0x100805a8`) and
  whose space-2 arm first turns them through the manager's world placement. `CSun` calls it **twice
  every takt** from its object slot 3 (`0x1007ed40`): the first light takes the vector at `this+0x78`
  (`0x1007ee2a`), the second takes it **negated** (`0x1007eea8`) — the counter light the never-read
  `ContrLightOn` is named for. *Measured*: of the **72** sites in `Terrain.dll` that stride a light
  record by `0x5c`, exactly **three** write `+0x24` — slot 9's two branches and the manager's
  constructor at `0x1007fde1`, whose default is (1, 0, 0); the control is the same sweep, which finds
  the colour at `+8`–`+0x14` on 2 sites and the position at `+0x38`–`+0x40` on 1. The earlier round
  had mis-assigned slot 9, which is why it read as "no writer found"
  ([10-sky](docs/10-sky.md)).
- [x] ~~What `CSun` does with a body's lifetime, for a body that started before the clock's start.~~
  — closed 2026-09-19 as a **side effect** of the line above: the lifetime is the **span of the
  crossing**. Slot 3 takes the fraction of it that has run — `(now − this+0x28) ÷ this+0x2c`, clamped
  to 1 at `0x1007ed4c` — lerps θ from **−0.1π to 1.1π** (the constants 1.1 at `0x1009bb48` and −0.1 at
  `0x1009c1ac`, × π at `0x1009c084`, all four re-read by the coordinator), writes `(cos θ, 0, −sin θ)`
  to `this+0x78` and turns it through the `Rz(A)·Rx(B)` matrix at `this+0x38`. So the two constant
  angles place an **arc**, not a body: the directions this page had documented are its **top**, and its
  ends put the sun 15.5° and the moon 11.5° below the horizon. Mission 01's sun crosses for 525 s of
  its 900-second day, its moon for 300. The lens flare's second gate reads better for it too — the
  negated height peaks at `cos B`, so the sun *reaches* the top of its ramp at zenith instead of
  sitting there always ([10-sky](docs/10-sky.md)).
- [x] ~~[M1] Which pass descriptor the sky's draw is given~~ — closed 2026-09-20, and it **overturns a
  premise this page published on 2026-09-19**. That round found the descriptor **near 700, far 50000, z
  range 1.0 to 1.0** at `0x100a3828` and reported that *nothing reads it*. It is read: the live copy is
  the 14-entry array at **`0x100a1d68`**, and the run at `0x100a3828` is a **dead duplicate**, written
  field by field by absolute address (`0x1007c450`), which is why no reference to its base exists.
  Nothing calls `SetPasses` by name because it is **slot 0 of `CPrimBuffer`** (vtable `0x1009ae18`,
  installed `0x10032a25`): `CShade`'s render setup (`0x10041370`) makes two prim buffers and calls it on
  each with `(4, 0x100a6060, 14, 0x100a1d68)` (`0x1004217a`, `0x100421e0`). Both tables are zero on disk
  and filled at load from the floats at `0x1009b0ec`–`0x1009b120`. **Re-read by the coordinator** off a
  continuous decode of `0x10040b10`: entry 0 takes near from `[0x1009b104]` = 700, far from
  `[0x1009b108]` = 50000 and both z from `[0x1009b11c]`/`[0x1009b120]` = 1.0, and the sky files **group
  1, layer 0** on all four draws. The second named handle is a clean negative: the item-pool reset
  (`0x100332b0`–`0x100336ea`) holds **no `call` at all** and only zeroes item `+4` and the pool counts,
  so it does nothing to the fog — control, its sibling `CPrimBuffer::Draw` (`0x10032c60`) has six calls
  in its first 130 instructions. **Why the negative failed is the lesson**: its control, `0x100a3800`,
  is not a camera descriptor at all but the **quad's vertex format**, bound for the draw item's `+0x194`
  (`0x100286ab`). A control has to be the same kind of thing as its subject
  ([10-sky](docs/10-sky.md#the-dome)).
- [x] ~~[M1] Whether `ForceSWFog` does anything outside `Terrain.dll`~~ — closed 2026-09-18: **no
  module reads it**, and it is entry 0 of `Terrain.dll`'s 36-setting page. A setting is read as
  `[index * 4 + 0x100a6cac]`, an address the loader relocates, so the readers are countable rather than
  searchable: 41 relocation sites name the page, all 41 carry a constant index, none is 0, and between
  them they cover 32 of the 36 — entries 1 `LightingOn` and 2 `SpecularsOn` either side of it are the
  control. Across modules the page is interface `0x1e` of `World3D.dll`'s settings registry, keyed
  `(index << 16) | id`, and the game makes exactly one cross-module settings read in its life:
  `RobotBestLOD`, from `AniMesh.dll`. `Ngi32.dll`, which would have to implement a software fog, does
  not import the registry at all. The engine's per-fragment fog stands ([10-sky](docs/10-sky.md)).
- [x] ~~[M1] The fog heading's world axis: that the camera matrix's first column is the view
  direction is a guess.~~ — closed 2026-09-19: **it is the view direction, and the engine was already
  right.** Camera slot 28 (`0x100850f0`) asks the camera's attached `CGameObject` for placement type 2
  (`0x1008ae50`, the world matrix at the object's `+0x60`) and takes `m[0]`, `m[4]`, `m[8]`; the same
  call with the same type is what reaches the renderer, through the view's placement getter
  (`0x10082f60`) and a 100-byte camera block (`0x10081a58`) the device copies verbatim
  (`Ngi32.dll:0x100073a5`) before `0x10009450` builds the Direct3D view — whose **depth is `(m[0],
  m[4], m[8])·(p − E)`**, x is `−(m[1], m[5], m[9])` and y is `(m[2], m[6], m[10])`, with `E = (m[3],
  m[7], m[11])`. So the columns are forward, left, up and the eye, and the bottom row is (0, 0, 0, 1).
  The second, independent witness is `Control.dll` building a unit's first-person frame with columns
  look/side/up/eye and handing it out as the same placement type 2 ([10-sky](docs/10-sky.md)).
- [x] ~~[M1] Whether water draws see-through~~ — closed 2026-09-18: **opaque**, and the engine was
  already right. A mesh batch takes its blend mode from its material's flags byte through `CShade`'s
  translate table, but the ground does not: the ground surface takes `CShade+0xbf4`, which its init
  fills from translate index 0 — mode 0, `ONE`/`ZERO`, no blend and no alpha test — and the
  `REFLECTION_SHIFTED` water surface writes mode 0 outright. Measured over all 275882 faces of the 33
  maps, `WATER` (1006 faces on 7 maps), `WATER_BOT` (2015) and every `L*` ground material carry flags
  byte 0. The control is the 2624 `ENV_NLAVA` faces, whose flags byte 4 *does* ask for
  `SRCALPHA`/`INVSRCALPHA`: they draw opaque anyway, because the ground draw never looks
  ([03-terrain](docs/03-terrain.md)).
- [x] ~~[M2] Whether a blended material writes depth, and the alpha test's reference value~~ — this
  line was **stale**: an earlier round answered it (`27172f2`), a blended batch drops only alpha 0 and
  writes depth, and the engine implements it. Re-read independently 2026-09-18 and it holds:
  `ALPHAREF` is 1 and `ALPHAFUNC` is `GREATEREQUAL`, written by two agreeing writers, and the six
  blend-mode records are 30 `{state, value}` pairs over five states, among which neither `ALPHAREF`
  nor `ZWRITEENABLE` appears ([07-objects](docs/07-objects.md)).
- [x] ~~[M3] What draw layers 10 and 9, which a fifth slot is filed under, do
  (`Terrain.dll:0x1004553b`); and `CShade` slot 15.~~ — closed 2026-09-20: **a layer is the index of the
  pass inside its group**, so a layer is a frustum and a depth range, not a sort key. The mesh draw picks
  both together (`0x1004552a`–`0x100455bc`): an ordinary opaque surface gets group 0 layer 0 (near 0.5,
  far 700, z 0.1–0.99), a see-through one group 1 layer 5 (the same frustum), and **a fifth slot group 1
  layers 9 and 10 — near 0.05, far 10, viewport z 0.0 to 0.1**. So the depth buffer is cut in three: the
  first-person geometry owns the front tenth, the world 0.1–0.99 and the sky 1.0, and a cockpit closer
  than the world's own near plane is neither clipped by it nor ever occluded. *Re-read by the
  coordinator* at `0x100a1e40` and `0x100a1e58`. **`CShade` slot 15 is `0x100437a0`** (vtable
  `0x1009b17c`, installed `0x10041f94` — and `0x1009b13c` one table over is the *item manager's*, the
  trap that has cost this file two slot numbers): it writes one byte to `CShade+0xca8`, which the mesh
  draw reads at `0x100455fe` and uses to set the item's flag bit 0 **only when it is zero**, so
  AniMesh's "slot 15 with 1" clears that bit on the fifth-slot draws. What bit 0 then does is **not
  established** — the renderer masks it off at `0x1003056a` and no test was found, against the control
  that bits 3, 4 and `0x400` all turn up at once. The engine still draws the fifth slots as ordinary
  scene instances; the row moves to the README's *Read since the stand-in was written*
  ([07-objects](docs/07-objects.md)).
- [x] ~~The sun sprite's extent unit, camera slot 27~~ — closed 2026-09-20, **and the engine was wrong
  by a factor of 2.3**. `CCamera` slot 27 (`0x100851c0`, vtable `0x1009c620`) is the viewport's **width
  in pixels over the view's field of view in radians**: *re-read by the coordinator*, it fetches the view
  at `+0x19c`, asks slot 15 for the viewport rectangle, takes `right − left`, `fild`s it and `fdivr`s by
  slot 17's answer (the float at view `+0x234`, which `Ngi32` halves into a cotangent projection at
  `0x10007055`; the reflection camera sets 1.7 rad at `0x1001ffd7`, which this entry had as *the
  game's* until 2026-12-05, the hero's camera part handing its view 1.3). Pixels per radian — and since the sprite's
  corners are screen pixels at z 0.999, the width and the field of view cancel, leaving a body's
  half-width at **`extent × 0.1625` radians**. Extent 1 is **18.62° across** and the shipped 0.4–3.3 span
  **7.45° to 61.4°**, against the engine's guessed 8°, so every body was being drawn at 43 % of its size.
  Fixed and pinned by two tests, one re-deriving the constant from the pixel rule at three screen and
  field-of-view pairs; a new `verify` check measures across ≥ up on **656 of 656** keyframes
  ([10-sky](docs/10-sky.md#the-sun-and-the-moon-are-drawn)).
- [x] ~~Texture header bit `0x4000000`: which batch of exports it marks~~ — **partly answered**
  2026-09-20: the batch is characterised, the exporter is a negative with its control. The run is
  members **66–154 of 393** and it is coherent — **all 89 are ARGB8888, all 89 mip-mapped** (`+0x10` =
  32, chains of 4–7), all 89 carry `+0x18` = 0, and their names are machine and building skins (19
  `S*`, 14 `RL_*`, 13 `PG*`, 7 `GEN_*`…), which is why 78 of the 81 are worn by a lit material.
  **Nothing but the bit tells the run's 89 apart**: the eight unmarked ones match on format, mip flag,
  filter, `+0x18` and size, and interleave by name (`PG03/04/06/07` marked, `PG05` not). A new axis
  *does* discriminate a tool: every mip level *k* is the **truncated mean of the matching 2^k × 2^k
  block of level 0**, `sum >> 2k`, in the stored components — **81 of 81** marked pass (*re-measured
  by the coordinator*), and the control is the same test failing on a coherent block of unmarked ones,
  the `L*M.0` and `L*.0` families. It passes on 166 unmarked too, so it names the **tool, not the
  batch**. The **exporter is not identifiable**, a negative with its control: a byte sweep of all 22
  binaries for the literal `Texm` returns **one** hit, `Ngi32.dll:0x10007e7c`, which *builds* a header
  for a texture made from nothing and zeroes both `+0x14` and `+0x18` — so the search can find a writer
  of this header, and the one it finds is the engine's own; no `.tga`, `.bmp`, `.pcx`, `.psd`, `3ds` or
  `Photoshop` string occurs in any of the 22. Two corrections fall out: the 65 textures whose payload
  exceeds the pyramid are **not truncated tails** (the leftover is the `Page` chunk to the byte, and
  all 518 `Texm` members account for every payload byte), and `+0x18` is a **colour**, non-zero on 47
  of 393, on the palettised ones an index whose entry is near the image's own mean
  ([02-texm](docs/02-texm.md)).
- [x] ~~What IAnimation node mask bit `0x10` does~~ — closed 2026-09-18: it lays the node along the
  ground under it. Slot 8 mirrors the bit into the node record's byte `+0x113` — nothing tests the mask
  word against `0x10`, so the byte is the whole path — and the pose walk then turns the node's world
  matrix by the rotation slot 31 left on it and writes the translation back, so the node tilts where it
  stands. Set by the ground contact on a `CONTACT_PLACE` contact's carrier. ~~Set on twelve nodes in the
  game: the belts of the three tracked chassis.~~ **Corrected later the same day**: `CONTACT_PLACE` is
  worked out from the state's end pose as well as read from the file, so it reaches 2229 of the 2634
  contacts and every walker's feet, not twelve belts (see *Contact record flag `0x20`* below).
  Implemented ([28-chassis](docs/28-chassis.md), [24-motion](docs/24-motion.md)).
- [x] ~~Who sets an object's material track (`ILifeSystem` slot 16), and who calls IAnimation slot 27~~ —
  closed 2026-10-01, **read**, and **seen** for a building, a unit and a captured unit. The published
  "no caller of slot 16" was false.
  - **Three callers, all in `iron3d.dll`**, each on the `ILifeSystem` a record keeps at `+0x48`. The
    building record's step (`0x10033020`, at `0x10033072`) and the unit record's takt (`0x10075680`,
    at `0x10075727`) write the clan record's `+0x14`, its **sign**, of the clan the record holds at
    `+0x24`, **every game frame**; the unit record's bind (`0x10074d30`, at `0x10074da0`) writes that
    clan's index, which the takt replaces a frame later. A single-player game sets clan *i*'s sign to
    *i* (`0x100a2420`); a network game takes it from the session table (`0x100a23e1`).
  - **A capture changes it**: it rewrites the record's clan (`0x10033012` for a building; the unit
    record's slot 2, `0x100355a0`, which Enter calls at `0x10072035`), and the next frame writes the
    new sign.
  - **The draw** reads it at one place, the mesh draw's slot 15 call (`AniMesh.dll:0x10014dee`), and
    both manager fetches turn a track past the material's count into 0 (`World3D.dll:0x1000322f`,
    `0x10003709`), so only the two eight-track materials change with the clan.
  - **Slot 27** (`AniMesh.dll:0x10005970`) is camouflage: the ground contact calls it with the face
    under the machine while its detection shield's state `0x600` reads `0x1000`
    (`Control.dll:0x1001a95d`), and with an empty reference otherwise.
  - **How it was missed, and the control.** The pointer comes from `QueryInterface`, which a search
    from a stored global cannot follow. `analysis/slotcalls.py` searches from the request: 116
    `call [reg+0x40]` in the install, 10 on a pointer that may be interface `0x16`, 3 of them the
    writers. The control is slot 10, where the same search finds `MBehaviour::Capture`'s three calls
    and the bind's among 223.
  - *Measured*: 905 materials, 860 of one track, 43 of two, 2 of eight (`B_LBL_01`, `R_LBL_01`, both
    on `PG27.0`, tracks 0–7 naming cells 0, 6, 5, 4, 3, 2, 1, 7). 157 of 15153 batches draw a
    multi-track material. Placed in the 29 missions: 133 of 167 buildings and 209 of 254 robots wear
    one, 0 of 42 heroes.
  - *Seen*: Enemy 1's Medium Mine wears cell 6 and the player's Small Bunker cell 0 ("Let's Play -
    Parkan: Iron Strategy, Part 6.5", 37.4 s, 2:15); the vacant LWW-2, of the neutral clan 3, wears
    cell 4 (3:37) and the arrow once captured (Part 6, 7:30). Campaign 02's Outpost emblem (Part 3,
    1:22) is cell 6 in the emblem's own diamond quad, the enemy's sign.
  - The engine drew a building on its owner's track, a unit on track 0, and changed nothing on a
    capture: units now wear their clan's sign and a capture re-looks the target
    ([07-objects](docs/07-objects.md#who-picks-an-object-meshs-material-track--read),
    [27-ownership](docs/27-ownership.md)). Remainders, queued: a captured building's emblem is unseen,
    a network game's signs, and what camouflage wears.
- [x] ~~How the weather is drawn~~ — closed 2026-10-01, **read**, and **seen** for the dust and the
  lightning; the rain stands on the read alone.
  - **Rain and snow** are `CRain` (`Terrain.dll:0x10075d00`) and `CSnow` (`0x10075560`), each owning
    one particle system (`0x10072b40`): **up to 1000 points** kept in the camera's box, from 2 to 50
    ahead and as wide and high as the view is at 50 (`0x100759dc`), the count 1000 × intensity ×
    min(1, V ÷ V₀). Each draw moves them by the velocity — **(0.5, 0, −4) a second for snow** plus a
    flutter of 0 to 1 on every axis, **(0.5, 0, −60) for rain** — wraps what left the box in at the far
    side (`0x10073410`) and spawns or drops to the count.
  - **The draw** is pre-transformed quads, 600 at most, depth test and write off, group 1 layer 8, in
    the `0x1000` pass after the world: a snowflake a square or a diamond 0.0195 × viewport width ÷
    field of view, shrinking with depth to a tenth; a raindrop 0.0065 wide, stretched from where it
    stood a frame before. Its colour is the keyframe's slot 19 with each channel held at `0x50` and
    alpha `0x96` (`0x1006ce63`, `0x1006d120`), unfogged; its material the start's `sky.wea` slot.
  - **The one gate is the camera's `ICamera2` mode, which must be 0.** Neither draw asks the
    landscape or a building anything, so it falls in the briefing, in command mode, through the
    cockpit and indoors — which is the "black field with stars" a doorway shows (Part 6, 28:15): the
    dust over the portal's fade quad, layer 5.
  - **Lightning** draws nothing itself (`CLightning`, `0x10071990`; its slot 4 is empty). Six seconds
    after a strike it draws the next one's time, rand ÷ 32767 × (1 − intensity) × 60000 ms on with the
    intensity held at 0.95 (`0x10071920`), then plays `env_lightning` at a point drawn anywhere over
    the landscape's box, 300 above the ground, sized (40, 40, 600), mirrored one time in two
    (`0x10071d70`). A bolt strikes the ground and does no damage. `env_lightning` is three blocks over
    0.75 s: a mode-1 sprite along (0, 0, 1), a kind-7 point light (7, 7, 10) of range 100 × the
    frame's 40, and `atm_light1.wav`. The flash is that light on the vertices, through the shade's own
    lighter; neither the sky nor the scene colour flashes.
  - *Measured* over the 29 atmosphere files: the snow slot is `SNOWFLAKE` on 23 and `DUST_ADD` on 6,
    and all 6 `DUST_ADD` files snow the whole day; the rain slot is `RAIN_DROP` on all 29, of which 8
    rain; 15 of 29 start some weather.
  - *Seen*: C03 M02's dust matches the engine's in count, size, shape and colour (about 35 against
    about 40 in a 500 × 320 patch of sky; Part 5 1:55, Part 6 2:00); the ground lights at 9:09.7,
    9:17.5, 9:25.6, 9:32.1, 9:46.9 and 9:54.9 of Part 6.5, gaps of 6.1 to 8.1 s against the read's 6
    to 9, each flash bright for about 0.4 s.
  - **This corrects [10-sky](docs/10-sky.md)'s own inference**: the world's view is not mode 1. The
    scene camera is mode 0, and the weather returns at any other mode yet is seen everywhere, so the
    sky's screen-wide quad is drawn there, first of all.
  - The engine drew no weather and now draws all three as read
    ([10-sky](docs/10-sky.md#the-weather--read-and-seen)). The engine's flash stops at the texture's own colour
    where the recording's goes on to a pale lilac-white, the stand-in of the lit colour held at 1.
- [x] ~~Why the engine's haze is heavier, its ground paler and its clouds hard-edged~~ — raised from
  every briefing pair since Campaign 02 and closed 2026-10-01, **read** and **measured** against the
  recordings. Four causes for the ground and one for the clouds.
  - **The lit colour.** `UseDXLighting` is compiled 0 (`Terrain.dll:0x1005fcce`) and nothing writes
    it, so no device material is ever built: every lit item, mesh batch and landscape cell alike,
    goes through `CShade::ShadeIndexedStrided` (`0x1004df70`). It adds the material's ambient to the
    lights' sum and takes **the larger of that and the scene colour** (`g_FastProc` `+0x50`,
    `Ngi32.dll:0x100248a0`, `0x1001bdd0`, `0x1001d980`, `0x1001ffc0`). Past 1 a channel is kneed,
    c ÷ 6 + 5 ÷ 6 to 7 and 2 beyond, the diffuse is held at 1 and the excess goes to the specular
    (`0x1004f26d`–`0x1004f648`), which the device adds after the texture. The engine added the scene
    colour to every lit vertex and held the sum at 1.
  - **The fog** is each vertex's specular alpha, where the shade writes 1 − (d² − start²) ÷ (end² −
    start²) (`0x1004f187`–`0x1004f213`): linear in the **squared** distance, the same for landscape
    and objects. *Measured* on C02 M04 at briefing time 43.5 s: the generator is about 290 off and the
    fog ends at 498.5; a linear fog keeps 0.42 of it and leaves no green under 98, the recording's is
    (64, 77, 16), and the squared fog keeps 0.66.
  - **The blend space.** The game's arithmetic is on stored values; the engine decoded to linear,
    blended there and encoded, 22 levels paler on a half-fogged mid-grey.
  - **The ground's materials.** The landscape's UV unit is 1024, not 256 (`0x10035070`); stream 18
    maps a microtexture, track 1 of the same index of `Land2.wea`, drawn doubled; and a face's second
    byte indexes `Land1.wea`, drawn over the first on stream 14's alpha. Of 15011 edges between a
    two-material and a one-material face 7554 carry 1.0 and meet the second material and 7436 carry
    0.0 and meet the first. The engine had the mix reversed and the name from `Land2.wea`.
  - **The clouds** are the one lit sky item (flags `0x14`, `0x1007aaf1`) and carry a fog of their own
    from 5000 to a third of the dome's radius (`0x10077c43`), which keeps 1 at the apex, 0.77 on ring
    1, 0.07 on ring 2 and nothing from ring 3 out. The cap's `+0x3c` stream is its normals, not the
    clouds' colours, as [10-sky](docs/10-sky.md) had it.
  - *Measured*, recording against engine over the same areas: C02 M04's hill behind (35, 57, 11)
    against (37, 61, 13), where it was (91, 136, 27); C02 M01's near ground (27, 50, 11) against (29,
    53, 12), where it was (56, 93, 19); C03 M02's sky (158, 8, 21) against (161, 9, 22), where it was
    (102, 20, 20).
  - **The tool was biased**: `analysis/playthrough.py` wrote its JPEGs in the video's own BT.709
    values, read back as BT.601, so every grabbed frame's greens were about a tenth too bright.
  - Three stand-in rows leave the engine's table — the dome's fog, the linear decode and the lit
    colour held at 1 ([10-sky](docs/10-sky.md), [03-terrain](docs/03-terrain.md),
    [02-texm](docs/02-texm.md)). Queued: C03 M01's lava, which this did not explain, and the lit
    colour's remainders.
- [x] ~~What lies below the dome's rim, and which views carry mode 1.~~ — closed 2026-10-03; the
  line was **stale** as asked, and its remainder is **read** and **seen**. Both halves had been
  answered on 2026-10-01 by the weather's branch (`8a52927`): the scene's own camera is type 0
  and the sky's screen-wide quad is drawn there first of all, only type 1 skipping it
  (`Terrain.dll:0x1007a325`, re-read by the coordinator: `call [edx+0x60]`, `cmp eax, 1`). What
  was left was what the quad paints and what the device is cleared to under it.
  - **It paints the fog colour, not the scene colour.** Its colour is in its vertex stream: the
    stream block at the sky's `+0x1f4` gives the diffuse as the sky's `+0x70` at a stride of 0
    (`0x10079698`), and the sky's draw writes the fog colour there every frame (`0x10079b3f`),
    three instructions after making it `FOGCOLOR`. The item is unlit, so the material block the
    earlier derivation leaned on never reaches it; that block only supplies no texture and
    blend mode 0, opaque (`CShade` slot 3 with index 0, `0x100785f5`).
  - **The colour buffer is never cleared.** `World3D.dll!stdRenderGame` opens a frame with the
    render's slot 10 (`0x10013ca1`), whose one `IDirect3DDevice7::Clear` passes
    `D3DCLEAR_ZBUFFER` alone (`Ngi32.dll:0x10007d32`, re-read: `push 2`, z 1.0). The control: of
    `Ngi32.dll`'s three calls through `+0x28` the sweep finds that one as the only device
    `Clear`, and none of its three surface blits can fill. So the quad is the frame's clear.
  - *Seen*: C02 M04's briefing at 43.5 s (Part 4, 16:12.5) shows (106, 172, 22) in the band
    below the dome's rim, against a horizon of (107, 172, 25) and a scene colour of
    (86, 111, 67); C03 M02's opening shot (Part 6, 0:49.7) is one red through the rim.
  - **The engine was right in effect**, clearing to the fog colour; the clear is now named for
    the quad and pinned, and the M1 row is gone
    ([10-sky](docs/10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).
- [x] ~~What the colour filter's slot 5 computes.~~ — closed 2026-10-03; the line was **stale**
  as asked — read on 2026-09-22 (`6bed1b9`): the object is the shader component's one state,
  and slot 5 (`Terrain.dll:0x1004f900`) returns green = min(255, 7 × 0.33 × (R + G + B)) with
  red and blue 0 and the alpha kept (re-read by the coordinator; the constants at `0x1009b360`
  and `0x1009b35c` are 0.33 and 7.0). What was left was that the engine drew nothing of the
  infrared. **Read through, seen, and drawn.**
  - The state's bit is read in nine places, all in `Terrain.dll`. The shade's two lighters
    (slot 8 at `0x1004e0ad`, slot 3 at `0x1004c6bd`) turn the item's material diffuse, specular
    and ambient and the scene colour into 7 × 0.33 × (R + G + B) of green, in floats and
    unheld, **before any light is summed**; slot 4 puts an effect sprite's diffuse through
    slot 5 (`0x1004f8ee`); the sky filters its fog colour and every dome vertex colour
    (`0x10079b1e`, `0x10079ba1`); the sun filters slot 17's colour and skips the flare and its
    lift of the main light (`0x1007d95f`, `0x1007e7ee`); the snow and the rain filter their one
    colour. The item renderer's two tests sit behind `UseDXLighting`, which ships 0.
  - **No light's colour, no texture and no fog range is touched**, and the camera sets the bit
    for its own render and clears it before it returns (`0x1008481a`), so the HUD is left as
    it is. The sky's `0xff00ff00` is its constant white through the filter — **a vertex
    colour, not a write mask**, as this queue had it.
  - Counts: of 414 calls through a slot 7 across the install six test the flag, and of 658
    through a slot 5 six pass a colour to the state just tested; the control is that the sweep
    finds the three callers already published and three more.
  - *Seen* once: C02 M04, Part 4.5 (C9kZR__WpIQ), 3:14.9–3:15.5 — the lamp goes white, the sky
    from (181, 214, 64) to (0, 253, 0), sunlit ground from (101, 111, 23) to (0, 252, 0), and
    the radar's red dot stays (220, 46, 4). One flip in 4995 cockpit frames of 8107 sampled
    every 3 s over all 19 recordings; the control is the repair and camouflage lamps, lit on
    48 of training mission 1's 49 cockpit frames.
  - **The engine was wrong**: it had the switch and drew nothing. It draws the view now, and
    the M9 row loses the infrared. Not read: which game views share the unit's view flag — the
    engine applies it in every play view, the briefing excepted
    ([10-sky](docs/10-sky.md#what-the-infrared-does-to-a-frame--read-and-seen)).
- [x] ~~Whether any caller besides the round's hit test and the collision pass hands a face
  query a triangle mask carrying 2 or 16~~ — closed 2026-10-03 by read: **nothing else does**.
  31 filters are filled in the install, in seven modules, and 29 carry neither flag. Flag 2 is
  **excluded** by one, the collision pair's face filter (`Control.dll:0x1001dbce`, the
  push-out's fourth argument at `0x1001e007`), unless the mover's flags carry 8; flag 16 is
  **required** by one, the door test the push-out builds from a copy of that argument
  (`AniMesh.dll:0x1000dba2`, `0x1000dbba`).
  - The search (`analysis/filters.py`) is built on the write, not on the constructor's call: it
    follows `esp` through every function and prints the eight words of every stack block
    handed to a call at a face-query slot — interface `0x18` slots 6, 7 and 8, the world's
    slots 10 and 12, interface `0x20` slot 10 and interface `0x25` slot 3. 3581 indirect calls
    at those six offsets; 34 pass a filled filter and one more reaches the visitor directly.
    15 are stored word by word, the round's among them, and 16 go through a constructor.
  - By their triangle words: 0/`0x24` on two (the round, `Control.dll:0x1001d9d0`, and the
    outer camera's line, `iron3d.dll:0x100384d0`); 0/4 on the pair's segment; 0/8 on the
    walker's three ground queries; 0/0 on 23 — every sight, every placement, an effect's view
    test. **The control**: the round's inline filter and the collision pair's three are all
    listed.
  - The limit, queued: a filter filled off the stack and passed as a loaded pointer is not
    seen, and 20 such arguments were not read one by one.
  - **The engine was right.** Corrected on the way: docs/07 had the visitor testing the
    triangle against its filter's `+4`/`+8`; those are the node's masks, and the triangle's are
    `+0x18`/`+0x1c` ([07-objects](docs/07-objects.md#who-fills-a-face-querys-filter--read)).
- [x] ~~A captured building's emblem, and a network game's.~~ — closed 2026-10-03, **seen** and
  **read**, and it raised a line of its own.
  - *Seen*: in "training mission 4 teleport" (xoPlGMdKVSY) the neutral clan 1's Large Factory
    wears cell 6 in the briefing (0:36); the player's flyer takes it at 2:55.5, and from 59 m
    it wears the arrow, cell 0 (5:22.3), with no load between. "Tricky Tellus mission 3"
    (CxlS0fqCI5M) shows the same on the enemy's Small Outpost (cell 6 at 0:29, taken 13:25,
    the arrow at 14:29); that recording was not checked for loads.
  - *Read*, the network game: the frame's walk over building records
    (`iron3d.dll:0x1007db30`) tests the game's `+0xe4` and then steps a record only when its
    clan is the player's (`0x1007db57`–`0x1007db64`, re-read by the coordinator), and the step
    is the only caller of the sign's setter a building has; so a building that is not the
    player's keeps the constructor's 0 on that machine. Units are signed everywhere: their
    walk (`0x1007d6e0`) has no such test.
  - *Read* and *seen*, a load: every clan's sign is 0 after one — queued as a line of its own.
  - **The round corrected itself**: its first commit had the five stores with displacement
    `0x738` as every store into the sign; they are five of eight, three more reaching the
    record by its own address (`0x1005e6d8`, `0x100a3bbd`, `0x100a3c05`), all behind the
    network flag or session, so the conclusion stands. The trap is a bullet in docs/09.
  - **The engine was right** on a capture
    ([07-objects](docs/07-objects.md#in-a-network-game-and-after-a-load--read-and-seen),
    [27-ownership](docs/27-ownership.md#capture--read)).
- [x] ~~What a camouflaged machine wears.~~ — closed 2026-10-03 for the hero, **read** and
  **seen**; its remainders are queued.
  - **The face's first material, and nothing mixed.** `IAnimation` slot 27
    (`AniMesh.dll:0x10005970`) asks `CWorld::GetWorldFace` with 8 and keeps the answer's
    `+0x74`, which the landscape (`Terrain.dll:0x100200d0`) fills from byte 4 of the file's
    face (`0x1001add0`–`0x1001adeb`); the second material goes to the record's `+0x58` and no
    further. On a floor or a bridge it is the struck batch's own material
    (`AniMesh.dll:0x100135c8`), a building forwarding the query to its mesh
    (`Terrain.dll:0x10056c10`).
  - **The draw swaps one word of each batch's descriptor**, the material
    (`0x10013595`–`0x100135b2`, re-read): every batch takes it, with the mesh's own texture
    coordinates, normals and flags, on track 0, so no emblem. What turns it off is the
    shield's state alone (`Control.dll:0x1001a923`).
  - *Seen*: "training mission 1 line of fire" (9wNogdbFvec), 3:38.4–3:40.4, outer camera —
    every part of the hero in the island's olive grass, opaque, shaded by its own normals, its
    lights gone; its own skin at 3:40.43. A flyer in flight wears the ground under it. Firing
    and being hit do not put it out (725 of 725 samples of "Tricky Tellus mission 2").
  - **This queue's "no recording looked at shows camouflage on" had not looked**: the lamp is
    lit on 279 of 299 cockpit samples of training mission 1.
  - **The engine was wrong**, drawing nothing; the hero now wears the first material of the
    face its ground search holds, in its own view and from the outer camera. Still stood in
    for: a boarded bot, the AI's machines, and camouflage's cut of the signatures
    ([07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- [x] ~~The weather's remainders~~ — closed 2026-10-03, all four.
  - **The rain's flags `0x102`**, *read*: the sound is the 3D sound object's plain kind
    (`Ngi32.dll:0x1000cab0`, `0x1000e980`); `0x2` is the `DSBPLAY_LOOPING` its play passes
    (`0x1000eb15`) and `0x100` is `DSBCAPS_CTRLVOLUME`, what the volume slot waits for
    (`0x1000eb7e`). No flag asks for a 3D buffer, so it is heard alike from everywhere. The
    engine was right, and what was *inferred* is read; the M5 row is gone.
  - **The lightning's ground**, *read* and *measured*: the world's slot 8 with mask `0xfff` —
    the static at `0x100a6f54` is zero in the file and written by `0x100723d0` — nothing shut
    out, asked from the map box's floor. The landscape answers twice, without the liquid's
    sheet and without its bed, and keeps the nearer (`0x100218de`–`0x10021b79`). Of 118800
    lattice points over the 33 maps, 111446 have one face, 7353 a sheet and its bed, one lies
    on a shared edge and none has no face; **the bed is the answer on 7353 of 7353**. The
    engine took the sheet, and is fixed; the M5 row is gone.
  - **Who gives a camera a mode**, *read*: it is a camera *type* — the binary's own word,
    "Invalid camera type" — which `CCamera` makes of its name, 2 `REFLECTION_SHIFTED`, 1
    `REFLECTION`, 0 otherwise (`0x10083a54`), and hands over at `0x10085365`. Of the 38 calls
    through `+0x5c`, 36 push an argument and that one passes a value in a register with
    nothing on the stack; the control is slot 24, 8 of 65, all its getter. Every camera runs
    the sky's pass; only type 1 skips the quad; the weather and the flare are type 0's alone.
    Who calls the routine that hands it over is queued.
  - **The weather in a room**, *read* and *seen*: **it is not drawn there**, and the page's
    "it falls indoors" is taken back. `CBuilding::Render` ORs `0x200` into the view's flags
    while the camera stands in one of its rooms (`0x100599dc`–`0x10059a06`), and
    `CCamera::Render` withholds the weather's pass from a view carrying it (`0x10084790`,
    re-read). *Seen* on C03 M02's Small Bunker (Part 6): dust at the doorway at 28:16, none
    inside at 28:20 and 28:34, back outside at 28:42. The engine drew it indoors, and is fixed
    ([10-sky](docs/10-sky.md#the-weather--read-and-seen)).
- [x] ~~The lit colour's remainders~~ — closed 2026-10-03, all four, and two of them were one
  fact.
  - **A point light's highlight**, *read* through (`Ngi32.dll:0x100166b5`–`0x10016750`):
    2 (n·L) n − L against the vertex's unit vector to the eye, over the light's distance,
    squared `power − 1` times, times the light's falloff, times light colour × material
    specular. The two colours are packed × 255, rounded to nearest and held to a byte
    (`0x1001d940`, called at `Terrain.dll:0x1004f69f`). The engine took neither, and takes
    both now.
  - **The clouds' light list**, closed by *measurement*: which object's list rides along stays
    unread, and it does not matter — the lighter passes over a vertex past a light's range
    (`0x100165bb`), the cap's nearest vertices are 5000 up at the apex and 4580 up by 5341 out
    on the first ring, and of the 618 light blocks the largest range is 300 (`r_lightray_w`).
    One caveat, not rounded off: the lightning's light is 4000 ± 200 through its bolt's frame
    and reaches a first-ring vertex only from a strike 5341 away on ground more than 80 above
    the eye, for under a hundredth of its colour. **The engine's two lights were right**, and
    the row now says why.
  - **A sprite's fog** runs on the squared distance now, as the world's does. A narrower
    stand-in stays: the game puts one factor on a sprite's four corners, from the distance its
    item is built with (`Terrain.dll:0x1003c340`), where the shader takes each pixel's own.
  - **The "Outpost's" face** is Enemy 1's **Medium Mine** (`mmine01.dat`, mesh `fr_m_mine`),
    and its lavender was the **second light's highlight, which the game does not take**:
    `CSun`'s constructor calls the light manager's slot 18 with 0 on its second light and no
    other (`0x1007d023`–`0x1007d03b`), which sets bit 1 of the record's `+0x4c`
    (`0x10080aea`), and the shade asks no highlight of a light carrying it
    (`0x1004ed81`–`0x1004edb7`; all three re-read by the coordinator). `Effect.dll` has no
    call through `+0x48` at all — the control, the same sweep finding 91 through `+0x18` and
    `+0x34` — so every effect's light does leave one. The slope at briefing time 54 s:
    recording (139, 13, 23), engine before (191, 44, 74), after (142, 17, 27).
  - **A light's direction** goes into an item's frame by the transpose of the frame's 3 × 3,
    unnormalised (`g_FastProc +0x8c`); which shipped frames carry a scale is queued
    ([10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
- [x] ~~What a type-1, 2 or 5 pass does with its items' order.~~ — closed 2026-10-03 by read.
  `CreatePrimLayer` (`Terrain.dll:0x10031760`, table `0x10031ae6`) builds five classes. **Type
  1** inserts an item by its distance and walks the list from the top, **far to near**
  (`0x1003e090`, `0x1003dd10`; the add's binary search over 8-byte entries re-read by the
  coordinator); **type 2** appends and draws as filed (`0x10031ca0`, `0x1003d990`); **type 5**
  is type 2, drawn only while setting 26, `UseReflections`, is on (`0x10032940`); type 0 sorts
  by the vertex buffer an item draws through, not by distance (`0x1003f120`); type 4 is the
  factory's panic. The control: type 3's `CCamDistSortLayerVB` is built on type 1's class and
  shares its add, so the search that finds the one finds the other.
  - **The distance is to the item's first vertex**, the one its first index names (item slot
    5, `0x1003c340`, slot 6 `0x1003c4e0`), not its middle; a tie goes under the item filed
    later (`0x1003e135`).
  - **What is in layer 5** is mostly the batches whose word carries `0x100` (`0x1004557d`,
    re-read): 2953 of 15153, every batch of 46 materials and no batch of any other, the palm's
    704 `TF2` batches among them. Water is not: it goes to layer 1, or to layer 12 with
    `UseReflections` on and `UseEMBMReflections` off (`0x10044510`).
  - **The engine was wrong**, drawing the second list mode by mode in instance order and
    taking only word 8 and an ambient alpha below 1 as see-through. Each see-through batch is
    an item of its own now, far to near by its first vertex; sprites are filed by their first
    corner. **A palm's leaves stop writing depth again**, which takes back `ff28d5c`'s answer
    to the feedback's "z-layering of leaves seems reverse": rendered before and after from
    three views by the coordinator, the nearer leaves still lie over the farther, and 1274 of
    786,432 pixels differ in a crown's close-up. *Not seen* in a recording
    ([11-effects](docs/11-effects.md#effect-sprites-are-drawn-far-to-near--read-and-seen)).
- [x] ~~[M1] Which shipped frames carry a scale: the shade puts a directional light into an
  item's frame by the transpose of the frame's 3 × 3 and normalises nothing, so an item drawn at
  scale *s* takes *s* times the light.~~ — closed 2026-10-10: **one frame of the install's
  does, and it is no scaled object's** — the consequence the line drew was wrong. The frame the
  shade lights an item in is the class its own panic names `N3DSCALEDMATRIX`
  (`Terrain.dll:0x100a1644`): a matrix with its scale kept *beside* it (`+0x50`, the
  reciprocals at `+0x5c`, a class word at `+0x6a`), whose constructor (`0x100291a0`) divides
  the axes' lengths out of a class-4 or class-8 matrix. Four classes are ever made — 1, the
  identity, for the landscape's cells; 2, the sky's layers and the clouds; 4, the mesh draw's
  (`0x10048f50`), a node's matrix with the mesh's scale beside it; 8, `RenderEffect`'s, whose
  sprites are not lit — and `SetScale` (`AniMesh.dll:0x10014770`) and the pose walk multiply a
  node's translations and nothing else. So **a scaled object is lit as an unscaled one**: 216
  of the 864 placements carry a scale and none carries it in a matrix. All five builds of
  `g_FastProc`'s `+0x8c` are read now (`Ngi32.dll:0x10024260`, `0x1001ba50`, `0x1001f910`,
  `0x1001ca90`, `0x1001ca00`) and none normalises.
  - **What is left is a pose key's own matrix**, which `Ngi32.dll:0x10017e60` builds without
    normalising: (1 − *n*) I + *n* R at a squared length of *n*. *Measured* over 34049 keys in
    435 meshes, the count run again by the coordinator: 34038 give a rotation to within
    0.00017, 9 are all zero, `R_M_03`'s key 78, (0, 0, 71, 0), is the identity to 0.00001, and
    `o_tur_ba_09`'s key 20, (−32767, 0, 0, −32767) — the Large turret 09's `BTHQ_m1o1` at
    frame 47 of 102 — turns 116.57° and stretches √5 across its z. The control is the same
    formula on a quaternion of squared length 4, which gives the 5 its matrix's axis measures.
  - **The engine's unit light was right, and the census found a bug beside it.** Both readers
    normalised any key that was not zero, which made a **half turn about y** of the Medium
    chassis's left middle wheel at frame 19 of its roll's 21, where its five siblings hold a
    zero and the game's matrix is the identity. `key_rotation`, Rust and Python, takes the turn
    of the game's matrix for the two odd keys and leaves the other 34038 as they were. The
    stretch is not taken, which is what the M1 row says now; it and what was not enumerated
    are queued ([10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
- [x] ~~[M5] The line a room's mesh is asked along: the direction at the mesh's `+0x150`, whose
  writer is not read.~~ — closed 2026-10-10: **the room node's own z, as the engine had it —
  and the line's premise was wrong**, the triple at `+0x150` being no direction. It is the
  mesh's **scale**, the object's `+0x158` seen from interface `0x20` eight bytes in: (1, 1, 1)
  from the constructor and written by `SetScale` alone (`AniMesh.dll:0x100147ca`, as `+0x154`
  of the interface it is entered on), and the zeros slot 7 compares it with at `0x10026b40`
  are (1, 1, 1) once their initialiser has run (`0x100121f0`; both re-read by the
  coordinator). The node visitor (`0x100106d0`) brings the point into the node's frame and
  divides it by the scale; the triangle visitor (`0x100107a0`) passes a face whose stored
  normal has no z, tests x and y against its three edges and counts it under or over the point
  by its plane's height. *Measured* over the install's 177 rooms in 21 meshes, 125 points a
  room: on all 22125, 13345 of them inside, the game's reading and the engine's agree, and a
  line along x or y would too, the rooms being closed shells. The control: with each room's
  most level face left out, x and z part on 201 points. Nothing in the engine changed but the
  comment; the stand-in and its row are gone
  ([10-sky](docs/10-sky.md#the-weather--read-and-seen)).
- [x] ~~What sets camera flag 8, under which a camera draws neither the sky's pass nor the
  world.~~ — closed 2026-10-10: **the warbot designer, on the scene camera, and nothing
  else** — and the line was half stale, [37-designer](docs/37-designer.md) having held the
  writer while [10-sky](docs/10-sky.md) asked for it. The flag word is `CCamera`'s `+0x164`,
  set whole through `ICamera` slot 13 (`Terrain.dll:0x10084a70`); the module stores to it in
  three places and in no constructor — the setter, the render's clearing of `0x200`
  (`0x10084738`) and slot 14's zero (`0x1008542e`). Of the install's 375 calls through `+0x34`,
  29 carry a constant with bit 8 and **one** hands it to the setter as its one value:
  `iron3d.dll:0x10055c9b`, the designer's opening, with 9 (re-read by the coordinator); its
  four closings clear it. So flag 8 marks no kind of camera. It is the scene camera while the
  designer covers it, and the mirror's camera, handed the scene camera's whole word at each
  draw (`0x10083f0e`–`0x10083f20`), draws nothing either. The control: the same sweep for
  `0x200` returns eight, and the one with two values pushed is the known
  `Terrain.dll:0x100599f9` (`analysis/camflags.py`). The engine agrees as seen, the world and
  then the designer's black ground over the whole window, and was not changed; it does not
  skip the draw under it
  ([10-sky](docs/10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).
- [x] ~~Who calls `CCamera`'s `+4` slot 14 (`Terrain.dll:0x100852e0`), the routine that hands a
  camera's type to the buffering camera's slot 23.~~ — closed 2026-10-10, out of the flag's
  enumeration and outside the batch: **`World3D.dll`, for every object it makes**, a scene
  camera among them — `CreateObject` with 0 once the object is loaded (`0x10007d1a`) and with
  the game clock's word (`0x10032a38`) before it returns (`0x10007e6e`, a call through `+0x38`,
  re-read), `AddObjectToGame` and its siblings likewise. The mirror's camera is the
  landscape's: its own slot 14 (`Terrain.dll:0x1001fcd0`) builds the camera by its name, calls
  its slot 14 with the argument it was itself handed (`0x1001ff0e`) — the one call that gives
  a view a type other than 0 — and sets its flag word to 1 (`0x1001fff7`). The camera branch
  of the same round reached `0x10007e6e` from the other side, as the attach at which a mesh
  makes its view lights ([10-sky](docs/10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read),
  [03-terrain](docs/03-terrain.md#not-established)).
- [x] ~~Which light manager the gather passes over under bit 1 of the draw's mode: one whose
  registered object answers class 7 (`Terrain.dll:0x10047633`–`0x10047653`). What answers
  class 7 is not read.~~ — closed 2026-10-10, out of the view lights' line and outside the
  batch: **the sky's.** `CAtmosphere`'s slot 11 is `return 7` (`Terrain.dll:0x1006faa0`, the
  twelfth entry of the vtable at `0x1009bab0`, re-read by the coordinator), the atmosphere
  makes the light manager it owns (`0x1006f057`–`0x1006f062`) and the sun makes its two lights
  on it (`0x1007c7fc`, `0x1007cf12`). The only other `return 7` in a vtable is slot 0 of a
  `Behavior.dll` table. So an agent attached under a node whose record carries bit 0 at `+0xc`,
  and a draw carrying `0x400`, take no sunlight, and the placement ghost's want of shading,
  *inferred* from the recordings on 2026-10-01, is read. Which nodes carry the bit is queued
  ([35-hud](docs/35-hud.md#the-sky-is-the-one-object-of-kind-7--read),
  [11-effects](docs/11-effects.md#not-resolved)).

- [x] ~~[M1] Whether slot 17's alpha reaches a body's sprite: the sprite's four vertices carry slot 17's colour (`Terrain.dll:0x1007cd98`), alpha and all, 50 of 255 or less on 249 of the 656 keyframes, and what the device does with it is not checked against a frame ([10-sky](docs/10-sky.md#the-sun-and-the-moon-are-drawn)).~~ — closed 2026-10-31, read and seen, **and the engine was wrong**: it reaches the blend, both of it. `CSun`'s constructor gives the sprite's block render phase 2 (`0x1007cabf`), the item hands that to `SetPhase` (`0x10030386`), and in `Ngi32.dll`'s records for that phase (`0x10034cb0`, `0x10034b30`) the stage multiplies colour and alpha by the vertex's. So under blend 4 the disc is the texture × slot 17's rgb at the texture's alpha × slot 17's. The control is the flare's two blocks, which take the same phase (`0x1007cbc4`, `0x1007ccc9`) and whose intensity is a vertex alpha and nothing else. No black disc is ever painted: of the 84 black keyframes the 54 at 255 lie outside every body's window and the other 30 carry an alpha of 0. *Seen* at C02 M03's briefing, 10 s in, slot 17 (228, 239, 39) at 114 (Part 4, 0:42): the disc's core is (143, 183, 34) in the recording, (202, 238, 147) in the engine before and (142, 185, 34) after; the brightest pixel (162, 192, 44), white, and (163, 192, 39); the sky, the control, (106, 152, 35) and (109, 154, 38). `parkan_sim::sky::body_colour`; the stand-in and its row are gone.
- [x] ~~[M1] The one stretched pose key: `o_tur_ba_09`'s `BTHQ_m1o1` at frame 47 of 102, a turn of 116.57° stretched √5, whether a controller ever plays it; and a scale's other ways in, the placements `Control.dll` gives a unit's parts, `SetScale`'s callers on a unit and two stores at `+0x6a`.~~ — closed 2026-10-31 for all but the frame, which stays queued: **no controller plays it.** Both records naming that turret give the node one channel of frames 42 to 46 and have no states. All eleven keys that are no unit quaternion stand one frame past their node's channel: of 15 pairs of key and record **0 are reachable**, and the frame before each, the control, is reached on 15 of 15. `SetScale`: of 117 calls at `+0x3c` 39 have its shape, those on interface `0x18` are `World3D.dll`'s four adders, no module imports the three mirror adders, and of `AddNewObjectToGame`'s six callers only the two type-10 scenery sites hand a real scale (`iron3d.dll:0x100a4334`, `0x100a43e4`). `Control.dll`'s nine `PlaceObject` calls multiply no axis — six translations, two a camera's, one the walker's turn about a pivot. The two other `+0x6a` stores are no frame (`ai.dll:0x10002a5e`, a static identity; `Behavior.dll:0x10036311`, a 7 beside a `0xf`). The engine was right to leave the stretch out; the stand-in and its row are gone ([10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured), [04-missions](docs/04-missions.md)).
- [x] ~~The face filters the enumeration could not see: 20 values loaded from a field among the 159 non-stack arguments at the six face-query slots, and the landscape's two translating wrappers (`Terrain.dll:0x1001e280`, `0x1001e400`) with no caller found.~~ — closed 2026-10-31, read: **none of the 20 is a filter.** A query takes its object in `ecx` and these all push theirs: 11 a string at a font's slot 6, 3 an item at `IItemManager` slot 6, 4 a light at the light manager's slot 6, 1 an effect instance at slot 8, 1 a surface at `SetRenderTarget`. `analysis/filters.py receivers` sorts by it, and the 28 known blocks are its control: 23 in `ecx`, 5 not followed, 0 pushed. The wrappers sit in `QueryInterface` 1 and pop seven words: slot 11 has one caller of 344 calls at its offset (`0x1001a413`, the face under a point for `PlaceBuilding`), slot 5 has none of 658, the same search finding slot 11's as the control. The sort turned up two filters the listing passed over, that makes 34: the sun's ray (`0x1007e4c2`), and four rays of `CShade::EndDraw`, queued. **The engine agreed on what every filter carries and lacked the sun's ray**: a face on it sends the draw to the plain colour, with no flare and no lift of the main light (`0x1007e7d4`, `0x1007eba3`), now `scene::sun_line_clear`; that is on the read, set against no recording ([07-objects](docs/07-objects.md#the-filters-the-first-enumeration-could-not-see--read)).
- [x] ~~Two counts of slot 17's black keyframes that do not agree:
  [10-sky](docs/10-sky.md#the-sun-and-the-moon-are-drawn)'s 31 of 576 inside a body's window and 53
  of 80 outside it, quoted in `parkan_sim::sky` too, come out 12 of 541 and 72 of 115 by start and
  lifetime.~~ — closed 2026-11-10, measured, **and neither pair was a body's window.** The first was
  the verifier's own count, which asked every start opcode's window — rain, snow and lightning as
  well as the sun and the moon — so the six skies that snow `DUST_ADD` or storm all day counted
  whole days as inside; it reproduces exactly. The second took the lifetime for the window, and the
  lifetime only paces the arc: the start opcode makes the body and the stop deletes it
  (`CAtmosphere::HandleEvents`, `Terrain.dll:0x1006ffe6`–`0x1007000d`, *"Unable to delete atmosphere
  object"*). From start to stop, **12 of 545** keyframes are black inside a body's window, every one
  a window's first or last (six starts, six stops) and every one at alpha 0, and **72 of 111**
  outside, 54 at 255 and 18 at 0; the four between the two counts are the two 24-hour skies' 22:00
  sun start and its 24:00 stop, which never fires, none of them black (*corrected 2026-12-18*: the
  game scales a stamp in 32 bits, so those two skies' late stamps wrap and the 24:00 stop fires, at
  10:11:29; see the prologue's ground, below). **The claim stands**: a black
  slot 17 never paints a black disc. The weather's windows are the control, putting 7 black
  keyframes at 255 inside a window, all of them weather's and none a body's. The engine changed only
  its comment, and `verify` pins every number
  ([10-sky](docs/10-sky.md#a-black-slot-17-and-a-bodys-window--measured)).
- [x] ~~[M1] What the four rays of `CShade::EndDraw` (`Terrain.dll:0x10052d60`) test, with the
  filter {2, 0, 0, 0, 0, `0x8008`, 0, 0}, and the sun's ray's far end, half a figure of the view's
  (`ebp - 0x60c`) that is not traced, so the engine asks 10000 along.~~ — closed 2026-11-10, read
  and measured, **and the engine was wrong on the ray.** **`ebp − 0x60c` is the camera's far
  plane.** The draw fetches the camera's eight-word parameter block into `ebp − 0x61c` through
  camera slot 7 (`0x1007d991`–`0x1007d9a1`; `CCamera` `0x10084910` copies its `+0x13c`), and the
  word is the block's `+0x10`, which the draw's own projector takes for the far plane, accepting a
  point with near ≤ depth ≤ far and writing z = far(d − near) ÷ (d(far − near)) (`0x1007f290`,
  `0x1008bca0`); the ray ends ½ × far along the body's way (`0x1007dcca`–`0x1007dd8c`, the 0.5 at
  `0x1009a1fc`). So it reaches **500** from a unit's own camera, far 1000 on all 61 camera
  components (`Control.dll:0x10023937`), and **350** from the outer, command and briefing cameras,
  far 700 (`iron3d.dll:0x10038b5e`, `0x10036dba`, `0x10031532`), and the read settles which of a
  camera's values 0 and 1 is near and which far, which every doc had as a guess. *Re-read by the
  coordinator*: the block's address, the 0.5 and the outer camera's 700. **The four rays lay a
  robot's shadow.** `BeginDraw` (`0x10051590`) gates class 4 on `RobShadowsOn` (1) and everything
  else on `BldShadowsOn` (0), at most `MaxShadowsQty` (20) a frame, and no `shade.cfg` ships; for
  *r* < 10 `EndDraw` drops each corner of a 2*r* square along the light from 4*r* above to 100
  below, and the hits give the faces the square is laid on and its strength, the mean of 1 − 0.0001
  *d*² × 0.2 × the light's weight, so the shadow fades as the robot rises. The filter's mask is the
  landscape alone, and `0x8008` maps to bits on **0 of 275882** faces, against the water's `0x02` on
  3630 and the bed's `0x2000` on 6102. The engine takes each camera's far now and asks half of it;
  **it casts no shadow**, a stand-in queued with the three parts of the read that are *inferred*
  ([10-sky](docs/10-sky.md#the-lens-flare),
  [07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [x] ~~[M4] How a sprite whose material says opaque blends~~ (a stand-in row with no line here) —
  closed 2026-11-10, read and measured, **and the engine was wrong, though no shipped sprite reaches
  it.** An effect sprite keeps its material's mode: `RenderEffect` turns the index through the
  shade's table at `+0xbfc` (`Terrain.dll:0x10028907`) into the phase's `+0x5c`, the item copies it
  (`0x10028287`), and the render hands it to the device's slot 6 (`0x100302d0`),
  `Ngi32.dll:0x10008680`, which sets the record's five states. **Mode 0 is ONE/ZERO with blending
  and the alpha test off**: the whole quad is written, its alpha-0 texels too, so an opaque sprite's
  fade does not show — it draws whole until its fade is exactly 0, and then not at all. Mode 1,
  SRCALPHA/ZERO, no material reaches: the table holds 0, 4, 2, 3 and 5. *Measured* over the 3577
  references of the 923 effects, **no sprite block names a mode-0 or mode-1 material** — types 3, 4,
  5, 7, 8 and 9 are 2519 at mode 2 and 923 at mode 4 — and the control, the same scan, finds mode 0
  on the 78 type-10 blocks that name `L00`, `L22`, `NE_Gibs_Ice`, `NE_Gibs_Stn` or `R_RL_06`.
  **Every lump draws in mode 0 whatever its material says**: `Effect.dll:0x1000bdd5` writes 0 into
  the block it hands slot 16, so all 160 draw opaque, the 57 on `NE_Gibs_Aln` and `NE_Gibs_Anm`,
  whose materials say 4, and the 25 nameless among them. The engine drew modes 0 and 1
  alpha-blended; mode 0 replaces now, mode 1 is SRCALPHA/ZERO, every other mode drops alpha-0
  texels, and a lump has a look of its own at mode 0
  ([07-objects](docs/07-objects.md#how-a-material-draws-is-in-the-archive-directory)).
- [x] ~~Which nodes carry bit 0 at their record's `+0xc`, under which a hung part takes no
  sunlight.~~ — closed 2026-11-10, read and measured, **and the engine was wrong for every unit
  indoors.** The record is the node's 38-byte stream-1 record: the attach
  (`AniMesh.dll:0x10007300`–`0x10007367`, message 21, event 6) asks its parent's `IAnimation` slot
  29 (`0x10005b40`) about the node it hangs on, and slot 29's block carries the node's flags word at
  `+0xc` (`0x10005b90`–`0x10005ba7`). **Bit 0 is the interior**: it is on **273 of the install's
  1845 nodes**, in 21 meshes, every one an `i*` node of `fortif.rlb` — *counted again by the
  coordinator from the raw stream-1 words, without the toolkit's parser* — against bit 5 on the 28
  cockpits and bits 0 and 2 together on 177 rooms. What hangs there is whatever stands on the node's
  floor: `PlaceObjectOnWorldFace` makes a machine the child of its face's object at the face
  record's `+4`, which on an `AniMesh` is the walk-face visitor's node counter (`0x10007ef0`,
  `0x100080ee`–`0x10008107`, `0x1000d1d2`), and 8242 of `fortif.rlb`'s 15562 walkable level-0 faces
  lie on interior nodes. `0x400` is passed by **3 of the install's 345** calls through `+0x2c`, all
  in `iron3d.dll` — the placement ghost, a panel's view and the model views — where the same sweep
  for `0x800` and `0x1000` finds `CCamera::Render`'s two. Those three were already sunless here; a
  unit or the hero on a building's interior floor took the sun and now does not, the hero's cockpit
  with it. What the landscape answers the attach with is queued
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~[M10] Whether a cull mode changes for the mirrored reflection frame~~ — closed 2026-12-05,
  read, a negative with its control, and the engine was wrong in both frames: **the game culls
  nothing.** Render state 22 is set in four places, all in `Ngi32.dll`: the render's three draws
  (slots 18, 8 and 27, at `0x1000748f`, `0x1000764f`, `0x10007793`) set `NONE` when their flags
  carry 4 and `CW` when they do not, and the text draw sets `NONE` (`0x10007b66`). Of 1221 calls
  through `+0xc` and 140 through `+0x50`, 7 have 22 nearby; the control, the same sweep asked for
  state 152, finds exactly the reflection draw's two `CLIPPLANEENABLE` sets; and no phase record or
  blend record names 22. Every world draw carries 4 — a landscape item `0x414`
  (`Terrain.dll:0x10044627`), group 0's pass a literal 4 (`0x1003e6fc`, `0x1003ee66`), a mesh batch
  `0x404`, the sky `0xc`, 4 and `0x14`, a sprite 4. The engine culled the ground's back faces in the
  scene and its front faces in the mirror; all three ground pipelines now cull nothing, and 2092 to
  2798 of Tut_1's 307,200 pixels move, in the lake along its near shore. *Coordinator re-read*: `and
  al, 4; neg al; sbb eax, eax; add eax, 2` at `0x1000748f`
  ([03-terrain](docs/03-terrain.md#nothing-is-culled--read)).
- [x] ~~[M10] What the reflection camera's pass flags `0x120` leave out~~ — closed 2026-12-05, read
  and measured, its landscape half narrowed into the liquid's line. `0x20` drops a mesh's second
  pass (`AniMesh.dll:0x10014d2d`), through the shade's interface at `+4` (vtable `0x1009b15c`), whose
  slots 3 and 5 are `CShade::BeginDraw` and `EndDraw` — **the robot's shadow**, which docs/35 had
  *inferred*; `0x100` keeps `CBuilding::Render` from giving a camera in a room its `0x200`
  (`0x100599df`) and from draining the portal queue (`0x10059abb`). The control: a sweep of every
  vtable slot-11 draw that ends `ret 0x10` finds these, the landscape's and the atmosphere's, and
  nothing else that reads a pass bit. **Bigger than the flags**, the buffering camera's object mask
  (`CBufferingCamera::GetObjectMask`, `0x100830b0`) takes every class for camera types 0 and 1 and,
  for type 2, `REFLECTION_SHIFTED`, classes 1, 3, 7 and 10 alone (`0x48a`, `0x10081544`–`0x1008157f`),
  which the mesh draw tests before its nodes, its shadow and its effects (`0x10014ccc`): the
  install's mirror holds no robot and no round. The engine now leaves both out of its mirror, Tut_1's
  island targets losing their streaked images (5498 and 2636 pixels in two frames). **This corrects
  docs/03**: the mirror camera never sets its under-water flag (`0x10046658`–`0x1004666e`), so it
  draws the liquid's own faces wherever its eye stands, not the beds alone under a liquid; drawn so,
  the liquid covers what it mirrors, and the engine keeps it out as a stand-in on the recordings'
  word. *Coordinator re-read*: the four table entries ORed into `+0x2a8`, 2, `0x80`, 8 and `0x400`
  ([03-terrain](docs/03-terrain.md#what-the-mirror-draws--read-and-measured)).
- [x] ~~[M10] How far the water's bump map displaces its lookup~~ — narrowed 2026-12-05 to what no
  file of the game's holds, and the engine was right. The water surface writes its pass's six words,
  `EMBMCoeff00`, 0, 0, `EMBMCoeff11`, 1.0, 0 (`Terrain.dll:0x1002cd1e`–`0x1002cd66`); the pass start
  copies them to `0x100a5d10` (`0x1003d8bf`), and `Ngi32`'s phase setter sets stage 0's states 7–10,
  22 and 23 from them (`0x100087b1`–`0x10008887`). The map is `V8U8` — `CShade` makes it with flag
  `0x800000` (`0x10042619`), format 88, `DDPF_BUMPDUDV` — with du in the low byte (`0x10049341`). So u
  moves by 0.01·du, as the engine has it. Whether the device takes a signed byte as 1 at 127 or at
  128, 0.04 units across Tut_1's box, is the device's, and stays a stand-in. Docs/02's formats 88 and
  556 are answered with it, 556 being `L6V5U5`, which nothing asks for
  ([03-terrain](docs/03-terrain.md#how-far-the-bump-displaces--read)).
- [x] ~~[M10] What the water's mirror draws that the engine's does not~~ — closed 2026-12-17, read
  and measured, and the engine was wrong; one case narrowed into a line of its own. The mirror runs
  the sky's `0x800` pass, so it draws the nebula, the gradient over it and the clouds from the
  mirrored eye, where the engine drew the gradient alone; and it draws the liquid itself, a tenth of
  it over nine tenths of what it mirrors, for the cell draw sets the mirror's liquid item to an
  ambient alpha of 0.1 and blend mode 4, `SRCALPHA`/`INVSRCALPHA` (`Terrain.dll:0x100447d9`,
  `0x100447e6`), and all 1815 liquid faces at the fine level carry stream 14 at 1.0 on all 5445 of
  their corners (503 `WATER` faces on 7 maps, 1312 `ENV_NLAVA` on 4). The scene's camera never takes
  that write: under `REFLECTION_SHIFTED` it is turned past it (`0x1004478d`–`0x100447af`), and under
  `REFLECTION` it never reaches it (`0x1004449b`). Under `REFLECTION_SHIFTED` the mirror files its
  sprites in layer 6 and its see-through batches in layer 5, after the liquid in layer 1, whose
  depth hides every depth-tested sprite, so the engine's mirror with no sprite in it is right but for
  bit 8's, queued. A mirrored sprite's level is cut from the 256 square at 256 ÷ the field pixels a
  radian (`0x1001ff65`–`0x1001ff95`, the field the scene camera's, `0x10083ee5`–`0x10083efc`), 197
  through the hero's 1.3, so a building's 5 m effect sphere goes past about 98 m. The engine's mirror
  now draws the sky's three layers and the liquid at 0.1, depth-tested and written, after the solid
  batches: C03 M01's lava at briefing time 38 s goes from (150, 18, 21) and (136, 11, 16) to
  (115, 5, 10) and (122, 5, 11), Mission 01's lake at 91 s from (36, 38, 78) to (35, 36, 74). This
  **closes the stand-in of 2026-12-05** that kept the water out of the mirror on the recordings'
  word: the read now lets the mirrored image through (`5344097`;
  [03-terrain](docs/03-terrain.md#what-the-mirror-draws--read-and-measured)).
- [x] ~~[M10] The microtexture on a liquid drawn without its reflection~~ — closed 2026-12-17, read,
  and **the line's premise was wrong**: the "within 260 units of the eye over the field of view, at
  an alpha of at most 0.3" belongs to the ground's own microtexture passes on a device without render
  phase 9, not to a liquid. A liquid's microtexture is one item of its own (`0x1002b470`, which a
  liquid enters at `0x1002b49d`): every triangle of the batch, with no distance test (`0x1002b5f3`)
  and no fade (`0x1002b8da`), in the twin material whole, `WATER_M` or `ENV_NLAVA_M`, lit by its own
  colours, blended by `CShade+0x1930`, translate index 4, mode 5, `DESTCOLOR`/`SRCCOLOR`
  (`0x100412b3`–`0x100412ce`) — twice the microtexture times the liquid under it — depth-tested and not
  written, fogged toward `0xff7f7f7f`, in the layer after the liquid's. `REFLECTION_SHIFTED` clears
  its flag for a liquid in every camera (`0x1004480e`). **docs/03's table had `+0x1930` at index 1,
  mode 4**; it is index 4, corrected where it stands. The engine drew none; with reflections off it
  now draws the twin as a `Dst`/`Src` pass of its own, and C03 M01's lava comes out (159, 1, 1) and
  (155, 3, 3) with `LAV07.0`'s cells in it, the (155, 1, 0) docs/03 had worked out for the texture
  doubled through its twin (`5344097`;
  [03-terrain](docs/03-terrain.md#a-liquids-microtexture--read-and-measured)).
- [x] ~~[M12] How a building made in play is drawn, and whether the landscape's drawing is cut under
  it~~ — closed 2026-12-17, read, and the engine was wrong. There is one insertion and one way in:
  `CLandscape::PlaceBuilding` (`Terrain.dll:0x1000df10`) stands only in `ITerrain`'s vtable, slot 3
  (`0x1009a444`), called by action 20 as each building is made — by the mission's loader, `bcreate`,
  or a construction sphere's code 0 — and the insertion has the one caller, `0x1000e3ce`. In it the
  new corners and faces go to `CLadnscape::Patch()` (`0x1001e580`, from `0x10014518`) and the cell's
  draw order is rebuilt (`0x10064770`, from `0x10013f20`), once each, with no test of loading or
  playing. So the drawing is cut and the footing laid under a building made in play as under a placed
  one. The engine cut only the ground queries under a made building; it now lets the cut into the
  drawn landscape and lays the footing as each one is made, and as a load brings buildings back, pinned
  by an install test. The stand-in's "without a lightmap" was already wrong: node models carry their
  page, `fr_b_plant_00.0` on the Large Factory's. What stays a stand-in, read since and in the
  README's second table: the drawing cuts by a mask under its apron, and `bcreate`'s set-down is taken
  over the landscape uncut (`35cef19`;
  [03-terrain](docs/03-terrain.md#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)).
- [x] ~~[M14] What lights a building's footing~~ — closed 2026-12-17, read and measured against the
  recording, and it **overturns the premise of 2026-12-13** that a footing corner's zero normal
  leaves its band at the scene colour. The zero is a mark, which the basement builder writes and the
  piece builder too (`0x1000c124`); once the faces are linked, the insertion walks its vertex list
  (`0x100135e1`–`0x10013b94`), and a corner whose normal unpacks to exactly zero takes the sum of the
  normals of every new face at it, made unit (`g_FastProc` slot 13, `0x10013b16`) and packed by 127
  (`0x10013b3a`; the coordinator read the 127.0 at `0x1009a1ec`). Which faces share a corner is the
  builder's matching: by place within 0.01, the UV words and the blend — **not the height**, as
  docs/03 had it, corrected where it stands — and each face's UV is written from its own lowest whole
  tile (`floor` at `0x1008e260`, `0x1000d346`–`0x1000d4fd`), so faces in different 15.15-unit tiles
  keep their own normals where they meet. 0 of the 299,450 shipped landscape vertices carry a zero
  normal, and bit `0x100` plays no part. On Tut_3's briefing at 54, 72 and 79 s the tile-aware read
  comes within 3.46, 4.46 and 4.42 of the recording on the pixels the variants change, the old face
  normal 3.27, 4.61 and 4.34, a footing lit smooth 3.77, 5.31 and 4.82: the measure rules smooth out
  and does not part the other two. The engine now takes the tile-aware sums (`basement::band_facets`),
  and its stand-in and README row are gone (*corrected 2026-12-18*: the match compares the pair at
  `+0x18` too, which the stack fills, so within a tile a corner shares only with the corners its own
  triangles hand the same place, and an apex with none; the tile-wide sums are a stand-in again, below).
  What the uninitialised UV pair at `+0x18` holds is queued
  (`35cef19`;
  [03-terrain](docs/03-terrain.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)).
- [x] ~~[M8] A material's start stamp, from which its track is played~~ — closed 2026-12-17, read and
  measured, and **the setter was misnumbered**: it is slot 4, not slot 10 — the manager's vtable is
  `World3D.dll:0x100209e4`, and `0x10003ae0` stands at `0x100209f4` alone (the coordinator read the
  table). The stamp has two writers. The wear loader, slot 6 (`0x10003b10`), writes the game clock —
  `timeGetTime` and a base, less the time paused — into every entry as it reads it (`0x10003dca`),
  and `LoadMatManager` makes a manager per caller: every object `LoadAgent` makes loads its own
  (`AniMesh.dll:0x1000329a`), and `Terrain.dll` three more, the landscape's, `CShade`'s and the
  atmosphere's. Slot 4 has no caller: of the install's 1074 indirect calls at `+0x10`, the 85 with its
  arity and every one in `World3D.dll`, `AniMesh.dll` and `Effect.dll` were read, and none is on a
  manager; the control is the same searches for slots 3 and 5, which find `CShade`'s `0x100444fe`,
  `0x10045521` and `0x100454e6`. Mode 3 jumps by `World3D.dll`'s own `rand()` (`0x1001749f`), from
  seed 1; `DEFL_G`, the one mode-3 track, is named by `Material.lib` alone, where the same scan finds
  `HLP_RAY_R` in `static.rlb`. Of the 73 animated materials the 439 wears name, 66 loop and 7
  ping-pong, so the stamp shifts a phase and no more. `GetMaterialPhase`, slot 5, reads neither the
  stamp nor the mode, so the effect sprite's half was right, and it cuts its time to whole
  milliseconds (`0x10003748`–`0x10003753`), which the engine now does too. A model's track still
  starts at the world clock's 0; that row is read and waits on the engine (`0d10197`, `2265244`;
  [07-objects](docs/07-objects.md#the-start-stamp-is-the-objects-load--read-and-measured)).
- [x] ~~[M9] The stage sets 1 and 7 a 2D sprite may pick (slot 30), and how the 2D layer samples its
  pages~~ — closed 2026-12-17, read and measured, and the engine was wrong. Slot 30
  (`Ngi32.dll:0x10008750`) applies a state block per set, recorded as the device is made from 20
  candidate records at `0x10036a30` and nine filter triples at `0x10036da0`: set 1 is texture × diffuse
  with the texture's alpha, set 7 the same with the vertex colour's alpha, both sampling linearly on
  any card that filters — `MAXANISOTROPY` is never set, so the anisotropic option samples as linear
  does — and set 8, the font's, point-wise; no set touches the address mode. Of the 221 calls to the
  2D sprite draws, 220 pass set 1 and one, the satellite map's minimap (`0x1007494e`), set 7: all 53
  minimap pages are opaque and all 15 in `ui.lib` carry alpha, so set 7 is what lets the minimap's
  alpha slider work. The engine sampled nearest; it now samples linearly, held to the sprite's own cell
  on the page as the game's half-texel start (`0x1008f830`) holds it, and all 100 interface pages
  have one level, so no mip stand-in is left. The alpha was already the game's, every textured engine
  sprite but the minimap passing a vertex alpha of 1 (`b43a8c0`;
  [35-hud](docs/35-hud.md#the-stage-sets-and-how-a-page-is-sampled--read-and-measured)).

- [x] ~~[M10] Which reflection mode the recordings' machine ran~~ — closed 2026-12-18, measured:
  **`REFLECTION`, on both series' machines**; the lake's brightness under it narrowed into a line of
  its own. What parts the two modes in a frame is the mirror camera's object mask:
  `REFLECTION_SHIFTED`'s camera, type 2, takes classes 1, 3, 7 and 10 alone
  (`Terrain.dll:0x10081544`–`0x1008157f`), `REFLECTION`'s, type 1, every class
  (`0x10081518`–`0x10081542`), and a mesh whose class the mask leaves out draws nothing, its effects
  with it (`AniMesh.dll:0x10014ccc`). In training mission 1's recording (9wNogdbFvec) at 148.3 s the
  lake mirrors two dark bursts over the island's shore, the water under the shore's edge (26, 31, 60)
  against open water's (137, 220, 241): the hero's rounds bursting on a target, the autocannon
  counting down from 482 to 467. A round's hit plays on the round's manager, class 9, and a target's
  end on the target's, class 4, and only the type-1 mask takes either. The control is the island's
  cliff, landscape and class 1, mirrored at 240 s in the same recording, which both masks take. In the
  Let's Play (Part 5, PfAg6zSe-yM, 86 s), another machine, the lava shows its own texture plainly at
  (232, 13, 4) and (225, 11, 5) with the plant's stem mirrored in it, which only `REFLECTION` draws,
  its red past the about 124 `REFLECTION_SHIFTED` can reach (*derived*); no unit or round was found
  mirrored in that series. The engine still draws this install's own ini mode, `REFLECTION_SHIFTED`,
  and no switch draws the other (`81011a0`;
  [03-terrain](docs/03-terrain.md#what-the-recording-shows--measured)).
- [x] ~~[M10] Whether the water's mirror ever shows a sprite that goes without the depth test~~ —
  closed 2026-12-18, read and measured: **it can**, in a band at the shore. The engine's ground was
  wrong and is fixed; its mirror still draws no sprite. The landscape's segment test is one-sided but
  for a face whose flags word carries `0x08`, which it tests again with the segment's ends swapped
  (`Terrain.dll:0x1001dd56`–`0x1001ddd5`; the coordinator re-read the `and ecx, 8` at `0x1001dd59`),
  and the bit is on all 3630 water faces and on none of the 266,150 ground and 6102 bed faces. So from
  the mirrored eye, under the ground, a tested point is hidden when its line crosses the water plane
  over water and in view when it crosses off the water, and a sprite in view is drawn whole over the
  liquid and shows where it reaches past the shore. The answer is the instance's for a manager tick,
  kept in `+0xa0` bit 3 (`Effect.dll:0x10007f92`) and asked again only once the clock passes, so the
  first camera to draw an instance answers for every draw of that tick: under `REFLECTION_SHIFTED` the
  mirror, the frame's first draw. On the 11 liquid missions the placed buildings, trees and stones
  start 1978 effects and none carries bit 8; the control is the units of the same missions, 141 of
  whose 670 do. A tree's own explosion does (`exp_tree`, `exp_tree_30`, `exp_leaf`, three bit-8
  emitters each), on the tree's own manager, class 10, which the mirror takes. The engine's ground
  took the water one-sided; its sheet is now struck from either side (`landmesh::FLAGS_TWO_SIDED_BIT`,
  `Ground::segment_over`), pinned by a unit test and a `verify` check, so a line from under a lake
  stops on its sheet. Drawing the sprite waits on explosions filed on the exploding object's manager,
  where the engine files every `.exp` as the world's, and the row moves to *Read since*. What the
  mirror's answer does to the scene's own draw is queued (`19f85bb`;
  [03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
- [x] ~~What a footing face's second UV pair holds~~ — closed 2026-12-18, read, and it **corrects the
  closing of 2026-12-17** above, where it stands: the engine's tile-aware sums are a stand-in again.
  The pair at `+0x18` is the corner's stream 18, the microtexture's coordinates, which Patch hands on
  (`0x10014499`) and the basement builder never writes, so it holds what the stack leaves at the
  builder's depth: for a triangle's apex the address of the quad-edge it is handed by (`0x10002ef6`),
  for its second corner its own site's address (`0x10002df7`), and for its first the y of the first
  corner of the last piece the piece builder made (`0x1000c0fb`), both walks running from one depth
  (`0x10011cc5`, `0x10011ce9`), one value for the whole band. It is copied whole into the vertex list
  (`0x10015cef`), never stored to again, and never drawn, for a footing face (`0x300`) takes no
  microtexture pass. So within a tile first corners share a record with first corners and second with
  second, and an apex keeps its own normal: the match splits more corners than the tiles alone do.
  `basement::band_facets` shares a corner among every face of its tile, and is marked a stand-in with
  an M11 row in *Read since*: which corner of a triangle is which is the order of the game's
  quad-edge list, which `cdt.rs` does not keep (`611edee`;
  [03-terrain](docs/03-terrain.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)).
- [x] ~~What the landscape answers a unit's attach with, and any attach that names a node other than
  the ground's~~ — closed 2026-12-18, read, **the engine right**. The landscape answers no node: its
  walk-face query puts its own id at `+0` and −1 at `+4`, where a mesh puts the node
  (`Terrain.dll:0x10022527`, `0x1002253c`, `0x1002257c`). `PlaceObjectOnWorldFace` turns away only −2,
  so the unit is hung on the landscape at joint −1 (`CGameObject::AttachChild`, `0x1008a7a0`), and the
  agent's event-6 handler clears the interior byte and returns on −1 before it asks for `IAnimation`
  (`AniMesh.dll:0x10007321`–`0x10007324`): open ground is sunlit. No other attach names a node.
  `World3D.dll`'s three exports that make an object, `CreateObject`, `AddObjectToGame` and
  `AddNewObjectToGame`, take a parent and a joint, and all 16 of their callers (10 in `iron3d.dll`, 4
  in `Control.dll`, 2 in `ArealMap.dll`) pass −1. Of the install's 1074 calls through `+0x10`, 353
  take three arguments and 23 have a `DetachChild` within 80 instructions before them; five of those
  are attaches, the ground contact's placement, `AddObjectToGame`, `AddMirrorObjectToGame` and two
  re-hangs at −1 in `Behavior.dll` (`0x10014556`, the teleport's `0x100145eb`), and the control is
  that the sweep finds the two attaches already read. A loaded game hangs each object again at its
  saved joint (`World3D.dll:0x1000a0da`). The install tests
  `mission_04::the_hero_on_a_buildings_interior_floor_…` and
  `motion::the_hero_on_mission_01s_bridge_deck_…` hold the engine to it (`17a5049`;
  [11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~C03 M02's Large Factories' roofs, and the mine's glow~~ — closed 2026-12-18, measured, **the
  engine right since 2026-12-13**. The recording's antenna is the factory's deflector part, whose own
  load group hangs two `deflector` sparks, each a kind-7 light, (0, 0, 0.9) on (0, 1, 1), its range 7
  along the 4.85-long vane, 33.9, over the whole roof. The engine has run a part's load group since
  `2d6ee7c` (2026-12-13), after the sighting of 2026-10-03; that this was the roof's difference is
  *inferred*, and which change closed the mine's was not traced. The recording runs 42.4 ± 0.1 s ahead
  of the briefing, not the 42.7 the docs had. At matched times the roof by Enemy 1's deflector is
  (126, 13, 100) in the recording and (125, 13, 101) in the engine, the roof's band at 49.2 s
  (104, 12, 49) against (101, 12, 50), and under `mineglow` at 11.6 s (its range 7 × 30.59 = 214) the
  platform's underside (103, 20, 95) against (101, 22, 92) and the tower's face (55, 20, 38) against
  (53, 22, 37). A scene test pins the roof (`2607549`;
  [11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~The prologue's ground~~ — closed 2026-12-18, read and measured, **the engine wrong and fixed**,
  and it **corrects docs/10's account of the two 24-hour skies** and the entry of 2026-11-10 above,
  where it stands. It is the sun's place, not anything that falls with distance. The game scales a
  keyframe's stamp, clock seconds × day length ÷ 86400, in 32 bits: a two-operand `imul` keeps the
  low half and an unsigned `div` takes it over 86400 (`Terrain.dll:0x1006d545`–`0x1006d553`, re-read
  by the coordinator; the same at five more sites). Only a day longer than 49,710 s overflows, and
  only the two 24-hour skies, C01 M01's and C05 M02's, have one: 8 of the 656 keyframes wrap, 20:00 to
  06:11:29, 22:00 to 08:11:29 and 24:00 to 10:11:29. C01 M01's clock opens at 09:55, so its first takt
  fires the first sun's start, its stop and the second sun's start: the sun over the briefing is the
  second, 8° up and setting, not the first at 60°, and flat ground takes 0.19 of red from it, under
  the scene colour's floor of 0.33. The recording's 76–79 s is briefing 72–75 s; at 73.5 s the near
  ground is (22, 6, 0) against the recording's (19, 5, 1), where the engine had (51, 13, 0), and the
  Large Factory's front (104, 16, 1) against (104, 17, 4), where it had (182, 41, 1). The control is
  the rock pile facing the low sun behind the camera, which went brighter, (82, 24, 6) to (121, 30, 5)
  against (119, 29, 6), so this is no dimming; the fogged hills did not move.
  `parkan_sim::sky::stamp_seconds` and `Atmosphere.real_seconds` wrap the product as the game does,
  pinned by unit tests and an install test of the 8 of 656. The prologue's sky is queued (`bfa2994`;
  [10-sky](docs/10-sky.md#how-a-keyframes-clock-becomes-an-event-time),
  [11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~Whether a scaled object is lit as an unscaled one, against a frame~~ — closed 2026-12-18,
  measured and read, **the engine right**. C02 M03's briefing at 10 s (Part 4, Qqs8_i9IeUU, 0:42)
  frames the tip of the `s_tree_06` placed at (1074.7, 1468.4) at scale 3, about 70 m off, where the
  fog, ending at 465, keeps 0.98, and the second light, (0.79, 1.0, 0.53), falls on the leaf. The leaf
  at the foot of the frame is (54, 64, 5) in the recording and (55, 66, 3) in the engine; lit with the
  scale left in its normal the engine would draw (89, 98, 6). The control is a piece at the frame's
  right edge, (44, 56, 7) against (42, 56, 4) unit and (50, 62, 4) scaled. `Control.dll:0x10004690` is
  `IControl` slot 12, (this, kind, matrix): kind 3 writes `+0x264`, kind 1 `+0x2a4`, kind 2 both and
  the placement `+0x2e4`. Of the install's 375 calls through `+0x30`, 60 push three words and eleven
  hand an `IControl` a matrix: seven a `GetPlacement` copy with only its translation moved, three a
  frame of unit axes as the hero leaves a bot, and one in `Behavior.dll:0x10014530`, which nothing
  references. None has an axis longer than 1. Part 1's rock at 6:40 was not needed (`65d2710`;
  [10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
- [x] ~~What dims the hero's panel figure in the Teleport's pod room~~ — closed 2026-12-18, read and
  measured, **the engine right**, and it **corrects the twentieth round**, whose "nothing read carries
  a colour from the unit, its parent or its floor" (Mission 04, *Teleport*) is corrected where it
  stands. It is the hero's camouflage. In training mission 4's recording (xoPlGMdKVSY) the camouflage
  lamp, slot 2, is lit at 360, 400, 409 and 418 s, its icon at 205–211 against the infrared lamp's
  130. A camouflaged draw puts the floor face's material into every batch
  (`AniMesh.dll:0x10013595`–`0x100135b2`), and mode 2 overwrites only the self-light and the textures
  (`Terrain.dll:0x1004574c`–`0x10045788`), so the two lights fall on the floor's diffuse: black on the
  pod room's `B_COMP_4G`, 0.71 on `B_MTP_02L`, (0.87, 0.41, 0.47) on the stair's `B_MTP_01`. The
  dimming is inside the lighter, not after it: over the figure the 5th percentiles hold from the
  open, (94, 157, 75), to the chamber, (90, 152, 72), while the 95th of red and blue fall by 0.77,
  where a stage after the lighter would lower both; and it is not fog, for every Mission 04 horizon at
  that hour has more red than green and the figure green over red. At 408.0 and 411.4 s, between two
  floors, the figure is lit whole for one sample. The engine, camouflaged on the pod room's floor,
  draws the figure a flat (104, 128, 86), the 127 green held up to the scene colour (104, 57, 86) at
  01:30, and uncamouflaged lit, median green 172: the render behind "the engine lights the figure the
  same everywhere" had camouflage off. An install test pins it (`02c8465`;
  [10-sky](docs/10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured),
  [35-hud](docs/35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).
- [x] ~~The plant in C02 M03's briefing shot~~ — closed 2026-12-18, measured, and **its premise
  overturned: the engine fogged it all along**. The plant is the `s_tree_06` placed at
  (1042.1, 1043.9) at scale 4, 486 m from the eye, past the fog's end at 465, and briefing time 10 s
  is the recording's 0:42. The engine's leaf is (106, 147, 36) against a sky of (110, 153, 38), the
  recording's (106, 146, 36) and (108, 152, 38). The "pale white" was the screenshot's alpha: an
  opaque batch writes its texels' alpha into the frame, the leaf's mean 130, and a viewer that lays a
  picture over white showed (180, 200, 143). The window never showed it, for wgpu's `Auto` alpha mode
  takes `Opaque` on Metal. `parkan_render::capture` now writes every alpha as 255, pinned by a unit
  test and an install test that fails without it. A picture the engine wrote before `21e0ac9` can show
  a viewer what the window never drew, wherever it was looked at rather than measured by its colour
  channels (`21e0ac9`; [10-sky](docs/10-sky.md#fog)).
- [x] ~~[M9] Camouflage's remainders: the patch on the hero's back, and what puts camouflage out at the
  bunker's pod in Part 1~~ — narrowed 2026-12-18, measured and read; what is left is queued. **The
  patch is none of the 37 see-through batches**: the model faces +y, its feet reaching 0.33 forward
  and 0.27 back, and the 18 level-0 `NH_GLS` batches on `B_Up_m1o1` (8 to 25) are the canopy, their
  centres at y ≥ −0.06 and every normal's y +0.16 or more, none facing back; the Eye's `DEFAULT` faces
  up, and the other 18 are the same glass in the lower levels. On the hero's back stand the radar's
  `NH_RADR1` (batch 28, normal (0, −0.70, 0.46)) and the deflector's `NH_DEFL1` (batch 26), neither
  flagged, and what draws them dark is not read. **Camouflage goes out in the bunker's shaft, not at
  its pod** (Part 1, sampled ten times a second): the camouflage lamp falls from 96 to 63 between
  13:35.0 and 13:35.5 while the repair lamp, the control, holds at 121–122, and the gun bar takes its
  own skin in the same frames (13:35.2), so the shield's state changes, not only its look. The hero
  went down through the bunker's roof into a dark shaft at 13:32.5, its altitude and speed 0 from
  13:34, and camouflage goes out as it rises into the pod room; the bunker is taken 15 s later
  (13:50), so neither the pod nor the capture does it. The control is "Tricky Tellus mission 2", where
  the hero enters the Small Generator and takes it at its pod (7:27–7:32) with the lamp lit
  throughout, 89–90 against the repair lamp's 122–123. Besides the key and the AI's device manager,
  two things move the shield off `0x1000`: its own power test (`Control.dll:0x10026510`), whose
  `push 0x2000` at `0x10026561` is the one of the install's 29 that is not `MEM_RESERVE` for a runtime
  heap's `VirtualAlloc`, and the generic component setter for a state below `0x1000` (`0x10021f30`).
  Which of the two the shaft trips is queued. The engine was not set against the patch (`c56587c`;
  [07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- [x] ~~A loaded game's emblems: whether docs/07's own sighting of a captured warbot's arrow (Part 6,
  7:30) follows a load~~ — closed 2026-12-18, measured, **the engine right**. Part 6 starts *The
  Convoy* fresh from the campaign list (*THE FLAME OF LOGY*, chosen at 0:34), and no load comes before
  7:50: the game area's mean brightness, read on every frame at 60 a second, falls to a loading
  screen's level (under 22 of 255) only at the mission's own load (0:40–0:48) and at three black cuts
  in the briefing (1:26.7, 1:40.5, 1:47.8), all before play begins at 1:52. The control is the same
  measure finding Part 2's quick load at 6:32.4–6:33.0 (its minimum 16.2). So the warbot's arrow at
  7:30 is its taker's sign on a fresh start: the start gives clan 0 sign 0 (`iron3d.dll:0x100a2420`),
  and the capture hands the warbot its new clan (`0x100355a0`). The engine gives a captured unit its
  new clan's index as its `insignia`. Its keeping a clan's index across a load, where the game leaves
  every sign at 0, stands as the deliberate departure it was, the player's call; the other recordings
  were not swept for loads (`432acd5`;
  [07-objects](docs/07-objects.md#in-a-network-game-and-after-a-load--read-and-seen)).
- [x] ~~[M2] A robot's shadow: how its cell is laid on the square and blended with the ground, what
  `RobShadowSmooth` does, and which faces the walk between the corners lists~~ — closed 2026-12-18,
  read and measured, and **the engine casts one now**; four smaller unknowns are queued in its place.
  The item (`Terrain.dll:0x10054028`–`0x100544ee`) is the shade's own shadow block, diffuse 0 and
  ambient (1, 1, 1) over the page's texture and the robot's cell, drawn in phase 2 with blend mode 4,
  `SRCALPHA`/`INVSRCALPHA`, flags `0x10`, depth-tested and not written, its corners moved 16/65535
  toward the eye (`0x1002ec90`), and filed in group 1, layer 4. Its ambient alpha is the strength: the
  mean of the rays' fades × 0.2 × the light's colour length, held to 1, then × √cos between the way
  back to the light and the face's normal (the coordinator re-read the dot product and its store into
  the block's ambient alpha, `+0x15b4`); a robot of radius 10 or more takes the mean as 1. So the
  ground keeps 1 − *a·s* of itself where the cell's alpha is *a*. `RobShadowSmooth`, setting 13,
  hands the page's slot 11 a 0, and `Ngi32.dll:0x10024510` takes each texel but the last row and
  column to the floor of its 2 × 2 block's mean, in place, once. The page is a 4444 surface filled in
  software, cleared to 0 and the robot's triangles drawn `0xff000000` through the inverse frame plus ½
  (`0x10010820`); the cell follows the robot's level (slot 6, `0x100482c0`), 64 texels for levels 0–1
  and 32 for 2–3, and the cells age a frame at each frame's end (`0x10054970`). The walk between the
  corners is the fan about one of the first face's vertices, which tries each edge in turn, leaves
  each face by the edge before the one it came in by (the table {2, 0, 1} at `0x1009b3a4`), and stops
  after 50 steps (`0x100533ba`–`0x10053913`). In training mission 1 at 221 s the hero's shadow keeps
  0.37–0.55 of the grass beside it, and the read gives 0.36 under the engine's sun of that moment
  (weight 3.36). `parkan_sim::shadow` builds the square, the cell's raster and smoothing, the rays, the
  faces with their fans and the cut, and `parkan::scene::robot_shadows` draws them on the sprite pass,
  pinned by eight unit tests and an install test on Mission 01's ground; a lamp's push on the
  shadow's way is read and not built, a row of *Read since*. That the hero casts one in its own
  first-person view is *inferred* (`0e22e36`;
  [07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [x] ~~**[M2] A robot's shadow: its four remainders**~~ — closed 2026-12-18, read, **the engine wrong
  on three and fixed**, and a fourth wrong it was not asked about. *The sphere*: the draw asks the
  mesh's `+0x20` (`AniMesh.dll:0x1001506c`), the aggregate's interface `0x18`
  (`0x10007006`–`0x10007013`), whose slot 9 (`0x10014580`) answers the agent's sphere, the parts'
  header spheres joined; the engine had taken the sphere about the vertices it draws, and takes
  `Robot::collision` now, 2.18 m on the hero. 54 of the 296 units the 29 missions place, of 30 designs,
  have a radius of 10 or more. *The faces*: `ITerrain` slot 6 (`Terrain.dll:0x1001b100`), asked with
  {2, 0, 0, 0, 0, `0x2000`}, hands every fine face in the grid squares under x ± r and y ± r at any
  height, a liquid's bed left out and the water sheet in, the faces an insertion took skipped, and the
  cut keeps a face where all four corner segments cross its plane; the engine had taken the dry faces
  within r of the centre's plane. *The page*: the shade hands a `Page` record (`0x100507e3`) in the
  Texm order x, width, y, height, the 64-texel cells filling three quarters of it and the 32-texel
  cells the fourth, each 2 × 2 group going down, across and back up; the engine follows it, and no
  picture changes. **Found on the way**: the draw casts for class 4 alone, and a building's guns are
  class 3, so the engine's emplacements cast shadows the game's do not; they cast none now. *The
  order of the twenty* is the order the landscape draws its objects in, a `std::set` made each frame
  and keyed by each object's interface `0x18` address (`0x1001c593`, `0x10024660`, `0x1001c7d2`), so
  the allocator's and no file's: the engine keeps the nearest twenty, a settled stand-in
  ([07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [x] ~~[M10] What the mirror's answer to a bit-8 sprite's in-view test does to the scene's own
  draw~~ — closed 2026-12-18, **read**, where the twenty-fifth round had it *derived*, and the
  derivation half wrong; a lamp over the water is queued. What lets each object draw again after the
  mirror is `World3D!sendEndOfRender` (`0x10013d90`), interface `0x18` slot 13 on every object,
  called just after the mirror draws (`Terrain.dll:0x1008445c`) and after the scene's `0x800` pass
  (`0x1008466f`); for an effect manager it clears each instance's drawn byte and the manager's eye
  (`Effect.dll:0x10004d50`), and not the instance's answer (`+0xa0` bit 3) or its next test's time
  (`+0x30`). So the mirror's answer stands for the scene for the rest of the manager's tick, under
  either mode. But a bit-8 sprite the mirrored eye cannot see **is still drawn in the scene**,
  depth-tested; only a `0x400` beacon is lost from both. And the mirror answers only for the
  instances inside its own frustum, under `REFLECTION_SHIFTED` those whose line from the mirrored eye
  crosses the water plane inside the water's box. The engine still asks from the scene's eye, a row
  read since. *Coordinator re-read*: `0x10004d50`'s clear of each instance's `+0x145` and of the
  manager's `+0xa8` bit 2, touching nothing else
  ([03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
- [x] ~~Whether the engine's cockpit carries the briefing's seconds on the sky's clock~~ — closed
  2026-12-18, **read, and the engine right**. The sky's clock is `World3D.dll`'s game time, which
  stops only through `PauseGameTime`; `iron3d.dll` calls it, and `ResumeGameTime`, from one routine,
  `0x1005f620`, whose five callers are the game menu (`0x100656d3`), the help screen opening and
  closing (`0x10067895`, `0x10067935`), the Pause key (`0x100710e9`) and Esc while the pause byte is
  set (`0x1008d85c`); the briefing's start (`0x10031130`) calls none. The engine's sky reads the
  play's clock, which runs under the briefing and which Esc leaves where it stands, so
  `--skip-briefing --ticks N` is a briefing skipped at once; the read now sits in `App::sky_seconds`,
  and `the_cockpit_opens_on_the_sky_the_briefing_has_carried_on_to` holds five seconds of briefing on
  the sky's clock past Esc. Its remainder, the mission's loading, which the game's clock was taken to
  count and the engine's does not, was queued with the sky's `+8`; **corrected** 2026-12-18 by the
  twenty-eighth round: nothing writes the `+8`, and the 3.5 to 4.0 s the prologue measured was that
  run's phase on the machine's clock, not the loading
  ([10-sky](docs/10-sky.md#where-the-clock-starts)).
- [x] ~~What turns the prologue's nebula~~ — closed 2026-12-18, read and measured, **and the
  twenty-sixth round's turn corrected**: nothing turns it; it slides. Every takt the sky's update
  (`CSky` slot 3, `Terrain.dll:0x1007ac60`, handed the game time at `0x10070b3f`) writes all three
  coordinate sets again as (Kx/R + o, Ky/R + o): the nebula's offset (Δ mod 300000)/300000 on both
  (`0x1007aba0`), a tile along its diagonal every 300 s; the stars' on both every 100 s
  (`0x1007abe0`); the clouds' on x alone every 50 s (`0x1007ac20`). One diagonal offset, (0.130,
  0.252, 0.258, 0.260), fits the recording at 35, 72, 73.5 and 74.5 s within 1.9 to 2.1 levels,
  where the unslid cap stood 24.5 to 47.6 off and the turn of 19° to 23° 11.6 to 15.0, a shift and a
  turn about the apex looking alike through the thin arc of sky over the hills; the control, the
  same reconstruction against the engine's own frame, agrees within 0.3. The engine slides the three
  sets now, and its frame at 73.5 s stands 8.3 levels from the recording's, from 37.9
  (`the_prologues_nebula_has_slid_a_quarter_of_its_tile_by_73_s`, and a unit test of the periods).
  **Found on the way**: the stars are drawn, as the nebula's second texture at 15 times its scale on
  a device of render phase 4 (`0x10078633`, `0x100795e4`–`0x10079657`), which is what `ENV_STARS`'s
  blend bit 0 is for, creating `STAR0.0` for texture stage 1; docs/10 had had them "built and never
  drawn" since 2026-09-20, and the engine draws them now. And the game clips its world at a far
  plane of 700, so at C01 M01's 35 s the recording shows the nebula where ground lies 794 and 822 m
  along the view, which the engine draws in the fog's colour: a stand-in read since, M1, in
  `camera.rs` ([10-sky](docs/10-sky.md#the-layers-drift--read-and-measured),
  [The stars ride the nebula's draw](docs/10-sky.md#the-stars-ride-the-nebulas-draw--read)).
  *Coordinator re-read*: `0x1007aba0`'s `div` by `0x493e0`, 300000.
- [x] ~~What the sky's `+8` holds, the stamp the layers' slide is measured from~~ — closed
  2026-12-18, **read, negatively, with a control, and the twenty-seventh round's loading
  corrected**: nothing writes it. `CAtmosphere` makes the sky itself (`Terrain.dll:0x1006f1ba`),
  whose 0x560 bytes come from `HeapAlloc` with flags 0 (`0x1008ea30`); the sky's constructor writes
  its two tables and `+0xc` on (`0x10078180`), and its slot 2 stores nothing (`0x10079720`). None of
  the module's 1159 stores to `[reg + 8]` reaches the object, where the same search finds the
  constructor's `+0xc` (`0x10078224`), *the control*. The time it is taken from is `World3D.dll`'s
  game time, `timeGetTime` less the pauses (`0x10006c11`–`0x10006c44`), whose offset only a network
  time message writes, `SetGameTime` imported by no module; so where the layers stand in their slide
  is the machine's uptime less four bytes the heap left, and the 3.5 to 4.0 s C01 M01's prologue
  measured past the briefing's camera was that run's phase, not the mission's loading. A body's
  `+0x28` is stamped with the game time less the whole seconds from its keyframe
  (`0x1006ff6e`–`0x1006ffe1`), as the engine has it. The engine's `App::sky_seconds` is unchanged; a
  STAND-IN in `scene::sky_layers` and a row in the README's *Settled* say the phase is the machine's
  ([10-sky](docs/10-sky.md#where-the-clock-starts)).
- [x] ~~[M1] Which squares a building's patch lists, each of which the landscape's draw keeps at
  level 0 at any distance~~ — closed 2026-12-20, read and measured, **and the engine wrong**: every
  square whose closed box one of the faces the building's insertion laid meets. `CLadnscape::Patch`
  (`Terrain.dll:0x1001e580`) asks, of every square, each face this building's insertion laid, its
  pieces and its footing, filed as (−1, i) (`0x10011e4d`), handing export 203 the square's centre,
  the reciprocals of the cell's sides and 0.0001 for z (`0x1001ed12`–`0x1001ed45`); the map's own
  faces copied back below its count are not asked. Export 203 is `mrnParaIntersectsPoly`
  (`Ngi32.dll:0x10001c80`), a triangle against a box of ±0.5 with its faces counted in (`0x10001460`,
  `0x10001300`, the bounds at `0x100311f0`), so the box is the square's own, closed and 10,000 tall.
  Over the 167 placed buildings of 27 maps that lists 761 squares, 514 overlapped inside the box and
  247 touched only within a millimetre of an edge, where single-float rounding of a corner on the cell
  line decides, 3,208 of 9,602 such pairs coming out in; the engine's rule, every square holding a
  level-0 face the outer contour meets, listed 516, those 514 and two of KM_14's under an inner ring no
  laid face reaches. `terrain::Levels::reaches` now asks each laid face in single floats, and
  `every_placed_buildings_patch_lists_each_square_its_laid_faces_meet` pins the counts. The rounding
  is queued: single precision is *inferred*, and 47 squares hang on faces no corner decides
  (*corrected* 2026-12-20 by the thirtieth round: single precision is set by the device's end of
  frame, and asked in single floats in the export's own order the patches list 766 squares, 252
  at an edge and 52 of the 89 no corner decides)
  ([03-terrain](docs/03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured)).
  *Coordinator re-read*: export 203's name and address, its bounds of −0.5 and 0.5, and the 0.0001
  pushed at `0x1001ed14`.
- [x] ~~[M9] Camouflage's remainders: what keeps the deflector's box out of the ground's material,
  which setter puts camouflage out in Part 1's shaft, and a camouflaged machine seen from outside~~ —
  closed 2026-12-20, read, measured and seen, **the engine right on the box and wrong on a footing**.
  Nothing keeps the box out: the descriptor slot 3 builds for each batch (`Terrain.dll:0x1004501e`)
  takes the ground's handle in place of the material before it reads the node
  (`AniMesh.dll:0x10013595`), and the walk skips only a node flagged 1 (`0x10014e57`), so mesh flag
  `0x10` plays no part. It is dark because its face looks 22° below level, (0, −0.92, −0.38), with
  training mission 1's sun 56–60° up at 218.8 s: unlit, the scene's (40, 40, 40) times `L00.0`'s mean
  gives (16, 16, 6) against the recording's (19, 18, 9), the radar head's back and the right hand as
  dark in the same frame, *the control*; the engine, its sky's clock at 182–212 s, draws the box
  (16–20, 16–20, 7–9) and the radar's piece (99–124, 95–119, 37–54) against (109, 105, 44). The
  twenty-ninth round had compared the mission's first second, the sun 2° under the horizon. In
  Part 1's shaft the third lamp drops in one frame, 13:35.183–13:35.200, and neither candidate did it:
  the power test would fire below 0.27 of a group's level, which would turn a full sector red, and the
  top sector stays green over 13:34.50–13:36.48; nothing sends a detection shield a state below
  `0x1000`, its three senders the `H` row's `0x4000`, the device manager's `0x1000`/`0x2000`
  (`Behavior.dll:0x10019a10`) and the power test's `0x2000` (`Control.dll:0x10026561`), all found by
  the one search. So the player's own key is *inferred*, by elimination. A camouflaged machine seen
  from outside is training mission 2's let-go *LFW-2* at 331.75–336 s, on the Outpost's footing, not a
  deck, its altitude 11 and the target figure 13–14 m against 14.4 computed: grey all over, (22–45,
  24–45, 24–48), where the engine wore its own blue and yellow, a footing face having no map face;
  the insertion stamps footing faces with layer-1 slot 0 (`Terrain.dll:0x1000d9c4`), `B_S0` on Tut_2,
  and the engine now wears that, (29, 31, 38)
  (`mission_02s_camouflaged_flyer_let_go_on_the_outposts_footing_wears_its_foundation`). An enemy in
  the ground's texture is *seen* where the read sends one: *Interception*'s two gunless transports,
  `34tbwlk1`, walk in the slope's rock in Part 7, (57, 10, 6) on (62, 11, 7), until the uncamouflaged
  hero comes within 150 m, and turn to their own skins at checks of their own, 146.583 and 146.983 s;
  the engine does the same
  (`interceptions_transports_wear_the_ground_while_the_hero_is_past_150_metres_and_drop_it_inside`)
  ([07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen),
  [13-control](docs/13-control.md)). *Coordinator re-read*: the material override at
  `AniMesh.dll:0x10013595`.
- [x] ~~[M10] The lake's red under `REFLECTION`: what keeps the recording's red at about 0.9 of the
  sky's where the read keeps about 0.7~~ — closed 2026-12-20, measured, **the engine right and the
  line's premise overturned**: nothing does. The 0.9 was measured on a frame a target's explosion
  lit. Read at its own 30 frames a second from 145 to 160 s under its own BT.601 matrix, training
  mission 1's lake leaves its colour three times for 17 frames, 147.77–148.30, 149.83–150.37 and
  150.77–151.30 s, its red up 29 to 43 and its green 19 to 26, the island's grass turning orange and
  the sky not moving; the twenty-ninth round's (157, 242, 252) and (156, 248, 253) fall in the middle
  window. Over the 276 unlit frames the open water is (115–129, 212–228, 239–249), 0.66 to 0.72 of the
  sky's red, the read's 0.69 to 0.75. The light is the dummies': of `effects.rlb`'s 110 light blocks
  that start at (2, 1, 0) only `aim_exp_S`, `aim_exp_L` and `exp_leaf` last 0.6 s, no gun fires in the
  last two windows, and `Exp_anl_06.wav`, which only the two `aim_exp` play, is heard 0.14 s into the
  middle one (0.44 against a 99.9th percentile of 0.21), the cannon's own sound found the same way at
  147.71 s, *the control*. The liquid's light list reaches the doubled pass
  (`Terrain.dll:0x1002bf98`–`0x1002bfb0`, `EmulatePointLights` at `0x10043a9f`–`0x10043ac7`). The
  recording's colour pipeline lifts no red, the panel's saturated green at 143 s reading (40, 162, 41)
  against (40, 162, 40), and no module touches a gamma ramp, its interface ids unreferenced where
  DirectDraw 7's and Direct3D 7's are pushed twice each
  ([03-terrain](docs/03-terrain.md#the-lakes-red-at-150-s-is-a-targets-explosion--measured-and-read)).
  *Coordinator re-measured*: the lake at 150.0 s 0.86 of the sky's red, at 155.0 s 0.69.
- [x] ~~[M10] Whether a lamp whose reflection falls on the water goes unlit in the scene,
  *derived*~~ — closed 2026-12-20, *seen* and read, **the engine right and the twenty-ninth round's
  "no recording at a better rate" withdrawn**: the Let's Play `.webm` Parts are 3840 × 2160 at 60
  frames a second and 11.2 to 15.1 Mbit/s, where that round looked at the seven `.mkv` alone. In Part
  1, *The Arrival*'s briefing looks at map 11's bridges from 366 to 376 s; the eye fitted to the four
  green sign lights in each frame, 0.2 to 1.5 px, the two red lamps the fit leaves out landing 2 to
  4 px from their glows and a free field of view coming out 1.049 ± 0.007. The near half's east green
  (`f_signlight_g` at (533.8, 419.6, 146.3)) is dark from 369.07 to 371.48 s, out and back in one frame
  each way, its pylon's top bare against the sky, while a rise of the ground at (636.6, 308.9, 121.6)
  cuts the mirrored eye's line to it over 368.77 to 371.17 s, the same 2.42 s; its deck lamp, the
  mirrored line cut by the building at every eye, is dark in all 213 fitted frames while its twin on
  the far half, 30 m off, is lit in all 213, *the control*. The read is finished: nothing between the
  mirror's pass and the scene's sprite pass asks again, the test waiting on the manager's clock, which
  only message 28 writes (`Effect.dll:0x10003d6e`), pushed at one site, the takt
  (`World3D.dll:0x10006ce1`). The engine's `REFLECTION_SHIFTED`, its 256-px mirror, loses the green
  as the recording does and keeps the small deck lamp, which a screen-sized mirror would lose
  (`the_arrivals_bridge_lamps_go_dark_as_the_mirrored_eye_answers`). The twenty-seventh round's sweep
  was taken 83 ms in, the lamps' rims open: fully open at 1.5 s the mirror changes 8532 answers, for
  all ten lamps, not 560
  ([03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
  *Coordinator re-seen*: at 368.8 s four green lights, at 370.2 s the second pylon's top bare.
- [x] ~~[M1] How the game rounds at a square's edge when a building's patch asks of a square whose
  closed box a laid face only touches~~ — closed 2026-12-20, read and measured, **the engine wrong
  and the twenty-ninth round's counts corrected**: in single precision, set, not inferred. Each
  module's runtime sets double precision as it starts (`Terrain.dll:0x1008f7e5`), but the render
  device's end of frame puts single precision, round to nearest and every exception masked back
  whenever it finds the word otherwise (`Ngi32.dll:0x10006d07`–`0x10006d3f`), `World3D.dll` keeps the
  word about every library it loads (`0x10014acc`–`0x10014bce`), and the loading screen ends a frame
  before the placement; of 181 `fldcw` over 13 modules every other is the runtime's, which restores
  what it found. The export's edge path is read whole (`0x10001460`, `0x100017d0`, `0x10001300`,
  `0x100011e0`): a corner inside, all three past one of 26 planes, each edge against the box, then the
  box's diagonal along the normal's signs and a winding count. In single floats in that order the 167
  placed buildings' patches list 766 squares, 514 overlapped and 252 reached within a millimetre of an
  edge, 3245 of 9602 such pairs in, and 52 of the 89 squares no corner decides; rounding the centre
  once, as double precision would, moves 82, and rotating the corners changes none of 117,746 answers.
  `terrain::Levels` asks so, and the install test pins the counts
  ([03-terrain](docs/03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured)).
  *Coordinator re-read*: the end of frame's `fldcw` at `0x10006d3f`.
- [x] ~~**What light a dock lights whoever stands on it with**, and where it stands~~ — closed
  2026-12-23, read, measured and seen, **the stand-in replaced and two premises wrong**: no light
  stands at a dock; its room is red. A building's rooms are lit by lightmaps a unit cannot take, so its
  mesh carries its glowing faces a second time as flat area lights, stream 20: 1146 records of 48 bytes
  on 21 of the 435 meshes, exactly the buildings with an interior. Each draw of a unit asks the building
  it stands on for them (`AniMesh.dll:0x1000b480` → `0x10011260`) and colours six directional lights of
  the unit's own, along both ways of its three axes (`0x100070c9`–`0x1000718a`): colour × 3 × area ×
  (v · n)(v · w) ÷ |v|⁴, a tenth of it on the far side. So it lights units and nothing else, the hero, a
  warbot and an animal alike, steadily, with no clan, reach, wall or sound in it, and a dock at work
  keeps it under its sweep. The ten indoor docks have a red floor and ceiling, 119 m² each; the outdoor
  docks, the ore places and the teleport's in places have no lamp of their own. Against Part 4's run
  down the corridor, 21:45.7–21:46.5, the engine's shell goes (78, 106, 78) to (255, 106, 78) from 12 m
  to 1 where the recording's goes (87, 114, 94) to (244, 114, 94)
  (`a_dock_room_lights_whoever_stands_in_it_red_steadily_and_whatever_its_clan`). No clip looked at has
  a warbot on an indoor dock, so that it is lit there rests on the read
  ([24-motion](docs/24-motion.md#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen),
  [07-objects](docs/07-objects.md#stream-20-is-a-buildings-glowing-faces-as-lights--read-and-measured)).
  *Coordinator re-read*: the unit's ask, the building's sum and the six lights' making, and counted
  stream 20 apart, 21 meshes and 1146 records.

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [x] ~~Why a cannon's shot shows no smoke from the driver's seat (C04 M01, "Let's Play - Parkan: Iron
  Strategy, Part 8 "Brute Force"", Q5lESz4E-dw, 4:54.5 and 11:44.2)~~ — raised and closed
  2026-12-23, *read*, *measured* and *seen*: the gun has a clip. A fitted clip re-parses the gun's
  device from its own record, which becomes the device's record pointer (`Control.dll:0x10021d61`),
  and a shot runs the group *that* record names at `+0xc` (`0x1002a23c`); all 58 clips name none.
  So 113 of the shipped fittings of a cannon or a howitzer never make the smoke their own controller
  holds, whoever looks at them, and the 32 that take no clip should. It was not the camera's own
  unit, a start the effect waits for, nor its size, the three ways the question had
  ([29-weapons](docs/29-weapons.md)). The same record gives the gun its rounds, which openparkan had
  wrong with it.
- [x] ~~[M4] The rest of the emitter floats~~ — closed 2026-09-18, and the guess was right: the
  triples shape **position and size**. Every drawing emitter builds one particle class (`Effect.dll`
  vtable `0x1001eb08`) holding three lerped `float32[3]` channels, of which the draw reads the first
  as the particle's position (`0x100093fc`) and the third as a per-axis scale on its billboard
  (`0x1000d0c0`); and a channel turns out to be **four consecutive triples — low, high, jitter,
  exponents**, a reading that checks itself, because each run ends exactly where the block's
  `(archive, member)` pair begins. So the sprite powers at `+64` and `+124` are the position and
  size exponents. *Measured*: **6818 of 7142 channels carry (1, 1, 1)**, 324 are bent over 208
  effects and **192 triples differ across their axes** — the shipped data does bend them (counted
  here independently). A bolt's `+24`/`+28` are its width at the two ends of its **window**, not of
  its beam (`0x10002944`, `0x10002fb4`): on all 31 bolts 26 write the same width twice and 5 halve,
  none widens, and `hero_laser_bullet`'s are a constant 0.4 and 0.1 — so the recording's broad beam
  is the additive blend, not the width. And **a fade scales alpha, not colour**: no device material
  is ever built for an effect sprite, because `CStridedPrimitive::RenderVB` gates the material path
  on draw flag `0x10` and an effect item carries 4, so it takes the unlit path; the item builder
  overrides the streams with two `D3DCOLOR`s at **stride 0**, so all four vertices carry one pair,
  which the Shader component makes at `0x1004f710` from the entry's **ambient rgb** — kneed (c ≤ 1
  kept, then c/6 + 5/6 up to 7, then 2; the constants read out here) — with the **ambient alpha**,
  where the fade is written, as its alpha. *Measured*: all 1598 entries of the 243 materials the
  effects draw carry ambient alpha 1.0, so the fade is the whole of a sprite's alpha, and none has a
  component above 1, so the knee never fires. Fixed: a burst's particle had been modelled as a
  velocity from the origin and is a lerp in place ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] How the shade lights a type-1 light (falloff, attenuation) and the manager flags
  `0x80000000` and `0x20000000`~~ — closed 2026-09-18: **there is no analytic falloff at all.**
  `EmulatePointLights` (`Terrain.dll:0x1002a130`) reads six fields of the 0x5c-byte record and no
  more — type `+4`, manager flags `+0x50`, colour `+8`, position `+0x18` and range `+0x30` — cuts on
  the range **twice** (the plane distance, then any vertex), and then **projects the light onto the
  triangle's plane as a disc of radius sqrt(range² − d²)** (`0x1002a804`–`0x1002a994`), clipped and
  queued as an extra pass whose colour is normalised into the ambient rgb and whose ambient alpha is
  that length × 0.25 held at 2. **The attenuation triple `+0x38`..`+0x40` is never read**, a
  negative whose control is that the same walk does find the range and the colour the routine
  plainly uses. Both manager flags are now enumerated: `0x80000000` at `0x10047a52`, `0x10047c96`
  (a second loop skips such a light outright) and `0x100808c1`/`0x10080914`; `0x20000000` only at
  `0x1002a200`. The engine still lights with none of it, and its row now says why rather than
  promising `1 / (a₀ + a₁d + a₂d²)`: a texture on a projected disc is not an attenuation term
  ([11-effects](docs/11-effects.md)).
- [x] ~~What an effect light's attenuation triple `+0x38`..`+0x40` is for, which nothing reads, and
  whether anything reaches `Ngi32.dll`'s `SetLight`~~ — closed 2026-09-19 as a **negative with its
  control**, and a slot number is corrected with it. The render interface's vtable is installed at
  **`0x100315e0`** (`Ngi32.dll:0x10005eec`), not `0x10031600`, so `SetLight` (`0x10008b50`) sits at
  **`+0x94`** and `LightEnable` (`0x10008b20`) at `+0x90` — "slot 29" had been counted eight slots into
  the table. (Re-read by the coordinator: `+0x94` → `0x10008b50`, while the old base yields data, not
  code pointers.) Across all sixteen modules **no call at `+0x94` lands on a render interface**; the
  control is the same sweep at `+0x90`, which finds it **four** times, each a
  `for i in 0..7 { lights[i] = 0; LightEnable(i, 0) }` in `CShade`. So the shade **switches all eight
  device lights off and never sets one**, and with `EmulatePointLights` not reading the triple either
  it is **dead data**. *Measured* over all **618** light blocks: (0, 1, 0) on **447**, (0, 1, 1) on
  **170**, (0, 0, 1) on **1** (`env_lightning`) — never a constant term, and no component but 0 or 1.
  The artists wrote Direct3D's linear falloff on 617 of them for a renderer that never asks
  ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] Header flag `0x800` and the rest of the draw path~~ — closed 2026-09-19, and **a premise
  of this line was false**. The manager's draw is slot 3 (`Effect.dll:0x10004050`, `ret 0x10`): four
  arguments, key −2 drawing every instance, and pass 0 making the manager return at once unless its
  flag 2 is set and the instance's draw skip a `0x800` effect. **Nothing anywhere passes 0** — the two
  callers that certainly hold a manager both push **1** (`CLandscape`'s draw at `Terrain.dll:0x1001c93e`
  and `CAtmosphere`'s at `0x10070cec`, the only two `push -2` before an indirect call in any module),
  and the one computed pass (`AniMesh.dll:0x100151ea`) is 1 while the object's sphere clears the
  camera's six planes. **`Terrain.dll:0x1001f178` is not a call into the manager and there is no stack
  mismatch**: it belongs to the `ISystemArealMap` interface `CLandscape` installs at its `+4`, whose
  slot 3 takes exactly the three arguments pushed — this file had been chasing a phantom. **Draw flag
  4** (header `0x2000`, `env_lightning` alone of the 923) is not a texture choice but a **fog
  override**, holding the sprite's factor at 1.0 (`0x1004f841`) instead of the distance curve.
  **Header `0x10000`** (`aim_tail_S` alone) has **no reader**, controlled by the same sweeps finding
  the readers of bits 11, 12, 13 and 15. ~~who sets the target point a bolt starts from~~ was
  **stale** — answered in an earlier round: the muzzle on the shooter's node 0. Still open, narrowed:
  which draw reaches a **unit's own** manager, the one an agent makes at `AniMesh.dll:0x100033ba` and a
  controller drives at its `+0x3c` ([11-effects](docs/11-effects.md)).
- [x] ~~The four settings groups, the group floats `+0x1084` and `+0x1294`, and the page's
  `+0x14a4`.~~ — closed 2026-09-19: a group is the switch id's **high byte**, and the four are **detail
  classes**, not categories, since the switch names repeat across them and only these numbers differ.
  The two floats are the page's own named settings — the getter answers `0x?f0` with
  `page + group×4 + 0x1084` and `0x?f1` with `+0x1294` (`0x1000daf8`, `0x1000dad6`) — so `+0x1084` is
  **"LOD distribution"** and `+0x1294` is **"High quality LOD"**. One call reads them (`0x1000ec50`):
  `rand16 × distribution[group] ÷ 65536 − highQuality[group]`, drawn once per particle **per channel**
  as a burst or a stream spawns, and taken as that particle's lerp parameter only where the block's
  exponent is **negative**. *Measured*: **0 of the 21426** position and size exponents are negative, so
  **no shipped effect takes that path**, and the 923 effects fall **282, 146, 144 and 351** by group.
  The page's **`+0x14a4` is 50, 250 or 1000 by preset** and **has no reader** — control: the same sweep
  over the page's fields finds both the writes and the reads of `+0x1084` and `+0x1294` beside it
  ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] The effect manager's random generator and jitter, the owner values of time modes 5–15, and
  a phase's animated frames.~~ — closed 2026-09-20, all four parts, **and the engine was wrong on three
  of them**. **The generator** is `Effect.dll:0x10002220`, a pair of 16-bit shift registers — `lo =
  (lo << 1) ^ hi`, then `hi = (hi >> 1) ^ lo`, returning the new `hi` — the engine's house generator,
  already read inlined in `Control.dll` and the patroller and reached as a routine for the first time.
  **Verified independently by the coordinator**: as a GF(2) map it has **rank 31**, so one transient
  step, and its cycle is exactly **1 065 353 089 = 127 × (2²³ − 1) = 127 × 47 × 178 481**, with none of
  the three prime quotients closing it. Thirteen copies of the state sit in `.data`, **seven ever read,
  six seeded and never drawn from**, and nothing gives a manager or an instance a state of its own, so
  the streams are shared process-wide. **Flag 1** adds a uniform in ±half of the header's `+0xc` to *t*
  and clamps, on **58** effects; **137 more carry a spread the flag never reads**. Flag 8 is the same
  shape on the *place* on 57 effects, and that triple is `(0,0,0)` on **all 923** — a negative whose
  control is flag 1's spread in the same header, non-zero on 56 of its 58. **Time modes**: 5–8 are
  velocity over the per-axis top speed, 9–12 the spin, **13** is 1 − the attach point's value, **14** is
  1 − the owner's **life fraction**, 15 the larger of 5 and 9. *Measured* over the 923: mode 5 on **46**,
  15 on **31**, 14 on **8** (the five `tree_flame*` among them) and **modes 6–13 on none** — so a burning
  tree's fire runs forward as it burns down, which the stand-in's "all read speed" got wrong. **A phase
  is not a second clock**: its fractional part is **where its material's own animation track stands**,
  multiplied by the track's whole length by `GetMaterialPhase` (`World3D.dll:0x10003680`), a fraction
  outside 0..1 becoming 0.5. *Measured*: **2062 of 3577** material references name a material with more
  than one key, and the phase moves on **all 2013** type 3/4/9 blocks, **832 of them clocked in
  seconds**. That frames advance at all was already right — that half of the row was stale
  ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] How often an effect tests its point's view, and what that ray meets.~~ — closed
  2026-09-20, **and the engine was wrong about the ray**. *How often*: the draw keeps a deadline at
  `+0x30` and after each test sets the next to `now + I + uniform(±I × 0.25 / 2)`, with `I` from
  `0x10026a7c` — **a zero `.data` float that nothing writes**. *Re-checked by the coordinator*: it has
  exactly **two** references in the module, `fld` at `0x10007fa4` and `fadd` at `0x1000800b`, both
  reads, against the control of the generator state `0x10024110` three instructions away, which the same
  sweep finds with **six** references including two plain writes. So the interval and its jitter are
  both 0, the deadline is set to *now*, and "every frame" was right and is now exact. *What it meets*:
  the ray goes into **`IWorld` slot 7**, the **sight ray's** entry, not the slot-6 mesh test a round's
  ground query uses, with the record `[0x40a, 0, 0, 0, 0, 8, 0, 0]` against a round's `[0x41e, …,
  0x208, …, 0x24]`. It **excludes no face class at all**, so the water sheet a round passes through
  (3630 of 275882 faces) **stops an effect's view test**, and its one excluded world flag, 8, is the
  landscape flags word's `0x20`, on **0 of the 275882**. The engine had cast a round's query; fixed, and
  pinned by a test that the same ray is stopped by water where a round's is not
  ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] What a building answers for a strike's material, and a node's wear base.~~ — closed
  2026-09-20: **a building answers exactly as a unit does, and the engine was half wrong.** A
  `CBuilding`'s own `QueryInterface` (`Terrain.dll:0x10057d50` → `0x10057c20`) answers only five ids —
  0, 6, `0x11`, `0x17`, `0x18` — through a byte table at `0x10057d2b`; everything else, **`0xd` among
  them**, falls to the default arm, which forwards to the agent it aggregates at `+0x2c` (`0x10057cf6`),
  whose own table serves it. *Measured* over `fortif.rlb`: its **34** building models carry **1034**
  wear materials — class 5 on **898**, unset on **92**, 8 on **25**, 6 on **18**, 10 on **1** — so a hit
  on a building plays slot 6 `mt` on 898 of its skins and slot 0 only on the 92 unset. The engine's
  `struck_class` turned a building away and played slot 0; that early return is gone, and an install
  test drops 48 rays through Mission 01's two bridge halves and asserts class 5 (it fails with the early
  return restored). **The wear base was already right**: the material id is `[mesh+0x10] | batch
  material byte`, and `+0x10` is written from an argument shifted 16 up (`0x1000a726`), which the
  manager splits back as `id >> 16` and `id & 0xffff`, so the base has a zero low word by construction
  and **the batch's material byte alone indexes the wear** ([11-effects](docs/11-effects.md)).
- [x] ~~The colour and range jitter of an effect light (block `+96`, `+120`)~~ — raised and closed
  2026-10-01, **read** and **measured**. `Effect.dll`'s light update (`0x1000f6e0`) returns at once
  when the manager's record is off (`0x1000f75a`) and otherwise takes **five draws on every instance
  update**: the colour's alpha, blue and green on the light emitters' own state (`0x1000f8c7`,
  `0x1000f90a`, `0x1000f94d`), its red through the bursts' state (`0x1000f99f`), and the range's
  (`0x1000fa8e`). Each is a uniform in ± half of its spread, taken whether the spread is 0 or not;
  the update is the instance's, every 100 ms (`0x100081a7`), so a jittered light steps ten times a
  second. The range's floor is 0.01 where it is not above 0, not "at least 0.01". Of the 618 light
  blocks 107 carry a colour jitter and 58 a range jitter; the 22 point lights among them are the
  construction sphere's three, four explosions and twelve `tree_*` fires and glows, and no gun's
  flash. The engine left both out and now draws them in the game's order, held 100 ms
  ([11-effects](docs/11-effects.md)).
- [x] ~~Whether an object takes an effect's light, and what writes a batch word's `0x800`~~ — raised
  and closed 2026-10-01: **nothing writes it, and objects are lit all the same**, on their vertices.
  - **The negative, with its control.** The word the mesh draw tests for `0x800`
    (`Terrain.dll:0x10045d47`) is loaded once (`0x1004502f`) from the record the mesh's slot 3
    answers; the one implementation (`AniMesh.dll:0x100134d0`) stores the file's stream-13 dword and
    ors in `0x20` alone. The stream is the archive's bytes in a view no call maps writable. Over the
    15153 batches the word takes 14 values over nine bits: `0x800` on none, against 633 with 8, 2953
    with `0x100` and 972 with `0x2000`. So no object takes the emulated **disc**.
  - **The lighter.** Every draw item carries the shade's gathered list (`0x100457c5` for a mesh,
    `0x1004482a` for a landscape cell), and `RenderVB` hands it to `CShade::ShadeIndexedStrided`
    (`0x1004df70`): nothing past the range or on a vertex turned away, otherwise material diffuse ×
    light colour × cos × (a₀ + a₁x + a₂x²), x = (range − d) ÷ range, the block's own three terms.
    Neither gather asks `0x20000000`, which only keeps a light out of the disc.
  - **Three statements of docs/11 are taken back**: kinds 6 and 7 do not "light nothing"; the
    attenuation triple is not dead data; and a Direct3D light *is* built (`0x10030620`), but only
    under `UseDXLighting`, which is 0 as compiled (`0x1005fcce`) — docs/11 had taken the descriptor's
    type word, 2, for its default.
  - *Seen*: C03 M02's Medium Mine is washed violet by `mineglow`'s blue light over the red scene
    (Part 6, 0:52–0:56), and the engine now is. The engine lit no vertex by an effect's light; it now
    carries the frame's 64 nearest and lights model and landscape vertices by the read falloff
    ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~Which way a type-9 dome's pole points, and what a sprite's mode is~~ — closed 2026-10-01,
  **read** and **measured**. A type-9 block is type 3 with one more step (`Effect.dll:0x100138c0`),
  and `CShade::RenderEffect` (`Terrain.dll:0x100288b7`) draws it as a mesh built once: **a true half
  sphere of radius 1, its pole at (0, 0, 1) of the sprite's own space**, 8 × 3, 16 × 6 or 24 × 9,
  drawn from both sides. The sprite's own z is set by the **sprite mode, the block's `+4`**
  (`Effect.dll:0x100103d2`): mode 0 faces the eye, mode 1 is a streak along the block's direction
  channel, mode 2 is square to it (`0x1000d110`). Of 2013 sprite blocks 983 are mode 0, 251 mode 1
  and 779 mode 2; of the 266 type-9 blocks 258 are mode 2, and **122 have a twin of the opposite
  direction in the same effect**: balls. `f_gener_ball`'s two blocks differ in two bytes, the sign of
  the direction's x. A block whose `+204` is set gives every facet the whole texture
  (`Terrain.dll:0x10028bbe`), which is the construction sphere's cells. *Seen*: the generator's whole
  gold ball (Part 6, 64:50) and the construction dome's opaque blue cells (33:32). The engine stood
  both halves on one axis and wrapped one texture round a dome
  ([11-effects](docs/11-effects.md)).
- [x] ~~[M4] When a stream emits its first particle, and where burst and stream particles go.~~
  — closed 2026-10-03, **read** and **measured**. Where they go stood already: position and
  size are (low, high, jitter, exponent) channels, and each stream particle draws its own far
  ends as it leaves.
  - **A stream.** The stamp of its last emission is the emitter's `+0x24`, and 0 is the stamp
    unset: the load writes 0 (`Effect.dll:0x10011257`), and so does every update that finds
    *t* outside the window with no particle live (`0x10011655`). An update that finds it 0
    makes it *now* and leaves without emitting (`0x10011668`–`0x100116bf`, re-read by the
    coordinator), and the loop's test is strict, so **the first particle leaves on the first
    update more than an interval after the first one inside the window** — never at the
    opening, never as a catch-up burst. The test adds lerp(+24, +28) by window progress and
    the step by *t* itself (`0x10011a30`, `0x10011c66`), two numbers on 90 of the 237 streams.
    Outside its window a stream makes no more, and the particles out live their turn of the
    ring.
  - **A burst.** A type-7 or type-10 block is +36 **groups** of +40 particles
    (`0x10001000`): group *i* leaves (1 − +28) × *i* ÷ groups of the way through the window
    (`0x1000118a`) and its particles share its age (`0x1000135b`); no generator draw goes into
    it. Of the 1321 blocks 754 are one group and 539, in 315 effects and all type 7, really
    leave staggered. Type 10's load clears the flag that ends a group at age 1 (`0x10001ab1`),
    and all 160 type-10 blocks live 0.2 to 0.45 of their window, so debris flies on past it.
    Found on the way: +140 is a fall, +140 × gravity (10) ÷ 2 × seconds² in world z
    (`0x1000120a`, `0x10001507`), 0 on 660 blocks, positive on 486 and negative on 175.
  - **The engine was wrong on both**, and is fixed and pinned; both M4 rows are gone, and one
    is left for what a fade below 0 draws
    ([11-effects](docs/11-effects.md#a-burst-is-groups-that-leave-one-after-another--read-and-measured)).
- [x] ~~What slows an ambient stream.~~ — closed 2026-10-03: **nothing does, and the recording
  measured again does not show it**. The twelfth round's half pace is taken back.
  - *Read*: `stdCalculateGame`'s queue takt reads `timeGetTime` into the game clock and sends
    every object `(6, 0x1c, clock)` once a pass (`World3D.dll:0x10006bf0`, `0x10006ce1`); an
    agent's sub-code table hands that to its effect manager at `+0x174` untouched
    (`AniMesh.dll:0x100015ba`), and the landscape and the atmosphere do the same
    (`Terrain.dll:0x1001f0b1`, `0x100702ff`). A building's, a tree's, a stone's, a unit's and a
    round's manager all get the same milliseconds on every pass, with no divider, scale or
    distance gate.
  - **The 100 ms is an unseen effect's.** The manager's gate is opened by its own draw (flag
    8, `Effect.dll:0x1000408d`) and the instance's by its own (flag `0x40`, `0x10007de5`), so
    a drawn effect updates on every pass; the page had 100 ms for both.
  - *Measured* again (Part 5, PfAg6zSe-yM): with the whole plume in view, 19:25.1–19:28.3,
    four billows followed by hand rise 225–279 px/s over about 400 px, 1.4 to 1.8 s to cross
    against the read's 1.6 s life and half pace's 3.2. In the near view, scaled by the
    crater's 127 m over the eye, the smoke clear of the flame rises 39–62 m/s against the
    read's 62.5; that view alone does not separate the read from the 0.63 the twelfth round
    took from it, where the flame's slower puffs share the strip.
  - **The coordinator's control**, the same measure on the engine: how long a billow takes to
    cross the plume as far as it is seen, by cross-correlating its darkness along the axis at
    lags of 0.1, 0.2 and 0.3 s. The recording, 19:25.1–19:26.7: seen to 390 px, 260–300 px/s,
    **1.40 s**. The engine with the crater in view: **1.41 s** at the read pace and **3.06 s**
    at half. The measure tells the two paces apart by their factor of two, and the recording
    sits with the read.
  - Not measured: a second ambient stream in another mission, and the flame's beat, which is
    queued. **The engine's stand-in was wrong** and is removed with its row
    ([11-effects](docs/11-effects.md#who-hands-a-manager-its-time--read-and-seen)).
- [x] ~~What gives an effect's instance its level.~~ — closed 2026-10-03, **read** and
  **measured**. One writer, the draw: each time an instance is drawn the manager asks `CShade`
  slot 19 (`Effect.dll:0x10007e6d`, `Terrain.dll:0x10047fe0`) and keeps the answer at the draw
  context's `+0x60`. It is asked with the camera, the sphere about the instance's drawing
  emitters, and the world class of the manager's owner, and it answers by the sphere's size on
  screen: pixels per radian × atan2(r, √(d² − r²)), so it follows the resolution.
  - The thresholds (re-read by the coordinator, the constants at `0x1009b2bc`–`0x1009b2d8`):
    for classes 1, 2, 4, 7, 9 and 10 — the landscape, a unit, a round, scenery — scaled by
    `RobotDetail`, not drawn under **4** px, level 3 under **8**, 2 under **30**, 1 under
    **70**; for class 3, a building, scaled by `BuildingDetail`, **10**, **40**, **80** and
    **120**.
  - **It gates more than a dome's detail**: a burst's and a stream's particle is passed over
    while the level exceeds the detail number it drew when it was made (`0x1000ec50`,
    `0x100015eb`, `0x100120cc`). Of the 1558 burst and stream blocks 215, in 111 effects, lose
    a third of their particles a level, 531 lose two in seven at level 3 and 812 lose none;
    all 266 domes take their detail from it. A 5 m sphere on a robot is gone past 752 m; the
    volcano's 250 m sphere holds to 2160 m.
  - **A premise corrected**: the settings section had that detail number as *never read*; it
    had confused a stream's two per-particle arrays.
  - **The engine was wrong**, drawing everything at level 0, and is fixed and pinned
    ([11-effects](docs/11-effects.md#an-instances-level--read-and-measured)).
- [x] ~~What lights the masts of C03 M02's Large Factory lavender.~~ — closed 2026-10-03, by
  the reading that closed the lit colour's fourth remainder ([above](#sky-and-rendering)). The
  lavender is the sun's **second light on the masts' diffuse alone**; the engine had added
  that light's highlight, which the game does not take. The yellow-orange is the **highlight
  of the chimneys' own `smoke_fr_02` lights** — kind 6, (2, 2, 0.5), range 15 through frames
  3.73, 2.6 and 2.6 long, so 56 and 39 — on the masts' skin `B_PLT_01`, specular
  (255, 245, 239) at power 3, and not the `f_smalllight_y` lamps, range 3.5, as the page had
  it; it moves with the eye, which is what gave it away.
  - The first mast at briefing time 61.8 s, north face, the face to the camera, south face:
    recording (94, 23, 43), (142, 15, 26), (224, 90, 47); engine before (192, 78, 138),
    (168, 15, 27), (150, 15, 25); after (99, 26, 47), (168, 15, 26), (230, 89, 44). Paired
    again by the coordinator at 54 s and 61.8 s.
  - **The engine was wrong twice over**, and is fixed. Seen in the same frames and queued: the
    factories' roofs and the mine's glow
    ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~[M5] How Direct3D Sound places a sound between the speakers.~~ — closed 2026-10-03 **as
  far as the game's files go**: everything the game hands DirectSound is read, and what is
  left is Microsoft's own mixer, which is in none of them.
  - *Read*: the default device at `DSSCL_PRIORITY` (`Ngi32.dll:0x1000c489`), the primary
    buffer PCM stereo 16-bit at 22050 Hz (`0x1000c50f`); each buffer `CTRL3D |
    GETCURRENTPOSITION2 | MUTE3DATMAXDISTANCE | LOCDEFER` with algorithm-table entry 0,
    `DS3DALG_NO_VIRTUALIZATION` (`0x1000e1c3`), played with `TERMINATEBY_DISTANCE`, its
    parameters applied at once. **The speaker configuration, a cone and a mode are never
    set** — a controlled negative: the sound code's 70 indirect calls go through 20 slot
    offsets, the four at `+0x24` are each a buffer's `GetStatus`, and the same tally finds
    `SetCooperativeLevel` and `CreateSoundBuffer`. The listener is the camera the frame is
    drawn through, its front and top the camera matrix's first and third columns
    (`0x1000d567`); the rolloff, Doppler and distance factors stay 1.
  - *Documented, not read* (Microsoft's `DSBUFFERDESC` page): plain left and right panning,
    one speaker alone at 90°, the vertical axis ignored. So a sound behind is not attenuated
    and one overhead sits in the middle.
  - **Three statements of the page are taken back**: +80 is not the buffer's mode — the
    setter keeps it past the `DS3DBUFFER`, where only the getter reads it (`0x1000dd4d`); the
    listener's setter does have a caller; and a loop past its far distance does not play on —
    the game stops the buffer where it stands and resumes it once inside
    (`0x1000e817`–`0x1000e8cf`).
  - **The engine was partly wrong**: its pan took height into account and now projects into
    the listener's level plane, and a loop past far is paused and resumed. The M5 row names
    only the mixer's curve and the Doppler shift, which the engine does not play
    ([11-effects](docs/11-effects.md#how-a-sound-is-heard--read-and-measured)).
- [x] ~~Which draw reaches a unit's own manager~~ — closed 2026-10-03 by read: **the unit's own
  mesh draws it.** The mesh keeps `QueryInterface(0x13)` at its `+0x38`
  (`AniMesh.dll:0x10007062`); its draw is slot 11 of the interface at its `+4`
  (`0x10014b30`), so the draw's `[this+0x34]` is that field, and the call at `0x100151ea` is
  on the agent's own manager. The earlier "*inferred*, interface `0x204`" took the offset in
  the object's coordinates.
  - The enumeration (`analysis/stdcalls.py`): 1221 indirect calls at `+0xc` in the install, 57
    with the manager's four-push shape, and this one site the only manager draw among them;
    the control finds the listener's one setter call, and the landscape's and the
    atmosphere's two known callers are the only ones pushing the key −2.
  - **Something does pass 0.** The pass is 1 only while the mesh's sphere is inside the
    camera's six planes and the draw's flag 1 is clear, and the landscape draws an object of
    no seen cell with `flags | 1` (`Terrain.dll:0x1001c8d7`). So header flag `0x800` means
    *only while my owner is seen*: it is on 198 of the 923 effects, holding 147 of the 618
    lights and 29 of the 517 sounds, all 29 of them loops. An unseen unit still draws its
    other effects, by the manager's flag 2 (`Effect.dll:0x1000635e`).
  - **The layer**: `CShade` slot 8 (`Terrain.dll:0x10042930`) picks it — a unit's sprites go
    to the world's layer 6 and sort with everything else, the camera's own unit's to layer 7,
    near 0.2 with the depth test off, under the cockpit.
  - **The engine is wrong in two ways and neither is fixed**; both are marked and tabled. The
    own unit's layer 7 waits on the cockpit's own pass, and the `0x800` gate on what *seen*
    is, which is queued
    ([11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).

- [x] ~~[M4] What a burst's fade below 0 draws: type-10 debris is not dropped at an age of 1, 118 of its 160 blocks fade to 0 there and below it after, and the renderer draws nothing at 0.~~ — closed 2026-10-31, **its premise corrected: nothing shipped hands the renderer a fade below 0, because a type-10 particle reads no fade.** It is a class of its own, `0x1ec` bytes, vtable `Effect.dll:0x1001eb90`, whose draw `0x1000bd10` hands the shade a triangle list and reads neither the fade nor the phase. The renderer would take one: its test is for exactly 0 (`Terrain.dll:0x10028886`) and the Shader wraps the rest into the alpha's byte (`0x1004f86b`), so −0.5 is 128. 0 of the 3571 fading blocks end outside 0..1, a type-7 group is dropped at 1, and a stream's slot stays under 1 by the ring's stepping, that last argued from the read. A lump is a tetrahedron, octahedron, cube, icosahedron, rod or plate. *Seen*: Part 8 at 3:45.2–3:45.6 has a solid textured lump changing outline among small dark chips, which settles the geometry and the spin and **not the fade**, which of the 923 effects that blast was not being established. The engine was wrong: `burst` is type 7 alone, and `debris` draws triangles, the 25 nameless blocks with them ([11-effects](docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- [x] ~~[M4] An instance's level, its remainders: a moving stream's share of its instance's sphere, a light's sphere, and the atmosphere's owner class.~~ — closed 2026-10-31, read, **the engine right on all three**, comments only. A moving stream's radius adds half the distance from its middle to where it is now, a quarter of the way it has come (`Effect.dll:0x1001198b`–`0x10011a2d`). A light answers no sphere: its constructor zeroes the words (`0x100076e8`, `0x100091a7`–`0x100091b0`), nothing in its load or update writes them, and a radius of 0 is passed over (`0x10008676`), the control being the same field's writes at `0x10002bc0` and `0x10011a2d`. The atmosphere hands itself to `CreateFxManager` and answers 7 (`Terrain.dll:0x1006faa0`), the shade's entry for which is the robots' arm (`0x10048291`). The row narrows to the window's width ([11-effects](docs/11-effects.md#an-instances-level--read-and-measured)).
- [x] ~~[M4] What *seen* is for a unit's own effect manager, so the 198 effects carrying `0x800`, 147 lights and 29 looped sounds among them, stop with their owner unseen: which cells the landscape walks, the mesh's sphere, which flags `CBuilding::Render` adds, and whether a gun on a turret counts the camera as its own.~~ — closed 2026-10-31 for the read, **and it corrects the line and [11-effects](docs/11-effects.md): they do not stop.** The instance's update has one caller, its tick (`Effect.dll:0x1000629e`), and that has one, the manager's (`0x10003e90`), and a light's and a sound's draw slot is the bare `ret` at `0x100026f0`, so `0x800` withholds a draw alone, on the 535 blocks that have one: an unseen owner's lights and loops go on every 100 ms. Cells are those in the rectangle round the camera's five points, each seen unless its box, −100 to 500 in z, lies wholly past one plane; `CBuilding::Render` adds 3 outside the planes and `0x48` inside; a second manager draw, per part and keyed by node, has no plane test (`AniMesh.dll:0x1001044b`), which is what the doc's *the only manager call* had missed; and a gun does not count the camera its own, 0 of `guns.rlb`'s 124 control files and of `weapon.rlb`'s 66 carrying one against all 58 of `turrets.rlb`'s. The engine had the lights and sounds right and now holds back an unseen owner's `0x800` sprites; the remainder is queued ([11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).
- [x] ~~[M4] The owner values of time modes 9–14: the spin over the top spin, and one minus the
  owner's life fraction (property `0x31`), which nothing set, so nothing burned and a shot tree
  never caught fire~~ (a stand-in row with no line here) — closed 2026-11-10, read and measured,
  **and the engine was wrong: a plant shot under three tenths of its life catches fire.** Property
  `0x31` is the control system's `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`), a tree's as a
  machine's; the spin is property `0x24`, `+0x1d4` (`0x1000de98`), over the frame's turn rate.
  **Block entries 6 and 7 reach a tree**: the control tick sends kind 10 straight to the life update
  (`0x1000c294` → `0x1000c74a` → `0x10012a40`) every 250 ms ± a quarter, and only after a change of
  life (`+0x598`); with two or more running-gear nodes their fractions decide, and otherwise the
  object is critical under 0.3 of its total for kind 10 and 0.2 for anything else. Onset runs entry
  6, sets condition byte 14 and moves the mark to the life left; recovery runs entry 7. The 8
  mode-14 effects are exactly the 8 flagged `0x40`, and 8 of the 32 entry-6 controllers are the
  burning plants', each switching on its `tree_flame` and its sound. **0 of `static.rlb`'s 72**
  `.ndp` tables carry running gear, against **12 of `bases.rlb`'s 24**. The engine ran neither entry
  and fed no life fraction; `parkan_sim::critical` now switches the fires on and off for trees,
  stones, buildings and the hero's chassis and hands each effect its owner's life fraction, and C03
  M01's plant catches fire at *t* ≈ 0.75, within its flag-1 jitter. The wreck's burn was read on the
  way, a tenth of the onset life a second. The spin and the life update's pace are read and wait on
  the engine, queued as a line of their own
  ([11-effects](docs/11-effects.md#how-an-effect-runs--read),
  [13-control](docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured)).
- [x] ~~[M4] How fast a lamp shimmers~~ — closed 2026-12-05, read and measured, and the engine was
  wrong: **a drawn lamp redraws its light on every pass, at any frame rate, and an unseen one every
  100 ms.** The instance's update gate (`Effect.dll:0x1000817a`–`0x100081d5`) puts a deadline 50 ms on
  from *now* while its flag `0x40` is set (`0x1000817e`, the 50 at `0x1001e4e8`) and passes before
  it, so the pass after any draw updates; past the deadline it waits the 100 at `0x1001e4e4` since its
  last. The draw sets `0x40` with a pass argument before it tests the sphere, the planes or the
  level, without one when the eye stands inside its sounds' sphere (`0x10007dd0`–`0x10007de5`), and
  again where the level lets it draw (`0x10007e8e`); a light's five draws and header flag 1's jitter
  on *t* (`0x1000830e`) sit behind the gate. *Measured*: the Large Factory's mast lit by
  `smoke_fr_02` in C03 M02's briefing ("Part 6", -yNnsqudMzw, 1:30.6–1:32.6, 60 fps) changes its red
  by a median 8.3% a frame over 111 frames, against 2.0% for the rock beside it, 70 of 110 steps over
  5% against 26, its lag-1 autocorrelation −0.22 detrended where a 100 ms hold would make lags 1 to
  5 positive. The engine held every light 100 ms; each instance now keeps the game's gate. The
  streams the draws come from stay a stand-in, module-wide in the game (`0x10024c80`, `0x10023688`)
  and stepped by every light and burst in the process. *Coordinator re-read*: the 50.0, the 100.0
  and the `or al, 0x40` at `0x10007deb`
  ([11-effects](docs/11-effects.md#a-lights-jitter-is-five-draws-an-update--read-and-measured)).
- [x] ~~[M4] How an effect sprite fogs~~ — closed 2026-12-05, read, and the engine was wrong: **one
  factor for the whole sprite, at the eye's distance to its item's first vertex.** The distance is
  item slot 5 (`Terrain.dll:0x10028436` → `0x1003c340`), from `CShade +0xb98`, the camera matrix's
  fourth column copied at `0x100464f1`–`0x1004653c`, to the first vertex carried into the world by
  the item's matrix — d² times `g_FastProc +0x2c`, a reciprocal square root (`Ngi32.dll:0x1001d6d0`),
  which `0x1004bf20` squares again — and the factor goes into the item's `+0x1a0` colour, which
  every corner shares at stride 0. It is the distance the sorted layer keys on, not the eye-space
  depth nor the sprite's centre. The engine fogged a pixel at a time; every corner now takes the
  quad's one depth, a light's disc and a lump keeping theirs
  ([11-effects](docs/11-effects.md#how-an-effect-sprite-is-coloured--read-and-measured)).
- [x] ~~[M14] The window an effect's level is cut from~~ — closed 2026-12-05, read, and the engine
  was right: **the drawing camera's own viewport and field.** The shade asks the camera its draw was
  handed (`Effect.dll:0x10007d66`, pushed at `0x10007e6b`); camera slots 4 and 27
  (`Terrain.dll:0x10083de0`, `0x100851c0`) read that camera's view at `+0x19c`, its rectangle at
  `+0x10`, written through camera slot 3 (`0x10083db0`), and its field at `+0x234`; `iron3d.dll` sets
  the rectangle to the display's (0, 0, w, h) at `0x10036700`–`0x10036732` and its twin
  `0x100369f8`, and of the 10 slot-3 calls a sweep finds those two alone set one, the other eight read
  one by one. The engine cuts by the window's width and the eye's field, zoom and all. **This
  corrects docs/11**, which had 1.7 rad as the game's field: it is the reflection camera's start
  (`0x1001ffd7`), and the hero's camera part hands its view 1.3, 788 pixels to the radian at 1024
  across ([11-effects](docs/11-effects.md#an-instances-level--read-and-measured)).
- [x] ~~[M4] The life update's pace, every 218.75 to 281.25 ms, where the engine checked at every
  tick~~, half of the owner's two figures — closed 2026-12-05 with the wreck's burn (*Damage, sensors
  and ownership*), and the engine was wrong: every target's life update runs at the read pace, the
  wait 250 (`Control.dll:0x10042480`, written at `0x10006364`) less 31.25 plus a 16-bit draw of the
  shift register times 62.5/65536 (`0x1000c756`–`0x1000c7b5`), the ground's loss folded in, and the
  power tick right after it on the same seconds (`0x1000c7fd`); that the engine keeps the two on two
  clocks is the stand-in left. **This corrects docs/24**, which read `0x1003b378`'s 0.25 as a whole
  and had the spread 125 either side; re-read by the coordinator, and the hero's time to die in a bed
  is redone to about 0.45–1.0 s
  ([13-control](docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured),
  [24-motion](docs/24-motion.md)).

- [x] ~~[M4] The spin of an effect's owner, read and waiting on the engine.~~ — closed 2026-12-13, with the
  dust's line under *Mission 04*: every unit runs its own controllers' load groups now, so the 31
  effects in mode 15 take the machine's speed and spin, and the row is gone
  ([11-effects](docs/11-effects.md#how-an-effect-runs--read), [13-control](docs/13-control.md#a-units-load-groups--read-measured-and-seen)).
- [x] ~~The scale a stream particle's own matrix carries~~ — closed 2026-12-17, read and measured, and
  **it corrects the read of 2026-10-03**, which took `g_FastProc`'s `+0x98` for a length alone: it
  normalises its vector in place and returns the length it had (`Ngi32.dll:0x10024a50`, the SSE
  builds `0x1001dfa0` and `0x1001df50`; called at `Effect.dll:0x10011de4`), as docs/30 already read it
  for the camera, and the coordinator read its reciprocal square root. So the particle's matrix is
  orthonormal — the way the effect moved, or the frame's first axis; the frame's third axis crossed
  with that, made unit; and their cross — and carries neither the frame's 2.6 nor the instance's
  scale: a stream draws its block's metres, which is what the Large Factory's recording shows. 47 of
  the 237 streams are in the 45 effects whose header scale is not 1, and the 32 effects that share one
  `NE_Plzm02_W` block byte for byte span header scales of 0.03 to 3. The engine multiplied a stream's
  place and size by the instance's scale and took the frame's own axes; it now builds the game's
  matrix, with no scale, and its streams lie along their way (`0ef4bf6`;
  [11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured)).
- [x] ~~[M11] Which cell of its material an effect sprite samples~~ — closed 2026-12-17, read and
  measured; the cell was right and the colour was not. `GetMaterialPhase`'s block carries key *i*'s
  texture and cell (`World3D.dll:0x1000392f`–`0x10003960`), `CShade::RenderEffect` builds the item's
  material from it with the mesh draw's routine (`Terrain.dll:0x10029aa0`, the cell to the item's
  `+0xc0`), and `RenderVB` sets that cell for every textured item (`0x100301f6`): the key's cell, as
  the engine drew it. The masked lerp it left out is drawn: 60 of the 165 animated materials effects
  name carry the ambient's bit in their mask, every one with keys whose ambients differ (`SMOKE_ADD`,
  `SMOKE_DARK`, `FIRE_SMOKE2`, …), and a sprite now carries the glided ambient as its colour over a
  white copy of its key's look (`0d10197`;
  [11-effects](docs/11-effects.md#how-an-effect-sprite-is-coloured--read-and-measured)).
- [x] ~~[M4] Which record's word switches a point light's disc on over a landscape face~~ — closed
  2026-12-17, read and measured, and the engine's gate was right. `CShade::StartMeshRender`
  (`Terrain.dll:0x100437c0`) keeps the landscape's interface 1 at `+0xcac`, the sub-object at `+0x13c`
  (QueryInterface `0x1001a120`, vtable `0x1009a3c4`), whose slot 4 (`0x1001a470`) answers its own
  block; that block's `+0x3c` is the face record's first dword, copied at every ask
  (`0x1001a52c`–`0x1001a531`). So the word is face field 0, as *derived*. `0x200` is set on all
  275,882 faces of the 33 maps (173,827 at level 0); the control, the same count, finds `0x004` on
  32,450, `0x008` on 3,630 and `0x2000` on 6,102. A footing face is written `0x300` (`0x1000d9d8`),
  and no store in `Terrain.dll` clears the bit, where the same sweep finds the insertion's
  `or ah,0x80` (`0x1000da02`) and `or ch,0x80` (`0x1000c8e7`). The engine now lays discs over the
  footings' bands too, which an install test pins; that it takes a cut face whole or not by where its
  centre falls is read since and waits on the engine (`0ef4bf6`;
  [11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~**Lasers, Tesla guns and flamers fired by any unit but the hero, and by towers, make no shot
  sound.**~~ — closed 2026-12-18: **already in the engine**, and stale from the day it was queued. The
  line was raised in the eighteenth round's record (`36bcffc`, 2026-12-13 14:12); `6bfb65b`, at 17:47
  the same day, has `robot::gun_part_effects` make a fitted gun's action-3 effects on a node as well as
  action 4's on points, so the 14 lasers', 4 tasers' and 5 flame throwers' reports, their only sound,
  are made by the load group and started by the shot group, a laser heard twice a shot 0.38 s apart, as
  the let's play's 21 pairs of `gun_las_01.wav`, 0.37 to 0.40 s apart in Parts 2 and 4, have it. A
  tower's gun is a fitted part as a warbot's is, and goes the same way. Whether the game plays the
  mode-1 sounds once as a mission opens, which the line left open, the engine answers *no* from the
  recordings, none of which has one at its start: the load group's run is taken to be over behind the
  loading screen (`GUN_EFFECTS_MADE_BEFORE_MS`, 1 s), *seen* and not read
  ([29-weapons](docs/29-weapons.md#what-a-shot-plays--read-and-measured)).
- [x] ~~[M14] What silences the hero's breath in its own view~~ — closed 2026-12-18, read: **nothing
  does, and the engine was wrong about where it plays**; whether it stays silent is queued, the
  player's to say. A type-2 block's place is lerped from its `+16` to its `+28` by (t − `+8`) ÷ (`+12`
  − `+8`) and put through the instance's matrix (`Effect.dll:0x10012d44`–`0x10012da7`,
  `0x1001302a`–`0x100130d7`): of the 517 sound blocks the two ends agree on all, and 24 stand off the
  frame's origin, 23 loops at (0, −3, 0) and `env_lightning` at (0, 0, −1). `hero_breath` hangs on the
  turret's `H_eff_*` points on node 3, whose second axis is the turret's up, so it loops 3 m under the
  mouth, 3.2 m from the eye, past its near distance of 1 and inside its far of 4: a third of whole,
  −10 dB. The engine put every sound on its frame's origin, the breath 0.6 m from the eye and whole;
  `Instance::sound_position` now places all 24, by 1 to 3 m. **The recording never showed the breath
  absent**: the 2026-09-15 check mixed it in at the voices' level, a gain of 0.257, where an effect
  reaches Mission 01's recording at the hero's cannon's, a median of 0.120 over 37 shots (0.08 to
  0.14), 6.6 dB lower. Mixed in whole at 0.120 it is found at none of its 22 starts, by six correlation
  detectors or by one that follows the loop from start to start, 0.045 at the true phase against a
  mean of 0.046 over 590 others; at the voices' level that one finds it, 0.100 against at most 0.082
  elsewhere (*the control*). *Coordinator re-read*: the block's `+0x1c` less its `+0x10`
  ([11-effects](docs/11-effects.md#how-a-sound-is-heard--read-and-measured)).
- [x] ~~[M14] Whether the hero's breath stays silent, which is the player's to say~~ — closed
  2026-12-18, **decided by the player: it sounds as read.** The engine had kept it silent since
  2026-09-15 for the report of an unneeded sound repeating with the hero selected, made while it
  played whole 0.6 m from the eye; it now loops from the hero's first tick 3 m under the mouth at a
  third of whole, and the stand-in and its row are gone. `the_heros_breath_loops_once_while_its_steps_are_heard`
  and `mission_01s_heros_breath_stands_3_m_under_its_mouth_past_its_near_distance` hold it, and
  Mission 01 with the hero in hand still starts nothing but the ping, the steps and that one loop
  ([11-effects](docs/11-effects.md#how-a-sound-is-heard--read-and-measured)).
- [x] ~~[M4] *Seen*'s remainders~~ — closed 2026-12-18, read, **the engine wrong and fixed**; what
  is left of it, the camera's own unit's sprites in layer 7 under the cockpit, is read and waits on
  the cockpit's own pass (the README's M3 row). The camera's five points are its eye and four far
  corners: `CBufferingCamera::GetFrustum()` (`Terrain.dll:0x10082180`) takes its near and far not
  from the camera but from the prim buffer's layer (0, 0), group 0's pass, 0.5 and 700
  (`0x100823e6`–`0x10082427`), and the frustum (`0x1008c3a9`–`0x1008c484`) sets the eye first and
  the four corners 700 along the forward axis, far × tan(field/2) across and that × height/width
  up, so the walked rectangle reaches 700 ahead and 1064 m across at the hero's field of 1.3; the
  four sides and the far plane come from index triples (`0x1008233e`–`0x100823a0`), the near plane
  the far turned round through the near point (`0x1008c6d0`–`0x1008c755`), and an object is filed in
  the cells its sphere's square covers (`0x1001f40b`–`0x1001f537`). The engine walks those cells now
  (`fx::Grid`, `fx::Sight`): an owner in no walked cell draws nothing, `0x800` or not, and a round,
  always drawn, is seen only from a seen cell.
  `scene::a_building_in_no_cell_the_landscape_walks_draws_none_of_its_sprites` failed first, a
  Mission 02 building's `smoke_fr_02` drawing all 72 of its sprites with the camera's back to it;
  it draws none. The stand-in and its *Read since* row go
  ([11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).
  *Coordinator re-read*: the near and far fetched through the prim buffer at `+0x220`.
- [x] ~~[M4] A type-10 lump's remainders: whose lights light it, its owner's interior and its
  owner-only lights not followed; and the 1 → 0 block~~ — closed 2026-12-20, read and measured, **the
  engine wrong on both its clocks and fixed**. Its material, its lighting by the table's normals, its
  list and its two clocks were read on 2026-11-10 and three times 2026-12-17 and 2026-12-18. The
  twenty-ninth round put the clocks in: the burst draw (`Effect.dll:0x10001300`) adds the last
  update's step to each live group's fall clock (`0x10001525`) and hands each particle the level lets
  through (`0x100015eb`–`0x10001612`) to slot 0, which turns a lump by its own small angle
  (`0x100016a4`, `0x1000bc49`), and the instance reaches its emitters only inside the drawing
  camera's six planes and under level 8 (`0x10007e0a`–`0x10007e7b`). The engine now asks each frame
  which instances its camera and the water's mirror draw (`Play::effects_drawn`) and steps each as
  drawn (`Instance::drawn_at`): `exp_b_be`'s 20 lumps fall 7.5 m in a second with the camera on them
  and not at all with its back turned (`a_lump_out_of_view_neither_falls_nor_turns_and_one_in_view_does`).
  Whose lights: an explosion's own lights light everything, all 322 light blocks in the 352 effects the
  144 `.exp` files name being kind 5, where the owner-only kinds are 1, 12 robots' engine effects, and
  6, 167 effects of interior lamps, signs and breath; a node's explosion now keeps its object
  (`fx::Exploded`), and its lumps take that object's owner-only lights, and no sun where it stands on an
  interior node (`AniMesh.dll:0x10007300`). What the engine still does otherwise — a round's lumps
  without the round's own owner-only lights, and a light taken by its reach at each corner where the
  game's gather takes it by the owner's sphere — is read, and a row of the README's *Read since*; and
  no recording shows a block whose fade runs 1 → 0, so that it holds whole to the end rests on the
  read ([11-effects](docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- [x] ~~Where Part 5's recording stood over C03 M01's volcano, and its glow's brightness there~~ —
  closed 2026-12-20, measured, **the engine wrong in the glow's shape and every earlier round's
  volcano the wrong one**: from 4:06 to 4:26 the recording looks at the map's second `s_tree_33`, at
  (745.86, 580.96) under a scale of 2, not the first. The satellite map, open 4:06.4–4:12.9, ties its
  32-texel grid to the video; three buildings on the radar fit one place and heading to 0.2–1.0 m on
  each of 28 frames, (1110.5, 366.8) facing 137.8° at 4:19.0, the factory 65.9 m off by the radar at
  4:08 and 66.7 ± 4.7 by the map, *the control*; from there the crater stands 11.8° left of the
  heading, 423 m off, where the recording's glow is 12.5° left, the first volcano 40° right and out
  of view. Its brightness was never the gap: the engine's yellow there was 0.71 to 1.07 of the
  recording's before any change, the gauge bars (181, 137, 66) against (183, 137, 66), *the control*
  on the coding. Its shape was: `Effect.dll` draws every particle of a stream facing the eye in its
  own matrix, stretched by its size on each axis (the load's mode 0 at `0x1001158d`, the draw
  `0x10012279`–`0x100122df`), where the engine streaked any whose x and y sizes differ, 183 of the
  237 streams, the crater's `tree_light_33b` a column 10 px wide and 27 tall against 16 by 17. Now
  0.82 to 1.46 of the recording's yellow and 14–16 px across against 15–18
  (`c03_m01s_crater_glow_faces_part_5s_eye_its_size_across_and_up`). Bursts may streak the same way,
  queued ([11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured)).
  *Coordinator re-checked*: the four `s_tree_33` placements, and the bearing and range from the fitted
  place.
- [x] ~~**Whether a burst's particle faces the eye as a stream's does**~~ — closed 2026-12-23, read,
  measured and seen, **the engine wrong and fixed**: it does, unless its block's `+4` is 1. The load
  writes sprite mode 3 there and mode 0 for any other value (`Effect.dll:0x100019d0`–`0x100019fb`), and
  mode 3 is a streak along the way the particle went since its last draw
  (`0x10009575`–`0x10009734`), whatever the frame was built from. Of the 1161 type-7 blocks 696 are
  mode 0, smoke and fire, and 465 mode 3, sparks. *The control* on the streaks: three sparks followed off
  the LTW-34 in Part 6 at 48:06.0–48:06.3 go at 131°, 113° and 58° and lie at 132°, 112° and 59–62°,
  72° apart, where the engine drew all ten of a hit parallel; that mode 0 faces the eye rests on the
  read (`a_hits_sparks_lie_along_their_own_ways_out_and_its_smoke_faces_the_eye`)
  ([11-effects](docs/11-effects.md#how-a-bursts-particle-is-turned--read-measured-and-seen)).
  *Coordinator re-read*: the mode's write and mode 3's direction.
- [x] ~~**What a round a blast destroys in the air plays**~~ — closed 2026-12-23, read and measured,
  **the engine wrong and fixed**: the shield's stars. Its contact record is reset at each pass and names
  object 0 (`Control.dll:0x1001f3a0`–`0x1001f3ae`, `0x1001c077`–`0x1001c10f`), so its end takes the
  branch of a record without a face, surface 10 (`0x1001147e`, `0x1001150b`), and plays the `.exp`'s
  slot 11, standing on end. Of the 66 rounds 50 name one, 11 have only slot 0, which plays, 2 nothing and
  3, beams, no `.exp`. *The control*: all 58 `.exp` that end a round at its range, which take the same
  branch with nothing struck, leave slot 11 empty. No recording was found to show one
  (`a_round_a_blast_takes_in_the_air_plays_its_explosions_shield_slot_on_end`)
  ([10-sky](docs/10-sky.md#the-stars-are-a-round-a-bubble-stopped--read-measured-and-seen)).
  *Coordinator re-read*: the record's fill, its reset and the surface.
- [x] ~~**What takes the last tenth or so off the red an explosion lays on the grass**~~ — closed
  2026-12-23, read and measured, **the engine wrong and fixed**: the scene colour. Taken a channel at a
  time the gap was not one number: over the three flashes of training mission 1 the recording had 0.86 to
  0.88 of the engine's red, 0.75 to 0.79 of its green and about all of its blue, which no fault of place,
  size or falloff makes. The engine added the scene colour to the light's disc; the game's lighter holds
  the disc's colour up to it (`Terrain.dll:0x1004f225`–`0x1004f23d`, `maxps` at `Ngi32.dll:0x1001d98d`),
  as the engine had it on every other lit surface. The sum is (1, 0.60, 0.16) under Mission 01's 40/255
  and the larger (0.89, 0.45, 0.16), 0.89, 0.74 and 1.00 of it. Drawn again, the recording has 0.96 to
  0.98 of the red and 1.00 to 1.03 of the green; *the control*, the blue, which the fix leaves alone, moves
  by 0.01 at most (`a_lights_disc_has_the_scene_colour_under_it_and_not_in_it`)
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~What keeps the smoke of `hero_breath` off the picture.~~ — closed 2026-12-24, raised the same day from
  checking C05 M01 against a recording ("Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)",
  hR6FlNr1H38). **The hero's own body.** It was neither the pass nor the six planes the line asked about: the
  smoke's bit 8 takes its depth test off only while the effect's point is in view, the query that asks leaves
  out no object (`Effect.dll:0x10007eb5`–`0x10007f7f`, class mask `0x41a`), and the point is inside the hero.
  openparkan passed the hero over there, as a round of the hero's own does. Now met, the body hides the smoke at 14,
  16 and 19 s, and the hero's gun flashes from the cockpit are the same to the pixel, which is the control
  ([11-effects](docs/11-effects.md#how-often-the-point-is-tested-and-what-the-ray-meets--read)).
- [x] ~~Which face of the ground a light passes over, and why.~~ — closed 2026-12-24, raised the same day from
  checking C05 M02 against the same recording. **Face 1699 of `FINAL`'s landscape, and no light passes it over**:
  its disc is drawn 7 mm under the ground. The face's normal is made unit by `rsqrtss` with no Newton step
  (`Ngi32.dll:0x1001d7b0`), so it is 1 + ε long, and the disc's plane is 2 d ε off the face's, d = 45 m there. The
  vertex nudge lifts it by less than that nearer than 16 m to the eye. *Measured* over 12 moments: no disc on that
  face to 15 m and all of it from 18 on. The control is the eight other faces with light enough to score, which the
  same arithmetic leaves lit. It does so with AMD's `rsqrtss` and not with Intel's, whose estimate would darken two
  others out to 34 and 46 m, so the recording was made on an AMD machine (*inferred*). openparkan takes AMD's
  whatever it runs on
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~What stands the flame of `tree_light_34` up in one shot of C03 M03's briefing.~~ — closed 2026-12-24,
  raised 2026-12-23 from checking C03 M03 against a recording, and **the engine was wrong**. An effect that
  stands still does not lay its particles one way. Where a stream's way is exactly nothing the update writes the
  frame's first axis over it (`Effect.dll:0x10011ba9`–`0x10011bb1`), and the stamped place then steps by those
  same words (`0x10011c14`–`0x10011c2c`): it is pushed off the effect and comes home over the next emissions, a
  coordinate at a time, and a particle that leaves on the height alone stands straight up. On this plant, placed at a scale
  of 3 which its control points' directions carry (`Control.dll:0x1001b52b`), the height is the last home, and the stamp's
  drift off the millisecond makes that common from 20 to 28 s of the effect's age, where the shot falls. *Seen*:
  ten upright of 48 in the shot, 3, 7, 3, 11, 3, 7, 3, 7 and 3 emissions apart, never nearer than the three the read
  allows. **The controls** were worked out before the frames were looked at: one in 25 to 100 in play, where the
  recording has 2 of 81; none for `s_tree_48` in C04 M01's briefing, whose glow keeps the flat shape. The
  shot over nine runs now spans the recording on five of its six figures. **The same rule turned up in a second
  place, which nobody had asked about**: a construction ray's 34 clouds go up one at a time and the rest into the
  ground, five in "training mission 3 The field base" (3:52 to 3:54.4) and five in "Part 6" (15:28.5 to 15:31),
  where openparkan sent up all 34 in a sheet. ~~How often the briefing's flame is updated is queued.~~ Once a drawn frame, on a
  clock that went by 8 ms: closed 2026-12-27, below.
  *Coordinator re-read*: the test, the write and the step, the scaling of all six numbers, and the recurrence
  itself, run apart from the listing: with passes 1 to 4 ms apart 2 to 16 upright of 47 at a scale of 3, none at 60 a second, and none at a scale of 1,
  all on a clock that tells every millisecond, which the recording's did not
  ([11-effects](docs/11-effects.md#a-still-effects-particles-turn-about--read-measured-and-seen)).
- [x] ~~What has C03 M03's briefing move its burning crater's flame on every 4 ms or less.~~ — closed 2026-12-27, raised
  2026-12-24 from the flame's own line, and **the premise was the mistake: nothing does**. The number the object queue sends
  an effect manager is `timeGetTime` less the pauses, the machine's uptime, and the manager keeps it as a **single**
  (`Effect.dll:0x10003d68`–`0x10003d6e`). So its clock goes by 1 ms to 4.66 hours on, 2 to 9.3, 4 to 18.6, 8 to 37.3 and so on,
  and the count of 4 ms was reckoned on a clock that tells every millisecond. At one pass a refresh on a clock of 8 ms the
  recurrence stands the flame up at the recording's very ten of 48 in 451 of 32,000 starts; at 1, 2, 4, 16, 32 and 64 ms none of
  192,000 comes within two places. *Seen* apart from the flame: a volcano's plume in the same briefing ("Part 7", 0:44.0 to 0:46.4) goes
  1.41 times its step on 10 frames of 144, 16 ms and 24, a machine on for 18.6 to 37.3 hours; and the sparks about "Part 6"'s
  construction ray go by 16 ms and 18, a clock of 2. **The controls**: the same kind of plume in "Part 5" has 1 long step in 229; the
  plant in play is up 2 times in 81 where the model says one in 40 to 100; `s_tree_48`'s flame never, at any of the seven
  steps. The engine's stand-in, a briefing's streams updated on every millisecond, is gone. How long a player's machine was on is in no
  file, so it counts from 0, on the player's word (2026-12-27), and the crater burns flat; `--uptime 24` has it leap.
  *Coordinator re-read*: the load and the store, and the recurrence written again from the doc's prose: 12 of 1000 starts at 8 ms have the
  recording's nine gaps, and 0 of 250 at each of 1, 2, 4, 16 and 32
  ([11-effects](docs/11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md)

- [x] ~~[M3] How interface `0x25` slot 3 turns level-0 triangles into a push, and what slot 2 does
  with its 0.5.~~ — this line was **stale**: an earlier round answered it and this file was never
  ticked. The push accumulates over the unhidden faces within the sphere, nearest first, and is held to
  4r; the 0.5 is how far off a triangle, in x and y, a point may still find it
  ([24-motion](docs/24-motion.md#collision-between-objects--read)). Whether any `Terrain.dll` class
  answers `0x25` is still not checked.
- [x] ~~[M3] Which scene nodes are types 1 and 3 ... plus a machine's type-3 parent and what message
  `0x201` returns.~~ — closed 2026-09-19. The types half was **stale** (a `CBuilding`'s slot 11 is 3,
  so a bridge is ground), and all three remainders are now read. **Message `0x201` is the size class,
  and the guess is confirmed**: interface `0x10` is the `MBehaviour` the agent build files at
  `AniMesh.dll:0x1000361f`, its slot 26 answers `&[this + 0x960]` (`Behavior.dll:0x1000a533`), and that
  field comes from the machine's slot 54 (`0x1000cee0`), which reads **a different letter of the root
  component's member by the node's kind** — kind 3, a building, its **fourth** (`0x1000cf43`, behind a
  `cmp ecx, 4` guard: b 4, e 5, l 2, m 3); kind 4, a unit, its **third** (`0x1000cfb1`, behind
  `cmp ecx, 3`: b 4, h 2, l 2, m 3, t 1). Both branches re-decoded by the coordinator. *Measured over
  the whole install, and re-counted independently*: of the **458** assemblies with a root, all **382**
  unit roots carry a size letter third (t 21, l 149, h 21, m 89, b 102) and all **76** building roots
  one fourth (l 37, m 21, b 15, e 3); **none** falls to the default, and a unit's fourth letter is `_`
  on every one of the 458, so neither branch could ever read the other's. It is the same class
  [31-packages](docs/31-packages.md) already had, with the fifth class and the building half nobody had
  written down. The **masses property `0x7c`** is what the machine *weighs* — case 22 of the control
  property table, `&control[+0x538]`, the "Weight" the stat panel shows and **not** the file's +124 —
  271 kg (`s_arah`) to 4,804,877 kg (`m7_tow`) over the 382, while **a static object answers nothing**
  and never needs to, having no contact record. And **nothing sets a collision entry's skip flag**:
  slot 4 sets it and slot 3 clears it (the doc's old "slot 7 / slot 6" was counted from the wrong
  vtable base), slot 3's one caller is the object's own detach, and of every no-argument indirect call
  at that offset in the install none has a collision object for a receiver — control, the same search
  one slot over, which finds `AniMesh.dll:0x10001850`. So **no entry is ever skipped**
  ([24-motion](docs/24-motion.md), [13-control](docs/13-control.md)).
- [x] ~~[M3] The ground contact's timing and dt, the pose its contact points use, the second
  sphere's radius r₂, and what lifts a sphere with no face under it~~ — closed 2026-09-18, all four.
  It runs **once a frame** for every unit, a flyer included — message `0x1c` to slot 24
  (`0x10007d03` → `0x1000cb80` → `0x1001a450`), gated only on the agent's kind being 4 — and its
  **dt is the frame's own milliseconds** at machine `+0xe8` (`0x1001b41b`), not the state step's
  length. Its points are read at the **frame's interpolated pose**: the pass makes no slot-25 call
  anywhere, every virtual call in it enumerated, and asks the node's current matrix, which the
  machine tick has just set by playing the mesh at that frame's time. That **refines the round
  before this one** rather than overturning it — the state's end pose is used once per state, to
  work `CONTACT_PLACE` out, and the run-time pass reads the live one. **r₂ is the node sphere's
  radius**, held to 7.5 only when it is under 20 *and* the object carries flag `0x1000000`
  (`0x1001a51b`–`0x1001a58a`; the constants at `0x1003c044`/`0x1003c048` are 7.5 and 20.0, read out
  here) — and it differs from r on **all 148 unit models the campaign places**, r₂/r from 0.42 to
  2.34, larger on 26 and smaller on 122, so the engine's `r₂ = r` was wrong on every unit in the
  game. **A sphere with no face under it is lifted by its whole r**: the failure path copies the
  centre into the ground point and the constant (0, 0, 1) into the normal, so the gap is 0, above
  −r, and the lift is r every frame; a contact point with no face is handled the same way and lifts
  by 0, its default normal still joining an average taken over the contacts' count **plus one**.
  Fixed and tested ([24-motion](docs/24-motion.md)).
- [x] ~~Which `Land.msh` faces carry the world bit `0x8` and class bit 8 that the ground search
  excludes~~ — closed 2026-09-18: **none of them do**. The missing step was naming the fields. The
  ground search excludes world `0x208` and class bit 8; `Terrain.dll` folds each pair into one
  landscape mask, and the landscape's mask is the file's face record unconverted — the flags word low,
  the surface word high. So the two bits are the flags word's `0x20` and the surface word's `0x04`, and
  **0 of 275882 faces across all 33 maps** carry either, at both levels of detail. The reading is
  cross-checked on two bits of the same word that faces *do* carry: landscape `0x2000` is the flags
  word's `0x2000` on exactly the 6102 bed faces, and landscape `0x20000` the surface word's `0x02` on
  exactly the 3630 water faces — which is also the control. The engine's ground index was already
  exactly this filter. What would ever set them is not established
  ([24-motion](docs/24-motion.md)).
- [x] ~~Contact record flag `0x20`~~ — closed 2026-09-18, and it **corrects the flag-2 entry below**.
  `0x20` does not mean "place": taking a state poses the object at the state's end, asks each contact
  point for its own axis, and then *sets* `CONTACT_PLACE` where that axis stands up — z above 0 and
  1 − z below 0.05 — and clears it otherwise. So the flag is worked out afresh ~~**each time a machine
  takes a state**~~, not read from the file — **wrong on when, corrected 2026-12-13**: one pass over
  every state as the machine is attached (`0x10019df0`, from `0x10007b99` and `0x10031982`). Measured over all 2634 contacts: 2410 carry `0x20` and every
  one of them is a **foot** — nothing with a wheel or a belt has it, and none of the 2410 is authored
  with flag 2. Posed at each state's last frame the axis stands up on 2217 of the 2410, so **2229
  contacts in the game lay their node along the ground**, not the twelve this file had counted. A
  walker's feet conform to the terrain in every state whose animation ends with the foot flat (20 of the
  hero's 210 states withhold it); the tracked belts are simply the case with nothing to work out. All
  2410 axes are unit length, which is why the game's unnormalised compare against 1 is a cosine. Read,
  measured, implemented and tested ([28-chassis](docs/28-chassis.md), [24-motion](docs/24-motion.md)).
  (~~flags 2 (slot `0x7c`)~~ — closed 2026-09-18: flag 2 is `CONTACT_PLACE` as authored, on 12 of the
  2634 contacts, four each on the three tracked chassis, every contact of the wheeled chassis being
  `0x5`. Right about the flag; wrong that those twelve were all that place.)
- [x] ~~[M3] How often `World3D.dll`'s input update runs (it paces the cruise ramp), and which screen
  states set the 0.5 mouse sensitivity.~~ — closed 2026-09-19; the sensitivity half was **stale**
  (while the view is zoomed — states 1, 2 and 6). The input update (`0x1000f100`) is slot 4 of the
  manual manager and its **only caller** is the manager's own message handler, on message 1, down a
  chain now read end to end: `iron3d.dll`'s mission loop → `stdCalculateGame`
  (`World3D.dll:0x100139a0`) once a pass → the game object queue's slot 4, which reads `timeGetTime`
  into the game clock and sends every object `send(6, 1, clock)` → the agent's id-6 arm → the Wizard →
  the manual manager at its `+0x64`. **The loop is not capped** — body `0x1005e713`–`0x1005ef9e` ending
  in `Sleep(0)`, with `Sleep(100)` taken *instead* of rendering when the render flag is clear, no timer,
  no frame count and no `iron_3d.ini` setting — so the update runs **once a rendered frame, at whatever
  rate the machine draws**, and the keypad's 31-step cruise ramp takes about half a second at 60 fps
  and a second at 30. Two gates sit on it: the manager passes the whole update over while the clock
  stands on the same whole millisecond, and it clears its state and calls `stdClearKeyboard` when more
  than one `stdCalculateGame` has gone by since its last. **This closes
  [30-turrets](docs/30-turrets.md)'s "how often the game frame runs" with it** — the game frame is one
  pass of the same uncapped loop. Note that the recording's zoom-in fitting 60 steps a second is
  *consistent with* but does not prove a 60 Hz tick: it says the recording ran at 60 fps
  ([14-controls](docs/14-controls.md), [24-motion](docs/24-motion.md)).
- [x] ~~[M3] What handlers do when an active row runs again each update, and who calls the second
  walk/turn ramp's setter (slot 11).~~ — closed 2026-09-19; the first half was **stale** (a row with no
  ramp time runs once per key transition, and only a ramp row runs again while its key is held). The
  second half is now a **controlled negative replacing an uncontrolled one** — the doc had said plainly
  that its scan "had no positive control, so it proves nothing". **Nothing calls slot 11.** Its body
  (`0x1000b380`, `ret 0x14`) is referenced nowhere in `World3D.dll` outside the manager's fourteen-slot
  vtable `0x10020b14`, so every call must go through that offset; of the **345** indirect calls at it
  across all sixteen modules, **none** has a receiver that could be this object. The control is the
  identical enumeration at other offsets of the same vtable: slot 2 finds all three places a manual
  manager is sent a message, slot 5 finds the AI poking keys in, slot 4 finds the input update. So
  **the second ramp is dead code**, and every walk and turn takes the row's own ramp time from the
  `.tbl`. *Measured*: of the 116 shipped rows exactly **six** carry a ramp time — two per table, always
  the keypad's `+` and `−`, always 0.05 over 1000 ms — and the other 110 carry 0. The engine was right
  ([14-controls](docs/14-controls.md)).
- [x] ~~[M3] A state's use count `+0x94`, the state a machine starts in, the game's jitter random
  source, and a controller's request code before any is sent~~ — closed 2026-09-18, all four, and
  the engine was wrong on three. **A use count of 0 means the state never applies again**
  (`0x10001132`, tested before the code), and the planner spends one on its destination anchor
  unless it is −1 or already 0; *measured over the install's 1690 states*: −1 on **1607**, 30 on
  **80**, 20 on 2 and 10 on 1, every finite one on an anchor and on its controller's state 0, the 80
  being `static.rlb`'s one-state controllers of a 500 ms step, so 30 uses is fifteen seconds of life
  (counted here independently). **The starting state is index 0** (`0x10006d19`), but the record a
  machine starts with is the constructor's zeroed copy, whose use count is 0 — so it does not apply,
  and the first plan runs from 0 to the cheapest anchor that does. **The jitter is neither `rand()`
  nor a 32-bit xorshift**: a pair of 16-bit words inlined at `0x100057de`, `s0 ← (s0<<1) ⊕ s1` then
  `s1 ← (s1>>1) ⊕ s0`, seeded once at load from `ngiGetClocks` through the module's `_initterm`
  table — which matters, because all-zero is a fixed point and an unseeded generator would hand
  every jittering step the same −12.5%. **The request code starts at 0, not −1** (`0x10006ecf`):
  *measured*, 1510 states ask for no code and the other **180 are the 30 `fortif.rlb` buildings' six
  apiece**, codes 0, 1, 2, 6, 8 and 10 (counted here independently), so a finished building applies
  its code-0 state — stop the construction ray — from its first tick, which the old stand-in
  prevented ([24-motion](docs/24-motion.md)).
- [x] ~~[M3] The vector that righting bits `0x30` stand the hull toward (`+0x348`, no writer
  found)~~ — closed 2026-09-18, and **no negative was needed**: the field no search for a writer had
  ever found is one the project already had under another name. Control `+0x348` **is the motion
  body's `+0x194`**, the averaged ground normal of the last landing — the body sits at control
  `+0x1b4`, and the lift writes the normal there through the body's own `this` (`0x10015e55`, inside
  `0x10015d60`, called with `lea ecx, [esi+0x1b4]` at `0x1001b440`). Body `+0x194` has exactly two
  writers, the body constructor and that lift, and two readers, the mode-2 brake and the righting at
  `0x1000c439`; the same arithmetic already underlies `+0x21c` = body `+0x68` and `+0x254` = body
  `+0xa0`. So the **390 states with bits `0x30`** — the six wheeled and tracked chassis, 91 Large
  Walking and 13 Tiny Spider states, two animals, 15 stones and 21 trees — stand their hull along
  the ground they last landed on. The engine already kept the right field and now knows what it is;
  righting itself still waits on a body with more than a yaw ([24-motion](docs/24-motion.md)).
- [x] ~~[M3] Which way across a slope the mode-2 brake acts, and which way a positive lean tips the
  model~~ — closed 2026-09-18: the brake acts **uphill, or exactly along the contour**, which is
  what the engine had but for the contour case, now included. The integrator builds C = up × N and
  D = W × up and skips on a negative D·C (`0x100156ae`–`0x10015799`); that dot is −(W·N) over x and
  y alone and (Nx, Ny) points downhill, so the sign does not depend on which way the global up
  points. The lean's sense falls out of the rotation itself: the turn triple goes to three
  axis-angle quaternions (`0x100141c0`) and `Ngi32.dll:0x10014450` builds not R but **S·R·S with
  S = diag(1, 1, −1)**, so **a positive pitch tips the nose down, a positive roll the top to the
  left, a positive yaw the nose to the left** — which is what the righting needs, since its settle
  angles are *added* to the spin at `0x10014b83` and could not otherwise converge. Every prose
  reading in the existing lean table survives: the flyers' `0x03` banks *into* a turn and the
  wheeled `0x83` leans *out* ([13-control](docs/13-control.md), [24-motion](docs/24-motion.md)).
- [x] ~~[M3] A chord with no row of its own, such as Shift+W~~ — closed 2026-09-18: **the plain row**,
  unless another row of the same key claims that modifier. There is no best match and no search. A pass
  after loading appends each modifier's scan code to every plain row of any table with the same key; a
  key event then activates a modified row only while its modifier is held, and a plain row only while
  **none** of its listed modifiers is. Measured over the three tables' 116 rows: `SCAN_LSHIFT` is the
  only modifier any of them uses, on 4 rows each, and the pass writes exactly two exclusion entries per
  table — the plain mouse X and mouse Y rows. Every other plain row's list is empty, so Shift+W walks.
  The engine's stand-in agreed with the rule on all 116 shipped rows; it now applies the rule
  ([14-controls](docs/14-controls.md)).
- [x] ~~What behaviour flag `0x800` changes besides clearing the walker.~~ — closed 2026-09-20:
  **it is the unit's leave to be ordered at all**, not a walker detail. Every access to `MBehaviour
  +0xa04` anywhere in the fifteen modules is in `Behavior.dll` — 51, all at that one displacement — and
  bit `0x800` sits at five of them in three routines: the unit takt (slot 56, `0x10005110`) sets it at
  `0x100051e9` and clears it at `0x100052b0`, and the two readers are **`MBehaviour::AddOrder`** (slot
  3, `0x10004a90`), which with the flag clear returns 0 and never reaches `MakeNewOrder`, and the
  **self-given task factory** (`0x10034579`), which then builds no attack and no reload task. Both
  escape on the Type word carrying `0x80000000`, a building. Control: the same sweep finds the readers
  of bits `0x1`, `0x2`, `0x4`, `0x10`, `0x20`, `0x40` and `0x1000`. *Measured*: **94 of the 531**
  controllers can ever carry it; three of the 24 `bases.rlb` chassis cannot — `r_h_01`, `r_h_03` (the
  shooting-range targets) and `r_b_06` (the **Small Tower**) — and the missions place **33** of them,
  all Type `0x01008000`, a warrior, so **a Small Tower can never take an order or a task of its own**.
  Its shooting is the fire control's, not this path, which fits what this file already holds about a
  tower's reach. The engine models no behaviour flags, so nothing was wrong
  ([24-motion](docs/24-motion.md)).
- [x] ~~The remaining `.ctl` values~~ — closed 2026-09-20, **all four**, and three of them are
  negatives with controls.
  - **Class 3's value 0, the camera's 3–5 and the arms' 1 and 4 are read by nothing.** A value leaves a
    component only through vtable slot 4 (`0x10021d00`, `[this + 4*(id & 0xff) + 0x54]`); the camera
    class's constructor and all sixteen slots of its vtable touch that range only through the getter,
    and it asks *itself* for ids 0, 1 and 2 alone. Across fourteen modules ids 3/4/5 are pushed at 18
    sites — all radar, detect, shield, gun or the two `IDeviceManager` summaries, **none a camera** —
    against **100, 196 and 28** pushes for ids 0, 1 and 2, which is the control. *Measured*: all **61**
    cameras carry (0.1, 1000, 1.3, 1, 150, 1); class 3 is 72 records with value 0 at 0.5 on eight.
  - **The section-5 record's int 8 is read by nothing**: the interpreter `0x10002800` strides the
    records by 100 and reads `[esi]`, ints 1–2, `+0xc`, `+0x10`..`+0x1c`, `+0x24` and `+0x44`, while
    all three `[esi + 0x20]` follow an `add esi, 0x24` and address the member name. *Measured*: **2923
    of 2925 are zero**, the two others action-3 records naming `eng_rb_07_snd` and `eng_rb_08_snd`.
  - **Control message 7 says who simulates the object.** `0x10007bdc` sets `+0x618 = (arg == 2)`;
    argument 2 comes from `CreateMirror`, `AddNewMirror` and the queued `ChangeOwner`, and 0 and 1 from
    `LoadObject`, the owner-change handler and `iron3d.dll:0x10074ff0`. While the byte is set the
    ground contact does not lift, node damage is put back, and the camera makes no view unless the
    owner is a building. **Still open: what separates argument 0 from 1** — `Control.dll` treats them
    alike. *Corrected 2026-12-15 by the twenty-first round*: only a round's control system, the base
    class, treats them alike; every other kind's sets its turret lock for 1 on a unit and clears it for
    0 (`0x10031a38`–`0x10031a4b`), so 1 hands an object to the player and 0 to the AI.
  - **`IDeviceManager` ids 5 and 6 are the unit's damage a second**: the sum over class-2 components of
    `+0x174 × 1000 ÷ max(1, value 3)`. `+0x174` has two writers — the constructor zeroes it, and the
    round-creating routine stores the new round's property `0x35`, the nodes' hit points plus their
    explosions' damage — so **a gun that has not fired answers 0**, and a salvo counts one round.

    The engine had none of these wrong ([13-control](docs/13-control.md),
    [14-controls](docs/14-controls.md)).
- [x] ~~[M14] How a walker drops the points a unit has passed, who calls `MHallWay` slot 11, the
  hall-way vertex size gate and the two link flags~~ — closed 2026-09-20 as a **named slice** of the
  large walker line below, **and the engine was wrong**. `MWalker::ClearMoverReachedPoint`
  (`0x1003cfd0`, self-named) releases the hall-way place the walker held, takes *n* records off the
  **front** of the trajectory, adopts the last of them as the walker's own place, and hands back every
  vertex any of the *n* had booked. **`MHallWay` slot 11** (`0x1000b390`) has exactly two callers,
  `OnAddStatic` and `OnRemoveStatic`, each over every scene object of kind 3 — so a building's exits
  are relinked at load and whenever a tree or a stone moves. **The size gate** (`0x10042d08`, in
  `MWorldGraph::AddNeighbourToFront`): the unit's `+0x960` is its **size class** (T 1, S 2, M 3, L 4),
  measured against the vertex's flag word. *Re-measured by the coordinator* over the 29 shipped hall
  ways and their **1056** vertices: **165** carry `0x10000000` (any size), **7** carry `0x20000000`
  (the building's own — all seven on the three factories) and **884** carry neither (size class ≤ 2).
  **All 21 control pods are in the 884**, the same bound the capture order applies, enforced a second
  time by the path graph. **The link flags**: over **1096** links, **1078 carry neither, 18 carry
  `0x10000` and none carries `0x20000`**. A by-catch corrects the toolkit: its claim that a link's
  eight tail words are "`0xFFFFFFFF` throughout the shipped data" is **wrong** — *re-measured*, **62 of
  the 1096** links carry a tail word that is not, and `openparkan/mesh.py` is fixed. The engine's "every
  vertex passes" stand-in is gone and the search now gates by size; nothing about the shipped game
  moves, since the engine feeds only bridges' hall ways into the search and all 37 of their vertices
  carry `0x10000000` — which is itself the result that the stand-in was right *for what the engine
  models* ([24-motion](docs/24-motion.md)).
- [x] ~~**A warbot the player drives himself blocks on the first ramp down past a factory's
  door.**~~ — raised and closed 2026-09-20 from play on C02 M03, *The Lost Key*. It is the
  **ground contact's lift**, not the collision, though the collision is what freezes it. The lift
  is the largest rise over the flag-1 contacts, whatever its height, and each contact searched
  with the **agent sphere's r** as its up-pass bound. An SWW-X Warrior a metre past the Large
  Factory's door, nose over the ramp: its two front wheels found the ramp 2.8 m below, its two
  rear wheels found the floor they had just left 2.9 m **above**, and the max hoisted the whole
  machine 2.9 m back up the ramp into the structure over it — where the collision's segment
  test ran the move against a face and put it back at its start. Every tick, for good, at speed
  17.9 m/s. The bound is **r2**, the body sphere's, now: what a contact's own up pass tests
  against is read to be a triple built from control `+0x2ec`, `+0x2fc` and `+0x30c`
  (`0x1001aba7`, `0x1001ae12`) and is **still not read**, so r2 is a stand-in like r was — but r2
  is the one bound the pass *is* read to use (**read** 2026-09-30: it is r2 itself, copied into
  the fourth word of that record at `0x1001acb8` and compared with alone — docs/24, "A contact's
  up pass reaches the node sphere's radius"), and it is the smaller on 122 of the 148 unit models
  the campaign places (113 since the node sphere was read anew, 2026-12-13). *Measured* over 18 AI captures on C02 M03, every small chassis against
  every enemy building: 15 taken before, 14 after, the Large Factory 5 s faster for a wheeled bot
  and 15 s for a walker, and one lost — below ([24-motion](docs/24-motion.md#holding-the-body-on-the-ground--read-and-measured)).

- [x] ~~C02 M03's Small Bunker (`l_bunk1`) cannot be captured by anything on wheels, and C02 M04's
  plateau Light Tower (`mtow02`) by its small wheeled warrior (`24swele1`).~~ — closed 2026-09-30:
  the hull **rights itself along the ground**, which the engine had left out. The read was already
  in [24-motion](docs/24-motion.md#the-hull-leans-and-rights-itself--read-and-measured): a state
  with bits `0x30`, every state of the six wheeled and tracked chassis, turns the hull each step by
  triple 5's share of the angle to the averaged ground normal the lift last took, pitch and roll,
  and the contact points are placed through that turn. Held level, a wheeled bot going down a
  building's ramp dipped its front wheels under a floor overhanging the way down, the up pass took
  that floor within r₂, and the lift put the machine on it: `22swel1` held 45.8 m short on top of
  the bunker's ramp and `24swele1` circled the tower's entrance for good. Nose down, `22swel1` takes
  the bunker in 17 s and `24swele1` in 33 s, and `24swele1` takes the tower in 41 s (*measured*,
  each sent from 60 m out with the building's guns off; the control is the same run with the
  righting taken out, which gives back the stall). The sign is checked on the running gear: over
  the 12 bots standing tilted at three mission starts, the tilt as computed leaves the smallest
  spread in their wheels', tracks' and feet's height over the ground in 11, the negated tilt the
  largest, and the one exception is a tracked bot in motion whose tilt lags the ground. The lean
  (state `+0x08`, triple 6), which only the drawn body takes, is still left out. What stops a small
  walker at the bunker is another question and stays queued in
  [OPEN-QUESTIONS](OPEN-QUESTIONS.md).
- [x] ~~C02 M03's Small Bunker (`l_bunk1`) stops a small walker short of its pod~~ — closed
  2026-10-01 by the sphere the pair pushes out, **read** and **measured**.
  - **A collision object keeps two spheres.** Interface `0x18` slot 9's argument is a space, not a
    choice of sphere (`AniMesh.dll:0x10014587`). A collision object of kind 4 or 3 keeps a second
    sphere record (`Control.dll:0x1001f2ee`–`0x1001f332`), which message 1 fills (`0x1001fec0`): for
    a unit its **node sphere**, interface `0x20` slot 3. The pass sweeps and orders pairs by the
    first, the agent sphere, but the push-out's mover is the second (`0x1001dc9d`–`0x1001dcb0`), its
    radius **held to 7.5 when the mover's Type carries `0x1000000`**, a robot
    (`0x1001df7a`–`0x1001dfb2`).
  - *Measured*: the node sphere is over 7.5 on 27 of the 143 placed robots, all held (28 since the node sphere was
    read anew, 2026-12-13); against the
    Large Factory's 22.1 × 15.4 m door the agent sphere is wider on 20 of the 37 placed
    large-chassis models and the pair's on none.
  - The engine pushed out the agent sphere. With the pair's, `21swlk1` takes the Small Bunker's pod in
    61 s and `22swlk1` in 14 s, where neither did; a large walker made in C03 M02's Large Factory is
    on the landscape 3.5 s after it is made, where it stood at the door all mission. The ground
    contact's hold of r₂ under 20 to 7.5 is the same Type bit (`0x1001a540`), a stand-in closed with
    it ([24-motion](docs/24-motion.md#collision-between-objects--read)).
  - **Nothing excludes a pair** inside a building: no child relation, property or door is asked
    before the push-out's face-by-face door test. Only the sphere differed.
- [x] ~~What keeps a walker upright on a building's floor under a low ceiling~~ — **narrowed**
  2026-10-01 by the same read: the ceiling presses C02 M03's `22mwlk1` 0.28 m, not 2.85. What is
  left, where the frame is drawn in the takt, is queued.
- [x] ~~What the eye the sprite draw is handed has been transformed by~~ — closed 2026-10-01,
  **read**: `g_FastProc` slot `0x68` (`Ngi32.dll:0x100248f0`), the projection on each axis of the
  matrix over that axis's squared length; the instance's scale is in the matrix
  (`Effect.dll:0x10007c90`). The engine's assumed transform was the right one in kind and is now the
  read's ([11-effects](docs/11-effects.md#a-sprite-is-drawn-through-its-frame--read)).
- [x] ~~Which axis of a frame about one control point takes the point's direction~~ — raised and
  closed 2026-10-01, **read** and **measured**. `Control.dll:0x10003ef0` writes the matrix's axes as
  **the direction, its side, direction × side**, so the direction is the first axis. The side is the
  level perpendicular (−y, x, 0); where x is exactly 0 it is the x axis, and where y is and x is not,
  the y axis (`0x10003f65`–`0x10003fa8`), so a vertical direction never degenerates. 690 load-group
  action-4 records on 101 objects name one point three times; the direction is a unit long on 689,
  and the one other is `fr_l_gener`'s `Sign_Type1`, (0, 0, 8.98)
  ([13-control](docs/13-control.md)).
- [x] ~~[M17] What stops a tower's gun mast at the top: the two class-29 records set their
  switch word to 9, open and bouncing, and nothing found switches it off. Seen: the mast stays
  up while the turret lives and is stowed once it is lost.~~ — closed 2026-10-10: **the
  tower's own behaviour, within its first tick — and the mast is never stowed, so the
  sighting's second half was wrong.** Class 29 is the plain base item, the factory's byte
  table (`Control.dll:0x1002d864`) giving it the default case `0x1002d6ec`, so it has no step
  of its own. `MBehaviour`'s place set (`+0x3d0`) finds an object's class-29 items
  (`Behavior.dll:0x100187e1`, a `push 0x1d` to a find-by-class) and files them in a list of
  their own at the set's `+0x70`; its first tick sends each of them switch word **1**, open
  and stop, behind a latch at `+0xad` (`0x1001982f`–`0x1001985e`, both re-read by the
  coordinator). So the record's 9 is replaced five seconds before the progress first reaches
  an end, and the fire control asks for the same every takt through the latched setter
  (`0x100199b0`, called at `0x10024211` with 1), whose other arm, 2 for stow, no caller
  reaches. The control: across the 21 modules a 29 is pushed three times and only these two
  go to a find-by-class call, where the same search for 25 and 15 finds their neighbours.
  - **The recording's mast does not sink.** The target panel's silhouette turns with the
    hero, who by 21:36 of Part 4 has run round to the entrance, where the tower's own drum
    stands in front of the mast and hides its lower two thirds: its top is 60–61 px over the
    base line at 21:32 and 64–65 px at 21:37, on a plate 240–256 px wide, and a stowed mast,
    6.9 m under the hull's top, would show nothing. The coordinator's own crops at 21:20,
    21:32, 21:37 and 21:40 agree: the pole's top no lower, the drum taller before it.
  - **The engine was right in effect**; `buildings::started` now switches by class 29 rather
    than by the bounce bit, and the row is gone. The stowing arm is queued
    ([28-chassis](docs/28-chassis.md#what-stops-a-towers-mast-at-the-top--read-and-seen)).
- [x] ~~[M15] What lets a mover past a face flagged `0x20`: the collision's filters take a
  triangle mask of 4, the energy bridge's join cap carries `0x20`, and taken as read the hero
  walks 183.8 m of the 185.5 to the join and stops.~~ — closed 2026-10-10: **nothing drops
  the face and nothing has to — and the 183.8 m was the engine's, not the read's.** The
  pair's triangle mask is 4 (`Control.dll:0x1001dbad`, `0x1001dbce`), all three of its
  filters carry 0 in both node words (`0x1001db53`–`0x1001dbf3`) and the cap's batch word is
  `0x100` with no 8: batch, node and loader are each ruled out. Two reads carry a mover over
  the join, either enough. The cap ends at the deck's surface — z 7.54 to 8.14 on
  `fr_e_brige`, over it only as two kerbs 0.18 and 0.90 high at the edges — under the node
  sphere the pair pushes out, the hero's riding 0.59 over the deck. And a mover standing on a
  building has left the world's collision manager for that building's own (`0x1001f585` →
  `0x1001fea0`, `0x1001fe40`), so the pass pairs it with that building and no other
  (`0x1001c1ae`–`0x1001c256`, a pair with no contact record on either side dropped at
  `0x1001c1e9`): the far half, whose cap faces it, is never asked.
  - *Measured* on the engine with the cap a wall, all four ways: only the agent's sphere
    paired with every building stops, at exactly 183.8 m, which is the engine of 2026-09-20.
    The stand-in had been idle for the bridge since the node-sphere read of 2026-10-01.
  - **The engine was wrong in two places.** `collision_push` pairs a mover on a building with
    that building alone, and `passes` no longer passes the bridge's `0x20`; both bridges
    still cross. And what the pass was really holding up was glass: 234 `B_COMP_3G` faces in
    two-sided batches, every one a control pod's canopy, which the engine left at the mesh's
    rest pose, down. Read, and *seen* (Part 4, 21:45.1–21:46.4), a pod waits with its canopy
    5.5 to 8.7 m **up** and opening lowers it over the occupant; buildings are posed as their
    items hold them before their faces are taken. The coordinator's frames, a tenth of a second
    apart, have the two ends and not the way between: the pad bare at 21:46.05, red entering at
    the foot of the view from 21:46.15 and a ring standing low about the hero from 21:46.35 on,
    with nothing seen crossing the view from above. Whether the canopy keeps out a unit too
    tall for it is the row's new stand-in, queued
    ([24-motion](docs/24-motion.md#the-cap-where-two-halves-meet--measured-and-read)).
- [x] ~~What a building's second sphere is: it comes from its device manager's slot 12
  (`Control.dll:0x1002c500`), and what that slot answers is not read.~~ — closed 2026-10-10:
  **its construction sphere, which is also its shield's bubble.** The routine is one with two
  answers, and the two docs that cited it for different things were each right about half
  ([24-motion](docs/24-motion.md) for the sphere, [26-damage](docs/26-damage.md) for the
  bubble's being up — a tension the coordinator's stale check found). In `al`: whether the
  bubble is up, both shield devices on and whole (`0x1002c546`–`0x1002c581`). Through its
  pointer: the bubble's sphere. It asks the control's owner for `IBuilding`, interface `0x17`
  (`0x1002c51a`, re-read); a building's slot 15 answers (`Terrain.dll:0x1005c540`, named
  `CBuilding::GetConstructionSphere` by its own panic), and anything else gets interface
  `0x18` slot 9, the agent's sphere. The sphere is written whether or not there is a shield.
  - **The construction sphere** (`0x1005bd70`): the middle of the box round the `.bas` outer
    ring, whose upper corner starts at `FLT_MIN`, so the box ends at 0 where the ring lies
    below it — z on 17 of 30 plans and no other axis; the radius the farthest point taken at
    z 0, plus 5, plus 15 where the name holds `mine`. *Measured* over the 30 plans: wider than
    the mesh's header sphere on 23, by 10.8 to 31.8, and centred on the ground plan — the
    Small Tower 46.71 against its agent's 37.75, the Large Factory 118.82.
  - **Its callers**: the collision object's second sphere (`0x1001ffb3`), a blast's shield
    step (`0x1000ff6a`), the sector pick (`0x1002c5cf`) and action 5's frame. A round's bubble
    contact is swept against a building's second sphere and a unit's first (`0x1001d6c4`);
    the mesh test follows whatever the sweep found, so the sphere gates no face.
  - **The engine was wrong**: every bubble was its own bound of node spheres. A building's
    is its construction sphere now, for the round's contact, the blast's shield step, the
    sector pick and the flash. One install test moved with it: the shot that opens Mission
    02's factory door is fired from 30 m, since from 40 it starts outside the 118.8 m bubble
    and meets the shield. This also answers Mission 04's *the sphere behind `IBuilding` slot
    15* ([26-damage](docs/26-damage.md#a-round-meets-a-bubble--read),
    [24-motion](docs/24-motion.md#collision-between-objects--read)).

- [x] ~~[M14] The walker's local path and its obstacle contours: how it goes round a hole and whether it widens it, how a walker in one walks out and what it does with a goal in one, sub-areals, a mesh of several parts, `MWalker::ClearMoverReachedPoint`, a unit's place on a building and the start vertex, who calls `MHallWay` slot 11, and how a walker goes off a non-walkable areal and when its search fails.~~ — closed 2026-10-31 in those pieces, what was left requeued, **and it corrects the line**: `ClearMoverReachedPoint` (`Behavior.dll:0x1003cfd0`) is the branch the shipped game does not take, `Behavior.ini`'s `UseWizard` being 1 (`0x1000349d`), so `0x1003c5c0` runs, the same five steps and then a plan again: a point dropped more than 10 across the ground from the machine has `0x1003f3a0` call `SetTarget` on the held goal. The local path (`0x10038e00`) rounds the nearest contour the line hits by the shorter way, standing off a corner by the sum of the two edges' unit normals, √2 at a right angle, and reads nothing of the unit, so it does not widen. A goal in a hole is refused (`0x10043220`, `0x1002092e`). A walker in one walks, once idle, to the nearest corner + 5 × the outward normals at 7 m/s (`0x1003e81d`). Off a non-walkable areal it goes straight at 12 m/s, an animal at 20 (`0x1003e7c1`). A failed search answers 0 with the queues empty, and the next takt stops the Wizard (`0x1003d31e`). The place is the last passed point's `+0x30`/`+0x34` or the teleport's, the search starting from `+0x88`/`+0x8c`. *Who calls slot 11* was already answered, `OnAddStatic` and `OnRemoveStatic`; and the several parts do not arise, all 401 placed scenery objects having exactly one. The engine was wrong in several places: it plans again off its track, refuses goals in holes, walks out, and stands √2 off a corner where it took the unit's radius ([24-motion](docs/24-motion.md#dropping-the-points-a-unit-has-passed--read), [24-motion](docs/24-motion.md#walking-out--read)).
- [x] ~~[M19] Where the frame is drawn among move, pass, contact and push, the recording showing C02 M03's walker upright where the push presses it 0.28 m a tick.~~ — closed 2026-10-31, read, **and it corrects the order in [24-motion](docs/24-motion.md) and [26-damage](docs/26-damage.md): the push comes before the contact, not after it.** The pass's last act is message `0x1b`, sent at once through the queue's slot 8 (`Control.dll:0x1001c2e7`–`0x1001c318`, `World3D.dll:0x10006460`), and the list delivered after message `0x1c` holds slot 7's posts, which the pass does not use. So the takt runs the move, the pass with its push, and the contact (`0x10006ce1`), each handing the mesh its matrix, and `stdRenderGame` follows `stdCalculateGame` on the same pass (`iron3d.dll:0x1005ea69`, `0x1005ed4e`). What is drawn is the contact's answer to the push, and a down push on a building is lifted back in the frame it lands in, as the frames already cited have it. The engine's picture was right and its reason wrong; no behaviour changed, and the row is gone ([24-motion](docs/24-motion.md#collision-between-objects--read)).
- [x] ~~[M17] Whether a building's collision mesh follows the nodes its own items turn: three mines' rotors, the Main Teleport's rings, `fr_e_brige`'s hub.~~ — closed 2026-10-31, read and measured: **it follows them, whichever item turns them, and the game keeps no solid.** The driver offers each channel through `IAnimation` slot 10 (`Control.dll:0x10021c97`, `AniMesh.dll:0x10005630`), marking the node stale and setting the object's `+0x1fc` (`0x1000a2a0`), and all four ways in to a face run the pose walk first (`0x1000ccc3`, `0x1000d424`, `0x10013efe`, `0x10013ff1`), one walk per object per frame a channel moved. The door's channel goes through the same call site, the control. The nine class-26 records turn 3,205 level-0 faces, 2,689 of them on `fr_l_mtp`. **The engine was wrong**: rotors, rings, the hub and a tower's raised mast stayed where they were first posed. `Solid::follow` re-places only the faces of nodes that moved, pinned to agree with a solid built afresh to 1 mm ([28-chassis](docs/28-chassis.md#every-component-is-stepped-not-only-a-device--read-and-measured)).
- [x] ~~The construction sphere's leftovers: which name the `mine` test that adds 15 to the radius
  looks in; the engine's own `construction::building_sphere`, flat at the placement's z; and the
  height under which a building's own collision context drops a bubble contact
  (`Control.dll:0x1001d846`).~~ — closed 2026-11-10, read and measured, **and the engine was wrong
  on two of the three.** **The name is the body's.** `CBuilding`'s `QueryInterface`
  (`Terrain.dll:0x10057d50`) answers ids 0, 6, `0x11`, `0x17` and `0x18` itself and hands the rest
  to its agent, whose interface `0x24` (`AniMesh.dll:0x10001181`) gives part 0's member name
  (`0x100025e0`, set at `0x1000311f`), and the agent is loaded from the `FORT` record's first slot
  (`Terrain.dll:0x10055e95`): `bu_l_mine`, not `fr_l_mine`. On all 34 `FORT` records the first slot
  names `mine` exactly where the record does, so the engine's `fr_*_mine` agreed on every shipped
  building; it reads the `bu_` name now. **The dome's frame and the kill take the read construction
  sphere**, 46.71 about (0, 5.27, 2.73) on the Small Tower, 2.73 higher and 0.09 wider than the
  engine's flat one. **A building's bubble takes no round under its cut outer contour's lowest
  corner.** The pass's manager `+0x14` is `CBuilding`'s `IBasement`, whose slot 7
  (`Terrain.dll:0x10056aa0`) reads `CBuilding+0xe0`, set to 100,000 by the constructor
  (`0x100569c4`) and overwritten through slot 6 by the landscape insertion (`0x10014654`, the slot's
  one call in the install) with the minimum its loop keeps beside the mean
  (`0x10010f55`–`0x10010f79`). *Checked by the coordinator*, after the accessor's `+0xdc` looked
  like a mismatch: the interface sits at `+4`, its vtable `0x1009b57c` stored there. Over the 167
  placed buildings the floor stands a median 1.11 m under the base, at or under it on 163; the
  engine had no drop and has `Target::bubble_floor`
  ([26-damage](docs/26-damage.md#a-round-meets-a-bubble--read),
  [24-motion](docs/24-motion.md#collision-between-objects--read),
  [32-builder](docs/32-builder.md#upgrading-a-building--read)).
- [x] ~~Whether every scenery object reaches the areal map's slot 3~~, out of the walker's line —
  closed 2026-12-05, read and measured, and the engine was right: **every one does.** The gate at
  `ArealMap.dll:0x1001f697` calls `0x10014580`, the module's own export `GetSystemArealMap`, which
  takes the game queue's first class-1 object, the landscape (`World3D.dll`'s GetQueue slot 12,
  `0x100079d0`), and asks it for interface `0x302`; the landscape answers with `+0x7bec`
  (`Terrain.dll:0x1001a2a2`), which only its constructor fills (`0x10017394`, panicking otherwise),
  and slot 3 does not use the answer. An add runs `OnAddStatic` once, a remove `OnRemoveStatic`, and a
  move re-files nothing; `iron3d.dll`'s mission load makes the landscape first (`0x100a2322`) and then
  every kind-2 and kind-3 record as class 10 with the landscape for its parent (`0x100a4334`,
  `0x100a43e4`). *Measured*: the 29 missions place 401 trees and stones, 303 of kind 2 and 98 of kind
  3 from 71 models, every one a `STAT` record and so kind 10 (`AniMesh.dll:0x100031c5`); the engine
  cuts all 401, one hole a static on each of the 28 playable missions, now pinned. Scenery is made
  only where the game's `+0xe7`, the session's server, is set; a network client's is not followed.
  *Coordinator re-read*: the export, the call and the `test eax, eax` after it
  ([24-motion](docs/24-motion.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)).
- [x] ~~Whether the walk-face query reads a door's faces~~ — closed 2026-12-05, read and measured, a
  negative with its control, and the engine was right about doors: **a door's leaf is ground to it as
  any floor is.** `CBuilding` hands interface `0x25` to its agent (`Terrain.dll:0x10057cf6`), whose
  slot 2 (`AniMesh.dll:0x1000ccb0`) poses the mesh first (`0x10008b30` at `0x1000ccc3`), so a leaf
  stands where its channel put it, and then visits every node, batch and triangle the query's words
  let through (`0x10007f2e`, `0x10007fdd`, `0x1000802d`). Nothing on that path asks about a door,
  where the same listing finds the push-out's door test (interface `0x17` at `0x1000dd1f`,
  `IsDoorOpen` at `0x1000dd3f`). *Measured*: no node of the 435 meshes carries flag 2, the one node
  flag the query leaves out; 54 of the 56 door leaves have upward faces, 184, 156 of them flagged 2
  and none in a batch left out; the Large Factory's `i05` tops out at 15.36. So the game's walker
  rides a sinking leaf down as the engine's does. Read beside it, and wrong in the engine: the ground
  contact's own words (0, 2, 0, 0, `0x208`, 0, 8, `Control.dll:0x1001a66c`–`0x1001a687`) leave out
  batches flagged 8 or `0x200`, and 24 upward level-0 faces sit in them, the portal quads on `i09` of
  the four institutes, which the engine's contact took for ground and now does not
  ([24-motion](docs/24-motion.md#a-doors-leaf-is-ground-to-the-walk-face-query--read-and-measured)).
- [x] ~~[M14] Which buildings' hall ways the world search holds~~ — narrowed 2026-12-05, read, the
  stand-in kept, and **the read meets a recording it does not explain**, queued under *Mission 04*.
  Every building in the queue's class-3 list that answers `0x303` and has an id, no flag or kind
  choosing. `MHallWay` slot 11 links each exit out to the walkable areal or sub-areal under it at
  cost 1 (`0x1000b4db`–`0x1000b56f`) and each flag-4 vertex to another building's within 50 at 0.1,
  from `OnAddStatic` and `OnRemoveStatic` alone, for every building at once. The ground is linked
  **in** to an exit only by the areal link pass (`ArealMap.dll:0x10023240`, *LINK: Areal-Out* and
  *LINK: SA-Out* its only `LINK:` lines), which has three calls and no stored pointer — the map's
  load inside the landscape's constructor, before any building stands (`0x1001e657`), and
  `OnAddStatic` and `OnRemoveStatic` for the areals a static breaks and their walkable neighbours
  (`0x10022c70`, `0x1002312a`) — and the search runs forward from the unit
  (`Behavior.dll:0x10036865`–`0x1003695a`). *Measured*: 266 of the 1047 exits over walkable areals
  stand on an areal a placed tree or stone relinks; on Tut_4 that leaves exit 67, which the
  recording's helicopter takes, unlinked. *Coordinator re-read*: the three calls, and the address
  nowhere as data. **What it missed, corrected 2026-12-13**: a static is not only a tree or a stone.
  Every building hands its own id to `OnAddStatic` from `Behavior.dll`, through a slot and not a
  symbol, so its exits are linked in as it attaches (*Mission 04*) ([24-motion](docs/24-motion.md#who-relinks-a-hall-way--read)).
- [x] ~~[M3] What the ground contact's line left: the landscape kept whole under a building's footing,
  where the game cuts it and links its faces to the footing's; and a machine drawn a straight share of
  its step's way along, where every state but one with bit `0x10000` is read to stand where node 0's
  own animated travel has got to.~~ — closed 2026-12-15, read and measured, **the engine wrong on both,
  and both fixed**. **The cut.** The insertion's piece builder (`Terrain.dll:0x1000bdb0`) and basement
  builder (`0x1000cd40`) write one face array, corners counting as one within 0.01 across the ground
  (`0x10008170` against `0x1009a208`), and three passes link it. *OUTER LINK* (`0x1000c8b8`–`0x1000c9bc`)
  gives a piece's edge that is the whole of its cut face's edge that face's neighbour as `0x8000|n`,
  the landscape round the cut; every new face's free edge is matched against every other's
  (`0x10011ec4`–`0x100125ac`), linking the pieces to each other and to the footing along the contour;
  and each `0x8000|n` is resolved, a neighbour itself taken out failing the insertion (`0x10012840`),
  any other copied in with its edge pointing back (`0x100125b6`–`0x100135d4`, *"Replacing face #%d"*).
  *Measured* over all 167 placed buildings: 2028 ground faces taken out, 5312 pieces and 6228 footing
  faces laid, every remainder closed and every link answered from the other side; the 8 insertions
  that take out an earlier one's pieces are the 8 contours docs/03 already counted, the control. The
  engine's new `parkan_sim::insertion` cuts building by building and the ground walk, search and
  `below` go face to face; a walk that reached its face as the 24th now meets the 25th, as read.
  **The draw.** `0x10015a50`, handed the phase and the pose's eased weight w by `0x100059a0`, adds for a
  state without `0x10000` node 0's translation in the pose the mesh plays now (`AniMesh.dll:0x10005df0`)
  less (1 − w) × state `+0x68` + w × `+0x84`, node 0 at its two pairs' first frames. Of 1690 states 889
  carry the bit, all 421 fixed ones among them; the 801 that do not are in 12 controllers, nine of
  `bases.rlb`'s (450) and the animals `a_a_l1`, `a_a_l4` and `a_a_l5` (351), counted again by the
  coordinator. On 115 states the drawn place leaves the straight line by more than 5 cm: the Small
  Walking Chs's run bounds 2.6 m up mid-stride, `r_b_05` departs by up to 10.6 m. The hero is unchanged.
  Both rows leave the stand-ins table
  ([03-terrain](docs/03-terrain.md#placing-a-building-cuts-the-landscape--read-in-outline-and-measured),
  [24-motion](docs/24-motion.md#collision-between-objects--read)).
- [x] ~~**Three AI units that stand with a speed commanded and go nowhere**: C02 M01's flying animal 4
  and C02 M02's walking animals 19 and 20, counted 2026-12-13.~~ — closed 2026-12-15, measured, **all
  three the engine's fault**. By the same measure, 14 missions of 150 s with the hero idle, today's
  engine finds **none**, flyers and animals included. The control: the engine's account of an animal's
  walk from before 2026-12-15 put back (points at the walk's own height, no replan) finds the same
  three, the bird at (540.8, 227.8) 31 s with 170 m/s written, the tushkans 22 and 24 s. A new install
  test lets no unit stand on C02 M01 or C02 M02, and C02 M04's no longer allows its walker 10. Over
  600 s the measure finds only C02 M03's tushkans, which the walking animals' line keeps
  ([24-motion](docs/24-motion.md#what-a-wall-does-to-a-walk--measured-and-a-stand-in)).
- [x] ~~**A warbot that stopped on C02 M03's west bridge**, SWW-10 (id 53), seen 2026-12-05.~~ — closed
  2026-12-15, a negative with its control. C02 M03 run headless 30 minutes at each of the three levels,
  the hero idle and every unit sampled once a second: walkers crossed the west bridge's two halves
  (targets 24 and 25, at (231, 1009) and (241, 935)) in 22 runs, by 3, 3 and 5 units, SWW-10 both ways
  on easy, and none staying within 2 m of a place for more than 1 s; measured again on the Wizard's
  whole-millisecond clock, 23 runs of 5 to 30 s. The control is the east bridge, 25 runs, where the
  same measure does find a stand, SWW-13 on hard waiting 26 s on its escape with no velocity written
  before it goes on, and the map-wide search for 60 s stands with a walk in hand, which finds the
  tushkans and nothing on a bridge
  ([24-motion](docs/24-motion.md#a-legs-points-and-their-times--read)).
- [x] ~~[M14/M8] How the Wizard samples its heading curve past a segment's end, where the engine stops
  at it~~ — closed 2026-12-15, read, **the engine wrong and fixed**; the rest of the walker's line is
  narrowed in the queue. Neither the velocity sample (t + dt/2) nor the heading sample (t + dt) is held
  to the segment (`Wizard.dll:0x100031c3`–`0x1000326c`, `0x100033dc`–`0x100034a2`), nor the blend's u to
  1; the takt keeps a segment only while its end is at least a frame on (`0x10001da6`–`0x10001ded`,
  dt in whole ms) and a segment starts at now (`0x10002d4a`), so a sample runs past the end only on
  the first takt of a segment shorter than the frame. **The clock is in whole milliseconds**
  (`0x10001000`'s `fistp`, the integer compares at `0x10001deb` and `0x10002dba`, a segment's time the
  difference of two integers at `0x10002f3e`–`0x10002f5e`, re-read by the coordinator), so no segment
  is shorter than 1 ms; the engine's own sum of 60 Hz frames, short of a stop due at 1000 ms by
  10⁻¹² ms, made a segment of 10⁻¹² s on the merged tree and swung Mission 03's two idle `r_l_02`
  round, and its clock is rounded since. Over the 14 missions × 150 s at 30 Hz, 8,984 of 635,304
  heading samples fall past their segment's end, all but 14 by less than the third of a millisecond a
  frame loses in its rounding, and 8 velocity samples. The stand-in's reason, that the engine turns
  once a state step, was no difference: the game does too. Read beside it: the
  obstacle run (`Behavior.dll:0x10022540`) is a length along the contour's edges, and the sub-areal
  tracer names itself `GenerateSubAreal()`
  ([24-motion](docs/24-motion.md#the-heading-curve--read), [24-motion](docs/24-motion.md#the-local-path--read)).
- [x] ~~[M14] Whether the game's walking animals walk to the points the walker raises 45 to 95 m for
  them.~~ — narrowed 2026-12-15, read and measured, the stand-in kept and its reason restated; what is
  left is queued. All 29 placed animals carry the Type `0x10040f52` compares for equality, so all 11
  walking ones (5 tushkans, 4 `s_arah` and 2 `l_arah`) are given the raised points, the height call at
  `0x1003a726` being gated by `+0x14` alone. But the climb never reaches the planner: the hand-over's
  `0x3030` zeroes a walker's up axis, and the height reaches it only through the leg's direction and
  time. **It is not the height that holds C02 M03's tushkans**: at the stand-in's 15 they stand too,
  three over 600 s of the 14 missions against the read's two, and over 25 minutes at 252, 953 and
  391 s, its target 10 from 425 s where raised it is in its stand anchor by 8.7 s. A one-point leg out
  of a stop asks up to twice the walk's speed, a replan starts from the last point's velocity
  (`Wizard.dll:0x10002d18`; the clear at `0x10001e70` leaves it), and a tushkan in its stand anchor
  with more than its walk anchors' 6 m/s written stays there. *The Convoy*'s two small lobsters
  engage the hero alike under either account
  ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [x] ~~[M15] Whether a control pod's glass canopy keeps out a unit too tall to pass under it.~~ —
  narrowed 2026-12-15, measured and read, the stand-in kept; queued again with its lead. The 234
  faces are upright walls facing out of their ring, normals level to 1e-4, open above and below. The
  push-out builds each plane from the stream-7 normal and reads no batch word before `0x1000e900`;
  only the hider test asks the two-sided bit (`0x1000d865`), and the only nodes it skips are hidden
  (`0x1000dfe9`), so nothing read lets a tall mover through from outside. On 15 pods, not 16, the
  waiting canopy's lower edge is 5.48 to 5.80 m over the pad: **the Small Mine's waits down**,
  `fr_l_mine`'s first computer playing its canopy over frames 0 to 1 where the canopy stands on the
  floor at 0, a 5.8 m ring round the pad. Part 4's red on the Light Tower's pad rises from the foot of
  the view at 21:46.3–21:47.4 and stays below the eye, which a canopy coming down from 5.6 m would
  not ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)).
- [x] ~~What the mast setter's stowing arm was written for.~~ — closed 2026-12-15, read, a negative
  with its control: **unreachable in the shipped game**, the unused half of a template its three
  neighbours use both halves of. A scan of every call, jump and conditional jump in `Behavior.dll`, and
  of every section for a dword, finds one reference to `0x100199b0`, the fight module's call after
  `push 1` (`0x10024202`); nothing jumps into its body and it is not exported. The latch `+0xad` is
  written only at `0x100037bc`, `0x1001983f` and `0x100199c8`. The control: the same scan finds the
  camouflage setter's two callers and the repair setter's three, both using their off halves
  (`0x10017fcc` and `0x1003494f`, `0x10017d2d` and `0x10034965`); the routine that switches both off
  (`0x10034930`) does not call the mast's, and a fifth setter (`0x10019ae0`) is a bare `ret 4`. All
  14 tower states play frames 0 to 0, and no `.adm` ships. The engine never stowed one
  ([28-chassis](docs/28-chassis.md#what-stops-a-towers-mast-at-the-top--read-and-seen)).
- [x] ~~`CBuilding`'s own slot 6 cell walk (`Terrain.dll:0x1005a6c0`), not followed; the pair's face
  source taken to be the agent's mesh.~~ — closed 2026-12-15, read, **the docs' face source
  corrected**, the engine's part queued. A building's agent is loaded with `CBuilding` as its outer
  (`Terrain.dll:0x10055e89`, into the agent's `+4` at `AniMesh.dll:0x100173f7`), and its load hands that
  outer to `CreateCollObject` (`0x1000337b`, into `+8` at `Control.dll:0x1001f2a5`), so the collision
  attach's request for interface `0x18` reaches `CBuilding` and its own `+0x10`. The pair's face query
  is `CBuilding::GetFirstIntersectedFace`, `Render`'s cell walk for a segment: the exterior list
  outside the sphere; inside, the rooms whose level-0 box plus 1.0 and whose mesh hold the segment's
  start, each node with its children that are not cells; and every portal struck (bit 8 cleared from
  the filter) gone through into the node it names, up to 200 times. The engine meets every shut face,
  now a stand-in ([28-chassis](docs/28-chassis.md#a-buildings-faces-are-met-cell-by-cell--read)).
- [x] ~~**What separates control message 7's argument 0 from 1**, which `Control.dll` treats alike.~~
  — closed 2026-12-15, read, the engine right. Only a round's control system treats them alike.
  `LoadControlSystem` (`0x10032290`) gives a round, agent kind 9, the base class and every other kind
  the derived one, whose slot 2 (`0x100314f0`) takes messages 4 and 7 itself: its handler writes the
  same `+0x618` and `+0x61c` and then sets the turret lock `+0x65c`, property 179, to 1 for argument 1 on
  a unit and to 0 otherwise (`0x10031a38`–`0x10031a4b`, re-read by the coordinator), clearing the strafe
  angle for both. So **1 hands an object to the player and 0 to the AI**. Outside: the Wizard keeps the
  argument as its mode unless it is 2 (`Wizard.dll:0x10001ced`) and runs the unit's `.tbl` only in mode
  1 (`0x10001ca2`); the behaviour tells 0 from 1 only leaving a mirror's 2, where 0 alone reloads the
  profile (`Behavior.dll:0x10006297`). The one untraced sender (`World3D.dll:0x10005e34`) is in the
  export `SetStateForGameObjects`, handed 0 as a level starts (`iron3d.dll:0x100a3cd2`) and from two
  network paths, 2 at `0x10008e5a`; the control, the same push-pair search for message 12, finds its
  sends ([13-control](docs/13-control.md#control-message-7-says-who-simulates-the-object--read)).
- [x] ~~[M7] Which pose the mesh holds when the loader compares a state's last pose with a contact's
  height.~~ — closed 2026-12-15, read and measured, **the stand-in made no difference**. The attach
  poses the mesh itself before it reads a point: both frame pairs to (0, 0) through `IAnimation` slot
  26 (`AniMesh.dll:0x100058f0`, at `Control.dll:0x10019e2c`), time and weight to 0 through slot 25
  (`0x10005890`, at `0x10019e39`), and the root's frame-0 travel added back through slot 32
  (`0x10005df0`, at `0x10019e54`), before `0x1001b6a0` copies the record in (at `0x1001a07a`). Frame 0 is
  the rest key of all 1845 nodes of the install's 435 meshes, and over the 98 controllers `objects.rlb`
  pairs with a mesh and control points the same 1546 of 2633 contacts plant from either. The engine
  now poses frame 0 by name, pinned by an install test, and the row is gone
  ([13-control](docs/13-control.md#a-footstep-end-to-end--read-and-measured)).
- [x] ~~[M8] Whether a digit that picks a wingman or an order also toggles the hero's guns.~~ — closed
  2026-12-15, read, **the engine right by the wrong route and wrong in one case**. The window routine
  queues every key for the driven unit's table (`UpdateManualEventsList`, `iron3d.dll:0x100a0e6a`) before
  its listeners (`0x100a0eb8`), so the digit reaches the table; but the open selector shuts its gun
  selection. Opening calls the unit's manual controller slot 8 with 0 (`0x1006dc25`, `0x1006dbee`),
  clearing its `+0x30` (`World3D.dll:0x1000f07e`), and a `MCMD_SELECT` row on `CICLS_MULTIGUN` is then
  passed over (`0x10010791`, `0x10010888`); closing calls slot 7 with 0 (`0x1006db83`, `0x1006e2b4`),
  which sets `+0x34` to 2, and the gate opens two updates later (`0x1000ecd8`). So no digit selects a gun
  while the menu is up. The engine's 0 with the menu open selected every gun, failing a new install
  test before the fix; every key now goes through one `Play::input_key`. Mission 01's recording agrees
  without settling it, the weapons' lamps the same either side of both orders (208.0 and 228.9 s)
  ([31-packages](docs/31-packages.md#not-established)).
- [x] ~~[M10] Who sets the two countdowns, `+0xd0` and `+0xd4`, under which a device's channels are
  played between its steps.~~ — closed 2026-12-15, read, the engine right on the screen, its life
  update's pace queued. `IControl` slot 8 is `SetControlCalculationMode` (named in `Terrain.dll`'s stub
  table, `0x1009a390`): 0 sets `+0xd4` to 100 ticks, 1 sets `+0xd0`, 3 and 4 set and clear `+0xe0`. **The
  object's own render calls it every frame it draws**: `CBuilding::Render` with 0 and 1 once the
  building is in view (`Terrain.dll:0x10058e3f`, `0x10058e91`), the agent's render with level ≠ 4
  (`AniMesh.dll:0x1001505a`), 0 through the unit's own first-person view — both re-read by the
  coordinator. Of 84 two-push calls through `+0x20`, five are on an `IControl`; earlier searches had
  missed the building's because `Terrain.dll` builds the address with `add`, not `lea`. So whatever
  has been drawn in the last 100 ticks plays its channels every tick, as the engine does, and the
  unit the player looks out of runs its life update every tick, which settles docs/24's line on
  `+0xd4`
  ([28-chassis](docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).
- [x] ~~[M10] What a device's byte 0 of 1 adds from the machine's list at `+0xc4`.~~ — closed
  2026-12-15, read and measured, **the engine wrong and fixed**. `0x10020c25` looks the channel's second
  control point up among the live contact records at `+0xc4`, keyed at `+0x24` by the contact's point,
  and adds that record's `+0x54` over the channel's span; the ground contact writes `+0x54` every frame
  after the move while state bit 4 is set, the ground point less the contact point along the hull's up
  (`0x1001b44b`–`0x1001b4a6`). *Measured*, now a verify check: 24 channels carry byte 0 = 1, on the S-31,
  M-32, L-32, M-42t and L-42t, each naming one of its own controller's contacts, every contact once;
  the control, 0 of the 125 other device-driven channels with a second control point names one. They
  are **suspensions**, spans 0.32 to 1.2 m, where docs/28 had them *held*. A tracked warbot's belts now
  ride the ground gap of their own contacts, pinned by an install test
  ([28-chassis](docs/28-chassis.md#a-wheel-rides-its-contacts-gap--read-and-measured)).
- [x] ~~**Why Mission 03's transport takes 3 to 4 s longer over its round than the engine's**, what is
  left being in its two walks across the land.~~ — narrowed 2026-12-15, seen, the premise corrected;
  queued again as what holds the transport at its place. Tracked ten frames a second on the satellite
  map and carried onto it from the engine's own positions, both exits within 0.7 px, the land
  **agrees**: 13.5 and 14.6 s exit to exit against the engine's 12.2 to 14.5, a third crossing of
  14.3 s holding one 1.9 s stand 20 m short of the storage's exit (387.3–389.2 s; *read again
  2026-12-18* at ten frames a second, about 2 s some 26 m short, 387.6–389.6 s). The hall ways agree
  to 0.3 s. Of the round's 3.9 s (91.0 against 87.1 place to place) about 2 s is at the places: the
  recording stands 1.4 to 1.8 s longer at the storage, 0.8 to 1.0 s of it between the mark settling
  and the Ore bar starting, and 0.4 to 0.9 s longer at the mine. The hall-way test now pins the land
  crossing at 12 to 15.5 s too ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).
- [x] ~~Whether the game's hull turns past the heading the Wizard asks for~~ — closed 2026-12-18, read,
  **the engine wrong and fixed: the piece missing from the read was the Wizard's dt.** It is not the
  frame. The Wizard's takt asks its control for property 101 (`Wizard.dll:0x10001d8c`–`0x10001da0`),
  which answers with the control's own `+0xf0` (`Control.dll:0x1000e1d4`), the length of the state step
  the machine last began: the step stores it (`0x100053d1`, `0x100058ae`) just before it turns the hull
  (`0x100058c0`), and the constructor sets it to 1 (`0x10006d02`). The step turns the hull by spin × live
  rate × its own dt (`0x10014b56`), its clamp passed over while a written velocity stands (`0x10014c0f`),
  so a step as long as the last turns the hull by the angle and no further. It overshoots, by the angle
  × (this step ÷ the last − 1), only when a step outlasts the one before or two run between takts; that
  is *derived*, no recording being close enough to show it. `+0x1d4`, which the planner tests, is the
  spin written, a fraction, never a rate. The engine now hands the Wizard the machine's last step, where
  with the frame as dt the read's formula swung a flyer ±1 about its heading. Its planner, device
  selectors and effect times still read the step's turn over its length, a rate, a stand-in read since:
  the fraction strands C02 M03's capturer in the neutral mine's hall way 55 m short of its pod, which is
  not followed. *Coordinator re-read*: property 101's push and its scale of 0.001, the answer's `add eax,
  0xf0`, and the step's two stores, `fst`s that the index's field query does not list as writes
  ([24-motion](docs/24-motion.md#how-the-ai-drives-a-machine--read-and-measured)).
- [x] ~~**What holds Mission 03's transport at its place before the transfer begins**, about 2 s of
  the 3.9 by which its round outlasts the engine's~~ — closed 2026-12-18, read and measured, **the
  engine wrong and fixed: the task's takt**, the rest of the round queued. A transport's task runs only
  when its unit's timer `+0x938` fires (`Behavior.dll:0x10005148`, the stack's takt at `0x10005228` and
  `0x1000526d`), every 448 to 896 ms. The takt that finds the walker idle on the unloading vertex only
  puts it to state 4 (`0x1003264e`; at the mine state 2, `0x1003252c`), and ore moves from the next, 100
  a second of the time since the last (`+0x50`, `0x1003200e`–`0x1003202d`): 1.1 to 2.5 s from rest to
  the Ore bar starting, as read, against the recording's 0.8 to 1.0 s from the mark settling on its last
  pixel. The engine ran the round every frame and unloaded within a frame of stopping; on the unit's
  takt its bar starts 1.0 and 1.3 s after the transport stops, it leaves 0.77 s after unloading ends,
  and the round is 87.6 s, where it was 87.1, against the recording's 91.0
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).
- [x] ~~[M4] The life update and power tick on every tick for the unit the player looks out of~~ —
  closed 2026-12-18, read and measured, **the engine wrong and fixed**, what was not followed queued. Of
  the install's 31 stores to `[reg+0xd4]` and 35 to `[reg+0xd0]`, three of each are the control system's
  own: the setter's 100 (`Control.dll:0x1000472a`, `0x1000473c`), which the render's call through
  `IControl` slot 8 reaches, the constructor's 0 (`0x10006cd2`, `0x10006ccc`) and the tick's count down
  (`0x1000c843`, `0x1000c854`). None of the 66 functions in the two classes' other interface tables
  stores at an offset shifted by its interface, against the same sweep finding the node table at
  `+0x55c` as `+0x558` and `+0x54c` in four of them. And the jitter is drawn at every tick, before the
  test (`0x1000c74a`–`0x1000c7b5`), so the wait an update meets is a fresh draw each tick; the engine
  keeps one draw an update, as docs/13's row now says. The engine keeps the 100-tick countdown now and
  sets it at each tick's end for the hero on foot, the driven bot, or the tower or bunker whose guns the
  player sits at, and not through the outer camera, a command view, a briefing or the fallen hero's
  camera. Looked out of, the hero in Tut_1's lake loses life on at least 23 of 24 ticks, where it lost
  on 1, and through the outer camera on 1 or 2; the totals are unchanged and only the step is finer
  ([28-chassis](docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen),
  [24-motion](docs/24-motion.md#water-and-lava-beds-kill--read-and-measured)).
- [x] ~~[M14] Whether the engine can give the walking animals the read's 45 to 95 m~~ — closed
  2026-12-18, **the engine wrong and fixed**. With the Wizard timed by the state step since the
  twenty-fifth round, neither blocker the twenty-first round met comes back with all 11 placed walking
  animals raised as read (`Behavior.dll:0x10040f20`, the Type's equality at `0x10040f52`): in a copy of
  *Brute Force*'s flow, whose three monsters include the large lobster `l_arah`, the mission is won on
  easy, medium and hard, `41_mons` the last left each time, on hard the lobster gone by 108 s,
  `41_trans` by 278 s and the warbot ending `41_mons` from 80 m; all seven of the program's save tests
  pass, the three quick loads on C03 M02 among them, as do the install's C03 M02 save tests and the
  sweeps of campaigns 2 to 5. What made both go wrong on 2026-12-15 is not followed. The stand-in is
  gone, the height test the read's equality on the Type, and
  `campaign::c02_m03s_tushkans_and_c03_m02s_lobsters_walk_to_points_45_to_95_m_up` holds every point
  45.3 to 94.5 m up ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [x] ~~[M3] What holds a mover at a shut door the cell walk leaves out, and then `CBuilding`'s cell
  walk in the pair~~ — closed 2026-12-18, read and measured, **the engine wrong and fixed: the
  push-out holds it.** The doorway's conditional `0x20` does nothing for the pair: the walk tests a
  struck face's batch word for 8 alone (`Terrain.dll:0x1005b04e`), on the live word the face source
  answers (`AniMesh.dll:0x10013645`); the pair's filters leave out only batch 8 and `0x200`
  (`Control.dll:0x1001db1e`–`0x1001db48`); and the push-out takes the agent's nodes whole, asking
  `IsDoorOpen` of a door's (`AniMesh.dll:0x1000dd13`). Of the 356 door faces the walk leaves out, a
  1.59 m sphere stepped at each passes none: the 208 walls hold a walker, the 148 leaf tops, flagged
  floor, are passed by a walker's push-out and stood on by its ground contact, and all 356 hold a
  flyer. The pair now runs `CBuilding`'s cell walk against a building, its lists kept for each target
  and mesh and made again after a load; `the_push_out_holds_a_mover_at_a_shut_door_the_cell_walk_leaves_out`
  pins it, and `c04_m02s_enemy_defends…` went from 21.8 to 24.2 s. *Coordinator re-read*: the walk's
  `and edx, 8` and the filter's `or edi, 8`
  ([28-chassis](docs/28-chassis.md#a-buildings-faces-are-met-cell-by-cell--read)).
- [x] ~~[M4] Whether a block copy inside `Control.dll` sets the countdown that runs the player's own
  unit's life update and power tick every tick~~ — closed 2026-12-18, **none does**, a sweep with
  its control, and the engine right. Every one of `Control.dll`'s 277 `rep movs` and `rep stos` was
  followed to where its destination and count are made, and to the callers that pass the
  destination in: 23 inside the C runtime's own routines, 82 on stack frames (75 the function's
  own, 7 a caller's), 71 into a block `operator new` (`0x10032ded`) has just made, 41 into module
  statics (39 identity-matrix initialisers), 29 into the control system's own fields from `+0x100`
  on, 16 into list elements and 15 into other classes (the fight shield, the gun, the collision
  object, a 160-byte object). None lands on `+0xd0`–`+0xd7`, nor on that window shifted by any
  interface offset, the furthest `+0x10`–`+0x17`. *The control*: nine copies cover the window in
  their own pointer's terms, and each was placed by what the pointer is, as the gun's `+0x9c` or the
  motion body's `+0xb0`, the control system's `+0x264`. The game's 25 `memcpy` calls shift lists or
  fill buffers, and `memset` is called from the runtime alone. So the renders alone set the countdown,
  as the engine runs it ([28-chassis](docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).
- [x] ~~[M8] Which legs of a walk the local path runs on~~ — closed 2026-12-20, read, **the engine
  wrong**: every leg inside an areal and no hop across an edge. The global path never queues its
  waypoint. From a whole areal a step tests the way to it against the areal's other edges
  (`Behavior.dll:0x10036f9e`–`0x10037082`), queues the areal's corners 1 m in where it leaves the areal
  and meets a building's contour, and then two points for the waypoint, one moved back into the areal
  and one on into the next, each carrying its own areal (`0x10037088`–`0x10037436`), all 34,662 areals
  turning counter-clockwise; from a sub-areal it first walks round the sub-areal (`0x10041a00`) and
  queues its points either side (`0x10037dea`–`0x100381ef`). So the gate at `0x10038edc` runs the
  generator on every leg inside an areal, and a crossing at a line's own ends never arises. A searched
  flyer is a walker to the local path (`+0x28` clear, `0x1003bfcc`); overlapping footprints are one
  hole, 90 pairs on 106 areals; and a whole areal links to a broken one only across an edge holding one
  sub-areal (`ArealMap.dll:0x10023316`), 0 of 2400 shipped edges failing it. Bookings are the game's
  too: a walker books the two places next and the hall-way run after them where no other holds them
  (`0x100410c0`), gives each back as it passes and all whenever its walk is set afresh
  (`0x100411e0`, `0x1003c654`, `0x10041520`), and every walker but an escaping one waits for a clan
  mate's (`0x10040f90`, the `jne` at `0x10041089`), docs/24 having read the rule the other way; C02
  M01's two wingmen take the bridge in turn
  ([24-motion](docs/24-motion.md#the-local-path--read)). The step's change moved three plays
  by chance, not by a departure from the read, and their tests were set again: a probe's own search
  drew on the walk's random (`Behavior.dll:0x10042c10`), and now searches a copy; C03 M03's tank, on
  a stream that left it on areal 953, which no link leaves, now waits on the caravan's road; and C04
  M01's last monster on hard now falls to the warbot from 50 m, which its comment calls a lottery of
  which parts the hits land on (*corrected* 2026-12-20, after the round: what ran out was the
  warbot's battery, which nothing on a bot fills but a dock and its engines draw on first, not the
  luck of the parts. Driven back to a set distance each round and firing 8 s at a time, it was spent
  at round 29 on walk seed 777 with the monster's body at 16,569; driving only to come within
  100 m and firing only while the monster is within 100 m and in the sight, it wins all three
  levels on seven walk seeds. Every winnable search now puts the walk's random back as it found it,
  the harness's own included).
- [x] ~~[M15] Whether a control pod's glass canopy keeps out a medium or large unit driven into it~~ —
  closed 2026-12-20, read and measured, **the engine wrong, a stand-in**: it does not, and it is a
  wall all the same. The push's downward share is taken whole by a mover on a building's floor and
  lifted back by its ground (`Control.dll:0x1000c990`, `0x1000ca0d`–`0x1000cb62`), so only the outward
  share moves it, (r − D) h ÷ D; a sphere that clears the pod room's ceiling reaches at most 0.52 m
  over the ring's edge and meets a few centimetres a frame, 0.003 to 0.33 m at 60 frames a second for
  the 27 medium models over a 5.48 m ring, far under a driving step, and all 31 large stand 6.32 m and
  more, over every pod room's ceiling but the hangar's. C02 M04's `24mtrk1`, driven at the plateau
  tower's pod at 18.1 m/s, meets a push of 0.026 out and 0.141 down and slides under to the pod
  (`c02_m04s_medium_tracked_warbot_driven_at_a_light_towers_pod_slides_under_its_waiting_canopy`).
  The engine let every mover through those faces; it now holds them as read, the step's first stop
  asking the struck face's side (`0x1001dd42`–`0x1001dd78`). 19 of 21 pods rest with the canopy down
  and wait with it up, not 15: the Small Mine's channel is flagged 2, the three factories' canopy is
  the pod's second entry, and the main teleport's waits under its pad. The red in Part 4 is the
  hero's own cockpit shell, lit; what lights it is queued
  ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)).
- [x] ~~[M8] What a walker routed through a building waits for at a door whose node is gone~~ —
  closed 2026-12-20, read, **the engine wrong**: nothing. `MHallWay` slot 15 hands a door's link to
  the door's test (`ArealMap.dll:0x10009b40`) through the building's `IItemManager`, which reads the
  item, not the building's count or the leaf; the first thing it weighs is the node's life fraction,
  property `0x52` (`Control.dll:0x1002e68c`, `0x1002bc3c`), and where that reads 0 it takes the item as
  still and open (`0x10009bab`–`0x10009bc2`), so all 44 door links pass at once and slot 16 never asks
  the door to open, which stays as it stood. All 56 doors stand on nodes of 3,500 to 100,000 hit
  points of their own, flagged `0xd1`, and 48 go at their hull's damaged block, half its life; 0 of the
  install's 1066 components are an elevator, against the 56 class-12 doors, *the control*. The engine
  stepped a door whatever its node's life; a door's item now asks its node and a gate passes it
  (`a_warbot_taking_mission_02s_factory_goes_straight_through_the_west_door_whose_node_is_gone`, 2.4 s
  against 4.5 at a whole door)
  ([24-motion](docs/24-motion.md#a-leg-inside-a-building-and-its-doors--read-and-measured)).
  *Coordinator re-read*: the zero test and the progress of 1 at `0x10009bab`–`0x10009bc2`.
- [x] ~~**What stands a target dummy on the ground**~~ — closed 2026-12-23, read, measured and seen, **the
  engine wrong and fixed**: the ground contact, as any robot's. The two controllers, `r_h_01` and
  `r_h_03`, hold one state with bit `0x4` and one contact that bears the body, 2.80 m under the small one's
  origin and 13.87 under the big one's, so *Line of Fire*'s small ones drop 3.20 m from where the file has
  them and its big ones are lifted 5.37, their poles ending 0.37 and 1.26 m in the ground. The engine built
  a body only for a unit with a turret, and these are the two of the 374 without one. Drawn from the hero's
  place at 147.7 s and at 126 s, all of them stand as the recording's do; *the control*, the same views from
  the engine before, has the small ones hanging over the ridge and the big ones sunk in it to the board
  (`mission_01s_dummies_stand_with_their_poles_in_the_ground`). A dummy is still not pushed by what walks
  into it, which is read and has its row in [the README](engine/README.md#read-since-the-stand-in-was-written)
  ([24-motion](docs/24-motion.md#holding-the-body-on-the-ground--read-and-measured)).
- [x] ~~**What holds a walker's hand-over for a second 0.75 s**, at the corner where Mission 03's transport
  stands~~ — closed 2026-12-23 **unanswered, by the player's word**: it is not worth more work. The engine's
  transport stands there on about one trip in a hundred (13.0% of its searches go through areal 597, and 54
  of 600 walks through it stand), once for 0.75 s where the recording's stand is about 1.5; the walk with
  the stand in it takes no longer than the one without; and everything read about it is as the engine has
  it, so a change would be a guess in what moves every walker. That the stand is two holds stays *inferred*,
  and their cause *not established*
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).
- [x] ~~Which side of a seam Mission 04's helicopter is on as its first escape runs out.~~ — closed 2026-12-24,
  raised the same day from the monster's line, and **the engine was wrong, though not about the seam**. The
  seam is the game's: the ground contact drops a line from the node sphere's centre, however high the unit flies,
  and ~~hangs it on~~ holds the face it meets (`Control.dll:0x1001a450`, `0x1001b4a8`; *corrected* 2026-12-28: it is hung there only
  inside the building's sphere, so the helicopter, 121 m up, is on the node it was last over down inside, 17, on every draw, and
  its escape is over at 41.0 to 46.5 s, 41.9 at the median), and a hall way answers only a
  vertex on that face's node (`ArealMap.dll:0x1000be50`). On the wrong side of it a flyer loses nothing: the
  escape's 20 s are asked in the unit's own takt (`Behavior.dll:0x10005148`, `0x10005228`), and with no vertex
  the task is started again in the same tick (`0x1002c5df`), so neither walk-out check beside it finds the unit
  idle, and it flies on to a new point. openparkan asked every frame and emptied the walk first, and so walked
  the helicopter out of the generator's hole at 7 m/s for half a minute. *Measured* over 150 draws each: the
  escape is over at 38.7 to 56.4 s, 44.8 at the median, where it was 116.5; the two captures come 198.9 s after the
  order, where they came 263.0, the second 78.4 s after the first against the recording's 80.5. *Seen*
  ("training mission 4 teleport", xoPlGMdKVSY): *[escaping]* at 76.4 to 78.2 s, *[no order]* by 85, so the place
  taken for its start is where its escape ended. *Coordinator re-read*: the takt with its two checks, the
  start's call, and both panels
  ([31-packages](docs/31-packages.md#which-paths-a-unit-leaves-a-building-by--read-and-measured)).
- [x] ~~What frees a flyer beside a pod room's wall.~~ — closed 2026-12-24, raised the same day from the
  monster's line: **nothing of its own does, and the game's can stand there too** (*read*). A place is
  taken from a point whose time is up, reached or not; a search from a vertex to itself answers that vertex
  (`Behavior.dll:0x10020934`), and its leg tests neither link nor door (`0x1003fedc`), so the way is one
  straight line into the wall. *"RESET PATH !!!"* wants two points off with no plan between, and each plan
  clears the count and yields one. The walk out wants a place on no building (`0x1003de51`), and a capture has no
  limit of time (`0x1003036b`). The control is the reset where it is reached: with the last walk's points left in
  its hands the helicopter at the same place is put on vertex 8 in 0.6 s. No recording has been seen to show
  one. The engine keeps it there, as read. One step of the reset it had wrong: with no vertex to go to, the unit
  takes back the place it held before the points it dropped (`0x1003c9a3`–`0x1003c9ec`)
  ([24-motion](docs/24-motion.md#a-flyer-shut-out-of-a-pod-room--read-and-measured)).
- [x] ~~What else in the game goes by the uptime kept in a single.~~ — closed 2026-12-28, raised 2026-12-27 from the briefing's
  flame: **every machine, with its guns, its devices and its rounds, and it is not a hop but a wrong speed.** The control system puts the
  queue's milliseconds in a single (`Control.dll:0x1000787a`), and a state's step ends at a sum in singles (`0x100058b4`), rounded by
  the same amount each time, while the turn, the pull and the move take the step's length as it is (`+0xf0`, `0x100058ae`). So a step of 10 ms is one of 8 on a
  computer on for a day, and a laser flies 1.25 times as fast; the two rounds of 250 m/s do too, the hero runs 1.06, and the 14 chassis of 250 ms stay within
  1%. *Heard*: the running hero's cycle, 405.4 ms by his strides, is 384.9 ± 0.4 ms in "Part 7", 383.3 in "Part 8", 400.1 in "Part 6" and 408.1 in "Part 4",
  where clocks of 8, 8, 2 and 4 ms make it 384, 384, 400 and 408. *Seen*: the ground under the same L-2f hops by 1.45 on 13 frames of 162 in Part 7 and by
  1.24 on 62 of 400 in Part 3. **The controls**: the effects had put Part 6 at 2 ms and Part 7 at 8 by another road; and the sweep, 1395 `fild` in 14 modules,
  returns both known sites. The behaviours, the Wizard's curve, the clans, the sky, the water, the snow and the briefing's camera take the difference in whole
  numbers and lose nothing. Past 3.1 days a 10 ms step ends where it began and nothing ends the tick's loop (`0x1000c717`): the game would hang at the first
  laser shot, which is *derived* and in no recording. The engine had only the effects on that clock; `--uptime` has the machines, guns and rounds on it now, and
  the default, a computer just switched on, plays as before. *Left out of the queue*, as no recording's computer is known to have been on so long: what a guided missile
  does on a tick that has not moved, which asks it for a turn that is no number (`0x1000cd83`).
  *Coordinator re-read*: the sum, the length beside it, the tick's dt and both loops; worked the steps out again from the rule; and found the hero's cycle by
  the beat of the sound alone, with none of the game's own samples: 383.5 ms in Parts 7 and 8, 400.0 in Part 6
  ([24-motion](docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)).
- [x] ~~Which speeds and times the docs read off a recording carry its computer's clock.~~ — closed 2026-12-28, raised the same day: **49 of them go by it, two
  are skewed by it, and it misled no constant.** The hero's figure on his own panel is drawn in the pose he stands in, so its legs go round once a run cycle, and
  they tell the clock of a recording whose steps cannot be heard. With his feet and with a held gun's shots all nineteen are known: 1 ms or less in Parts 9 and
  10; 2 in Parts 5 and 6, the four training missions and *The Arrival*; 4 in Parts 1 to 4.5; 8 in Parts 7 and 8 and *Outflanking Maneuver*; 8 or 16 in Part 6.5;
  8 or more in *Unstable Equilibrium*. **The controls** are Parts 6 and 7, known before from sparks and a plume, which come out at 400.0 and 384.0 ms, and Part 9's L-7f over its 454 m.
  Of the 49, 31 are within 1% (two perhaps within 2.3), 9 are the hero on foot, 1.4% fast or 0.6 slow, 6 are guns, which are late by their frames and not by the clock, and one is his cycle, the control. **Two are 5.6%
  fast**: his 14.8 m/s round the Light Tower is the 14.0 he can do, and his 10.4 across the Transformer's line is 9.8, which puts its bar at 158 m and not 157. Neither changes what was concluded.
  The engine's 98 comments that name a recording and a time, and its stand-ins, hold no constant fitted to one that is skewed.
  **A held gun loses what its frames leave over** (*read* and *heard*): a step with no length ends where it began and the next begins at the tick (`Control.dll:0x1002d2ad`–`0x1002d2d3`), so the hero's
  cannon, 250 ms by its figures, fires every 266.88 ± 0.03 (Part 10, 660 shots), and every 280 on a clock of 8. The engine fired so already, but for `--uptime`, which set the
  rounded ends against a time that was not; the default is unchanged.
  *Left out of the queue*: 8 ms from 16 in Part 6.5, and from more in *Unstable Equilibrium*, on which no measurement turns.
  *Coordinator checked*: the driver's instructions; and the cannon's shots by its own sound with no period assumed, 266.7 to 267.0 ms in Parts 10 and 6 and 278.9 to 280.5 in 7 and 8
  ([24-motion](docs/24-motion.md#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)).
- [x] ~~Whether a flyer really goes down with the building it flies over.~~ — closed 2026-12-28, raised the same day from C05 M01's lost plan: **it does not, and the engine was killing
  monsters for free.** Between the two reads the claim was *derived* from lies a third, unread and marked so in the ledger. The placement asks the unit and the face's object for their agent's spheres and hangs the one
  on the other only where the first lies **wholly inside** the second, the centres no farther apart than the radii differ; otherwise it returns, and the unit stays on what it hung on
  (`Terrain.dll:0x100261a0`–`0x100262ae`). Run whole in an emulator on 4,000 made-up pairs it hangs the 2,030 that are so and no other; **the control**, a hero on a floor, hangs. The landscape's
  sphere is 10,000 (`0x1001b6d0`) and takes everything back. C05 M01's monster, 43.3 in radius, is hung on the generator only within 13.6 m of its sphere's centre, and flies 70 to 90 m up; no building's sphere of
  66 reaches more than 107.4 m over its top, and the AI flies over one at 115. So who goes with a stage is who is in the building or low among its walls. **No recording shows it either way**: `exp_frt.wav`, which only
  a building's stage plays, stands out three times in the nineteen soundtracks, all in Part 6 and none with a flyer over it; the control is Part 4's valley tower, found, though faintly; and Part 10's monster never
  comes to its generator, but is shot down at 17:39.5. The engine keeps what a unit hangs on apart from the face it holds, and asks that for the kill, the escape, the doors, the pod, the light of a room
  and the collision pass. Mission 04's helicopter, 121 m over its generator as its 20 s run out, is never put down on the hall way now, where it was on 98 draws of 150.
  *Coordinator re-read*: the spheres' two words, the difference, the square and the branch
  ([26-damage](docs/26-damage.md#hit-points--read-and-measured), "What hangs on a node").
- [x] ~~What becomes of a unit hung on a building that is taken out of the world.~~ — closed 2026-12-29, raised 2026-12-28 from the flyer's line: **it is deleted with the building, and nobody is left there to be.**
  An agent's destructor begins with its children and calls `DeleteGameObject` on each (`AniMesh.dll:0x100011b0` → `0x100174a0`), and a building's destructor with its agent (`Terrain.dll:0x10056da0`), so such a unit
  goes at once and without dying. openparkan gives it back to the landscape. It can happen in single play, where the line doubted it: an upgrade deletes the old building at 50 s (`Behavior.dll:0x10033703`).
  But the dome kills every unit in the construction sphere every 250 ms until then, but for an invulnerable one; the builder at work, which is one, waits 20 to 70 m outside; and **0 of the 697 units** the 29
  missions place are, where the control, their 167 buildings, has one. The other calls that delete a building take one just made and refused. *The player says the same of the dome*, and that an overlap should not come up,
  as the game takes no builder's input until a construction is done. For one builder the read agrees; for two it does not, and that remainder is in the queue under AI, scripts, packages and economy.
  *Corrected with it*: a refused build is not told to the player, where [32-builder](docs/32-builder.md#building-a-building--read) had the game told; its callback is filed as 0 (`iron3d.dll:0x10075c0d`)
  ([24-motion](docs/24-motion.md#finding-the-ground--read), step 7; [32-builder](docs/32-builder.md#upgrading-a-building--read)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [x] ~~[M4] Whether the landscape is among the objects the sight ray walks~~ — closed 2026-09-18:
  **it is, and it is walked first**, because the world's root object *is* the landscape.
  `CLightning::Init` fetches the root through slot `0x30`, reads its class through the same slot
  `0x2c` the walk uses, and panics *"Root object is not a landscape"* unless the class is 1
  (`Terrain.dll:0x10071c44`, read out here verbatim); the walk admits `1 << class` against the
  query's mask through the table at `0x1009a5f0`, and the sight's `0xfff`, a round's `0x41e` and the
  camera's `0x41a` all carry bit 1. The landscape answers interface `0x18`, whose slot 6 is
  `GetFirstIntersectedFace`. The control is that the same enumeration finds the child lists the walk
  descends into (`0x100254e4`, `0x10025520`). A correction falls out with it: the sight's query
  excludes **nothing** (`0x1002a68e`, zeroed at `0x1002a6c1`), so unlike a round it **stops on a
  lake's surface**. The engine had given the sight ray the round's water-excluding index; fixed and
  tested ([29-weapons](docs/29-weapons.md)).
- [x] ~~[M4] What a falling round's mount solves for with no target, which way its lift turns on a
  hung turret, and whether a player's turret is in `CIS_MANUALCONTROL`.~~ — closed 2026-09-19; the
  headline was **stale** (the traced point less `TurretCenter`'s position; a manual turret gets no lift
  and its gun is ready) and the remainder is now read — **on a false premise**. A gun with no mount
  keeps the **1** its constructor writes into `+0x118` (`Control.dll:0x100295b3`), the mount step being
  the only other writer, so it is ready for good and never lifted. But **the Small Bunker is not an
  example**: `e_bnt_lt_01` has no follower channel of its own, yet each `e_gun_fc_08` bolted to it
  **brings its own** (node 2, flags `0x8`), and a fitted part's follower joins the turret's list at load
  (`0x10009120`) — so the bunker's flamers are mounted and lifted like any other lobbing gun.
  *Measured* over the 458 assemblies: **1,015 followers against 1,034 guns**, and the **19** assemblies
  that fit more guns than followers are three animals' own guns, six guns filling a builder's battle
  slot and ten second beams of a builder module — **every one of the 19 fires a mode-0 round**, so no
  lobbing gun is ever left unmounted. Report 7 is **two** refusals, not one: the ready byte
  (`0x10029d27`) and the range (`0x10029e37`), whose value 8 is the round's `.ctl` +108, already read
  ([29-weapons](docs/29-weapons.md)).
- [x] ~~[M4] Whether an AI-set target survives the player taking over, and what sets the hero's
  target field (`+0x38`).~~ — this line was **stale**: an earlier round made it moot and this file was
  never ticked. The player's target list sets the turret's target whenever the player's target changes,
  so there is nothing for an AI-set target to survive into
  ([29-weapons](docs/29-weapons.md#the-players-target-reaches-the-turret--read)).
- [x] ~~[M4] How a gun's capacitor refills (the power tick)~~ — closed 2026-09-18: **by the power
  tick alone, 250 ± 31 ms** (`0x1000c756`), the same tick a building runs, out of the carrier's
  batteries. Slot 5 asks for `power × dt` plus `value 1 − charge` and slot 6 banks `level × ask −
  power × dt` (`0x10029a40`, `0x10029a90`); nothing else writes the charge but the parse, a shot and
  a dock's rearm. *Measured*: **all 158 shipped class-2/30 components have `power` = 0**, so the ask
  is the lack exactly and a full tick refills outright; capacitors run 0.1 to 6400 over 133 records,
  and **every one of the 153 with a shot energy holds at least two shots** (2.00 on `e_gun_bl_17` to
  6666.67 on `e_tur_bt_11`), so no gun is ever stopped by charge on a single shot — only on
  sustained fire, at 0.04 to 31.22 a second against a bot battery's 5 to 34.5. The engine was
  already right for a unit with a battery; the stand-in only ever covered a *building's* guns and
  now says so. A neighbouring claim is **corrected**: the charge level of a gun with no capacity is
  set by **nothing**, not by a shot — all three writers of `+0x4c` sit behind a `value 1 > 0` gate,
  so the five such components keep the 0 their constructor leaves
  ([29-weapons](docs/29-weapons.md)).
- [x] ~~[M3] How the camera builds its frame when its up is parallel to the look.~~ — closed
  2026-09-20, **and it is not a fallback but a built frame**. The branch at `Control.dll:0x10023769`
  calls `0x10003ef0`, which takes the look's **horizontal perpendicular**, `(−look y, look x, 0)`, for
  its side — normalised where the look's z is non-zero and left alone where it is — and `look × side`
  for its up, with the bottom row (0, 0, 0, 1). Two axis cases take a stored triple instead, the world x
  axis where the look's x is exactly zero and the world y axis where its y is, **dropping the sign the
  perpendicular would carry**, so half the looks on each axis get a frame rolled 180°. The test is read
  too: `g_FastProc` slot `+0x98` normalises the side in place and returns its old length, compared
  against **0.0** — an exactly zero cross, not a near-parallel pair. The stand-in's measured half holds
  and is now in `verify`: posing every camera's control points over every frame its own and its
  turret's channels play, the look's closest approach to its up over the **63** camera components is
  **9.99°** (`e_tur_lt_01`), 54 no nearer than 10° and the two animals' cameras square at 90°. The
  engine took an arbitrary orthonormal pair; fixed and pinned ([30-turrets](docs/30-turrets.md)).
- [x] ~~`e_gun_bl_03` and `e_gun_tl_02` carry a follower and no gun: are they never fitted, or does it
  pair with a later gun?~~ — closed 2026-09-18: never fitted. Both are on 0 of the 458 assemblies and are
  two of the four `e_gun_*` absent from the 395-entry part list every `.trf` carries and from
  `objects.dlb`; the install names them nowhere but `objects.rlb`. Their controllers hold one channel and
  no components, and their `.cpt` is empty, so there is no muzzle either. Over all 458 assemblies no
  follower is left without a gun ([29-weapons](docs/29-weapons.md)).
- [x] ~~The AI fight module~~ — closed 2026-09-19; its two aim factors and tasks 2, 3 and 5 were
  **stale** (`1 − θ × d ÷ R`; go, attack and search). **The lead is the turret's fastest gun.** The
  turret record's `+0x1c` is an index into its own list of 88-byte gun records, and the refresh
  (`0x1001c1a0`) zeroes it and keeps the index whose gun record `+0x14` — property `0x54`, the round's
  top speed — is **strictly greatest** (`0x1001c37d`–`0x1001c398`, re-derived by the coordinator), so
  ties keep the first fitted; a third copy of the loop at `0x1001bb30` is dead code, with no call, no
  jump and no vtable entry in the module. *Measured* over the 458 assemblies: 407 turret records, 312
  with two guns or more, **160 carrying guns of differing round speeds**, 85 where the fastest is not
  the first fitted, and **91 led by a 10,000 m/s beam** — which is no lead at all, so the missiles
  beside a laser are fired at where the target stands. **`MBehaviour+0x614` is the unit's live forward
  top speed in m/s**, so the bar is 0.5 m/s; *measured*, **19 of the 382** assemblies with a root
  controller are authored below it, all at 0.2, and they are exactly the fixed gun towers and the two
  practice targets — units, not buildings, so nothing lifts their bar and **an AI tower fires at 0.45
  where a warbot needs 0.85**. **The nibble is the object id's class**: `iron3d.dll` switches on
  `(id >> 24) & 0xf` and hands class 3 to the level's building list and class 4 to its unit list, so a
  winged SSM is held for **buildings** (*derived*) — which is what a 45–60 m blast at 700 m is for. The
  damage bar is `> 10,000` and 3 of the 62 `e_gun_*` with a round clear it, the next gun down doing
  3,000. Negative with control: the nibble is in **no shipped file** — of the 864 objects the
  **29** missions place it is 0 on the 463 owned and `0xf` on the 401 scenery, never 3. (*Corrected
  2026-09-20*: this line said "the 33 missions". The install has **33 maps but 29 missions** —
  `gamedir.maps()` returns 33 and `gamedir.missions()` 29 — and it is the 29 that place objects. The
  864 and its split are unaffected; only the attribution was wrong.)
  ([29-weapons](docs/29-weapons.md)).
- [x] ~~An AI turret's state word while it fights (`0x200` or `0x400`).~~ — this line was **stale**:
  it is `0x400`, set on every aiming pass, so the turret's unguided guns keep the target and the range
  gate ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read)). Whether the relink runs between that
  set and the gun's shot is still not followed.
- [x] ~~What the landscape face record's `+0x34` points at — the vector the outer camera adds 0.75 of
  to the point its line meets~~ — closed 2026-09-20, and it **reinstates a claim this page recorded as
  withdrawn on 2026-09-19**. That round published the normal reading, was sent back by a spot-check,
  repaired both broken links and then withdrew the claim anyway on the ground that **nothing writes
  `+0x34`**. That withdrawal was wrong. The landscape's constructor (`Terrain.dll:0x100166a0`) writes
  `this_outer + 0x7c48` into `this_outer + 0x170` (`0x10018dd0`–`0x10018ddb`) and installs the interface
  vtable `0x1009a3c4` at `this_outer + 0x13c` (`0x10016e9b`) — so `+0x170` **is** the interface's
  `+0x34` and `+0x7c48` **is** its `+0x7b0c`, the very buffer the flag-2 block fills from the face
  record's three `int16` at `+0x14`, scaled by 1/32767. **Re-read by the coordinator** on one continuous
  decode from the constructor's entry to its first `ret` at `0x100190f9`, which contains both sites; a
  second install of the same vtable at `+0x138` (`0x10019463`) lies *past* that `ret`, in another class,
  and does not govern this object. **The sweep missed it because a multi-interface object's constructor
  writes the pair in the most-derived object's coordinates, not the interface's** — a bullet is now in
  [09-method](docs/09-method.md)'s *Searches that do not discriminate*. So the camera stands at the
  point met **plus 0.75 × the struck face's own normal**, 0.75 m out along the surface; the engine had
  brought it back along its own line, and is fixed and pinned. Read for the landscape; the same field on
  a mesh object was not traced. **The outer view's flag `0x20` closes with it**: it is the camera's
  **infrared**, read off the game's view (slot 20) and or-ed into the outer view (slot 13) at
  `0x1003895c`–`0x10038990`, set and flipped by `CIS_INFRARED_ON/_OFF/_INV`
  ([30-turrets](docs/30-turrets.md)).
- [x] ~~What writes the design row's node field, inside the fits' loop over a part's nodes~~ — closed
  2026-09-20; `+0x00` and `+0x24` are **narrowed**. The fits' loop is
  `iron3d.dll:0x10052809`–`0x1005290c`: the catalogue is asked how many nodes the part has, the counter
  runs **1 up to that count**, each node's socket label is fetched and a node that answers none is
  passed over — and the counter itself is written into the prototype record at the offset the list
  insert copies to the row's `+0x04`. So **the field is the node's own index, not an ordinal, and node 0
  never opens a row**. *Measured* over the 33 `.dat` files the designer writes: all **138** external
  attachments are node ≥ 1, all 138 name a node carrying a stream-10 label, all 138 rise in node order
  under their host, and **only 60 of the 138** would also fit an ordinal over the host's sockets — which
  is what separates the two readings. `+0x24` **names the part the row holds** and `+0x00` **the part
  whose socket the row is**, both filled from a three-dword request the project answers (query 6 with
  `0x80000020`); what that handle counts was not read. The unit writer's test is confirmed exactly: a
  row is emitted only where `+0x20` ≠ −1 **and `+0x00` == 0**. Left open with it: the turret add appends
  socket rows to the **fourth** row array while the writer reads the **third**, so which tab each array
  is stays unread. (~~The Large transport's second slot and the Large builder's module socket~~ — closed
  2026-09-18: a socket's kind is its **stream-10 label**, not its node name, and the gun page is the
  label's last two letters after `e_gun_`. The Large transport has one socket, a cannon one; the Large
  builder's module is `Base_LU_02` and its cannon `Base_LU_01`, reversing the rule the small and medium
  builders gave. `objects.dlb`'s hanger rows agree on 48 of 55 turrets; its free text does not and was
  the source of "two battle slots".) ([37-designer](docs/37-designer.md),
  [38-designs](docs/38-designs.md))
- [x] ~~What stops the player building the six free turrets, and which state bits the design screen
  tests~~ — closed 2026-09-18: the screen tests `RESEARCHED` and `IN_TREE` and **not** `AVAILABLE`, which
  it parses and never reads. Five of the six are out of the tree in all **17** trees a player clan loads —
  not 11; `full.trf` is loaded by nobody and `data.trf` is the player's in nine missions. The hero's
  turret passes both bits in six of the 17 and is stopped one level further out: its page never opens,
  because `r_h` is not a chassis-page prefix at any factory grade. Zero cost is not the gate
  ([30-turrets](docs/30-turrets.md), [38-designs](docs/38-designs.md)).
- [x] ~~What carries a winged SSM over the ground to a building~~ — raised and closed 2026-10-01: nothing
  carries it. The engine read two rules short and fired from too close.
  - The raider in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw, 13:49.5–13:54.2) stands
    345 to 292 m off C03 M02's Small Bunker, and its winged SSM lands on the bunker.
  - **An attack never nears a building** (*read*). The attack tick asks for the nearest contact only
    while the flag at `+0x64` is set (`Behavior.dll:0x100272c9`), and a building target's move clears
    it (`0x1002777d`), so the fire control holds the building from the first pick on. The engine let
    the attacker near it until within 200 of its point, where the radar, which never lists a building,
    gave it nothing to fire on.
  - **A round of more than 10,000 is held for a building**
    ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read), read long since and not in the engine),
    so the raider stopped spending its missiles on the hero it passed.
  - With both, the gate opens at 500 m, the 7 s lock runs out short of 400, and the missile lands with
    the raider 289 m off, as the recording has it. The flight itself, straight at the node-sphere
    centre, needed nothing.
  - The remainder, whether a blast spares the object that fired it, stays open
    ([31-packages](docs/31-packages.md), [29-weapons](docs/29-weapons.md)).
- [x] ~~Whether a blast spares the object that fired it~~ — closed 2026-10-01, **read**.
  - A hit carries its firer's object id at `+0x18`: the exploding object's property `0x7f`, or the
    object's own id when that is 0 (`Control.dll:0x10011766`–`0x1001177b`); the gun sets the property
    on the round it has just made (`0x1002a398`–`0x1002a3ed`).
  - On the target, `ILifeSystem` slot 8 (`0x1000ebc0`) runs a blast in this order: message `0x19`
    with the firer; a building's door; the shield step; nothing left; invulnerable; **the target's
    object id against the hit's `+0x18`, end if equal** (`0x1000ed4e`–`0x1000ed59`); the nodes. A
    direct hit on a node makes the same compare (`0x1000ee0c`).
  - So it is **id against id, with no clan**: friendly fire is on. Every node of the firer is spared,
    its shield still pays, and it is told of the hit. A dying object's own explosion names the object
    itself. **A hit whose firer no longer answers its id is worth 0** (`0x10011783`–`0x100117b8`), so
    a round in the air when its firer is deleted is a dud.
  - *Measured*: 35 of the 66 readable rounds are blasts, 2 to 60 m; no minimum range exists in the
    data; outside the rounds 1 node of 1,828 explodes as a blast, on a turret no shipped design
    carries.
  - The engine's blast reached its firer as it did any object: on C03 M02 the raider's winged SSM
    bursting 25 m off killed it. It now leaves 7,643 of 7,643 points, and the same round fired by the
    bunker onto the same spot leaves 0 ([26-damage](docs/26-damage.md)).
- [x] ~~What killed the hero in C02 M04's valley Light Tower~~ — **narrowed** 2026-10-01: a blast is
  stopped by nothing but distance. The hit queue (`Control.dll:0x10012ce0`) puts one sphere round the
  tick's blasts and asks `CWorld` slot 3 (`Terrain.dll:0x10025f40`) with class mask `0x61c`; the
  collector walks the object tree and takes an object on its class bit and its sphere alone, and
  asks every object, taken or not, for its children near the sphere. **No line or occlusion test
  exists**: none of the queue walk, slot 8, the shield step or the falloff calls the world's segment
  query. The control is the same enumeration over all of `Control.dll`, which finds slot 7 once, at
  the gun's sight ray. So a hero in a pod room is reached through the building's own children. The
  tower's own death is ruled out as the killer, every node of a building naming a kind-1 explosion.
  Which gun's blast it was stays queued ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [x] ~~What the AI's clear line is~~ — raised and closed 2026-10-01, **read**, and **measured** on
  C03 M02. Raised when a read fix to the collision's sphere moved the raider's first winged SSM from
  363 m off the Small Bunker to 106 m, where the recording has 345 to 292: the engine's line, each
  gun's muzzle to the middle of the target's box, ran under the plateau the bunker is sunk in.
  - **`Behavior.dll:0x10025c60` is not a line query** but a sweep of two spheres, the last of three
    steps the fight module runs once a pass for the whole unit (`0x10024464`–`0x10024989`); every gun
    then reads the one flag (`0x10024f69`).
  - **The two ends.** The line starts at the own sphere of the node the unit's *first turret* sits on,
    0.7 of its radius out (`0x10059968`), and ends at the own sphere of **the part of the target the
    module aims at**, the whole of that radius short. Both are interface `0x20` slot 3 asked for one
    node's level-0 slot sphere.
  - **The query** is `IWorld` slot 12 (`Terrain.dll:0x10025540`), the segment walk with a list of
    ids left out, the unit's own and the target's; its record takes the landscape, buildings and
    `STAT` scenery and no unit, and excludes no face class. With nothing met, every unit of the
    firer's own owner is swept past as a sphere of 0.5.
  - **The part** (`0x10025830`) is the heaviest live device by class times (2 − its node's share of
    life): deflector 30, turret 20, gun 15, engine or radar 14, power store 10, fight shield 7,
    repair 3. A whole target is aimed at by its deflector on 435 of the 458 assemblies. The turret's
    trace, its guns' gates and its rounds' seekers all ask that node's sphere.
  - **No round flag and no target class is asked**: a guided or lobbed round waits on the line like
    any other.
  - *Measured* on the raider's own approach, each half second: the line to the bunker's origin or box
    centre first clears at 106 m, to its node-sphere centre at 390 m, and **the read's, turret sphere
    to the roof's deflector, at 423 m**. The recording's launch works out to 365–390 m.
  - **docs/29 corrected on the way**: the gate and the seeker always ask one node's sphere, never the
    object's; a gun's timer re-arms when it is asked, before the line is looked at; free fire
    applies only on a clear line; the height in the distance score is origin over origin.
  - The engine now launches from 414 m and one missile lands 1.2 m from the deflector with the raider
    314 m off; no install test's outcome changed, 236 passing before and after
    ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read), [30-turrets](docs/30-turrets.md)).
- [x] ~~How the camera applies the colour it is handed in mode 2~~ — closed 2026-10-01 but for one
  figure, **read**, **measured** and **seen**. Raised by two frames of "Let's Play - Parkan: Iron
  Strategy, Part 6.5" (8:13.0, 8:15.5) in which a building's placement ghost is one flat colour, red
  (253, 23, 42) then green (129, 253, 42): the ghost's colour over (129, 23, 42), C03 M02's scene
  colour at that hour.
  - **Mode 2 makes the camera's colour every batch's self-light and takes its texture away.**
    `CShade`'s mesh draw (`Terrain.dll:0x10044ea0`) asks the camera its mode per draw item
    (`0x1004570f`); on 2 it writes the colour over the item's material ambient
    (`0x1004574c`–`0x1004576e`) and sets both textures to none.
  - **The scene colour is a floor, not an addend.** The shade's lighter calls `g_FastProc` `+0x50`
    (`0x1004f225`–`0x1004f23d`) with the vertex's light sum, the material ambient and the scene
    colour, and all four builds add the first two and keep the larger of that and the third, channel
    by channel (`Ngi32.dll:0x100248a0`, `0x1001ffc0`, `0x1001bdd0`, `0x1001d980`: `addps`, `maxps`).
    [11-effects](docs/11-effects.md) and the engine's world path had the three summed.
  - **A panel's view is lit by the shown unit's own two lights and nothing else.** Draw flag `0x200`
    gives the shade's gather flags 1 and 4 (`Terrain.dll:0x100478c0`): the object's own light manager
    alone, and only lights flagged `0x4000000`. A mesh makes two such at set-up
    (`AniMesh.dll:0x100070c9`–`0x1000723b`): (−1, 1, −1) in grey 0.25 and (1, −1, 1) at 0.35 of it.
    **The ghost is flat because its `0x5f0` lacks `0x200`.**
  - *Measured*: an unlit patch of the hero's own figure at 1:52.5 of Part 6 reads (151, 127, 57)
    under a scene colour of (156, 40, 59) — green is the node's 0.5 alone, where an addend would give
    167. Docs/35's old (39, 162, 41) on C00 M01 is (0, 128, 0) over that mission's (40, 40, 40).
  - The engine drew both lifted toward white with no scene colour; the same patch is now (154, 127,
    58) and the dummy (40, 163, 40) ([35-hud](docs/35-hud.md), [32-builder](docs/32-builder.md)).
    Queued: what lights a unit of more than one part, which the recordings show about twice as
    bright as one pair gives.
- [x] ~~Which bound the unit record's `+0x98` is: where the right button's ray starts ([M6]), an
  eighth of how far an HQ's command camera rides behind it ([M13]) and the outer camera's r
  ([M14]) — three stand-ins on one float, taking it as 0, the chassis sphere's radius and the
  half-diagonal of the chassis's box.~~ — closed 2026-10-10: **the radius of the cylinder the
  unit's mesh stands in the box of all its parts.** It is the seventh float interface `0x18`
  slot 12 hands the bind (`iron3d.dll:0x1007e5c8`–`0x1007e5d6`, `AniMesh.dll:0x100146a0`), the
  mesh object's `+0x14c` (the store at `0x10009e47`, re-read by the coordinator). One routine,
  `0x10009510`, works it out from the box it joins at `+0x54` out of every part's stream-2
  header box, a hung part's corners turned by its first own node and set down at its socket
  (`0x10009941`–`0x10009ac0`): the cylinder lies along the box's longest side — z unless x or
  y is strictly longer, x over y on a tie — between the middles of the two end faces, and is
  half an end face's diagonal across. The header's own cylinder is copied for part 0 as the
  mesh is made and does not last: the routine runs again after each hung part (`0x10007261`)
  and at each attach, both before message 1 binds the record.
  - *Measured*: the hero **1.449** (a box of 1.502 × 2.478 × 3.372, along z), Mission 04's HQ
    **6.649** (8.948 × 13.111 × 9.837, along y), the L-2f 8.868. Over the 148 placed unit
    models it is the chassis header's own cylinder on 10. The control for the shape: on all
    435 mesh headers the authored cylinder has this shape about its own box, along the longest
    side on 163 and the shortest on 272.
  - **It corrects this queue's 61 m.** The Mission 04 line had the recording favouring the
    chassis sphere's 8 × 7.653; that was read off the HQ's width in the frame, which does not
    tell 53 from 61. Its height does: settled from 79.33 s to 80.73 s the HQ's top is at y 345
    of 720, where the read's own camera rules put it at 337 for 53.2 m, 295 for 61.2 and 439
    for 38.7. *Seen* by the coordinator: the engine's command view at 80 s beside the
    recording's at 80.5 s, the HQ's width and foot and the rocks behind it in place, its top
    within about ten pixels. The hero's 1.449 lies inside the 1.3 to 1.5 m its recording gave.
  - **The engine was wrong in all three places**, and one figure serves them now; the pick's
    margin, the record's `+0x94`, which stood under *Read since*, went in with it. Four rows
    are gone ([40-command-mode](docs/40-command-mode.md#r-the-unit-records-0x98--read-and-measured),
    [30-turrets](docs/30-turrets.md), [25-sensors](docs/25-sensors.md)).
- [x] ~~What lights a unit of more than one part in a panel's view: a mesh makes two
  directional lights at its set-up, the one-part dummy matches that, and the hero, a chassis
  and a turret, is lit twice as strongly. What makes the second pair was not found.~~ — closed
  2026-10-10: **a second attach, not a second part — and the premise was wrong: the dummy has
  both pairs too.** The mesh makes its eight lights, two of them flagged `0x84000000` and on,
  whenever message 4 arrives with an argument that is not 0 (`AniMesh.dll:0x10006ff1`–
  `0x1000723b`); it keeps no mark of having done so, and the manager's slot 12 hands out a
  fresh record each time (`Terrain.dll:0x100806b0`). The argument is the game clock
  (`World3D.dll:0x10032a38`), and an object is attached with it twice: by `CreateObject`
  (`0x10007e65`–`0x10007e6e`) and again by `AddObjectToGame` (`0x1000809f`–`0x100080a9`, both
  re-read), which both scheme builders call one after the other (`ArealMap.dll:0x1001556a`,
  `0x10015dd0`; `Behavior.dll:0x1001d71a`, `0x1001df80`). So **every placed or built unit and
  building holds two pairs, whatever its parts**, and the gather for a panel's view walks one
  manager, the drawn object's own, once for the whole draw (`Terrain.dll:0x100472e2`–
  `0x1004759b`, `AniMesh.dll:0x10014dd0`).
  - **Why the dummy looked like one pair.** It is a flat board whose aim face (`R_AIM`,
    diffuse green 198) looks along +y, and all three `l_targ.dat` face the hero's start (dot
    0.999, 0.979 and 1.0). Only the counter lights reach that face: 145 under one pair, 162
    under two, and the recording's board is a flat (40, 162, 41) at 143 s. The earlier match
    was the back face (`R_RL_06`, 140) under one main light, 162 as well by coincidence.
  - **The engine was wrong for a unit of one part**, giving it one pair; every shown object
    takes two now, and the stand-in and its row are gone. The sky's kind, which this line also
    asked, is read with it (*Sky and rendering*); the shade's phase `+0x1928` is queued
    ([35-hud](docs/35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).
- [x] ~~Whether the designer's two preview lights are turned twice: the mesh gather turns every
  light's stored direction through its manager's owner's placement, and the designer already
  sets its two lights in space 2 each draw.~~ — closed 2026-10-10: **neither twice nor once —
  the two turns undo each other, and the lights stand still in the view.** The setter takes a
  space-2 vector *into* the owner's frame through `g_FastProc`'s `+0x8c`
  (`Terrain.dll:0x10080550`, `0x1008060f`) and the gather brings it out again through `+0x1c`
  (`0x100802f0`, `0x100803e4`), and the two are each other's transpose: `Ngi32.dll:0x100240a0`
  is rows on the vector and `0x10024260` columns, the same 83 bytes but for six matrix offsets
  exchanged, 4 with `0x10`, 8 with `0x20` and `0x18` with `0x24` (compared byte for byte by
  the coordinator). The view sets the placement and then the two directions at every draw
  (`iron3d.dll:0x1009f060`, `0x1009f0cc`, `0x1009f114`), so each light falls as it was handed:
  (−1, 0, −1)/√2 from behind the model and (1, 0, −1)/√2 from the camera's side. The model's
  top takes 2.48 and whichever wall faces the camera 0.56 at every turn, where lights turning
  with the model would give that wall 1.41 or 0. *Seen*: through one whole turn of the
  project's model in *The Constructor*'s recording (113.0–121.4 s, twelve frames) the median
  of its blue paint stays 188–208 and of its yellow 217–239. **The engine was wrong**, turning
  the two through the model's matrix as [37-designer](docs/37-designer.md) had it; the
  designer's, the factory screen's and the research box's previews all take them as handed
  now. Not read: the 3DNow! and SSE builds of `+0x1c`
  ([37-designer](docs/37-designer.md#the-previews--read-and-seen)).

- [x] ~~[M5] How the HUD draws the aim point, the guns and the player's target; and what plays `TARGET_READY` and `TARGET_ZOOM`.~~ — closed 2026-10-31: **already in the engine.** The reticle, the weapons list and the target panel are `cockpit/radar.rs::reticle` and its neighbours from `0b35ccd` ([35-hud](docs/35-hud.md#the-reticle--read), [25-sensors](docs/25-sensors.md#not-established)), and the guided lock's corners play both sounds from `2caf7ce` ([35-hud](docs/35-hud.md#the-guided-lock--read)). The line had stood stale since 2026-09-15. What the reticle's dot is placed by is queued alone.
- [x] ~~The fire line's remainders: whether a building's mesh agent answers the building's id; whether the landscape's slot-4 record `+0x3c` is the file's face dword; the 25 to 50 m between the engine's 414 m launch on C03 M02 and the recording's 365–390; and the turret's property `0xf00`.~~ — closed 2026-10-31, what is left queued, **and the 25 to 50 m were never there.** `CBuilding` slot 9 is its agent's through `+0x30` (`Terrain.dll:0x100573f0`), so leaving the target's id out leaves its faces out, and the engine was right. Slot 4's record is `this + 0x18` (`0x1001b0f5`) and the face's first dword goes to `this + 0x54` (`0x1001a531`), so `+0x3c` is that dword, *inferred* until now, and the 20 m exception never fires on ground, 0 of 275882 faces carrying `0x80` against 6102 with `0x2000`. Property `0xf00` is 1 less the greater channel gap, doubled for a wrapping yaw, × 1.1, held to 1 (`Control.dll:0x10028bb0`), so θ is 0 within 16.4° of yaw and 4.1° of a 90° pitch and any report but 0 and 1 is π, which the engine now takes. **The raid:** the target panel of Part 6 reads the raider's range second by second, 457 m at 820 s to 292 at 833; one orange light leaves it at 824.5 s and two from 824.6, about **405 m** off, and they strike at 834.2 s about 290 m off, which is 42 m/s. The 365–390 was derived with both speeds wrong, the raider's being 12.7 m/s and not 11.3. And the merged tree showed **the engine let a round keep its shooter's velocity**, where the integrator holds each axis of a body's frame to its top speed in free flight too (`Control.dll:0x100158c4`–`0x100158f2`, `0x10016810`), 65 of the 66 rounds having a top of 0 across and up: a winged SSM left at 57 m/s skewed by the raider's swing, and over 24 draws 16 lost at least one missile to the rise. Now the test's draw leaves 414 m off and lands with the raider 286 m off, none short. **That hold was a misread, corrected 2026-12-05**: every round's state carries `0x40000`, which `0x100158c4` tests before the free-flight test read here, so no round is held, a missile leaves at its shooter's velocity and thrusts along its axis, and the raid's first pair is lost to the rise again on 15 of 24 draws (the guided round's entry below). One raid has been watched ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read), [29-weapons](docs/29-weapons.md#the-rounds-start)).
- [x] ~~[M13] Whether the AI's aiming reaches the turret lock's lead, and what spin a unit let go keeps until the Wizard writes one.~~ — closed 2026-10-31, read and seen. **It does not**: a trace stores its point in `+0x9c` itself (`Control.dll:0x1002874d`, `0x10028933`), past interface `0x202` slot 14 (`0x1002eb70`), and none of `Behavior.dll`'s 55 calls at `+0x38`, `ai.dll`'s 6 or `Wizard.dll`'s 0 hands over an index and a triple, the same reading of `World3D.dll`'s 21 finding the two it should. **What moves the lead at a take is new**: the manual controller's permission method, told bit 1 for a turret, sends (0.5, 0.5, 0) through that setter (`World3D.dll:0x1000ee5e`–`0x1000ee8e`) at every take at level 0 or 1, as a mission opens, on leaving a bot, and at a tower's pod. So **the hero opens with its sight 24.4° up**, seen at 74 s of Outflanking Maneuver and 84 s of The Field Base with the horizon about 90% down the frame, and a hung flyer 35° under the level, seen at 249.4 s of The Constructor; this corrects docs/29's *nothing on the player's side changes*. A unit let go keeps its last step's spin for one takt: message 7 with 0 writes no spin (`0x10031a58`) and starts the Wizard (`0x10003c4a`), whose hold writes 0. The engine was wrong on the lead and on a turret's pitch at every take, `Rig::hand_over` now; the let-go zero was right ([30-turrets](docs/30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
- [x] ~~[M9] What the camera view's interface 6, property 0, holds, which places the reticle's
  dot.~~ — closed 2026-11-10, read and seen, **and the engine was wrong.** The view is the camera
  object the class-4 component makes as World3D kind 5, its parent the unit and no node
  (`Control.dll:0x10023910`); property 0 is `CGameObject::GetPlacement`'s placement in the parent,
  `+0x1c` with no parent node (`Terrain.dll:0x1008aeae`), which the component writes every tick
  (`Control.dll:0x10023879`, `0x10023896`). So `[+0]` and `[+0x10]` are the camera's look in the
  unit's own frame, and the dot stands at (320 − 24·`[+0]`, 240 − 24·`[+0x10]`)
  (`iron3d.dll:0x10042f27`, `0x10042f54`, `0x10043065`; 24.0 at `0x100e5e88`, re-read by the
  coordinator) — [35-hud](docs/35-hud.md) had `a` and `b` swapped. Looking down the unit's own axis
  the dot stands 24 above the middle, and it goes round as the hull turns under the turret. *Seen*
  in Part 1, a frame every 5 s from 400 to 1240 s: of 168 frames, 132 show the dot, every one 23.0
  to 25.1 game pixels from the middle — 82 straight above, 37 up-left and 6 up-right at 45°, 3 at
  90° and 4 on their way round — and none in the middle; the coordinator's own frame at 700 s has it
  about (−14, −19). The engine kept it in the middle and now places it by `Robot::look_in_frame`.
  Which strafe key sends it which way is queued ([35-hud](docs/35-hud.md#the-reticle--read)).
- [x] ~~What the design state's `+0x370` is — the string all three readers of a design's `Type` test
  before anything else, answering `0x20000000`, an animal, when it begins with lower-case `a`.~~ —
  **stale**, answered in [38-designs](docs/38-designs.md#not-established) since `55aa79d`
  (2026-09-21) and never ticked here: it is the destination panel's Chassis tab string (`+0x36c`,
  its text at `+0x370`), which holds the designer's kind string; the factory lays the designer out
  with `"r"`, so the test finds `a` in the animal designer alone, which nothing opens.
  [30-turrets](docs/30-turrets.md) is corrected there.
- [x] ~~Where the unit constructor's page item names (`+0xc4`) come from.~~ — **stale**, answered in
  [38-designs](docs/38-designs.md#fitting--read-and-measured) since `a11a504` (2026-09-14), while
  [28-chassis](docs/28-chassis.md#not-established)'s own list still asked it. Re-read by the
  coordinator and struck there (`a32487d`): choosing a chassis makes each row with the row
  constructor (`iron3d.dll:0x10046610`) and assigns into its `+0xc4` a node's label for the turret
  page (`0x10051e8a`) and, past the `i_brn_` slots, a controller slot's label for the armour and
  internal pages (`0x10052066`).
- [x] ~~The blast's remainders: whether a round in the air hangs in the landscape's object grid,
  whose class the blast's mask `0x61c` carries; what a unit's behaviour does when message `0x19`
  names itself; and a non-round node's blast — node 1 of `o_tur_la_06`, `explode_rbr_bomb`, 20,000
  in 43.4 m.~~ — closed 2026-11-10, read and measured, **and the engine was wrong on two of the
  three.** **A flying round hangs in the grid**: the gun creates it through `CreateObject` 9 with
  the world root for its parent (`Control.dll:0x1002a368`–`0x1002a387`, attached at
  `World3D.dll:0x10007d56`), each matrix set tells the parent events 0 and 1
  (`AniMesh.dll:0x1000209e`, `0x10002427`), and the landscape's handler files every child but
  classes 6 and 7 in the cells its sphere covers (`Terrain.dll:0x1001f150`, event 1 at
  `0x1001f57d`); the control is the units a scheme makes, given the same root
  (`ArealMap.dll:0x100154e1`). So a blast takes the rounds in its reach, and one whose life it ends
  goes off; the engine now does, when it goes off a stand-in queued. **Message `0x19` naming the
  unit itself** restarts the interrupt pause and is refused as a target (`Behavior.dll:0x100064b0`,
  `0x10017aa0`–`0x10017ab0`), adds 0.004 to the decrease toward its own clan, which the clan takt
  never applies (`ai.dll:0x10001fe0`), and calls for help (`0x10006592`); the engine already
  restarted the pause and took no attack, now pinned, and the call for help stays the M14 stand-in.
  **A node's own blast is a round's hit** (`0x100113e0`–`0x100117c0`): centred on the node's sphere,
  its radius the `.exp`'s times that sphere's, worth ratio × damage plus the life lost since the
  last stage check (`0x10011794`), the object its own firer and its other nodes taking it through
  the falloff alone. Of the 1,828 nodes in the 427 non-round tables **1** names a blast and none a
  kind 2 or 4, and **0 of the 458** designs carries the turret; the engine played the effect alone
  and now deals the hit ([26-damage](docs/26-damage.md#what-a-blast-reaches--read),
  [26-damage](docs/26-damage.md#whose-hit-it-is-and-whom-it-spares--read-and-measured)).
- [x] ~~[M6] Whether a guided round's velocity turns with it~~ — closed 2026-12-05, read, the engine
  right on the question — and the read put two things right beside it, one of them **a premise of
  the fifteenth round**. The velocity is kept in the round's own frame at `+0x1c8` (`SetWorldSpeed`,
  `Control.dll:0x100045b0` → `0x100144d0`, through the frame's transpose); each step (`0x10005370`)
  keeps the starting frame (`0x100145b0`), turns the velocity into the world by it (`0x10014610`),
  turns the frame by the seeker's spin (`IControl` slot 4 at `0x1000cea8`, written at `0x10004440`;
  `0x10014e43`) and moves by the velocity from before the turn (`0x10015920`). **No round is held to
  its top speed**: all 70 states of the 66 round controllers carry `0x40000`, and the clamp at
  `0x100158c4` tests that bit before anything else, as the one at `0x1001461e` does; the fifteenth
  round read only the free-flight and mirror test after it. And **14 rounds thrust** — the seven
  `bm_*` missiles, `fm_h_01` and six rockets — their load group setting the command (0, 1, 0) by
  action 12 (`0x100034ac`): they leave at their shooter's velocity alone (`0x1002a44f`–`0x1002a4eb`)
  and gain 10 to 150 m/s² along their axis, kind 9 skipping the recompute (`0x1000fca6`), and nothing
  across it but the bleed. Part 6's winged SSM took 9.7 s from 405 m; the read takes 10.2 and the
  clamp took 9.0. *Coordinator re-read*: the bytes at `0x100158c4`, the jump past the call at
  `0x100158f2`, and `shr eax, 0x12` at `0x100053f4`
  ([29-weapons](docs/29-weapons.md#the-rounds-start),
  [29-weapons](docs/29-weapons.md#guided-rounds-differ-in-how-hard-they-steer--read-and-measured)).
- [x] ~~Why the target dummies are not on the recording's radar~~ — closed 2026-12-05, and **the
  premise was wrong: they are on it.** At 128 s the hero stood more than 613 m from every dummy, past
  its 300 m radar, and the target panel was empty too; in "Line of Fire" (`9wNogdbFvec`) the first
  dummy shows at 136.1 s, 286 m off, a magenta square at the disc's rim, the panel naming it *SSW-1
  Warrior*. The engine weighed the dummies 1,000,000 kg as a stand-in; it weighs them as their
  chassis, 8,024.7 and 74,538.4 kg, and the hero's radar finds an `l_targ` to 299.6 m
  ([35-hud](docs/35-hud.md), [25-sensors](docs/25-sensors.md#who-the-rule-hides--measured)).
- [x] ~~[M19] A round a blast takes in flight: when it goes off, which block entry its end runs, the
  sphere its node takes the blast by, and the four rounds with more nodes~~ — closed 2026-12-05,
  read, what is left queued, and **this queue's "after the life update that finds its node 0
  destroyed" was wrong**: it goes off at once, inside the blast's own queue walk, slot 8 walking from
  node 0 (`Control.dll:0x1000edba`–`0x1000edce`), and its hit is made at the round's next walk
  (`0x1000cf70`). **No block entry runs**: message `0x15` with 7 takes the round out of its collision
  manager (`0x1001f567` → `0x1001fea0` → slot 6, `0x1001c410`, the array the collision pass walks at
  `0x1001c057`), so neither entry 2 nor 3 can, and it flies on hidden until its range ends, entry 4
  dealing nothing, or its `+92` ms are up. A blast takes node 0's own slot sphere, the header's on
  all 63 one-node rounds of the 67. `ba_b_04` and `ba_b_05` carry eight nodes, a 10-point root, a
  body of 690 or 890 and six 10-point parts, and `bm_b_04` and `bm_m_04` four, node 0 and three
  5,000-point wings, all under node 0, so a winged missile deals four blasts, 4 × (20,000 + 5,000).
  The engine went off a step late, ended the round as a hit, centred the blast on its place and gave
  the four one life; it does as read now ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [x] ~~The class of `iron3d.dll`'s sixth `AddNewObjectToGame` call (`0x100a2322`)~~, out of the view
  lights' line — closed 2026-12-05, not sent to an agent: **the landscape, class 1.** The motion
  branch's load order named it and the coordinator read it: the call pushes 1 for its second
  argument at `0x100a220f`, where the sky's pushes 7 (`0x100a24b2`) and the scenery's `0xa`
  (`0x100a4331`) ([35-hud](docs/35-hud.md)).
- [x] ~~Which way the reticle's dot swings for each strafe key~~ — closed 2026-12-18, *derived*, every
  link of it read: **A sends the dot left of the middle and D right, W with A up-left and W with D
  up-right, and backing mirrors it, S with A up-right.** The dot stands where the camera looks in its
  own unit (320 − 24a), so its side hangs on no screen convention. A hands the turn +f·π/2 and D
  −f·π/2 (`World3D.dll:0x10020b60`, `0x10020b58`); the control takt hands the turret −(that angle) ÷
  its span (`Control.dll:0x10005ab8`, `0x10028990`); the yaw channel adds it before it inverts
  (`0x10021bd0`); and the frame fraction 0.75 faces the unit's +x on all 55 robot turrets
  (*measured*). Part 1's 37 frames up-left against 6 up-right cannot tell W+A from S+D, the
  recording showing no keys. The engine had it right, and its install test pins W+A at −45°
  ([35-hud](docs/35-hud.md#the-reticle--read)).
- [x] ~~What the view lights' line left: what the phase at the shade's `+0x1928` sets on the device,
  and the 3DNow! and SSE builds of `g_FastProc`'s `+0x1c`~~ — closed 2026-12-18, both **read**. The
  phase is 2 where `IsPhaseSupported(2)` answers yes (`Terrain.dll:0x1004115b`), else `+0x1924`'s 1.
  Phase 2 is `Ngi32.dll`'s records 2 and 3 (`0x10034cb0`, one stage; `0x10034b30`, two), which
  multiply the texture by the vertex colour in colour and in alpha; phase 1 (`0x100348d0`) keeps the
  texture's alpha alone; all three turn the alpha test on, `GREATEREQUAL`. In mode 2 the vertex
  alpha is the ambient's, set to 1, so the panel figure is opaque either way, as the engine draws
  it. `+0x1c` has three builds, filled behind `cpuid`'s flags by `0x10002f90`: the plain x87 one
  (`0x100240a0`), a 3DNow! one on `AuthenticAMD` alone (`0x1001b870`), and a second x87 one
  (`0x1001f790`) under a highest-standard-leaf flag, which wins on a part with both. **There is no
  SSE build.** All three compute M·v over the rows, the 3DNow! one adding a zero lane, and `+0x8c`'s
  matching build (`0x1001f910`) is Mᵀ like the others, so the view lights stand still on any
  processor. The engine had both right ([35-hud](docs/35-hud.md#not-established-2),
  [37-designer](docs/37-designer.md#not-established)).
- [x] ~~Which objects answer world class 2, the one class the outer camera's line drops~~ — **already
  closed 2026-09-28**, with the construction sphere's remainder
  ([below](#mission-03-the-field-base)), and the queue line was left standing for three months: an
  agent's slot 11 answers its `+0x6d8` (`AniMesh.dll:0x10002fd0`), which its load sets to 2 from a
  `WPNS` tag (`0x100031b2`), and none of the 864 placed objects is a `WPNS` agent, the five `WPNS`
  records naming `weapon.rlb` members that are not there; the control is the same byte search
  finding the `BULL` record `bld_l_01`
  ([30-turrets](docs/30-turrets.md#what-the-outer-cameras-line-meets--read)). The twenty-fourth
  round's sweep of slot 11 over the install's 484 tables of twelve code pointers or more does not
  tell a world object's interface from any other's, and added nothing.
- [x] ~~[M8] The fire line's angle routine `Control.dll:0x10026e20`, which a nudge stood in for, and
  where the takt stores each report code~~ — closed 2026-12-18, both **read**; the raider's swing
  stays queued. The routine cuts each of two points less an origin square to an axis, normalises
  them, and answers the acos of their dot, held to ±1, negative where their cross runs against the
  axis. The yaw's takt (`0x10027531`–`0x100275e8`) hands it `TurretCenter`'s position and direction
  as the origin and the axis, and `TurretDirect` and the traced point as the two points, and asks
  the channel its first value + the angle ÷ its span; the pitch (`0x10027826`–`0x10027933`) is the
  point's rise over the plane through `TurretCenter` square to its direction, + its first value.
  **So a trace aims from the turret's rest, not from where it looks**: on 57 of the 58 turrets both
  points sit on node 0, which no channel plays. The fire routine (`0x10029ca0`) stores the report as
  it decides, and it holds while the gun sleeps: 3 as a stroke goes on (`0x10029fa6`), 4 once the
  shot is done (`0x1002a08b`), 5 for no life or no rounds (`0x10029f8d`), 6 short of charge
  (`0x10029d0a`), 7 not ready (`0x10029d27`), the gate's 2, 7, 8 and 1, and 0 with no state word
  (`0x10029f7e`); outside it, slot 3 stores 3 for a new state word (`0x1002a143`) and 2 on the
  `0x1000` reset (`0x1002a112`). Over the raider's 24 draws the read trace gives the nudge's outcomes
  exactly, 7 first pairs landing and 17 losing one to the rise, the sight within 0.09° of its point
  on C03 M02's eight turrets; on the merged tree, the missions branch's change moving the raider's
  stream with it, 8 land, the raider 270 to 289 m off on 7, and 16 lose one, re-measured by the
  damage branch. The engine's nudge and its report worked out from the gun's state are
  replaced by the read; an animal, whose two yaw points were taken to stand in one place, kept the
  nudge (*corrected 2026-12-18*: only the two spiders' do, and all five animals are traced since)
  ([29-weapons](docs/29-weapons.md#where-the-takt-stores-the-report--read),
  [30-turrets](docs/30-turrets.md#aiming-and-the-camera--read-and-measured)). It also corrected
  docs/35: a locked gun's share reaches 1, not just short of it.
- [x] ~~Whether a building's damage reads as the player remembers it~~ — **partly answered**
  2026-12-18, *measured* on Part 4: the valley Light Tower's target panel, read every 2 s from 1236
  to 1312 s, draws its turret until 1294 s and none from 1296 s to the hero's death 17 s later, its
  teal arc full by eye throughout. A repair switched on gives a destroyed node life, and so draws it
  again, within a second; the tower was not repairing, as the read has it for a loss under 10% (the
  "about 5%" here was `mtow02`'s hull alone, its radar dish left out: *corrected 2026-12-18*, the
  plateau tower loses 7.2% and the valley tower 8.3%).
  The panel's inner red ring tracks distance, not life: green at 330 m, red segment by segment from
  184 to 51 m. The engine already did this. The 5% was `mtow02`'s and this is `mtow01` (weighed
  2026-12-18, below), and no
  recording was searched for a burnt-out generator's teleport; both stay queued
  ([26-damage](docs/26-damage.md#not-established)).
- [x] ~~Which gun killed the hero in C02 M04's valley Light Tower~~ — **narrowed again** 2026-12-18:
  **no unit's round bursting outside the tower reaches the pod room.** Every gun on the mission's 12
  armed designs, of the 14 placed, has a blast of 3.5 m or less, `br_m_01`'s 3.5 m of 680 the
  largest and `bb_m_02`'s and `bf_m_01`'s 2.5 m, and the autocannons and lasers hit directly. At 30
  frames a second the hero's figure stays whole on its panel to the last frame, a white flash covers
  the floor in front of it at 1313.3 s, and the mission fails at 1313.5 s: one hit, from a round
  that burst or struck inside. Which round is not established, and the towers' own guns were not
  weighed ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [x] ~~[M19] A blast that ends one of a multi-node round's other nodes while its node 0 stands~~ —
  closed 2026-12-18, **read**: **it knocks that node off, and the node then never goes off.** Slot 8
  takes each node by its own sphere, node 0 first, passing over a node whose parent is destroyed.
  The four multi-node rounds' 24 nodes all have density 1.0 and level-0 volumes summing to at most
  0.81, so the push is the damage × 0.08 and always clears the 1e-5 under which nothing is knocked
  off. A round's tick (`0x1000cbb0`) never calls the flight's update, so the node is carried with its
  subtree (`0x100111bd`), its stage is skipped (`0x10011306`) and node 0's later walk leaves it alone
  (`0x100111ae`): it never plays its `.exp` nor deals its blast. Node 0 going first, a blast that
  kills it passes over a winged missile's wings, which still go off, and over `ba_b_04`'s body, but
  not the body's six parts. The engine took a blast on node 0 alone; a round keeps each node's damage
  and a knocked mask now. Whether the knocked node stays drawn is *derived* and queued
  ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [x] ~~[M13] A repair system the wreck's burn switched off, once its object recovers~~ — closed
  2026-12-18, **read**, and *measured*: **it stays off past the recovery until a task starts and the
  next repair decision asks for it.** The device manager's latch `+0xaf` (the behaviour's `+0x47f`)
  has two writers, the constructor's 0 (`Behavior.dll:0x100037c8`) and the sender itself
  (`0x10019a9b`), and nothing writes a word over `+0x47c`–`+0x47f`. The sender's three callers are
  the repair decision's on and off (`0x10017cfc`, `0x10017d3e`) and `MTaskStack::StartTask`, which
  sends off at every task's start (`0x10034976`). Nothing else reaches the device: entry 7 is action
  19 on all 42 of its records in the 32 controllers that set it, and entry 6 action 18 on 42
  (*measured*), and a dock's gain is property `0x31` on the life system. The engine let the repair
  run on its latch again; a robot keeps its repair systems' own state apart from the latch now,
  cleared by the burn ([13-control](docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured),
  [26-damage](docs/26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  *Coordinator re-read*: the two writers and the call at `0x10034976`.
- [x] ~~[M8] How a knocked-off part flies~~ — closed 2026-12-18, **read**: **it leaves at the hit's
  damage × 0.08 over its mass, turns about its box's middle, and comes down on the first ground its
  sphere meets, or at 3 s.** The knock-off (`Control.dll:0x100102a0`) is offered the node a direct
  hit struck, or every destroyed node of each object a blast reaches and of the object that went
  off; a node the burn or the ground's damage kills is never offered. With M the summed `+0x20` mass
  of the node and the nodes standing under it, D the hit's damage and h its centre, the push is D ×
  0.08 ÷ max(M, 1) m/ms (`0x10010760`, `0x10010405`); the velocity is that push, held to 0.03 m/ms,
  along the way from h to the middle of their box; the turn is the push along the hit's axis crossed
  with that way, held to 0.01 rad/ms, and none under 1e-4. Under a push of 1e-5, a hit under 1/8,000
  of the mass, nothing is knocked off. Of the 54 kind-2 `.exp`, 25 take the round's flight for the
  axis and 29 the struck face's (*measured*). The update (`0x10013180`), called from the controller
  tick alone (`0x1000c833`), turns the part, lowers its velocity's z by g × dt × 1e-6 and moves it,
  and ends the flight at 3 s or when `IWorld` slot 8, asked along z both ways from the node's sphere
  centre, finds a face above the sphere's bottom (`0x100134c1`); a dead object is deleted only once
  its last part in the air has landed, and its `+92` after (`0x100135bb`). The engine dropped a part
  at 2 m/s turning at 3 rad/s; it flies as read now, Mission 01's 840 kg side panel leaving at 14
  m/s under a 150-point bullet and landing 1.32 s later. That the box's corners are taken in binary
  order is *inferred* ([26-damage](docs/26-damage.md#how-a-knocked-off-part-flies--read)).
- [x] ~~[M14] How a turret component on a chassis's own controller poses its nodes against the
  chassis's frames~~ — closed 2026-12-18, **read**; how an animal's gun aims stays queued. The part
  load gives every channel not flagged 4, of any controller, its node's own segment
  (`Control.dll:0x1000903c` → `0x10009950`). Six of the 63 `BTLU` records carry a turret on their
  own controller, the five animals and `r_l_06`, which no unit uses; on all five animals the yaw
  channel is flagged 4 with frames −1 and poses nothing, the pitch channel tilts a `GP` node with no
  geometry, and on the spiders the bite channels play the fangs on frames 46–48. The engine played
  the states on every node and posed the gun points through a turret part's chain at rest; it poses
  the rig's own segments now, and a test that fails without it pins the spiders' bite. The
  tushkan's and the spiders' gun points move, and the bird's and the medusa's do not, their `GP`
  hanging straight off node 0 ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).
- [x] ~~[M14] The point of the target the guided lock projects, the target list's `+4`~~ — closed
  2026-12-18, **read**: **the target's origin**, its world matrix's translation. The lock projects
  the record's `+4`, `+8` and `+0xc` (`iron3d.dll:0x1009ce47`–`0x1009ce77`), which a unit's record
  copies from `IGameObject` slot 8, kind 2, as it binds (`0x10074e08`–`0x10074e5a`) and on every
  takt (`0x10075742`–`0x1007579a`), and a building's once at its setup (`0x10032e58`–`0x10032e82`).
  The engine took the sphere's centre, 2.19 m above Mission 01's dummy's origin; it takes the origin
  now, pinned in the lock's install test ([35-hud](docs/35-hud.md#the-guided-lock--read)).
  *Coordinator re-read*: the three loads at `0x1009ce4c`–`0x1009ce55`.
- [x] ~~[M19] Whether a round's node a blast knocked off stays drawn on the round once its node 0 has
  gone off~~ — closed 2026-12-18, read, **the engine wrong and fixed: it stays, and rides on with the
  round.** The mesh draw skips a node on its own flag 1 alone, in both its loops
  (`AniMesh.dll:0x10014e57`, `0x100150a2`), and asks no parent; flag 4 only keeps a node's pose from
  being read again from its frames (`0x1000a2a0` clears `+0x110` on every node flagged neither 4 nor
  8), and the pose walk still makes every node's world matrix its parent's times its own whenever the
  object moves (`0x10009153`–`0x1000925a`, the move flagged at `+0x1fd`, `0x100072de`). The engine hid
  a blown round whole; the four rounds with more than one node now have a model and a pool for each
  other node, and a blown round draws its knocked-off nodes at rest on its frame. An install test on
  C03 M02's `bm_m_04` holds a wing drawn alone from its own pool, 20 m on with the round in 2 s.
  *Coordinator re-read*: both loops' test of the node's byte `+0x14` for 1
  ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [x] ~~[M14] How an animal's gun aims~~ — closed 2026-12-18, read, **the engine wrong and fixed**; what
  turns the animal's body is queued. In `CIS_POINTTRACE` the takt fetches the yaw channel's two points
  and no other (`Control.dll:0x10027545`, `0x1002755a`), and the pitch's angle takes `TurretCenter`
  and the traced point and nothing of the pitch channel but its first value and span
  (`0x10027826`–`0x10027933`), so a pitch channel with no point is asked as any other. **The premise
  was half wrong**: `TurretDirect` stands 0.28, 2.76 and 0.79 m from `TurretCenter` on the tushkan,
  the bird and the medusa, and only the two spiders' points coincide. There every build of
  `g_FastProc`'s normalise leaves nothing as it is (`Ngi32.dll:0x100246b0`, `0x1001bd10`,
  `0x1001fdd0`, `0x1001d7b0`, `0x1001d7f0`), so a spider's yaw is asked a quarter turn of its 1-rad
  span whatever the target, on a channel that poses nothing. The engine asked the three nothing and
  nudged the spiders; it traces all five now, the barrel's rise within a median of 0.5°, 1.7° and 2.6°
  of the hero's on the medusa, the bird and the tushkan over 20 s of attack
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).
- [x] ~~Whether a building's damage reads as the player remembers it~~, the valley Light Tower's half
  — closed 2026-12-18, measured, **the engine right**, an earlier figure corrected; whether a
  burnt-out generator shuts its teleport for good is queued alone. Everything on `mtow01`'s turret
  hangs on its socket node: the turret's 3,506, two `e_gun_fc_08` flamers of 8,000 each, and a radar
  dish, `e_gun_fs_14`, a class-8 part filed as a gun, of 8,000. That is 27,506 of the 329,509 the tower
  holds (the hull 290,002, the deflector 12,001), so it keeps 91.7%, over the 90% under which a
  building switches its repair on, as Part 4's 17 s without a turret has it. **The plateau tower's
  "about 5%"** left the dish out and counted the hull alone: `mtow02` loses 23,506 of 325,509 and keeps
  92.8%, neither side of 90% moving. Once on, a repair brings the valley tower's turret back in 44 s,
  its flamers at 144 and 244 s and its dish at 344 s, the engine's 43.8 and 144.0 s; and
  `c02_m04s_valley_tower_keeps_over_90_percent_without_its_turret_and_does_not_repair` pins it.
  *Coordinator re-check*: the sums
  ([26-damage](docs/26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
- [x] ~~[M14] What turns an animal's body to its target while it fights~~ — closed 2026-12-18,
  read, **the engine wrong and fixed**: nothing aims it; its walk alone turns it. An AI unit's hull
  turns only by the Wizard's spin toward its movement curve's heading (`Wizard.dll:0x10003750`,
  `IControl` slot 4), and the Wizard's 21 slots (`0x1000c190`) take no heading or point to look at;
  of the calls at `+0x10` and `+0x48` that may reach an `IControl` in the three modules the AI runs
  in, the Wizard has its one, `ai.dll` none, and `Behavior.dll`'s are ten that are no spin and four
  that drive a network mirror alone (`0x1001fc00`, from `0x1000cad0`). The attack walk
  (`0x10027f80`) takes an animal's target's own place when `rand()`/32767 is under 0.3
  (`0x100281c8`–`0x100281f4`), drawn first, and an animal picks again every 5 to 10 s fighting and 4
  to 8 s nearing (`0x10027091`–`0x100270c0`), other units 8 to 16; the fire control does nothing
  while an animal's walker stands (`0x10024069`). The engine had fired a sightless gun straight at
  the traced point, a stand-in; its rounds leave along the barrel now, and the attack has the straight
  pick and the timers. The 23 armed robots with no sight, of 191 over the 18 campaign missions, are
  all animals; C01 M02's medusa, shot at from 60 m, spits 8 times in 30 s, each within 0.01° of its
  barrel and a median 97° off the hero across the ground (1° to 130°), where the new install test
  failed first at 135° off the barrel. The M14 row goes. One caller was not followed, `iron3d.dll`'s
  game-message callback, and is queued
  ([34-progression](docs/34-progression.md#what-turns-an-animals-body--read-and-measured)).
  *Coordinator re-read*: the `0x20000000` test and the compare with 0.3 at `0x100281c8`–`0x100281f4`.
- [x] ~~Whether a burnt-out generator shuts its teleport for good~~ — closed 2026-12-18, **read at
  every step**, where it was *derived*, and not seen; the engine right. The arc's walk asks each
  generator's owner word through `IGameObject` slot 17, which answers the control system's word as
  it is (`ILifeSystem` slot 11, `Behavior.dll:0x10009290`), and sets the whole word against the
  hero's (`0x10018dce`–`0x10018dd5`), whose low word has just been tested not to be `0xfffe`
  (`0x10018d55`–`0x10018d66`); the power byte is the same walk with the teleport's owner
  (`0x10018c47`–`0x10018c55`). The setter refuses to write over `0xfffe` (`Control.dll:0x1000f1f0`),
  `MBehaviour::Capture` included, and the shell is never deleted, so it stays in queue 3 and the
  teleport stays shut. *The Last Gate* (Part 10), where the enemy sends its monster onto the
  generator, was read a frame every 5 s up to the hero's teleport at 18:20: the generator keeps
  both its flames through the fight beside it (16:40–17:35) and after, so no recording shows one
  burnt out. `mission_04s_teleport_shuts_for_good_once_its_one_generator_has_burnt_out` pins it. A
  remainder is queued: the engine hands a shell's clan to whoever takes its pod, where the game's
  word stays `0xfffe` ([27-ownership](docs/27-ownership.md#teleport-in-0x8000--read)).
  *Coordinator re-read*: the setter's two compares with `0xfffe` at `0x1000f1f0`.
- [x] ~~What a pod does with a shell~~ — closed 2026-12-18, read and measured, **and the engine
  wrong**: it fires, and a taker gets its record and its emblem while its owner word stays `0xfffe`.
  **Overturned 2026-12-20** by the twenty-ninth round: it never opens. The pod's node and the floor
  under it are of 0 hit points, but such nodes copy their parent's life fraction or stage
  (`Control.dll:0x1001130e`–`0x10011344`), and on all 21 pods the chain runs up to a node with hit
  points, which a shell has lost; this entry read the life change's early return and not the copy
  (Turrets, *What a burnt-out shell's turret and running parts do*, below). As it was closed:
  Nothing on the pod's way asks the building's life: `CBuilding`'s slot 13 hands every message 1 to
  its `SendMsg` (`Terrain.dll:0x10057b30`), and the only owner word it asks is the occupant's
  (`0x100574e0`); a building's death writes the word and stops (`Control.dll:0x100110ab`), so the
  time driver and the pod item's update (`0x10020900`) run on, the update stopping only on its node's
  life fraction at 0 (`0x10021820`). The pod's node carries 0 hit points on all 21 buildings with a
  pod, and such a node is never damaged: every change of a node's life goes through `0x10010f30`,
  which returns before the destroyed bit, the fraction and the stage when the clamped life equals the
  old (`0x10010fbf`–`0x10010fca`). 221 of `fortif.rlb`'s 516 nodes carry 0 hit points and none of the
  other archives' 1,399; the pod room's floor, the pod's parent on all 21, is of 0 hit points on 19
  and never hidden on the other two, and all 715 floors under the 916 hall-way vertices stand in a
  shell, where 1,476 of the 12,571 walkable faces lie on nodes a shell loses, *the control*. The
  capture callback compares the taker with the record's `+0x24` (`iron3d.dll:0x100610ad`–`0x100610c2`),
  which nothing sets to `0xfffe`, the module holding that value in its 37 compares alone: the shell's
  old clan only opens it, and another clan takes the record, filed on its SuperAI's list with no owner
  test (`ai.dll:0x10001880`), `Capture` run whole but for the word, which the setter refuses
  (`Control.dll:0x1000f1f0`), *"Building is captured"* said and the taker's emblem shown
  (`iron3d.dll:0x10033072`). The engine handed a shell its taker's clan, owner word and all, so a hero
  at a burnt-out factory's pod made it his again; it now keeps a shell's record clan apart
  (`Play::shell_clans`), and two Mission 02 tests that failed before pin it. Its remainder, what a
  shell's turret and running parts do on their nodes of 0 hit points and the engine's handling of
  such nodes, is queued
  ([27-ownership](docs/27-ownership.md#what-a-pod-does-with-a-shell--read-and-measured),
  [26-damage](docs/26-damage.md#hit-points--read-and-measured)).
- [x] ~~Whether `iron3d.dll`'s game-message callback (`0x1005fa50`) turns an animal's body~~ —
  closed 2026-12-18, **read, negatively, with a control, and the engine right**: it turns no unit.
  The callback, `0x1005fa50`–`0x100608f0`, switches on cases 0 to 14 and calls neither slot 4 nor
  slot 18 of interface `0xa`: its five calls through `+0x48` go to `getNetManager`, three of its calls
  through `+0x10` are a SuperAI's slot 4 (events 2 and 1) and the landscape's `AttachChild`, the 11
  more a slot sweep charged to it lying in `0x100608f0`, the interface pass; and its one `0xa` query
  (`0x100604c4`) sets a parentless unit's matrix through slots 12 and 8, keeping its rotation. The
  same sweep finds the Wizard's spin (`Wizard.dll:0x10003883`), *the control*
  ([34-progression](docs/34-progression.md#what-turns-an-animals-body--read-and-measured)).
- [x] ~~[M8] Why the engine's raider launches its first pair early~~ — closed 2026-12-20, measured,
  **the engine right and the twenty-eighth round's premise corrected**: it does not. Traced tick by
  tick, the engine's chain is the read's: the 7 s lock starts at the round's 500 m gate, 499.6 m off,
  and runs out at 437.6 m; only then does a launcher's score pass, so each launcher's timer of 0.5 to
  2 s is drawn there, and the pair leaves about 0.3 s into the stroke after the first runs out. The
  twenty-eighth round's seven plays stepped the walker's search, not the behaviour's stream, so all
  seven drew the same two waits, 1,435 and 1,579 ms. Over 24 draws of the raider's own stream the lock
  ends 433.0 to 444.0 m off and the first pair leaves 404.5 to 438.8 m off: on 7 after the hull has
  come round, 404.5 to 415.1 m off and 0.7° to 10.6° from its aim, draw 7 at 404.5 m and 10.1° as the
  recording's does, and on 17 earlier, 412.7 to 438.8 m off and 14° to 45° from it. No wait is
  shortened; where the game's lock started is not seen, the recording showing no range before 823 s
  ([29-weapons](docs/29-weapons.md#the-line-every-gun-waits-on--read-and-measured)).
- [x] ~~What a burnt-out shell's turret and running parts do while a node of 0 hit points holds them
  up, and the engine's own nodes of 0 hit points~~ — closed 2026-12-20, read and measured, **the
  engine wrong, and the line's premise and the twenty-eighth round's "a shell's pod fires" both
  overturned**: no node of 0 hit points holds anything up. The game never damages one, a change of
  life that leaves it where it was returning early (`Control.dll:0x10010fbf`–`0x10010fca`); but all
  221 carry the loader's statuses 4 or 8, mesh flag `0x400` giving 4 and `0x1` without `0x80` giving 8
  (`0x1000f9d0`, `0x1000f9e3`), 213 both, 4 the one and 4 the other, and none of the install's other
  1,691 nodes either, *the control*. At every stage a node of status 4 copies its parent's life
  fraction and one of status 8 its stage (`0x1001130e`–`0x10011344`). All 221 have one stage and none
  is never hidden, so one that copies the stage is hidden, handing its children minus their life, as
  soon as its parent leaves its first: of the 217 that copy it, 192 copy a hull of two stages and 4 one
  of three, so a building's interior goes when its hull reaches its damaged block at half its life,
  and the other 21 go only with their hull. A shell keeps its 56 never-hidden nodes; 280 of the 282
  components on the 30 building controllers read a fraction that is 0 there, so every door, pod,
  second computer, rotor, ring, hub and mast stops (`0x10020900`, `0x10021820`); and no turret hangs
  under a node of 0 hit points, 96 of the 97 the assemblies bolt on, the 97th `fr_l_tele`'s, which has
  no record in `objects.rlb`. On all 21 pods the chain of copies runs up to a node with hit points,
  which a shell has lost: **a shell's pod never opens, and no clan takes a shell**. The engine
  destroyed any node a positive hit reached and every child of a destroyed node outright; `Life::lose`
  now does nothing that leaves the life as it was, a child is handed minus its life, `Life::copying`
  takes the two statuses from the mesh flags, a node's condition reads its fraction, and a building's
  running items and its pod ask their node before they step. A unit test and three install tests pin
  it, all failing on the old engine, `mission_02s_shell_never_opens_its_pod` taking the place of the
  twenty-eighth round's two. A door that steps on after its node is gone is a stand-in, and what a
  walker waits for there is queued ([26-damage](docs/26-damage.md#hit-points--read-and-measured),
  [27-ownership](docs/27-ownership.md#what-a-pod-does-with-a-shell--read-and-measured)).
  *Coordinator re-read*: the loader's two tests at `0x1000f9d0` and `0x1000f9e3`, and the copy of the
  parent's `+0x14` and `+0x18` at `0x1001130e`–`0x10011344`.
- [x] ~~Which round killed the hero in C02 M04's valley Light Tower, a rocket or a laser through the
  door~~ — closed 2026-12-20, read, heard and measured, **the engine wrong and four rounds' premise
  overturned**: no round did; the tower did. The hero on the pod is the tower's child, hung at the
  pod room's floor `i08`, node 9 (the placement re-parents a unit to the face's object at its node,
  `Terrain.dll:0x100262ee`, `0x10026314`; `SetParent` keeps the node as its joint,
  `AniMesh.dll:0x10017560`), and whenever a node's stage changes, rising or falling, the stage check
  (`Control.dll:0x10011220`) calls `0x10011af0` (`0x100118ac`), which lists the object's children,
  asks each its joint and kills every one hung at that node through its life system's slot 7, minus
  its whole maximum on node 0 with no shield or armour (`0x1000eb70`); node 0 at 0 writes `0xfffe`, and
  the frame's record update drops the hero. Node 9 copies the hull's stage, and the hull passed half
  its life: Part 4's whole soundtrack, matched against all 167 of `sounds.lib`'s sounds, has
  `Exp_frt.wav` over 0.5 once, at 1313.638 s, 0.987, 0.155 s after the death view, and only a
  building plays it, Part 6's two pod-room deaths giving it 0.17 and 0.18 s after theirs, *the
  control*; the panel's arc falls in single frames from 1295.4 s to about 84 % by 1312 s. The six full
  sectors, the whole figure and the rounds no ray brings within 12.27 m of a vital node all fit. The
  engine let the hero rise onto the tower and live; `Play::kill_hung_on` now kills what hangs at a node
  that steps (`c02_m04s_hero_on_the_valley_towers_pod_is_killed_as_the_hull_passes_half_its_life`).
  16 of the 20 campaign missions have a pod, and every pod but the small generator's goes so at its
  hull's or node's half. Whether the tower repaired after 1295.4 s is queued
  ([26-damage](docs/26-damage.md#hit-points--read-and-measured)). *Coordinator re-read*: the single
  caller at `0x100118ac` and `0x10011af0`'s list, joint and kill. The kill moved
  C04 M02's plan: the monster's bomb takes the player's bunker from whole to its last stage in one
  blow at 141.983 s, and a hero still on its hull dies with it, so the plan walks him off at once;
  left on the pod he is killed and the mission fails, as
  `c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it` now asserts.
- [x] ~~**Whether C02 M04's valley Light Tower repaired after 1295.4 s**~~ — closed 2026-12-23 by the
  read, **the engine right and the panel misread**: it did, and from 1290.8 s. The life arc's visible
  height is not its scale; fitted row by row to its own sprite, 94 rows at 4.525 px, the tower is at 87%
  as its turret goes and 78% by 1312 s, not 91% and 84%, so it was under a building's 90% at once.
  *The control*: the hull's colour gives the same life within 0.3 at each of the seven steps after. A
  building's takt runs the repair decision at every timer (`Behavior.dll:0x100054d4`–`0x100054e4`), the
  clan is the Enemy's, the battery full and the repair unit on the living hull, and a building is refused
  every task that would switch it off (`0x10017a48`). It mends 80 a second times the hull's own share
  (`Control.dll:0x10021d20`), 1,300 hit points in 22.7 s: one row of the arc at most, and 0.0023 of the
  hull between two hits, where the tower's roof, which no hit touches, drifts by up to 0.009. So the
  recording can show neither the repair nor its absence, and no other building was found to set beside it
  (`c02_m04s_valley_tower_repairs_its_hull_under_90_percent_by_less_than_the_panel_shows`)
  ([26-damage](docs/26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  *Coordinator re-read*: the takt's timer and decision, the refusal and the rate.
- [x] ~~**In what order the radar's scan lists its contacts, and what changes it**~~ — closed 2026-12-23,
  read, measured and seen, **the engine wrong and fixed**: by the landscape's cells. The world's walk asks
  the landscape for what a sphere meets, and it goes over the cells of the map's grid the sphere's box
  covers, x in the outer loop, taking each object at the first cell it is met in
  (`Terrain.dll:0x1001cec0`–`0x1001d15a`). An object is taken out of its cells before a move and put at
  the end of the ones it covers after it (`0x1001f150`), and not at all where its matrix is unchanged
  (`0x1008a9b0`). On C03 M03 the MWW-4 starts one cell south of the other two and is first, as in the
  recording at 0:59.6; in their cell it is last, as at 1:06. openparkan listed them as the mission places
  its objects (`c03_m03s_wingmen_are_listed_by_their_cell_and_a_unit_that_comes_into_one_is_its_last`,
  which fails on that) ([25-sensors](docs/25-sensors.md#the-order-a-scan-finds-things-in--read-measured-and-seen)).

- [x] ~~What folds the Transformer's turret~~ (raised 2026-12-23 from checking C04 M02 against a
  recording) — closed 2026-12-23: **its chassis's own frames**. The attach merges a part's mesh into the
  unit's but for node 0 (`AniMesh.dll:0x1000a719`, `0x1000a7dd`), and the pose walk gives every node
  without a segment of its own, `+0x112`, the frames and the weight of the body's state
  (`0x10008cdd`–`0x10008d1d`). The turret's arms are on none of its four channels, its mesh
  `o_tur_ba_09` is the one turret of 102 frames and the chassis `r_b_05` the one of 102, and standing
  holds frame 2, the arms straight up. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM,
  1:09 to 1:12.5) and Part 8 (Q5lESz4E-dw, 6:49 to 6:53). Nothing drives them as it wakes. **A premise
  falls with it**: [30-turrets](docs/30-turrets.md#aiming-and-the-camera--read-and-measured) had the
  hero's view swing 10° each way with his stride, and openparkan held it still by hand. The same rule
  turns his torso as far against his body, so it holds of itself, and the switch `--sway` is gone
  ([07-objects](docs/07-objects.md#how-the-engine-plays-it--read)).

## Damage, sensors and ownership

[26-damage](docs/26-damage.md#not-established), [25-sensors](docs/25-sensors.md#not-established),
[27-ownership](docs/27-ownership.md#not-established)

- [x] ~~[M4] The hit test's point-in-triangle test (`0x10011090`) and the landscape's own cell
  size~~ — closed 2026-09-18, and the engine was wrong twice. The test borrows both halves from
  `Ngi32.dll`. The plane half is one-sided with **no epsilon** — `n·v < 0`, `d(p₀) ≥ 0`, `d(p₁) ≤ 0`,
  each against exactly 0.0 — and the containment half is **`mrnPointInPoly`** (ordinal 202,
  `0x10001e60`): **not barycentric** but a dominant-axis 2D projection, whose axis comes from two
  comparisons rather than a maximum, with three edge cross products each multiplied by the normal's
  component on the dropped axis and required `≥ 0`, no epsilon, a point on an edge inside. That
  product is the full dot with the normal up to a positive factor, so it is an edge test signed by
  the face's **own stored normal**, not by its winding — and the two differ on **8 of 241887** mesh
  faces. New with it: **`0x1001110c` makes a batch flagged bit 1 two-sided**, rerunning the plane
  test with the segment reversed, on **1477 of 15153 shipped batches** — `static.rlb` 946,
  `fortif.rlb` 440, `turrets.rlb` 31, `weapon.rlb` 28 and 32 across three more archives, the trees
  and the buildings (counted here independently). And the landscape's cell is **the map's extent
  over the grid its own file states**: cells across from the square stream's NRes link-count field,
  cells down from its element count over that (`0x100178e6`–`0x1001794f`), the cell itself from cell
  0's box. *Measured on all 33 maps*: the stated grid equals the corner-derived grid **33 of 33**
  (16 × 16 on 28, 8 × 8 on 5), cell 0's box equals extent ÷ grid **33 of 33**, and the cell runs
  **49.90 units (map 41) to 311.28 (SC_3)** over 22 distinct values — never the engine's flat 16 m.
  Both fixed and tested ([26-damage](docs/26-damage.md), [03-terrain](docs/03-terrain.md)).
- [x] ~~[M4] Which node flag makes a node vital (is AniMesh query `0xe` the mesh node's flags?)~~ —
  closed 2026-09-18: **yes, and the bit is `0x200`**, which is what the engine already had. Query `0xe`
  reaches the mesh node's own stream-1 record — pointer at the runtime record's `+0x12c`, indexed by its
  `+8` at a stride of 38, the first `uint16` — where query `0xa`, four ids along, answers the *runtime*
  word instead; the life loader tests bit 9 of the former. Measured: 90 of 1845 mesh nodes on 9 of the
  435 meshes, and a coherent 90 — every one a geometry-bearing segment of an articulated limb or body
  chain (the hero's body and legs, the animals' necks, heads, tails and wings, the hero turret's two
  arms), 0 of `fortif.rlb`'s 273, and none on a wheeled or tracked chassis. Named against its neighbour
  as asked: mask `0x10` is broad, 861 of 1845 over all nine archives, where `0x200` is narrow; they
  coincide on 8, each the leaf of a flagged chain. Why the bit falls on those nine models and not on the
  other walkers' legs is not established ([26-damage](docs/26-damage.md)).
- [x] ~~[M4] Whether vegetation and rock carry node life~~ — closed 2026-09-18: **they do**, and the
  engine was wrong. A placed tree or stone goes into the game as agent type 10, and the agent build
  gives every agent a control system and queries its `ILifeSystem` before any branch on the kind; the
  life loader then branches on kind 10 to set the low-life mark at 0.3 of the total rather than 0.2,
  which is only reachable if scenery has a life system at all. Measured: all 81 `STAT` records name a
  `.ndp` and a `.ctl`, 123 node rows, 1 to 1500000 hit points, **none 0**, with `explode_tree` and
  `explode_stone` to play. The control is the same query by tag: 63 of 63 `BTLU`, 146 of 146 `EXTO`,
  **0 of 34 `FORT`**. And scenery is the one thing built at its placement scale, the tick rescaling
  every node's life by the three factors multiplied, so Mission 01's `s_tree_04` at 3 has a trunk of
  81000 rather than 3000 and Mission 02's `s_stone_10` at 21 holds 4630500000. Fixed and tested
  ([26-damage](docs/26-damage.md), [04-missions](docs/04-missions.md)).
- [x] ~~[M4] Whether a round's ground test strikes the water surface~~ — closed 2026-09-18: **it
  passes through, and the engine was right for a reason it did not have.** A round's ground query
  (`Control.dll:0x1001d9d0`) is eight dwords excluding world flags `0x208` and class `0x24`, which
  `GetFirstIntersectedFace` folds inline into the landscape's own mask (`Terrain.dll:0x100209a9` for
  the flags, `0x100208e3` for the class): the flags word's `0x20`/`0x80` and the surface word's
  `0x02`/`0x01`. Surface `0x02` is the water sheet, on exactly **3630** faces; the other three are
  on **0, 0 and 0 of 275882** — the control being the same scan on the same two fields, which does
  find the 3630. So a shot into a lake splashes on the bed, while the sight ray, which excludes
  nothing, stops on the surface ([26-damage](docs/26-damage.md)).
- [x] ~~[M4] What a dead unit leaves (wreck, damage stages), and what `iron3d.dll` does with owner word
  `0xfffe` (37 compares).~~ — closed 2026-09-20, **the wreck half stale and the `0xfffe` half read**.
  The wreck was already in [26-damage](docs/26-damage.md): a unit is deleted the controller's `+92` ms
  after death, a building becomes a shell, and stages are `N − ceil(N·life/max)` drawn from the mesh's
  slot index. What was left was that doc's own *guess* that a radar passes over wrecks, and the owner
  word is what settles it: it lives at the control system's `+0x550`, reaches the game through
  `ILifeSystem` slot 11 and `IGameObject` slot 17, and has two reserved values — the constructor writes
  `0xffff` (`0x100070c7`) and **death writes `0xfffe`** from two inlined copies (`0x10011098`,
  `0x10003354`). It is **one-way**: the setter (`0x1000f1f0`) refuses to write when the word already
  reads `0xfffe` and refuses to write `0xfffe` itself. The **37 compares are one idiom, not 37
  decisions** — 30 through slot 11, 3 through slot 17, 3 from the record's cached `+0x24`, 1 from a
  target-list contact — guarding lists and pickers (13), the HUD (6), the target list (9), the view and
  the player's own unit (6), two component tests and a rebind. **7 of the 37 stand within a dozen
  instructions of an `imul …, 0x68`**, the clan-record stride, which is what the value means: `0xfffe`
  is *not a clan index*. Control, *measured*: **0 of the 864** placed objects of the shipped missions
  carries `0xfffe` or `0xffff` in a clan word, against ClanIDs 0×124, 1×220, 2×69, 3×37, 4×11, 5×2 — a
  mission cannot author it. The engine was already right
  ([27-ownership](docs/27-ownership.md), [26-damage](docs/26-damage.md)).
- [x] ~~The `.exp` record's two 1.0 floats, for which no reader was found~~ — closed 2026-09-18 as a
  **negative with its control**: the thread the doc named ends, and nothing reads them. The record is
  792 bytes on all 144, exactly `0x18 + 12 × 64`, so nothing is unparsed. Its bytes reach one pointer,
  the `.exp` cache, whose only fetch is the known one — and no module in the install holds the string
  `.exp` besides. That pointer is stored at offset 0 of the hit record, and the hit's `+0` is
  dereferenced in four functions, each reading the first dword only, the kind. The control is that the
  same enumeration finds four of the six scalars and all twelve names at named addresses: it is not
  blind to two adjacent floats between the radius and the placement word. What they are *for* is left
  as a guess the layout supports and the code does not settle ([26-damage](docs/26-damage.md)).
- [x] ~~What the player's map and radar display show (`iron3d.dll:0x1003fb90` and `0x10073550`).~~ —
  this line was **stale**, found by the coordinator's own check rather than spent on an agent.
  [35-hud](docs/35-hud.md) reads out both: the radar's seven-step draw order at `0x1003fb90`, its view
  wedge as the camera's 1.3 rad field drawn always pointing up, the disc turning by the `atan2` of the
  camera matrix's first column, a contact drawn at `β − θ + π/2`, and the satellite map's load at
  `0x10073550` — minimap, `exit_icon`, `map_compass_icon` and string 5074 — with its `MAP_ALPHA` of 128
  and its ] and [ keys. What remains is only the **clan contact list** the maps mark by, which is its
  own line below and its own M13 stand-in row.
- [x] ~~What moves a SuperAI's attitude from one relation band to another.~~ — closed 2026-09-20 as a
  **positive and a controlled negative together**, and the engine gained a model it never had. The
  record is 16 bytes × 64 at the SuperAI's `+0x43c` — attitude, a decrease, an increase, the word. **The
  earlier search failed because the compiler folds the base into the index**: the write is `add eax,
  0x44; shl eax, 4`, so neither `0x440` nor `0x444` is a displacement anywhere. Sweeping all sixteen
  modules for the eight object- and interface-relative displacements *and* enumerating all 80 `shl reg,
  4` sites in `ai.dll` leaves exactly one non-zero writer: **`ai.dll:0x10001fe0`, slot 13 of vtable
  `0x100341b8`**, which adds a fixed **0.004** (`0x10034284`) to the *decrease*; its caller
  (`Behavior.dll:0x1000658c`) pushes an amount of its own, 1.0, that the slot never reads (`ret 0xc`).
  **Re-read by the coordinator**, instruction by instruction, including the bounds check against 64 and
  the constant. **The increase field is written only to 0** — control: the same sweep does find the
  writers of all three neighbouring fields. So **a relation can only ever fall**: 13 hits lose an ally,
  42 inside one takt make a neutral clan hostile, and a hostile one can never rise. Implemented in a new
  `relations` module with 8 unit tests and an install test
  ([25-sensors](docs/25-sensors.md), [31-packages](docs/31-packages.md)).
- [x] ~~The game view's states 1, 3, 4, 5 and 6, and what pods open on a generator, mine, storage or
  Outpost; also what `0x10033e40` refuses on a tower.~~ — closed 2026-09-20; the middle clause was
  already struck in [27-ownership](docs/27-ownership.md) (no screen: those two calls select the building
  and make it current). The switch is the **mode stack's**, an 8 × 8 handler table at `0x10104b18`
  indexed *front × 8 + new*, **40 of whose 64 cells are filled** — there is no way into a building's
  screen from mode 1, and none from mode 5 to 6. Modes 0–4 and 7 were already in docs/39 and docs/40;
  **mode 5** (`0x10064430`) turns the outer camera off, clears the selection, **hands the hero back**,
  makes the building current and sets the level's view-state word to **1, the cockpit**, so the page
  draws over the ordinary view; **mode 6** (`0x10063fd0`) clears the driven unit, sets the word to
  **6** — of the module's 39 calls of `0x100a4f90` only the four handlers into mode 6 pass 6 — a state
  the per-frame camera update has no case for, and sends the tower's object `IGameObject` slot 13 with
  **(6, 7, 1)**, byte for byte the message the takeover sends a bot. **So entering a tower drives its
  guns exactly as boarding drives a bot's.** **`0x10033e40`** refuses on: owner word `0xfffe`; no
  `IControl`; no class-1 item; or that item's node life ≤ 0 — confirming docs/41's reading, and it is
  the third copy of a predicate the boarding and builder-beam tests also use. *Measured*: **0 of the
  30** `fortif.rlb` building controllers carries a class-1 item, so it is always a fitted part; **24 of
  the 68** building assemblies carry one — the 15 bunkers and the **9 towers** — and on all 24 it is a
  turret with life (3,500 on the 6 medium, 6,000 on the 3 large). **All 9 shipped towers can be entered
  until their turret is shot off** ([27-ownership](docs/27-ownership.md)).
- [x] ~~The other four writers of a unit record's `+0xa2`.~~ — this line was **stale**, found by the
  coordinator's own check rather than spent on an agent: it is read in
  [39-boarding](docs/39-boarding.md#the-other-writers-of-0xa2--read) as a six-row table — the record's
  constructor and its binding to an object (0), the briefing's start (0) and end (1), and the help
  screen opening (0) and closing (1) — and was already struck where it stands in
  [27-ownership](docs/27-ownership.md).
- [x] ~~[M13] The wreck's burn~~ — closed 2026-12-05, read, what is left queued, and the engine was
  wrong: **under a fifth of its total a building burns out from its last node down, its own repair
  off.** The burn sends 0.1 × the mark × the seconds to `Control.dll:0x10010ba0` with its first flag
  set, which takes the loss whole from the last node down to node 0 (`0x10010d87`–`0x10010e07`) and
  walks from node 0, so each node is destroyed in turn, its `.exp` playing, node 0 last. Every
  critical update sends each class-15 device property `0x600` = 0 (`0x10012c4e`–`0x10012c97`), which
  the repair system's slot 3 (`0x10022c90`) stores as off. Only life given back over the mark puts it
  out, which is a dock's and no building has one; an invulnerable object (`+0x5b0`) runs no update
  (`0x10012a47`); and a round never burns, kind 9's base class (`0x10032290` → `0x10007330`) ticking
  by `0x1000cbb0`, which never calls the life update. The engine had no burn; a generator brought to
  0.19 of its 2,464,001 now loses node 0 9.7 to 10.3 s after it goes critical. *Coordinator re-read*:
  `push 0x600` at `0x10012c87`, the kind test at `0x10032290`, `0x1000cbb0` in the vtable at
  `0x1003b924`, and the repair's slot 3
  ([26-damage](docs/26-damage.md#hit-points--read-and-measured),
  [13-control](docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured)).
- [x] ~~[M13] What a building whose node 0 has died stops doing~~ — closed 2026-12-05, read and
  measured, and the engine was wrong: **it is nobody's.** The owner word is the clan's index,
  `0xfffe` is no clan, and the word is one-way (`Control.dll:0x1000f1f0`), so the clan's lists and
  counts, function 52, the radar, the picks, the selection and the target list all pass the shell
  over, and only its control system runs on. For kind 3 the death path stops before the death time
  and before the collision manager lets it go (`0x100110ab`): it stands a solid that rounds meet and
  do nothing to. **Every node goes with node 0** — 0 of the 30 building meshes with a damage table
  roots anywhere else — which corrects docs/26's "they can still be shot apart". The engine kept the
  building's clan, its radar contact and its place in the picks, and takes all three now, which stops
  its takt; function 52 answers `0xfffe` for it
  ([26-damage](docs/26-damage.md#hit-points--read-and-measured)).
- [x] ~~[M6] How much a building weighs, for the mass a radar weighs~~ — closed 2026-12-05, read and
  measured, and the engine was worse than its stand-in said: **a building weighs its agent.**
  `CBuilding` loads its agent from the `bu_*` record its `FORT` record names (`Terrain.dll:0x10055e95`)
  and hands interface `0x16` to it (`0x10057cf6`), so the radar's mass is the agent's `+0x538`
  (`Control.dll:0x1000e1fe`), summed by `0x1000fac0` over `fortif.rlb`'s `fr_*` meshes and `.ndp`.
  *Measured*: every building body has density 1000, and 74 of the 76 building files weigh 75.8
  million kg or more, `mtow01` the lightest at 75,848,287 and `b_ruin` 2.3 × 10¹²; the other two root
  on `FORT` records `objects.rlb` lacks, which no mission places; all 167 placed buildings weigh.
  **This corrects the 2026-10-31 count** under *Mission 04*, 71 of 76 at 20,000 kg or more. The
  engine's weigher did not follow the `FORT` record, so every bunker and tower weighed 0 kg, its
  three signatures 0, and was on no radar; it follows it now
  ([25-sensors](docs/25-sensors.md#who-the-rule-hides--measured)).
- [x] ~~[M6] Whether scenery is among a radar's contacts~~ — closed 2026-12-05 beside the dummies,
  read, a negative, and the engine was right: **never.** The player's list asks its radar for mask
  `0x18`, world classes 3 and 4 (`push 0x18` at `iron3d.dll:0x10090bd9`, into `ILifeSystem` slot 9),
  and the AI's for `0x10`, class 4 (`Behavior.dll:0x1002336b`), and a tree or a rock is class 10 — the
  control being the buildings and units the same masks do list. *Coordinator re-read*: both
  immediates ([25-sensors](docs/25-sensors.md#the-players-target--read-and-measured)).
- [x] ~~[M14] Which dock a refit picks (`Behavior.dll:0x10023b60`), and when its walk is over~~ —
  closed 2026-12-05, read and measured, what is left queued, and the engine was wrong on every count.
  **The pick** (`0x100156b0`) keeps a class-3 object not going up (`0x20c`), of the unit's clan or a
  clan its behaviour calls friendly (slot 53, `0x1000d4f0`), whose Type is `0x80000040`, `0x80000010`
  or `0x80000002` (`0x10015772`–`0x10015788`) — the Outpost, the factories and the generator, never a
  bunker, a tower or the large ruin. **One dock each**: the first hall-way vertex with a bit of
  `0x620` and the ground-level bit (`GetBestVertexOfType`, `0x10023cf9`); the unit's size class is
  compared with 2 at `0x10023cc6` and nothing reads the answer, so a small unit and a large one take
  the same dock. **Weighed by the walk**: the walker's own global search from the unit's place
  (`0x100364a0`), the goal's cost so far (`0x10020c05`), −1 passing a dock over, the least winning,
  and nothing asks who stands in it. **It is there** once the walker's queues are empty
  (`0x1003dd80`), wherever it stopped, not in the place's cylinder; **it ends at once** if the
  building is any clan's but the unit's own, an ally's included (`0x1002ebe5`); after 10 s it picks
  again, and full past 0.98 it walks off within ±100, then ±300. `Task_Stop` clears the walker too
  (`0x10031db0`, `0x10031e10`). *Measured*: the generator's vertex 40 (`0x10000620`) is taken and 48
  (`0x10000020`) never, and 10 models have indoor docks alone. The engine picked the nearest dock its
  size fit, and sent a small bot indoors to a bunker's; the Mission 03 test now pins the read, a small
  warbot walking past the bunker to the factory's ground-level dock. *Coordinator re-read*: the clan
  compare at `0x1002ebe5`, the unread `cmp eax, 2`, and the three Types
  ([27-ownership](docs/27-ownership.md#which-dock-a-refit-picks--read-and-measured)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [x] ~~What the two floats an object's strength is made of are (`IControl` property `0x36` and
  interface `0x204`'s `+4`), and so what a `TAKE_BY_HITS` amount is worth~~ — closed 2026-09-20, **and
  the engine was wrong**. The formula at `ai.dll:0x1000fc70` is **`(guns + 0.8) × hit points × 1e-5`**,
  a five-instruction leaf — *re-read by the coordinator*, with the 0.8 at `0x10034600` and the 1e-5 at
  `0x100345f8`. This page could not name the two floats because **the property table it looked in is
  the wrong one**: the control system's base interface answers neither 38 nor 54, both falling to a stub
  that returns 0 — but `LoadControlSystem` runs a **derived** constructor for every agent kind but 9,
  whose `ILifeSystem` slot 5 is a **second dispatcher** (`0x1000e6c0`) covering ids 38–179. So
  **property 54 is the life an object's nodes *could* have plus the full shield**, and **property 38 the
  life they have *left* plus the shield now**. The second float, variable `0x204`'s `+4`, **is the
  unit's guns**; *which* two authored gun figures it divides is the one piece left open. A bonus falls
  out: the cached and live forms measure different things — a place is held against you by what its
  defenders have **left**, while your own group is worth what it would be **at full** — which also names
  [31-packages](docs/31-packages.md)'s unresolved patrol-score `a`, `b` and `c`. *Measured*: the 458
  assemblies sum 0–1,084,514 `.ndp` hit points (median 8,774); all 19 hero assemblies sum 7,362 and the
  largest bunker 66,010, so unarmed they are worth **0.0589** and **0.528** — an amount of 25 is 424
  hero hulls of armour, so **a two-digit `TAKE_BY_HITS` is a demand for guns**, not for armour. Of the
  74 such calls, 30 come from a problem's third parameter and 27 from a formula over the two protect
  variables. The engine counted objects; it now sums a priced strength, though nothing prices one yet,
  so the stand-in narrows to the gun total ([15-behaviour](docs/15-behaviour.md)). **Not taken**: the
  problem's action record and SuperAI `+0x40c`, the budget having gone to the two floats.
- [x] ~~A problem's two raise numbers, which handler runs when, and who writes `dCurrentProblem` and
  `dCurrentSender`.~~ — closed 2026-09-20. One clan takt (`ai.dll:0x10001780`, 7000 + rand % 1000 ms)
  walks the problem list **four times**: the drain, the `_Continue` pass (every `ST_SOLVING` problem),
  `Problems<n>`, then the `_Start` pass — which takes the **largest weight** among problems neither
  solving nor solved and is **repeated** while any handler leaves its problem unstarted, so one takt
  drains the list from the heaviest down. The two raise numbers are **a life counter and what each takt
  takes off it**, with the value a re-raise reloads by between them; at 0 or below the problem retires.
  A raise resolves `<code>_Start` and `<code>_Continue` **by name** and is abandoned when either is
  missing. `dCurrentProblem` has **two** setter sites and `dCurrentSender` one, out of 20 loads of the
  two pointers. *Measured* over **176 raises**: 72 carry 25/24 (two takts), 37 carry 5/2 (three), 28
  carry 1/0 (never expire), 26 carry a drain of 1 — and **21 raises across eight scripts are dead**
  because the script never defines the handler pair, so **four enemy clans ask for warbots they will
  never plan for**. Worth recording how the agent found its own error: its first sweep missed one
  setter by skipping `ebp` operands, exactly the trap this file's method notes warn about, and the doc
  records that rather than quietly fixing it. The engine raises no AI problem at all, as its stand-in
  already said ([15-behaviour](docs/15-behaviour.md)).
- [x] ~~Channel 2 of the message callback (function 57), and the count function 69 stores~~ — closed
  2026-09-18. **Channel 2 runs a line of the mission's own `object script` block** in `mission.cfg`:
  the callback takes the channel first, function 57 passes 2, and that arm formats its one value into
  the key `script%d`, looks it up and dispatches the first token against a ten-entry table which is
  **the game's debug console**, names and help text intact — `truth kill bkill cls summon ? create
  delete bcreate death`. Measured: 6 of the 29 shipped `mission.cfg` files carry a non-empty block, 20
  lines between them, three of the ten names used; 14 of 14 calls of function 57 name a line their own
  mission declares and 0 of 14 one it has not got. Control: 244 calls on channel 0. **Function 69's
  count is the AI design pick's spread**: the pick scores every design, sorts it best first, and then
  takes not the best but the candidate at a random index within that many of the top. All 7 call sites
  set it in `Init` from `fDifficulty` — an easy game makes the enemy clan build worse designs. The
  engine answers 0 to both, which is indistinguishable here: 0 of the 21 call sites names a destination
  ([15-behaviour](docs/15-behaviour.md)).
- [x] ~~Whether any script depends on a constant landing inside a false block~~ — closed 2026-09-18: no,
  and the executor says why — the constant arm is the only one of the eight that does not test the
  condition byte first. All 63 in-block constants write one of five scratch variables; over the 121
  (constant, enclosing `if`) pairs, 88 are overwritten before any read on every path and the other 33
  reach the end of their handler, where every engine entry point writes before reading. None of the five
  names appears in `ai.dll`, so the engine cannot see them either
  ([15-behaviour](docs/15-behaviour.md)).
- [x] ~~Five labels no goto aims at, and the label that sits inside a block~~ — closed 2026-09-18: five
  plus one, and **the one is not an anomaly**. The five are one label five times over —
  `PBM_BUILDING_PROTECT_Continue` node 19 of 20 — left behind because those five handlers write both
  exits as `return` and hold no goto at all; the same handler ships in two other scripts at 19 nodes with
  no label. The sixth, `c5m1p:PBM_BASE_DEFENCE_Start:9`, **is** aimed at, by the goto at node 3, and sits
  inside a block only because the handler's whole body is one `if`
  ([15-behaviour](docs/15-behaviour.md)).
- [x] ~~The `.fml` operators the corpus never uses~~ — closed 2026-09-18: the corpus uses **3 of 13**,
  `+`, `-` and `*`. All thirteen arms are now read rather than named, and seven were implemented wrongly
  here: `/` answers 0 when the divisor is 0 rather than dividing, `&`/`|`/`!` truncate through `_ftol`,
  and `N`/`S`/`B` are a clamped ramp, the positive part and a strictly-positive test. Fixed. The doc's
  table address was the dead copy; the live one is `0x10047c70` with its count at `0x10047c68`
  ([15-behaviour](docs/15-behaviour.md)).
- [x] ~~A fire-control request's 0.5, and what sets `+0x5c` and `+0x60` to lock a unit's fire mode.~~
  — closed 2026-09-20 as a **double negative with controls**. The **0.5** is the fire control's own
  `+0x30`, set by the constructor and rewritten with the same value by all **20** request sites, and
  **nothing reads it**; control, the same sweep over the class's code finds two readers of `+0x28` and
  two of `+0x2c`. **Neither lock can ever be set.** `+0x5c`'s only writer, `0x10023fd0`, **has no caller
  anywhere and sits in no vtable** — *re-checked by the coordinator*: sweeping all 22 modules for that
  address finds three hits and every one is an **image-base collision**, since every module is based at
  `0x10000000` — a `push offset "CICLS_SIMPLE"` in `World3D.dll` (the string really is at that address
  there) and two `je`/`jle` targets inside `iron3d.dll`. `+0x60` is set and cleared only inside
  `0x10025a00`, whose one caller is reached only when one of the two is **already** set, and the "is it
  locked" predicate has no caller either. Control: the same call scan finds `0x10025a00`'s one caller.
  So **0 of the 20 requests are ever refused**, and since the twenty cover every task in the mode table
  there is **no order in any shipped mission that could be turned away**. The engine has no fire-mode
  lock to get wrong ([31-packages](docs/31-packages.md)).
- [x] ~~Who sends `MBehaviour` messages `0x19` and `0x1a` (the retaliations).~~ — this line was
  **stale**, caught by the coordinator's own check rather than spent on an agent: it is already read and
  struck where it stands in [31-packages](docs/31-packages.md) — every hit's first step sends `0x19`
  with the firer's id, and so does a round passing through a shield, while **`0x1a` is never sent**, on
  a search of every binary.
- [x] ~~Whether a clan's AI re-orders a build refused for want of a mind~~ — closed 2026-09-18: **it
  drops it, at every level**, and the page's derived claim was backwards. `op5` is `!=`, not `==`, so
  all 9 `ORDER_BUILDING_CONSTRUCT` sites — one per script, every one in `PBM_ROBOT_NEEDED_Start` — mark
  the problem *solved* and return when the order was **not** taken, and nothing in the handler orders
  again. 8 of the 9 never try without a mind at all, opening on `if dFreeMindNumber <= 0`. Because the
  problem is marked solved rather than left standing, the duplicate test no longer blocks it, and the
  108 raises of `PBM_ROBOT_NEEDED` across 13 scripts bring it back when something wants a robot. The
  engine's factory already refuses correctly and queues nothing ([23-economy](docs/23-economy.md)).
- [x] ~~What a mine's ToMine does to its output~~ — closed 2026-09-18: it **bounds** the output and
  never scales it — the rate is `Mine_OrePerSecond × KPD` whatever the lode holds — but **the bound
  bites at half**. A takt digs, takes `ToMine − total` before either changes, then adds the dig to the
  total *and* takes the same dig off `ToMine`, ending when that pre-dig gap was no more than the dig. So
  the two meet half way and a lode of 600 yields 350. Measured over all 29 missions: 15 placed mines in
  8 missions, each with exactly one lode within 250, none carrying less than twice the 500 a mine may
  hold — so no shipped mine is ever bounded by its lode and the fix is fidelity, not behaviour. Control:
  6 of the 95 other buildings in those missions also stand within 250 of a lode. Fixed, with the final
  dig now banked on the ending takt ([23-economy](docs/23-economy.md)).
- [x] ~~**Nothing raises or runs an AI problem, so no clan ever builds a warbot or sends one to take a
  building.**~~ — closed 2026-09-21 as **M18**, the milestone it was called. `parkan-sim/src/planner.rs`
  is the problem list a SuperAI keeps — weight, life counter and drain, three parameters, attached
  units, groups and action records — and each clan's takt now walks it four times as the disassembly
  has it: the drain, the `_Continue` pass over every `ST_SOLVING` problem, `Problems<n>`, then the
  `_Start` pass from the heaviest weight down. Thirty-six more function slots answer it, `fn2`, `fn6`,
  `fn7`, `fn8`, `fn11`, `fn12`, `fn13`, `fn14`, `fn24`, `fn25`, `fn27`, `fn28`, `fn29`, `fn35`–`fn38`,
  `fn43`–`fn51`, `fn61`–`fn70` and `fn72` among them, and a raise resolves its `_Start`/`_Continue`
  pair by the **name** of its code's variable and is abandoned when either is missing. An
  `ORDER_BUILDING_CONSTRUCT` now reaches whichever clan owns the plant, out of that clan's own design
  store (`UNITS\UNITS\AI\`, 77 designs ranked by the order's `SELECT_*` over function 69's spread),
  and a building's own SuperAI runs `Fort_Captured` for what it has just lost. *Measured* on C02 M03:
  the enemy's Large Factory turns out its first *LSW-X Warrior* at 60 s and two more by 80 s, then
  stands idle with its clan's four minds held; the hero takes its Generator at 1.3 s and it answers
  with `PBM_BUILDING_INF_CAPTURE` at weight 0.74, a capture order at 7.5 s and the Generator back at
  58 s. Three checks in `engine/crates/parkan-world/tests/install/campaign.rs`
  ([15-behaviour](docs/15-behaviour.md#what-the-functions-do),
  [34-progression](docs/34-progression.md#what-the-scripts-ask--read-and-measured-1)).
- [x] ~~**What the design store scores, and what writes `fDifficulty`.**~~ — closed 2026-09-21 from
  play on C02 M03, where the enemy turned out nothing but the largest warbots in the store, for
  nothing. Three things came out of the binary. The **six arms** of the `SELECT_*` jump table
  (`ai.dll:0x10010bbc`) are read one at a time: `SELECT_BEST_WEAPON` scores the record's guns,
  `SELECT_BEST_ARMOR` its hit points, `SELECT_BEST_RANGE` a float the store's own fill never
  writes, `SELECT_FASTEST` its top speed, and **`SELECT_BEST_COMBAT` and `SELECT_SMALLEST` both
  call the strength formula** — so "best combat" is guns over armour and "smallest" is the
  weakest by it, and this page's earlier "ranks by hit points" was wrong. *Measured* over the 59
  warrior designs: by hit points the top five are all large chassis; by strength the top three
  are the size-2 `23_swlk1` class at 228.6 against `AI_LS_10`'s 207.2. **`fDifficulty` is the
  game level** — `ai.dll:0x10005d00` writes a six-float table indexed by it, 0 → 0.0, 1 → 0.5,
  2 → 1.0, from a `CreateSuperAI` argument, keeping the level at the SuperAI's `+0x384`; the
  engine had left the variable at `varset.var`'s declared 0.5, so the player's difficulty
  setting reached no clan. And the **factory-size gate on the pick is dead code**: `0x10006820`
  works out the clan's biggest plant and `or eax, 0xffffffff` at `0x10010af5` throws the answer
  away before the comparison. A fourth thing was the engine's alone: it priced a design by the
  parts the clan had *researched*, and the AI's store is gated by no research, so every large
  design cost 0 ore and 0 power. Fixed; the enemy now builds three small *SSW-X Warriors* it
  pays for ([15-behaviour](docs/15-behaviour.md#what-each-select_-scores--read)).

- [x] ~~**What the console's `create` does with its arguments.**~~ — closed 2026-09-30, **and the
  engine now answers function 57**. The console cuts the line at `(` and `)`, matches the name with
  `_stricmp`, and the handler cuts the fields at commas, spaces and `)` and does nothing unless all six
  are there; every number goes through `atol`, so they are **whole numbers**, and the **sixth is
  converted and dropped** (`iron3d.dll:0x1003d280`–`0x1003d4d4`). The file is `units/auto/<file>`
  (`0x10103ef4`): all **13** files the install's 19 `create` and `bcreate` lines name are in
  `UNITS\AUTO`, of the 23 there. **The third field is not a height but the heading**: `0x10077520`
  builds a turn about z from its cosine and sine, the unit's x axis to (cos *z*, sin *z*), as a placed
  object's `rotation` does, and stands the unit on the level's probe for the highest landscape or
  building surface **plus 2** (`0x10077562`; the loader's placer adds 1, `0x100774a7`). The clan is the
  index into the level's clan table. The id is new (−1 passed, create bit 2 clear), there is no host
  building, and **create flag 8 is set unless the game is the auto-demo** (`0x1007765a`), so the unit
  takes a free mind of its clan and is not made without one. The handler files it on the clan's SuperAI
  as slot 4's **event 1** (`0x1003d560`), the placed unit's event, **inside the call to function 57**, so
  function 31 counts it and `TAKE_ALL_FREE` takes it. C02 Mission 02's `Mission` handler counts `Enm2`'s
  robots in the same run as its three `create`s (`c2m2p` nodes 40–53). *Measured*: every shipped
  `create` finds a mind free at the start, the two `Enm2`s having none placed. The engine files each
  unit with its clan's list during the call and makes it as the run ends; the recording's
  reinforcements now arrive for `Enm2`, and the bonus objective waits for them
  ([15-behaviour](docs/15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)).
- [x] ~~**What `bcreate` makes.**~~ — closed 2026-09-30. **A building standing finished, for the clan
  the fourth field names, under a new id, set down on the ground whatever z it is given.** The matrix is
  unturned with translation (x, y, z) as given, handed to the mission loader's building maker
  (`0x10033cb0`) with the start flag 0 and id −1, and the handler files the building as slot 4's
  **event 2** (`0x1003dad8`). **No construction sphere**: `CreateObjectFromScheme` gives order 18 only
  on create bit 1 (`ArealMap.dll:0x10015df3`), which `0x10033cb0` never sets; the control is the
  builder's call, which passes 2 (`Behavior.dll:0x10029268`) and gets the sphere. Sent no code, its
  controller plans from the constructor's record to the code-0 anchor, and on **all 30** `fortif.rlb`
  controllers the first state on that way runs **action 20**, placing it in the landscape at once, and
  none runs action 1 (*measured* through the engine's planner). The insertion then **sets it down on
  the mean of its cut contour**, its start flag clear: C04 Mission 02 asks for z 10 over ground at 51.1
  (the map's lowest vertex 49.0), and the Teleport's origin comes to 47.82, its base on the mean, as
  Tut_4's placed Main Teleport stands 3.7 under its ground. **This corrected
  [04-missions](docs/04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)**,
  below ([15-behaviour](docs/15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)).
- [x] ~~**What `death(x, y, r, delay)` kills.**~~ — closed 2026-09-30. **Scenery alone, at once, by the
  life system's kill.** The sphere is centred on the probe's surface at (x, y), with nothing added, and
  has radius r. The world's slot 3 (`Terrain.dll:0x10025f40`) is asked for its objects with mask
  **`0x400`**, and each gets interface `0x16` slot 7, the kill (`Control.dll:0x1000eb70`)
  (`iron3d.dll:0x1003dcef`–`0x1003dda2`). The construction sphere's kill is the same with `0x414`. Bit
  *n* is class *n* ([42-selection](docs/42-selection.md) reads `0xa` and `0x41a` so), so `0x400` is
  **class 10, trees and stones**, taken when their own sphere meets the query's, and never a unit, a
  building or the hero. **The delay is converted and never read.** *Measured*, engine: C04 Mission
  02's line fells the stone on the site (radius 277, 20 off) and one tree (radius 88, 140 off), and
  none of the other 15 pieces of scenery
  ([15-behaviour](docs/15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)).
- [x] ~~What the AI's design pick takes as its candidates, and how it ranks them~~ — raised and
  closed 2026-10-01 from the names two recordings give the enemy's builds, **read** and **measured**.
  - *Seen*: on C03 M02's easy level every enemy build the target panel names is wheeled or tracked
    ("Let's Play - Parkan: Iron Strategy", Part 6.5: MTW-3, SWW-5, LWW-8, LWW-9, MTW-10, SWW-10,
    SWW-19, MWW-21; Part 6: MTW-3 to -5, LTW-6, some two dozen SWW). The engine built small flyers and
    walkers.
  - **The byte at a design record's `+0x104` is the clan's research.** The fill never writes it;
    `ai.dll:0x10010f90` does, walking each unmarked scheme's nodes against the clan's own tree and
    setting the byte when every part is researched and in the tree. It runs when the tree is handed
    over, when function 43 loads the store, and each time function 41 orders a research; not at the
    pick.
  - **`SELECT_SMALLEST` is not the last of the ranking**: the loop at `0x10010b73` takes the
    best-ranked design of size class 2 or less.
  - **The two floats.** Property 54 is the nodes' life ÷ the armour's linear factor, plus the
    deflector's values × the shield's (`Control.dll:0x100138b0`); the gun total is each gun's round
    damage ÷ magazine × rounds left (`Behavior.dll:0x1001ccb0`), a damage and not a rate. Both match
    the 77 records the game itself writes to `preload.lda`, 70 of 70 robots to 1e-7 and 77 of 77.
    docs/15's "the divide never happens" was wrong.
  - *Measured* over the nine by-name scripts' 11 clans and 59 warrior designs: a clan may build 7
    (`data`, `scream`), 11 (`c2m3e`), 27 (`c1m4e`, `c3m1e`), 28 (`c2m1e`), 43 (`c4m2e2`) or 44
    (`c3m2e`, `c3m2e2`). On C03 M02 Enemy 2's pick is `23_swhl1.dat`, a Small Wheel, and Enemy 1's
    seven on easy are four large tracked, two large wheeled and one medium tracked: no walker and no
    flyer. The control: unflagged, every clan's best would be `lwing1`.
  - **What the factory refuses** (`M_Task_Construct`'s start, `Behavior.dll:0x10029ba0`): no free
    mind; a scheme that will not open; a chassis larger than the factory or of no known size; and,
    for a paid bot only, a part not researched in the clan's tree. Never ore or power. No shipped clan
    is starved by a refusal.
  - The engine was wrong on all three — the candidates, `SELECT_SMALLEST` and the scores — and now
    builds SWW-5, SWW-6 and LTW-3, LTW-4, LWW-5, LWW-6
    ([15-behaviour](docs/15-behaviour.md), [36-factory](docs/36-factory.md),
    [16-research](docs/16-research.md)). Queued: why Enemy 1's first builds are medium tracked three
    times running, and function 41 in the engine.
- [x] ~~[M18] What the engine below a SuperAI does with a problem's action record (`+0x34`,
  function 27): retire, re-raise, or something else, and where it is tested.~~ — closed
  2026-10-10: **the first action to come true retires its problem, tested once a takt at its
  head — and the same step ends a problem on its units, which the line's premise left out.**
  Function 27 (`ai.dll:0x100094f1`) pushes a 16-byte record — action, target kind, target and
  a came-true byte — on the list at the problem's `+0x34` (`0x10005530`). One routine reads
  it, the evaluator `0x10005180`, whose one caller is `0x10004f67` (re-read) in the drain's
  step `0x10004ee0`, itself called only from the takt's first walk (`0x100059b0`). The negative
  has its control: twelve sites name `+0x34`, against ten register adds of the group list's
  `+0x4c`.
  - **The five arms** (the table at `0x10005510`): `ACTION_DESTROY`, no object answers the id;
    `ACTION_NOTHING_DOING`, the object **is there** and its order list is empty or headed by
    order 1, 18 or 19; `ACTION_CAPTURE_BUILDING`, the owner word is the clan's number; the two
    group actions, every listed unit gone or on no order at all, an empty group passing. With
    the problem's `+0x48` at 0 the first to come true retires it through `0x10005010`; nothing
    shipped sets `+0x48`, its one writer, function 42 (`0x1000c168`), storing only a 0 and no
    script calling 42.
  - **The unit rules**, with the unread `+0x20` the unit count: with a drain above 0, a solving
    problem holding no unit or an unstarted one holding some (`0x10004efa`–`0x10004f15`);
    solving with every unit gone (`0x100056c0`); a critical unit lost with none left critical
    (`0x10005650`). Retiring lets the units go through `0x100050f0` → `0x10003e80`: in an AI's
    clan (brain `+0x380` = 2) each is given order 9, `ORDER_ROBOT_REPARE`, replacing.
  - **The engine was right in kind and place and wrong in detail**: it counted a unit that had
    gone as having nothing doing, did not excuse orders 1, 18 and 19, failed an empty group,
    let a destroyed building satisfy `ACTION_DESTROY`, and had none of the unit rules and no
    release order. All are in; the three M18 rows are one, for what a building makes of order
    9, queued ([15-behaviour](docs/15-behaviour.md#what-ends-a-problem--read-and-measured)).
- [x] ~~[M18] What `fn8(ST_SOLVED)` leaves behind, and what the repeated `_Start` pass excludes:
  as read, a handler that returns without setting a state has the pass offer its problem again
  for ever.~~ — closed 2026-10-10: **nothing, and nothing — the page had the pass's flag
  backwards.** The setter (`ai.dll:0x10005710`, re-read) calls the retire `0x10005010` for
  `ST_SOLVED` and `0x10005040` for `ST_UNSOLVED` and only then writes the state into the freed
  record; a solved record's code is 0, so the raise's duplicate test (`0x10004c50`, three
  compares and never the state) cannot match it. The pass's byte `0x10054c74` is cleared once
  at entry (`0x10001bf8`), set for each handler that leaves its problem neither solved nor
  solving (`0x10001e22`), and the loop repeats while it is **clear** (`0x10001e37`–
  `0x10001e3d`, re-read): the pass goes down the weights only while every handler started or
  solved its problem, and **stops at the first that did not**. There is no endless loop, and a
  weight of 0 or less is never started (`0x10001d6f`). The raise, read with it: meeting a
  standing problem at a weight not below its own it re-weights it, replaces its *p3* and
  reloads its life, and a lighter raise does nothing (`0x10005bbd`–`0x10005c04`).
  - *Measured* over the 58 scripts: `fn8` is called 179 times, 122 `ST_SOLVING`, 57
    `ST_SOLVED` and no `ST_UNSOLVED`; 41 of the 72 `_Start` handlers have a way through with
    no `fn8`, all nine `PBM_ROBOT_NEEDED_Start` among them, and as read each ends the takt's
    pass; all 176 raises pass a weight above 0.
  - **The engine was wrong on three counts**: it kept an unsolved problem, ran every weight
    every takt under a cap of 64 rounds, and reloaded the life on any re-raise without
    touching the weight or *p3*. Both rows are gone; the 64 stays as a guard, the game's loop
    having no bound
    ([15-behaviour](docs/15-behaviour.md#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured),
    [23-economy](docs/23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).

- [x] ~~[M18] What a building makes of the order a problem lets its units go with: order 9, the factory a build's problem held among them, and what `M_Task_Reload` does on a building and to a build under way.~~ — closed 2026-10-31, read, **and the premise, the fourteenth round's, was wrong: a building is given no order.** `ai.dll:0x10003e80` tests the unit's id for a sign (`0x10003ea3`) before it builds order 9, and a building's logical id carries the top bit, 568 of 568 placed non-units against 0 of 296 units. A factory let go keeps its build, and the next `_Start`'s `fn15`, `INSERT_ORDER_TO_END` as all 9 construct orders are, joins the list behind the running task (`Behavior.dll:0x10017936`). `MBehaviour::Capture` empties the order list and task stack (`0x10008f11`, `0x10008f26`), which also answers how a capture ends order 12. The engine would have handed order 9 to an emplacement and dropped a second order while a build ran; it now does neither ([15-behaviour](docs/15-behaviour.md#what-ends-a-problem--read-and-measured), [36-factory](docs/36-factory.md)).
- [x] ~~[M18] What lowers function 11's per-type counters, the seven at the brain's `+0x3e0`..`+0x3f8`.~~ — closed 2026-10-31, a negative with its control: **nothing lowers them**, and they are the SuperAI's `+0x3e0`.. and the brain's `+0x364`.., the line having the coordinates crossed. A byte search of all fourteen displacements finds seven `inc`s (`ai.dll:0x10001964`–`0x100019a9`), seven reads (`0x1000c733`–`0x1000c810`) and the constructor's seven zeros (`0x10005814`–`0x10005838`), the rest being stack slots and a plain 1000; the control is `+0x3d8` at 65 sites, `+0x3dc` at 6 and `+0x854`, the clock the save carries. So function 11 answers 1 when the current count reaches `dMax*` or the ever-filed count a bar: 1 for a mine, storage, factory, Outpost, research centre and large tower, 3 for a medium tower, and a clan that once held a mine never asks for another. 3 of the 11 calls can meet a bar (`c4m2e2`, `scream`), and no script writes a `dMax*` but `dMaxBuilder`. Functions 37 and 67, which fell out, carry their own radius of 250 and measure a building's guard, not who is against it (`0x1000cf9d`, `0x1000ef7a`), and function 14's capturer is exactly `ROBOT_BATTLEUNIT`. The engine was wrong on all of them ([15-behaviour](docs/15-behaviour.md#function-11s-two-bars--read-and-measured)).
- [x] ~~A capture want that nothing ends: *derived* 2026-10-10, not run in play, it stands for the rest of the mission asking for the clan's fastest design, which would have Enemy 1 build small flyers on C03 M02 once the player takes its generator, which neither recording shows.~~ — closed 2026-10-31, read and run, in the game seen only by absence: **it stands, and the flyer is drawn and never made.** `MBehaviour::Capture` sends event 7 to the old clan's SuperAI (`Behavior.dll:0x10008f87`) before writing the new, so `Fort_Captured` raises it. Enemy 1 holds a generator, a mine and a factory and no storage, so taking any of the three stops a paid build: with the generator gone the mine's 24 of battery are flat inside half a minute, and under a KPD of 0.1 it sets what it holds to 0 (`0x1002cff6`). The control is the clan left alone, 2 warbots to 6 in four minutes. Part 6's map panel has the generator at 44:16, the mine at 44:54 and the factory at 52:55; of 1392 OCR lines 59 name a small flyer, all *Comm. Center* or *Builder*, none a *Warrior*. A recording cannot show ore. With it close the two clauses the `AI_*` line carried: the flyers, and Part 6.5's start, a fresh one, as it opens on the campaign menu and the briefing ([15-behaviour](docs/15-behaviour.md#the-capture-want-run--read-run-and-seen)).
- [x] ~~Function 41, a clan's research order, in the engine; and whether anything besides the task marks an item researched (scripts, saves), and the AI clans' own research orders (order 16).~~ — closed 2026-10-31, the first out of this section's line and the second out of Mission 04's. Only three things set the researched bit: the file, a centre's completion, and a save's load (`MisLoad.dll` slot 26, `0x1000365f`, `0x1000372f`). Of the 414 calls at `+0x1c`, one of `Behavior.dll`'s 74 is on the tree and none of `ai.dll`'s 36, the control being slot 3's known callers found by the same search. Function 41's walk (`ai.dll:0x10010f90`) prices an open design by the research ore of its unresearched parts alone, and order 16 lists them (`Behavior.dll:0x10023790`). Over the 77 records `c4m2e2` goes from 43 designs to 50 in five orders for 247.5 ore and `scream` from 9 to 16 in three for 30; function 56 stays 0 on both. **In the engine now**, `research::Book` and `progress::Desk`, for C04 M02's `Enm2`, Single.01's `Enemy` and Single.02's two. Whether a researched design gets built in play is queued ([16-research](docs/16-research.md#what-function-41-does-for-a-clan--read-and-measured), [16-research](docs/16-research.md#who-marks-an-item-researched--read-as-a-search)).
- [x] ~~A `PBM_PLACE_PROTECT` place that is not on walkable ground strands the clan's warbots; and
  [M14] what a roam with no usable point among its 150 does~~ — closed 2026-12-05, read, and the
  engine was right on both. A **roam** that fails its 150 tries walks to the last point it tried
  anyway, its go at `Behavior.dll:0x10030fff` an answer nothing checks; the walker refuses it and
  holds, and the next plan roams again. A **patrol** keeps its last try (`0x1002df74`) and moves on
  whenever its walker is idle, so a patrol about a place with no usable ground holds the unit still
  and never ends. **The capture's retreat**, which the engine had roaming, is read and modelled
  (`0x10030afb`–`0x10030d20`): it sums the offsets to the unit from the hostile robots within 300 and
  tries 50, 53 … 299 along that way **counted from the map's corner, not the unit**, which finds a
  usable point on 7 of 33 maps (KM_14 1300 of 30,240 tries, KM_5 140, ILKON 111, map 41 102,
  Net_2_01 5, Net_4_02 5, KM_2 2). On C02 M03 (265, 1540) has 0 of 441 grid points walkable, but over
  25 minutes with the hero idle no unit patrols it — the clan's patrols stand about (265, 1079) and
  (1301, 1077) — and no capture is ordered, so the stranding this line was raised from does not arise
  on today's engine ([31-packages](docs/31-packages.md#where-a-search-looks--read-and-measured)).
- [x] ~~[M18] What a strength written into a `DWORD` looks like~~ — closed 2026-12-05, read, a
  negative with its control, and the engine right in effect: **a script never sees a float's bit
  pattern.** Every strength handler passes its value through `_ftol` (`ai.dll:0x1001df70`), into the
  result slot for functions 38, 44 and 45 and through the `DWORD` setter (`0x10013770`) into the out
  operand for 25, 35–37, 40, 47, 64, 67 and 71; the control is functions 3 and 12, which store a raw
  float word, and 66, which takes the float setter. All 39 calls of 44, 38 and 35 assign to a
  `DWORD`. The engine now truncates as `_ftol` does, keeping the low word, and a picker that finds
  nothing writes its starting best, 1e12 (`0x5368d4a5`) coming out 3,567,583,232 for 35, 36, 37, 64
  and 71 and 0 for 47 and 67; read in the same pass, function 38 with `ALL_UNITS` sums every entry
  whose object answers, buildings among them (`0x1000cd8a`–`0x1000cdb6`), where the engine summed
  battle units. *Coordinator re-read*: `fst; call 0x1001df70` at `0x1000d741`
  ([15-behaviour](docs/15-behaviour.md#what-the-functions-do)).
- [x] ~~[M14] How the point beside a building an upgrade walks to is drawn (`0x100338a0`)~~ — closed
  2026-12-05, read, and the engine was wrong: **30 to 65 past the building's construction sphere, and
  none for a builder already 20 to 70 past it.** The upgrade's start (`Behavior.dll:0x100333b0`) asks
  the building's `IBuilding` slot 15 with 2, its construction sphere in the world (`0x10033905`), and
  measures across the ground (`0x10020f70`); a builder more than r + 20 and less than r + 70 out
  (`0x1005960c`, `0x10059aa8`) is given no walk. Otherwise up to 100 tries (`0x10033a08`), a bearing of
  `rand()` ÷ 32767 × 12.566392 (`0x10059a4c`) and a distance of `rand()` ÷ 32767 × 35 + r + 30
  (`0x10059a70`, `0x10059768`) on `Behavior.dll`'s own `rand()`, each handed to the walk-to-a-point
  routine (`0x10001960`), the first `SetTarget` takes being the walk; all 100 refused, it logs
  *Cannot find place where to upgrade* (`0x10033a11`) and the start fails (message `0x101`,
  `0x100333f6`). It is there when its walker is done (`0x10033502`). The engine drew one ring 20 past
  the building's own sphere, 77 tries, the last kept, and arrival within 10; the C03 M01 upgrade test
  passed either way, and a new one tells them apart. *Coordinator re-read*: the six floats
  ([32-builder](docs/32-builder.md#the-point-beside-the-building--read)).
- [x] ~~[M12] Where a transport a full storage turns aside goes~~ — closed 2026-12-05, read and
  measured, the engine wrong, and **the premise wrong: it waits by its mine, not the storage.** When
  the storage had less than 0.1 free as the tick began (`Behavior.dll:0x100322fd`) it steps aside
  (`0x1003230e`) to the place the task's `+0x58` and `+0x60` name (`0x10032330`), which the mine pick
  fills (`0x10032a00`, Type `0x80000004` pushed at `0x10032a20`), not the storage pick's
  `+0x64`–`+0x6c`: `+0x60` is the mine's **first exit** by vertex order, `MHallWay` slot 13,
  `GetBestVertexOfType` (`ArealMap.dll:0x1000a7e0`), whose loading-place argument goes only to its
  log. Each try is that exit plus (`rand()` ÷ 32767 × 2 − 1) × 30 on x and then y, 100 at most, walked
  at a quarter of its top speed (`0x10059aa4`, used at `0x1003232a`); all refused, it heads for the
  mine (`0x10032415` → `0x10032734`), and while it waits it asks its walker nothing new. *Measured*
  across the ground: the first exit stands 45.6 m from the loading place on `fr_l_mine`, where it is
  also the nearest, and 100.6 and 107.8 m on the medium and the large mine, whose nearest are 52.2
  and 45.6, each model 5 of the 15 placed mines. The engine waited where it stood; Mission 03's
  transport now steps aside within 30 of the new Small Mine's first exit, 333 m at 5.7 m/s of its
  24.0. *Coordinator re-read*: the two loads at `0x10032330` and the mine's Type
  ([32-builder](docs/32-builder.md#transporting-ore--read-and-measured)).
- [x] ~~Whether a design a clan researched is built in play~~ — closed 2026-12-18, *measured* on C04
  M02 on hard with the hero idle: **it is, once a mind is free.** `Enm2`'s function 41 runs again as
  each research ends, the book's buildable count going from 43 to 46 at 276.8 s, 47 at 322.9 s
  (`AI_LW_31`) and 48 at 428.1 s; no build follows only because seven SFW-X Warriors and the
  transport hold all 8 minds from 63 s, as read. With the transport exploded at 330 s, the next
  build, at 338.1 s, draws from a `SELECT_BEST_COMBAT` ranking headed by `AI_LW_31` and picks
  `AI_LS_21`, the second of the hard level's two. The engine had it right. The queue's "still
  unmarked at 900 s" was the engine's factory copy of the design bytes, synced from the book only at
  a build order; in the game they are one record
  ([16-research](docs/16-research.md#what-function-41-does-for-a-clan--read-and-measured)).
- [x] ~~What the refit's dock pick leaves: what reads the pick object's timer at `+0x28`, the pick's
  other caller at `0x100061f9`, and what `SetTarget` accepts for the point a full unit walks off
  to~~ — closed 2026-12-18, **read**. The timer (the behaviour's `+0xa4`), restarted at every pick
  (`Behavior.dll:0x10023c02`), is **read by nothing**: none of the 30 calls to the module's timer
  check (`0x1004c550`) is handed it, and the control is the same sweep finding the radar module's and
  the interrupt gate's timers at `+0x28` of their own objects. The other caller is `TimeInit`, which
  runs the pick once and drops the answer, the refit's start picking again before it reads `+0x34`;
  all that lasts of it is the global search's random draws spent at init, one search a dock
  (*derived*). `SetTarget` (`0x1003bad0`) takes a walk-off point for a flyer going straight on an
  areal under it alone, and for anything else only once the global path is found from where the
  unit counts itself (`0x1003bfdf`). The engine tested the areal alone; it asks the walker's search
  from the dock's vertex now
  ([27-ownership](docs/27-ownership.md#which-dock-a-refit-picks--read-and-measured)).
- [x] ~~What a new SuperAI after a load does with the seven counts function 11 tests~~ — closed
  2026-12-18, **read**: **they start again from the buildings the clan holds standing.** A load
  calls `CreateSuperAI` for every clan whatever the start (`iron3d.dll:0x1006024a` →
  `0x10039170`), and each brain's constructor zeroes the seven (`ai.dll:0x10005814`–`0x10005838`);
  game message 1 then files each saved building whose owner word is not `0xfffe` with its owner as
  event 2 (`0x100603cb`–`0x10060418`), and a destroyed shell, saved, gets no record. So a lost mine is
  asked for again. The engine's saves carried the counts across, history and all; its load counts
  them again now, and Single.01's enemy asks for a mine again once a save made after losing its own
  is loaded. The rest of a SuperAI made anew, its list, base radius and range, is queued
  ([15-behaviour](docs/15-behaviour.md#after-a-load-the-counts-start-again-from-what-stands--read)).
- [x] ~~[M6] How the loader turns a `varset.var` default into a value~~ — closed 2026-12-18,
  **read**: **by the C runtime.** One setter (`ai.dll:0x100137f0`) switches on the type: a `DWORD`
  by `strtoul(text, NULL, 0)` (`0x10020fe0` → `0x10020cb0`), so `0x` is hex, any other leading `0`
  **octal**, the text read up to its first bad character, an overflow 0xFFFFFFFF and a minus
  negating; an `int` by `atol` (`0x10020c70` → `0x10020b70`), wrapping; a `float` by `atof`
  (`0x10020af0`) into 4 bytes, the exponent opening on e, E, d or D, with no inf, nan or hex; a `BOOL`
  only on exactly `TRUE` or `FALSE`, anything else reported and left as memory never written. None
  of the 231 shipped defaults tells the readings apart: 100 hex, 66 zero and 34 decimal `DWORD`s, 31
  floats and no `BOOL`. The engine read the shipped data right and other text not; it converts as
  the runtime does now, with an install control over all 231
  ([15-behaviour](docs/15-behaviour.md#how-a-default-becomes-a-value--read)). *Coordinator
  re-read*: the two wrappers, `strtoul`'s pushing its unsigned flag.
- [x] ~~[M6] What the formula parser does with `N`, `S`, `B` and `A`~~ — closed 2026-12-18, **read**:
  **they are functions of one bracketed argument.** The branch at `ai.dll:0x1001543b` pushes them
  onto the operator stack, popping nothing, and wants the next token to be `(` (`0x10015349`), so
  `N(x)` parses and `N x` does not. Every other operator pops while the stacked one's priority is at
  least its own, unary `-` and `!` too, so `2 * -3` leaves `*` with one operand. The tokeniser
  (`0x100160a0`) makes `.5` an empty token that fails the parse, `x^2` one name, and a name holding
  `TRUE` or `FALSE` a literal; the evaluator's stack holds 4-byte floats, and a short stack, or one
  not ending on a single value, leaves memory the game never wrote. The engine's recursive descent
  took `N 2`, read `2*-3` as `2*(-3)` and evaluated in doubles; it is the game's shunting-yard now,
  refusing at load what the game could not evaluate, and all 1379 shipped formulas parse alike and
  all 58 scripts load ([15-behaviour](docs/15-behaviour.md#the-fml-operators--read-and-measured)).
- [x] ~~[M12] When a built mine's order 10 starts~~ — closed 2026-12-18, **read**: **as the mine is
  made, before its sphere's.** `CreateObjectFromScheme` hands the building to `AddObjectToGame`
  (`Behavior.dll:0x1001df80`), whose game message 1 (`World3D.dll:0x100082ea`) has iron3d's record
  setup give every mine order 10, replacing (`iron3d.dll:0x10032e42`); the stack's head is its own
  idle stop (`0x1000fa00`), so the order starts, and its start sets `Use_Power` (`0x1002cf49`). Only
  then is order 18 put at the head (`0x1001e05b`), over the mine's task, which it neither stops nor
  clears; the stack runs its head's takt alone (`0x10034a56`), and the sphere's task ending starts
  the mine's again on a fresh clock (`0x10034b0f`). So the recording's draw from 194 s and dig from
  235 s are one mechanism. A second way in: a mine's building takt gives the default order 10
  whenever its head is a 0 or a stop (`0x10005516`–`0x1000554a`). The engine had it right, and its
  stand-in became a note
  ([23-economy](docs/23-economy.md#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it--read)).
  *Coordinator re-read*: the order 10 at `0x10032e42` and the `push 2` before the call at
  `0x1001e05b`.
- [x] ~~[M6] The single missions' enemies build no towers and do not defend their base~~ — closed
  2026-12-18, **read**, and the engine fixed. Function 58 (`ai.dll:0x1000e4ff`, `0x100068b0`) walks
  the clan's list over the ids with the top bit and counts an object that stands within the base
  radius of its centre, is none of 8 Types (the generator, the Outpost, the main teleport, the
  bridge, the ruin and the three bunkers), has `0x20c` clear and an owner word not `0xfffe`, and
  stands below its scheme's top with every part of its next `.dat` researched. Function 18
  (`0x1000a148`) walks a spiral from the base's centre, truncated, rings 150 apart while under 1500,
  stepping |atan(150/r)| while under 2 × 3.1415, and holds a site inside the map's box whose four
  corners ±75 stand on walkable areals, whose corners' mean height is within 20 of the first
  corner's, and that stands at least 250 from every building in the clan's areal-map snapshot,
  every lode no mine claims and every site given in the last 60 s, a static ring of 20
  (`0x1000fb60`). The base radius (`0x10006700`), taken at every takt's head, at each filing and by
  function 68, is the farthest building strictly inside 700 plus 100, held to the range and only
  growing, and function 47's range is a margin on it (`0x1000d90f`). The engine answered 0 for 58
  and for 18 and took the radius from function 68 alone, so `scream`'s stayed 0, and the four
  scripts that pass function 47 a margin of 0 — `scream`, `c1m3e`, `c2m1e` and `c3m1e` — never
  defended their base. Single.01's enemy now reaches `ERROR` at once on its first takt, raises
  `PBM_BUILDING_PROTECT` and a medium tower's `PBM_BUILDING_NEEDED`, and sends its builder to
  (1548, 2001), on the 150 ring; with every part researched, the control, the same takt names
  buildings to upgrade
  ([15-behaviour](docs/15-behaviour.md#function-58-walks-the-buildings-to-upgrade--read-and-measured),
  [function 18](docs/15-behaviour.md#function-18-puts-a-building-site-on-a-spiral-about-the-base--read)).
  Function 40, where the next mine goes, is queued.
- [x] ~~Why the engine's L-2f on Ballen's Crossing stops about 100 m short of C02 Mission 02's enemy
  units on its Route~~ — closed 2026-12-18, *measured*: **it does not stop; it is shot down**, 117.5 m
  short of the route's first point and 14.0 s after the order (45.2 m and 17.3 s since the
  twenty-fifth round handed the Wizard its machine's step as its dt), its go walking every frame until
  then. Clan 1's three patrol warbots (`bl_m_01`, 749 a shot) empty the shield sectors facing them
  and take 493 of node 0's 1,500, and the two `23tower`s, 100 and 101 m from the route's point with
  a 350 m radar and a homing `fm_h_01` of 2,500, fire at 266 and 278 m; the first missile lands on an
  emptied sector. A dead unit stands where it died until it is deleted, which a trace of positions
  reads as a stop. A go answers 0 to an engagement while a stop or a patrol engages, so by the read
  the game's flyer is shot down too; no recording shows it. The engine was right
  ([34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).
- [x] ~~A flyer on C04 M02 that stays *landing* 66 m from the generator for about ten minutes~~ —
  **narrowed** 2026-12-18: it is clan 2's capturer, a `speed_c4` sent after generator 14, and
  **nothing in the read times out a walk in that does not arrive**: a capture search's landing ends
  only on a capture, the building's loss or a walk in refused (`Behavior.dll:0x10030362`,
  `0x1003098b`), and a unit test holds a landed flyer six metres short of its pod for ten minutes of
  takts, its landing flag standing. The missions branch reproduced a stall with the hero on the
  generator's pod, the flyer landing 5–7 m off from about 120 to 630 s. The scripts branch's base
  radius then took that away: generator 14, 479 from clan 2's centre, is its farthest building
  inside function 68's 600, so the radius is 579 and function 47 looks 80 past it, and the hero on
  the pod is inside. Clan 2 raises its base defence on him at weight 1 on its first takt and spends
  its one free bot on an `AI_LS_21`, out 67 s after the take and attacking him from 73 s, while the
  capture's lighter want, a paid `speed_c3` of 15.1 ore, waits at 0 for the 700 s of the run. With
  the hero on the pod only between clan 2's takts its flyer retakes the generator 8 times in 274 s,
  30 to 54 s apart. What held it 66 m out, at the contour's corner, three probes of 900–1,500 s did
  not reproduce ([31-packages](docs/31-packages.md#each-tick-slot-7-0x10030300--read)).
- [x] ~~What else a SuperAI made anew at a load starts from: its list, its base radius and its
  range~~ — closed 2026-12-18, read and measured, **the engine wrong and fixed**. The save's loader
  (`iron3d.dll:0x100a2bd0`) gives the world back at `0x100a2ff4` and reads the AI states last
  (`0x100a347a`); the landscape is the first record in all 6 saves, so the SuperAIs are made, and on a
  load started through slot 5 (`0x1006025b`–`0x100602a1`), before anything is filed, and `Init` runs
  again on an empty list, changing nothing the load does not bring back (the 58 scripts' `Init`
  calls functions 0, 15, 19, 31, 43, 51, 59, 68 and 69 alone). The list starts empty and is filed
  with what stands, buildings as event 2 (`0x100603cb`–`0x10060418`) and units as event 1
  (`0x10060531`–`0x1006058d`), an entry lost before the save gone. The base radius is written by no
  constructor, `ai.dll`'s debug heap filling it with `0xcd` (`0x1001ecf1`); all 9 calls of function
  68 are in `Init` and zero it, and each building filed takes it again. The range is 700, and `Init`
  sets it again from the same constants, as it does function 69's spread and function 43's store (all
  7 and 10 calls in `Init`). The AI state (slot 20, `0x10002400`) raises again only problems of code
  14, `PBM_BUILDING_INF_CAPTURE` (`0x1000214b`), all 14 of whose raises are in `Fort_Captured`, then
  the variables, the clock and the reservations; and the takt's deadline is the heap's fill, read as
  negative (`0x100017b0`), so the first takt runs at once. The engine had carried the list, the
  radius, the planner and the takt across; `Progression::built_anew` does all this now, and
  `a_load_builds_the_enemys_superai_anew_and_its_takt_runs_at_once` pins it. The refiled list keeps
  the engine's own order where the game's is the saved world's walk, a stand-in read since
  ([15-behaviour](docs/15-behaviour.md#what-else-a-superai-built-anew-starts-from--read-and-measured)).
- [x] ~~[M6] Function 40, where a clan's next mine goes~~ — closed 2026-12-18, read, **the engine
  wrong and fixed**. Its second pass (`ai.dll:0x1000d26e`–`0x1000d352`) looks at the mines of the
  clans its table holds hostile, measures the strength within 350 of each mine's own place, and
  answers the logical id of the least held, that strength in its third operand and x and y left
  alone; with none it answers `ERROR` and writes (0, 0). `PBM_MINE_NEEDED_Start` turns an id into a
  `PBM_BUILDING_CAPTURE` of that mine. The engine answered 0, which the handler took for a mine's
  id: on Single.02 both enemies raised a capture of object 0 at 0.551 s and gave no unit an order in
  the first 18 s. Both passes are answered now (`Answers::next_mine`), and the builders go to (2875,
  485) and (300, 2869) at the first takt
  (`single_02s_enemies_send_their_builders_to_the_free_lode_nearest_their_base`, which fails with
  function 40 unanswered). Only `scream` calls it, so only the free-play maps move, and Single.01's
  enemy never asks ([15-behaviour](docs/15-behaviour.md#the-place-list--read)).
- [x] ~~Whether the recorded game's `UNITS\UNITS\AI\` holds the ten `AI_*` designs~~ — closed
  2026-12-20, **answered as far as the install and the recordings go, negatively**: neither can say.
  The ranking without the `AI_*` files gives every kind recorded on C03 M02 and neither kind that is
  not, and in this install `AI_L1.dat` and `AI_L2.dat` are byte for byte `32_l1.dat` and `32_l2.dat`,
  the loader testing no name (`ai.dll:0x10010686`–`0x10010715`), all 79 files dated the copy's (narrowed
  2026-10-10). The twenty-ninth round looked at the one design screen the recordings hold, training
  mission 2 at 1:48–2:50, 16 frames: it names the parts, by name and code, and the design only by its
  class (*LFW-X Warrior*), showing no stored design, file or folder; units are named by class and
  count, so `AI_L1` and `32_l1` both read *LWW*. The same frames name the parts, *the control*. The
  engine draws as read, from this install's files
  ([15-behaviour](docs/15-behaviour.md#enm1s-builds-against-the-read--read-measured-and-not-explained)).
- [x] ~~What held C04 M02's capturer at its landing corner, 66 m from the generator, for about ten
  minutes~~ — closed 2026-12-20, **not reproduced**. Generator 14's twelve landing corners stand 58.1
  to 62.7 m from its centre, and from all twelve a way in is found for two of clan 2's SFW Warriors, so
  none is refused (2026-12-18). Played once more to its win by the winnable script, on medium, in
  release, with the local path's walk about a contour in, the mission was won at 1,613 s with five
  landings of 25.9, 27.9, 49.5, 8.6 and 18.3 s, none open at the win; the stall was seen once, on
  2026-12-13, on an engine since changed in the base's radius, the sub-areals and the walk
  ([31-packages](docs/31-packages.md#each-tick-slot-7-0x10030300--read)).

- [x] ~~What function 3, a clan's spare power, answers at the clan's first takt~~ (raised 2026-12-23
  from checking C04 M02 against a recording) — closed 2026-12-23: **the power of the whole briefing,
  against one step's needs**. A clan's `Init` starts its distributor's clock inside the mission's load
  (`ai.dll:0x10001af9`, `Behavior.dll:0x1001add4`–`0x1001ade8`), nothing steps it while the briefing
  plays (`iron3d.dll:0x1005ed78`), and the first step after, at the head of the first takt, is over all
  the time since, held to nothing (`Behavior.dll:0x1001adfd`–`0x1001ae24`). The control is the
  recording: *The Dead City*'s `Enm2` has ground units alone, where openparkan, whose first step was over
  no time, had it build seven small flyers by 64 s ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead
  City"", jCwaTHDE8RM). It corrects the seven SFW-X Warriors of
  [16-research](docs/16-research.md#what-function-41-does-for-a-clan--read-and-measured), which were
  openparkan's ([23-economy](docs/23-economy.md#how-often-and-where-it-settles--read-with-a-derived-settle-point)).

- [x] ~~What keeps TSW-6 by the bunker at the start of C01 M03~~ (raised 2026-12-24 from checking C01 M03
  against a recording) — closed the same day, read, measured and seen, **the engine wrong in two places: it
  is the bunker's own guard**. The sum behind every script figure of a place's strength
  (`ai.dll:0x10006130`) walks the areal record's units, at `+0xc` and `+0x10` (`0x100061ab`, `0x100061ca`),
  and never its buildings, at `+4` and `+8`. The control is function 35, which goes through the same slot
  (`ArealMap.dll:0x100012c0`), reads the other list (`0x1000c96d`) and ranks what it finds by the buildings'
  types. So `c1m3e` finds its Generator held by 0 at the first takt and sends it the four free warbots
  nearest, ids 10, 11, 12 and 17, and once they are there the bunker is the least guarded: it is asked for at
  74 to 112 s and its two spiders patrol 150 about it. openparkan counted the buildings, so the bunker held
  itself with 7,213 and was never asked for. *Measured* at 1:52 over 30 walk seeds, medium, the hero on the
  recording's way: TSW-6 within 250 m of the bunker in 27, and in none before; standing still, 28 and none.
  The recording has it 90 m off. **The line's two unknowns**: the hero's early kills do count, one of the
  bunker's pair taking TSW-4's or TSW-5's place in the 8 runs where both die; and the call for help has no
  part in it, the nearest hit being 497 m from TSW-6's post, and none of 30 with the call alone. The call is
  modelled now all the same, which ends that half of its stand-in: a unit that is hit, the hero too, calls
  its clan's warriors within 400, and each goes for the hostile warrior, builder or transport nearest it,
  never for a hero (`Behavior.dll:0x1000c260`, `0x10001120`). *Not established*: which side of the bunker
  its patrol has it on at 1:52, west in the recording and in 1 run of 30
  ([15-behaviour](docs/15-behaviour.md#what-a-place-is-held-by--read-measured-and-seen),
  [31-packages](docs/31-packages.md#the-call-for-help--read-measured-and-seen)).
- [x] ~~How far a gun tower fires.~~ — closed 2026-12-24 for the cannon towers, raised the same day from reading
  the call for help, and **the engine was wrong**. As read, a tower never holds a task: the factory of every
  interrupt refuses a unit whose live top is under 0.5 or whose flag `0x800` is clear (`Behavior.dll:0x10034510`),
  its first takt clears the flag (`0x100051b0`), and `AddOrder` refuses it by its battery. So it fires by its bar
  of 0.45, and the eight with `e_gun_fc_01` open at 266 m. *Seen* twice, on towers that **hold** their fire: on
  C01 M03 ("Part 1", 9_rcJkRzgZQ, 19:16 to 19:28) the second `12tower` has the hero in the open from 318 m to 267 for
  11 s and fires nothing, its first flash 254 m off; on C03 M03 ("Part 7", 9:14 to 9:34) a `33tower` has him 394 to
  282 m off for 18 s and is silent. Firing freely the first would have sent about five rounds by then, and by a
  warbot's 0.85 it would have waited for 146 m. The control is the same tower at the flyer, seconds before: a
  flash and a comet at 1150.3, 1152.8 and 1155.1. openparkan's took up fights and fired to 500 m. The missile and laser towers
  reach as far as their radar or the target picker lets them, 339 to 500 m, and the flame tower about 202; no
  recording tests those. **Two more things fell out of the same function**, both in the engine now and both queued
  to be seen: a go, an attack and a search fire freely only on a building, and an animal fires only at what it
  faces. *Coordinator re-read*: the fire control from its scores to its bar, the record's `+0x30`, the landscape's
  refusal of interface `0x10`, and the tower's 1155 to 1159.6 s frame by frame
  ([29-weapons](docs/29-weapons.md#how-far-a-gun-tower-fires--read-measured-and-seen),
  [31-packages](docs/31-packages.md#a-hit-pulls-a-unit-in--read)).
- [x] ~~What else holds the monster of C04 M02 back on its raids.~~ — closed 2026-12-27, both halves, raised 2026-12-23 and narrowed
  twice, and **the engine was wrong on two counts**. *The lean steers a machine the AI drives*: the Wizard writes the velocity in the frame the
  object is posed by, lean and all (`Wizard.dll:0x10001dc0`, `0x10003750`; the matrix `Control.dll:0x10015cab`–`0x10015d42` makes and
  `0x10005a85` hands on), and the step turns it back by the hull without it (`0x10014726`). So part of a climb or a dive comes out as speed
  ahead, which takes the monster over its fast anchor's 30 m/s and keeps it in the slow ones for 15.4 s of the first raid's way, not 10.1. *And a flyer's
  points stand over a scaled stone at its model's own size*: the height query scales a node's sphere and not its triangles
  (`AniMesh.dll:0x10015b60`, `0x10015ca0`), so `s_stone_12`, placed at 0.7, holds them up some 50 m past the edge one sees, where the engine's flyer dived.
  The bunker falls at 154.8 s at the median of 16 frame rates, 145.4 to 166.7, and the recording's at 155.8 ("Part 9", its flag on the map at 230.30 s of the video and gone
  in the next frame); the second raid's first leg takes 25.8 s at the median of 200 draws and the recording's 24.0. Neither will do alone: of 200 draws none
  comes within 1 s rms of the recording's marks without them, 1 with the points, none with the lean, 51 with both. **The controls**: the push-out's and the
  segment's visitors of the same mesh do scale (`0x1000e20b`, `0x10010e69`); Mission 03's transport keeps its round, 90.9 s against 90.7; the open 454 m keep their 16.3; and Part 3's L-2f is *seen* to
  bank, to 23° and back at 45° a second, the engine's to 22 and 47.5. The first raid's soundtrack was tried and tells nothing: 0.07 to 0.17 of a match, where a door
  has 0.97. *Left as it is*: 40 of 156 draws of the monster's open leg creep on past its first metres, where 8 did, and one flight does not tell how common that is; and the stone shoves the engine's
  flyer 3.9 m aside at the median, the recording's 11 to 12.
  *Coordinator re-read*: the two visitors and the push-out's, the posed matrix with its lean, the step's without, and the Wizard's two sites
  ([24-motion](docs/24-motion.md#the-lean-steers-a-driven-machine--read-measured-and-seen)).
- [x] ~~Why C03 M03's Light Tower waits for 121 m.~~ — closed 2026-12-27, raised 2026-12-24 from how far a gun tower fires, and
  **the engine was wrong, with every read of the score since 2026-09-13**: the AI's distance score has no height in it. The fight module
  stores the unit's height over its target at `[esp + 0x78]` (`Behavior.dll:0x10024381`) and 43 instructions on, with two arguments pushed,
  writes √3 times the target's speed across the line to `[esp + 0x80]` (`0x10024422`), the same slot. So a gun of a banded round
  holds off a target that crosses it, by 1 − √3 *s* ÷ *v*. *Seen* ("Part 7", SClHxo5ydjQ, 9:20.6 to 9:27.5): the hero runs at 11 to 16 m/s, now at
  the tower and now round it; his score passes 0.85 first at 567.02 s, and both muzzles flash on one frame at 567.33. With no such term it
  would have passed at 565.4 and with the height at 562.6. The controls: the module's own instructions run in an emulator on 200 made-up inputs
  agree to 6e-5; and C01 M03's tower is silent at 268 m under a flyer 15 m over it, which the height would have opened on at 276.
  openparkan's opened with the panel at 153 m and does at 124. 40 of the 62 guns with a round are scored by distance, 21 of them beams it makes
  nothing of; the other 19 are on 118 placed units and buildings in 19 missions. *Not looked at*: a second Light Tower a player walks up to.
  *Coordinator re-read*: the slot from its first store to the score, the velocity's own record, and what the call between them takes off the stack
  ([29-weapons](docs/29-weapons.md#how-far-a-gun-tower-fires--read-measured-and-seen)).
- [x] ~~Whether a recording shows the AI's two aims as read~~, the first of them — closed 2026-12-27, raised 2026-12-24 from
  re-reading the fire control for the towers. **A go, an attack and a search fire freely only on a building: seen, three times.** A silence
  longer than the longest wait a gun can draw cannot happen under free fire, and another gun of the same unit firing meanwhile shows it has its
  target and its line. C04 M01's monster, which `c4m1p.scr` orders to attack, comes in twice on a target that hardly moves ("Part 8",
  Q5lESz4E-dw, 3:32.0 to 3:37.4 and 4:22.0 to 4:28.6), from 205 m to 54: it fires its plasma from 178 and 188 m and no rocket, whose bar is 54 m,
  over 3.2 and 4 s ~~on a wait of 2 at the most~~ with no wait at all (corrected 2026-12-28: a magazine of −1 is read unsigned). C01 M03's SWW-2 holds its launchers from 170 m to 73 for 4 s on 3.33, its machine gun firing, and
  C04 M01's Transformer from 156 m to 66 for 6.6 s on ~~2~~ none, its flames and cannon firing. **The controls**: the monster's launchers do fire, at 36 and 40 m;
  and with free fire put back the engine's three send their first rocket from 147 to 200 m on every draw that fights. That the last two are attacking is
  *inferred*, from the task they take up in openparkan. The engine was right. **The second aim is not told apart**: C03 M02's small spider ("Part 6",
  2:20 to 3:16) does hold its spit while it faces away, for up to 13.4 s, but its round has a seeker of 0.8 rad, and its gun's own gate holds it past
  45.8° with the 31.8° or without. **Looking for it found a fault beside it, and the engine was wrong there**: a pass of the fight module that finds no target ends before the turret and
  the guns are touched (`Behavior.dll:0x100249fe`), and only its reset takes a target back (`0x10025107`). openparkan took it at every such pass, and a
  spider's held order went off untargeted as its walk paused, up to 176° from the hero. What is left of the two ~~is queued~~ closed 2026-12-28, below.
  *Coordinator re-read*: the pass's end, the idle animal's, the reset and the one other setter, which only a playback reaches; and looked at the monster's first way in
  ([29-weapons](docs/29-weapons.md#the-two-aims-set-against-the-recordings--seen-measured-and-read)).
- [x] ~~Whether a recording shows the rest of the AI's aims~~, an animal's 31.8°, free fire on a building, and a turret on a lost
  target — closed 2026-12-28, raised 2026-12-24, with every recording on hand now looked through: **two are seen, and the third is in none.**
  - **An animal fires only at what it faces: seen, twice over.** Five medusas under the hero's steady beam from 197 m and more spit first after 1.3 to 2.8 s, or not
    in 4.3 ("The Arrival", GOg6Dy_K-F8, 4:55.8 and 5:10.7; "Outflanking Maneuver", 1X-DyyPw0_w, 1:30.2, 1:36.9 and 1:42.3), where a gun not asked to face spits 0.2 s after
    the hit; and of 18 spits whose way can be told none leaves more than about 31° off him. C03 M02's large spider spits nothing for 8.7 s ("Part 6.5", 9SBZOCWv_vE, 9:40.0 to
    9:48.7) with its enemy 56° to 64° off its nose, where its gun alone would go every 2.83 s and its round's seeker of 3.0 rad holds nothing. **The control** is its own
    spits at 10:35.0 and 10:38.1. The edge at 31.8° (`Behavior.dll:0x10024f3f`) stays *read*, the recordings putting it between 31° and 56°.
  - **A turret stays on a target its unit has lost: seen.** A wingman's MTW-1 walks for 50 s with its turret on an enemy 906 to 1,117 m off, its radar's reach 350 ("Part 4.5",
    C9kZR__WpIQ, 8:11.5 to 9:01.5): 6° rms over 26 readings against 124° for one put back ahead and 35° for one held to the hull; an MWW-2 does it at 441 to 849 m ("Part 4", 30:13 to 30:49).
    **The controls**: the same reading before it had fought gives 0, +3, −2 and +5° off ahead, and a target that dies is let go. Whether it follows the target or the place it was last seen ~~is queued~~ closed 2026-12-28, below: the target.
  - **Free fire on a building: in no recording, for want of looking.** The map has an enemy on C03 M02's bridge in 19 passages and the deck is in view in none; C02 M04's energy bridge
    is crossed four times, by the player alone. The control is a wingman's rocket, plain from over 200 m. The rule stays *read*.

  The engine was right on all three. **It was wrong on two things beside them, and both reach most missions.** *A gun with no magazine waits for nothing*: the module reads the −1 as an unsigned number
  (`0x1001b561`–`0x1001b571`), where the engine had it wait 0.5 to 2 s on top of its stroke and its interval. Training Mission 2's medusa (VUOXXTEuxeQ, 3:21.45 to 3:30.6) spits 12 times 0.83 s apart. 258 of the 551
  guns the missions place are such, on 162 of 268 units and buildings in 27 missions of 29. *And ~~an unguided gun has no range gate on the first target its unit takes~~* (*corrected* later the same day, below: a building's has none, and a unit's has): the turret is handed it (`0x10024b1b`) before it is
  put in `0x400` (`0x10024c51`), and the relink gives such a gun none (`Control.dll:0x10028164`); the same medusa spits from 285 m to 200 with a round that reaches 200. The lead is reckoned from the target's
  velocity less the unit's own (`0x100287fe`–`0x10028830`), which the docs had not; the engine does not lead yet (the README's M8).
  *Coordinator re-read*: the −1's load, the two hand-overs in their order, the relink, and the target's setter, which does nothing on the same target and part; and looked at the medusa's spits, at the spider's silence, where a
  ball of fire turned out to be a second warbot's, and at its easy-level patrol in `c3m2p`
  ([29-weapons](docs/29-weapons.md#the-two-aims-set-against-the-recordings--seen-measured-and-read)).
- [x] ~~Whether a turret whose unit has lost its target follows the target itself or the place it was last in reach.~~ — closed 2026-12-28, raised the same day from the
  AI's aims: **the target itself, live and led.** A turret holds an id and a node (`+0x94`, `+0x98`), and asks that object for its place and its velocity at every takt (`Control.dll:0x10028640`).
  Four stores write the pair and seven calls of 116 at the slot's offset hand it one, all modules swept; and nothing in the turret, the fire control or the radar module keeps a place. The game's own
  code, both takts joined in an emulator, keeps the point under 0.1 mm off the target's led place for 400 takts off the radar's list, up to 371 m from the last place on it. **The control** is 200 takts
  on the list, the same. *The recordings favour it and settle nothing*: a passage that would tell wants 25° between the two places with the unit on the target panel, and none is in Parts 1 to 3, 4.5, 5 and 7 to 10, nor in Part 4 from
  27:00; Part 9 has the angle from 12:30 to 16:20 and shows none of the three units. *Left out of the queue*: the two stretches of Part 4 named for it could not be fitted, and the read does not need them.
  **The engine followed the live target already, and let it go wrongly.** A dead one, or one whose held part was destroyed, was still traced, and now the turret goes back ahead (`0x100286c4`, `0x1002871e`, `0x1002763b`); so does one let go by
  the player or shut down (`Behavior.dll:0x10025070`), and the hero aboard a bot is followed with it. **The fire control picks a target every 1.98 to 2.94 s** (`0x10024092`), where the engine picked at every takt, so a unit
  turns on a new enemy about 1.2 s later in the mean.
  **It overturns the round before's range rule.** A *unit's* turret is not in `0x200` at its first target: its record's bind lets it go to the AI, which resets the fight module and leaves the turret in `0x400` (`iron3d.dll:0x10074d8d`,
  `Behavior.dll:0x1002519e`), so its unguided guns have their range from the first target; only a *building's* have not. The medusa that had borne the old rule out spits past 200 m because no follower takes its gun, so
  that it never has a target at all (19 guns of 1,034). C02 M01's flamers, 170 m, sent 22 flames in 12 s at a hero 205 m off, and send none. And the medusas' first spits, 1.3 to 2.8 s after a hit, say nothing of their facing by
  themselves, the timer being enough; the one with none in 4.3 s, the silence of 6 s and the spits' own ways still do.
  *Coordinator re-read*: the reset, its condition, the setter and the relink, the timer's words, and the bind, whose test is of the number of the *computer* that made the object, so that it lets every unit go in single play, the
  enemy's among them ([29-weapons](docs/29-weapons.md#when-a-turret-lets-its-target-go--read)).

## Mission progression

[34-progression](docs/34-progression.md#not-established)

- [x] ~~The clock unit that times route reports~~ — closed 2026-09-18: **game milliseconds**, so a
  takt comes 1984 to 4916 ms after the last. The takt's argument is the parameter of
  `MBehaviour::SendMsg`'s message 1, which the game itself names `NEW_GAME_TAKT`; `Terrain.dll`
  handles the same message with the same parameter and spends it against
  `CAtmData::GetTimeDiffInSec() × 1000` (`0x10070134`, `0x100701d2`). It is the *game* clock, not
  the wall's — `World3D.dll` exports `PauseGameTime`/`ResumeGameTime`, and `Behavior.dll` imports no
  clock at all. **`rand8` is the low byte of `Behavior.dll`'s own `rand()`** (`0x1004ce3c`, the CRT
  LCG), whose state at `0x10063c1c` is **1** in the shipped file and is written by nothing but the
  generator — no `srand` ever runs, so it is one deterministic stream, whose first draws are 41, 35,
  190 and 132 (recomputed here from the LCG). **The first takt runs at once**: the timer record's
  next-run dword starts at 0 and the scheduler fires on a 0. The engine was wrong on all three;
  fixed and tested ([34-progression](docs/34-progression.md)).
- [x] ~~How a destroyed or captured unit leaves function 31's list~~ — closed 2026-09-18 as a
  **negative with its control: it never does** — **wrong, corrected 2026-12-05**: nothing erases or
  clears an entry, but the clan's own takt marks a dead or captured object's entry lost and writes
  −1 into its id, which function 31 skips (the entry below). As read on 2026-09-18: `ai.dll` names offset `0x8c` in 135 instructions; of
  the calls that follow one directly, 99 are `operator[]` and 23 the count, and the one insert
  (`0x10002da0`, add-if-absent) has exactly two call sites, slot 4's events 1 and 2. **There is no
  erase and no clear**, and the only write of −1 to a record's id is the constructor's
  object-not-found path, which slot 4 then refuses to insert. The control is that the same sweep
  does find these records' task slot `+0x14` cleared, at four named addresses. A **capture** files
  the object with the *new* clan's SuperAI as event 2 (`iron3d.dll:0x10032fd0`) and tells the old
  clan nothing, so it is counted by both. The engine declines to copy this — it still takes a
  destroyed unit off the count and moves a captured one — under a stand-in that now says plainly
  what the game does and why, since counting every object a clan was ever told about would leave
  several missions' objectives unreachable, which has not been watched in the game
  ([34-progression](docs/34-progression.md)).
- [x] ~~Where message text is drawn, and for how long~~ — this line was **stale**: the doc has
  answered it since M9. The message box stands at x 230, y 0, width 182 on the 640 × 480 screen
  (moving to x 374, y 352 in view state 2), holds at most six lines, and each frame deletes it once
  **20 seconds** have passed since it was made (`0x1007f4f0`); in the recording, two boxes that no
  later message replaced left 19.75 s and 20.0 s after their text appeared. Confirmed by the
  coordinator 2026-09-18 ([35-hud](docs/35-hud.md#the-message-box--read-and-measured)).
- [x] ~~What `info_system` changes on screen~~ — **stale** too, and answered in the same section: it
  makes the message kind 4 rather than 3, and the kind picks the box's header out of the table at
  `0x1007f9a0` — string 6214 *from: Information assistant* instead of 3057 *from: Training
  assistant*. Nothing else about the box changes
  ([35-hud](docs/35-hud.md#the-message-box--read-and-measured)).
- [x] ~~What follows `MISSION_COMPLETE`, and what leads to the next mission~~ — closed 2026-09-18:
  **nothing auto-advances; the player does.** Both shell branches parse the path of the mission just
  played and stop there — the campaign branch (`0x10009c10`) takes the mission's two digits less one
  and the campaign's as they stand, the single branch (`0x10009f40`) the mission's less one — and
  those are the **list positions of what was just played**. Neither adds one, neither writes the
  parameter block, and each posts shell events to the screen `+0x54` names, which case 2 has just
  set to the main menu. **`dispatcher.ini` is progress, not order**: the order is the directory
  numbering, walked when a list opens (campaigns from 0, missions from 1, each stopping at the first
  index whose `descr` will not open), while the record's `+0x18` is *complete* and `+0x19`
  *available*, and `[COMMON] ALL_AVAILABLE` unlocks everything. *Measured*: the install's file is
  **935 bytes with one `[COMPLETE]`, 21 keys all 1 and no `[COMMON]`**, and six campaigns of
  4/4/4/4/2/2 with no gaps (checked here independently); all 34 directories the enumerators walk
  carry a one-line `descr`. The same read settles the rest of the paragraph: **mode 3 is the
  auto-demo** and **mode 4 the training campaign** (`0x1005c748`–`0x1005c766`), and **game message
  3** is `World3D.dll`'s network layer on `DPSYS_SESSIONLOST` or a failed send. The engine has no
  shell, so its row stays, reworded ([34-progression](docs/34-progression.md)).
- [x] ~~Whether the hero reports its route from inside a boarded bot~~ — **stale**, closed
  2026-09-30: it does, and [39-boarding](docs/39-boarding.md#boarding--read) already has it *read*
  and *seen*: the game frame keeps the hero's object on the bot, at its x and its y less its node
  sphere's radius, so its route report follows the bot (engine since `a29793a`). Seen again in "Let's
  Play - Parkan: Iron Strategy, Part 3": C02 Mission 02's *"Reach the last marker left by Ballen"*
  completes at 19:25 with the hero aboard the LFW-2 over the last buoy, having been told *"Risk
  area! Landing impossible."* at 19:23; the engine completes it the same way.
- [x] ~~The ambient variations' schedule~~ — closed 2026-09-18: **one every 10 to 19 seconds, from
  the first frame.** Each frame the game asks `services.dll`'s `ITimer` for the seconds since its
  stamp and, once that exceeds the wait, restamps, draws a new wait of **10 + `rand()` % 10**
  seconds and plays one variation (`iron3d.dll:0x1005eb49`); both stamp and wait start at 0, so the
  first frame plays one. Only the pause byte and state word 3 gate it, so the variations play during
  a briefing too, which closes [21-briefing](docs/21-briefing.md)'s line with it. The list is the
  `DEFAULT_` one when the mission gathered no `DAY_`/`NIGHT_` name, else picked by a day/night flag,
  and the index is drawn by the same pair of 16-bit words as the motion jitter, redrawn while it
  equals the last — so **a variation never repeats immediately**. *Measured* over all 29
  `mission.cfg`: every one names a type-5 theme with exactly one `THEME` and a type-4 variation
  list; **171 variation lines binding 170 names**, 2 to 13 each; 17 use `DAY_`/`NIGHT_` and 12
  `DEFAULT_`, none both; three themes serve all 29. The odd line is **`Single.02`, which writes
  `DAY_VARIATION1` twice** — `atm_bees.wav` then `atm_bird2.wav` — and the loader's
  `std::map::operator[]` keeps the later, so `atm_bees` is built and dropped and never plays in that
  mission; it is the only repeated key in the 29. Implemented and tested
  ([34-progression](docs/34-progression.md), [20-resources](docs/20-resources.md)).
- [x] ~~A failure on the hero's death~~ — **stale**: the game fails the mission itself when the
  player's clan's hero (`Type` `0x1020000`) is lost, driven or not, putting the view on it first
  (`0x100a4e50`) and then failing (`iron3d.dll:0x10075619`), after which the panel reads *"MISSION
  FAILED..."*. `CLAN_HERO_KILLED` does nothing in this build and Mission 01's script never fails,
  which is what had kept the line open. Confirmed by the coordinator 2026-09-18
  ([34-progression](docs/34-progression.md#after-the-outcome--read-and-measured)).
- [x] ~~What `OBJECTIVE_PROGRESS` does~~ — raised and closed 2026-10-01, **read** and **seen**:
  it puts an objective whose state is not 0 back to 0, open, with no string, no voice and no
  completion test (`iron3d.dll:0x10060e44`–`0x10060e5c`). The callback's switch (table
  `0x10061038`) sends kinds 3, 4 and 5 to cases that all work the objective record's `+0xc`
  through `0x1006b440` and `0x1006b450`. Read alongside it: `OBJECTIVE_COMPLETE` completes only an
  objective at state 0, so a failed one stays failed; and `OBJECTIVE_FAILED`, on one not failed
  already, shows string 5041 with no voice and sets −1 (`0x10060f8c`, `0x10060ffd`), where the
  engine had changed no state. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 6"
  (-yNnsqudMzw). C03 M02's generators objective completes at 53:57. Nothing shows as Enemy 2
  retakes its generator, and *"Objective is completed"* shows again when the player takes it back
  (59:17). Its bonus "Part 6.5" (9SBZOCWv_vE) does the same at 24:35 and 32:21. Implemented and
  tested, and the engine README's stand-in row went with it
  ([34-progression](docs/34-progression.md#objectives-and-the-end-of-a-mission--read-and-measured)).
- [x] ~~[M6] What takes a destroyed or captured object off its clan's SuperAI list~~ — closed
  2026-12-05, read, what is left queued, and **the 2026-09-18 answer above was wrong**: the clan's
  own takt takes it off. Slot 3 (`ai.dll:0x10001780`) calls `0x10005910` on the clan's brain at
  `0x1000182d`, before any handler runs; that walk hands each entry whose id is not −1 (`0x1000593f`)
  to `0x10003e40`, which looks the object up by id (the clan's areal map slot 7) and reads its owner
  word (slot 17), and an object gone or now another clan's (`0x10003e64`) makes the entry **lost**
  (`0x10003fc0`): its mind freed (`0x10006530`), its problem left (`0x10004010`), and −1 written into
  both its id and its type (`0x10003ffc`–`0x10004003`). Functions 31 and 34 skip an id of −1
  (`0x1000c408`, `0x10009cd2`). A dead object, reading 65534, leaves its clan's count at that clan's
  first takt after the death, at most 8 s on; a captured one leaves the old clan's at its next takt,
  the taker counting it at once — a building by event 2 (`iron3d.dll:0x10032ffa`), a neutral unit
  the hero's Enter takes by event 1 (`0x1007204d`). The old sweep missed the store because it sits in
  a record method entered with the record as `this`, the walk reaching the list as the brain's
  `+0x10` and not the SuperAI's `+0x8c`, a trap docs/09 now names. The engine dropped an object at
  once; its lists are walked at the head of each clan's takt, and seven install tests that asserted
  the immediate drop now play on to that takt, each first holding the object counted. *Coordinator
  re-read*: the two stores of −1 and the walk's `jmp` into the lost routine
  ([34-progression](docs/34-progression.md#what-takes-an-object-off-the-clans-own-takt--read)).
- [x] ~~[M12] Function 15's answer: whether the unit takes the order (1) or refuses it (0)~~ — closed
  2026-12-05, read and measured, what is left queued, the engine wrong in part: **the order lands
  inside the call, and the answer is the unit's `AddOrder`.** The handler calls `MBehaviour::AddOrder`
  (`Behavior.dll:0x10004a90`) at `ai.dll:0x100086d4` and answers 1 for anything but 0
  (`0x100086d7`–`0x100086f0`); it answers 5 where no object answers the id (`0x10008376`), 0 for a
  by-name build that finds no design (`0x10008692`), and 0 at the player-gate before any operand is
  read (`0x1000809c`). `AddOrder` refuses a non-building without its leave to be ordered (`0x800`) or
  failing a float test not followed (`0x10004aef`), and otherwise answers `MakeNewOrder`'s: 0 when a
  start at once fails, 1 when the order is queued. *Measured*: of 236 calls 21 keep the answer and
  all 21 test it, in 9 scripts — 9 builds, 6 captures, 2 builder orders, 4 raid attacks; the 85 calls
  of function 28 keep none; `c1m3e` tests `== 0` and the first raid `!= 0`, so both take 5 for taken.
  The engine answered 1 for any known id; it now answers 0 for an idle factory's build with no free
  mind, a started build holding one until the next takt as function 49 counts minds live
  (`0x1000db7e`), and 0 for a task that will not take its target
  ([34-progression](docs/34-progression.md#what-the-scripts-ask--read-and-measured-1)).
- [x] ~~What the behaviour does with the message 6 it sends itself~~ — closed 2026-12-18, read and
  measured, **the engine right: no script can see it.** It is no message to itself. It goes through the
  behaviour's notifier (slot 51, `Behavior.dll:0x1000d580`) to the clan's SuperAI (slot 18) and to
  `iron3d.dll`'s callback 5 (`0x1007e730`). The SuperAI's dispatcher writes the unit's id into
  `dCurrentSender` before anything else (`ai.dll:0x10005d7c`) and runs no handler for event 6 (its table
  entry at `0x10005e34`); the callback acts only on 2 and `0x104`. *Measured* over the 58 scripts: the
  variable's value is read only in `Fort_Captured`, 23 calls in 14 scripts, each straight after its own
  write, and `c2m3e`'s three switches in `PBM_BASE_DEFENCE_Start` take its index, not its value. The
  engine sends none and says why, and `openparkan verify` checks the readers
  ([34-progression](docs/34-progression.md#what-message-6-does--read-and-measured)).
- [x] ~~[M6] What takes a dead unit off the route lists function 32 reads~~ — closed 2026-12-18, read,
  **the engine wrong and fixed: its deletion.** `DeleteGameObject` runs the object's delete
  (`World3D.dll:0x1000888e`), whose destructor releases the behaviour (`AniMesh.dll:0x100011de`); the
  release calls the system areal map's slot 16 (`Behavior.dll:0x100057fd`), and slot 16 calls slot 18
  with no position (`ArealMap.dll:0x10020e3c`–`0x10020e42`), which takes the id out of every list and
  adds it to none. Function 32 asks only whether the id is on the list, so a script finds a dead unit in
  its route until it is deleted, its controller's 92 ms after its death. The control: of
  `ArealMap.dll`'s 24 accesses to `+0x98`, those on the system areal map are its constructor, its
  destructor, slots 29 to 33 and slot 18, and the sweep finds the report's own removal (`0x1001fbaa`).
  The engine took a unit off at its destruction and now does at its deletion; that can move C03 M02
  (`c3m2p`'s objective 2 on the neutral transformer in route 0), C03 M03 (`c3m3p`'s latch on the enemy
  walkers) and Mission 04 (`tut4_pl2`)
  ([34-progression](docs/34-progression.md#what-takes-a-dead-unit-off-a-route--read)).
- [x] ~~[M12] What `AddOrder`'s float test refuses, and the engine handing function 15's order over
  after the handler's run where the game hands it inside the call~~ — closed 2026-12-18, read and
  measured, **the engine wrong and fixed**, two refusals read and not built. The test asks the unit's
  device manager for value 2, its batteries' capacity, and refuses 0 or less
  (`Behavior.dll:0x10004af8`–`0x10004b15`). Only a battery of capacity −1 gives that, so it refuses
  **every Tiny Tower** from the start, 17 of the 374 robot designs, all on `R_B_06`, and 28 of the 267
  placed robots; animals carry the same battery and are let through first (`0x10004ae8`). *Measured*: of
  the 72 calls to function 15 in the scripts of the seven missions that place one, 54 name a literal id
  and none a Tiny Tower's, and the other 18 are picks by functions 13 and 14 that cannot select one;
  function 28's groups can hold them, in `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1`, and `openparkan verify`
  now checks both. The engine refuses them at the call, and the progression holds an order that starts
  at once at the head of its unit's list from the call on, so a second build to an idle factory in one
  run is queued and answers 1 without a mind, where the engine answered 0 or took a second mind. Still
  answering 1 where the game answers 0, read and not built: a unit without its leave to be ordered
  (`0x800`), and a factory that refuses the design it draws. *Coordinator re-read*: the ask for value 2
  and the `fcomp` against 0
  ([34-progression](docs/34-progression.md#addorders-float-test-refuses-a-tiny-tower--read-and-measured)).
- [x] ~~[M6] Which flag the ambient variations' day and night lists are picked by~~ — closed
  2026-12-18, read and measured, **the engine wrong and fixed.** The level's `+0xae4` is the atmosphere,
  class 7; its interface 3 is the `+0x130` sub-object, whose slot 6 (`Terrain.dll:0x10070710`) answers
  night when no `SUN` body is up, or when the first body's main light colour (`+0x84`) is no longer
  than 1.1, the lamps' own test. *Measured* over the 17 missions with `DAY_` and `NIGHT_` variations,
  each second of one sky cycle: 69,583 of 107,640 s are night as read, against 58,662 by the engine's no
  celestial body up; of the 10,921 between, 6,023 have the moon up and 4,898 a dim sun, and only C01 M01
  never differs. The engine asks the read's test now. *Coordinator re-read*: the colour's length against
  1.1 at `0x10070747` ([34-progression](docs/34-progression.md#ambient-sound--read-and-measured)).
- [x] ~~[M6] The order the resource manager looks a sound's name up in, when two descriptors bind
  it~~ — closed 2026-12-18, read, a **negative with its control**: the engine's order was the other way
  about, and nothing shipped turns on it. Sound descriptors, types 4, 5 and 7, go on one list in the
  order they are read (`services.dll:0x10009c1a`), and slot 6 (`0x1000a520`) takes the first that binds
  the name; `ui/game_resources.cfg` is read (`iron3d.dll:0x1005c887`) before the mission's `mission.cfg`
  (`0x1005f7fd`), so the game's own names are asked first. *Measured*: the missions' sound descriptors
  bind 415 names, none of them bound by `ui/game_resources.cfg` too, nor twice in its own file; the
  control, `ui/game_resources.cfg` and `ui/menu_resources.cfg` bind 3 names both, to the same members.
  The engine asks `ui/game_resources.cfg` first now, and only the sound types. Whether a name's match
  ignores case is queued ([20-resources](docs/20-resources.md#type--five-values-one-of-them-borrowed),
  [34-progression](docs/34-progression.md#messages--read-and-measured)).
- [x] ~~[M20] How strings 6170 and 6223 are put together for a message heard before~~ — closed
  2026-12-18, read, **the engine wrong and fixed: they are not put together.** They are the history
  record's two texts: 6170 is the box's body, and 6223 with the help key filled in (`0x1009541e`) its
  white footer (`0x1007fb24`–`0x1007fb3b`), a box with a footer standing a line taller. The header is
  the message's own, the training or information assistant (`0x10095510`), not the System, and the help
  screen's history gets no line for it (`0x1007f314`). The engine's box has a footer now, and the repeat
  carries its message's sender and is not kept in the history
  ([34-progression](docs/34-progression.md#messages--read-and-measured)).
- [x] ~~[M10] Which keys do anything while a briefing plays, state 5, besides Esc~~ — closed
  2026-12-18, read, **the engine right**, what a mouse button does queued. No key reaches the hero's
  table: `UpdateManualEventsList` is called only in view states 1, 3 and 6, and not under the pause byte
  (`iron3d.dll:0x100a0e42`–`0x100a0e6a`, the import's one caller), and the bindings' lookup returns at
  once in state 5 (`0x10071c21`). The game's key-down listener (`0x10070db0`) ends the briefing on Esc
  (`0x10070e75`) and takes Pause and drops it (`0x1007109b`); its digits act only in view states 1 and 3,
  and Scroll Lock only with `DEBUG_KEYS_ON`, which the install does not set. The character and Alt
  handlers want a lost mission, a command view or `DEBUG_KEYS_ON`, and the other five listeners act only
  while they are up. *Coordinator re-read*: the state word against 5 at `0x10071c21`
  ([21-briefing](docs/21-briefing.md#when-it-runs--read)).
- [x] ~~[M20] The help screen's *Controls* page: where a command's key stands beside it, and what the
  list under *FREQUENTLY USED KEYS* holds~~ — closed 2026-12-18, read, **the engine wrong and fixed**,
  but for the four sets. The pair's own draw (`iron3d.dll:0x1006c250`) puts the key 250 right of its
  command (`0x1006c2c5`), at x 265, both a line and a pixel down the pair's 1.5 step
  (`0x1006c27a`–`0x1006c2a6`). The list holds three pairs from `addition.man`
  (`0x10068a34`–`0x10068a86`): 749 *Help screen on/off*, 748 *Game menu on/off* and 731 *Mission
  objectives on/off*, on F1, F3 and F12, then three blanks, the 6210 line in `0xffe6e6e6` and four
  blanks. The four sets list every binding of `ui_hero`, `ui_bots`, `ui_hq` and `ui_other.man` in file
  order, each with its key alone, and four yellow blanks after. The engine stood its keys at x 330 under
  the saving line alone; it has the read's now, but keeps its own *Customize controls* sets, a stand-in
  read since. *Coordinator re-read*: the `add ecx, 0xfa` at `0x1006c2c5`
  ([35-hud](docs/35-hud.md#the-help-screen--read)).
- [x] ~~[M10] What a mouse button does while a briefing plays, state 5~~ — closed 2026-12-18,
  read, **nothing, and the engine right**. The left press goes to the interface's handler
  (`iron3d.dll:0x1008d690`), which swallows it while the objectives screen is up (`+0x592`,
  `0x1008d6ef`), and it is up through every briefing, opened at `0x1005e117` before the level loads at
  `0x1005e194`; the right press goes to the right button's handler (`0x1008fb00`), which finds no
  band, pick mode, selection or open map to act on; the right release and the wheel answer 0. The
  STAND-IN in `main.rs` and the M10 row go ([21-briefing](docs/21-briefing.md#not-established)).
- [x] ~~Whether the resource manager's match of a name ignores case~~ — closed 2026-12-18, read and
  measured: **it does not**, and the toolkit and the engine were wrong and are fixed. Every map the
  manager keeps compares two names byte for byte, `repe cmpsb` over the shorter and then their
  lengths (`services.dll:0x1000ec70`, the maps' less-than, all 106 of its callers, and `0x1000ed20`),
  and nothing changes a name's case on its way in; only the loader's own words, `desc`, `type`,
  `library` and `libtype`, and `desc`'s value against `resource`, go through `_stricmp`. It decides
  nothing in the install: the 751 bindings bind 315 names, none two a case apart, and 916 values in
  the `.cfg` files and 66 strings in `iron3d.dll` name one exactly as it is bound. *The control*:
  the one string in a binary that matches only ignoring case, `iron3d.dll`'s `splash`, is found, a
  key of `ui/shell_ctrls.cfg` and no name asked. The toolkit and the engine had matched exactly and
  then, failing that, ignoring case; both match exactly now, and `verify` pins the compares and the
  count ([20-resources](docs/20-resources.md#what-this-does-not-say)).
  *Coordinator re-read*: the `repe cmpsb` at `0x1000ec9c` and its 106 callers.

## Files and formats

[17-saves](docs/17-saves.md#not-established), [16-research](docs/16-research.md#what-is-not-read-here),
[19-descriptions](docs/19-descriptions.md#what-is-not-read-here), [18-vocabulary](docs/18-vocabulary.md),
[21-briefing](docs/21-briefing.md#not-established), [06](docs/06-open-questions.md), [22-settings](docs/22-settings.md),
[12-rsli](docs/12-rsli.md#not-resolved)

- [x] ~~[M5] How the game turns a string's characters into the font's glyph indices~~ — closed
  2026-09-20, **and the engine was wrong**. **The game does not map characters at all**: `Ngi32.dll`'s
  text-out (`0x10010e40`) loads each string byte zero-extended and indexes the 256 records at
  `font+0x38` by it, and the width routine does the same. **Nothing is ever replaced by `?`**, which the
  stand-in had guessed. The one transformation is a 256-entry `int16` table at **`0x10036e50`**, applied
  only while the font's flag at `+0x104c` is 1, and it is **Windows-1251 → CP866** — *re-read and
  round-tripped by the coordinator through Python's own codecs: **0 disagreements** across 0xC0–0xFF
  plus Ё/ё, and **190 of 256** entries are the identity.* The constructor sets the flag and
  `services.dll` clears it on every font it makes. *Measured*: the nine `ui/font.lib` fonts draw **79**
  glyphs above 0x7f while `sys.lib`'s and `gamefont.rlb`'s draw **64** and **56**; and of **24740**
  strings in 112 shipped text resources **none** carries a byte above 0x7f, this being the English
  release ([12-rsli](docs/12-rsli.md)).
- [x] ~~[M5] How tall a glyph is drawn, how far apart lines are, and how far the pen moves after a
  glyph~~ — closed 2026-09-20 for the glyph and the pen, **narrowed for the spacing**, and **the engine
  was wrong on the pen**. The header's four words are the metrics, copied into the font object *out of
  order*: the fixed-pitch cell, the glyph **height**, that height in texture coordinates, and **what the
  pen adds after every glyph's advance**. *Re-measured by the coordinator over every font the archives
  hold*: the pen extra is **1 on all of them**, and the texture-coordinate height × the atlas height is
  **exactly height + 1** on all of them (8, 10, 12, 13, 16, 20, and 18 on `gamefont.rlb`'s) — which is
  also the atlas's row pitch, so the font is drawn **one texel to the pixel**. The pen therefore moves
  **advance + 1**, and the engine had been moving it by the advance alone, overlapping glyphs by a
  pixel. **A premise of an earlier round is corrected**: the recording measurement that justified the
  old row was **miscalibrated** — it assumed `mf_640` at 640 × 480 where the recording is **1024 ×
  768**; refitting against `gf_1024` places all twelve runs of "TSW-1 Warrior" to within **0.56 px**
  with `advance + 1`, while the advance alone is out by up to 4 px. **Line spacing is not the font's**:
  the routine draws one line at the y its caller names, and that is the one row left standing
  ([12-rsli](docs/12-rsli.md)).
- [x] ~~[M5] How the game draws its font: its 8-bit blend table and the text's colour~~ — closed
  2026-09-20, **and the engine was wrong**. Text draws through **phase 8**, whose state record sets
  stage 0 colour to **`MODULATE(TEXTURE, DIFFUSE)`**, stage 0 alpha to the texture's, point filtering
  and no mip, and the alpha test on at `GREATEREQUAL` against reference 1 — **so the run's colour
  multiplies the atlas, it does not replace it**, and the key is the atlas's own alpha. All eleven fonts
  set `0x1000000` in their `Texm` header's `+0x14`, the alpha-surface bit, where **palette index 0 is
  cleared to alpha 0** and 1–255 made opaque; an atlas uses 2 to 5 indices, 0 always its corner, so 7 of
  the 11 draw a white body and a shadow a quarter as bright. Nothing converts out of display space.
  **And the `Ipol` blend table is dead**: it is the 8-bit renderer's, and **79 of `Ngi32`'s 145 exports
  are stubs** folded onto fourteen addresses — `vrtTextOut` is a bare `ret 0x18` — against the control
  that `rsOpenLib`, `rsLoadFast`, `rsLoad` and `rsGetInfo` are real and the Direct3D texture loader
  calls them. A negative worth its own line came with it: **nothing in the install opens `gamefont.rlb`,
  and nothing opens `sprites.lib`** — the byte strings occur in no file, against the control that every
  one of the other twenty archives' names does occur somewhere. The game's on-screen text is
  `ui/font.lib`'s nine ([12-rsli](docs/12-rsli.md)).
- [x] ~~What `iron3d.dll:0x1008a690` does with a part's derived number, and what else reads a part's
  `Type`.~~ — closed 2026-09-20: it is a **leaf of compares** turning the record into a **part category
  0–7, or −1**, and the number is a **jump-table index and nothing else**. Kind 9 sub 32 → 0, sub 33 →
  1; kind 8 by its *second* sub-kind (`BLD`→5, `TUR`/`UPG`/`DEF`→1, `RDR`→2); kind 12 → 2; kind 11
  `BRN` → 6, `ARM` → 7; kind 10 → 4; the tail at `0x1008a761`–`0x1008a770` gives 3 for any other device
  and −1 for the rest — so **a building is filed by its branch**, a bunker's turret fitting as a turret
  and a tower's radar as a gun. The only two askers are fitting (`0x100519e0`, bound `cmp eax, 6`) and
  unfitting (`0x10053a50`, `cmp eax, 7`), and two consequences fall out: category 0 and −1 both fall
  past the fit bound, so **clicking a chassis once a project exists does nothing**, and on the unfit
  side 0 and 5 both reach `0x10053b00`, which **throws the whole project away**. **Who reads the
  derived `Type`**: six call sites in three functions, *all three the designer's* — the unit box title,
  the takt's Accept, the unit writer — and **nothing else reaches it**, a negative whose control is that
  the same raw scan does find `Terrain.dll:0x1007ed40` and `0x10080550` in the vtables the docs say
  they sit in. *Measured*: all **29** trees carry the same 395 parts and the same split — 27 chassis,
  74 turrets, 67 guns, 104 devices, 58 clips, 34 buildings, 6 brains, 24 armours — with exactly **one**
  uncategorised (`R_H_01`, the hero target) and **293 of the 395** deriving `Type` 0. The engine was
  already right for the range it covers ([16-research](docs/16-research.md),
  [38-designs](docs/38-designs.md)).
- [x] ~~Which of the `bb`/`bl`/`bm`/`bp`/`br`/`ba`/`bf`/`bt` building prefixes is which~~ — closed
  2026-09-18, and **they are not buildings**. All 61 records under those prefixes are `BULL` records —
  rounds — with their meshes in `weapon.rlb`, and none is placed in any mission. `b` is the tag's own
  letter and the second letter is the weapon family: bullet, laser, missile, plasma rifle, rocket, animal,
  flamer, taser, each settled by what fires it, by the trail effect its controller plays and by its
  flight ([18-vocabulary](docs/18-vocabulary.md)).
- [x] ~~Briefings: what game mode 4 is, how a briefing is skipped (`WaitForClick`), and the spline's
  curve.~~ — closed 2026-09-20, **and it overturns a premise of [21-briefing](docs/21-briefing.md)**.
  The queue had conflated two things: the 8 × 8 table at `0x10104b18` is the interface's *view* mode
  stack, while **game mode is the first word of the shell's parameter block**, split into
  `+0xe4`/`+0xe5`/`+0xe6` at `0x1005c748`–`0x1005c766`. Its five modes are 0 no game, 1 a single
  mission, 2 multiplayer, 3 the attract-mode demo, and **4 a mission of campaign 0** — computed from
  the chosen campaign's index in five branchless instructions at `0x1000386e`–`0x1000387c` (`neg` ·
  `sbb` · `and 0xfffffffd` · `add 4`), giving **4 for index 0 and 1 otherwise**; *re-read by the
  coordinator* off a continuous decode from the handler's entry. Campaign 0 is `CAMPAIGN.00`, *Tara.
  The Home Base* — **the training campaign**. *Measured* from the other side: the two messages the game
  asks for itself in mode 4 (22, 100) are each defined in exactly one of the install's 16
  `messages.cfg`, both in `CAMPAIGN.00`. **The premise corrected**: the byte the briefing tests before
  running at all (`0x100a29e5`) is **mode 3, the demo — not a saved game being loaded**, which the doc
  said; with it set the set-up overwrites the mission directory with `missions\autodemo.00\`, so the
  demo plays with no briefing. **`WaitForClick`** closes as a negative with its control: the name
  occurs in exactly one of the 22 binaries and its only four references are inside the waypoint loader,
  which parses it *identically* to `WaitForTime` from the same function — and `WaitForTime`'s slot **is**
  read by the dwell, so this build loads the value and never reads it. The spline was already closed
  and is confirmed: a **cubic Hermite** over `EdgeTime` ([21-briefing](docs/21-briefing.md)).
- [x] ~~What `TRF1`'s directory flag does beyond the debug warning.~~ — this line was **stale**,
  caught by the coordinator's own check rather than spent on an agent: it is already **narrowed** where
  it stands in [16-research](docs/16-research.md) to marking a tree as carrying debugging information,
  whose one reader found is the warning `FULL_RESEARCH_TREE` silences, and **no shipped archive sets
  it** — near enough a settled negative that an agent's time went to the briefings instead.
- [x] ~~[M5] Where a caller of text-out puts the next line: the font gives its height and the
  routine draws one line~~ (a stand-in row with no line here) — closed 2026-11-10, read, measured
  and seen, **and the engine was wrong.** Text-out draws one line and the GUI server calls it once a
  line (`services.dll:0x10001dce`); a control that stacks lines asks the font's slot `+0x0c`, which
  answers header word 1 (`Ngi32.dll:0x10010d50`), **one less than the glyph cell**, and adds a
  constant of its own. Of the **36** calls of that shape in `iron3d.dll`, 5 step by height + 1, the
  cell — the briefing's subtitles, the research box's descendants, the designer's hint and two more;
  7 by height + 2 — the message box, the unit lines, the factory panel, the outcome panel, the part
  box, a 17-line list and the debug overlay; 1 by 1.5 × the height, a `MENU_FONT` list; 13 place one
  line or a box; and 10 are not followed. The control is the two sites already read, the message
  box's + 2 (`0x1007ff32`) and the briefing's + 1 (`0x10031763`), both found, so the search tells +
  1 from + 2. The objectives screen and the wingman panel step by fixed figures and ask no font.
  *Seen*: the message box's and the unit box's lines are 8 apart at 1024 × 768, round((11 + 2) ÷
  1.6), where the cell would give 9. The engine took the font's height for the cell, so its stacked
  lines stood a pixel too far apart in seven controls and two boxes stood a pixel too tall;
  `GameFont::height()` is header word 1 now, each control adds its read constant, and the stand-in
  row is gone. The ten not followed, and the rows the engine still centres by the cell, are queued
  ([12-rsli](docs/12-rsli.md#where-a-caller-puts-the-next-line--read-and-measured)).
- [x] ~~Saves: the clan word before each mind list; the 24-byte records; the AI state's layout, which
  of its 2000 bytes are fixed; whether a mind list's ids are logical ids~~ — closed 2026-12-18, read
  and measured over the install's saves, four of the line's five parts, **and the AI state's 2000
  bytes found to be no state at all**. The clan word is how many units the clan has named, the
  level's `+0x734 + 0x68 i` (written at `iron3d.dll:0x100a1767`, `0x100a1770`), which every unit
  named raises and takes its number from (`0x10075eb2`) and the loader puts back
  (`0x100a3101`): on all 20 clans it is at least the clan's placed units and its minds, on 17 exactly
  the placed units and those joined since. A mind list holds logical ids: a claim writes the
  behaviour's slot 12 (`ArealMap.dll:0x10015f1a`), and the load looks each up through slot 21 of the
  level's `+0xae8` (`iron3d.dll:0x100a3135`); 32 of the 58 are ids the mission placed, 30 of them in
  the same clan, where read as world serials 9 of 58 match a unit, *the control*. The 24-byte records
  are the mineral lodes, written by the level's `+0x700` member (`0x10081990`): all 6 are their
  mission's lodes by x, y and amount, z 0 and type `0x10001000`, and the 4 saves of missions without
  lodes hold none. The AI state's writer adds `0x14 + 0x7d0` to the size it allocates
  (`ai.dll:0x10002232`, `0x10002252`) and never writes those 2020 bytes; `ai.dll` links the debug
  heap, which fills new memory with `0xCD` (`0x1001ecf1`), and all 2020 are `0xCD` in all 20 states.
  The written part is four counts and the entries between them. `openparkan/save.py` reads the lodes
  and the AI state, and five checks re-derive it; the fifth part, the chunks, is narrowed and stays
  queued ([17-saves](docs/17-saves.md#the-clan-word-and-the-mind-lists--read-and-measured),
  [17-saves](docs/17-saves.md#the-mineral-lodes--read-and-measured),
  [17-saves](docs/17-saves.md#the-ai-state--read-and-measured)).
- [x] ~~What the words behind `objects.dlb`'s `A` and `N` are, and why twelve clip-less guns carry `A4`
  and `A5`~~ — closed 2026-12-18, **negatively, with a control**: nothing the install holds grades
  them, the words having been found unrecoverable on 2026-09-18. Eleven of the twelve are their
  clip-fed twin in every file but one, sharing `guns.rlb`'s mesh, textures and control points and
  every firing value but the magazine, −1 on all twelve, ten of the eleven firing the same round; and
  all eleven carry another grade than their twin, +1 on seven and +2, +3 and +4 on three. The six
  launchers share one damage table under three grades. No property is a function onto the twelve
  grades — the own size letter, the round's letter, the sub-kind, the mark, the barrels, the tech
  level — and no firing or round figure rises or falls with the grade; the same test finds the
  known rules, the round's letter grading the 40 other round-firing guns, builders aside, and the
  own letter all 275 parts that are not armament, *the control*. The game never reads the token
  ([19-descriptions](docs/19-descriptions.md#what-is-not-read-here)).
- [x] ~~What the landscape, camera and atmosphere component constructors read~~ — closed 2026-12-18,
  read, mostly where it already stood. `CLandscape` (`Terrain.dll:0x100166a0`) reads all nine of
  `Land.msh`'s streams through the library's slot 8, panicking on its own when the microtexture's
  `0x12` is missing (`0x1001742c`–`0x10017c98`), `1.wea` and `2.wea` as two wears and `Land.map`
  through `CreateSystemArealMap` (`0x10017369`), and makes an effect manager; `CCamera`
  (`0x100839c0`) reads no file, its mode being its name; `CAtmosphere` (`0x1006ec30`) reads
  `sky.ske` and `sky.wea` and makes its own light, material and effect managers. 22-settings indexes
  where each is written, and strikes its stale *what a shader component is*, which 10-sky reads. The
  landscape's collision manager, its 3D sound and its own light manager (`0x10017253`) are queued
  ([22-settings](docs/22-settings.md#what-the-three-constructors-read--read-and-where-it-is-written)).
- [x] ~~The ten text-out callers not followed, and the rows that centre a line~~ — closed
  2026-12-18, read, measured and *seen*, **and the engine wrong**. The ten are placed: of the 36
  calls that ask the font's height and draw, 6 step their lines by the cell, 7 by the height and 2, 1
  by 1.5 heights, 1 by a per-cent of the height, and 21 place one line or a box. Twelve centre a line
  in a row by the font's height, half the row's height less the height truncated, times sy, rounded:
  the text box's and the bar's pens (`iron3d.dll:0x1009a02e`, `0x1009a452`), the shell's seven row
  draws, the designer's load row and name field, and a network game's score table. Every compound
  piece is 19 high, 33 of 39 and the other six frame parts, which puts the words 6 units down at 640,
  800 and 1024 alike, where the engine took the cell's middle, 5; training mission 1's frame at 150 s
  puts the weapons list's ink on rows 10–19 and 38–47, which 6 fits and 5 and 7 do not. The engine
  now stands every 19-high row's words by `Ink::piece_down` — the weapons list, the wingmen, the
  commander, the factory, the research box, the map, the help tabs and the game menu — the
  designer's load rows 7 down at x 320 less half the width truncated, its name field rounded to even,
  the save slot's caret a cell high (`0x100661d0`), and the shell's `text_at` the game's figure where
  its font is drawn at scale 1, 8 px at 1024 × 768 where it drew 10. Two tests that failed before pin
  it. Its remainder, the text box rounding across to even where the engine truncates, is queued
  ([12-rsli](docs/12-rsli.md#where-a-line-stands-in-a-row--read-measured-and-seen)).
- [x] ~~What the landscape does with the managers its constructor makes: its collision manager, its
  3D sound and its own light manager (`Terrain.dll:0x10017253`)~~ — closed 2026-12-20, read, **the
  engine right**. The collision manager (`+0x7bf0`, `CreateCollManager`, answering `0x203`) is the
  world's: a collision object joins the first ancestor that answers `0x203` (`Control.dll:0x1001fe40`),
  the landscape is the tree's root, and the takt steps it between its two broadcasts
  (`World3D.dll:0x10006c87`–`0x10006cb8`). The 3D sound (`+0x7bf8`, `niGet3DSound`, `Ngi32.dll`'s
  export 306) makes a sound object (`+0x7bf4`) handed out as `0x109`, and the light manager (`+0x7bfc`)
  is handed out as `0xe`; an effect manager binds its owner's `0xe` and `0x109` (`Effect.dll:0x10003fcc`,
  `0x10003fdb`), so lightning's flash and thunder go through the landscape's own. Methods on the
  landscape's `+4` interface read each field four bytes lower; so read, `Initialize` hands message 4 to
  the areal map, the collision manager, the effect manager, the sound object and the light manager
  (`0x1001fd08`–`0x1001fd88`), which puts the light manager on the shade's list every gather walks
  (`0x1007ffa0`, the shade's slot 10). The engine already runs the world's and each building's
  collision passes, lights and plays lightning, and needs none of it as a manager of its own
  ([22-settings](docs/22-settings.md#what-the-landscape-does-with-its-other-managers--read)).
- [x] ~~What the word after `data.tma`'s map path was for — it marks the free-play maps, but
  `Single.02` disagrees with every reading~~ — closed 2026-12-20, **as what the files cannot answer**.
  Nothing reads it (closed 2026-09-18, with a control). The network game's map list
  (`iron3d.dll:0x1000e360`, through `0x10022220`) builds only `missions/multi.NN` and reads
  `max_players_qty` from a `multiplayer` object that only the six Multi missions' `mission.cfg`
  carry, for 2, 2, 2, 2, 3 and 4 players, so the game takes `Single.01` for a single mission; and over
  19 counts of each `data.tma`, the 256 rules of one threshold agree with the word on at most 28 of 29
  missions, the best, *more than one player clan*, broken by `Single.01`
  ([04-missions](docs/04-missions.md#datatma)).
- [x] ~~Which of the engine's centred rows are the game's text box, which rounds its words' place
  across to even, and which its bar, which truncates~~ — closed 2026-12-20, read, **the engine wrong
  and fixed**. All 16 callers of the text box (`iron3d.dll:0x10099f60`) round half the room left over
  to even, through `fistp` under the processor's rounding to nearest (`0x1009a07f`–`0x1009a08b`), and
  all 12 of the bar truncate, `cdq` and `sar` (`0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`);
  the gauges, the panels and the designer's prompts centre their own words and round the whole place
  to even. Of the engine's sites, 11 now take `Ink::boxed`, 11 `Ink::barred` and 8 a rounding
  `Ink::centred`, one, why a save failed, being the engine's own text; the radar's range figure, which
  rounded away from zero, and the designer's hint, which floored, are fixed too. Mission 01's missile
  rounds, `"   4"`, stand at 582 where they stood at 581
  ([12-rsli](docs/12-rsli.md#where-a-row-puts-its-words-across--read-and-measured)).
  *Coordinator re-read*: the halving, `fistp` and the `cdq`/`sar` at `0x1009a07f`–`0x1009a0a2`.
- [x] ~~[M12] What the fields of a save's chunks left unnamed hold~~ — closed 2026-12-20, read and
  measured over the six saves; the engine, which loads none of the game's, untouched. A behaviour's
  logic data is five words: one nothing writes, the kind of copy, 3 for a save on 100 of 100, the
  logical id and Type, and the clan, slot 17's answer, the control chunk's owner word on 100 of 100
  (`Behavior.dll:0x100094d0`, `0x10009290`); its order record is a word nothing writes and the
  316-byte packet its giver built (`0x100099b5`, `0x10013fd5`), an `ORDER_` number on all 41, and its
  resource record a word nothing writes and the ore property `0x2000100`, its most and what it holds,
  `Mine_MaxOre`, `Storage_MaxOre` or `Transport_MaxOre` on all 17 holders. A control chunk's tail opens
  on the batteries' fill, the device manager's figure 1 (`Control.dll:0x1002b410`), rebuilt from the
  saved levels and capacities to 1e-5 on 100 of 100 and `0x00000001` on the 84 rounds and scenery
  without a battery, then the request code `+0x1ac`, 0 on 184. A component head's `+0x50` is its state
  and `+0x4c` its level (`0x10021f70`, `0x10022040`), every state a `CIS_` value or 5, the detect
  shields alone holding INFRARED, 57 of 57. The game's load gives each behaviour's orders again from
  the start through `AddOrder` and drops orders 7, 18 and 24 (`0x10004f94`–`0x10004fc7`), where the
  engine's keeps every task. What reads an order packet's `+8` is queued
  ([17-saves](docs/17-saves.md#every-word-of-the-behaviours-chunks--read-and-measured)).
  *Coordinator re-read*: the order records' copy at `0x100099b5`.
- [x] ~~**What reads an order packet's `+8`**~~ — closed 2026-12-23, read, **the engine right and the
  earlier search begun too late**: the behaviour's slot 45 (`Behavior.dll:0x10005560`), which takes a
  done order off the list and first compares it with 2 (`0x1000557d`). On 2 it files the packet in a list
  of its own, `+0xa24`, which each takt gives the unit again (`0x10004fe1`–`0x10005014`) and nothing
  empties, so it looks unfinished (*derived*). Nothing sets it: a packet is built in 59 places, 27 in
  `iron3d.dll`, 8 in `ai.dll`, 20 in `Behavior.dll` and 4 in `ArealMap.dll`, and each leaves 0. The
  task's copy at `+0x28` is written 20 times and never read, over the 300 functions a task reaches;
  *the control*, the same 300 read `+0x24` beside it 15 times
  ([31-packages](docs/31-packages.md#what-an-orders-8-asks--read)).
  *Coordinator re-read*: the compare, the giving again and every reference to `+0xa24`.
- [x] ~~**How C01 M02's briefing leaves its stop 5**~~ — closed 2026-12-23, read and measured, **the
  engine wrong and fixed, a misreading of ours**: the second term of a spline's end tangent
  (`iron3d.dll:0x10030a10`) was taken to reach the stop after, and is the destination's own camera less
  the spline's end (`0x10030acb`, `0x10030c6f`), which are one point, so it is 0. A `continuous` stop left
  by a spline is arrived at along the edge into it, at that edge's length over both edges' times, and one
  left by a `linear` edge at rest. Edge 5 then starts at (55.7, −80.6, 17.5) where the fit to Part 1 gave
  (55.1, −85.9, 25.5), and its eye is 2.66 m rms from the 138 recorded where it was 65.0. Of the 89
  splines 40 move, by 1.6 to 83.6 m, in 14 missions. C02 M04's stop 12 in Part 4 agrees to 0–1 px where it
  was 1 to 7 off; *the control*, an edge the correction leaves alone, correlates the same either way. The
  other 12 missions' are not set against their recordings
  (`c01_m02s_briefing_leaves_its_stop_5_along_the_way_it_came_as_the_recordings_eye_does`)
  ([21-briefing](docs/21-briefing.md#against-the-recording--measured)).
  *Coordinator re-read*: both functions, and the stop's index they share.

## Mission 02, *The Constructor*

Added on 2026-09-15 against `4f3a16e`, after the Outpost island's landing was fixed in M14.
Audited on 2026-09-21 against `72c72aa` for lines already answered: of 27 open, 2 were stale
outright and 7 more stale in part; 19 closed, 8 narrowed or partly answered.
Worked on 2026-09-22 as the eighth round, against `0715e11`: of the 9 still open, 7 closed and
2 narrowed, with 4 new lines for what the answers left.
Worked again on 2026-12-15 as the nineteenth round, against `aee5268`: of the 7 still open, 5
closed and 2 narrowed.
Worked a third time on 2026-12-15 as the twentieth round, against `a8d63ef`: the 3 still open
closed, and the section left the queue.
[34-progression](docs/34-progression.md#not-established), [36-factory](docs/36-factory.md#not-established),
[37-designer](docs/37-designer.md#not-established), [38-designs](docs/38-designs.md#not-established),
[39-boarding](docs/39-boarding.md#not-established), [24-motion](docs/24-motion.md#not-established),
[31-packages](docs/31-packages.md#not-established)

**Where the engine is weaker than the game**

- [x] ~~The Large Factory's front door: its hall way does not lead to the pod, so the engine's way in is the west side door, which the recording's hero takes.~~ — closed 2026-09-21, and **stale in part**: the west door is the game's own way in for a walker, not a workaround. What joins a hall way's groups was already read — each exit is linked at cost 1 to the walkable areal under it (`ArealMap.dll:0x1002363f`), and all nine of the Large Factory's exits stand over walkable areals on Tut_2. Counting all 85 links, gated ones included, the hall way is still three groups and three lone vertices (18, 19, 20), and the front group never reaches the pod. The four gated links — 69–60, 60–46, 68–64, 64–41 — are all flyer-only and all inside the interior group, so a walker reaches the pod from exit 67 alone, through `i21`. **The engine was wrong** in a way the old premise hid: its route search ignored the gates, so a walker from the east could be routed in over 69's flyer-only links; walkers now drop flyer-only links and everyone drops shut ones ([24-motion](docs/24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- [x] ~~The chimney smoke is orange where the recording's plumes are black~~ — closed in M14: an effect sprite takes its material entry's cell as a mesh batch does, and plays its track from its own start, so a puff leaves the chimney on `fire_smoke`'s first, orange cells and is on its later, black ones a quarter of a second on. Its plume's size went with it: a stream's particle walks and grows in metres, which the recording's 29 m over the chimney and 31 m across measure, where the control points' 2.6-long axes had made it 130 and 78. What a sprite's material starts from, and that the effect draw takes the entry's cell at all, are still stand-ins ([07-objects](docs/07-objects.md#how-a-material-reaches-the-device--read-and-measured)).
- [x] ~~[M14] When `AniMesh.dll` works an agent's sphere and its node sphere out again (`0x10009510`), at which pose, and who sends a part's removal in play~~ — closed 2026-09-22, a **negative with its control**: **no unit in play loses a part from its list**. The removal `0x10003c40` has one caller, the agent's `IGameObject` slot 13 (`0x10001370`) on message 6 with sub-code 20. A stack-aware read of all 376 calls through `+0x34` in the 18 shipped binaries finds five that pass 6/20, all `iron3d.dll`'s designer taking a part off its own project model (`0x10053bab`, `0x10053c2e`, `0x10053c94`, `0x100540ff`, `0x100543ba`); the same sweep finds the 7 part loads (6/`0x80000020`) — the designer's five, `Behavior.dll:0x1001ce5b` and `ArealMap.dll:0x10014cab` — and 21 sends of 6/7. Each forwarder was followed and passes other codes. A destroyed part is knocked off and hidden, and the agent keeps it. **The engine was right**, its spheres worked out once at rest; the M14 row is gone ([24-motion](docs/24-motion.md#finding-the-ground--read)).
- [x] ~~The minds: the recording's factory shows the hero holding one of the player's two, the same question as Mission 04's which unit holds none.~~ — closed 2026-09-21; it had been inferred from the recording's figure, and is now **read**. The mission loader places the kind-1 list with create flag 8 unless the game is the auto-demo (`0x100774d1`), and `ArealMap.dll`'s create takes a free mind for every non-building with that flag (`0x100152ba`) and writes the new object's id into it (`0x10015f24`); with none free the unit is not made at all. All 296 placed robots are kind 1, the 37 heroes among them, so **the hero holds a mind**. A unit the hero's Enter takes holds none — `Capture` writes no mind (`Behavior.dll:0x10009051`) — which **settles Mission 04's line** below. Control: the same search finds the factory's claim (`0x1001e0e0`) and reservation (`0x1002a348`). The engine was right ([23-economy](docs/23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
- [x] ~~[M12] What holds the game's medusas low when the walker stands their points 30 to 80 m over a
  flyer's, and whether the recording's *"flying high"* from 195 s holds up frame by frame~~ — closed
  2026-12-15, *seen*, measured and read: **nothing holds them low, and the engine was wrong**. The
  Mission 02 recording (`VUOXXTEuxeQ`), measured frame by frame at the camera's 1.3 rad (631 pixels a
  radian), has both medusas against the sky 10.9° to 14.2° over the highest ground under them from
  196.0 to 199.0 s, before the hero's first shot (the autocannon at 499 since 100 s, the first laser at
  200.5 s). The target panel reads the farther at 229 m at 203.5 s, the hero having run at it at 50 km/h
  since 193 s, so it stood at least 42 m over the ground under it (32 m even at a 60° field of view);
  at 203.5 s the targeted one is 13.2° over all the sky the HUD leaves in its column, at least 50 m. The
  *"dark dome low over the valley floor"* at 193 to 194.5 s is still there at 224.5 s, after the last
  medusa's panel emptied at 222 s: a tree. The coordinator looked at 197 and 203.5 s. **What lets a
  medusa climb is read**: its hover plans only at an anchor (`Control.dll:0x100051c8`), states 0 and 23
  of a 24-state cycle of 166.7 ms, one every 3.83 s; the planner tests the control's `+0x1c8`
  (`0x100051ef`), the body's `+0x14`, which the body's step holds to the live top speed in place
  (`0x100153cb`, `0x100158e7`–`0x100158f2`), 2 across, 13 forward and 2 up on `a_a_l3.ctl`. So the
  climb always fits a moving box, and the forward speed fits while the first segment ramps from 0.1 to
  10 m/s: a steep leg to the walker's 45 to 95 m ramps slowly and is caught, a level one passes 10 m/s
  2.4 s in. The stand-in that kept an animal's points at the walk's own height, on the player's account,
  is dropped, and with it the animals' exemption from the off-track replan, which tests no Type
  (`Behavior.dll:0x1003c80a`–`0x1003c8d5`, `0x1003f41b`–`0x1003f435`; the control, `0x10040f52`, does).
  Mission 02's medusas now stand 25 and 40 m over the ground at 60 s and 31 and 48 at 120 s, pinned by
  an install test that fails on the old tree at 10.4 and 14.3. The heights first went to every animal,
  the height call having no `CanFly` test; the merged tree's suite failed five tests on the walking
  ones, and a walking animal keeps every walker's 15 over the ground, a stand-in, queued. *Corrected
  2026-12-15 by the twenty-first round*: the 15 did not free C02 M03's tushkans, only held them longer
  before they stood, at 252, 953 and 391 s over 25 minutes; the height is not what holds them
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured),
  [24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [x] ~~[M12] Why a medusa off its clan's pasture flies there once a fight is over, and not before~~ —
  closed 2026-12-15 for the engine, *traced*: **neither walk is different; each is a draw**, its start
  inside the ramp window before the hover's next anchor or not. Traced on `aee5268` on C01 M02, the
  first, level walk's anchor at 3.83 s found 10.2 m/s forward and held the hover, 4 m in 45 s; the next
  was caught at 52.8 s at 4.75 m/s and flew; the walk after the fight was found at 74.4 s at 10.3
  forward, −0.7 across and −1.1 up, and held. At `9d6784a` the same probe holds both, its first anchor
  finding an unclamped 14.4 m/s climb, the clamp being read since: nothing in that commit tells the two
  walks apart. As read both go to the pasture (`Behavior.dll:0x1002cba0`), and with the walker's
  heights the medusa flies its 500 m there in about a minute, ending 82 m up. No recording shows a
  fought medusa leave: `GOg6Dy_K-F8`'s is fought at 308 to 314 s, 246 m closing to 219, and dies at
  314.5 s; Part 1's is targeted at 433 to 458 s and never fought. Shown this, **the player chose the
  read** on 2026-12-15: a medusa off its pasture flies there unprovoked, over the 2026-09-22 memory of
  medusas staying in one place, and the engine does so
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).

**The factory screen and production**

- [x] ~~What puts the capture and the factory screen on one frame.~~ — closed 2026-09-21, **stale**: read in docs/27 on 2026-09-14 (`a30258c`), the day before the line was queued. The pod's callback (`0x10061050`) calls the ownership change (`0x100a48a0`), whose every branch shows System line 5039, makes the factory record (`0x100a4c02`) and joins at `0x100a4e1e` to end in the opening `0x10062630` (`0x100a4e2d`), so the line, the record and mode 5 come out of one building tick. The engine's `pod_fired` already did all of it in one call ([27-ownership](docs/27-ownership.md#capture--read), [36-factory](docs/36-factory.md#how-the-screen-opens--read)).
- [x] ~~[M11] How the cursor is shown in view mode 5 (the engine: the system's cursor), and the fill colour the resource rows hand their bar (the engine: the weapons list's).~~ — closed 2026-09-21. **The cursor is ARROW, drawn as command mode draws it**: mode 5's case of the screens' draw sets the cursor-shown byte `0x1010b5c8` (`0x1008d4f1`) and raises the system's cursor only when the display's slot 12 answers (`0x1008d508`); the frame then runs the chooser (`0x10058710` at `0x10060c95`), whose pick answers kind 0 in view state 1 and over the designer (`0x1008daa4`–`0x1008dae5`), so the state is 1. `0x100a4fc0`, the line's lead, is the mouse filter's zoom, not the cursor. **The engine was wrong** and now draws ARROW's software strip last. **The fill is the weapons list's**, picked by the bar primitive from the percentage alone (`0x1009a530`–`0x1009a54c`), so the engine was right; the same read found the factory's progress bar is handed its percentage and fills to it (`0x10097709`–`0x1009772f`), which the engine never drew and now does ([36-factory](docs/36-factory.md#the-cursor-in-mode-5--read), [the resource rows](docs/36-factory.md#the-resource-rows)).
- [x] ~~Whether the designer pauses the world (the level's flag bit 8), and whether the `Mission` handler runs while a building's screen or the designer is up (the pause byte `+0xe8`).~~ — closed 2026-09-21: **nothing pauses**. The designer's 9 goes to the level's `+0`, the view the world is drawn from (`0x100a4fb2`), which is `Terrain.dll`'s `CCamera` flag word `+0x164`; `CCamera::Render` tests the 8 twice and skips the world's passes (`0x100845e5`, `0x100846fb`). So bit 8 draws no world behind the designer. The pause byte `+0xe8` has two writers in `iron3d.dll`, the constructor (`0x1005c512`) and the setter `0x1005f620`, whose five calls are the Pause toggle, Esc, the help screen and a widget's show slot, none on mode 5's path or the designer's — control: the same scan finds the setter's own store (`0x1005f630`) — so the `Mission` handler runs. The engine was right; the 9 also replaces infrared's `0x20`, so the engine now puts the hero's night sight out when the designer opens ([36-factory](docs/36-factory.md#the-designer-does-not-pause-the-world--read)).
- [x] ~~What handing the hero back does to it while the screen is up, and whether the player's keys still move it.~~ — closed 2026-09-21: **nothing moves it**. The hand-back sends (6, 7, 0), the Wizard's AI mode (`Wizard.dll:0x10001ced`), in which the manual manager that runs the key rows is never updated (`0x10001ca2`); the 0→5 transition then sets the unit's own group word to 3 (`0x10064480`), so its AI does not follow its path either, and clears the keyboard (`0x10064452`). The engine was right ([36-factory](docs/36-factory.md#what-the-hero-does-while-the-screen-is-up--read)).
- [x] ~~The Wizard's heading curve (`Wizard.dll:0x10003d80`), which sets the heading a new bot ends its escape with, and the height a flyer's walk points are given.~~ — closed 2026-09-22. **The heights**: the trajectory builder (`Behavior.dll:0x1003a480`) cuts a flyer's leg into ⌊d⌋/20 points across the ground (`0x1003a5ea`; a walker's divisor is 7777, so never), and `0x10040f20` stands each 15 over the ground routine's answer (the float at `0x10059974`) — an animal's 30 and up to 50 more. The ground routine (`0x100146b0`) looks down for buildings, trees and stones first and answers their top face **plus 100** (`0x100148a5`), then the landscape. The walk to a point (`0x10001960`, 28 call sites, migrate's and the escape's among them) and the global path's waypoints ask for it (place word `+0x14` = 0). **The curve** is a second Hermite cubic from the machine to the point, leaving along the hull's forward axis and arriving along the point's heading, which the walker writes as the point's velocity (`0x1003a7f9`); the Wizard faces its tangent at t + dt, or a straight blend with flag bit 0 (`0x1000335d`). **The engine was wrong**: `FLY_NEAR_LAND` and the M8 height row are gone, the Wizard samples the read curve, and Mission 02's escape now climbs 115 m over the Large Factory's roof instead of being pushed onto it; a new install test fails on the old stand-in (18 m over the roof). One small stand-in stays: the sample is held at a segment's end ([24-motion](docs/24-motion.md#the-heading-curve--read), [A flyer's walk points](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [x] ~~What commander pages 1–4 and 6–8 show from first person.~~ — closed 2026-09-21, **stale in substance**: what those pages show is docs/41's ("The pages"). What was left is which are ever up from first person, and it is only 4 and 5: only the pods turn the page in mode 5 (`0x10062723`, `0x1006276a`), the column's buttons work in modes 3 and 4 alone (`0x1008439b`) and the page keys in mode 3 (`0x10071782`), and none of the other 40 calls of the page setter was found turning a page in mode 5. The engine was right ([41-commander](docs/41-commander.md#the-pages--read)).

**The warbot designer**

- [x] ~~[M11] That the factory record's `+0x30`, the grade the chassis page is taken over, is the building's size class.~~ — closed 2026-09-21: the writer is found. `iron3d.dll:0x1007e3c0`, slot 3 of the base record's vtable `0x100e6548`, is called first by the building record's bind (`0x10032d69`) and the unit record's (`0x10074d68`) and by nothing else; it asks the object's interface `0x10` slot 26 for `0x201` and stores the first dword at `+0x30` (`0x1007e538`–`0x1007e549`, checked). `MBehaviour` answers with `+0x960`, the size class, a building's from the fourth letter of its root name (`Behavior.dll:0x1000cee0`: l 2, m 3, b 4, e 5). *Measured*: the 28 placed factories are 16 `fr_b_plant` (4), 2 `fr_m_plant` (3) and 10 `fr_l_plant` (2). The engine was right; the same bind answers the unit record's `+0x30`, docs/31's old line ([38-designs](docs/38-designs.md#the-catalogue--read-and-measured)).
- [x] ~~[M11] The part box: `Epower`, the properties behind `regener`, `capacity`, `throughput`, `shotnum` and `blast`, and the formatter that prints one decimal whatever the template asks.~~ — closed 2026-09-21; `regener` was **stale**, component query `0x1100` in docs/26 (`577891e`) before the line was queued. The row draw `0x1006ea50` pushes the constant `"%6.1f"` (`0x10104d98`, its one reference at `0x1006eb5e`, checked) and never reads the template's width or decimals. `Epower` is query `0x1200`, a class-5 engine's power × its value 0 × its condition — LEng1's 4.5 × 0.7 prints the recording's 3.1; `capacity` the sum of every battery's value 0 (property 113); `throughput` device 0's power (property 164); `shotnum` the magazine (query `0x800`), printed as a float; `blast` the gun's `+0x178`, filled from its round's `0xa5` — node 0's `.exp` radius raised by how far each other node's blast reaches. *Measured* over 58 clips: 14 direct-hit rounds print 1.0, the winged SSMs 60.7 and 45.5; no tree names `Adfactor` or `product`. **The engine was wrong** on `Epower`, `shotnum`, `blast` and the columns' right edges (x+125 and x+128, not 120 and 123), and is fixed ([38-designs](docs/38-designs.md#a-parts-box--read)).
- [x] ~~[M11] What the turret fit does to guns on a turret it replaces, and the gun fit to a clip on a gun it replaces.~~ — closed 2026-09-21: **neither fit is ever given a filled socket**. The takt adds a turret or a gun only into an empty row (`0x100509ba`, `0x10050a0e`), and to change a part the player takes it off first: a turret's removal (`0x10053df0`) takes its radar, deflector and each gun with it through `0x10053a50`, and a gun's (`0x10054210`) its clip. The engine behaved so already, its interface fitting only empty slots; `fit_turret`, `fit_gun` and `openparkan.designs` now refuse a filled one ([38-designs](docs/38-designs.md#fitting--read-and-measured)).
- [x] ~~[M11] Which destination row a tab selects as it turns on, which tab the panels turn to after a fit (only *seen*), and when fitting a chassis enables Armour (`0x10052491`).~~ — closed 2026-09-21: **each tab keeps its own row** (panel `+0xcec8` + k × `0xcea4`), and turning one on changes none (`0x10049e50`). A chassis fit opens Turrets, Internal systems and Armour only when it gives them rows (`0x10051f3a`, `0x1005241a`, `0x10052491`) — Armour when the chassis has an `i_arm_` slot, which the engine already had — and turns the panels to Turrets; a turret fit turns them to Weapons only if the turret has a gun socket; every fit and every removal steps its tab to the next row, wrapping. *Measured*: 20 of 24 chassis give all three tabs rows, `r_b_07` and `r_l_06` having no turret socket, and 7 of 55 turrets have no gun socket. The engine's row-per-panel and its tab rules were partly wrong and are fixed ([37-designer](docs/37-designer.md#which-tab-and-row-a-fit-leaves--read)).
- [x] ~~[M11] The previews' camera, the scan band's specular, the scene colour a preview's materials take while the designer is up, and the order of the turn and the pitch~~ — closed 2026-09-21 (the camera and the band) and 2026-09-22. **One scene colour for the game**: `CID_SHADER` is `terrain.dll CreateShader`, a singleton at `0x100a60e8` whose state block starts at 0.2 grey (`Terrain.dll:0x1004bbcd`); `CShade` hands it to every prim buffer, and of the five mask sends only the sky's `0x50` carries the colour (`0x1007bbc5`), on the atmosphere's takt, not in the draw — so a preview takes the world's colour of the moment even while the designer hides the world. **The engine was right**; its fallback without a sky is now the shader's 0.2, not 0.15. **The placement** is P · T(c) · R · T(−c) (`0x1009efea`–`0x1009f060`): R is a quaternion about +z laid down transposed by `Ngi32.dll:0x10014540`, so the model turns **clockwise from above** about its own centre, and P carries −c (`0x1009ec66`), so the centre lands at (P − I)·c, off the origin; the recording at 108.95–109.95 s shows the clockwise sense. **The engine was wrong** and turned it the other way, centred; fixed and pinned. Besides: the colour filter's slot 5 (`0x1004f900`) is read — green = min(255, 7 × 0.33 × (R+G+B)) ([37-designer](docs/37-designer.md#the-previews--read-and-seen), [10-sky](docs/10-sky.md)).
- [x] ~~The game object's `+0x08` value 4; bit 1 of the camera's flag word; the destination panel's takt (`0x1004cd00`); which screens open the `fr_` and `a_` designers; the load list.~~ — closed 2026-09-22. **4 is the game's state word *playing*** (docs/34), and the designer's mouse and Esc handlers act only then (`0x10056004`, `0x10055ea6`, re-read by the coordinator): **the engine was wrong** and took both after the outcome. **Bit 1** means *the eye places this view*: its one reader is `Control.dll`'s first-person eye (`0x100234ec`), against a sweep of 14 modules finding the other bits' tests; nothing to change. **The destination's takt** scrolls as the source's; a picked row rebuilds the source's same tab for its socket (`0x10048220`) and the preview only if the row holds a part (`0x1004d0dd`). **No screen opens the `fr_` and `a_` designers**: the factory's `0x1009810a` is the open's only caller, against the holder's constructor found once, and the kind's three other writers only zero it. **Save and load are read and built** — a 16-character name field on (270, 410)–(370, 430), and a load list of `stdGetValidRobots`' designs less names *containing* `bld_unit_`, `view_unit_` or `temp_unit` (`strstr`: docs/37 had *beginning*), four 242 × 21 rows, a picked design fitted again in the file's order (`0x10055190`); the M11 save/load row is gone. The engine saves to the player's own folder, never the install (`03e9eb3`, `6f57c55`): a departure, `--save-to-game` for the game's ([37-designer](docs/37-designer.md#the-buttons--read-and-seen)).
- [x] ~~[M11] What a fit does to the panels' previews~~ — closed 2026-12-15, read, **the engine
  wrong**. A sweep of `iron3d.dll` for every operand at displacement `+0x4dffc`, whatever its base, finds
  37 stores, 36 loads and no `lea`; the panels are objects of their own behind `+0xbc9c` and `+0xbca0`,
  and the control is the takts' two remakes, which the sweep returns. **Two stores make a view**
  (`0x1004be31`, `0x1004d249`), each of the row its takt finds just turned on (`0x100481a0`, a
  control's `+0xb9`) when that row holds a part, carrying the old view's turn or starting at 0. **The
  other 35 drop one**: the chassis and turret fits drop both panels' (`0x10051e07`, `0x10051e2d`,
  `0x100527cc`, `0x100527f2`); the system, gun, clip and armour fits and the removals the
  destination's; a tab turned on at an empty row the destination's (6 stores); an empty source tab the
  source's, every frame (`0x1004bb63`); a load, a recent project, closing and the panels' own lifetimes
  both. The page builder keeps the source tab's row when the new page has one that far down and turns it
  on (`0x10048a1f`–`0x10048a4b`), so the source shows a part from the moment the designer opens. Each
  panel now keeps the view its takt last made with its own turn, pinned by a test drawn through the
  cockpit that fails on the old tree, which showed no source preview at opening
  ([37-designer](docs/37-designer.md#what-the-fits-do-to-the-previews--read)).

**Boarding, flying and getting out**

- [x] ~~[M11] The heading the hero is given on leaving, read as (F.x, −F.y) under an assumed matrix layout; the engine turns the hero to face the bot, as the recording shows.~~ — closed 2026-09-21: the layout is read, and **(F.x, −F.y) stands**. `IControl` slot 12 copies all sixteen words unchanged into the hull's `+0x264`, `+0x2a4` and `+0x2e4` (`Control.dll:0x10004690`, checked), `IGameObject` slot 7 copies it on into the world matrix (`AniMesh.dll:0x1000212b`), and the own panel's camera reads a unit's facing from its elements 1, 5 and 9 (`iron3d.dll:0x1004186f`–`0x10041884`, checked on a continuous decode). So the hero faces the direction to the bot mirrored about x: toward it from the places due ±x, away from it due ±y, side-on from the diagonals. **The recording did not discriminate** — its exit is from place 0, due +x, where both readings agree — and **the engine was wrong**: it now takes the read heading ([39-boarding](docs/39-boarding.md#leaving--read)).
- [x] ~~[M11] Which of a turret's nodes the boarding test's property `0x52` reads the life of.~~ — closed 2026-09-21: **the body, node 1**. `0x52` goes through interface `0x202` slot 3 to `IDeviceManager` value `0x400` (`0x1002bc3c`), which asks `ILifeSystem` for the life over maximum of the node the device keeps at `+4`; the loader rebases that node for every part but the chassis so that node 0 is the socket the part hangs on and node k the part's first node − 1 + k (`0x1000906a`–`0x10009095`). *Measured* over 64 class-1 components: all 58 in `turrets.rlb` and `r_l_06`'s name node 1, the 5 animals' node 0, and all 60 turret parts have a 1-hit-point socket as node 0 and their body at node 1. **The engine was wrong**, reading the socket, and now reads the node the first class-1 component names ([39-boarding](docs/39-boarding.md#the-turrets-life-is-its-bodys-node-1--read-and-measured)).
- [x] ~~[M11] The name a bot's gun takes in the weapons list (`0x1008a470`, not followed).~~ — closed 2026-09-21: the device's part (`+8`), that part's `objects.rlb` name (`AniMesh.dll:0x100025e0`), the first `TRFB` entry in the player clan's tree matching it without regard to case (`MisLoad.dll:0x10002a40`), and that item's `TRF7` short code (`0x10002e70`), else NONAME; *measured*, no part name appears twice in any of the 29 trees. The recording's "LAL365" is **LRL36S**, the game font drawing R much like A. The engine was right for guns fitted as parts and wrong for the 7 turrets whose guns are built into their controller, which it named NONAME; fixed ([35-hud](docs/35-hud.md#the-weapons-list--read-and-measured)).
- [x] ~~Why the recording's bot came to the hero between 236 and 249 s: an order the player gave, or its own behaviour after production.~~ — closed 2026-09-21: **neither — the hero walked to the bot.** Frame by frame, once a second from 234 to 248 s, the Large Factory grows in view while the bot hovers off the factory's end, its shadow under it. That the bot had finished its escape and stood with no order was already in docs/36 ("[escaping]" at 232.5 s, "[no order]" by 234.5 s). The engine was right ([39-boarding](docs/39-boarding.md#against-the-recording--seen)).
- [x] ~~How a boarded hero's route follows the bot, and what a receiving machine does with `0x3f1` and `0x3f2`.~~ — closed 2026-09-22, both halves, and **a premise of docs/39 overturned**: the detached hero is **not frozen** and **is ticked**. The game frame (`iron3d.dll:0x1005e680`), after the calculation, reads the bot boarded from foot (`CState +0x28`); a bot the component test `0x10076d30` passes has its kind-2 world matrix read, element 7 (y) lowered by the bot record's `+0x94` — its node sphere's radius, 11.84 on the L-2f — and given to the hero's object (`0x1005ead6`–`0x1005eb39`, re-read by the coordinator). World3D's queue takt sends the game takt to every object in its registry, not down the tree (`0x10006c49`–`0x10006c85`), so the hero's behaviour still reports: route 4 reads (bot x, bot y − 11.84, bot z). A bot the test refuses — gone, or its turret's body at no life — rolls the stack back to mode 0 (`0x1005eacf`). **The engine was wrong** on both: it reported the hero from the bot's own place, and kept the hero aboard a bot whose turret was shot off; two install tests pin them. `0x3f1`/`0x3f2` travel as type-9 network packets, and the receiving queue's consumer (`World3D.dll:0x10006460`) dispatches codes above `0x3ee` **by subtraction** (`0x1000695d`), which is why no immediate sweep found a compare: `0x3f1` detaches the object with that id, `0x3f2` attaches a parentless one under the root; single play sends neither ([39-boarding](docs/39-boarding.md#boarding--read)). Still open: what else reads the boarded hero's object place, other clans' sensors among them — the engine keeps the hero's own body where it boarded.
- [x] ~~What else reads a boarded hero's object place, other clans' sensors among them~~ — narrowed
  2026-12-15, read: **no radar finds a hero aboard**, and the engine was right on every row. A radar's
  sphere is the world's slot 3 (`Terrain.dll:0x10025f40`): it starts at the queue's root
  (`0x10025f55`), asks each object its children (slot 15, `0x10025ef4`) and recurses (`0x10025f2d`), and
  boarding takes the hero out of that tree, so no clan's radar lists it, at the bot or where it
  boarded: the AI radar modules' lists the target pickers walk, the unit records' target lists and the
  clan list at `+0x54`. The bot is the contact; the hit test, the ground search, the collision and the
  draw miss the hero too. The route lists read the frame's place through the hero's own report, and the
  clans' scripts run at `0x1005ed85`, after the frame's write at `0x1005eb39`; the camera and the
  listener are the bot's, the hero's view switched off as it boards (`0x10075160`). An install test
  pins it: a radar part 50 m from Mission 02's L-2f lists the bot and not the hero aboard, and lists
  both once the hero is out beside it. What the hero's own control system writes is queued
  ([39-boarding](docs/39-boarding.md#what-else-reads-the-boarded-heros-place--read-in-part),
  [25-sensors](docs/25-sensors.md)).
- [x] ~~Whether a boarded hero's control system writes its object's place while the bot carries it, and so
  what a clan's areal map and an AI order that names the hero read~~ — closed 2026-12-15, read, **the
  engine wrong for one reader**: **it does, every calculation, still or not.** The hero's machine tick
  (`Control.dll:0x1000bcf0`, slot 22 of class `0x1003d298`) waits only on its 1 ms step
  (`0x1000bd09`–`0x1000bd14`) and its started byte `+0xe0`, which only `IControl` slot 8's mode 4 clears
  (`0x10004772`), called once, by the designer's model view (`iron3d.dll:0x1009e84c`). With no parent the
  tick runs the parentless placement (`0x1000c27a` → `0x10018800`): it sets the body down along world up
  onto the walkable faces under its contacts (`0x100195a0`) and writes it into the object (`0x100194e7`).
  `PlaceObjectOnWorldFace` waits for a parent (`0x100194f8`), so the hero stays out of the tree, and the
  frame-time pose writes the frame's place again (`0x10005a85`). So within a calculation the hero stands
  at the frame's place until its tick and on the ground under it after, x and y the same. A clan areal
  map's entries copy all three (`ArealMap.dll:0x10006f39`–`0x10006f69`), and the AI's strength measures x
  and y alone (`ai.dll:0x10006213`–`0x10006233`). An AI order naming the hero reads the object through
  the queue, *inferred*: its height is not followed, and none of its rounds can strike the hero. The
  hero's own target list is asked between the tick and the frame's write, so from the set-down place.
  The engine asked it from the frame's place, and now asks it from `Play::hero_set_down`; an install test
  measures it 15.9 m under Mission 02's L-2f hovering at 170
  ([39-boarding](docs/39-boarding.md#what-else-reads-the-boarded-heros-place--read-in-part)).

**Walking into the Large Factory**

- [x] ~~[M11] What `CBuilding` does to a door's or a pod's switch word as it files the item, and the capsule a door is measured against (`Terrain.dll:0x1005a27f`).~~ — closed 2026-09-21. **Every door and a building's first computer are switched to 2**, shut, through `IItemManager` slot 6 (`Terrain.dll:0x10058532`, `0x100585a1` → `Control.dll:0x1002ed30`, property `0x600`); a **second** computer is never switched (index 0 only, `0x1005858e`, `0x100577ad`), so on the 18 of `fortif.rlb`'s 30 controllers that carry one it keeps the constructor's 5 and wraps for ever. The capsule is `IJointMesh` slot 5 (`AniMesh.dll:0x1000fd60`): the node's level-0 box stood on its longest world axis, from one end face's centre to the other's, as wide as half an end face's diagonal — narrower than the node's sphere on **56 of 56** door parts, 7.73 against 13.48 on the Large Factory's front door. The engine had the doors right and the capsule wrong, and dropped the second computers; both are fixed. Left as a stand-in: that `CBuilding` works a door's holds out as each child moves (event 1, `0x10059f40`), where the engine does it every tick ([24-motion](docs/24-motion.md#walking-into-a-building--read-and-measured)).
- [x] ~~[M11] Where a gathered face's batch word comes from (the engine lets movers **and rounds** through the `DEFAULT` and `PORTAL` materials' faces).~~ — closed 2026-09-21, the ray walker's half **stale** (`1f75a53`, the third round): it is the stream-13 batch record's first dword, handed back by `IMesh2` slot 3 (`AniMesh.dll:0x100134d0`). *Measured*, re-counted by the coordinator: 8 is on **633 of the 15153** batches of the ten mesh archives, every one a `fortif.rlb` `DEFAULT` (567), `PORTAL_001` (36) or `PORTAL_004` (30) batch, and `0x200` on **none**. So the engine's material names picked the right faces for the wrong reason; movers and rounds now pass faces by the word, and a hider whose word carries 2 hides both ways. Narrowed beside it: whether the draw's word at `Terrain.dll:0x1004552a` is the same dword, which would file 2953 batches see-through ([24-motion](docs/24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
- [x] ~~[M14] What a basement builder's piece is, and where the band is triangulated, and so how far a cut face's own triangles reach toward the outer ring.~~ — closed 2026-09-22. **A piece is one triangle of a quad-edge constrained Delaunay triangulation**: the walk `0x10007f00` hands over each left face once (`0x10003510`), sites are swapped under the in-circle test except across constraints (`+0x60`, set at `0x100057e5`), and labels flood across unconstrained edges (`0x1000b710`). **A cut face keeps exactly its part outside the outer contour**: each is triangulated from its own corners (`0x1000f7b0`) with the contour in, labelled 1 left and 2 right; all 60 `.bas` rings wind anticlockwise, and the first builder takes the 2s (`0x1000bdd9`). **The band is one triangulation of the ring between the contours**, the outer cut at every landscape edge it crosses (`0x1000fac7`); `AddBasementFaceProc` takes the 1s (`0x1000cd69`), and `StartCheckMaxBasementAngle` (`0x100150f0`) builds the same band from the raw rings, closing M12's triangulation half. **The engine was wrong**: it stitched the rings corner to corner, covering ground outside a concave ring; `cdt.rs` now builds the read triangulation, and an install test finds the band tiling the ring exactly on all 167 placed buildings ([03-terrain](docs/03-terrain.md#what-a-basement-face-wears--read-and-measured), [32-builder](docs/32-builder.md#the-test-isplacementvalid--read)).
- [x] ~~[M11] Whether the slope brake reads a building's stair faces, and who sets a collision object's flags, so which movers keep the floors in their push-out.~~ — closed 2026-09-21 by read. The collision object's slot 5 (`Control.dll:0x1001f670`) sets its flags, called only by the control dispatchers at the end of message 4 (`0x10007bd0`, `0x100319c5`) with the current state's word: flag 8 unless the word carries bit 4, flag 4 from `0x4000000`. None of the 206 controllers with states mixes bit 4 — 99 carry it in every state, the hero's `r_h_02` in 105 of 105, and 107 in none, all 9 flying chassis among them — so **walkers lack 8 and flyers keep the floors**. The slope brake reads a building's floors too, driven by the lift's averaged ground normal (body `+0x194`, `98dcfbb`). **Neither read is in the engine**, and the new line below says why ([24-motion](docs/24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
- [x] ~~[M14] Who calls `CBuilding::PortalDrawNotify` (`Terrain.dll:0x1005a5d0`) with a portal's face, and so which cells a building draws.~~ — closed 2026-09-22. **CShade's portal fade, `0x1002c4d0`**: `CBuilding` answers `IMesh2`'s interface `0x18` with its `+0x10` interface, whose slot 4 is the notify (`AniMesh`'s own is a bare `ret 4`, `0x10007e80`); CShade's mesh draw (`0x10044ea0`) sends every batch whose record's first dword carries 8 to the fade (`0x1004501e`–`0x1004502d`, re-read by the coordinator), which sets the primitive's alpha from the camera's distance to its first vertex and the field of view, and calls slot 4 or not (`0x1002c65e`). By the batch word: `0x10`, 66 green signs, fade in from √d = 2.6/f to 7.8/f, the room always drawn; `0x40`, 170 open quads, alpha 0, the room always drawn; neither, 397 doorways, fading to black between 1.3·`PortalNearDist`/f and 1.3·`PortalFarDist`/f (75 and 95 at 1.3 rad), the room not drawn beyond far. **A premise of docs/24 overturned**: `PortalNearDist` and `PortalFarDist` are not read by nothing — they are settings entries copied to CShade `+0x1660`/`+0x1664` (`0x10046d77`, `0x10046d8e`) and read by the fade. **The engine was wrong** and dropped every portal quad; it now draws signs and doorways translucent by the read fade, which shows the recording's green arrow signs in the corridor to the pod (98–99 s) ([24-motion](docs/24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- [x] ~~[M14] Where the node matrix an action-3 effect takes as its frame (`Effect.dll:0x1000625a`, property 2) comes from.~~ — closed 2026-09-21: `IAnimation` (interface `0xb`) slot 4 asked with 2 (`AniMesh.dll:0x10005320`) returns the node's `+0x20`, the world matrix the pose walk builds — the object's world matrix times the node's chain of keyed poses. So **the game plays a door's sound at the node's origin**, 30.8 m from the three factories' side doors and more than 10 m off on 68 of the 112, and all but inaudible in the doorway. The engine had moved it to the level-0 sphere's centre and now follows the read; its audio install test is inverted to pin that. The sibling row, the matrix `AniMesh` slot `0x10` hands the effect manager for a beam's muzzle, closes with it: node 0's world pose was right ([13-control](docs/13-control.md#a-buildings-load-group--read-and-measured)).
- [x] ~~[M14] The 16 of 167 placed buildings that do not stand on their cut contour's mean height, and
  who calls the flag's setter, slot 12~~ — closed 2026-09-30, and **it overturned a premise**: this
  queue had closed "what reads a building's start flag back" on 2026-09-18 as *nothing*. The insertion
  asks the building for `IBuilding` at `Terrain.dll:0x1000e5fc` and keeps it on the stack (`[ebp-0x7ec]`),
  and calls **slot 13** through it twice, at `0x10011147` and `0x100147cc`. The first lays the final
  outer contour at its mean and the second takes the drop off the matrix, each **only on 1**.
  `ArealMap.dll:0x10015a0d` calls slot 12 with 2 on the start flag, so **the flag keeps a building at
  its file height**. The earlier pass followed an answer only while it stayed in a register.
  *Measured*, with the engine's cut contour: **150 of the 154** buildings without the flag stand on
  their mean to a centimetre, the other 4 within 0.14; **12 of the 13** with it stand off it by 0.2 to
  5.2, the 13th 0.004. Those 12 are the 8 bridges and C02 Mission 03's two mines, factory and
  generator. The setter's caller was already read
  ([04-missions](docs/04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured),
  [03-terrain](docs/03-terrain.md#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
  The four unflagged ones are queued.

- [x] ~~[M8] What holds a machine the AI drives on a slope, when the game never brakes one, the engine braking them since without it an AI unit walks up 40° faces and a small warbot's refit never reaches Mission 03's bunker dock.~~ — closed 2026-10-31 by measurement, **and the two symptoms were not real walks: the areals hold it.** Of level-0 land faces off water 85 of 21700 on walkable areals lie past the 0.6 rad cone against 75804 of 150291 on the others, the control; of legs between neighbouring areals' centres, sampled every 4 m, 11803 walkable legs over 1006 km have 0.35% of their length past it and 75388 non-walkable ones 48.6%. On the base with the brake alone taken off, the forced-velocity test does walk 61 m up in 6 s, but that is a velocity a test wrote, and an AI warbot ordered across a rise on Tut_1 spends 0 of 1364 ticks on a face past the cone and the refit reaches its dock. The driven brake is gone ([24-motion](docs/24-motion.md#ground-and-slope--read)).
- [x] ~~[M14] Why 4 placed buildings whose start flag is clear stand 0.03 to 0.14 off their cut
  contour's mean~~ — closed 2026-12-15, *measured*: **the insertion takes the mean over the landscape as
  the buildings placed before it have cut it**. A face an earlier contour runs through is replaced by
  its triangles outside that contour (`Terrain.dll:0x100133d4`), so a later contour crossing it gains a
  corner at each new edge. 8 of the 167 contours share a face with an earlier building, and the 4 off
  their mean are 4 of those 8: re-triangulated in mission order they gain 3, 2, 1 and 1 corners and land
  on the mean to 0.5 mm, the other 4 staying on theirs. All 154 without the flag then stand on it, where
  150 did over the uncut landscape, and the 12 flagged stay off. Eight other contours were ruled out
  against the engine's own, which keeps 150 as the control: the second level of detail (59), water faces
  in (149), the ring's own corners (47), crossings only (46), heights along the ring (65), the nearest
  vertex (41), the closing repeat (58) and a 4-byte sum (150); and no turn of the placement's 0.01 rad
  retries brings any of the four within 5 mm, where a turn of 0.01 keeps 129 of the 151 on it. The
  engine's placed buildings already stand at this mean; only `bcreate`'s set-down takes the uncut
  landscape, the engine not re-triangulating, and an install test pins all 154
  ([03-terrain](docs/03-terrain.md#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
- [x] ~~[M11] Which way a flyer takes to a pod under a floor~~ — narrowed 2026-12-15, read and measured:
  **the hall way's, as a walker's.** `TrajectoryInBuilding` (`Behavior.dll:0x1003fde0`) handles a walker
  and a flyer alike and takes each point at its hall-way vertex's own height (`0x1003fe6a`), so a flyer
  goes through the doorways and down the stairs and ramps, and no floor stands across its way. On Mission
  04 the engine's helicopter hovers over exit 67's approach at 67 s and takes the walker's vertices, 67,
  66, 65, 58 past the side door at 78.4 s, 59, 37, 36, 6, 7, 25, 35, 28 and the pod 31 at 88.9 s, taking
  the factory at 92.5 s, the same vertices at the same times with the floors kept or not; the
  recording's goes in by exit 67 at 152 s, is 9.5 m from vertex 58 at 156 s and takes the factory at
  175.5 s, 23.5 s against the engine's 25.2. The old stop over the hall floor, 14 m from the pod, is gone,
  and the Mission 04 test now holds the vertices from exit 67 to the pod. **The floors are still not
  kept**: with a flyer keeping them, C04 Mission 02's bunker command view is left 3 s after its flyer takes
  the research centre and the hero put on foot, which is queued
  ([24-motion](docs/24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)). *Corrected 2026-12-15 by the
  twentieth round*: the queue's line had the bunker still standing, and it was not. The mission's monster
  raid had bombed it flat, and the view went with it; the floors moved only the bombs' time.
- [x] ~~[M14] What the engine still draws that the portal fade would leave out: every cell, the field of
  view taken as 1.3 rad, and 57 non-portal `DEFAULT` batches~~ — closed 2026-12-15, read, **the engine
  wrong for two of the three**. **The field is the one the frame is drawn with**: `CShade::StartOfFrame`
  (`Terrain.dll:0x10045ef0`) copies it to `+0xbb4` (`0x100465d8`), where the doorway fade reads it
  (`0x1002c44c`, both re-read by the coordinator), 1.3 on the cockpit's and the outer cameras and what a
  zoom makes it, so zoomed to 0.2 a doorway's far is 618; the engine already took the eye's own. **The
  cells are culled, and now in the engine**: the eye is inside only when the camera's parent is a unit
  (`0x10058ff6`) and it stands within the agent sphere; from outside, node 0's walk is drawn
  (`AniMesh.dll:0x100101d0`), which over `fortif.rlb`'s 30 meshes and 516 nodes reaches 243 nodes where
  the rooms' walks reach 273, none in both and none in neither; from inside, the first room must hold the
  eye in its box and its mesh and the later ones only in their box grown by 1.0 (`0x1009a168`), and the
  portal queue drains to any depth. On the Large Factory from the HQ, 24 of 38 nodes are drawn, the hall
  and the pod room not. **The 57 batches** carry `0x100` alone and hold 1 or 2 triangles each: 26 at level
  0 of whole models (13 on `s_tree_0_80`, `_86` and `_92`, 12 on four internal systems, 1 on the hero's
  turret `o_tur_ha_02`), 8 on buildings' damage variants and 23 at lower levels of detail. Only C01 M01
  places those trees, no recording looked at shows one, and nothing read skips them, so they are drawn
  black. What is left of the cameras and the `0x20` mark is queued
  ([24-motion](docs/24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- [x] ~~[M11] Why a flyer keeping the floors loses C04 Mission 02's bunker command view~~ — closed
  2026-12-15, read and measured, **the engine wrong, and a premise of the nineteenth round corrected**:
  **the game leaves the view there too, because the bunker is destroyed**, which the queue had as
  standing. `c4m2e1`'s `Problems0` sends the monster `42_mons` (logical id 15) when its 60 s `dTime0`
  runs out, by (1467, 1309) and (1528, 855) onto `CLASS_BUILDING|1`, the player's bunker, with
  `C04M02_I01` warning of it. Its `bp_b_02` bombs, 120,000 over 45 m, take 76,839 off the bunker's node 0
  of 60,000. The frame's end rolls a bunker's view back once its building is destroyed
  (`iron3d.dll:0x1005ece0`–`0x1005ed37`). The floors move only the timing:
  - the bombs land at 138.3 s with them and 141.2 s without;
  - the flyer takes the research centre at 131.8 and 131.2 s;
  - the winnable test, polling every 5 s and pressing Esc 3 s after it saw the centre taken, pressed it
    at 138.9 s, after the bombs in one run and before them in the other.

  So a flyer keeps the floors as its flags are read to, and a mover's segment test and the wall test keep
  them too (`Control.dll:0x1001dbad`). The test now presses Esc as the centre is taken, a new one has the
  view lost at 139.4 s, and the stand-in's row is gone
  ([24-motion](docs/24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
- [x] ~~[M14] Which cells a building draws: whether the command view's and the briefing's cameras count
  as in a building, and which portal batches the face source marks `0x20`~~ — closed 2026-12-15, read and
  measured, **the engine wrong in both**.
  - **The cameras.** The camera constructor (`iron3d.dll:0x100364a0`) takes its parent from its fifth
    argument. The command view's two cameras and the briefing's pass the level's `+0xae0` (`0x10036db1`,
    `0x10031527`; the coordinator read the first call): that is the landscape (`0x100a2327`), class 1
    (`Terrain.dll:0x1001f140`), and nothing attaches them elsewhere. A building's own camera, a tower's
    or a bunker's guns', is made under the building, class 3 (`Control.dll:0x100238c3`). So only the
    cockpit's camera and an outer camera on a unit stand in a building.
  - **The `0x20` mark is a door's.** The mesh load ties doorways to doors (`AniMesh.dll:0x1000af10`),
    casting a 1-unit segment from each portal triangle's centroid along its normal against nodes flagged
    `0x80`. A channel on a struck node takes `0x100` (`Control.dll:0x10009a88`) and sets the node's
    `0x20` while its value is 0 (`0x10021c9a`–`0x10021cd0`). The face source marks a batch whose every
    tied node carries `0x20` and is intact and shown.
  - **Measured.** 102 of the install's 625 level-0 portal batches are tied, all `DEFAULT` doorways, one
    on each side of every door: 112 ties to all 56 door nodes, the only nodes flagged `0x80`. No sign
    and no open portal is tied (`check_portal_doors`).

  The engine took every camera within the agent sphere as inside, and every doorway as queueing its
  room. Now `Play::camera_on_a_unit` and `parkan_sim::cells::doorways` do as read, and the stand-in's row
  is gone. It still draws a shut doorway's quad by its fade, which its door covers, 0.001 to 0.93 m in
  front ([24-motion](docs/24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)).

## Mission 03, *The Field Base*

Added on 2026-09-15 against `950af7e`, after M12 made the mission winnable end to end.
Worked on 2026-12-15 as part of the nineteenth round, against `aee5268`: of the 7 still open, 6
closed and 1 narrowed, with 1 new line for the other debug keys.
Worked again as the twentieth round, against `a8d63ef`: the 2 still open closed, the section
left the queue, and 1 remainder went to *Motion, ground and controls*.
[40-command-mode](docs/40-command-mode.md#not-established), [41-commander](docs/41-commander.md#not-established),
[42-selection](docs/42-selection.md#not-established), [32-builder](docs/32-builder.md#not-established),
[23-economy](docs/23-economy.md#not-established), [31-packages](docs/31-packages.md#not-established),
[34-progression](docs/34-progression.md#not-established), [37-designer](docs/37-designer.md#not-established)

**Where the engine is weaker than the game**

- [x] ~~[M12] The construction sphere's look: its effects' time mode 0 and slot `0x1c`~~ — closed 2026-09-22: mode 0 is only an idle instance's resting mode, which action 10's start mode replaces (`Control.dll:0x10002f9d`); nothing in `Control.dll` calls slot `0x1c` (control: the same sweep finds 22 calls at 13 slots through the controller's manager, the start at `0x10002fad` among them), and all 133 blocks of the four sphere effects open above t = 0, so an idle one shows nothing. The dome showed partly because the engine laid it on its side, half under the ground, and looped it; it now stands up and runs in the mode its code starts, checked against the recording's frames at 203–237 s ([11-effects](docs/11-effects.md), [32-builder](docs/32-builder.md#the-construction-sphere--read-and-measured)).
- [x] ~~[M12] The commander's satellite map (`0x10073830`): its title bar and exit icon beyond their place, and the `+0x230` rectangle the column's click tests first.~~ — closed 2026-09-28: from (374, 43) the pen draws an `ending_text`, a 226-wide box holding 5074 in `#37ff37`, the `ending_text` mirrored back from 5 past the box, and the exit button in its normal variant, `exit_icon` at (+15, +3) tinted `0xfff0f0f0`. `+0x230` is that button, stored as the pen reaches it, (605, 43)–(640, 63); the column's click tests it second, after the lock, and closes the map (`0x10084362`–`0x1008437d`), its tooltip 6169 *Close*. The engine drew a page header — a white title and the pressed button — and took no click on the exit; it now draws the read pieces, the title centring at 490.7 against the recording's 491.3 at 84 s. The heading line's `+0xd8`/`+0xdc` stand-in closed with it: the x and y of the unit's forward column, copied at bind and each takt (`0x10075761`–`0x1007576d`), as the engine already drew ([35-hud](docs/35-hud.md#the-commanders-variant--read-and-seen)). Left: [below](#mission-03-the-field-base).
- [x] ~~The warbot designer's save name field and load list: not built, and how they work is not established.~~ — closed 2026-09-29, **stale**: already in the engine since 2026-09-22 and this file was never ticked. [37-designer](docs/37-designer.md#the-buttons--read-and-seen) read both — `stdGetValidRobots`'s list of the `units/*.dat` that read as designs, fit the factory and are researched whole, passing over names holding `bld_unit_`, `view_unit_` or `temp_unit`, four 242 × 21 rows from (200, 320); the 16-character field in (270, 410)–(370, 430), saved when the typing stops — and `6bed1b9` built them (`NameField`, `LoadList` in `cockpit/designer.rs`), `03e9eb3` writing a saved design to the player's own folder rather than into the install.
- [x] ~~A Mission 03 transport walks about 33 m/s where docs/23 gives 24~~ — closed in M13: the live limits now come from the unit's engine and load, and it walks 23.98. The recording's round being 13 s longer than two full-speed walks is still open.
- [x] ~~Why the patrol took about 85 s to reach the base in the recording, when a straight flight is 37–44 s; and how high a patrolling flyer flies, which decides whether its 3D attack limit ever holds.~~ — closed 2026-09-29. **The premise was stale**: the 37–44 s took the chassis's authored 44.4 m/s, which [31-packages](docs/31-packages.md) had already replaced with the live top speed; only docs/34 still carried it. The 85 s is **84**: the orders go out on the Mission run that completes objective 3 at 334 s (function-15 nodes 120, 124, 128) and the fight starts at 418 s. The three flyers fly at 0.8 of 17.8–20.0 m/s (14.27, 16.02, 14.90) along ways 1,407, 1,716 and 1,419 m long at 15 m over the ground, 6.2–10.8% longer than straight; off the satellite map (fitted to five building icons) the pair comes in at 12.7 m/s across the ground and the single flyer at 14.2, against 13.1–13.8 and 14.4 predicted, and at 418 s the pair is about 275 m short of its place and about 195 m from the bunker, inside the HFTB's 250. **The height is read**: of `MWalker::SetTarget`'s 15 calls, seven build their own place, and the patrol's loop (`Behavior.dll:0x1002dd74`) leaves the place word `+0x14` at 0 (`esi` cleared at `0x1002d916`, stored at `0x1002dcec`), as do attack (`0x100279c0`), go by place (`0x1002b3e8`) and transport (`0x10032fc7`), so a patrolling flyer flies 15 m over the ground (115 over a building); follow carries 1 (`0x1002affc`), at the leader's height and 5. So the 3-D limit holds near the place: 13,464 of the 14,641 1 m points of the loop's square about (1124, 783) lie inside the 120 sphere about z 0, 7,601 (51.9%) about (606, 993), and nowhere on the way in. The engine's patrol was right; a flying follower was wrong, flying the ground + 15, and now keeps its leader's height and 5, pinned on Mission 01's captured flyers ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured), [34-progression](docs/34-progression.md#seen-in-a-recording-1)).
- [x] ~~Which fight-module bar a building's guns must clear. With the walker's 0.85 the Small Bunker's flamers only fire at a unit close to its own ground level, never at hovering flyers, so the warbots do the fighting.~~ — closed 2026-09-28, **stale**: [29-weapons](docs/29-weapons.md#how-the-ai-fires--read) read the bar on 2026-09-19 (`a63320a`) and this file was never ticked — 0.85 for a building (Type `0x80000000`) or a machine whose live forward top speed is 0.5 m/s or more, 0.45 for a flyer or anything slower (`0x10024e7a`–`0x10024ec5`), the score strictly above it (`0x10024f07`). The engine's stand-in had not followed and gave every non-flyer 0.85; it now gives 0.45 to the 28 placed tower units on seven maps, authored at 0.2 m/s, and to any machine damaged to a crawl — outside free fire only, the C01 M03 tower tests still passing; Mission 03 places no such unit. **The premise had gone stale too**: the flame `bf_f_01` carries frame flag 8, which the distance score (`0x1001ba00`, in the engine since before this round) answers with 1 before the height term (corrected 2026-12-27: no height enters the score, but the target's speed across the line does), so the bunker passes 0.85 at any height its sight reaches, −15° to 75°. A new install test holds Mission 03's flyer 15 m over the ground at 80 and 40 m and 40 m up at 80 m, and the player's bunker fires 4, 5 and 4 flames in 6 s.
- [x] ~~Why the recording's transport round is 13 s longer than two full-speed walks~~ — narrowed
  2026-12-15 to 3 or 4 s, and **a premise of docs/23 corrected**: the 13 s was its table's own, each
  walk taken as the 429 m from the lode to the warehouse's origin at 23.98 m/s. The mine's loading place
  and the warehouse's unloading place are 380.3 m apart, each a hall-way vertex 45.6 m (`fr_l_mine`'s
  4-5-3) and 45.4 m (`fr_l_store`'s 0-3-1-2) in from its building's first exit, no door on either way,
  and a walk runs from rest in one hall way to rest in the other: on the engine's own trace 411 to 438 m
  in 22.0 to 25.3 s, standing 0.45 to 0.73 s before it moves, 2.6 to 4.5 s on each hall way, and only
  12.2 to 15.6 s above 20 m/s. The recording, re-timed a frame at a time by the Ore bar's edge, unloads at
  304.9–325.0 and 395.6–415.7 s, 90.7 s start to start (docs/23's 91.5 came from samples 2 s apart), and
  its mark on the satellite map stops 1.5 to 2.5 s at each building's first exit on the way in; the
  engine's round is 87.1 to 88.0 s, pinned by an install test within 4.5 s of it. The engine was right;
  the second approach's 8 s is queued ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)). *Corrected 2026-12-15 by the twentieth round*: the 8 s was timed from 20 m short of the mine's exit,
  and from the exit the second approach took 5.3 s.
- [x] ~~Why the recording's transport takes 8 s from the mine's exit to its loading place on its second
  approach, where its first takes 4.5 s~~ — closed 2026-12-15, *seen*, **the engine right, and a premise
  of the nineteenth round corrected**: **it does not.** Re-timed at 10 frames a second against the mine's
  hall way on the satellite map (the exit at vertex 4, vertex 5 11.6 m on, the place 34.1 m on):
  - both approaches stand at the exit, 253.9–255.1 s and 344.3–346.5 s, and stand again a pixel pair on;
  - they reach the place 4.8 and 5.3 s from the exit.

  The 8 s was timed from 342.0 s, the mark 4 px (about 20 m) short of the exit and slowing from 20 m/s.
  The first approach ran that stretch under the mine's icon, where it was counted in the land walk. The
  storage's approaches are alike: 2.8 and 1.5 s at its exit, then 4.9 and 4.0 s to the place. The
  engine takes:
  - 2.2 s over the last 20 m and 3.2 s about the mine's exit, then 5.1 s to the place;
  - 2.75 s at the storage's exit, then 5.4 s to its place.

  Nothing read is missing at the exits: no link of either hall way carries a gate (every tail −1 in
  `fortif.rlb`), and a booked vertex stops only an escape. An install test pins the hall-way walks. What
  is left of the round's 3 to 4 s is in the walks across the land, queued under *Motion, ground and
  controls*. *Corrected 2026-12-15 by the twenty-first round*: tracked ten frames a second, the land
  crossings agree to 0.6 s but for one 1.9 s stand, and about 2 s of the round is the transport
  standing longer at its places before the transfer begins ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

**Command mode and the panel**

- [x] ~~[M12] Whether the character handler sees Esc before its binding leaves command mode~~ — closed 2026-09-22: the window routine (`iron3d.dll:0x100a0e30`) hands a key-down to the listener chain before the bindings in every view state but 0, and the game's listener's slot 0, `0x10070db0`, is the **key-down** handler (`WM_CHAR` goes to slot 2). Esc peels one thing a press — objectives, placement, a message box, the wingman menu, the game menu, then in state 2 the map and the page — and only then does 735 leave. The engine peeled placement, map and page in command mode only; it now follows the whole order in every view ([40-command-mode](docs/40-command-mode.md#input--read-and-measured)).
- [x] ~~What view state 4 and the second camera at `+0x68` are for; cursors 7 and 8; the globals `0x1010bf7c`–`0x1010bf80`; the display's slot 12, which picks the system's cursor over the software one.~~ — closed 2026-09-29, all four. **View state 4 is the level's second camera**, set from six sites: the hero's loss (`0x100a4e50`, from the unit record's removal `0x10075612`), a level with no hero (`0x100a3da8`), a lost network session (`0x1005fb05`), the auto-demo's set-up and director (`0x100a2971`; `0x1002c673`–`0x1002caa7`), and Alt+D (`0x100719be`) under `DEBUG_KEYS_ON`, which the install's `Iron_3D.ini` does not carry — the one writer of `+0xaf5`. In single play it is the view after the hero dies: the hero's matrix, lifted to 16 over the highest surface under it (mask `0x41a`), looking along its x axis, and still, since its update needs a network game or `+0xaf5` (`0x10037a70`). **Cursors 7 and 8**: of the state setter's 27 calls one stores 7, the band (`0x100714bf`), one 8, the Build row's building (`0x10079e74`); under the band the camera keeps the edge flags it held (`0x10037a8f`, `0x10037c52`). **The globals** are the left button's press — held `0x1010bf7c`, an unread byte, moved `0x1010bf7e`, stamp `0x1010bf80` — cleared by all eleven transitions into a command view. **Slot 12** is `services.dll`'s display byte `+0x4fe`, set from `FORCE_SOFTWARE_CURSOR` read as 0 and held to 0 without `DDCAPS2_CANRENDERWINDOWED` (`Ngi32.dll:0x1000552d`); the install sets 1, so the game draws its own cursor, as the engine does. The engine was wrong on three — it kept the dead hero's eye, re-read the edges under the band and kept a press across a transition — and all three are fixed; Alt+W, C, B, R and P turn the commander's page in a command view (table `0x10071a08`), now too ([40-command-mode](docs/40-command-mode.md#view-state-4-the-second-camera--read)). The `.ani` system cursor stays a stand-in for a setting of 0.
- [x] ~~What interface `0x201` slot 9 with (`0x20`, 1) and message (6, 7, 0) do to a bunker left for another view or for telepresence.~~ — closed 2026-09-29: **nothing new — they say again what already holds**. `0x201` is the unit's Wizard; slot 9 with (`0x20`, 1) gives word `+0x20c` (turret, guns, arms, builder and the fight module) to the AI, and (6, 7, 0) sets the Wizard's mode to the AI's. Every exit from a tower's *Manual* sends the same pair, and the four entries into mode 6 send (`0x20`, 3) and (6, 7, 1) — the only four sites of the ten in the mode handlers that push 1, the other six pushing 0. Nothing on the way into mode 4 sends a bunker anything, and `World3D.dll`'s `CreateObject` sends every object (6, 7, 0) as it is made (`0x10007dae`), so a bunker's guns are its AI's while it is the command view's building, during telepresence and after it is left. The engine was right; an install test now pins the bunker firing in all three ([40-command-mode](docs/40-command-mode.md#what-a-bunkers-guns-do-in-command-mode--read)).
- [x] ~~[M12] What telepresence's auto-driver levels 1 and 2 hand to the AI~~ — closed 2026-09-22: the takeover (`0x10074ff0`) writes the unit's `Wizard.dll` words through slot 9. Level 1 hands the AI the walk alone (`+0x200`), and the turret, guns, shields, sensors and engines stay the player's; level 2 hands it `+0x200`, `+0x20c` and `+0x208`, sends mode 0 so the rest follow, and clears `+0xa2`. The engine had the player drive the unit whole at every level; it now runs the AI walk at 1 and 2 and the fight at 2, pinned on Mission 03 ([40-command-mode](docs/40-command-mode.md#telepresence-mode-2--read)). Left: [below](#mission-03-the-field-base).
- [x] ~~[M12] A unit record's `+0x30` and property `0x207`, and a building's `+0x30`: they pick and tint the panel's icons.~~ — closed 2026-09-28: `+0x30` is the size class, written for unit and building records alike by one bind from property `0x201` (`0x1007e538`–`0x1007e549`). A unit's icons (`0x10077120`) are tinted through the jump table at `0x100773ec` — 1 `0xffffe7ff`, 2 `0xffff8080`, 3 `0xff80ff80`, 4 `0xff8080ff` — and a building's (`0x100344e0`) through `0x100347dc`: 1 white, 2 red, 3 green, 4 and 5 blue. The first unit icon is picked by the Type compared whole; `0x207` is the chassis profile's `ChassisType`, and it picks the second through `0x100773fc`. All 296 placed units fall inside the tables (sizes 13/140/75/68, ChassisTypes 58/127/58/53), and the 167 buildings are 107/27/25/8 for sizes 2–5. The engine gave every unit the flyer's second icon and every building row red; it now picks and tints as read, which the Mission 04 recording's HQ and helicopter rows at 84 s match ([41-commander](docs/41-commander.md#the-box)). Left: [below](#mission-03-the-field-base).
- [x] ~~[M12] The chat overlay; the game menu's screen (mode 7); tooltips.~~ — closed 2026-09-29 as far as single play needs. **Chat** is enabled only in a network game (`+0xe4`) and stays disabled. **The game menu is built**: F3, Esc on foot or the column's button open it and F3, Esc or *Resume game* close it; showing it pauses the game (`0x1005f620` → `PauseGameTime`) and the screens' draw draws it alone (`0x1008d211`) — the screen darkened with `0x99000000`, a box (200, 150)–(440, 330) filled `0xcc328032`, 5085 *Game Menu* over *Resume game*, *Save game*, *Load game* and *Quit game* (3080–3083) at y 210, 235, 260 and 285. *Save game* and *Load game* are disabled in the training campaign (`+0xe6`), so Mission 03 offers Resume and Quit. **Tooltips are built** from docs/37's read: the manager is cleared each frame (`0x10060aac`), 23 of its 26 callers hand it a text, and the engine wires the column, the unit box, the building rows, the map's *Close*, the factory panel and the designer ([39-boarding](docs/39-boarding.md#the-game-menu--read), [37-designer](docs/37-designer.md#the-buttons--read-and-seen)). The save page and the shell that *Load game* and *Quit game* hand the mission to are a line [below](#mission-03-the-field-base).
- [x] ~~[M12] What slot 7 of a unit's object does 0.6 s after *Explode!*~~ — closed 2026-09-22: the record's `+0x48` is the unit's `ILifeSystem`, and its slot 7 is the kill (`Control.dll:0x1000eb70`): unless the invulnerability byte `+0x5ac` is set, node 0 loses the object's whole maximum through `0x10010f30`, past the armour. The takt (`iron3d.dll:0x10075680`) runs it once more than 0.6 s (`0x100e64ec`) have passed since the click's stamp. The engine drew the button and did nothing; it now blows the unit up, pinned on Mission 03 ([41-commander](docs/41-commander.md#explode--read)).
- [x] ~~[M12] What `0x10034230` accepts for an Upgrade row, and what Type `0x80000200` is~~ — closed 2026-09-22: it refuses five Types (generator, hangar `0x80000040`, main teleport, bridge, ruin; `0x10034282`–`0x100342b5`), then asks property `0x20c` at 0, an owner word other than `0xfffe`, a level `0x209` below the scheme count less one, and **every part of the next level researched**, by the count a Build row uses (`0x1008b130`) — read now, where it was derived from the recording. The click sends each selected unit to its nearest accepted building; the engine sent all to the first. `0x80000200` is `BUILDING_MAINTELEPORT` (`varset.var` line 169) ([41-commander](docs/41-commander.md)).
- [x] ~~The research panel's contents and controls (page 4)~~ — read and built in M13 ([41-commander](docs/41-commander.md)).
- [x] ~~[M12] The routine that names a building (strings 6031–6098)~~ — closed 2026-09-22: `iron3d.dll:0x100338d0`, from the building record's slot 1, by the behaviour's Type and its size class (variable `0x201`: the root record's fourth letter, l 2, m 3, b 4, e 5), with 6205 *Unknown* for the rest. 167 of 167 placed buildings across the 29 missions get a name, none *Unknown*; the engine's size-letter rule was wrong on 31 of them — the 4 enhanced institutes, and 19 bridges, 3 ruins and 5 teleports unnamed ([35-hud](docs/35-hud.md#name-and-status--read-and-seen)).

**Selecting and ordering**

- [x] ~~[M12] An areal's first flag word (`+0x20`), which decides where a walker may be sent~~ — read in M14: it marks a walkable areal, the only kind the areal map links, and the engine's walker now keeps to them ([24-motion](docs/24-motion.md#the-global-path--read-and-measured)).
- [x] ~~Why the recording shows `PLACE`, not `GUARD`, over the bunker's roof at 190.5 s. **Narrowed** 2026-09-22, *inferred*: the pick takes a building only within 0.7 of its radius (read, below), so over a roof's outer part it finds nothing and a valid place shows `PLACE`. Left: the recording's cursor measured against the bunker's sphere.~~ — closed 2026-09-29, **the ninth round's inference overturned**: the ray passes 11.6 from the bunker's centre, well inside 0.7 of its radius; the pick found nothing because **the eye stood inside the bunker's sphere** (step 3, `0x100362d8`). The sphere is the agent's own (interface `0x18` slot 9, `AniMesh.dll:0x10014580`), its six parts' header spheres joined as `0x10009510` joins them: 52.58 about (1260.92, 813.89, 84.76). The command camera, fitted to the eight corners of the roof's two `B_LBL_01` signs in the 190.5 s frame, stands at (1259.89, 816.21, 136.09), yaw 2.623, tilt 0.140, 1.4 pixels' rms — 51.39 from the centre, inside in 400 of 400 fits with each corner read 2 pixels astray (50.99–51.73), and 1.7 over the camera's read floor over the turret. The engine was wrong: it took the box over the node spheres, 87.23 about the placement, which held the eye inside up to z 167 where the game lets it out at 137.3; it now takes the agent's sphere, pinned by `PLACE` at the fitted pose and `GUARD` 10 m higher ([42-selection](docs/42-selection.md#low-over-a-roof-the-eye-is-inside-the-buildings-sphere--measured-and-seen)).
- [x] ~~[M12] Which objects the world's classes 3 and 4 are, and the object pick's order and nearest-hit rule (`0x100361a0`)~~ — closed 2026-09-22: class 3 is the buildings and class 4 the units (`World3D.dll` files each object under the class it answers, and builds it into its id, `0x1000562a`, `0x10005636`). `0x100360f0` walks class 3 at **0.7** of the radius and then class 4 at **1.0** (`0x1003614b`, `0x10036171`) — the engine and docs/42 had the shares the other way round — sharing one best distance; per object it passes one whose sphere holds the eye and keeps the centre strictly nearest **the eye** (`0x100363e3`), not nearest along the ray, a tie keeping the building. Engine fixed ([42-selection](docs/42-selection.md)). Left: [below](#mission-03-the-field-base).
- [x] ~~Whether the band is filled or only outlined; double clicks; whether a group sent to one place spreads out.~~ — closed 2026-09-29, all three. **Outlined**: the band goes to the GUI server's slot 3 (`services.dll:0x10001a60`, through `getGUIServer`), not `IDisplay`'s, which hands the renderer five vertices as `D3DPT_LINESTRIP`, one window pixel wide; the control is the server's slot 4, which fills with a four-vertex strip. **No double click reaches the game**, a negative with its control: the one window class (`RegisterClassA`, `iron3d.dll:0x100a0818`, the only importer of 22 modules) has style `0x23`, without `CS_DBLCLKS`; nothing imports `GetDoubleClickTime`; and the window handler's table (`0x100a1014`) and World3D's two converters send `0x203` and `0x206` to their defaults, where the same dispatchers route `0x201`, `0x202`, `0x204` and `0x205`. The designer's double click rests on its own 0.2 s timer (`0x10047f10`). **A group does spread**: each unit gets the same place (`0x1007931e`), but a go that ends at a place as the unit's only order (`IBehaviour` slot 4 answers 1, `Behavior.dll:0x1002b83b`) appends `PATROL` of radius 150 about it (`0x1002b8a8`–`0x1002b8d7`), so each circles a loop of its own. The engine was right on the band and the clicks and wrong on the spread, now fixed — for every lone go to a place, the AI's and the scripts' too ([42-selection](docs/42-selection.md#spreading-a-group--read), [31-packages](docs/31-packages.md#what-each-package-does--read)).
- [x] ~~The pending picks not traced: kind 2 (attack-target mode) and the orders kinds 2–5 give.~~ — closed 2026-09-28: **kind 2 is never opened**, so the attack-target mode, pick mode 1, is never entered: the executor stores 1, 5, 4 and 3 to `+0xac` and never 2 (a sweep of all 10 stores to `+0xa8`/`+0xac`), and pick mode 1's one writer is kind 2's own first stage (`0x10079c0f`). Kind 5, Capture building, is never opened either: the executor's one caller is the order row's click (`0x1007b65e`), and the HQ table's 22 rows carry no command 4 or 5 — Attack and Capture building are the wingman menu's. Opened, kind 2 would give `ATTACK` only with both its flags set, which no click does, and kind 5 `ORDER_ROBOT_CAPTURE`. **Guard, kind 4, gives `PATROL` with parameter 300** (`0x1007a08c`) on a unit or a place; a building under the cursor answers kind 9, which acts on a unit only (`0x10090337`), and a building guarded from the free mode gets 100. The engine already could not reach 2 or 5, but gave both guards 0, took a building in the Guard pick, and turned an open page to 0 on a unit with none; all three are fixed and pinned through the bunker's pod on Mission 03 ([42-selection](docs/42-selection.md#what-opens-them-and-what-never-does--read)). One quirk is a line [below](#mission-03-the-field-base).
- [x] ~~[M12] A unit marker's gap figure (the record's slot 5), its bar frame on page9, the clan's sign, and where its name, icon and bars stand~~ — closed 2026-09-22: slot 5 (`0x10075650`) answers 60 over the camera's distance to the unit, never below 0.3, and the gap is 44 times it; the clan sign (`icons` y 224, cell by clan) and the class icon stand right of the right bracket, the page9 frame (0, 0, 27 × 16) under the left one holds a green life bar over an orange battery bar of the unit's real fill, and the name, own clan only, stands over the left bracket (`0x10077d80`); signs and name are drawn for no nature or neutral clan (`0x10077f46`). The engine's projected-radius gap, blue box and full battery bar are gone ([25-sensors](docs/25-sensors.md)).

**Placing and building**

- [x] ~~[M12] The site test's path search and its hall-way areal test (interface `0x303`, vertex bit 1)~~ — closed 2026-09-22: `0x303` is the hall way (`AniMesh.dll:0x100034fe`, `0x100018fc`), and the path is the walker's own search (`0x10020910`) from the builder to the sphere's centre, not flying and gated by the builder's size class; step 6 asks every exit to stand on an areal whose `+0x20` word is set (`0x1000bf65`). All 12 first buildings carry a hall way, 55 exits. On Mission 03 a storage passes at 189 of the 205 grid sites that passed without the two steps, all 16 refused for an exit off walkable ground (3 with no path besides; the path alone refuses none); control: the posing puts Tut_2's exit 67 where docs/24 has it. The engine passed every site; it runs both steps now ([32-builder](docs/32-builder.md#the-test-isplacementvalid--read)). One consequence is a line [below](#mission-03-the-field-base).
- [x] ~~What the pick's query record (first word `0xa`) asks the world for, so which objects stop the cursor's ray.~~ — closed 2026-09-28: the record is `[0xa, 0 × 7]` (`iron3d.dll:0x10035e82`), classes 1 and 3 — the landscape and the buildings — with nothing excluded, to `IWorld` slot 7 (`0x10035ec2`); only the hit's point is kept. So a unit, a tree or a stone never stops the cursor's ray, and a building's shell and a lake's surface do. Control: the one other site that sends a record to slot 7 after `GetWorld`, the outer camera's `0x41a` (`0x10038699`), does admit units. All 167 placed buildings carry the Type's top bit and all 296 units clear it, so they load as classes 3 and 4. The engine used a round's query, so units and scenery stopped its ray and water did not; the pick and the building ghost now share one cursor point, with docs/32's 0.001 map margin ([42-selection](docs/42-selection.md#what-stops-the-cursors-ray--read-and-measured)).
- [x] ~~What the game's `+0xe4` byte is, under which a site within 400 of one of the level's records turns red; whether holding `,` or `.` keeps turning the ghost.~~ — closed 2026-09-28. **The repeat was stale**, answered by `de98f00` on 2026-09-22 and never ticked: a repeated key-down is taken as a new one, and 741 and 742 add or take 0.05 each time (`0x100725a7`, `0x100725dc`). **`+0xe4` is the network game's byte**: its only writers are the constructor's 0 (`0x1005c500`) and `Run`'s mode == 2 (`0x1005c74e`), and the one menu write of mode 2 (`0x10029075`) leads to `multi_login`. The `+0x728` records are the clans' 0x68-byte records, `+4`/`+8` the clan's base point from `data.tma` (`MisLoad.dll:0x10001320`); the walk (`0x10033d80`) skips the builder's clan and any clan marked joined. Single play never applies the rule — Mission 03's lode lies 65.1 from the neutral clan's base, and the recording shows the mine green there at 184 s — and the engine does not ([32-builder](docs/32-builder.md#the-model-under-the-cursor)). docs/34's *derived* "a network game" is now read.
- [x] ~~What an unfinished building looks like before the dome.~~ — closed 2026-09-28, **stale**: `85c6f00` (2026-09-22) answered it and this file was never ticked — *seen*, nothing of it: at 230–234 s the camera stands close on the site and shows the builder, the sign's rings, the ray and the dome over bare ground, and the mine stands only from 237 s. This round read how: the controller's action 1 hides the building's whole node tree and action 2 shows it (`IAnimation` slot 8, node flag 1, `AniMesh.dll:0x10005500`; the mesh draw skips a flagged node, `0x10014e57`) ([32-builder](docs/32-builder.md#actions-1-and-2-hide-and-show-the-building--read)).
- [x] ~~[M12] Which state each sphere code opens, where an action-5 effect is placed, and which classes the sphere's kill takes~~ — closed 2026-09-22: played through the read planner on all 30 `fortif` controllers, code 1 starts the sign (mode 2), 2 the dome and the ray (mode 1) and stops the sign, 0 stops the ray and starts the dome in mode 3, 8 and 10 the dome in modes 1 and 3; 2, 8 and 10 kill every 250 ms from 0, 250 and 500 ms. A phase's code −1 is not sent, so a new building holds code 1 and its sign for 35 s, and an upgrade's first phase clears the area. Action 5's frame (`0x10002e0e`) stands on world z, the sphere's radius long, so the ray and dome stand up. The kill's mask is `0x414` — classes 2, 4 and 10 by the `1 << k` table at `Control.dll:0x1003b1a0` — through `ILifeSystem` slot 7, which spares the invulnerable: units, trees and stones fall, an upgrading builder stands. Engine wrong on all of it, fixed ([32-builder](docs/32-builder.md#the-construction-sphere--read-and-measured)). Left: [below](#mission-03-the-field-base).
- [x] ~~Which call sends SuperAI event 2 for a building a builder puts up (the recording counts the mine at 196 s, and it stands at 236 s).~~ — closed 2026-09-28: event 2 is sent from four sites in `iron3d.dll` — the capture (`0x10032ffa`, the control the sweep finds), the loader (`0x10033d01`), game message 1's building case (`0x10060418`) and a building record's first step in the frame (`0x100333f6`) — and only `iron3d.dll` reads the clan table `+0x774`, against 12 other modules that do not. A builder's building goes `CreateObjectFromScheme` → `AddObjectToGame`, which sends message 1 (`World3D.dll:0x100082ea`); on a fresh single-player start that case does not file it, and the record's first step does (`0x1005eaa0` → `0x10033020`, behind byte `+0xa4`). So the mine is on its clan's list **the frame after it is made**, 40 s before it stands: made at 194.5–195 s, the objective at 196 s. The engine already counted it from its making ([34-progression](docs/34-progression.md#what-the-scripts-ask--read-and-measured-1)).

**Economy**

- [x] ~~The clan's minds in the recording: 4 again from 221.5 s, and five warbots built on four free minds~~ — closed 2026-09-22: a build's reservation lasts only until the clan's next takt. The takt (`ai.dll:0x10001780`, every 7–8 s) ends by writing −1 into every mind entry naming no object (`0x100059e3` → `0x10006580`), and a reservation is 0, which no object's logical id is (`ArealMap.dll` bumps its counters before each use, `0x1002b305`; 0 of the 864 placed objects carry id 0); the sweep runs for the player's clan too (`iron3d.dll:0x100a2750`). A completion takes the clan's first free entry (`Behavior.dll:0x1002a7e5`), and one with none free makes no bot. Read every 0.5 s the panel gives 3 from 218 to 221 s and 4 from 221.5 s, and 5 then 3 at 260–261.5 s: five warbots, five minds, the builder gone at 237.1 s. The engine held a build's mind for the whole build; it sweeps at each takt now ([23-economy](docs/23-economy.md)). ~~The 4 before any build~~ — **read** 2026-09-21: every placed robot takes a mind as it is made, the hero, the builder and the transport among them, so 4 of the 7 are free.
- [x] ~~The direction of the ore a mine's and a storage's loading places move by themselves (`0x10019482`, `0x100195b8`), and unit property `0x208`~~ — closed 2026-09-22: every move goes through `0x100155f0` (amount, giver, taker). A mine's loading place gives to a transport or builder (`0x10019580`); a storage's unloading place takes from a transport and gives to a builder (`0x100196cd`, `0x1001973e`), at the smaller of the giver's efficiency × `Transfer_Ore_OffBoard` and the taker's `Transfer_Ore_OnBoard` — 1 a second at a small mine, 5 at a large, and 0 from a transport, which has no class-26 part — shared `dt / n` among the place's occupants (`0x10019493`). `0x208` is `MBehaviour+0xa64`, written only by the constructor and message 7 (`0x10006266`): docs/13's word not simulated in single play, and not among the 15 property names the 864 objects carry. Now modelled; on Mission 03 a transport fills in 19.8 s rather than 20 ([23-economy](docs/23-economy.md)).
- [x] ~~[M12] Batteries and efficiency read from a building's root controller only; the economy timers' random source~~ — closed 2026-09-22: the fill and capacity functions (`Control.dll:0x1002b42b`, `0x1002b4e9`) cover every class-19 slot, and a fitted part takes over its slot, so on 53 of 76 building assemblies the `i_pws_f_*` parts stand in the root's figures: 20/50 becomes 16 held and 1,000 a second, 19.5/51 24/1,500, 20/52 32/2,000; efficiency is unchanged on all 76 (control: the same walk without the parts gives back docs/23's 19.5–20 and 50–52). That a building attaches its parts as a robot does is *inferred* — a stand-in line below. The distribution step draws on `Behavior.dll`'s own unseeded `rand()` (`0x1004ce3c`, ×214013 + 2531011, starting at 1), the power tick's jitter on `Control.dll`'s shared 16-bit shift register, 250 ± 31.25 ms. Engine fixed for both ([23-economy](docs/23-economy.md)).

**Mission 03's script and recording**

- [x] ~~Why `T03_H03` and `T03_H02` never show in the recording.~~ — closed 2026-09-29: **the hero never stands in route 4 or 5**. The script gates each message only on the route test on id 1 and the enter-from-no-route latch — no objective, flag or earlier message is asked, and a voice asked for behind another is queued, never dropped. The radar's two still marks, the transport and the builder (`tut3_p.dat`'s radar is 250 m), each fix the hero: over 143.5–158.5 s, 41 frames whose two fixes agree within 6 m lie on one line with 1.1 m of scatter, heading 339.5° at 14.1 m/s, which passes 8.2–8.3 m north of route 4's corners and 21.3 m south of route 5's; after 164 s the hero stays at the bunker's pod, the command panel up in every frame sampled from 180 to 420 s. The engine's route reports and latch already matched the read ([34-progression](docs/34-progression.md#seen-in-a-recording-1)).
- [x] ~~Which of the generator's exits the recording's hero used (the south one is inferred), and whether a shot door opens sooner than an approach.~~ — closed 2026-09-29. **The south way**, *measured*: the generator's grey mark and the warehouse's blue mark fix the hero, agreeing with the target panel, crossing the south exits' row (model y −64.24) at about x −8, between exit 54 (−13.07) and 51. **A shot beats an approach whenever it is fired from outside the reach**: the hit's opener has no range, where proximity needs a child within its radius and the capsule's. In the recording **the hero shot both doors open before reaching them**: the generator's beam at 110.7 s with the hero about 10 m short of its leaves' reach, the corridor showing by 111.4 s; the bunker's at 166.93 s with the hero about 21 m up the ramp, the door lowering at 167.23 s with the hero still about 16 m back, where proximity would have started it at about 168.1–168.3 s (the target panel's transport distance read every 0.2 s). The generator's south doorway is two class-12 leaves, components 4 (`i32`, node 13) and 5 (`i31`, node 14); their faces' flags exclude them from no round's query, so a shot opens one leaf and not the other, now pinned. docs/24 had the hero at the bunker ramp's top at 164.0 s; it was at the exit then, and at the top about 166.1 s. The engine was right ([24-motion](docs/24-motion.md#a-shot-opens-a-door--read-and-seen)).
- [x] ~~What component property `0x200` is (taken to be the door's node: all 56 door components' nodes match their channels').~~ — closed 2026-09-29: **the component's node, for every class**. The opener walks the control system's own `IDeviceManager` (interface `0x204`, kept at `+0x38`, `Control.dll:0x10007972`): slot 3 the count (`0x10008830`), slot 8 the class word (`0x1002c390`), and slot 6 (`0x1002bb40`) answers `0x200` at `0x1002bc1f` with the component's `+4` and no class test — the `.ctl` record's node. The control: the weighing asks the same slot for `0x200` and then `0x100` and uses the first answer as a node index (`0x1000fbf5`–`0x1000fc31`). It is neither `IAnimation` slot 8's modes `0x200`/`0x201` nor contact flag `0x200`. The engine's `Building::shot` already matched the component's node ([13-control](docs/13-control.md#the-component-record)).

**Left by the ninth round** (2026-09-22)

- [x] ~~[M12] Whether the hero has a parent object in command mode: the object pick passes over any object whose `IGameObject` slot 3 answers nothing, and the engine never picks the hero.~~ — closed 2026-09-28: slot 3 is `CGameObject`'s parent (`AniMesh.dll:0x10017570`), which the pick asks at `0x100361f6`. Of the 36 handlers in the mode table `0x10104b18`, only boarding's detach (`0x100637f3`) and leaving's re-attach (`0x1006392b`) call slots 3–5 — the known pair, the control — and entering a bunker's view from foot (`0x10063ca0`) calls none. So **on foot the pick takes the hero** like any unit (kind 7, `PICK`), though a click on it selects nothing (`0x1007d0d4` refuses Type `0x1020000`); aboard a bot it is passed over; the satellite map's unit walk (`0x10072b70`) has no hero test. The engine never picked it; it now does on foot and on the map, the hero's place aboard *inferred* ([42-selection](docs/42-selection.md#the-hero-keeps-its-parent-until-it-boards--read)).
- [x] ~~[M12] The construction sphere's remainder: a code's groups run at the controller's next 250 ms step, where the engine runs them as the code is sent; its actions 1 and 2; what object class 2, in the kill's mask, is; and how the world query decides what lies inside the sphere.~~ — closed 2026-09-28, all four. **Timing**: `IControl` slot 19 (`Control.dll:0x10004800`) only stores the code, and the machine runs states only while its clock is not ahead of game time (`0x1000c2a5`), so a code waits for the next step and the states on its path play a step apart — all 250 ms on the 30 `fortif` controllers but the code-0 anchor's 5,000, jittered on 29 to 4.375–5 s; the dome turns back 40.25 s in. **Actions 1 and 2 are not properties**: they call `IAnimation` slot 8 with node 0 and modes `0x200`/`0x201` (`0x10002936`, `0x10002954`), hiding and showing the building's node tree. **Class 2** is stored, not returned: an agent's slot 11 answers `+0x6d8` (`AniMesh.dll:0x10002fd0`), which the load sets to 2 from a `WPNS` tag (`0x100031b2`), and no shipped object is one — the five `WPNS` records name `weapon.rlb` members that are not there, and the 864 placed objects are `BTLU`, `FORT` and `STAT`; control, the same search finds the `BULL` record `bld_l_01`. **Inside** is sphere against sphere: `IWorld` slot 3 (`Terrain.dll:0x10025f40`) takes an object whose own bounding sphere meets the kill's in 3-D (`0x10025d10`). The engine was wrong on all four; a building's real controller now plays its codes, and a tree whose sphere reaches in falls on Mission 01 ([32-builder](docs/32-builder.md#a-code-takes-effect-at-the-controllers-next-step--read-and-measured)). Left: [below](#mission-03-the-field-base).
- [x] ~~[M12] Telepresence's remainder: where a bot's auto-driver level is kept between takes; that a level 2 reached by the key leaves the camera the player's; the AI's repair decision and hit reaction at levels 1 and 2.~~ — closed 2026-09-28: the level is the unit record's `+0x9c` and stays there between takes — the take reads it (`0x10075027`), letting go writes nothing, and of 64 stores through `0x9c` in `iron3d.dll` eight reach a unit record, the panel's and the key's among them (the control). Boarding writes no level, so a bot left at 2 by its page is boarded at 2; Y works only in mode 1 or 2 (`0x10072645`). A take at 2 writes neither `+0x210` nor `+0x214`, so a 2 reached by Y leaves the camera, radar, seeker and repair the player's, and a 2 after a letting-go the AI's. At levels 1 and 2 the unit's takt runs: its repair decision switches repair through no Wizard word (`Behavior.dll:0x10019a80`, `0x100067c1`), and a hit asks for its attack at every level (`0x100064b0`). The engine kept one level for the play and dropped every hit on a driven bot; the level lives on each bot now, and repair and hits reach it ([40-command-mode](docs/40-command-mode.md#where-the-level-is-kept--read)). Left: [below](#mission-03-the-field-base).
- [x] ~~[M12] Whether a building's parts are attached as a robot's are: the part loop (`Behavior.dll:0x1001cd40`) is not followed for a building, and the engine's building batteries stand on it.~~ — closed 2026-09-28, **the ninth round's inference confirmed**: a placed building is made by `ArealMap.dll`'s copy of `CreateObjectFromScheme` (`iron3d.dll:0x100a411d` → worker `0x10015290`), a built one by `Behavior.dll:0x1001d440` from `CreateBuilding` (`0x10029286`), and the two workers are one routine twice: a building differs only in a sphere test against the buildings already standing, and otherwise falls through to the robot's loop over the root's children and the part loop (`ArealMap.dll:0x100158d6`, `Behavior.dll:0x1001da86`). `CBuilding` passes every message to its agent (`Terrain.dll:0x10057b55`), whose `0x80000020` case is the robot's attach (`AniMesh.dll:0x10001468`). The engine was right; its stand-in is gone, and a built Small Mine is pinned at 16 held and 1,000 a second ([23-economy](docs/23-economy.md#a-buildings-batteries-are-the-parts-fitted-into-its-slots--read-and-measured)).
- [x] ~~[M12] The power tick's shift register's seed, taken from an `Ngi32.dll` import by ordinal (`Control.dll:0x1000dc34`), and the 65 other callers of `Behavior.dll`'s `rand()` between two distribution steps.~~ — closed 2026-09-28: ordinal 52 is `ngiGetClocks` (`Ngi32.dll:0x100045b0`), the low dword of `rdtsc`, or of `QueryPerformanceCounter` without feature bit `0x20000`; `0x1000dc20` is a static initialiser run as the module loads, so **no two runs share a seed**. **"65 other callers" undercounted**: there are 66 direct calls, two of them inside the randomised timer that 49 places call, so **111 other sites in 41 functions** draw on the stream — 15 on timers every takt runs, 61 in tasks, 7 in the walker, 28 unnamed. A building's takt timer draws every 64–127 ms, so how many draws fall between two steps follows frame timing, and no run of the game repeats the sequence either. The engine's fixed seed and single stream stay as a fair model, the stand-in now a note ([23-economy](docs/23-economy.md#what-else-draws-on-the-steps-stream--read-and-counted)).
- [x] ~~With the site test's two steps, Mission 04 has **no** Small Research Center site: 0 of 7,225 20 m grid points at any of eight turns has all three exits, 80 m out, on walkable areals and a level basement besides. The mission captures its centre rather than builds one, so no play depends on it; whether the game refuses as widely, or the posing or areal test is off on that map, is not established ([32-builder](docs/32-builder.md#the-test-isplacementvalid--read)).~~ — closed 2026-09-29, **the ninth round's "no site" corrected: there are twelve**, and neither the posing nor the areal test is off. The three exits stand on the root node at (0, −80) and (±77.8, 54.7), 8–16 m past the `.bas` outer ring as the storage's and the mine's sit past theirs, but they make a triangle 155.6 m a side on a map only 9.7% walkable (78 of 737 areals). The 20 m grid at eight turns was too coarse: a 10 m grid at 32 turns finds 1 of 924,800, a 5 m grid at 64 turns **12 of 7,398,400**, in two patches about (670–705, 800–815) and (1025–1050, 1285–1330); the Enhanced Research Center's own site passes once it is taken away. Controls: the same posing puts 1,109 of the 1,137 exits of the 166 placed hall-way buildings on walkable areals, the Mission 04 centre's 3 of 3; on Mission 04 the test finds sites for the Light Tower (837 of 57,800), the Outpost (392), the Small Bunker (257) and the storage (12); and Small Research Center sites on Mission 03 (1,439 of 80,000) and Mission 02 (22 of 57,800). The engine was right. Whether the game shows the same few is not seen: Mission 04 gives the player no builder ([32-builder](docs/32-builder.md#the-test-isplacementvalid--read)).

**Left by the tenth round** (2026-09-28)

- [x] ~~[M12] The line under the commander's map, naming what the cursor points at on it: the clan sprite table it draws from (the game's `+0x2c`, then `+0x20`) and the relations `0x10039440` and `0x10039460` that colour it. Not drawn ([35-hud](docs/35-hud.md#the-commanders-variant--read-and-seen)).~~ — closed 2026-09-29: the table is the screens object's eight clan signs, the unit markers' own 32 × 32 cells of `icons` along y 224, taken at the owner's clan record `+0x14` × 0x8c (`0x10073a80`). The two relations ask the player's clan's SuperAI (slot 8) for its word toward the object's clan and answer whether it is 0 and whether it is 1, so the sign is red `0xffff0000` for a hostile, grey `0xff808080` for a neutral and `0xff8080ff` for the rest, the player's own clan holding 2 toward itself. An icon piece (`0x1009a7a0`) is 19 wide with its sprite 2 in: a building gets sign, icon and an empty 19, a unit sign and two icons, nothing a 57 box; all put the emitter at x 436 and a 183-wide bar from 446. *Seen* at 421 s: a red sign at 382.7–394.7, two pale red icons, *"SFW-2 Warrior [patrolling]"*, the box ending at 435.3 and the green at 446.7. The engine drew nothing; it draws the line now ([35-hud](docs/35-hud.md#the-commanders-variant--read-and-seen)).
- [x] ~~[M12] Telepresence's last part: which units the bind's own let-go reaches, by their object id's third byte against the level's `+0xad4`; and a hit on a bot driven at level 0, which the game gates at once, leaving the attack on the stack for the letting-go, and the engine at the behaviour's first takt after it ([40-command-mode](docs/40-command-mode.md#what-the-ai-does-at-levels-1-and-2--read)).~~ — closed 2026-09-29: an object id's third byte is the player number `World3D.dll` files the object under (built at `0x100055f0`, read back by `GetIGObject`, `0x10007860`); the game stores `GetNetPlayerNum`'s word in both `+0xad4` and `+0xad0`, the player's clan (`0x1005cbd4`, `0x1005cbe1`), and `CreateObjectFromScheme` files units under that same number (`ArealMap.dll:0x10015dc9`). In all 22 single-play missions the hero is clan 0, so **the let-go reaches every unit**: all 249 placed units — 55 of the player's clan, the 22 heroes among them, 144 enemy, 28 nature and 22 neutral — and whatever a factory makes; only a network game's mirrors come under another number. The engine's default already matched. The level-0 hit waited for the first takt after the letting-go; it is now gated as it lands (`Behaviour::hurt_now`), the attack waiting on the stack — **for nothing, corrected 2026-12-13**: the letting-go empties the stack and the attack with it (*Mission 04*) — and the stand-in is gone ([40-command-mode](docs/40-command-mode.md#which-units-the-bind-lets-go--read-and-measured)).
- [x] ~~[M12] Which robots answer query 2 (slot 4, `edx` 2, the one that names a *Tiny Tower*) with 0 or less: a walking warrior that does gets the towers' building cell for its first panel icon and a blank second (`0x10077342`–`0x100773d1`), and the engine draws the towers' cell alone ([41-commander](docs/41-commander.md#the-box)).~~ — closed 2026-09-29: the record's `+0x64` is the unit's `IDeviceManager`, and query 2 its id 2, **the batteries' capacity** (`Control.dll:0x1002b4e9`): over the class-`0x13` components it answers the first capacity below 0 at once (`0x1002b519`), else the sum when that is above 0, else nothing. **17 of the 374 robot designs** under `UNITS` are *Tiny Tower*s, every one a walking warrior on the *Small Tower* chassis `R_B_06`, whose own unslotted battery is −1; the control: 355 answer above 0, and the 2 target dummies, with no battery, answer nothing — the recording names one *SSW-1 Warrior*. 28 of the 267 placed robots are, in 7 missions. A building row's icon stands in the same 19-wide piece (`0x10096339`), its buttons from x 85, not 86. Along the way: every unit the game names raises its clan's count — the hero, animals and *Tiny Tower*s too (`0x10075eb2`) — and the engine skipped the hero, naming Mission 03's builder SWB-1 where the recording shows SWB-2. The engine was wrong on the icons, the piece and the count; all fixed, units counting in the clan they were placed in ([41-commander](docs/41-commander.md#the-box)). A *Tiny Tower*'s −1 battery is a line [below](#mission-03-the-field-base).
- [x] ~~What the seven other `AniMesh.dll` routines that test node flag 1 leave a hidden building out of, and so whether a building going up still stops a ray or is struck; the engine keeps it out of everything until code 0 ([32-builder](docs/32-builder.md#not-established)).~~ — closed 2026-09-29: the sweep finds 9 sites (the draw's two the control), and of the seven others six read node records — the subtree draw (`0x100101d0`), the segment query's node visitor (`0x10010dc0`, `IJointMesh` slot 10 under `IMesh2` slot 6), a point-inside test (`0x100106d0`), the two walk-face queries (`0x1000ce90`, `0x10015b60`) and the push-out (`0x1000dfe0`) — each passing a hidden node over; the seventh (`0x1001db51`) is a C runtime routine's argument. The sphere (`IMesh2` slot 9) reads no node. So **a building going up stops no cursor ray, sight ray or round, is not stood on and pushes no walker**, but the object pick still takes it by its sphere, answering kind 2, and its own kill never does (mask `0x414` has no class 3). Behavior's hall-way searches pass it over by the same flag: the refit's dock pick, a factory's creation vertex, the transport's mine and storage. **The engine was already right** — the queue's "out of everything" was loose, its pick answering kind 2 — and a test pins it ([26-damage](docs/26-damage.md#what-a-hidden-node-is-left-out-of--read)). Two remainders are a line [below](#mission-03-the-field-base).
- [x] ~~The Guard row's place is the first point on the pending unit's list, and nothing empties the list as the pick opens, so a unit still holding another pick's points would patrol about the first of them (*derived*). The engine keeps points only on the pending pick, as for Route ([42-selection](docs/42-selection.md#the-guard-rows-pick--read)).~~ — closed 2026-09-29, **the tenth round's derivation overturned**: every order row with a target passes through the executor's tail `0x1007bab8`, which **empties the list** (`0x1007bac4`–`0x1007bad0`) before it sets the pending byte (`0x1007bad5`). The list is an (x, y) vector at `+0xc0`–`+0xc8`, appended by kind 8, kind 12 and Route's first stage, and erased by that tail, the Go (`0x100792f6`), the upgrade (`0x10079106`) and the pending routines after their orders, so the Guard's place is always the one clicked, as the engine had it. One edge the engine had wrong: a band started on a building leaves the Guard pick open with no pick mode and can leave the pending unit out of the selection, and the game then drops the pick with no order (`0x1007a17a`) where the engine ordered it; fixed and pinned ([42-selection](docs/42-selection.md#the-guard-rows-pick--read)).
- [x] ~~Why the game spares a clan whose slot a joining player has taken from the network rule that keeps
  a new building 400 from another clan's base point, and whether players already in the session as the
  game starts count as joining~~ — closed 2026-12-15, the second half *read* and the first *inferred*:
  **on the host, every other player counts as joining.** Each machine makes its DirectPlay player in
  `Run` (`iron3d.dll:0x1005c989`, the net manager's slot 23, `Net.dll`'s CreatePlayer) just before
  `stdInitGame` (`0x1005cadb`), nothing received between, and a client's start (`World3D.dll:0x10013750`)
  waits up to 120 s for the host's echo `0x3eb`: of World3D's four uses of it, the wait's test and reply
  (`0x10007603`, `0x10007621`) and two sends in `0x100088f0`, the host's check of a new player, which
  only the create-player handler runs, and it raises 5 (`0x1000710f`). The host's own slot arrives as
  message 4 (`0x10014282`), which clears its computer flag and leaves the byte. So the host keeps its
  buildings 400 only from the computer's clans' base points; a client marks only players who come after
  it, its start dropping every system message queued before the echo (`0x100075d8`), that the ones
  already there are never announced to it *inferred* from DirectPlay. The controls: of 26 reads of
  World3D's callback pointer 24 are calls and only `0x1000710f` raises 5 or 6, where the same sweep finds
  docs/34's five 3s and two 2s; the computer flag has six stores and the player flag three. Why is not
  read; that the rule guards the bases the computer plays is *inferred*, the byte being set only where
  the slot's computer flag is cleared. Network play only; the engine needs nothing
  ([32-builder](docs/32-builder.md#not-established)).

**Left by the eleventh round**, closed 2026-10-01

- [x] ~~What the quick save and the quick load do~~ — closed 2026-10-01, **read**, **measured** and
  **seen**.
  - `CMD_QUICK_SAVE` and `CMD_QUICK_LOAD` are 753 and 754, the last two rows of `iron3d.dll`'s
    command table (`0x100726f8`). **The quick save** (`0x100a5030`) takes the save index's slot 6,
    the seventh, which the save page does not list: it names it string 6245, *"Quick Save"*, clears
    its empty flag, hands its filename to the one save writer (`0x100a1590`), and posts string 6246,
    *"Game saved..."*, from the system. It is refused in the training campaign, a network game and
    unless the state word is 4; a briefing passes no key that far.
  - **The quick load** (`0x100a51e0`) asks whether slot 6's file exists; if not, nothing happens; if
    so the game **exits with code 4**, which nothing else hands the exit, and `iron_3d.exe` runs the
    same game object again with no shell between. It does not ask the state word, so it works on the
    outcome's panel.
  - **The failed panel's L** opens the shell's load-game screen, which lists all seven slots; it
    loads nothing itself.
  - *Measured*: `saveslots.cfg` holds seven slots; six are filled with files on disk, and the seventh
    reads `empty` with no `slot7.sav`, so the quick slot was never written on this install.
  - *Seen*: Part 6's load after the loss at 13:55.8 is ten frames of *"Exiting..."* and the loading
    screen, no shell — F8, where the first pass had it as L. Part 6 26:14.5 and Part 6.5 13:39.0 are
    quick loads too, and Part 6.5 has two more, at 7:22.85 and 7:50.07.
  - **A save does not pause**, and **the clan's takt is on the wall clock** (`ai.dll:0x100017ae`,
    `timeGetTime`); a load restores the clan's seconds clock. The 50 s by which Part 6.5's first raid
    warning trails Part 6's are the two loads, 52 s of play discarded.
  - The engine bound neither key. It now keeps the play itself on F7 and puts it back on F8, a
    stand-in in two rows ([14-controls](docs/14-controls.md#quick-save-and-quick-load--read-and-seen),
    [17-saves](docs/17-saves.md)).
- [x] ~~[M12] The game menu's save page and the shell that *Load game* and *Quit game* hand the
  mission to~~ — closed 2026-10-01, **read**. The page (`iron3d.dll:0x100669a0`, draw `0x10066d50`)
  is the title 5086, six slot widgets, *Save* and *Cancel*; typing appends letters and digits to the
  name already there up to 16, which is why the six installed names are "empty" and three to eight
  letters. The index object (`0x1008c300`) rewrites `saveslots.cfg` whole from its constructor,
  destructor and each setter. The exit codes are enumerated, seven callers of `0x10061a30`: 3, 1, 1,
  1, 2, 3 and 4. What is left is queued: a quick save's own bytes, what a save keeps of the
  interface, and what `Run` does when a slot's file is gone
  ([39-boarding](docs/39-boarding.md#the-game-menu--read), [17-saves](docs/17-saves.md)).
- [x] ~~A *Tiny Tower*'s battery of capacity −1: how the power tick spends a −1 battery on a unit~~,
  and with it the stand-in's ~~[M4] how a building's gun capacitor refills~~ — closed 2026-11-10,
  read and measured, **and the engine was wrong on both.** **A −1 battery is no store.** Its slot 5
  (`Control.dll:0x100229a0`) skips the store's cap when value 0 is 0 or less (`0x100229f4` →
  `0x10022a4f`) and gives output × charge × condition × dt every tick; slot 6 skips the drain when
  value 0 is below 0 (`0x10022a80`); the fill setter passes it over (`0x1002bb0e`), so its charge
  stays the constructor's 1 (`0x100218ee`); and the fill, id 1, answers 1 as its walk meets one
  (`0x1002b46f`). It is an endless source at its output rate. *Measured*: every negative capacity in
  the install is −1, and **0 of 411** unit batteries and **0 of 182** building batteries hold 0; the
  17 Tiny Towers give 1,000 a second beside a fitted 31,000 at 34.5, the 7 animals 250, the 15
  bunkers 15 to 25 and the 2 generators 55. A store pays for what it gives at its condition, slot 6
  taking level × given ÷ (capacity × condition) off its charge (`0x10022ab0`–`0x10022acf`), where
  the engine divided by the capacity alone. **A building's guns are served on the same tick from its
  own batteries**, on channel 4: 27 of the 76 building assemblies carry guns, every one with a
  capacitor of 0.1, placed 31 times in 16 missions. The engine dropped the −1 battery and served
  every building gun at a level of 1; it keeps the battery, reads it full and serves a building's
  guns from its batteries at their node's condition, and the stand-in row is gone
  ([23-economy](docs/23-economy.md#a-battery-no-capacity-holds--read-and-measured),
  [41-commander](docs/41-commander.md#the-box)).
- [x] ~~What a building going up is still reached by: what interface `0x20` slot 3 answers for a
  node hidden by action 1, and whether Behavior's hall-way searches pass over a building in the
  second between its showing at 40 s and its sphere's end at 41 s.~~ — closed 2026-11-10, read,
  **the engine right on the blast and wrong on the transport.** **Slot 3 answers a hidden node with
  its own sphere**: the falloff's request (`0x100436e0`) sets its fourth word to 1 (`0x100126f5`),
  which takes the one-node path (`AniMesh.dll:0x1000f3c5`), reading the node's matrix and its
  stage's level-0 slot (`0x100124d0`) and never the flag word; the sweep for that flag finds the
  same 9 sites as before, the draw's two among them, and none on this path. So a blast hurts a
  building going up as one standing, as the engine had it, now pinned. **None of the four hall-way
  searches reads `0x20c` itself.** The refit takes its buildings from `0x100156b0`, which passes
  over one whose `0x20c` reads 1 (`Behavior.dll:0x10015732`), so a building going up is no dock for
  its whole 41 s, as the engine had it. The transport's mine and storage picks pass over a hidden
  vertex alone, and its route then asks the building it picked for `0x20c` (`0x10032917`,
  `0x10032944`) and, while that reads 1, clears the walker (`0x1003c540`) and waits, asking again
  each tick (`0x100324d3`, `0x100325dd`). So between 40 and 41 s a transport takes the new mine and
  waits for it, where the engine passed it over and, with no other mine, ended its task; it waits
  now, pinned on Mission 03 at 40.5 s. Whether a production order reaches a factory whose task is
  still the sphere's is queued
  ([26-damage](docs/26-damage.md#what-a-hidden-node-is-left-out-of--read),
  [32-builder](docs/32-builder.md#transporting-ore--read-and-measured)).
- [x] ~~[M12] A save's own bytes: a quick save's file; what a save keeps of the interface, and what a
  load does with a hero saved aboard a bot; and what `Run` does when a slot's file is gone~~ — closed
  2026-12-15, all three read and none seen, **the engine wrong for the second**. **A quick save's bytes
  are a slot save's**: the writer `0x100a1590` takes one argument, the file's name (`ret 4` at
  `0x100a1947`), and its three callers push only that (the coordinator counted them); F7 saves in play
  and the page under the paused menu. **A save made aboard loads aboard**: the triple `1, id, id` is the
  interface `CState`'s own save (`0x10063130`), a 1 and the logical ids of the unit and the building in
  the stack's first mode-1 record, the bot boarded from foot, and the loader reads it back
  (`0x10063260`) and enters mode 1 with that unit on a fresh stack (`0x10062bc0`, `0x100a357a`), which
  boards it; any view or menu over the bot is dropped, and every other save loads on foot, as the
  recording's bunker save does. On load the game's object callback puts the hero under `+0xae0`, 12
  over the ground (`0x10060420`), before the boarding takes it out. All 6 installed saves hold
  `1,-1,-1`, the landscape their only parentless record and all 60 units in the tree; no recording shows
  a load aboard, the 13 *"Game saved..."* boxes of Parts 6 and 6.5 all on foot or in a command view. The
  engine now boards the bot again, pinned by a test made from the game menu over the cockpit. **A missing
  slot file ends the game**, *derived*: `Run` opens and reads without testing the open (`0x1005de94`,
  `0x1005dea5`), `fread` reads the null stream's `+0xc` (`0x100b4914`), and neither `Run` (FuncInfo
  `0x100f51f8`) nor the exe's loop (`0x401190`) has a handler; the control is the level's own loader,
  which tests both its open and `SLOT` (`0x100a2cb5`, `0x100a2ced`). The engine refuses such a file and
  says why, a departure kept ([17-saves](docs/17-saves.md#loading--read-and-seen),
  [14-controls](docs/14-controls.md)).
- [x] ~~[M12] How the save page shows which slot is selected, and its caret's timer~~ — closed
  2026-12-15, read, **the engine wrong for both**. **Nothing marks the selected slot**: a slot's colour
  comes only from its hit test of the cursor (`0x100660ef`–`0x100660fb`), and the page's draw
  (`0x10066d50`) reads no index. An open slot draws its text in that colour and its caret as a filled
  rectangle from one past the text to six past, the font's height and one tall, in `0x80149614`. The
  caret shows while less than `+0x40`, 1.0 s, has passed since its stamp `+0x3c` by `getTimer` slot 3,
  and a draw that finds more than 2 s gone stamps it again (`0x10066166`–`0x10066352`). `getTimer` runs
  on World3D's game time (`0x10032a38`), which only the queue's takt moves (`0x10006c44`) and
  `stdCalculateGame` skips while `PauseGameTime` holds (`0x10013a3e`): the menu pauses the game, so **the
  caret holds still** from its second draw (*derived*). No recording shows the page. The engine had the
  selected slot white and the caret blinking each half second of real time; it now follows the read on
  the play's clock, the stamp made with the page each time it opens, a departure only for a slot opened 1
  to 2 s of play after the last ([39-boarding](docs/39-boarding.md#the-game-menu--read)).
- [x] ~~Whether a production order reaches a factory whose own task is still its construction sphere's~~
  — closed 2026-12-15, read, **the engine wrong**: **it is refused.** `0x100299a0` is
  `M_Task_Construct`'s `SetTarget` (vtable `0x10059b24`, slot 3), finding the creation vertex its first
  step, so both readings of it stand. While a building's head task answers order 18 (`ShowUpgrade`,
  `0x10035ee0`), `MakeNewOrder` (`0x10004280`) tests that before the insert mode and lets only another 18
  through (`0x100044ab`–`0x100044c3`, re-read by the coordinator), answering 0 to anything else, and
  `AddOrder` (`0x10004a90`) hands a building straight to it: the factory panel's order 12
  (`iron3d.dll:0x10087181`), the batch loop's restart (`0x10086f7f`) and function 15's order are refused,
  not queued and not started, the panel clearing its file and batch word (`0x1008718c`–`0x1008722a`) and
  function 15 answering 0. An upgrade's 18, given replacing (`0x100335df`), clears the task stack and
  stops a build under way, whose stop frees the clan's reserved mind (`0x10029983`). The engine had
  started builds on factories going up, answered 1 and let an upgrade run over a build; a unit test and
  two Mission 03 install tests pin the read ([36-factory](docs/36-factory.md#what-a-factory-going-up-takes--read),
  [26-damage](docs/26-damage.md#what-a-hidden-node-is-left-out-of--read)).
- [x] ~~Whether the HQ camera's ride holds while an HQ patrols~~ — closed 2026-12-15, read, **the
  engine right**, and **a premise of this queue corrected**: the ride's test is Mission 04's HQ
  (`tut4_hq.dat`), not Mission 03's. The mode-3 follow (`iron3d.dll:0x10037e00`) takes its figure from
  the HQ's kind-2 matrix every update (`0x10037e3d`–`0x10037e6e`) and reads nothing else of it, not its
  heading, its order or a patrol's leg; the yaw is the camera's own and the move reads only r
  (`0x100382e9`), so a patrol carries the camera as a go does, lagging only when the HQ moves more than
  3 m on an axis between two updates, which is then chased at the ramped 125 m/s. **The 14 m was the HQ,
  not the camera**: on the engine of 2026-09-29 the patrolling HQ jumped 14.8 m in one tick, and the
  camera closed it in 20 frames by the read's rule; bisected over 154 commits, the jumps went with
  `b3adbc9` (10.9 m to 3.7) and `c16c443` (to 0.24). The test now runs 600 frames of the go and 1,800 of
  the patrol, over 60 m, and holds the camera within 3 m, where the engine keeps it within 0.2; it fails
  on `f438a8e` at 4.4 m. The recording's HQ reads *[patrolling]* from 92.5 to 157 s but its icon keeps
  its place from 120 to 150 s, so the ride is not seen through a patrol
  ([40-command-mode](docs/40-command-mode.md#an-hqs-command-mode-mode-3--read-and-seen)).
- [x] ~~What Alt+F toggles under `DEBUG_KEYS_ON`~~ — closed 2026-12-15, read: **a debug monitor, and
  nothing else**. Alt+F (`iron3d.dll:0x100717de`–`0x1007181c`) flips the first byte of an object kept at
  `0x1010b5cc`, made only with the key on (`0x1005cbef`), hidden at first, and loading six switches from
  a `debugmon.cfg` the install does not have. Its accessor `0x10059d30` has 11 calls and its address is
  never data (the coordinator counted both); the byte's two readers are Alt+F and the game's draw
  (`0x10060bea`–`0x10060c69`). It draws green text upward from (5, 460): a network game's bytes a
  second; the counts of objects, buildings, bots, bullets, cameras and research trees; the frame rate now
  and on average; the view state by the game's own names, 1 TURRET, 2 HQ, 3 OUTER, 4 SPECTATOR, 5
  BRIEFING and 6 BUILDTURRET (`0x1005a810`); and the `CState`'s mode, state and stack. The engine needs
  none; the other debug keys the sweep found are queued
  ([40-command-mode](docs/40-command-mode.md#altf-the-debug-monitor--read)).
- [x] ~~What the other keys under `DEBUG_KEYS_ON` do: plain D's `all_map`, and I, O, P and [ calling
  `PressDebugKey`~~ — closed 2026-12-15, read: **seven keys, two more than the line named.** The character
  handler's second table (`iron3d.dll:0x1007124c`, `0x44`–`0x77`) takes D, I, O, P, W and [ only with the
  game's `+0xea` set, and the key-down handler adds Scroll Lock (`0x1007105c`).
  - **D** marks every building and unit on the map. It flips `all_map` (`0x1005a8b0`, its only call),
    whose reader (`0x1005a850`) is called twice (`0x10034833`, `0x100776ed`); both calls skip the
    clan-sight test (`0x1007e660`) while it is on. The monitor's five other switches have no reader.
  - **W** draws in wireframe. The scene camera's flag `0x10` goes to its buffering camera
    (`Terrain.dll:0x10084a88`), which draws with fill mode 2 and no fog (`0x10081c1e`, `0x10081d74`),
    over a screen filled black (`0x10060929`).
  - **Scroll Lock** locks the keyboard: `World3D.dll`'s `stdLockKeyboard`, and keys going down are
    dropped (`0x10010f04`).
  - **I, O, P and [** call `Behavior.dll`'s `PressDebugKey` with 1 to 4 (`0x10002fa0`). It is also gated
    by `Behavior.ini`'s `UseDebugKey`, which the install sets to 1 (the coordinator looked). I steps
    `ShowVectors` and `ShowMessage`; O flips `NoZBuffer` and `ArealMap.ini`'s `HallWay_NoZBuffer`; P
    flips `ShowAreals`; and [ flips `Areal_NoZBuffer`.

  What they show is drawn only by the debug pass (`0x10060a86` → `0x100611e0`), which runs with `+0xea`
  set; a sweep of nine modules finds its two messages, `0x67` and `0x131`, sent nowhere else. `+0xea`
  has 10 readers among 12 accesses. The control is Alt+D (`0x1007182b`) and Alt+F (`0x100717e3`), both
  found. Whether the two `ArealMap.dll` depth switches are read on any other path is not followed. That
  is not queued, since nothing in the install reaches them. The engine needs none of it
  ([40-command-mode](docs/40-command-mode.md#the-other-debug-keys--read)).

## Mission 04, *Teleport*

Added on 2026-09-15 against `f26ffd8`, after M13 made the mission winnable end to end along the
briefing's route. The 7 lines the eighteenth round left were worked in the nineteenth, on 2026-12-15:
4 closed and 3 narrowed, with 1 new line for a design's speed. The 4 left were worked as the
twentieth round, against `a8d63ef`: all 4 closed, the section left the queue, and 2 remainders went
to *Sky and rendering* and *AI, scripts, packages and economy*. [40-command-mode](docs/40-command-mode.md#not-established),
[16-research](docs/16-research.md#not-established), [27-ownership](docs/27-ownership.md#not-established),
[31-packages](docs/31-packages.md#not-established), [34-progression](docs/34-progression.md#not-established),
[24-motion](docs/24-motion.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[35-hud](docs/35-hud.md), [41-commander](docs/41-commander.md#not-established)

**Where the engine is weaker than the game**

- [x] ~~[M13] Which of Mission 04's hero, helicopter and HQ holds no mind. The recording's factory shows one free of three once all three are the player's, and Mission 02's shows the hero holding one; the engine lets the HQ taken by Enter hold none, or the build could never start. Mission 03's "4 free, five built" may be the same question.~~ — closed 2026-09-21, from Mission 02's round: **the HQ**. Every unit a mission places takes a free mind as it is made (`ArealMap.dll:0x100152ba`), and the `Capture` that Enter runs on a unit writes none (`Behavior.dll:0x10009051`), so of the three the HQ taken by Enter holds none and 3 minds leave the recording's one free. The engine was right; its stand-in comment and M13 row are gone ([23-economy](docs/23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
- [x] ~~Mission 02's leaving places moved with the joined sphere~~ — closed in M14: the ground contact holds a machine about its node sphere's centre with the joined sphere's radius (read), so a landed L-2f stands 9.67 over flat ground (9.30 since the node sphere was read anew, 2026-12-13) and the whole island lets the hero out. The recording's 11 on landing and the hero's 3 on the same ground fit it ([24-motion](docs/24-motion.md#finding-the-ground--read), [39-boarding](docs/39-boarding.md#against-the-recording--seen)). Open still: see [Mission 02](#mission-02-the-constructor).

- [x] ~~[M3] The ground contact runs once a frame (message `0x1c`, read), but the engine runs it at
  state steps, and moving it waits on walking from the held ground face.~~ — closed 2026-12-13, read
  and in the engine. The body and each contact point keep a held face of their own (the contact's live
  record `+0x40`, its last ground point `+0x28`) and walk from it through `CWorld::FindWorldFace`
  (`Control.dll:0x1001a627`, `0x1001ad1a`), at most 24 faces and cos 80°, before either searches. A
  walk ends where a node does: all 674206 neighbours of the 435 meshes lie in the naming face's own
  slot. Only the constructor, the attach and the contact write a held face, 9 of 30 copies of a face
  record standing outside the contact and 5 of those on the stack. The symptom was made a test first:
  held on W at the Small Bunker's sinking door the hero's origin fell to −0.03 m over the floor, and
  now stays at 1.25 or more in all 208 frames. Both stand-in rows are gone and two came in, queued
  under *Motion* ([24-motion](docs/24-motion.md#finding-the-ground--read),
  [24-motion](docs/24-motion.md#collision-between-objects--read)).
- [x] ~~Turret pitch and altitude as the user saw it.~~ — closed 2026-12-13, *seen*, the engine right.
  Pitch moves neither figure: Mission 02's L-2f holds altitude 154 for 29 s through sweeps of the
  sight. Rising ground does: in Part 3, 17:32.0 to 17:34.5, an L-2f on W alone goes from 168 to 182 at
  77, its level speed, where climbing itself it reads 85, and holds 182 as the ridge falls away, which
  the coordinator read off the frames. The component setter passes x alone to the body
  (`Control.dll:0x1002ec23`), and the one mouse-Y row of `m2.tbl` is the turret's. Three runs on the
  player's keys that differ only in mouse Y keep one height in every frame. **Not shown**: that this
  is the very moment the user saw ([30-turrets](docs/30-turrets.md), [24-motion](docs/24-motion.md#a-flyers-height--read-and-measured)).
- [x] ~~[M13] The research box's name colour and its clip 5; the part preview draws larger than the
  game's.~~ — closed 2026-12-13, read. **There is no clip of 5**: `iron3d.dll:0x100670d0` only stores a
  rectangle, and everything is placed from the corner it leaves. The name is drawn in colour 0, which
  keeps the font's last (`services.dll:0x10001d0d`), and the text before it is the page's title, in
  `0xffffffff` (`0x10083afa`). The preview's camera stands off the part's node sphere, 6.09 on the
  Large Battle Turret where the engine took its vertices' 4.76, and the silhouettes now agree to about
  a pixel ([41-commander](docs/41-commander.md#what-it-draws--read)).
- [x] ~~Tooltips and the selected unit's white outline: not drawn.~~ — closed 2026-12-13, the route lines
  beside them *narrowed* and queued. 6243 on the batch icon is *seen* at 304.5 s, 6251 and 6252 on a
  row's button are read; the outline and its heading line are *seen* on the helicopter from 112 to
  158 s ([35-hud](docs/35-hud.md#the-panel-in-the-cockpit--read-and-seen)).
- [x] ~~What turns a unit's own two lights down by the floor it stands on~~ — narrowed 2026-12-15, read:
  **the stair's step is a colour**, × 0.83, 0.48 and 0.61 by channel, so no scale on a light's direction
  explains it, and **nothing read carries a colour from the unit, its parent or its floor**
  (*corrected 2026-12-18*: under camouflage the floor's does, for the camouflaged draw puts the floor
  face's material into every batch, and the step was the hero's camouflage; see
  [Sky and rendering](#sky-and-rendering), the pod room's panel figure). The draw
  item's material is the batch's own phase (`Terrain.dll:0x100454ac`–`0x10045524`, copied at
  `0x10045635`–`0x1004564e`), whose diffuse the lighter reads (`0x1004e026`–`0x1004e049`); the light
  manager's slot 7 copies a light record whole and turns only its place and direction
  (`0x1008036c`–`0x10080384`); a directional light's colour goes to the lighter as stored
  (`0x1004ecd4`–`0x1004ecf7`); and the mesh's handles to the two lights, `+0x264` and `+0x268`, are read
  by slot 28 alone (`AniMesh.dll:0x10005a13`–`0x10005b1e`), the displacement sweep finding both `lea` of
  the handle array as its control (`0x100070fc`, `0x1000b58f`). A writer that reaches the two through
  their manager by index is queued. `analysis/slotcalls.py 0xe 3` misses the two known colour setters
  (`0x10005a7a`, `0x1000b5c9`), a search that does not discriminate here
  ([10-sky](docs/10-sky.md#not-resolved), [35-hud](docs/35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).
- [x] ~~What reaches a unit's own two lights through their manager, not through the mesh~~ — closed
  2026-12-15, read, **a negative with its control, the engine right**: **nothing does.** All 72 of the
  install's index computations by a light record's stride, `0x5c`, are in `Terrain.dll` (the coordinator
  counted them again): 47 in the light manager's constructor and its 23 slots (vtable `0x1009c1f0`), and
  25 in five routines that read or copy light lists and store nothing through the index. Interface `0xe`
  is asked for four times in the install:
  - `AniMesh.dll`'s, at the mesh's `+0x28`, called 13 times. The pair's handles (`+0x264`, `+0x268`) are
    read by slot 28 alone, whose one caller is the set-up, and nothing else touches `+0x238` to `+0x26c`.
  - `Effect.dll`'s light emitter, which writes only the record its slot 12 gave it.
  - `iron3d.dll`'s model view, which lights only its own.
  - The gather's, which writes nothing.

  The gather takes a fresh pool entry for each draw (`0x1004aa70`), and nothing per floor reaches it: the
  room flag `0x200` is read only by the weather pass. A sweep for `0x200` tested after a camera's flag
  word finds none, where the same sweep finds the infrared `0x20` (`Terrain.dll:0x10084524`,
  `Control.dll:0x10023a49`). The control for the call search is the two colour calls
  `analysis/slotcalls.py` missed, `AniMesh.dll:0x10005a7a` and `0x1000b5c9`, which it lists. So the
  recording's dimming lies in nothing read up to the lighter. What it is, past the lighter, is queued
  under *Sky and rendering*
  ([10-sky](docs/10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured),
  [35-hud](docs/35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).

**The HQ's command view**

- [x] ~~[M13] Which bound a unit record's `+0x98` is: 8 × it is how far the camera rides behind
  the HQ. The engine takes the chassis sphere, 61 m, which the recording favours.~~ — closed
  2026-10-10 with the record's line under *Turrets, weapons and camera*: the radius of the
  cylinder in the box of all the unit's parts, 6.649 on this HQ, so **53.2 m** — and the
  recording favours that, by where the HQ's top stands in the frame and not by its width
  ([40-command-mode](docs/40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).

- [x] ~~[M13] What the game does when an HQ reached from a bunker's command view is lost in its mode 3
  (nothing read pops it), and how the stack reads after Enter in telepresence aboard an HQ.~~ — closed
  2026-12-13, read, and **the premise was wrong: something does pop it**. The frame walks the unit
  records for owner word `0xfffe` (`iron3d.dll:0x1005eaae` → `0x1007d6e0`) and hands each to the mode
  stack's own removal (`0x10062830`), which takes the front back one mode whatever it is (`0x100628f1`);
  after the boarded bot's test it asks the driven unit in modes 2 and 3 (`0x1005ecc6`) and the view's
  building in view states 2 and 6 (`0x1005ece0`–`0x1005ed37`). So a bunker's view comes back, and a
  view ends with its unit's turret too. Enter in telepresence aboard an HQ stacks 3 on 2, and Esc
  returns to the telepresence. The engine was wrong and follows it but for one case, kept as a
  departure: an HQ lost under the player's own telepresence leaves the game's mode 2 naming a freed
  record until Esc. Of the 22 single-play missions one places both an HQ and a bunker, C04 M02
  ([39-boarding](docs/39-boarding.md#what-the-frame-rolls-back--read),
  [40-command-mode](docs/40-command-mode.md#enter-in-telepresence-aboard-an-hq--read)).
- [x] ~~Why the HQ reads "[no order]" in its cockpit at 160 s after "[standing]" at 94 s.~~ — closed
  2026-12-13, read and *seen*: **the take clears the order.** The behaviour's mode setter empties the
  order list and the task stack whenever movement flag `0x10` turns over
  (`Behavior.dll:0x100067b0`, `0x1000689f`–`0x100068b4`), so on a take at level 0, the letting-go from
  it and Y to or from it. **The line's premise was wrong too**: the HQ is *patrolling* from 92.5 s, after
  a click on the map, in all 33 samples to 158 s. The engine kept a taken unit's order and does not now
  ([40-command-mode](docs/40-command-mode.md#a-take-empties-the-order-list--read-and-seen)).

**Capture and the maps**

- [x] ~~[M13] A contour vertex's areal flag word, which the engine has no areals for~~ — closed in M14: the engine reads the areal map, and a vertex counts on a walkable areal.
- [x] ~~The sphere behind `IBuilding` slot 15.~~ — closed 2026-10-10, out of the second
  sphere's line under *Motion, ground and controls*: **the building's construction sphere**,
  `Terrain.dll:0x1005c540`, named `CBuilding::GetConstructionSphere` by its own panic — the
  sphere round the `.bas` outer ring, plus 5, that the builder's dome is framed by, a patrol's
  octagon is drawn about while the dome runs, and a shield's bubble stands on
  ([26-damage](docs/26-damage.md#a-round-meets-a-bubble--read),
  [31-packages](docs/31-packages.md#not-established)).
- [x] ~~[M13] How a walker's path joins the hall way (`MGraph`), so which exit a capturer takes; whether a flyer touches down or hovers at its landing corner; and a flyer against a building's walls outside the hall way.~~ — closed 2026-10-31, read and measured, what is left queued: **there is no join.** A place on a building is a node of kind 6 ending the same A\* (`Behavior.dll:0x100422d0`, `0x10043220`), so the exit is whichever the search's early stop and random factor reach first, and a step from an areal to an exit queues an approach point, the exit + 3 × the unit vector from its first-linked vertex (`0x10038381`–`0x10038490`). Over 1000 plans from Mission 04's corner vertex 9 to the factory's pod, exit 67, the recording's, takes 971, the one beside it 21, the one at (823, 959) 8. It hovers, by the read alone: the corner place's word `+0x14` is 0, so it stands 15 over the ground, the recording showing the map rather than the helicopter from 118 to 150 s. A flyer outside the hall way is a walker, its points the search's, raised (`0x1003bfcc`). `Graph::route_into` is now the one search, which the engine lacked ([24-motion](docs/24-motion.md#how-a-walk-joins-a-hall-way--read-and-measured)).
- [x] ~~[M13] The escape's damaged-node test, and which paths a unit leaves a building by.~~ — closed 2026-10-31, read, what is left queued. Slot 16 answers the stage held below the count on the node of the face the unit stands on, so it is 0 for good on a one-stage node, and 112 of the 484 hall-way model nodes can read damaged. **The hall way is the only path a building has**, and a walker leaves by the vertex its place holds, six callers of `0x1003c3d0` writing it; a factory's bot holds its creation vertex from birth (variable `0x801`, `0x1001e153`), so that row was right. *"LEAVE IS TOO !!!"* is a real teleport: `MHallWay` slot 27 (`ArealMap.dll:0x1000be50`) gives the nearest vertex on the unit's joint, the unit moves there, and the task restarts; letting a unit go does the same (`0x10006c8d`), with no order at all where there is no vertex, as on 211 of 390 floors. **This corrects *a unit placed inside a building gets a patrol***: the log line at `0x1000ac4c` is followed by no order and nothing reads `+0xc30` or `+0xc38`, the control being `+0xc28` and `+0xc2c`, whose readers the same sweep finds. The engine was wrong and has the test and both teleports ([31-packages](docs/31-packages.md#which-paths-a-unit-leaves-a-building-by--read-and-measured)).
- [x] ~~[M13] The maps' contact list: the engine marks what lies in a player unit's radar range, not the list each unit's takt refills; and the scan's three signatures.~~ — closed 2026-10-31 for the rule, its frame queued. Computed over the 382 assemblies with a root controller against a fitted radar part (0.05, 0.7, 25) at full level, **0 go unseen**: with a shield on the least share of the range is 0.9595 at rest and the median 0.9972, the worst being the T-2 helicopter, seen to 239.9 of 250 m; under camouflage 43 stand under 0.9 at rest and 19 going, all heroes, the least 0.333, so a camouflaged hero is found at 93 m by a 250 m part. 71 of the 76 buildings weigh 20,000 kg or more — **wrong, corrected 2026-12-05**: a radar weighs a building through the agent its `FORT` record names, and 74 of the 76 weigh 75.8 million kg or more (*Damage, sensors and ownership*). **This refutes docs/35's guess** that a dummy gives off no signature: they weigh 8,025 and 74,538 kg. `Radar::sees` now runs the read test, and camouflage really hides the hero ([25-sensors](docs/25-sensors.md#who-the-rule-hides--measured)).

- [x] ~~[M14] What links Mission 04's Large Factory exit 67 to the ground.~~ — closed 2026-12-13, read:
  **the factory does.** A building's behaviour hands its own id to `OnAddStatic`, slot 44 of the system
  areal map (`ArealMap.dll:0x10022580`), as it attaches (`Behavior.dll:0x10006078`) and at each phase
  of its construction sphere that writes its contour (`0x10006243`). The footprint is its variable
  `0x203`, the `.bas` outer ring, and the areals under its own exits are relinked with it. **So
  buildings cut the areals**, which docs/24 had they do not. Of 1075 exits placed 28 stand off walkable
  ground, 11 inside a ring and 1036 are linked; calls through slots 44 and 45 were searched in every
  shipped DLL. The engine cuts every building's ring and searches every hall way
  ([24-motion](docs/24-motion.md#a-building-is-a-static-too--read-and-measured)).
- [x] ~~[M13] What the hall-way join left: the trajectory `Behavior.dll:0x1003fde0`, an exit on an upper
  storey, and the booking of hall-way places.~~ — closed 2026-12-13, read, the engine wrong in all
  three. Corners are rounded 3.5 either side, a link with a door is planned only once it is open and
  the points have run out, and the vertex held is dropped within 1; in the open a walker's leg is one
  point and a flyer's is cut every 20 m (`0x1003a480`). **Nothing weighs an exit's height**: the
  flyer-only links keep walkers off. A booked vertex stops only a unit whose head task is the escape
  (`0x10041086`) ([24-motion](docs/24-motion.md#a-leg-inside-a-building-and-its-doors--read-and-measured),
  [24-motion](docs/24-motion.md#a-legs-points-and-their-times--read)).
- [x] ~~[M13] What the escape's read left: the behaviour's `+0x34` at slot 12, the vertex a place holds,
  and a from-building escape's `LeaveOut`.~~ — closed 2026-12-13, read. `+0x34` is the game queue and
  its slot 12 the root, the landscape; a place holds the last vertex passed and the search starts
  there; `LeaveOut` is 20 to 70 past the **construction** sphere in 200 tries
  (`0x1002bfce`–`0x1002c0c9`), where docs/31 had the bounding one. `RESET PATH` is built with it. Found
  on the way: a site's clearing replaced units' orders, where the game puts the escape first and the
  orders resume ([31-packages](docs/31-packages.md#which-paths-a-unit-leaves-a-building-by--read-and-measured)).
- [x] ~~The helicopter's capture pace, and what held it still near (715, 847) from 362 to 402 s.~~ —
  *narrowed* 2026-12-13, 7 s of the pace queued. Over 12 draws the factory falls 81.3 to 83.3 s after
  the order and the centre 63.8 to 91.1 s later, the recording's 89.5 and 80.5, the engine's before
  54 and 42. After a capture the landing flag stays set (`Behavior.dll:0x1003036b`), so a flyer walks
  straight into the next building, as the recording's does. The hold is *derived*: the player's order
  at 286 s was by its path a refit, which had run out; on the engine a refit ends standing in 5 of 5
  draws, and the two searches never stop in 5 of 5 each
  ([31-packages](docs/31-packages.md#against-the-recording--seen)).
- [x] ~~[M13] The maps' contact list against a frame.~~ — closed 2026-12-13, read and *seen*. The clan's
  list is emptied and refilled every pass, and the only memory is a radar's answer, which stands its
  750 ms or until it is asked under another class mask (`Control.dll:0x100243b3`–`0x100243cf`).
  **Buildings fill it too** (`iron3d.dll:0x100333fc`), which the engine lacked. Mission 04's factory
  comes on with the helicopter 245 to 254 m off a radar of 250, and leaving, the centre's icon holds
  three frames at 254 to 263. A single frame tells the range to a map pixel, 6.6 to 7.8 m, and cannot
  part the hidden rim from the hold ([35-hud](docs/35-hud.md#the-panel-in-the-cockpit--read-and-seen)).
- [x] ~~Why the Teleport's map icon looks white at about 412 s, as if selected, when a main teleport's
  capture selects nothing.~~ — closed 2026-12-13, read and *seen*: **it is selected.** The opening
  selects any building before it asks its Type (`iron3d.dll:0x100626b1`–`0x100626ba` → `0x1007db80`),
  and the switch after it only opens nothing for a main teleport. At 410.43 s the Teleport turns from
  grey to white and the factory from white to light blue in one frame. docs/27's *selects nothing* was
  wrong, and the engine with it ([27-ownership](docs/27-ownership.md#taking-it--read-and-measured)).
- [x] ~~A selected unit's route on the maps, drawn as read and not seen~~ — closed 2026-12-15, *seen*,
  **the engine right**. Every keyframe of the twelve Let's Play videos, about one in 5 s, and two frames a
  second of the seven 960 × 720 recordings, 2,483 frames with a map open, were swept. Part 9 (*Dead
  City*, `jCwaTHDE8RM`) shows it at 17:14 to 17:35 and at 1:41, 10:59 to 11:24 and 12:35: four selected
  warbots on the cockpit's satellite map each have a pale green line from the middle of the mark to a
  3 × 3 pale yellow square, and at 17:32 all four swing to one new square, the place just clicked, and
  the units close on it (the coordinator looked at 17:30). The squares read (200, 198, 101) against the
  read's (200, 200, 100), 13 to 14 pixels at 4.46 a layout unit; the lines read red and blue at the read's
  100 and green 151 to 178 against 200, the video's loss on a one-pixel line *inferred*. The control: the
  white outlines and heading lines of selected units without a route show in Parts 4, 6 and 9, and no
  training or *Tricky Tellus* recording shows a route ([35-hud](docs/35-hud.md#the-satellite-map)).
- [x] ~~What holds the recording's helicopter about 7 s at the Large Factory's corner~~ — closed
  2026-12-15, *seen* and measured, **the engine right**, and **a figure of docs/31 corrected**: it is the
  walk out of the factory ring's hole (`Behavior.dll:0x1003e81d`). Read ten frames a second from 126 to
  140 s, the recording's helicopter comes to rest about a pixel, 4.4 m, inside the ring at its vertex 9
  at 128 s, turns where it stands to about 200° by 131.5 s (the corner's outward normals sum to 193°),
  drifts a pixel or two along it to 135.3 s, and turns on to about 315° and leaves north-west by 136.5.
  From the recording's start the engine on `aee5268` comes to rest 0.2 m inside, walks out 9.4 m, turns
  to 315° and is 15 m off the corner 51.8 to 54.1 s after the order, the recording's about 52, and takes
  the factory 89.3 to 92.8 s after it on 8 draws of 8, the recording's 89.5. **Which side it stops on is a
  matter of 0.2 m**: of six starts 12 m off the recording's, four stop outside, walk nothing out and take
  the factory in 81.1 to 83.5 s, which were docs/31's figures; whether the game stops inside from every
  start near it is not established. The Mission 04 test now holds the walk out at the corner and its 8 to
  15 s, and fails with `walk_out_of` off ([31-packages](docs/31-packages.md#against-the-recording--seen)).
- [x] ~~[M13] What a building's pod opens for a unit the player drives, read and waiting on the engine~~
  — closed 2026-12-15, re-read, **the engine wrong**, and a second bug with it. The switch is from
  whichever mode heads the stack: `0x10062bc0` calls the cell *front × 8 + new* of the table at
  `0x10104b18`, after `0x10062a40` has looked the stack over for the mode already there and rolled back
  to it, mode 4 found by its building and 2 and 3 by their unit. Row 2 holds all three
  (the coordinator read the table): 2 → 5 (`0x10064520`) lets the unit go and puts the screen over its
  own view; 2 → 6 (`0x10064310`) is 0 → 6 with the unit in the hero's place; 2 → 4 (`0x10063f30`) holds
  the command camera round the new bunker. The ways back take the unit again at its record's level
  (`0x10064570`, `0x100643b0`, `0x10063e90`), the bunker the telepresence came from being already on the
  stack. Level 2 opens nothing, its take clearing `+0xa2` (`0x10075092`), and mode 1, a bot boarded on
  foot, has no cell into 4, 5 or 6. The engine now opens all three from telepresence and Esc gives the
  unit back. **And the hero stays in the building**: it had been dropped from the building's children
  whenever any unit was driven, so a pod closed under it during a telepresence and fired again as the
  view came back, where only boarding detaches it (`0x100637ed`). Two C04 M02 install tests fail on the
  old tree ([27-ownership](docs/27-ownership.md#what-the-modes-show--read)).

**Research**

- [x] ~~[M13] Whether a centre's ore take reads the ore it holds or the ore delivered to it.~~ — closed 2026-10-31, read and re-read by the coordinator, **the engine wrong**: both, since each takt writes 0 over it after the take, so it holds only what the distribution brought since its last. The setter takes an id, a value and a most (`Behavior.dll:0x100269e0`), and the centre's write pushes 0 for the value and its request for the most (`0x1002fc1e`–`0x1002fc27`), whatever is above `KPD × Use_Ore × dt` being burnt. The factory is the control: it writes the same 0 (`0x1002a604`), but its take (`0x10015540`) moves up to what it asked, so it loses nothing. One takt meets each 192–255 ms step, in a gap of 99 ms on average, so a centre collects at most 0.443 × KPD × Use_Ore a second, *derived*: a small one 0.44, paying about 4.5 ore for each from a mine and a storage. **This corrects *35 ore in 5 s***, at best 11 s. What it looks like in play is queued ([16-research](docs/16-research.md#the-ore-a-centre-takes--read)).
- [x] ~~[M13] How often a building's takt runs (the engine: every tick), which bounds how late "Research complete" can come.~~ — closed 2026-10-31, read: **every 64 to 127 ms, tested once a frame.** `stdCalculateGame` → queue slot 4 (`World3D.dll:0x10006bf0`) → message 6, 1 → the building (`Terrain.dll:0x10057b55`) → behaviour slots 65 and 55 → `0x100054a0`, which tests timer `+0x930` (`0x100054d4`, `0x1004c550`) before the task stack (`0x100054fd`), for research, construction and mines alike. dt is measured, so nothing is lost: Mission 04's free 5 s completes 4.995 to about 5.12 s after the order, and the recording's stop cross and box stand 5.00 s apart, a check and no proof, since a takt every frame would fit it too. The engine ran every tick, and now takes the timer ([16-research](docs/16-research.md#how-often-a-buildings-takt-runs--read)).
- [x] ~~What becomes of a research when its centre is captured, upgraded or destroyed mid-way (the
  engine keeps the queue with the building)~~ — closed 2026-12-05, read, and the engine was wrong for
  two of the three. **Captured**: `MBehaviour::Capture` (`Behavior.dll:0x10008e40`) zeroes the order
  list (`0x10008f17`) and clears the task stack (`0x10008f26` → `0x10017c20`), each task's deleting
  destructor run (`0x1000dd80`), the research task's (`0x10036090` → `0x1002f400`) setting its ore
  request and power use to 0, and only then switches the tree to the new clan's (`0x10008fe3`); the
  default order gives a centre nothing, so the item's progress stays in the old owner's tree and the
  centre stands idle. **Upgraded**: the builder gives the old centre order 18 to replace
  (`0x100335df`), the same clear (`0x100046ec`), so the queue goes as the sphere starts, and the new
  building gets order 18, its level and the ore alone (`0x10033800`–`0x10033833`). **Destroyed**: a
  building has no machine at `+0x70`; its death sets the killed flag and returns
  (`0x10004d76`–`0x10004d83`) before the clear a unit gets (`0x10004dc2`), and its takt returns at
  once, so the research is neither run nor dropped, as the engine had it. Not followed: `SetClan`'s
  editor and network-mirror path past its panic (`0x1000917c`), and the power and ore a wreck's
  research still draws. The engine drops a centre's research on a pod capture and as an upgrade's
  sphere starts, pinned on Single.01's Enemy centre
  ([16-research](docs/16-research.md#a-centre-captured-upgraded-or-destroyed--read)).

- [x] ~~What a small centre's 0.44 ore a second looks like in play.~~ — closed 2026-12-13, *seen*, the
  engine right. *The Convoy*, Parts 6 and 6.5: a small centre's 120 ore in 256.8 s, 0.467 a second
  (the engine 258.4 s); a medium one's 110 in 80.5 s and 45 in 32.0, 1.37 and 1.41 (77.8 and 32.0).
  Were the ore kept between takts the first would take 120 s. The bound is 0.443 with no frame time and
  0.463 at 60 frames a second, and the burn shows only in the pace. All 19 local recordings were
  searched for the page: it is up in Parts 6, 6.5 and 9 and Mission 04 alone, a match scoring 0.97 or
  more and everything else 0.42 or less. Left, queued: one stretch at 0.40, and Part 9's, not timed
  ([16-research](docs/16-research.md#against-the-recordings--seen)).
- [x] ~~One stretch of Part 6's Large Factory research, 16:38 to 17:46, at 0.40 ore a second; Part 9's
  research page not timed~~ — narrowed 2026-12-15, *seen*: **Part 9's research runs at each grade's
  bound**, so Part 6's stretch is the exception. Read every half second over its 23 stretches at 60 fps,
  Part 9's rates are 0.443 ore a second against a small centre's 0.463, 1.38 against a medium's 1.39,
  and 2.03 to 2.66 on nine later stretches against a large's 2.31, its two longest 2.43 and 2.44, the
  grade *inferred* from the rate. Its Ore row reads 11 % at 7:20, 12:30 and 16:00, nothing stored: **no
  warehouse is drawn down**. Part 6 from 16:40 to 18:10 is the Small Bunker's guns in Manual through three
  fights, no page and no resource row on screen, Ore at 11 % either side and Energy 24 % before and 30 %
  after; 0.401 is 0.86 of 0.467, and what took the rest is queued
  ([16-research](docs/16-research.md#against-the-recordings--seen)).
- [x] ~~What drew Part 6's Large Factory research down to 0.40 ore a second from 16:38 to 17:46, where the
  whole runs at 0.467~~ — closed 2026-12-15, *seen* and measured, **the engine right**: **the Medium
  Factory beside it, building the player's *SFC-X Comm. Center* in batch.** The recording shows the
  batch on either side of the stretch:
  - an SFC-X at 92 % at 15:30, with the batch's stop button up;
  - only SFC-7 and SFC-8 on the Battle units page from 16:00 to 16:10, while the research ran at 0.478;
  - SFC-9, -10 and -11 made by 18:27, SFC-11 at 75 to 94 % from 18:20 to 18:25.

  Its box, 5 / 2 t, 61 kph, 19 %, is the S-4f with the Small HQ Turret and three small guns: 74.5 or
  74.0 ore, so 24.8 at the factory's KPD of 3. The engine, with that factory building in batch beside
  the small centre on one mine, takes RC-30 from 45.8 % at 0.408 ore a second, and at 0.471 with the
  factory idle. The loss falls at a research's end, when the centre's halved request drops to the
  factory's. Ruled out by the read: the bunker's guns draw neither ore nor power (their battery is the −1
  that reads full, and their rounds come from their own magazines), and Energy at 24 and 30 % either side
  rules out a shortage. An install test pins the 0.40. A building's KPD leaving out its efficiency part's
  life, which this found and which plays no part here, is marked as a stand-in (`08f0c7a`)
  ([16-research](docs/16-research.md#against-the-recordings--seen)).
- [x] ~~Whether Mission 04's tuned design reads 60 or 68 km/h at 344.5 s~~ — closed 2026-12-15, *seen* and
  computed, **68**, **the engine right, and docs/16's 60 corrected**. Read at 10 frames a second over 337
  to 344 s, every slot of the LFW-X goes up a mark, and its engine is the LEng3 (`i_eng_b_02`, efficiency
  0.9); the coordinator saw it fitted at 344.5 s. The designer's formula gives all nine boxes the
  recording shows, 58, 56, 71, 70, 70, 70, 68, 68 and 68, the last 67.88. The control is the glyph: the
  disputed digit matches the box's own 8 (from 58) at 0.978 and its own 0 (from 70) at 0.853, and the
  same two templates tell the spare figure's 8 in 28 from its 0 in 20. An install test has the engine's
  designer rate it ([16-research](docs/16-research.md#against-the-recordings--seen)).

**The Main Teleport**

- [x] ~~[M14] The places besides a dock's and a main teleport's (loading places) do not tick by the place rule yet; and whether a destroyed generator stays in `World3D.dll`'s queue 3.~~ — closed 2026-10-31, read, the timer's stream queued. The tick acts on `0x8000`, `0x4000`, a dock's bits, `0x8` and `0x10`, and a transport's arrival is the walker done with its place holding that building and vertex (`Behavior.dll:0x10032620`–`0x1003264e`), not a cylinder, so the engine's own arrival was right; it lacked the pass-over on a damaged node, 16 of the 47 places riding a node of more than one stage. **Queue 3 keeps a dead generator**: lists are added to at two sites (`World3D.dll:0x100057ea`, `0x100059d2`) and taken from only by `Unregister`, whose 2 callers are the delete (`0x10008887`, `0x10013af4`), the control being slot 13's 21 callers found by the same sweep; a building is never deleted for dying, so it stands with word `0xfffe` and ends the power walk. Nothing aimed kills a generator, a round not striking node 0 and a blast meeting radius 0 (`AniMesh.dll:0x1000f432`, `Control.dll:0x10010125`), 0 of 30 building controllers carrying the kill against 69 in `weapon.rlb`; the wreck's burn does, under a fifth of its total (`0x10012bdc`–`0x10012c37`) ([27-ownership](docs/27-ownership.md#the-places--read-and-measured), [26-damage](docs/26-damage.md)).
- [x] ~~[M14] What the game drives a dock's `f_recharge_*` glow with, whose own time mode is 0, a value set from outside.~~ — closed 2026-10-31, read and measured, the recording fitting and not timing it: **nothing sets its time; a class-25 part starts it and lets it fall back.** All 24 class-25 records, on 18 buildings, hold one action 10 in mode 2 and one action 11 on one effect, `f_recharge_r` on 15, `f_recharge_b` on 6 and `f_teleport_on` on 3, all 3 s and ping-pong. Each place's tick sets a byte on an occupant it serves (`Behavior.dll:0x10019348`, `0x1001950f`, `0x10019646`), and on a change it sends `0x20` or 0 to the item on the place's node (`0x10019772`–`0x10019814`); 15 of 16 docks and all 6 ore places name theirs, 23 of the 24 items sit on a place's node. Action 11 (`Effect.dll:0x10007b40`, `0x10008134`) drops the effect back at the first update past the end its start set, so inside 3 s the sweep finishes and after it the glow stops mid-sweep. *Seen*: the Small Bunker's dock in Part 6 flashes six times between 28:26.1 and 28:29.7. The engine had looping right and the rest wrong, and never ran the blue fields or the teleport's ([13-control](docs/13-control.md#a-buildings-load-group--read-and-measured)).

- [x] ~~What the teleport's class-25 parts do with the power byte's state `0x20`, and its class-29 parts
  with 1.~~ — closed 2026-12-13. Both states had been read since 2026-10-31 and the line was stale; what
  was live is C02 M04's briefing at 49.5 s, and **the engine was wrong on all of it**. The "closed mast"
  is a head of its own, `u_mtp_def_a_01`, turning at 0.5 a second on a class-21 component and seen edge
  on, its blue the light of its two sparks, and the engine ran no controller of a part bolted to a
  building. The arch's pale face is `f_teleport_on`, on because **a briefing pauses the units alone**
  (`iron3d.dll:0x100a1cb8`, list 4), where docs/21 had every object. The orange glow is a lamp that day
  puts out: the sun's draw calls it day over a light of 1.1 (`Terrain.dll:0x1007e737`, `0x1009bb48`)
  and sends message 6 with 23 or 24 at each turn, which holds the 110 effects flagged `0x100` at time 0
  (`Effect.dll:0x10005c7d`–`0x10005ca3`). The coordinator set the engine beside the recording at 12 and
  49.5 s and they agree ([28-chassis](docs/28-chassis.md#every-component-is-stepped-not-only-a-device--read-and-measured),
  [21-briefing](docs/21-briefing.md#the-world-meanwhile--read-and-derived),
  [11-effects](docs/11-effects.md#a-lamp-burns-by-night--read-measured-and-seen)).
- [x] ~~What building interface `0xb` slot 16 asks about a place's node; what property `0x208` is;
  whether anything sets `pTeleFunc`.~~ — closed 2026-12-13, the first read since 2026-10-31. `0x208` is
  **`bMirror`**: `Capture` logs *"Capture(): bEditorMode || bMirror"* over it (`Behavior.dll:0x100090dc`)
  and a behaviour names itself *"%X Mirror"*. `pTeleFunc` has a setter, `MBehaviour` slot 37
  (`0x1000c730`), and is always 0: of 35 calls at that offset ten are on a behaviour, and both records'
  runs file 0 as number 1. The control is numbers 2, 4 and 5 of the same runs, which get functions
  ([27-ownership](docs/27-ownership.md#taking-it--read-and-measured)).
- [x] ~~Whether a player-driven small unit can take the Teleport's pod.~~ — closed 2026-12-13, read and
  measured: **yes**, the engine right. The zone takes any object's centre (`Terrain.dll:0x10059d80`) and
  the callback compares clans alone (`iron3d.dll:0x100610c2`). The door is the limit, a sphere of 3.17 m
  at most: all 21 tiny designs fit and 136 of the 143 small, the rest six animals and a monster, no
  medium and no large. Only the hero can then go through. What a pod *opens* for a driven unit is queued
  ([27-ownership](docs/27-ownership.md#taking-it--read-and-measured)).
- [x] ~~[M14] The place timer's stream.~~ — closed 2026-12-13, **no question any more**: the generator's
  state (`Behavior.dll:0x10063c1c`) is named twice, both in the generator, so nothing seeds, saves or
  loads it and the game itself differs each run. What the phase can move is 254 ms and a frame at most,
  over the 267 acting places of 136 of 167 buildings. The row is gone
  ([27-ownership](docs/27-ownership.md#who-stands-in-a-place--read)).
- [x] ~~What an action 11 on the 26 `bases.rlb` dust records and 2 `animals.rlb` records does in the
  engine.~~ — closed 2026-12-13, read and measured: nothing, since it ran no unit's load group but the
  hero's, and now runs every chassis's, turret's and gun's. All 52 of the install's action-11 records
  are placed: 24 a class-25 part's stop, 22 a ground surface's entry, 4 the landed contacts of `r_b_01`,
  2 the animals' spit — so 22 of the 26 are dust and not all. The flicker came of a test that set a
  machine down on every tick; a transport's starts stand at least 19 s apart. **Not confirmed by any
  frame** ([13-control](docs/13-control.md#who-runs-an-action-11--read-and-measured)).
- [x] ~~[M14] The AI's camouflage in play.~~ — closed 2026-12-13, read again and in the engine: every 0.96
  to 1.9 s a machine turns it on while its radar lists a hostile, none within 150 m across the ground,
  and 10 s have passed since a gun of its own last *fired* (`Behavior.dll:0x10017e70`, `0x10025009`), and
  off otherwise and as any task starts. 225 of the 259 placed machines that are no hero carry a shield,
  178 a MK1 that cuts nothing and still wears the ground. *Seen* on two of the player's wingmen in
  training mission 1, at 244.8 and 245.3 s; no enemy was found wearing it
  ([25-sensors](docs/25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)).
- [x] ~~Why the chamber's glow reads greyer than the recording's.~~ — *narrowed* 2026-12-13, the glow
  closed: the renderer had since taken the scene colour as a floor, and at 420.0 s the hexagon is
  (68, 116, 134) against (66, 107, 127) and the walls (40, 7, 11) against (39, 7, 11). The panel's
  dimming is queued as a question of its own, and the clock, which 2026-10-01 put it down to, is ruled
  out ([10-sky](docs/10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured)).
- [x] ~~Message 16, the helicopter in route 2, has no test.~~ — closed 2026-12-13, the engine right: it
  plays once for the helicopter or the hero, and not for the HQ or a second helicopter made in play
  ([34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).

**Movement**

- [x] ~~[M13] What a node reaching its last damage stage takes out of the load (the engine: its own weight and armour).~~ — closed 2026-10-31, read and measured, **the engine wrong**: `Control.dll:0x10011920` moves the node record's `+0x20` as one sum, density × volume, armour over area and the mass of every device on the node (`0x1000fb5a`, `0x1000fbb4`, `0x1000fc31`), so the mass falls by all of it, the spare payload rises by all of it less a root node's own body, and area and volume leave too. Over 382 assemblies 3175 of 6752 devices have a mass, and 1332 of those sit off node 0, 1,337,275 of 3,772,662 kg. Only a hidden node counts; a part in the air keeps its weight. Reading this found that **no building's own nodes had a life in the engine since M4**, 74 of 76 files rooting on a `FORT` record whose `.ndp` is on the record it names, and `battle.rs` now follows that; what that does is queued ([24-motion](docs/24-motion.md#what-a-nodes-last-stage-takes-out-of-the-load--read-and-measured), [26-damage](docs/26-damage.md)).
- [x] ~~The briefing's route against a recording: a large flyer its AI takes to a place, the Teleport's
  plateau from the air, a bot set down there, and the L-2f with the Large Battle Turret~~ — narrowed
  2026-12-15, *seen*, over every recording: **the L-2f with the Large Battle Turret 4L1 flies at its
  panel's figures, as the engine does.** Part 3's `23lfly1` flies 77 level and 85 climbing, its command
  page reading 77 km/h at 18:11; Part 7's neutral `3ffly1n` on Foggy Island, taken by Enter, 42 level at
  altitude 41 over 15:31 to 15:35 and 47 climbing; an install test flies both in the engine at those
  figures. Mission 04's own gunless design is seen only in its designer, 45 / 20 t at 344.5 s. The
  Teleport's plateau from the air is the briefing's own waypoints 15 and 16 (45.5 to 49.5 s) and 19 to 21
  (60.5 to 68.5 s). Not seen anywhere: a large flyer its AI takes to a place, and a bot set down on a
  plateau; the nearest are Part 3's L-2f on Follow closing on the hero at 18.7 m/s, Part 6's SFC-26
  flying 794 m in 51 s, and Part 7 refused a landing by Foggy Island's Main Teleport, *"Risk area!
  Landing impossible."*, at altitude 34. The control: the same sheets catch Mission 02's LFW-2 at 235 to
  245 s and the small flyers of Parts 2, 4 and 6
  ([34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).
- [x] ~~The briefing's route against a recording: a large flyer its AI takes to a place or to the HQ, and a
  bot set down on a plateau~~ — closed 2026-12-15, *seen*, as far as the recordings on hand go, **the
  engine right**. **Coverage.** Every recording was swept one at a time:
  - the twelve Let's Play parts at every keyframe, 4,239 samples 5.07 s apart (4.17 s in Part 7);
  - the seven others at 960 × 720 every 2 s, 1,656 samples.

  Each sample's command pages, squad list, message box, and target and own-unit panels were read for a
  flyer's name. The designer's box and Mission 04's factory page fall outside them, and Mission 04's
  LFW-X is named only there and never flown. The controls, Part 6's SFC-26 *moving* (57:50.7–58:00.8)
  and Part 3's LFW-2 from 17:18.7, were both found.
  - **A large flyer under an order to a place.** Large flyers are named in Parts 3, 7 and 10 and in
    Mission 02, and only Part 3's `23lfly1` gets an order to a place: a Route, *moving* from 18:18.
    Tracked at 6 frames a second on the satellite map (map 23's side 1996.1 m, 7.8 m a pixel), it flies
    312 m from (756.3, 1124.3) to (905.7, 1398.8) in 17.1 s, and the middle 172 m in 9.0 s. The
    engine's go takes 17.7 and 8.9 s.
  - **A bot set down on a plateau.** Of the 41 stretches the own panel reads a flyer, 12 end with the
    hero on foot. Ten switch back from a unit driven remotely. Two are the set-downs known before,
    which are the control: Mission 02's island at the lake's surface, and Part 7's low ground by the
    Teleport. None is on raised ground: no recording on hand sets a bot down on a plateau.

  With C02 Mission 02's enemy units left in place, the engine's L-2f stops about 100 m short of them.
  That is not followed, and it is queued under *AI, scripts, packages and economy*; the test hands the
  units to the player, as the recording had fought them already. *Corrected 2026-12-18 by the
  twenty-fourth round*: it does not stop, it is shot down, 117.5 m short of the route's first point
  (45.2 m since the twenty-fifth round's Wizard dt), by a
  `23tower`'s missile landing on a shield sector clan 1's patrol had emptied, as the read would have it
  ([AI, scripts, packages and economy](#ai-scripts-packages-and-economy),
  [34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).
- [x] ~~[M14] What cuts a destroyed building's hole out of the areals again~~ — closed 2026-12-15, read, a
  **negative with its control**, **the engine right**: **nothing does**, until an areal it lies on is cut
  again. `OnAddStatic` takes a static's id off every areal before it asks for its contour
  (`ArealMap.dll:0x100225ee`–`0x100226d5`), and a rebuilt areal asks every static still filed on it for its
  contour afresh (`0x10011994`–`0x100119ec`). A building's contour is its behaviour's `+0x968`
  (`Behavior.dll:0x1000a611`), written only by the constructor and the construction sphere's phases;
  death leaves the shell in the game's queue (`Control.dll:0x100110ab`), and the killed branch's slot-45
  call goes to the behaviour's own order list, not the areal map. The control: the sweep for slots 44
  and 45 over every module finds the four known calls on the areal map and no others. The stand-in is
  dropped, and an install test kills the Large Factory and cuts its areals again
  ([24-motion](docs/24-motion.md#a-building-is-a-static-too--read-and-measured),
  [08-arealmap](docs/08-arealmap.md)).

## C03 Mission 02, *The Convoy*

[playthrough-feedback](playthrough-feedback/feedback.md), [27-ownership](docs/27-ownership.md),
[31-packages](docs/31-packages.md)

**Where the engine is weaker than the game**

- [x] ~~**A unit that stands still on its way to a refit.** Seen once on the engine, 2026-10-01:
  Enemy 2's SWW-5, sent to refit at Enemy 1's dock, stops at (727, 950) for minutes~~ — closed
  2026-12-05, partly answered: the sighting did not come back, its mechanism did and is gone, and
  **by the read the trip could not happen.** An hour of C03 M02 on easy on the unchanged engine
  finished every refit, Enemy 2's small warbot hurt at (727, 950) walking to Enemy 1's Large Factory
  and refitted at 339 s; a three-unit variant that seemed to stand at (514, 1180) was a dead unit,
  its task frozen. Which commit stopped the sighting was not bisected. The standstill itself was the
  engine's: a walk its walker refused left it idle, and the refit's takt sent the same walk again
  every takt for ever — Mission 02's large wheeled warbot hurt at (1207.7, 654.2), with no way to
  either dock, stood 120 s of 120 — and a refit with no reachable dock now fails at its start. And a
  refit to an ally's dock ends at its first takt (`Behavior.dll:0x1002ebe5`), so Enemy 2 at Enemy 1's
  dock was never the game's: the new test has the unit make for its own generator's ground-level
  dock, refitted at 348 s
  ([27-ownership](docs/27-ownership.md#which-dock-a-refit-picks--read-and-measured)).
- [x] ~~**The quick save and load in the window.** What the window puts back beside the play, the
  placed objects, the own view and the cockpit, had only been compiled, never run~~ — closed
  2026-12-13: run through the window's own path, with units made between the save and the load, and
  **three things were wrong.** The *MISSION FAILED* box stayed up after the load, the looping sounds
  stayed silent, and after a restart the load drew other textures. All three are fixed, and what is
  drawn and named after a load is pixel for pixel what was as it was saved. The save is a file now,
  in the player's own folder and a format of the engine's own
  ([17-saves](docs/17-saves.md)).

**Seen in the recordings and not yet set against the engine**

- [x] ~~**The Light Tower's shield under fire.** A large translucent green dome over the tower's top
  while it is attacked (48:30–49:20), not set beside the engine's~~ — closed 2026-12-18, seen and
  measured, **the engine wrong and fixed: it drew no shield's flash at all.** The two tries had shown
  none for reasons of their own: at `--face mtow02.dat,90` the hero stood 17 m from Enemy 2's unit 9 and
  died 3.3 s in, its sight still the 24.4° up the game starts it at. With the sight levelled, from 262 m
  south, the hero's laser hit the bubble 55 times in 10 s and still nothing was drawn: a shield's effect
  was loaded only at its first hit, after the frame's materials were resolved, so its sprites had no
  look and were passed over, every shield's in the engine. Every shield's effect is loaded with the play
  now, and with each object made in it. Set side by side at the same 1.3 rad field on a 1280 px frame,
  the translucent dome, `ENV_wave_G`'s ring, is 350 px across at 257 m against the recording's 360 at
  262 m, the green ball on the hit about 100 px against 90 to 110, and each flash lasts 0.5 s, its
  effect's length, against 0.4 to 0.6
  ([26-damage](docs/26-damage.md#what-a-shield-hit-draws--read-and-measured)).
- [x] ~~**The builder's upgrade from close by.** An upgrade itself not run in the engine beside
  33:30–33:50~~ — closed 2026-12-18, read and seen, **the engine right.** `B_Sphere_Main`, flags `0x14`
  without 2, is not deleted at its end: mode 1 holds *t* at 1 (`Effect.dll:0x1000830e`) and the window
  test takes both ends in (`0x100105ff`–`0x10010618`), so the old building's dome stands whole until the
  building goes at 50 s. The recording's dome is opaque from 33:30.5 to 33:35 and again from 33:48.4 to
  33:50.4, violet and see-through over the new Medium Factory at 33:50.5–50.9 and gone at 33:51; the
  engine's, run with a new `--upgrade` switch, is whole from 40 to 57 s, (40, 150, 218) against (33,
  147, 224), the new building under a violet dome at 57.5 s and gone by 58
  ([32-builder](docs/32-builder.md#upgrading-a-building--read)).
- [x] ~~**Campaign 02's Outpost facade.** Bright yellow-green in the recording (Part 3, 1:22) and a dim
  olive with an orange block in the engine~~ — closed 2026-12-18, seen, **already right.** Set beside
  the recording again at briefing time 52.5 s, its yellow facade is (220, 220, 59) in the recording and
  (232, 235, 66) in the engine, the panel beside its emblem (158, 220, 70) against (167, 232, 75), and
  its shaded side and the ground before it within 2. The first pass saw the frame before the
  2026-10-01 fixes ([10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
- [x] ~~The second raid's warning in Part 6.5: whether unit 14 was dead or only held~~ — closed
  2026-12-20, *seen* and heard: dead, three minutes before its timer. The line under the commander's
  map names what the cursor is on, in red for a hostile clan, and at 19:10.0–19:10.5 and
  19:15.5–19:16.5 it reads ***LWW-3 Warrior [no order]*** over one hostile mark, Enemy 2's third
  unit, its placed Large Wheel and Part 6's second raider; followed every half second on the 4K map it
  comes up the road at 8.4 m/s, under unit 14's live 11.14, crosses the northern bridge at 6.5, stands
  on it until 19:28.0, and is gone at 19:28.5, *Enemy unit destroyed* heard at 19:29.26, as Part 6's
  marks go 0.4 to 1.1 s before their voices, *the control*. The unit that drove with it went on at
  14.0 m/s or more, which unit 14 cannot. `C03M02_I02.wav`, matched against both recordings' sound,
  is said once in Part 6 (0.429) and never in Part 6.5 (0.061 at best), where I01 (0.185) and I03 are
  found; a load cannot have refused unit 14, its rebuilt behaviour taking the leave `0x800` in
  `0xff8` (`Behavior.dll:0x10003c95`) before its first unit takt, and Part 6 loads after I01 and
  still says I02. So function 15 answered 5 and the raid's `== 1` said nothing, as the engine pins
  (`c03_m02s_first_raid_warns_for_a_lost_raider_and_the_second_stays_silent`). The engine, which
  answered 1 for a unit without its leave, now refuses one whose drive is under 0.5 m/s
  (`c03_m02s_second_raider_without_its_drive_is_refused_its_orders_and_the_raid_says_nothing`)
  ([34-progression](docs/34-progression.md#the-convoys-two-raids--read-and-measured)).
  *Coordinator re-seen*: the name under the map at 19:16, and the leave at `0x10003c95`.
- [x] ~~The sparkles about a gun and what it hits at 48:05: an engine frame of the plasma streams'
  stars beside the recording's~~ — closed 2026-12-20, read, measured and heard, **the engine wrong and
  the twenty-ninth round's plasma cannon overturned**: they are what every round a shield stops throws.
  A round the bubble stops writes a contact record with no face, node −2 and its sector
  (`Control.dll:0x1000d23f`–`0x1000d283`), which the damage stage gives surface 10, the `.exp`'s slot 11
  (`0x10011487`, `0x1001150b`), turned along the bubble's normal; 50 of the 144 `.exp` name one, all in
  `weapon.rlb`, and every one plays `NE_Plzm02_W`'s white six-rayed stars, one block in 32 effects.
  The gun at 48:05 is the player's *MWW-24*'s Medium Cannon: its `gun_can_03.wav` matches at 0.99,
  no other gun sound over 0.42, and its round crosses 208 m in 0.5–0.6 s at 300 m/s. The engine,
  which looked for a face on the mesh, played slot 0 and no stars; it now plays slot 11 along the
  bubble's normal, four rounds a quarter second apart giving 25–28 stars against the recording's
  25–30, their cores adding (118–203, 125–213, 133–219) against (123–169, 127–190, 136–197)
  (`a_round_a_bubble_stops_plays_its_explosions_shield_slot_along_the_bubbles_normal`).
  `RAILGUN_HIT` is never drawn. What a round blown in the air plays is queued
  ([10-sky](docs/10-sky.md#the-stars-are-a-round-a-bubble-stopped--read-measured-and-seen)).
  *Coordinator re-read*: surface 10 for a faceless record at `0x1001150b`.
- [x] ~~**The effect light on the ground**, an explosion's own light on the grass from the place it was
  seen~~ — closed 2026-12-23, measured, **the engine unchanged, and the dummy, its effect and the hero's
  place all wrong before**: the one that dies is the small `l_targ` at (1045.8, 495.2), not the big one at
  (1058.7, 445.7), its effect `aim_exp_S`, and the hero stands at (950.5, 493.5), not (955, 443), fixed by
  the two dummies still on the skyline and the panel's 125 m, *the control*. The three flashes are its four
  parts: the base at 147.73 s, 17.8 in size; `ASd2` and the `ASd3` it took along at 149.83, 10.9 and 8.25;
  and the panel `ASd1` at 150.77, in the air about 100 m out, 10.1, 3.03 s into the 3 s a knocked-off part
  flies. Set off so in the engine they lay 1.1 to 1.3 times the recording's red, spread over the grass as it
  is, not 2.5; *the controls*, `ASd2` alone gives 0.7 of the second flash's and `aim_exp_L` in the first's
  place 2.2. What takes off the last tenth or so is queued
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [x] ~~**The red under Part 6's *MWW-24* at 48:23–48:28**~~ — closed 2026-12-23, read, measured and seen,
  **the engine right and the docs wrong**: no light, but the flash's own sprite. `gun_can152_fx`'s emitter 0,
  `NE_Gun02`, faces the eye, and the camera is zoomed 7.6 times from 48:18.5 to 48:30 and stands 0.94 m
  above the muzzle, so only the sprite's red rim comes up into the foot of the view: the recording's red
  goes 67 to 107 there and the engine's 54 to 130. *The control* is the same flash unzoomed, from 48:30, a
  small star in both. The struts taken to be missing are only outside the zoomed view
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

## Not looked at at all

- [x] ~~**The 61 stand-ins refiled on 2026-09-21.** From Engine M6 on, `engine/README.md` filed new
  stand-ins under *Read since the stand-in was written*, and this file's rule leaves those rows out as
  waiting only on the engine, so most never reached it: of a sample of 24 of their subjects, 19 have no
  line here.~~ — closed 2026-12-13: all 104 rows of the README's two tables were set against the
  queue, since many of the 61 had been reworded or had left. 39 of the 92 under *what is unknown* still
  are, and the 18 of those with no line have one; 36 were read already, 13 can never close and 4 went
  ([the README](engine/README.md#stand-ins)).
- [x] ~~Whether any other read in the docs takes one stack slot for two.~~ — closed 2026-12-28, raised 2026-12-27 from C03 M03's Light Tower: **one more does,
  and the engine had followed it.** What an AI attack weighs against `Attack_MaxFireDistance`, 200, is the way to its *target* across the ground, and not to the point it has just drawn 50 to
  100 short of it. The point's out block is handed over as `[esp + 0x5c]` with 16 bytes pushed (`Behavior.dll:0x10027836`), so it lies at `[esp + 0x4c]`, and the `[esp + 0x5c]` read after the call (`0x10027841`) is the target's
  place. The stretch run in an emulator on 200 made-up pairs answers the way to the target to 6e-5 m, and 61 of them fall on the other side of 200. So a unit 200 to about 290 m off its target nears it at its whole speed
  with its guns on the nearest hostile, where the engine had it fight; and an animal has no rule of its own there. **The sweep** follows `esp` through 16,973 of 17,428 functions and asks each load twice where its value was stored, by the
  slot and by the print: 30,956 of 137,612 differ, 1,613 of them meet something cited, and of the 836 claims that rest on those **none is wrong**. **The control**, the pair behind the AI's score, comes out. The one
  error lay outside, where a page describes a stretch and cites no load of it. What the sweep could not vouch for is queued.
  *Coordinator re-read*: the pushes from the target's copy to the compare, both callees' own pops, and the takt that picks the fire by what the last pick settled
  ([09-method](docs/09-method.md#one-stack-slot-under-two-names), [31-packages](docs/31-packages.md#the-attack-tick-by-tick--read)).
- [x] ~~The functions the sweep for a mistaken stack slot could not vouch for.~~ — closed 2026-12-28, raised the same day: **662 read, and one page had named a slot by its
  print.** A building's property `0x202` is its construction sphere's *radius*, where the page had the height of the sphere's centre (`Behavior.dll:0x1000a5ec`: a register popped between the call and the load); run on three
  made-up spheres it answers the radius. Its two askers want it above 0, so a sphere whose centre lies under 0 refuses all the same, as the engine has it. Of the rest 283 rest no claim on such a load, 375 are right,
  and three are wrong some other way. **The first test had a hole**: it asked for a load *at* a cited instruction, and this one is cited at the head of its case. Pairing each cited address with the loads after it, 509 pairs in 210 functions the
  test had passed, finds no other slot and three claims wrong otherwise. **The controls**: the planted pair comes out, and twenty claims drawn from those passed as right hold by another road, seventeen of
  them in an emulator. Of the 27 cited functions not followed 8 are left, read by hand, five of them the C runtime's: a catch block's `ret` had been taken for the function's, and one function was no function.
  **Three things the engine drew wrong came of setting pages beside code**: a lode's plume is a column of light 350 m tall, on the ground at its record's size before, its two rays not drawn at all; a found lode is a dark yellow square
  2 × 2 on the maps, where there was none; and the frame about a far target is held to a scale of 0.025, where it jumped to 0.1. The plume and the square are *seen* (DW8XuX10y0U, 2:12 and 3:13; jCwaTHDE8RM, 17:21). And a fourth thing it asked wrongly: a
  lightning strike and a knocked-off part in the air meet every face over the point, steep ones and ceilings, and none past its edge.
  *Coordinator checked*: the `pop`, the 0.025, the plume's height and scale, the square's corners and the one reader of cos 80°; looked at both recordings; and built the sweep again on the merged tree
  ([09-method](docs/09-method.md#one-stack-slot-under-two-names), [32-builder](docs/32-builder.md#a-mine-must-stand-on-a-lode)).
