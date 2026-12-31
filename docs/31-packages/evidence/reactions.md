# Evidence: what a unit does between orders

What [reactions.md](../reactions.md) rests on, under the same headings. Addresses
with no module are `Behavior.dll`'s, unless the passage has just named another.

## Between orders

Status: *read*.

**The six interrupt reasons** (*read*). A self-given task is inserted by
`0x100179c0` with a reason, and `0x10034510` builds its task from the reason:

| reason | the task | who asks |
|---:|---|---|
| 0 | `M_Task_Attack` on the best-scoring hostile contact | the engagement ([Joining a fight](#joining-a-fight), `0x10017e70`) |
| 1 | `M_Task_Attack` on a logic id | **retaliation**: a unit hit by an explosion attacks the object it came from ([A hit pulls a unit in](#a-hit-pulls-a-unit-in)) |
| 2 | `M_Task_Attack` on a logic id | nothing found |
| 3 | `M_Task_Reload`, a trip to a dock | refitting (`0x10017d50`) |
| 4 | none: the builder returns nothing | nothing found |
| 5 | `M_Task_Attack` on a **place** | **a call for help** ([below](#the-call-for-help)) |

So a task's priority for reasons 0–2 and 5 is its willingness to be pulled into
a fight, for 3 into a refit. The only callers of `0x100179c0` are the four
named, so reasons 2 and 4 are tested by the priorities but never asked.

### What each task answers

**Every task's answer** (*read* 2026-12-13, slot 12 of each of the twenty
vtables of [The orders](orders.md#the-orders)). *Base* is `0x100018a0`: 1 for a fight, within 1,000 of where the
unit stands, and for a refit 1 while a dock is reachable and 0 otherwise. What each answers a hit,
reason 1, is [below](#what-each-task-answers-a-hit), and a call for help, reason 5, in
[its own section](#the-call-for-help).

| task | 0, an engagement | 3, a refit |
|---|---|---|
| stop (`0x10031d90`), mine (`0x1002cd00`), construct (`0x10029990`) | base | base |
| go (`0x1002b390`), transport (`0x10031f40`), build (`0x100285c0`) | 0 | base |
| follow (`0x1002acd0`) | **1 if armed**, within 2 × radius + 20 of the leader | base |
| patrol (`0x1002d250`) | 1 | base |
| search (`0x10030000`) | 1 looking for enemies, else 0 | base, but for a capture whose unit wants charge alone and has over 0.3 of it: 0, [below](#a-captures-gate-for-a-refit) |
| attack (`0x10026b10`) | 0 if an order gave it, else the contact weighed against its target | base |
| migrate (`0x1002c640`) | by where the animal and the contact stand | base |
| refit (`0x1002e710`) | 0 | 0 |
| upgrade (`0x10033200`) | 0 | base in its first two states, then 0 |
| random go (`0x1002e470`) | 0 | base |
| standby (`0x10031c80`), shutdown (`0x10031b10`), the escape (`0x1002b9f0`), boarding (`0x1002b0e0`), research (`0x1002f460`), the construction sphere (`0x10031140`) | 0 | 0 |

### A capture's gate for a refit

Status: *read*, and *checked* in an emulator.

A search by type or on one building (`+0x5c`; a search for minerals and one for enemies are not asked)
answers a refit by the unit's state (`0x1003004a`–`0x100300ce`):

| the unit | is let go |
|---|---|
| [needs service](../../27-ownership/evidence.md#the-three-tests), whatever its life and its charge | **yes** |
| needs none, its charge under half and over 0.3 | **no** |
| needs none, its charge at 0.3 or less | yes |
| wants ammunition alone | yes |

*Let go* is the base's answer, 1 while the clan has a dock. The code compares the life with 0.2 and the charge
with 0.3, and holds a unit over both. But it calls the charge's test (`0x1001cbe0`), which is what writes the
charge, **only where the first test, needs service (`0x1001c700`), has answered no** (`0x1003007c`). With a yes it
goes straight to the comparisons (`0x100300a8`), and what it reads for the charge is the word its first instruction
pushed, the task's own address. As a float an address up to `0x3e99999a`, 1.05 GB, is no more than 0.3, so
the unit is let go. It looks like a slip: by the figures compared, a capturer was to hold on down to a fifth of
its life. *Checked* by running `0x10030000` with its four callees stubbed, on seven states and five addresses:
as the table says at the four addresses under 1.05 GB, and at `0x45000000` a unit that needs service is held, down to 0.2
of its life. That the game's heap never lies so high is *inferred*. The engine does as the table says.

### The gate

**The gate** (`0x100179c0`) every interrupt passes, in order:

| | refused when |
|---|---|
| 1 | an animal (`0x20000000`) whose current order is not 15, migrate: **an attacking animal takes no other interrupt** |
| 2 | `DeterminMode` is set |
| 3 | the unit is a building |
| 4 | its clan's type is 3, neutral |
| 5 | its current order is 7, build |
| 6 | the running task's priority for the reason (slot 12) is 0.3 or less |
| 7 | the pause `+0x5e0` has not run out: **2 s plus up to 3 s** (`0x1000388e`), one for every reason, started again whenever the gate reaches it, even if what follows fails |
| 8 | a unit that is not a building with a speed cap (`+0x614`) below 0.5 or no mobile flag (`0x800`) (`0x10034510`) |
| 9 | the attack's target (`0x10026d40`) is missing, itself, **of its own clan**, or destroyed: **no relation, radar or distance is asked** |
| 10 | the unit has no weapon (the attack's start) |

The new task goes on top. Its limit is the running task's answer merged with the
running task's own, the tighter of each winning, and its start stamps the limit's
timer (`0x100349a8`). Slot 9 (`0x10001660`) ends the attack past its time or outside
its circle, in three dimensions, and the task beneath starts again.

### A unit that cannot move

**Row 8 of [the gate](#the-gate) leaves out every unit that cannot move**: the 28 placed gun towers, which are warriors
by Type and stand at 0.2 m/s, take no attack by any interrupt, and no refit. Nor do they take an
order (*read*). The flag `0x800` is set as the behaviour is built (`0x10003c95`), and the unit's
first takt clears it, its live top being under 0.5 (`0x100051b0`–`0x100052b0`); the live top is
never over the authored one, so it stays cleared. Two places read it: this factory, and
`AddOrder`, which refuses every order with it clear (`0x10004b25`), and has refused a tower
before that, from the start, by its battery of capacity −1
([34-progression](../../34-progression/evidence/missions.md#addorders-float-test-refuses-a-tiny-tower)).
The takt that finds it clear returns before it runs the task stack (`0x10034a30`). So **a tower
stands in the stop it was built with for as long as it lives**, its guns on the nearest hostile
contact within 500, and fires by its bar and never freely: 266 m for a cannon
([29-weapons](../../29-weapons/evidence/ai-fire.md#how-far-a-gun-tower-fires)), which two
recordings show it keeping to. openparkan asks row 8 of every interrupt.

### A refit, and no order at all

- **Refitting.** A unit whose life or charge is below half, or whose guns are
  mostly dry, sends itself to a dock as a reason-3 task
  ([27-ownership](../../27-ownership/)). The default priority lets reason 3
  through only if a dock is reachable (`0x100018a0`).
- **With no order.** An animal's default order is 15, migrate; a mine's is to
  mine (`0x100088f0`). A unit placed inside
  a building gets a line in the log ("Give default patrol inside building order",
  `0x1000ac4c`) and no order: what the line stores has no reader
  ([Which paths](tasks.md#which-paths-a-unit-leaves-a-building-by)).
  **A unit left idle or stopped on a building escapes** from it
  ([The escape](tasks.md#the-escape)).
  For other units no default order was found: an empty stack answers with an
  embedded stop task, and a go to a place that was a unit's only order leaves a
  patrol of 150 about it ([Route — go](orders.md#what-each-package-does)) ([Which objects run a behaviour](orders.md#which-objects-run-a-behaviour)).

## Joining a fight

Status: *read*, and *measured on openparkan's engine*.

- **Engaging.** Each time the unit takt's check comes
  round, 0.96 to 1.9 s apart and before the running task's own takt
  (`0x10005161`–`0x10005187`,
  [25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)),
  `0x10017e70` scores the radar module's hostile contacts
  ([25-sensors](../../25-sensors/)) through the current task, and keeps the first
  that scores best above 0 (`0x10017f75`). A contact that is on the list and not on
  the clan areal map has no score. By default one scores by its wounds and its guns
  over its distance, and 0 from 500 (`0x10001010`, [the patrol's score](tasks.md#what-it-scores-slot-13-0x1002d390-and-lets-through-slot-12-0x1002d250)):
  not the nearest, but the wounded and the well armed first. `0x100179c0` then
  inserts a reason-0 task against the best contact, unless any of these holds
  (*measured on openparkan's engine*, over 20 missions of five minutes with the hero idle:
  88 engagements, 26 with more than one contact to choose from, 4 of those not the
  nearest, 19 an attack turning to another):
  - `DeterminMode` is non-zero;
  - the unit's own type has bit 31, a building;
  - its clan is neutral (type 3);
  - its current order is `BUILD`;
  - it is an animal that is not migrating;
  - the current task's interrupt priority is 0.3 or less (`Behavior.dll:0x10017a83`).

  Standby, shutdown, go, build and transport all answer 0 to reason 0, and so do
  Search and capture, Capture building and Search minerals; Seek and destroy
  answers 1, and Follow me when the unit is armed. **So a
  unit engages on its own while stopped, guarding, following, seeking and destroying or
  attacking, but not while standing by, moving on a route, capturing, searching
  for minerals, building or transporting.** Engaging here means taking up an
  attack task. Picking a target to shoot at while the task goes on is the fire
  control's, below. Which contacts score, and how far the attack may take the
  unit, are the current task's to say:
  [The patrol, tick by tick](tasks.md#the-patrol-tick-by-tick) reads a patrol's,
  and [A task's limits](tasks.md#a-tasks-limits) the circle a task hands its
  attack.

### A wingman on Follow me

So **a wingman on Follow me takes up fights of its own**, held to its leader's
circle, 60 for the menu's order: it goes for the contact, and past 60 from its leader the
attack ends and it follows again, until the gate's pause of 2 to 5 s lets the next one in.
Follow's start zeroes its two timers (`0x1002ae00`), so it measures at once and turns
back. *Measured on openparkan's engine*, over four draws of Mission 01 with the hero 200 m
from `tut1_e1`: each of the two wingmen goes for it at least twice and turns back 60 to 85 m from
the hero. No recording looked at shows one leave its leader for an enemy.

## A hit pulls a unit in

Status: *read*.

- **Retaliation and a call for help.** `MBehaviour::SendMsg` passes messages
  `0x19` and `0x1a` to slot 67 (`0x10005b01` → `0x100064b0`), which logs
  "Explode at [..] received from". Unless the unit is a building, it finds the
  object the explosion came from and asks for a reason-1 attack on its logic id
  (`0x10018060`). It then calls for help (`0x1000c260`): every warrior
  (`0x1008000`) of its own clan's areal-map snapshot within **400** of it is
  sent message `0x12d` with the victim's logic id. That message reaches slot 68
  (`0x10005aee` → `0x100065a0`), a reason-5 attack on the victim's place
  (`0x10018030`). The 400 is a constant of its own (`Behavior.dll:0x10059630`),
  not `Patrol_Attack_Range`.

**Every hit tells its victim who fired.** `ILifeSystem` slot 8
(`Control.dll:0x1000ebc0`), the hit a struck object takes, first sends its object
message `0x19` with the firer's object id (`IGameObject` slot 13 with class `0x10`,
`0x1000ebdf`). That is before the shields, the invulnerability test and any damage
is worked out, so a direct hit and every object a blast reaches (`0x10012ce0`) are
told, **whatever the hit does to them**. A round passing through a shield bubble
tells the shielded object too (`0x1000d1ed`), while its firer exists. The id is the
round's property 127 (`0x10011766`, setter `0x1000e9d2`), which the gun's fire
(`0x1002a3e8`) sets to the firing unit's id. **Message `0x1a` is never sent**: a
search of every binary finds the two `0x19` sends and nothing else.

`AniMesh.dll:0x10001370` routes class `0x10` to the agent's behaviour
(`MBehaviour::SendMsg`), and slot 67 (`Behavior.dll:0x100064b0`) takes it. It does
nothing for a building, for a network mirror (property `0x208`, `+0xa64`), or
in the editor (`+0xa04 & 4`, from the game mode's bit 2, `bEditorMode` as
`Capture` names it, [27-ownership](../../27-ownership/evidence.md#teleport-in-0x8000)). Otherwise:

1. It asks for a **reason-1 attack on the firer's logic id** (`0x10018060` →
   `0x100179c0`).
2. Unless the victim is a hero (`0x1020000`), it adds **0.004** to its clan
   SuperAI's decrease toward the firer's clan (`ai.dll:0x10001fe0`, the SuperAI's
   vtable slot 13; the `1.0` this call pushes at `Behavior.dll:0x1000657f` is the slot's
   third argument and it is never read). The clan's takt,
   every 7–8 s (`ai.dll:0x100017f0`), takes that off the attitude and reads the word from it
   again ([25-sensors](../../25-sensors/evidence.md#what-moves-an-attitude-being-shot-and-nothing-else)),
   so enough hits turn a neutral or allied clan hostile, both ways: **13** on an
   ally, **42** inside one takt on a neutral. **This is the only thing in the
   game that moves a relation**, and it only moves it down.
3. It **calls for help** (`0x1000c260`): message `0x12d` to every warrior
   (`0x1008000` and no other bit) in its clan's areal snapshot within **400**, in
   three dimensions. Each asks for a reason-5 attack (`0x10018030`) on the nearest
   hostile warrior, builder or transport (mask `0x100e000`) its clan knows within
   **3,000** of the victim, across the ground (`0x10001120`). **A hero is never
   picked**, so a call against a lone hero finds nothing
   ([The call for help](#the-call-for-help)).

### What each task answers a hit

**What each task answers a hit** (slot 12 with reason 1, and its limit):

| task | answer | the attack's limit |
|---|---|---|
| stop, and the tasks that embed it (seek and destroy, mine, construct) | 1 | 1,000 about where the unit stood (`0x100018a0`) |
| patrol (`0x1002d250`) | 1, wherever the firer is | a place: radius + 60 about it; a building: radius + 80; a unit guarded: radius + 60 about it; inside a building, none |
| follow (`0x1002acd0`) | 1 if armed | 2 × radius + 20 about the leader |
| an attack an interrupt made (`0x10026b10`) | 1 to a firer that scores above its own target, else 0 (`0x10026c7a`–`0x10026c89`). The score is 1000 ÷ (*d* + 10) across the ground, 0 from 700 or with no snapshot record (`0x10026cd0`) | its own |
| an attack an order gave (`+0x54` 1) | 0 | |
| migrate (`0x1002c640`) | 1 | by where the animal and the firer stand, across the ground ([below](#a-migrating-animals-attack)) |
| refit (`0x1002e710`) | 0, as to every reason but the 4 nobody asks | |
| upgrade (`0x10033200`) | 0, on its way to the building and at work on it alike | |
| standby, shutdown, go, transport, build, capture and capture building, search minerals, random go, the escape, boarding, research, the construction sphere | 0 | |

## The call for help

Status: *read*, *measured* and *seen*.

**Who calls.** Every victim but a building, a mirror and, in the editor, anyone: the
call is the handler's last step (`0x10006592`), after the victim's own ask
(`0x10006560`) and the attitude (`0x1000658c`). The three ways out of those steps, a
message that names nobody (`0x10006523`), a firer that is gone (`0x10006539`,
`0x1000654d`) and a victim with no SuperAI (`0x1000656a`), jump to it and not past
it. The hero's test (`0x1000656c`) skips the attitude alone, so **a hero who is hit
calls his own warriors**.

**Who hears it.** The clan's areal map (`MBehaviour+0x54`) lists the clan's warriors
(`0x10015310`), at most 5.9 s old ([Where a search
looks](tasks.md#where-a-search-looks)); each id is then looked up, and the
400 is measured between the two as they stand (`0x10014ac0`, `0x10014f90`), strictly
under it (`0x1000c2fc`). A dead unit's record holds −1 for its Type and is passed over
(`ArealMap.dll:0x10006ff8`). *Measured:* **191** of the 296 placed units have the Type, 28 of them
towers that cannot answer. The victim is on its own clan's list and hears itself, and
its gate refuses it, the pause just restarted by its own ask; only where nothing is
known to have fired does it answer its own call.

**What each goes for.** `SetTarget` is given the victim's place (`0x202`, `0x100149b0`)
and takes the record nearest it: of a hostile clan by the behaviour's own test (slot 52,
`0x1000d460`), of a Type with no bit outside `0x100e000`, strictly within 3,000 across
the ground (`0x100011e8`). No radar is asked, nor how far off the unit called is.
*Measured:* 219 of the 296 placed units may be picked; the 37 heroes, the 11 HQs and the
29 animals may not.

**With nothing to go for the call still costs.** `SetTarget` answers 1 with a target of
−1 (`0x10026fa6`), and the attack's start then looks again about the unit's own place
(`0x10027112`–`0x10027123`). With none there either it fails (`0x10027183`), and the
stack takes it off (`0x100349bc`–`0x10034a1c`): the task beneath runs on and is not
started again. But the gate's pause has restarted, so **the unit takes no interrupt for
2 to 5 s**, not even a hit of its own, and the start has switched its camouflage and its
repair system off (`0x1003494f`–`0x10034976`).

**What each task answers it** (slot 12 with reason 5):

| task | answer | the attack's limit |
|---|---|---|
| stop, seek and destroy | 1 | **none**: the base priority writes its 1,000 for reasons 0 to 2 alone (`0x100018b5`, `0x10001948`) |
| patrol (`0x1002d2d5`) | 1 | a place: radius + 60 about it; a building: radius + 80; a unit guarded: radius × 1.3 + 78; inside a building, none |
| follow (`0x1002ace7`) | 1 if armed | 2 × radius + 20 about the leader |
| **every attack**, an interrupt's too (`0x10026be0`) | 0 | |
| go, transport, build, capture and capture building, search minerals, random go, refit, upgrade, standby, shutdown, the escape, boarding, research, the construction sphere | 0 | |

So a unit already fighting never turns to a call, a patrol or a follower is held to its
own ground, and a unit with no orders crosses the map to the fight. The attack ends as
any interrupt's does.

**Seen** on *Outflanking Maneuver* ("Let's Play - Parkan: Iron Strategy, Part 1",
9_rcJkRzgZQ; places off the radar, the compass and the satellite map). No script
orders the wheeled `12wel2` and the flyer `12fly1`, ids 8 and 7: `c1m3e` reserves both
(function 51), and they stand by the towers' gate at (904, 368) and (918, 318). The
hero's laser first hits TSW-4 at 11:36, near (600, 531), 345 and 383 m from them, and he
is 460 m and more from both. At 11:56.5 the map has them at (638, 441) and (694, 466),
277 and 268 m on their way, 16 s at their top speeds of 17.2 and 17.9 m/s; and 150 m from
the player's SWW-2, the one hostile warrior there is, whose shield is red two seconds
later. The hero was never what they came for.

In openparkan, on the hero's way as the recording has
it and over 30 walk seeds, the two never come without the call. With it, and with the spiders guarding
the Generator ([15-behaviour](../../15-behaviour/evidence/functions.md#what-a-place-is-held-by)),
they come in 1 run of 30, the one in which a spider is hit within 400 of them (197 m; 403
to 719 in the others), and are at the hero's by 52 s. *Not established* is why the
recording's TSW-4 walks east to where they hear it.

## Animals and their pastures

### Migrate: an animal's pasture

Status: *read*, and *measured*.

Order 15's task (vtable `0x10059aac`) keeps an animal on its clan's pastures,
the clan's zones as the mission file gives them: a centre, an inner radius and
an outer one ([04-missions.md](../../04-missions.md)), which `IMission` slot 8 hands
the areal map as the clan's *migration areals* (slot 35, `ArealMap.dll:0x100220e0`).

- **One pasture a clan.** The system areal map keeps a current pasture per
  clan (slot 47, `ArealMap.dll:0x10022230`). It answers the same one until the
  clan's timer runs out, then picks `rand() % count` — the same one again,
  possibly — and restarts the timer. The timer's words are 937 and 1875, ×64
  ms (`0x1002ab37`, `0x1002ab3d`): **60 s, plus up to 120 s**. The current one
  starts at −1, so the first question picks at once (`0x10022264`); a clan with
  no zones answers −1 and logs *"Migration Place Error: Clan … has no
  MigrationAreals"* (`0x10022294`). Only a question moves the clan on: the
  answer changes when an animal asks after the timer has run out.
- **The start** (`Behavior.dll:0x1002c9d0`) asks for the clan's pasture into
  `+0x60`, starts its own timer at 60 + up to 120 s (`+0x58`), walks to a
  point, and starts a second timer at 5 + up to 10 s (`+0x64`). Both use the
  attack task's timer helper, (fixed, random) in seconds (`0x1004c4c0`).
- **The point** (`0x1002cba0`): the pasture's centre plus (*u* × inner,
  *v* × inner), where *u* and *v* are each `rand()` over 32767 held to at least
  0.2 (`0x10059770`, `0x100597e8`), and the centre's own height. The walker does
  not keep that height: the walk to a point gives each trajectory point the
  ground under it and 15, and an animal's 30 and up to 50 more, 45 to 95 m over
  the ground ([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)). **Both
  offsets are positive**, so the point always lies in the square to the +x, +y
  side of the centre, 0.2 to 1 inner radius along each axis. It tries up to 50
  points until the walker takes one (`0x10001960`, `0x1002cc92`), at the unit's
  speed × `Go_SpeedPercent` — the patrol block's `+0x34`, bound by that name at
  `0x10016598`. With no pasture it walks nowhere (`0x1002cbbc`).
- **Each tick** (`0x1002ca60`) asks the fire control for mode 0, no target of
  its own. When the long timer has run out it asks for the pasture again,
  starts the long timer again, walks to a new point and starts the short timer.
  Otherwise, when the walker is idle and the short timer has run out, it walks
  to a new point; while the walker is busy it restarts the short timer, so an
  animal stands 5 to 15 s at each point it reaches.
- **Every distance it measures is across the ground**: the score's and the
  priority's go through `0x10020f70`, which takes x and y alone.
- **What it lets through.** A migrating animal is the one animal that engages
  at all (`0x10017a1e`, [above](#between-orders)), and the task decides
  what:
  - **The score** (slot 13, `0x1002c910`): a hostile contact within the inner
    radius of the pasture's centre scores 1 / (*d* + 10), *d* its distance
    from the centre (`0x10059144`); anything else scores 0. The engagement
    takes only a contact scoring above 0 (`0x10017f75`).
  - **The priority** (slot 12, `0x1002c640`), by reason
    (`0x1002c8f8`): for an engagement, reasons 0, 2 and 5, it is 1 when the
    animal itself is strictly inside the outer radius of the centre and the
    contact within it (`0x1002c706`–`0x1002c722`), and 0 otherwise. For
    **retaliation**, reason 1, it is always
    1. Reasons 3 and 4 get the default. The task also hands the attack it lets
    through a time and a circle about the pasture's centre, which `0x100179c0`
    merges into the new task ([A migrating animal's attack](#a-migrating-animals-attack)
    gives them).
- **So**: a grazing animal fires at nothing. It attacks a hostile unit that
  comes within the inner radius of its clan's current pasture while it is
  itself inside the outer radius (*derived*), and anything that hurts it
  (*read*, [above](#a-hit-pulls-a-unit-in)). The attack is then the
  animal's version of [the attack](tasks.md#the-attack-tick-by-tick).

**With no pasture** (*read*) the task walks nowhere, nothing scores
(`0x1002c91a`), and its priority is the base's for every reason
(`0x1002c653` → `0x1002c8df` → `0x100018a0`): a hit is answered as a stopped unit
answers it, 1,000 about where it stands, and an engagement is scored by nothing.
An animal whose firer stands exactly on the outer circle is answered the same
way, the one case the table below leaves to the base.

*Measured:* only nature clans carry zones — 12 of the 15, each with animals
of its own. One more places animals with no zone at all, where slot 47 has no
pasture to give, so its animals graze on the spot. Mission 02's two
pastures are in [34-progression](../../34-progression/evidence/missions.md#mission-02-the-constructor-end-to-end).

### A migrating animal's attack

A migrating animal's attack, about its pasture's centre:

| the animal | the firer | time | circle |
|---|---|---:|---|
| beyond the outer radius | anywhere | 10 s | none |
| within the outer radius | beyond it | 20 s | outer + 20 |
| within the outer radius | between the inner and the outer | 25 s | outer + 80 |
| within the outer radius | within the inner | 35 s | outer + 100 |

For an engagement (reasons 0, 2, 5) a migrating animal answers 1 only when it and
the contact are both within the outer radius: 20 s and outer + 80 for a contact
within the inner radius, 10 s and outer + 20 otherwise.

**An animal's attack** is the ordinary one with the animal's timers (5 + 5 s and
4 + 4 s), going straight at the target on 30% of its picks. It fires on the target
(mode 1) from within 200 and on the nearest hostile contact (mode 2) beyond, as any other
unit's does, by the way to the target at its last pick (`0x10027897`, `0x100272c9`), the
target's place taken from the system map, not the radar. The fire control does
nothing for an animal whose walker is idle (`0x10024069`): it gives no order, and takes back
neither the target nor the order its gun has
([29-weapons](../../29-weapons/evidence/ai-fire.md#an-animals-body)).

*Measured*, Mission 02's pastures: the western's outer radius 50, the eastern's 40,
both inner 20. A hero firing from off a pasture draws a 20 s attack held within 70 m
(west) or 60 m (east) of its centre.

## The fire control

Status: *read*.

The object at `MBehaviour+0x35c` is the unit's **fire control** (constructor
`Behavior.dll:0x10023e80`, takt `0x10023ff0`). Its mode, `+0x28`, picks the
target the guns are pointed at (`0x100240a6`):

| mode | target |
|---:|---|
| 0 | none |
| 1 | the one it was given, by logic id (`+0x2c`) |
| 2 | the hostile contact nearest the unit, within 500 (`0x100254b0`) |
| 3, 4 | the two weighted pickers of [25-sensors](../../25-sensors/) |

It picks on a timer of its own, every 1.98 to 2.94 s (`0x10024092`, *read* 2026-12-28), and goes on with the
target it has in between, whatever mode or id is asked for meanwhile
([29-weapons](../../29-weapons/evidence/rounds.md#when-a-turret-lets-its-target-go)). It starts in mode 2. **A task asks for a mode when it starts**, and some again
in their takt, through `0x10023f30` with {mode, logic id, 0.5}. The request is
kept unless `+0x5c` or `+0x60` is set. It also gives every gun its wait
again, over the difficulty block's `Fire_FreqFactor` (`0x1001b650`), the
default 1 on every unit
([26-damage](../../26-damage/evidence/life.md#the-difficulty-block-every-behaviour-holds)),
and that ends a wait which is running
([29-weapons](../../29-weapons/evidence/ai-fire.md#the-wait-between-shots)).

| mode | asked by |
|---:|---|
| 1 | attack (start, takt and manoeuvre) |
| 2 | stop, go, patrol, search, transport, random go, stay ground, follow, leave |
| 0 | shutdown, migrate |

**The 0.5 is the field's own value, and nothing reads it** (*read*). The
request copies its three words into `+0x28`, `+0x2c` and `+0x30`
(`0x10023f45`–`0x10023f55`), and the constructor has already put 2, −1 and
`0x3f000000` there (`0x10023ec2`–`0x10023ecc`). All **20** call sites of
`0x10023f30` in `Behavior.dll` push 0.5 as the third word, so every request
rewrites `+0x30` with what it already holds. Over the fire control's own code
(`0x10023e80`–`0x10025c60`) a sweep of every memory operand finds two readers
of `+0x28` (`0x100240a6`, `0x10025430`) and two of `+0x2c` (`0x100240b5`,
`0x1002543f`) — the mode and the id the takt picks by — and **none of
`+0x30`**; and no instruction in the module touches `MBehaviour+0x38c`, the
same field reached through the behaviour's base. That is the control for the
negative: the same sweep, over the same object, does find the neighbours.

**Neither lock can ever be set** (*read*). `+0x5c` has one writer,
`Behavior.dll:0x10023fd0`, which sets it to 1 and puts an id at `+0x64` — and
**nothing calls it**. There is no direct call anywhere in `Behavior.dll`, and
no vtable slot either: the constructor installs `0x1005956c` at the object's
`+0` (`0x10023f1b`), a 20-slot table the fire control inherits whole and
overrides nothing in. The only place the value `0x10023fd0` occurs as four
bytes in any section of any shipped module is `World3D.dll:0x1000c167`, which
is `push offset "CICLS_SIMPLE"` — the modules share an image base, so a string
address collides with a code one. `+0x60` is
set to 1 and cleared to 0 only inside `0x10025a00` (`0x10025b8b`,
`0x10025bda`), and `0x10025a00`'s one caller is the takt at `0x1002422a`,
which reaches it **only when `+0x5c` or `+0x60` is already set**
(`0x10023f36`'s mirror at `0x10024216`). `0x10025c40`, a two-line predicate
that answers whether either is set, has no caller either. So the guarded
branch at `0x10023f38`/`0x10023f3f` never takes: **0 of the 20 requests are
ever refused**, and a task always gets the fire mode it asks for. The control
is the same call scan over the same class, which finds the constructor's
caller (`0x10003723`), the takt's (`0x100050fc`), the request's twenty and
`0x10025a00`'s one. The twenty cover every task in the table above, so there is
no order in any shipped mission whose fire-control request could be turned
away, and no count to take over the 458 assemblies: the number is 0.

So **the search task's start asks for mode 2** like every task that moves.
The fire control, run from the behaviour's takt with the unit's position
(`0x100050fc`), then aims at the nearest hostile contact within 500 whatever the
task's interrupt priority says. Standby asks for mode 2 as well, and a shut-down
unit or a migrating animal asks for none. The takt does nothing while the
behaviour's variable `0x208` is set. It sends the guns their fight state in the
same function (`0x10024f99`), once a gun's score clears the bar
([29-weapons](../../29-weapons/evidence/ai-fire.md#how-the-ai-fires)).

## Mission 03's last battle

Status: *measured*, *read*, *derived* and *seen*.

*The Field Base* ends with a fight the scripts stage: three enemy flyers are sent
at the base once the player has built four warbots, and the fifth and last objective
completes when the enemy clan has no robots. The objectives screen numbers them from 1
and the scripts from 0, so the screen's 4 is the script's 3. The scripts' tests and messages are
[34-progression](../../34-progression/)'s; what the units do is this page's.

### What the scripts give

Status: *measured*.

- **The enemy starts shut down.** `tut3_en`'s `Init` gives logic ids 3, 4 and
  5 `ORDER_ROBOT_SHUTDOWN` (19), replacing. They are `Enm`'s three units on the
  plateau, `tut3_f1`–`f3` at about (1870, 1880), on ground 245 m up. A shut-down unit
  neither moves, aims, fires nor answers fire
  ([Which objects run a behaviour](orders.md#which-objects-run-a-behaviour)).
- **The neutral clan does nothing.** `tut3_nt` only reads its base, and `Ntrl`
  is clan type 3, so its Small Bunker and Small Generator run no radar, takt or
  fire control until they are captured.
- **The player's script sends the enemy.** On the run that completes the fourth
  objective, *"4. Build four warbots"* (`fn30(OBJECTIVE_COMPLETE, d3)`, node 114),
  `tut3_pl2` gives `ORDER_ROBOT_PATROL` (4), `INSERT_ORDER_REPLACE`,
  `TARGET_BY_PLACE`, parameter `d0` = 0:

  | id | unit | place | from its start | ground under the place |
  |---:|---|---|---:|---:|
  | 3 | `tut3_f1` | (1124, 783) | 1,326 m | 84.1 m |
  | 4 | `tut3_f2` | (606, 993) | 1,549 m | 90.6 m |
  | 5 | `tut3_f3` | (1124, 783) | 1,331 m | 84.1 m |

  (1124, 783) lies 140 m from the Small Bunker; (606, 993) lies 74 m from the
  Small Generator and 679 m from the bunker. Function 15 finds a unit of any
  clan by logic id: the clan areal map's slot 7 (`ArealMap.dll:0x10001a40`)
  hands the id to the system map's (`0x10021020`) with no clan test.
- The four floats are `varset.var`'s 0.5 each, and no task reads them
  ([What a script's four floats do](tasks.md#what-a-scripts-four-floats-do)).

### The two sides

Status: *measured*.

The enemy, all **S-2f** flying chassis (`R_L_02`, 160 km/h, 190 HP body, a
270 HP hung turret), each with a 300 m sensor module:

| id | unit | guns | per second |
|---:|---|---|---:|
| 3 | `tut3_f1` | Small Autocannon S75Can, 350 m, 400 rounds | 600 |
| 4 | `tut3_f2` | Small Red Laser SRLs, 1,000 m | 336 |
| 5 | `tut3_f3` | two Small Flame Throwers SFT, 140 m, 60 rounds each | 420 |

The player's side:

- **The Small Bunker** (`sbunk01.dat`, Type `0x80010000`), neutral until
  captured: a turret `e_bnt_lt_01` carrying two Huge Flame Throwers HFTB
  (250 m, 790 a round, 0.5 a second) and `e_gun_fs_12`, which despite its name
  is a sensor module of range 500 (`o_bnt_rdr_l_01.ctl`, class 8), with a shield
  generator and a repair unit on the building.
- **The prebuilt designs** ([34-progression](../../34-progression/)):
  `tut3_p1`, an S-12w walker with two S75Can (1,200 a second, 350 m), and
  `tut3_p2`, an S-31 on wheels with two guided Small Missile Lr SML4S (544 a
  second, 350 m); both carry 300 m sensors.
- The builder `tut3_b` and the transport `tut3_t` carry no gun.

### What follows

Status: *derived*.

1. **The patrols.** Each flyer draws a loop of 15–19 points within 60 m of its
   place on x and y and flies to the first at 0.8 of its speed. That is its
   live top speed, 17.84, 20.03 and 18.62 m/s for `f1`, `f2` and `f3` once
   engine and load are counted
   ([24-motion](../../24-motion/evidence/speed.md#what-shipped-units-get)),
   so 14.27, 16.02 and 14.90 m/s. **It flies 15 m over the ground**: every walk
   the patrol asks for builds its place with the word that has the walker raise
   each point ([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)),
   the loop's own `SetTarget` (`0x1002dd74`) included. Over Tut_3 that way is
   longer than the straight line — 1,407 m for `f1`, 1,419 for `f3`, 1,716 for
   `f2`, 6.2 to 10.8% more, on 20 m cuts over the landscape (*measured*) — so the
   flight takes about 99, 95 and 107 s. Every 20–30 s it draws a new loop about
   the same place, and it never stops patrolling.
2. **On the way it only shoots.** Its fire control, mode 2 from the patrol's
   start, aims at the nearest hostile unit its radar lists within 500 — within
   its 300 m sensor. It takes up no engagement: nothing scores unless it is
   inside 60 m of its place.
3. **Hit on the way, it barely turns.** Retaliation (and a call for help from a
   wingman within 400) inserts an attack with the patrol's circle, radius 120
   about the place — and a script's place stands at z 0, the limit testing in
   three dimensions. Anywhere on its way in the flyer is hundreds of metres
   outside that sphere, so the attack is dropped on its first stack takt and the
   patrol starts over with a fresh loop.
4. **At its place the limit holds, mostly** (*measured*). Flying 15 m over ground
   84.1 m and 90.6 m high, the flyer stands 99 m and 106 m above z 0 at the two
   places, inside the sphere out to about 68 m and 57 m across the ground. Of a
   1 m grid over the square its loop is drawn from, 13,464 of 14,641 points
   (92.0%) lie inside the limit about (1124, 783), where the ground falls away,
   the farthest 73.6 m out; about (606, 993), 7,601 (51.9%), and 3,059 (20.9%)
   lie over the Small Generator, whose faces put a point 115 m over their top
   (the ground routine's first query; its inner ring gives the same 3,059). So
   there it circles its loop and takes up an attack on a hostile unit inside 60 m
   of the place, and keeps it while it stays inside the sphere: over most of the
   bunker-side square, over half the generator-side one. The attack's own moves,
   50–100 short of the target and up to 80 to the side, are flown 15 m over the
   ground as well ([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)),
   and one that carries it out is dropped.
5. **The defence.** A player warbot with no order engages any hostile unit
   within 500 (its radar permitting) and may chase it 1000 from where it stood;
   on Standby it only shoots; guarding, the patrol's rules apply about its own
   ground. A captured bunker aims at the nearest hostile unit within its 500 m
   sensor and fires the HFTB inside 250 m: (1124, 783) is in reach, (606, 993)
   is not.
6. **The end.** Objective 5 completes on the Mission handler run after clan 1's
   robot count reaches 0 ([34-progression](../../34-progression/)).

### Seen in a recording

In the 960 × 720 recording of *The Field Base*:

- **The new warbots patrol.** SSW-4 reads *"[escaping]"* on the Battle units
  page from 264 s to 295 s and *"[patrolling]"* by 296 s, while the player
  points at the satellite map and the Small Generator's mark (292 s); SSW-5 to
  SSW-8 go the same way, and all five read *"[patrolling]"* by 360 s. No code
  read gives a new bot a patrol (the factory gives only the escape,
  `0x1002aa6e`), so these are the player's Guard orders, given on the map
  (*derived*; ordering from command mode is
  [40-command-mode](../../40-command-mode/)'s).
- **The patrol comes in at the read speed** (*measured* off the satellite map).
  The map on the command panel is north up; fitted by least squares to five
  building icons (the generator, the mine, the warehouse, the bunker and the
  factory, residuals within 4.5 px), it draws 0.193 px a metre across and 0.199
  down, about 5 m a pixel. From 396 s it shows two groups of red flyer crosses:
  - **a pair**, 8–10 px apart, on the line from the plateau to (1124, 783) to
    within 19 m: 760 m along it at 396 s and 1,065 m at 420 s, 12.7 m/s across
    the ground, against 13.1 and 13.8 m/s for `f1` and `f3` at 0.8 of their live
    top speed along the ground + 15;
  - **one** on the line to (606, 993) to within 19 m: 931 m along at 404 s and
    1,158 m at 420 s, 14.2 m/s, against 14.4 m/s for `f2`.

  Both trail the prediction from the orders at 334 s by 58 to 81 m, 4 to 6 s of
  flight, which the start from a standstill would take up (*guess*). **At 418 s, when the fight starts, the pair is some 275 m short of its
  place** and about 195 m from the bunker, inside the HFTB's 250 m, and the
  single flyer about 355 m from the generator. So the patrol took 84 s to the
  fight because its flyers fly at 0.8 of their *live* top speed along the ground
  + 15 and met the base's defence well before their places; nothing is missing
  from the 85 s.
- **The fight.** At 420 s the cursor over the base's marks at the top of the
  map shows *"SFW-2 Warrior [patrolling]"* — an enemy flyer, reading its patrol.
  From 418 s to 426 s explosions and two burning flyers fill the lower left of
  the command camera's view over the bunker, which fits the place (1124, 783)
  140 m from it (*guess*). *"MISSION COMPLETE !"* is up at 429 s and the
  campaign menu at 432 s. Who fired cannot be told from the view.

### For an engine

- Run every unit's and building's behaviour, of every clan but a neutral one
  (clan type 3), which runs none; a building runs its radar, its building takt
  and its fire control, not a unit's takt.
- **Shutdown**: no movement, fire mode 0, ignore every interrupt.
- **Idle** (no order): fire mode 2; engage the best-scoring hostile unit within
  500; the attack's limit is 1000 about where the unit stood.
- **Patrol by place**: 15 + (0..4) points uniformly in the square of the radius
  (the parameter, or 60) about the place, inside the map less 100, a walker's on
  usable ground; walk them in turn at 0.8 × speed, advancing when the walker is
  idle, a flyer 15 m over the ground under each; draw a new loop every
  20 + U(0, 10) s. **By unit**: 3 + (0..4) points
  about the unit, own clan only, full speed, every 5 + U(0, 10) s. **By
  building**: its contour's vertices pushed out 30, full speed, every
  60 + U(0, 60) s.
- **A patrol's engagement**: score only contacts inside the radius of its centre
  (× 0.7 of the distance for a unit); limit the attack to radius + 60 about the
  place in three dimensions, with the place's z as given (0 from a script), or
  radius + 80 of a building, radius + 60 of a unit; drop an attack that leaves
  its limit and restart the task beneath it.
- **Fire control** (mode 2) runs whatever the task, units and buildings alike,
  on the radar's hostile units only.
- Mission 03: the three enemy flyers above, sent by `tut3_pl2`; the bunker's two
  HFTB and 500 m sensor once it is the player's.
