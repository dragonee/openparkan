# The rounds

What each batch of research took on, what came out of it, and every premise of an
earlier round it corrected. In the order they were worked. The findings themselves are
in the docs, and each question with its answer is in the `history.md` of its subject.

## 2026-09-30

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
[04-missions](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)
closed the start flag on 2026-09-18 as changing nothing, from a pass that found no caller of
`IBuilding` slot 13. The landscape insertion calls it twice through an answer it keeps on the stack,
and the flag keeps a building at its file height, which accounts for 12 of the 16 buildings
[03-terrain](03-terrain/) had standing off their contour's mean. The earlier entry is rewritten
where it stands. And [34-progression](34-progression/)'s table of every clan-table read
followed by a slot-4 filing was two short, the console's own. A sweep of all 17 reads finds ten, the
eight it had among them. [36-factory](36-factory/)'s *derived* "the construction is the only
robot the game adds at run time" was wrong for the same reason, and what raises its ready voice is
now read as a building's own callback. One thing ran the other way. The engine's `place_building`
gave every building a builder puts up the same logical id, `0x80000000`, since scenery's −1 topped
its count. It now counts past it.

## 2026-09-18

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
belt contacts: flag `0x20` makes the engine work the flag out afresh once,
for every state, as the machine is attached (this entry first said each time a
machine takes a state; corrected 2026-12-13), from the contact's own axis in the state's end pose,
and it comes out set on **2229 of the install's 2634 contacts** rather than
twelve. Every walker's feet conform to the terrain, not just the tracked
chassis' belts. Two smaller corrections came out of the round: the flag is
worked out ([13-control](13-control/)) at the
attach over all of them, which is as good as at load, and not at each state as
this entry first said (2026-12-13) — the
*ground contact's* own pass runs once a frame, as the round after this one
established — and the
derivation behind "a clan orders a bot it has no mind for" was reading `op5` as
`==` when it is `!=` ([23-economy](23-economy/)).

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
[20-resources](20-resources.md) read a sound descriptor's `type` as *streamed
against sampled*: it is not, and the withdrawal came with a replacement — types 4,
5 and 7 build the same object and differ only in the flags their binding is made
with, `0`, `2` and `0x200`, of which bit 1 survives into
`IDirectSoundBuffer::Play` as `DSBPLAY_LOOPING`, so an ambient theme loops
**because** its descriptor is type 5 and a variation does not because it is type 4.
And [29-weapons](29-weapons/)'s charge level of a gun with no capacity was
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

## 2026-09-19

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
angles place an **arc** and the directions [10-sky](10-sky/) had documented are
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

## 2026-09-20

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
[09-method](09-method.md)'s *Searches that do not discriminate*.

**Which way this round's corrections ran is worth recording**, because it breaks a run of
three. The last three rounds each turned on a coordinator spot-check asking the second
question; this time the **agents' own research** overturned both premises, and the
coordinator's checks confirmed rather than broke them — the pass tables re-read off a
continuous decode of `0x10040b10`, the `+0x34` writer off one decode from the constructor's
entry to its first `ret`, the attitude constant off `ai.dll:0x10001fe0`, and the generator's
cycle of **1 065 353 089** recomputed from its recurrence rather than taken. Two smaller
corrections came out of the round: [29-weapons](29-weapons/) had a round passing a
lake by its excluded world flags `0x208` when it is the excluded **class** `0x24` that
carries the water (the flags fall on 0 of the 275882 faces, the class on 3630), fixed here;
and this page's own "the 33 missions place 864 objects" mis-attributes a count — the install
has **33 maps but 29 missions**, and it is the 29 that place them.

A sixth round of twelve was worked on **2026-09-20**, four areas of three: the font, the AI
and clan brain, files and formats, and motion and controls. **Eleven closed and one is partly
answered**, and two further queue lines went with them, both **stale** and both caught by the
coordinator's check rather than spent on an agent — the retaliation messages, read out in
[31-packages](31-packages/), and `TRF1`'s directory flag, already narrowed in
[16-research](16-research/) to a near-settled negative. The whole of **milestone M5's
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

**Three premises are corrected.** [21-briefing](21-briefing/) had the byte the briefing
tests before running as *a saved game being loaded*; it is **mode 3, the attract-mode demo**, which
plays its mission with no briefing — and game mode 4, a long-standing *guess*, is read as **a
mission of campaign 0, the training campaign**, from five branchless instructions. An earlier
round's **recording measurement of the pen advance was miscalibrated**, having assumed a 640 × 480
frame where the recording is 1024 × 768; refitting at the right size puts every run within 0.56 px
with `advance + 1`, where the advance alone is out by up to 4 px. And [02-texm](02-texm.md)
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

## 2026-09-21

A seventh round, on **2026-09-21**, was an **audit rather than a batch**: the whole of the
**Mission 02** section, 27 open lines in four areas — the factory screen, the designer,
boarding and the medusas, and walking into the Large Factory — each checked first for an
answer already on record before anything was researched. **Two were stale outright**: the
capture and the factory screen on one frame, read in [27-ownership](27-ownership/)
the day before the line was queued, and what commander pages 1–4 and 6–8 show, which
[41-commander](41-commander/) had. **Seven more were stale in part** — `regener`,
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
had replaced without removing. [27-ownership](27-ownership/) had a captured unit
taking a mind "the way any placed or captured bot takes one"; it takes none.
[16-research](16-research/) had the robot `Type`s' roles shuffled and
[22-settings](22-settings.md) called `ROBOT_TRANSPORT` the hero, both corrected
against `varset.var` — the second is why that unit's default order is 6,
`ORDER_ROBOT_TRANSPORT`. The designer's *"driven unit's property flag `0x8`"*, in this
file and in [37-designer](37-designer/), is the game camera's flag word, and its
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

**This round corrects five premises.** [39-boarding](39-boarding/) had a boarded
hero *not ticked* and its position *frozen*; the game frame writes the bot's matrix into it
every frame and its behaviour reports on. [24-motion](24-motion/) had `PortalNearDist`
and `PortalFarDist` *read by nothing*; they are settings entries the portal fade reads. The
engine's M14 repair row stood on *which difficulty profile a unit holds*, with
`diff_strong`'s 0.8 and 0.9; no unit holds one. [37-designer](37-designer/) had the
load list skip names *beginning* with the designer's own prefixes; the test is `strstr`. And
the M11 line's own framing — a flyer *pushed onto the roof* by the floors — was the old
height stand-in's doing as much as the floors'. The coordinator added one carry-over the
agents did not: the unit record's `+0x94`, open since M5 in
[25-sensors](25-sensors/), had been read in docs/39 all along.

**Which way this round's checks ran**: every coordinator spot-check confirmed — the
component test's sense and the matrix's element 7 less `+0x94`, the designer's state-4
gate, the portal settings' writes and reads, the 15 and the 100 in `Behavior.dll`, the
brake gate's class bit and the batch record's first dword. The merged tree passed every
check at once, `ruff` included: 387 tests, 981 of 981 checks, and 139 install tests.

## 2026-09-22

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

**This round corrects six premises.** [42-selection](42-selection/) and the engine
had the pick's shares the wrong way round — it is a *building* taken at 0.7 of its radius
and a unit at all of it — and the nearest centre is nearest the eye, not along the ray. The
engine held a factory build's mind for the whole build; it lasts until the clan's next takt,
which is the recording's return to 4 at 221.5 s. [23-economy](23-economy/)'s
building batteries, the root's 19.5 to 20 held and 50 to 52 a second, are on 53 of 76
assemblies the fitted `i_pws_f_*` parts' 16 to 32 and 1,000 to 2,000 — resting on an
*inferred* step, which the engine now marks and a new line holds. The engine named buildings
by the size letter of their path, wrong on 31 of 167. [31-packages](31-packages/)
had Esc leave the wingman menu open; it closes it (`0x10070f81`, 740), and the handler six
docs called the *character* handler takes key-downs. And [13-control](13-control/)'s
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

## 2026-09-28

A tenth round, on **2026-09-28**, took **twelve more of Mission 03's lines**, seven of them
[M12] stand-ins and an eighth the engine's own, in four areas — the pick, the construction
sphere and the site, a building's parts and guns, and command mode's panel. **All twelve
closed**, and two lines went with them, both **stale**: what an unfinished building shows
before the dome (`85c6f00`) and the held `,` or `.` (`de98f00`), each answered on
2026-09-22 after the ninth round's write-up and never ticked. A third batch line was stale in
the same way: [29-weapons](29-weapons/evidence/ai-fire.md#how-the-ai-fires) had read a building's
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
[30-turrets](30-turrets/evidence.md#what-the-outer-cameras-line-meets)'s two-round
negative on class 2 was **the wrong kind of search**: the class is stored from a tag, which
neither a comparison sweep nor a return-stub sweep can see, and
[09-method](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them) now
says so. [42-selection](42-selection/) called the game's `+0xe5` a pause; it is the
auto-demo byte, mode 3, written beside `+0xe4`'s mode 2 (`0x1005c75a`), and docs/42 and the
engine had the cursor's ray stop on units. [11-effects](11-effects/) wrote an
effect's view-test mask `0x40a` in three places while listing the four classes it ORs; the
entries give `0x41a`. And [31-packages](31-packages/) said the Route row does not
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
[31-packages](31-packages/) had already replaced, and docs/34 with it; the 85 s is
84. [24-motion](24-motion/) put the hero at the bunker ramp's top at 164.0 s,
where it stood at the exit, and said the recording could not tell the shot from the
approach; it can, and the hero shot both doors open before reaching them.
[13-control](13-control/) gave argument 1 to six of the mode handlers' sends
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

## 2026-10-01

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

**This round corrects twenty premises.** [07-objects](07-objects/) had *no caller of
slot 16*; there are three, found by searching from the `QueryInterface` request rather than
from a stored pointer. [11-effects](11-effects/) had kinds 6 and 7 *lighting nothing*,
the attenuation triple *dead data*, `UseDXLighting`'s default as 2, where 2 is its descriptor's
type word and the default is 0, and a sprite's `+0xc` *never written*, where it is the mode.
[15-behaviour](15-behaviour/) had `SELECT_SMALLEST` as the last of the ranking, the
byte at `+0x104` as "set" with no word on what sets it, and "the divide never happens" in
property 54. [24-motion](24-motion/) had the pair pushing out the agent sphere, and a
default request read as zeros from bytes a static initialiser writes. [26-damage](26-damage/)
had a hit on one's own side dropped in the hit queue; no clan is asked anywhere.
[29-weapons](29-weapons/) had the gate and the seeker asking the object's node sphere.
[10-sky](10-sky/) had the world's view as mode 1 and the cap's `+0x3c` stream as the
clouds' colours. [03-terrain](03-terrain/) had the UV unit as 256 and the second
material's mix the wrong way round. [36-factory](36-factory/) had `SetTarget` as the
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

## 2026-10-03

A thirteenth round, on **2026-10-03**, took **two sections whole**: every line of *Sky and
rendering* and of *Effects and sound*, fifteen, in five branches of three — the sky's frame,
objects, light and colour, particles, and draw order with the sound and a unit's manager.
[10-sky](10-sky/) and [11-effects](11-effects/) hold eleven of the fifteen, so a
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

**This round corrects twenty-one premises.** [10-sky](10-sky/) had the sky's quad
painting the scene colour, derived from a material block an unlit item never takes; the
weather falling indoors; the infrared's `0xff00ff00` as a colour mask, where it is the sky's
white through the filter; a camera's *mode* with no caller for its setter, where it is a type
made of the camera's name and set at one site; and C03 M02's lavender face as the Outpost's,
where the building is Enemy 1's Medium Mine. [03-terrain](03-terrain/) had `CShade
+0xbcc` as always 0 for want of a setter, missed for being read in the wrong coordinates, and
an accessor *no call reaches* that is `CShade`'s slot 3. [11-effects](11-effects/) had
the masts' yellow as the small lamps'; a sound's +80 as its buffer's mode, the listener's
setter without a caller and a loop past its far distance playing on; the manager's draw
reached through interface `0x204`, an offset taken in the object's coordinates, and *nothing
anywhere* passing the pass 0; every instance updating once in 100 ms, which is an unseen
effect's pace, and with it every jittered light stepping ten times a second; the settings'
detail number as *never read*, a confusion of a stream's two per-particle arrays; and a
burst's phase dividing by +32 after its life. [07-objects](07-objects/) had the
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

## 2026-10-10

A fourteenth round, on **2026-10-10**, took twelve lines in four branches of three, each
owning whole docs: the sky's light, a building's rooms and the camera
([10-sky](10-sky/), [03-terrain](03-terrain/)); a building's moving parts and
what a mover meets on it ([24-motion](24-motion/), [28-chassis](28-chassis/),
[26-damage](26-damage/), [13-control](13-control/)); the AI clan's planner
([15-behaviour](15-behaviour/), [23-economy](23-economy/),
[16-research](16-research/), [36-factory](36-factory/)); and a unit record's
bound with the lights of a unit shown on its own ([25-sensors](25-sensors/),
[30-turrets](30-turrets/), [35-hud](35-hud/), [37-designer](37-designer/),
[40-command-mode](40-command-mode/)). Seven of the twelve stood behind a stand-in in
the engine. **Eleven closed and one was narrowed** — why Enemy 1's first builds on C03 M02
are medium tracked — and four further lines went with them, none of them asked: who calls
`CCamera`'s slot 14, which light manager a gather passes over, Mission 04's own copy of the
record's `+0x98`, and the sphere behind `IBuilding` slot 15. One was **half stale as asked**:
[37-designer](37-designer/) had held camera flag 8's writer while
[10-sky](10-sky/) queued it. Nine new lines hold what the answers left.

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
[15-behaviour](15-behaviour/) had the `_Start` pass's flag backwards, repeating while
a handler left its problem unstarted, where it repeats while none did; and the engine with
it kept an unsolved problem that `fn8` retires. [07-objects](07-objects/) and both
readers had a key that is no unit quaternion *repaired on read*, which turned one wheel half
round. [35-hud](35-hud/) had the second pair of lights waiting on a second part.
[37-designer](37-designer/) had the preview's lights turned through the model's
matrix, the camera field's accesses as 18 where eight are its, and three closers beside four
clears. [10-sky](10-sky/) had a light set in space 2 turned *through* its owner's
placement, where it is brought into the owner's frame. And [24-motion](24-motion/)
had a collision entry's `+0x40` as the manager it joined, where it is the object's own.

**Which way this round's corrections ran is worth recording.** The coordinator's own stale
check **found a contradiction before any agent ran**: two docs cited
`Control.dll:0x1002c500` for different things, the second sphere and the bubble's being up,
and the branch that was handed both found each right about half of one routine. Two
branches **corrected a doc from outside it**: the sky's found [37-designer](37-designer/)'s
count wrong and its list one short, the camera's found [10-sky](10-sky/)'s space 2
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
[37-designer](37-designer/): the eighteen uses of `0x164` in `Terrain.dll`, and the
four sites in `iron3d.dll` that clear bit 8, of which one routine has one caller. All the
conflicts were `verify.py`'s: every branch appends a check to the one tuple's tail, and the
branch that landed third met it once for each of its three commits, resolved by keeping
both. The merged tree passed every check: 401 tests, 1094 of 1094 checks, 625 engine tests
and 247 install tests, 216 of them `parkan-world`'s, `ruff` clean.

## 2026-10-31

A fifteenth round, on **2026-10-31**, took twenty-four lines in eight branches of three, each
owning whole docs: the sky's bodies, a pose's stretch and a query's filters
([10-sky](10-sky/), [07-objects](07-objects/)); what an effect draws and whether
its owner is seen ([11-effects](11-effects/)); the walker's path, its hall way and a
slope ([24-motion](24-motion/), [08-arealmap](08-arealmap.md)); where the frame is
drawn and what a building's own nodes drive ([28-chassis](28-chassis/),
[13-control](13-control/)); a damaged node and a building's places
([26-damage](26-damage/), [27-ownership](27-ownership/),
[31-packages](31-packages/)); the AI's aim, the player's contacts and the fire line
([29-weapons](29-weapons/), [30-turrets](30-turrets/),
[25-sensors](25-sensors/), [35-hud](35-hud/)); the clan's planner
([15-behaviour](15-behaviour/), [34-progression](34-progression/)); and research
with a building's takt ([16-research](16-research/), [23-economy](23-economy/),
[36-factory](36-factory/), [41-commander](41-commander/)). Twenty-two of the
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
order 9*: a building is given no order, by a sign test. [15-behaviour](15-behaviour/) had the
seven counts at the brain's `+0x3e0`, which are the SuperAI's, and a re-raise resetting a problem's
life, which adds to it. This queue took a type-10 particle to draw a fade, and it reads none.
[11-effects](11-effects/) had an unseen owner's `0x800` effects doing none of the three,
where its lights and sounds go on, and the one manager call in `AniMesh.dll`, of which there are two.
[24-motion](24-motion/) and [26-damage](26-damage/) had the ground contact before the
push, and it comes after. [29-weapons](29-weapons/) had nothing on the player's side changing
the turret's state word; [35-hud](35-hud/) had a dummy giving off no signature. **The raid's
365–390 m launch was derived with both speeds wrong, so its 25 to 50 m were never there.**
[16-research](16-research/) had 35 ore in 5 s. [24-motion](24-motion/) had
`ClearMoverReachedPoint` as the walker's way, the branch the shipped game does not take; and *the
engine's AI units walk up 40° faces* and *a warbot never reaches its dock* as what the brake was for,
neither a real walk. [31-packages](31-packages/) had a unit placed inside a building given a
patrol. [27-ownership](27-ownership/) had a place's byte never changing. And the engine's own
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

## 2026-11-10

The sixteenth round was worked on **2026-11-10**, twelve lines in four areas of three: the sky and
the draw ([10-sky](10-sky/), [07-objects](07-objects/)); effects
([11-effects](11-effects/), [13-control](13-control/)); damage and construction
([26-damage](26-damage/), [32-builder](32-builder/), [24-motion](24-motion/));
and power and the cockpit's figures ([23-economy](23-economy/),
[41-commander](41-commander/), [35-hud](35-hud/), [12-rsli](12-rsli/)). Seven of
the twelve stood behind a stand-in row, four of those rows with no line in this queue. **Eleven
closed and one narrowed** — a type-10 lump, whose material is read and in the engine and whose
lighting and tumble are not — and two more went with them, not sent to an agent, both **stale**: the
design state's `+0x370`, answered in [38-designs](38-designs/) since 2026-09-21, and the
constructor's page item names, answered there since 2026-09-14, which
[28-chassis](28-chassis/)'s own list still asked and which the coordinator re-read and struck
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

**This round corrects twelve premises.** [10-sky](10-sky/)'s 31 of 576 black keyframes
inside a body's window was the verifier's own count over every start opcode's window, the weather's
included, and this queue's recount, 12 of 541 by start and lifetime, took the wrong window too: a
body is up from its start to its stop, and the lifetime only paces its arc. Every doc had a camera's
values 0 and 1 as near and far by guess, [30-turrets](30-turrets/) saying so, and they are
read. [35-hud](35-hud/) had the dot's two coordinates swapped. [11-effects](11-effects/)
and the lump's stand-in row had a nameless block picking at random from its manager's whole list: it
counts its owner's own list 0 and lands on the last a little under half the time. The engine drew a
lump in its material's blend, and all 160 draw opaque. The time modes' row had nothing burning and a
shot tree never catching fire. The engine's store drained over its capacity alone, so the hero's idle
draw at half life cost 2.40 a second where it costs 4.80; it dropped a −1 battery, and its battery arc
followed a Tiny Tower's fitted 31,000. [29-weapons](29-weapons/) had a building's guns on its
clan's power, and they are on its own batteries. The engine took the font's height for the glyph
cell, which stood every line it stacks a pixel too far from the last. The wreck's burn's row had its
rate read only in outline. And [26-damage](26-damage/) had the hall-way searches passing over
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
[30-turrets](30-turrets/) and one of [29-weapons](29-weapons/) moved. The merged tree
passed every check: 404 tests, 1121 of 1121 checks, 673 engine tests and 284 install
tests, `ruff` clean.

## 2026-12-05

The seventeenth round was worked on **2026-12-05**, twenty-four lines in eight branches of three,
the fifteenth round's shape, each owning whole docs: what an effect redraws, fogs and is cut by
([11-effects](11-effects/)); the wreck's burn, a dead building and a round a blast takes
([26-damage](26-damage/), [13-control](13-control/)); a round's flight, a building's
weight and the dummies ([29-weapons](29-weapons/), [25-sensors](25-sensors/),
[35-hud](35-hud/)); the refit's dock and the roam ([31-packages](31-packages/),
[27-ownership](27-ownership/)); scenery, doors and the world search's hall ways
([24-motion](24-motion/), [08-arealmap](08-arealmap.md)); a clan's count, function 15
and a strength ([15-behaviour](15-behaviour/), [34-progression](34-progression/)); an
upgrade's point, a turned-away transport and a captured centre's research
([32-builder](32-builder/), [16-research](16-research/),
[23-economy](23-economy/)); and the water's mirror ([03-terrain](03-terrain/),
[10-sky](10-sky/)). Nineteen of the twenty-four stood behind a stand-in row, thirteen of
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
[03-terrain](03-terrain/)'s mirror drawing the beds alone while its eye is under a liquid: it
never sets its under-water flag. [11-effects](11-effects/) and [10-sky](10-sky/) had
the 1.7 rad at `0x1001ffd7` as the game's field, and it is the reflection camera's, the hero's being
1.3; this file's 2026-09-20 entry is rewritten with them. [24-motion](24-motion/) had the life
update 125 ms either side of 250, and it is 31.25. [26-damage](26-damage/) had a dead
building's other nodes still to be shot apart, and they go with node 0, 0 of 30 meshes rooting
elsewhere. This queue had a round a blast takes going off after a life update, and it goes off in
the blast's own walk. [32-builder](32-builder/) and its stand-in had a turned-away transport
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
turned-away transport. Outside the briefs' docs, [09-method](09-method.md) took the scripts
branch's trap and [02-texm](02-texm.md) the bump map's format, and the coordinator moved a
sentence each of [35-hud](35-hud/), [27-ownership](27-ownership/),
[10-sky](10-sky/) and [24-motion](24-motion/). The merged tree passed every check: 404
tests, 1128 of 1128 checks, 697 engine tests and 294 install tests, 263 of them `parkan-world`'s,
`ruff` clean once six long lines the branches' `verify.py` checks brought in were wrapped.

## 2026-12-13

The eighteenth round was worked on **2026-12-13**, and was the first to take one section whole: the
22 lines of *Mission 04*, in six branches, each owning whole docs but for
[24-motion](24-motion/), which two shared by section. The ground and flight
([24-motion](24-motion/), [30-turrets](30-turrets/)); hall ways and the capture walk
([24-motion](24-motion/), [31-packages](31-packages/)); the teleport's look
([13-control](13-control/), [28-chassis](28-chassis/), [10-sky](10-sky/),
[11-effects](11-effects/)); its rules and the AI's camouflage
([27-ownership](27-ownership/), [25-sensors](25-sensors/)); the maps and panels
([35-hud](35-hud/), [41-commander](41-commander/)); and the HQ, its orders and a
centre's research ([40-command-mode](40-command-mode/), [39-boarding](39-boarding/),
[16-research](16-research/)). **Eighteen closed and four narrowed**: the briefing's route, a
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
took the nearest. A third, that a building's footing takes no light, was the read's mistake and not
the engine's. **Two premises are corrected**: [31-packages](31-packages/) had the acknowledgements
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
them is queued. [14-controls](14-controls/) had a gun that has not fired answer 0 for its damage,
where the link that fills the figure runs as the object loads. And [31-packages](31-packages/) had
an attack answer a firer with its score, where it answers 1 or 0.

## 2026-12-15

The nineteenth round was worked on **2026-12-15**, and took three sections whole: every open line of
*Mission 02*, *Mission 03* and *Mission 04*, 21 in all, in seven branches of three, each owning whole
docs but for [24-motion](24-motion/), which two shared by section. The medusas and the
briefing's route ([34-progression](34-progression/), a flyer's walk points in
[24-motion](24-motion/)); a building's floors, cells and hole ([24-motion](24-motion/),
[08-arealmap](08-arealmap.md)); Mission 04 against its recordings ([35-hud](35-hud/),
[31-packages](31-packages/), [10-sky](10-sky/)); boarding and the saves
([39-boarding](39-boarding/), [17-saves](17-saves/), [25-sensors](25-sensors/));
command mode and the network ([40-command-mode](40-command-mode/),
[32-builder](32-builder/)); factories, transports and research
([36-factory](36-factory/), [23-economy](23-economy/), [16-research](16-research/),
[26-damage](26-damage/)); and a building's screens, the designer and a building's set-down
([27-ownership](27-ownership/), [37-designer](37-designer/),
[03-terrain](03-terrain/)). **Fifteen closed and six narrowed**: a boarded hero's place, to what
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
draw-side cause was not found, and is noted in [TODO.md](../TODO.md). Two faults older than the round
were found too: a program test read the player's own wins and failed on any machine that had won a
campaign mission, mended in `f3ea4b3`; and C03 M02's save test fails in a debug build at `aee5268`
and passes in release. The merged tree passed every check: 404 tests, 1158 of 1158 checks, 809 engine
tests and 416 install tests, 370 of them `parkan-world`'s, `ruff` and `rustfmt` clean.

The twentieth round was worked on **2026-12-15**, the same day, to clear the three mission sections the
nineteenth had left: their 9 lines, in three branches of three, each owning whole docs. They were
- the boarded hero and a building's floors and cells ([39-boarding](39-boarding/),
  [24-motion](24-motion/));
- Mission 03's transport, the debug keys and a unit's own lights ([23-economy](23-economy/),
  [40-command-mode](40-command-mode/), [10-sky](10-sky/), [35-hud](35-hud/),
  [11-effects](11-effects/));
- Mission 04 against its recordings ([16-research](16-research/),
  [34-progression](34-progression/)).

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
  pod's canopy (docs/24's ground sections, [03-terrain](03-terrain/));
- the devices: the mast's stowing arm, `CBuilding`'s cell walk and a device's countdowns and byte 0
  ([28-chassis](28-chassis/));
- the control system, the hero's input and the transport ([13-control](13-control/),
  [31-packages](31-packages/), [23-economy](23-economy/)).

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

## 2026-12-17

The twenty-second round was worked on **2026-12-17** on twelve stand-ins of the drawing: eight of
*Sky and rendering*'s nine, all but camouflage's, and four of *Effects and sound*'s that are drawn. Four
branches, each owning whole docs or whole sections:
- the water and its mirror: the liquid's draw, what the mirror holds, a liquid's microtexture
  (docs/03's water sections);
- what lies on the ground under a building or a robot: a building made in play, a footing's light,
  a robot's shadow (docs/03's insertion sections, docs/07's shadow);
- how a material's track and a sprite's page reach the device: the start stamp, an effect sprite's
  cell, the 2D layer's stage sets ([07-objects](07-objects/)'s material sections,
  [35-hud](35-hud/));
- the effects' lights, lumps and streams ([11-effects](11-effects/)).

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

## 2026-12-18

The twenty-third round was worked on **2026-12-18** on all twelve of *Sky and rendering*'s lines,
four of them stand-ins. Four branches, each owning one doc:
- the water and the ground's faces: the recordings' reflection mode, a bit-8 sprite in the mirror,
  a footing face's second UV pair ([03-terrain](03-terrain/));
- what a machine wears and casts: camouflage's remainders, a loaded game's emblems, a robot's shadow
  ([07-objects](07-objects/));
- what light does to a surface: the landscape's answer to an attach, C03 M02's roofs and mine glow,
  the prologue's ground ([11-effects](11-effects/));
- the lit colour, the fog and the scene floor: a scaled object's light, the pod room's panel figure,
  C02 M03's briefing plant ([10-sky](10-sky/)).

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
  flight and the refit's dock pick ([26-damage](26-damage/), [27-ownership](27-ownership/),
  [13-control](13-control/));
- weapons, turrets and the HUD: the fire line's angle routine and report codes, the guided lock's
  point, world class 2, the reticle's dot and the view lights ([29-weapons](29-weapons/),
  [30-turrets](30-turrets/), [35-hud](35-hud/), [37-designer](37-designer/));
- the AI's scripts: the single missions' towers, function 11's counts after a load, a `varset.var`
  default, the formula parser's four flagged operators and the recorded game's `AI_*` designs
  ([15-behaviour](15-behaviour/));
- the economy and the missions as the engine plays them: Ballen's Crossing's L-2f, C04 M02's
  landing flyer, a researched design built, a built mine's order 10 and an animal's turret
  ([16-research](16-research/), [23-economy](23-economy/),
  [31-packages](31-packages/), [34-progression](34-progression/)).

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
  ([34-progression](34-progression/), [15-behaviour](15-behaviour/),
  [20-resources](20-resources.md));
- how things walk: the tushkan in its stand anchor, the local path, the hull's turn and Mission 03's
  transport at its places ([24-motion](24-motion/), [23-economy](23-economy/));
- collision, the player's tick and two screens: `CBuilding`'s cell walk, a pod's canopy, the life
  update of the unit the player looks out of, the keys in a briefing and the help screen's *Controls*
  page ([28-chassis](28-chassis/), [13-control](13-control/),
  [21-briefing](21-briefing/), [35-hud](35-hud/), and two sections of docs/24);
- *The Convoy* set against Parts 6, 6.5 and 3: the second raid's warning, the Light Tower's shield, the
  sparkles, the effect light, the builder's upgrade and Campaign 02's Outpost
  ([26-damage](26-damage/), [32-builder](32-builder/), [10-sky](10-sky/),
  [playthrough-feedback](../playthrough-feedback/feedback.md)).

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
  scene, and the prologue's sky ([07-objects](07-objects/), [03-terrain](03-terrain/),
  [10-sky](10-sky/));
- effects and sound: the type-10 lump, *seen*, the hero's breath, the volcano's flame and the effect
  light ([11-effects](11-effects/));
- turrets and weapons: the raider over the rise, a building's damage, the round that killed the hero
  in C02 M04's valley tower, an animal's gun and a blown round's knocked-off nodes
  ([26-damage](26-damage/), [29-weapons](29-weapons/), [30-turrets](30-turrets/),
  and docs/34's medusas);
- motion: the walking animals' heights, the local path, a mover at a shut door, the player's
  countdown, the canopy and Mission 03's transport ([24-motion](24-motion/),
  [28-chassis](28-chassis/), [23-economy](23-economy/)).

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
  reflection falls on the water, and *The Convoy*'s sparkles ([10-sky](10-sky/),
  [03-terrain](03-terrain/));
- effects and camouflage: the type-10 lump, *seen*, the volcano's glow and camouflage
  ([11-effects](11-effects/), [07-objects](07-objects/));
- motion and turrets: the local path, the player's countdown, what turns an animal's body and a
  burnt-out generator's teleport ([24-motion](24-motion/), [28-chassis](28-chassis/),
  [34-progression](34-progression/), [27-ownership](27-ownership/));
- the AI, the briefing and the resources: a SuperAI made anew at a load, function 40, a mouse button
  in the briefing and the case of a resource's name ([15-behaviour](15-behaviour/),
  [21-briefing](21-briefing/), [20-resources](20-resources.md)).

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
  peak ([10-sky](10-sky/), [03-terrain](03-terrain/), [11-effects](11-effects/));
- motion and turrets: the local path's sub-areals, the canopy, Mission 03's transport and the
  Convoy's raider ([24-motion](24-motion/), [23-economy](23-economy/),
  [29-weapons](29-weapons/));
- ownership, the AI and progression: a pod in a shell, `iron3d.dll`'s game-message callback, C04
  M02's capturer held at its landing and the Convoy's second raid
  ([27-ownership](27-ownership/), [26-damage](26-damage/),
  [34-progression](34-progression/), [31-packages](31-packages/));
- files and formats: saves, the twelve clip-less guns, the three constructors and the text-out
  callers ([17-saves](17-saves/), [19-descriptions](19-descriptions.md),
  [22-settings](22-settings.md), [12-rsli](12-rsli/)).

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
  patch's squares and the landscape's managers ([07-objects](07-objects/),
  [03-terrain](03-terrain/), [22-settings](22-settings.md));
- effects and the screen: the type-10 lump, the volcano's place, the sparkles, the effect light, the
  text box and `data.tma`'s word ([11-effects](11-effects/), [10-sky](10-sky/),
  [12-rsli](12-rsli/), [04-missions](04-missions.md));
- motion and the AI: the local path, the canopy, Mission 03's transport, the `AI_*` designs and C04
  M02's capturer ([24-motion](24-motion/), [08-arealmap](08-arealmap.md),
  [23-economy](23-economy/), [15-behaviour](15-behaviour/),
  [31-packages](31-packages/));
- combat, the Convoy and the saves: the raider, the hero's death in C02 M04, a shell's nodes of 0 hit
  points, the second raid and the saves' chunks ([29-weapons](29-weapons/),
  [26-damage](26-damage/), [27-ownership](27-ownership/), [17-saves](17-saves/)).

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

## 2026-12-23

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
- [21-briefing](21-briefing/)'s spline tangent *shared with the stop after*: the read's second term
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

## 2026-12-24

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
- [15-behaviour](15-behaviour/)'s strength of *every object standing within f*: its units;
- the queue's *own strength 19* of C01 M03's generator, which was the building itself;
- [24-motion](24-motion/) of 2026-12-15, *the step holds the velocity the planner tests to the live top
  speed*: the planner tests it first, and [34-progression](34-progression/)'s medusas with it;
- the queue's first leg of the monster's second raid that *agrees within about 2 s*: it was 5 to 7 s slow;
- the flame's *nearest in kind*, a first axis straight up: over the whole shot it draws 202 yellow pixels for 75;
- and *a difference that belongs to the briefing*, the flame's agent's own first answer: to one shot, once
  another briefing's flame was seen to burn as read.

The coordinator was wrong twice besides: in a brief that had a patrol not answer a call for help, which
[31-packages](31-packages/) had right, and in taking the plant to be set down on every tick of a briefing.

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
- [11-effects](11-effects/)' of this same day, *a still effect passes the test for nothing*: once in a while;
- the flame's *in play the same plant burns flat*: but for one particle in forty;
- [24-motion](24-motion/)'s, that the seam cost Mission 04's helicopter 70 s: the engine's walk out did;
- [31-packages](31-packages/)'s, that the recording's helicopter starts from a place of its own: its
  escape ended there;
- [29-weapons](29-weapons/)'s *order record*, whose id is the building a unit stands on, and its animal's
  test, which is the only one an animal is asked and no second chance;
- and [35-hud](35-hud/)'s, that no recording names a *Tiny Tower*: Part 1 does.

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

## 2026-12-26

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
- [29-weapons](29-weapons/)'s height in the score, there since 2026-09-13, with the 163 m of the Light Tower's own line and the gun
  towers' 237 and 279 m that came of it: a store with two arguments pushed was read as another slot;
- [24-motion](24-motion/)'s *only the drawn body takes the lean*;
- the same doc's *it is not in the set-offs*, of the first raid: it is in the slow anchors;
- and its *no one height over a stone will do*: the stone's outline was wrong, and not the height;
- [29-weapons](29-weapons/)'s waits of a `12wel2`'s launchers, 1.67 to 3.33 s by their clip's 18 rounds and not 3.3 to 6.7, so that C01 M03
  does tell the first aim;
- and [30-turrets](30-turrets/)'s −1 behind a turret's 1.1, *inferred* and now read as no network session.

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

## 2026-12-28

The thirty-fifth round was worked on **2026-12-28** on all three lines but the network protocol, which the player left out, by four agents: one each for the
uptime and the stack slots, and two for the AI's aims, whose footage was split between them.

**All three closed**: what else goes by the machine's uptime in a single, whether any other read takes one stack slot for two, and whether a recording shows the
rest of the AI's aims. Four new lines came out of it: which speeds read off a recording carry its computer's clock, whether a turret follows a lost target or the place it was last seen,
the functions the slots' sweep could not vouch for, and whether a flyer goes down with the building it flies over. The queue goes from 4 lines to 5.

**The engine changed in four places**, and all but the last reach most missions:
- an attack weighs the way to its target against 200 m, and not to the point it has drawn;
- a gun with no magazine waits for nothing but its stroke and its interval, 258 of the 551 guns the missions place;
- a unit's unguided guns have no range gate on the first target it takes (overturned by the thirty-sixth round: a building's have none; a unit's have);
- with `--uptime` every machine, gun and round adds up its steps on the clock the effects go by. The default, a computer just switched on, is the player's word and plays as before.

It was right on all three aims.

**One negative carries its controls**: free fire on a building is in no recording on hand. The map has an enemy on C03 M02's bridge in 19 passages, and the deck is in view in none; a wingman's rocket is plain
from over 200 m. And the slots' sweep finds none of 836 claims wrong, with the pair it was made for coming out.

**Seven premises were corrected**, each where it stands:
- [31-packages](31-packages/)'s 200 m, which was the way to the drawn point: a call's out block read under pushes, the round before's trap in another shape;
- the same page's fire of an animal by a rule of its own within 200;
- [29-weapons](29-weapons/)'s wait of 0.5 to 2 s for a gun with no magazine, and with it the waits the last round weighed two silences by, which are the stronger for having none;
- the same page's *an AI unit's unguided guns keep their range gate*;
- its lead, which takes the unit's own velocity off;
- the queue's *an animal whose round has no seeker*: one of 3.0 rad holds nothing either, and it was the large spider that told;
- and [11-effects](11-effects/)'s *a unit's motion may step*: it goes at another speed.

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

And of earlier ones: [32-builder](32-builder/)'s property `0x202`; the slope limit of a query that has none ([24-motion](24-motion/)); [35-hud](35-hud/)'s square and scale; the medusas' late first spits as a sign that they turn first; and Part 6.5's clock.
A `CC CC CC` inside a constant had cut one function in two.

*Read since the stand-in was written* goes from 58 rows to 59, for the marker over a building; *Settled* stays at 21.

The coordinator re-read the sphere's radius, the placement's test, the frame's floor, the plume, the square, the turret's reset and what its bind asks, the pick's timer and the gun's driver; timed the hero's cannon by its own sound with no period assumed;
looked at the plume and the lode in their recordings; built the slots' sweep again on the merged tree; and found the seventh of the engine's changes by asking which query a corrected page was about.

**The merged tree failed two tests at first**, neither on any branch alone. The flyer's new test had its monster over the generator by luck, and with the pick on its timer it went another way: it starts over the middle now, counts the stages broken *under* it, and fails on the
rule of before. And Brute Force on easy waited for a fight that could not end: the Transformer had lost its eight guns and the flyer its two best, and they circled each other for thirteen minutes. The hero steps in now where a minute goes by with nobody hurt. **All plans
were played on the seven seeds**: 88 plays of 91 are won, Brute Force lost on hard (3735928559) and medium (12345) and Dead City on 2; The Last Gate, which lost one before, wins all seven.

**Then the tree passed every check**: `winnable::`' 13 missions, 12 at the first run and all 13 with Brute Force's plan mended; the engine's 86 slow tests and its 1437 in `quick`; 417 tests and 1193 of 1193 checks; `rustfmt`, `ruff`, and
clippy 1.98 with `-D warnings`.

## 2026-12-30

**The disagreements.** The rearranging of the docs had left some ninety places where two passages of the evidence
said different things. Each was taken back to the shipped files, the code or a recording. About a fifth were no
conflict: two counts over two bases, or two versions of openparkan's engine, and the passages now say which. In the
rest one side was wrong, and in a few both were. Two came out as well known as they can be without new work, and
are written as such: what sets the distance the raid of C03 M02 launches from
([29](29-weapons/evidence/ai-fire.md#what-sets-the-raids-launch)), and when the second raid's timer of
Part 6.5 falls, good to some 15 s ([34](34-progression/evidence/missions.md)).

**Premises this corrects**, each with its entry in the subject's `history.md`:

- a new machine plays its file's state 0 first ([24](24-motion/evidence/states.md#the-state-a-machine-starts-in));
  the search for the writers of the field had passed over a copy, which is no store;
- a mission's theme plays from its load, under the briefing ([34](34-progression/evidence/sound.md));
- the ground's texture turns once in 70 to 512 units, by the map, and not in 170 to 256
  ([03](03-terrain/evidence/file.md));
- a damaged building piece changes its materials as well as its shape ([07](07-objects/evidence/meshes.md));
- an internal part's model is never drawn on the machine
  ([07](07-objects/evidence/files.md#an-internal-parts-model-is-not-drawn-on-the-robot)).

**What the engine does otherwise** came out of the same reads, and is filed in
[STAND-INS](../engine/STAND-INS.md): a gun's wait that an order cuts short, the small guard that captures, and the
parts of seven unit files no mission places. The theme that waited for the briefing's end, `VOICE_NO_CPU` and the
target panel's distance were put right the same day. The gun's wait is a [question](../OPEN-QUESTIONS.md) too, since no recording
has been asked. One row of the list was found to be done already, the upgrade's answer to a refit.

## 2026-12-31

The thirty-seventh round was worked on **2026-12-31**, on what was left of the AI unread: the 49 functions that
[COVERAGE](../analysis/COVERAGE.md) put first and four beside them that had been read at a few places only. Four agents took
them, by subject: orders and tasks, weapons and the areal map's questions, what is cut out of the areal map, and what a clan knows and plans.
None of the queue's lines was in it.

**All 53 are read, and the twelve questions made of them closed.** 1.51 of the 2.65 MB of the game's own code is read now, 57%. The guesses the list was
drawn up with, by who calls a function and what it logs, were wrong for some: `0x10028330` gives an attacker no object to follow, `0x1001c9a0` asks about a turret and not a
load, `0x10009ef0` reads nothing from a file, and `0x1001c3e0`, *run by every unit's and building's tick*, runs for buildings alone in the shipped game.

**The engine changed in some twenty places.** What a player may notice:
- **an attacker goes into the building its target stands in**, and one too large for it, or an animal, stays at a corner; with a wall between, it fires on the building;
- after ten seconds of a fight it goes right up to its target;
- a tiny or small guard of another clan's building takes it first, and takes its own back once lost;
- **a worn gun, turret, engine, radar or running gear sends a unit to a dock and switches its repair on**, and one gun without limit keeps it from ever going for ammunition;
- a unit out to capture leaves for a dock whenever it needs service;
- **the first bot of a factory put up or upgraded in play is free**, and a mission's *Life state* and *Invulnerability* are read;
- a felled tree and an upgraded building leave no hole behind, and only a contour wholly inside an areal is gone round;
- a transport without a turret stands, and one with no mine to go to keeps its order.

One was an older fault of the engine's own: a guard stopped guarding for good when a refit or an attack over its patrol ended early.

**What was negative carries its controls**: no unit is ever in the two fire modes that weigh contacts, with all 20 callers of the request read; six of the nine questions of the areal map are asked by
nobody, where the same search finds 69 calls of another; nothing reads the number of a linked zone, where 19 readers of its neighbour are found; no script names four variables the clan's takt writes, where `fDifficulty` is read in 55
places; and nothing gives orders 13 and 23.

**Premises corrected**, each where it stands:
- [31-packages](31-packages/): *an attacker sometimes follows an object*; the *unstuck* of a long fight; a capturer that holds on to a fifth of its life; and *with no mine the transport's order ends* ([32-builder](32-builder/));
- [26-damage](26-damage/) and [27-ownership](27-ownership/): *C02 M04's Light Towers do not repair a turret shot off and nothing else*. They do, as the player who reported them had said. **An install test had pinned the wrong reading**;
- [04-missions](04-missions.md): *a factory has no free bot until a mission gives it one*;
- [24-motion](24-motion/): *a building's death empties its order list*, and *every footprint joins an areal's holes*;
- [32-builder](32-builder/): the upgrade seen in Part 6 makes a Large Factory and not a Medium one, which two pages had disagreed on.

*Read since the stand-in was written* stays at 53 rows, one gone and one new; *Settled* stays at 21.

The coordinator re-read the free bot's store, the modes of the 20 requests, the hole's filing, the zones' two calls and what the nine others at the same offset are made on, both service tests to their ends, the guard's branch, the
close-in's two times and the capturer's gate; read the factory's name and its sign off Part 6 at each size; and broke two of the engine's changes to see their tests fail.

**The merged tree failed three plays at first.** *The Dead City*'s wanted the research centre to stay the player's, and the two flyers told to guard it take it back; its script opens the objective again as it goes, and the win asks nothing of it. The other
two were *The Last Gate*'s, on the play's own seed alone, and not by a fault of the round's. **The hero was thrown onto the generator's roof** as he ran in between its two sliding leaves. The engine of before the round throws him the same way, run for run,
from 45 of 48 starts, and does as read; whether the game does was made a new question, the queue's sixth line ([closed the same day](24-motion/history.md#closed-on-this-page)). The plans' player waits for a door to open now, as a person does, and steps across to a goal he is
walking past.
**All plans were played on the seven seeds**: 90 plays of 91 are won or go as they should, where it was 88. *The Dead City* and *Brute Force* win on every one. The one that does not is the raid on the bunker on 3735928559: the monster is thrown off a
Large Factory it climbs over, by the same sum of pushes.

**Then the tree passed every check**: `winnable::`' 13 missions; the engine's 84 slow tests and its `quick` tier; 481 tests and 1196 of 1196 checks; `rustfmt`, `ruff`, and clippy 1.98 with `-D warnings`.

**The sixth line was closed the same day**, by the player's word that a door in the original pins a machine and never throws
it. The push-out was read again from its start. **It gathers its faces by the segment's filter**, so a doorway's quads hide no
leaf; the engine had gathered them, and with them every shut door in the game had lost its front. 45 walks of 48
were thrown, and none is. The plans' player waits at no door now, and walks a way to its end where he
had looked for another every 20 s. Two things said above are corrected by it:
- *the engine does as read* of the throw. The evidence had said that the use of that filter was not traced, and the ledger
  that the function was not read;
- *thrown by the same sum of pushes* of the monster on 3735928559. It is put back on the factory's hall way as its escape's 20 s run
  out, which is the game's rule. That play still ends otherwise, and is the one of 91 that does.
