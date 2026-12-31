# Evidence: how the AI aims and fires

What [ai-fire.md](../ai-fire.md) rests on, under the same headings. An address with no module is
`Behavior.dll`'s, or, where a passage has just named another module, that one's;
[references.toml](../references.toml) has the module of each.

## How the AI fires

Status: *read*.

`Behavior.dll`'s **fight module** (`0x10023ff0`) runs from the behaviour takt
while `MBehaviour` flag `0x40` is set. It never picks one weapon. It aims
every turret and lets every gun fire when that gun's own score allows.

It first picks one target for the whole unit, and a part of that target to aim at
([below](#which-target-and-which-part-of-it)).

**One line for the whole unit.** Before any turret or gun is looked at, the
module works out once whether the unit has a clear line to that part
(`0x10024464`–`0x10024989`,
[below](#the-line-every-gun-waits-on)). Every gun waits on
that one answer.

**Each turret** in the module's table (`MBehaviour+0x64c`: 52 bytes a turret,
88 a gun) is aimed at it (`0x10024b1b`–`0x10024c51`):

- the unit's turret target is set (interface `0x204` slot 16) to the pair of
  the target's id and the part's node;
- the turret's lead speed is set to **its fastest gun's** round speed
  (property `0x54`, [below](#the-lead-is-the-turrets-fastest-gun));
- the turret is put in `CIS_POINTTRACE` (`0x400`).

**Each gun is scored.** Its record (`0x1001b4b0`) keeps its round's damage
(property 6), its round's speed *v* (property `0x54`), its magazine (property
`0x800`), and the round frame's flags and range. Then
come the rules under [When a gun opens fire](#when-a-gun-opens-fire), in this order: whether its round
is too heavy for the target, its distance score, its two aim factors, the bar, its timer and the unit's
line. A unit on a building may be let off the score ([Firing without aim](#firing-without-aim)), and an
animal has a rule of its own ([Animals](#animals)).

So a unit fires every gun whose score clears the bar, each on its own timer.

## Which target, and which part of it

Status: *read*.

**The target.** The module picks one target for the unit on a timer, every 1.98 to 2.94 s
([When a turret lets its target go](rounds.md#when-a-turret-lets-its-target-go)), by the
selector's mode (`0x100240ae`): none, the target it was given, or the nearest hostile contact. The
selector has two modes more, which weigh the contacts by their life and guns, and
[no unit is ever in either](../../25-sensors/evidence.md#the-two-weighted-pickers-which-no-unit-uses).
With the target it picks **a part of it**, the node it will aim at
([below](#the-part-the-ai-aims-at)).

### The part the AI aims at

Status: *read*, and *measured*.

When the module has a target it picks **one node of it** (`0x10025830`, called
at `0x100241f7` with the target's `ILifeSystem`, interface `0x16`, and its
`IDeviceManager`, `0x204`), and that node goes with the target's id wherever
the id goes.

- **Running gear first.** It walks the life system's nodes from the last
  (`0x10025844`–`0x100258b5`). A node counts when slot 3 answers id 2 for it,
  which is when its `.ndp` row's flags carry any of **`0x70`**
  (`Control.dll:0x1000dc76`–`0x1000dc88`), and when id 1, its life over its
  maximum, is above 0. It weighs **(2 − life) × 7.5** (`0x1002588a`, the 7.5 at
  `0x10059978`). `0x20` and `0x40` are a machine's left and right running gear
  ([07-objects](../../07-objects/evidence/files.md#ndp-is-a-damage-table-one-record-per-node)).
- **Then the devices**, from the last (`0x100258bb`–`0x100259b4`). A device
  counts when its property `0x400`, its node's life over its maximum
  (`Control.dll:0x1002bc3c`), is above 0, and weighs **(2 − life) × its class's
  figure**, through a byte map over classes 1 to 21 (`0x100259e8`) into a jump
  table (`0x100259c8`):

  | class | figure |
  |---|---:|
  | 21, a deflector | 30 |
  | 1, a turret | 20 |
  | 2, a gun | 15 |
  | 5, an engine; 8, a radar | 14 |
  | 19, a power store | 10 |
  | 9, a fight shield | 7 |
  | 15, a repair system | 3 |
  | any other, and any class over 21 | 1 |

  The pick is that device's property `0x200`, **the node it sits on**
  (`0x1002599b`, [13-control](../../13-control/evidence.md#the-component-record)).
- **Only a greater weight takes the pick** (`0x1002589a`, `0x10025984`), and
  both walks run from the last entry to the first, so among equals **the last
  listed keeps it**. With nothing alive the routine answers 0, and where the
  target does not answer the three interfaces the module asks of it the node is
  −1 (`0x1002414c`), which the turret's own setter makes 0 (below).

So **an AI unit shoots at a part, and a damaged part outweighs a whole one of
its class by up to twice** (*derived*): a whole deflector at 30 is aimed at
before a whole turret at 20, a turret at 0.4 of its life (32) before the
deflector, and a gun below 0.67 (20) before a whole turret. Running gear, at
7.5 to 15, is aimed at only on a machine with no live device heavier than that
— every assembled unit carries an engine at 14.

**Where the node goes** (*read*). The pair of the target's id and the node is
what the module writes to the turret, on every aiming pass (`0x10024b1b`) and
again before each shot (`0x10024f8f`), through `IDeviceManager` slot 16.

- **The turret** keeps it at `+0x94` and `+0x98`, a node of −1 made 0
  (`Control.dll:0x100280d0`–`0x100280de`), and relinks its guns only when the
  pair changes (`0x100280e7`–`0x100280f9`) — a new node as much as a new target,
  so when the part aimed at is destroyed and the pick moves on, **every guided
  gun's lock starts again** (`0x10028126`, `0x1002a160`; *derived*). It traces
  **that node's own sphere's centre** (`0x10028c40`): interface `0x20` slot 3
  asked with the pair and the request at `0x10048110`, whose fourth word is 1
  (`0x100291b5`). And it traces nothing once that node's life is 0
  (`0x100286ca`–`0x1002871e`).
- **Each gun** takes the pair in the relink (`0x10028183`–`0x10028195`), and its
  gate measures to the same point (`0x1002a8c0`, the request at `0x10048348`,
  fourth word 1 at `0x1002ae35`).
- **Each round** is handed the gun's pair as it leaves (`0x1002a514`), which
  the round's device manager writes straight into its seeker
  (`0x1002cb16`–`0x1002cb2b`), and the seeker steers at the same point
  (`0x100247c0`, the request at `0x10047a68`, fourth word 1 at `0x10025185`).
  A seeker whose node's life is 0 takes node 0 in its place, and with node 0's
  gone it steers at nothing (`0x10024836`–`0x10024860`).

**What that sphere is.** Interface `0x20` slot 3 looks at its request's fourth
word first (`AniMesh.dll:0x1000f3c5`): where it is 1 the answer is **one node's
own sphere** — the sphere of the node's level-0 slot in its current variant
(`0x100124d0`), the slot record's `+0x20` centre and `+0x2c` radius, through the
node's matrix, or the node's origin with a radius of 0 where the node has no
such slot (`0x1000f40e`). The three requests above are each written by a
static initialiser in `Control.dll`'s table (`0x1003ea2c`, `0x1003ea84`,
`0x1003e924`) as a mask, 0, 0 and 1. Only a request equal to the module's
default with no node gets the object's node sphere
([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)).

**The player's target names node 0.** `iron3d.dll` hands the
turret the target's id with a part of **0** (`0x10091b0e`), not with none, and
the turret's setter makes even −1 a 0. The branch of the gate and of the
turret's trace that asks the default request, and so gets the node sphere, is
taken only for a pair whose node is −1 or −2 (`0x1002a936`–`0x1002a943`,
`0x10028cb6`–`0x10028cc3`), and −2 is what an unguided gun on a `0x200` turret
is given with no target at all (`0x10028177`). So with a target a gate always
measures to **one node's own sphere**, node 0's for the player — the chassis's
root, or a building's first node — and a seeker has no other branch at all.
The three requests are zeros in the file: they lie in the module's
uninitialised data and are written as it loads. **openparkan follows this**:
an AI unit's turret traces the part, its gate measures to it and its round
steers at it, and the player's gate and rounds take node 0's own sphere. On
C02 M02's tower `23tower` that is the chassis `r_b_06`'s root, a sphere of
3.21 about the tower's origin and 3.89 m under its node sphere's centre
(*measured*), and the HQ's winged missiles still lock on it from 380 m and
bring it down.

*Measured* over the 458 assemblies, each whole, by the class of the device
that takes the pick (`weapons.ai_part`, `openparkan verify`): **a deflector on
435** — 372 of the 382 units and 63 of the 76 buildings. The rest are the
eight animals, whose one class-1 component on their root takes it (`bird`,
`crab`, `m_crab`, `l_arah`, `s_arah`, `tent`, `tushka`, `worm`); the two
practice targets, by their engine; eleven buildings by their power store (the
four bridges, the four ruins, `gen_l_n1`, `gener01` and `mtp_s_n1`); and
`mas_l_n1` and `tel_l_n1`, which carry no device and are aimed at by node 0. On
a warbot the deflector's node is its turret's own deflector housing — `TMdef`
on the Medium Battle Turret, a sphere of radius 0.91 — and on a bunker a part
of its own on the roof.

*Measured* on C03 M02's Small Bunker, `sbunk02`: its devices in order are a
power store, a fight shield, a repair system, a door, two class-13 and a class
26 and 25 of the building, then the turret (20), its camera, two guns (15), the
radar (14) and **the deflector `u_bun_def_l_01`, class 21, on its node 1**. So
a raider aims at the deflector on the roof, whose sphere of radius 1.55 stands
**14.5 m over the bunker's origin**, and after it at the turret beside it.

### A turret follows the target its unit has lost

Status: *read*, *measured* and *seen*.

A pass with no target leaves the turret as it is
([An animal's body](#an-animals-body)), so it goes on tracing the last one, led, wherever
that has gone. **It follows the object itself, and not the place it was last in reach** (*read* 2026-12-28): the pair is an
id and a node, the trace asks that object for its node's place and its velocity at every takt
(`Control.dll:0x10028640`), and nothing in the turret, the fire control or the radar module keeps a place
([When a turret lets its target go](rounds.md#when-a-turret-lets-its-target-go)).

*Measured*, the game's own code in an emulator: the fight module's takt and the turret's, joined, with a target that
moves all the while and a unit that does too.

| | passes that hand it over | the traced point off the target's led place |
|---|---:|---:|
| the target on the radar's list, 200 takts: the control | 100 | under 0.1 mm |
| off the list, 400 takts, up to 371 m from its last place on it | 0 | under 0.1 mm |

The pair is the same to the end. In the same rig the target of another clan is traced; dead, or with the held
part destroyed, it is not, the pair kept; gone from the world it is not, the pair (0, −2).

On a recording three other rules would look different: a turret that swings back ahead, one that keeps
its angle to the hull, and one that stays on the place it last saw. The target panel draws a unit from
its own side at a known camera, so the turret's bearing can be read by fitting its mesh to the picture,
with the hull set by the ground and by the unit's way over the satellite map.

**A wingman's MTW-1, Part 4.5** (C9kZR__WpIQ, 8:11.5 to 9:01.5). It is *[searching]*, and walks from
(1461, 1340) to (728, 1521) on C02 M04. Its last contact came inside its radar's 350 m at about 7:42 to
7:46 and is **906 to 1,117 m off** all this while. Over 26 readings, one every 2 s:

| the turret bears on | median off | rms |
|---|---:|---:|
| **that target, led by its velocity less the MTW-1's own** | **−2°** | **6°** |
| that target, led by its velocity alone | −11° | 13° |
| where that target stands | −8° | 12° |
| where it was last in reach | +6° | 9° |
| a fixed angle to the hull | +22° | 35° |
| ahead | −122° | 124° |

- **It is no fresh target.** A search asks for the nearest contact within 500
  ([31-packages](../../31-packages/evidence/reactions.md#the-fire-control)), and nothing hostile the map shows is that
  near on that line. Nor is it an attacker nearing with its guns on another: that asks for the same
  nearest contact.
- **What it rules out** is a turret put back ahead or held to the hull. Between the live target led and
  the place it was last in reach stand 6° and 9° of rms, over readings that follow on one another: that favours
  the read, and would not prove it alone. So with the lead, whose round is slow enough to weigh it, 100 m/s:
  the unit's own velocity taken off fits twice as close as the target's alone.

**A second wingman, an MWW-2, Part 4** (Qqs8_i9IeUU, 30:13 to 30:49), whose laser leads by nothing. Two
enemies were last seen near (1720, 858). It walks from 441 to 849 m off that place, on a radar of 350 m,
while its hull turns through about 145°. On 18 of 19 readings its turret bears within 7° of the place, 0° in the
median, and 105° to 180° off its hull's ahead. The 19th, the last, is 35° off on a poor fit. Where the
enemies really stood is not on the map, so this one tells a kept target from a turret put back ahead
or held to the hull, and not from a last seen place.

**The controls.** The same reading on the MTW-1 before it had fought (Part 4.5, 1:12 to 1:32) gives
0°, +3°, −2° and +5° off ahead. And a target that dies is let go: the MWW-2's, an MSW-13, is
destroyed at 27:58 of Part 4, and from 28:04 to 28:46 its turret looks ahead, until a new contact.

**No better case was found** (2026-12-28). It wants a unit on the target panel, its turret readable, and 25° or
more between where its lost enemy is and where it was last in reach, for several seconds. Two searches, over Parts 1,
2, 3, 4.5, 5, 7, 8, 9 and 10 whole and Part 4 from 27:00:

- **The satellite map's dots**, linked into tracks, for a wingman whose last enemy has moved so, with a reach of 250, 350
  and 500 m and the map's scale taken as the same on every land, which is true within about a fifth. The seven older
  recordings were searched too. Only Part 9 has it for long. Part 2 has 4 s of it at 22:09, 25° to 33° with a reach of
  250 m, and Part 4.5 some seconds at 2:47 and 7:22, at 25° to 28° or by one event, with no such wingman on the panel.
- **The panel's own enemies**, every 1.5 to 3 s, for one that has lost the hero, whose place is always known, and in
  Outflanking Maneuver as well. None is seen past its radar's reach with a turret to read while he moves round it.

What came nearest:

- **Part 9** (jCwaTHDE8RM) has the geometry and not the picture. Three of the player's units stand by his bunker from
  12:30 to 16:20, 370 to 550 m from an enemy last in reach at 12:17 to 12:29, 27° to 67° between its two places. He is
  in the command view all the while, and it shows none of the three.
- **Part 4's MTW-1**, 31:57 to 33:53 and 39:02 to 39:59, does not fit at 960 × 720, and where its lost enemies went is not
  on the map. **Part 4.5's MWW-2**, 5:09 to 5:43 and 6:05 to 6:11, fits and looks ahead within 8°, as one that holds nothing should.
- **Part 4's MWW-18** goes from 281 to 362 m off between 30:06 and 30:10 with its turret full on the hero and its hull not,
  but he hardly moves meanwhile, so the two places lie on one line.

openparkan holds the target and lets it go as the game does. It does not lead at all
yet ([engine/STAND-INS.md](../../../engine/STAND-INS.md#read-since-the-stand-in-was-written), M8).

## The line of fire

### The line every gun waits on

Status: *read*, and *measured*.

`0x10025c60` is not a line query: it
is a test of two moving spheres, and it is the last of three steps. The whole
of it runs once a pass, for the unit, before the turrets and guns are walked
(`0x10024464`–`0x10024989`), and leaves one flag every gun reads
(`0x10024f69`). With no target the flag is 0 (`0x100249b5`).

**1. The two ends** (`0x1002447a`–`0x1002468b`).

- **From the firing unit's first turret**, not from a muzzle. `0x1001cd00`
  takes turret record 0 of the module's table, and `0x10016100` asks the unit's
  `IItemManager` slot 12 for that component's nodes — the one node its record's
  `+4` names (`Control.dll:0x1002ed90`) — and interface `0x20` slot 3 for that
  node's own sphere, with the request `{0xfff, 0, 0, 1}` at `0x10066be8`
  (written by the initialisers `0x10016210` and `0x10016220`). A unit with no
  turret keeps its own origin and a radius of 0.
- **To the part aimed at.** `0x10016050` asks the target the same slot for the
  node the picker chose, −1 taken as 0.
- **Started and stopped short.** The first radius is multiplied by **0.7**
  (`0x10024512`, `0x10059968`). When that and the second radius together are
  **less** than the distance between the centres (`0x1002454c`–`0x1002455b`), the
  start moves that far toward the target and the end moves **the whole of the
  target sphere's radius** back toward the start (`0x10024561`–`0x1002468b`).
  Otherwise the line runs centre to centre. So the line stops on the surface of
  the part's sphere and never enters the mesh it is aimed at.

**2. The world's line** (`0x1002468d`–`0x10024788`).

- **The query is `IWorld` slot 12** (`Terrain.dll:0x10025540`, vtable
  `0x1009a630`), not the sight ray's slot 7. It walks the same tree from the
  same root, by the same class table and the same interface `0x18` slot 6, and
  takes **a list of object ids to leave out**: an object whose own id (slot 9)
  is in the list is skipped, its children still walked
  (`0x10025690`–`0x100256cf`). The module hands it two, **its own unit's and the
  target's** (`0x100246c3`–`0x10024710`). So striking the target does not have
  to count as clear: the target is not asked.
- **The record is `[0x40a, 0, 0, 0, 0, 8, 0, 0]`** (`Behavior.dll:0x10024466`–`0x100244bc`,
  the four-word builder `0x10026110`). Classes **1, 3 and 10** — the landscape,
  buildings and `STAT` scenery — and **no unit**: class 4 is not in the mask,
  nor a round's 9. The one excluded flag, 8, is a mesh's portal batches and the
  landscape's flags-word `0x20`, on 0 of 275882 faces
  ([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)).
  **No face class is excluded**, so unlike a round's query it stops on a
  lake's sheet and on the leaves a round flies through.
- **Anything met blocks the line, with one exception** (`Behavior.dll:0x1002478e`–`0x100247f5`).
  The module asks `CWorld::GetWorldFace` (slot 6) with `0x10` for the face
  struck and reads the flags word of its record, the first word of the struck
  object's interface `0x18` slot 5 answer. Where that carries **`0x20`** and
  the line — the shortened one — is **under 20 m** (`0x1005960c`), the line is
  clear, and the third step is skipped. For a mesh the word is the triangle's
  own first word (`AniMesh.dll:0x10013773`), so `0x20` is one of the two flags
  a round passes through, set on trees and the mines
  ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)). For the
  landscape it is compacted from the face's mask (`Terrain.dll:0x100202e4`–
  `0x10020371`), `0x20` being that mask's `0x80`; that the mask is the file's
  face dword there is *inferred* from the same bits elsewhere, and if so no
  shipped face carries it: 0 of 275882 have `0x80` in the flags word, against
  6102 with `0x2000` (*measured*).

**3. The unit's own side** (`Behavior.dll:0x100247fa`–`0x1002497b`), only where the world's
line met nothing.

- The module takes the world queue's list of **class 4, every unit**
  (`World3D.dll!GetQueue`, slot 13, `0x10007a00`: a count and up to 3000
  pointers a class) and passes over its own unit and any whose behaviour's
  slot 17, **its owner**, is not its own unit's
  ([15-behaviour](../../15-behaviour/)). A building is in no such list, and a
  unit of an allied clan is not of the same owner.
- For each of the rest it asks the agent's sphere in the world (interface
  `0x18` slot 9 with 2) and runs `Behavior.dll:0x10025c60`: the line as a sphere of radius
  **0.5** moving from its start to its end, against that sphere standing still.
  The line is blocked when the two overlap at the start, or first touch within
  the line's length — the same swept-sphere test as the collision pass's
  (`Control.dll:0x1001e9f0`), with 0.001 for the least squared length it will
  sweep.

**What does not enter it** (*read*). No gun and no round is asked anything: the
flag is set before the gun loop, and the loop reads it for a guided round, a
lobbed one and a beam alike. A round frame's flags (`.ctl` `+116`) change the
distance score and nothing else here. The target's class is not asked either;
the heavy-round rule is the only place the module looks at it. And an enemy
unit standing in the way, other than the target, does not block the line at
all.

*Measured* on C03 M02, along the raider's way to the player's Small Bunker in
openparkan's own run of the raid, sampled each half second, the landscape
alone, from the raider's launcher's muzzle to two points of the bunker and
along the line as read:

| the raider stands | the bunker's origin, z 11.9 | its node sphere's centre, z 21.4 | the read: turret sphere to the deflector's, z 26.4 |
|---:|---|---|---|
| 700 m | ground 125 m ahead | ground 127 m ahead | ground 125 m ahead |
| 600 m | 83 m ahead | 87 m ahead | 85 m ahead |
| 498 m | 24 m ahead | 25 m ahead | 22 m ahead |
| 429 m | 23 m ahead | 27 m ahead | 23 m ahead |
| **423 m** | 48 m ahead | 62 m ahead | **clear** |
| 399 m | 33 m ahead | 43 m ahead | clear |
| **390 m** | 29 m ahead | **clear** | clear |
| 349 m | 161 m ahead | clear | clear |
| 298 m | 106 m ahead | clear | clear |
| 204 m | 66 m ahead | clear | clear |
| 113 m | 62 m ahead | clear | clear |
| **106 m** | **clear** | clear | clear |

The middle of the box over the bunker's nodes' spheres
lies at the origin's height and clears with it, at 106 m. The bunker's
origin is under the lip of the plateau it is sunk into, and a line to it
grazes the ground all the way in; the deflector stands on the roof, and the
line to it clears as the raider tops a rise 423 m off and stays clear from
there. **That accounts for the recording's launch from afar.**

### The raid on the Small Bunker, as recorded

Status: *seen*, and *measured*.

**What the recording has of the raid** (*seen*, "Let's Play - Parkan: Iron Strategy,
Part 6", -yNnsqudMzw, 13:40–13:54). The player is in the Small Bunker's manual
control, so the target panel's range is the raider's distance from the bunker, and its
sight is on the raider from 823 s on:

| time, s | 820 | 821 | 822 | 823 | 824 | 825 | 826 | 829 | 830 | 831 | 832 | 833 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| m | 457 | 445 | 434 | 423 | 412 | 398 | 384 | 345 | 334 | 320 | 306 | 292 |

- **The raider closes at 11 to 14 m/s**, 12.7 over the 13 s.
- **A pair leaves at 824.5 s**, with the raider about **405 m** off: at 10 frames a second, one
  orange light beside the raider's marker at 824.5 s and two from 824.6 s, drawing away from it
  as it walks, a yellow frame on them from 826.25 s, and by 829 s one ball with a grey trail.
- **It strikes at 834.2 s**, the raider about **290 m** off, and the mission fails. So 405 m
  took 9.7 s, 42 m/s on average: nothing like the 57 m/s the raider's own speed would add to a
  launch at 45. The read's launch is neither: the missile leaves at the raider's velocity and
  thrusts at 10 m/s² to 45, which takes 10.2 s over the 405 m
  ([The round's start](firing.md#the-rounds-start)).
- **Nothing meets the rise.** A winged SSM's strike whites out the frame. The three flashes on
  the raider's marker in those 11 s (825.3, 832.3 and 833.0 s) follow the bunker's own guns'
  blue flares and carry its marker with them, so they are the player's hits; none stands between the raider
  and the view, and nothing else flashes.
- **Before 823 s** the sight is elsewhere and the panel on an animal, so a launch from behind
  the rise is not excluded by this alone; the line does exclude it, which clears 423 m off.
- **The raider swings as it tops the rise, and has come round by the launch** (*seen*
  2026-12-18, 10 frames a second from 822.5 to 825.6 s). The target panel draws the raider as
  the bunker sees it: its turret, which aims at the bunker, faces the panel in every frame, its
  two gun pods level either side. Its hull does not. To 823.9 s it stands 40° to 60° across the
  turret, three wheels of one side in view; between 823.9 and 824.3 s it swings round under it;
  and from 824.3 s to 825.6 s it is nearly head-on, two front wheels either side of the turret.
  Measured on the 4K frames at 824.3, 824.5 and 824.7 s, the middle of the two front wheels
  stands 16, 8 and −8 px off the turret's middle against a half-spread of about 90 px; on
  `R_M_03`, whose front wheels stand ±1.30 m across and 2.28 m ahead of the hull's origin, the
  turret on its middle, that is a hull 6°, 3° and 3° off its aim, under 10° allowing for the
  reading. The range readout agrees: 412 m at 824 s and 384 m at 826 s, 14 m/s, the most it
  closes at in the 13 s. **So the pair leaves at 824.5 s with the hull within about 10° of its
  aim**, 0.2 s after it came round, and openparkan's raider, 43° off as its first
  leaves on the install test's draw, swings at the
  same place and launches before it does (*measured* 2026-12-18,
  [below](#what-sets-the-raids-launch)).

This is one raid. A scan
of Part 6's and Part 6.5's key frames for the panel's red "Dangerous!" every 4 s finds no second
one, but it is a weak search: of this raid's 14 s it catches none (its one hit near, 812 s, is
before the panel holds the raider), and every other hit is a command screen or a red sky. So a
first pair lost to the rise is not *seen*, and not excluded in a game's other draws.

### What sets the raid's launch

Status: *measured*, and *read*.

What sets the launch (*measured*) is not the round's range: the launcher's gate has opened long
before, at its value 8 of 500 m, and its score is 1.1 anywhere, over the 0.85 once its lock is done
and its turret has its aim. What holds it is:

1. the **7 s lock**, from 498 m to about 437 m in openparkan's run, the moment the score first
   passes, which asks each launcher's timer: each sets a wait of 0.5 to 2 s;
2. the **line clearing at 425 to 423 m**, which it must by the time the wait runs out, else
   the wait is spent and another set (the timer is asked before the line,
   [The wait between shots](#the-wait-between-shots));
3. the **half second of the stroke**.

So the read puts the launch where those waits fall, and the stream decides it. Over 24 draws of
the behaviour's stream in openparkan, each launch of the first pair measured at C03 M02, **the
first leaves 410 to 432 m off**, and the recording's, at about 405, 5 m nearer than any of them. (Two later
counts on openparkan as it then was, 24 draws each: 404.5 to 438.8 m on 2026-12-20, which takes the recording's in, and 412 to
434 on 2026-12-24, which does not. So it lies at the near edge of what the read gives.) Where the pair
goes is another matter (*measured* 2026-12-18):

| of 24 | first leaves | the first pair | strikes |
|---:|---|---|---|
| 8 | 410 to 432 m | lands | 10.1 to 10.9 s after it leaves, the raider 270 to 289 m off on 7, and 391 m off on one |
| 16 | 415 to 423 m | one of it meets the rise | off the second pair, 19.8 to 20.8 s after the first leaves, the raider 160 to 293 m off |

On the one draw of 391 m the attack picks its point
again 4.5 s after the launch and the new way takes the raider back 9 m and holds it still two
seconds before it goes on. The recording's strike, with the raider about 290 m off, lies inside what the
draws give.

**It is not in free fire** ([Firing without aim](#firing-without-aim)): it stands on the ground.
*Measured* 2026-12-24 over the same 24 draws, with its attack fired freely, and by
its score as read:

| | first leaves | the first pair lands | the hull over 20° off as it leaves |
|---|---|---|---:|
| freely | 414 to 437 m off | on 12, the raider 271 to 310 m off | 19 of 24 |
| by its score | 412 to 434 m off | on 13, the raider 276 to 303 m off | 14 of 24 |

One draw of each lands nothing in 90 s. Both have the recording's 290 m inside and its 405 m
outside, so the raid tells them apart in neither way.

**Which way the first pair goes is the raider's path's, not its aim's** (*measured* 2026-12-18). The
raider's turret asks its channels for the bearing and the rise from its rest (`Control.dll:0x10026e20`,
[30-turrets](../../30-turrets/evidence.md#what-a-trace-does-with-the-point)). With it nudged onto its point
instead, 24 draws of the raider's stream — stepped on by 0 to 23 before the
raid — come out exactly the same, launch, loss and strike: the two put the
raider's sight on the same line, the read within 0.09° of its point on each of the mission's
eight turrets (its three animals' were nudged both times; they are traced as
any turret is, and only the two spiders' yaw points stand in one place,
[34-progression](../../34-progression/evidence/missions.md#the-medusas)).

**The first pair and the raider's swing** (*measured* 2026-12-05, on the install test's draw of that
day). A missile leaves at its shooter's
velocity, and openparkan's raider swings as it tops the rise. On the install test's draw it
is going 14.3 m/s, 43° off its aim, as the first leaves: 9.7 m/s across the missile's axis,
which no thrust takes off and the bleed only at 3 m/s a second. 2.5 s and 58 m on, the missile
is 13 m left of the line it was aimed along, which cleared the rise by fractions of a metre, and
meets the ground there; its 45 m blast ends the second a step later, 4 m off. The strike is then
the second pair's. The one raid watched lost none, and its flight was 0.5 s shorter than the
read's at the same range. **The game's raider swings too, and is round by the launch**
(*seen* 2026-12-18): 40° to 60° across its turret to 823.9 s, within about 10° of its aim from
824.3 s, and the pair leaves at 824.5 s
([above](#the-raid-on-the-small-bunker-as-recorded)), so the game's first pair leaves with
about a quarter of the speed across its axis that openparkan's does, or less.

**openparkan's raider swings where the game's does, and launches before it** (*measured* 2026-12-18, the raid played as the install test
plays it, the raider's hull, range and walk read every tenth of a second, over the install
test's draw of the walker's search and six more, `walk_seed` 1 to 6). The engine's raider walks
the leg into its path's corner at (286, 797) with its hull 43° off its aim, and at the corner
swings onto the next leg, toward (293, 858), in 0.3 to 0.4 s to 7° to 9° off, between about 418
and 413 m: the recording's swing, 40° to 60° to 3° to 6° in 0.4 s, comes between about 413 and
408 m (823.9 to 824.3 s on the range readout), within 5 m of it and the same in speed and size.
What differs is the first pair: on six of the seven draws it leaves at 417.8 to 419.3 m, just
as the swing begins, and on the seventh at 434.3 m on the leg before it, 43° off; the recording's
leaves at 405 m, 0.2 s after its swing.

**None of the read's waits needs to be longer in the game for that**: not the 7 s lock from the score
first passing, the launcher's timer of 0.5 to 2 s, nor the half second of the stroke (*measured*
2026-12-20, traced a tick at a time). The seven draws stepped the walker's search and not the behaviour's stream, so all seven drew the
same launcher waits. Traced, the chain is the read's. The lock starts as the raider comes inside
the round's 500 m, 499.6 m off, and runs its 7 s down while the hull walks 29° to 66° off its aim
on the legs before the corner; it runs out 437.6 m off, and only then does a launcher's score pass
(its own factor is 1 − the lock left × π × *d* ÷ *R* till then), so each launcher's timer is asked
there and drawn, 1,435 and 1,579 ms on that stream; the line has cleared by the time the first runs
out, 422.7 m off, and the pair leaves 0.3 s into the stroke, 418.3 m off. So the launch falls where
the timers do. Over 24 draws of the raider's stream, stepped 0 to 23 before the raid, the lock runs
out 433.0 to 444.0 m off and the first leaves **404.5 to 438.8 m** off: on 7 after the hull has come
round, 404.5 to 415.1 m off with it within 0.7° to 10.6° of its aim, and on draw 7 at 404.5 m and
10.1° off, the recording's launch; on 17 before, 412.7 to 438.8 m off and 14° to 45° off. Two
launchers' waits drawn at once favour an early first launch, and the recording's is late in the
read's span, not outside it. Where the game's lock started is not seen: the recording's panel has
no range before 823 s.

**The second pair** (*read*). The launcher's interval is 13,000 ms and its stroke 667 ms
(`e_gun_ml_18`), and the lock, put back as the stroke starts, runs out first, at 7 s: so the next
pair leaves 13.7 s after the first, 180 to 190 m on, about 240 m off. By then the attack's next
point, a random place inside the building's sphere every 8 to 16 s, may have the raider walking
away, which is why a strike off the second pair can read further off than its launch.

## Leading a moving target

### The lead is the turret's fastest gun

Status: *read*, and *measured*.

The fight module's table is two vectors deep. **A turret record is 52 bytes**
(`Behavior.dll:0x1002522c`) and a **gun record 88** (`0x1002520b`); the turret keeps the turret
component at `+4`, its own vector of gun records at `+8` (count `+0xc`, data `+0x14`)
and, at **`+0x1c`, the index of one of them**. The builder (`Behavior.dll:0x1001be10`) files each
class-1 component as a new turret record and each class-2 or class-30 component
after it into **the last turret's** list (`0x1001bf82`–`0x1001bfcf`), and sets
`+0x1c` to 0 (`0x1001bf6a`).

**`+0x1c` is the fastest gun.** The module's refresh (`Behavior.dll:0x1001c1a0`, called from the
unit takt at `0x10005037`, from `MBehaviour`'s variable and debug paths at
`Behavior.dll:0x1000a7c5` and `0x1000d0ab`, and as the walker is given a target, in `MWalker::SetTarget`
at `Behavior.dll:0x1003be2f` and in `AppendTarget` at `0x1003c2b1`) zeroes `+0x1c` and a running best (`0x1001c2a9`, `0x1001c2b0`) and
then, for each gun in turn, keeps the index whose record `+0x14` is **strictly
greater** (`0x1001c37d`–`0x1001c398`). That `+0x14` is property `0x54`, the round's top
speed, read when the record is filled (`Behavior.dll:0x1001b52b`, `0x1001b545`). The aiming pass
then reads gun `+0x1c`'s component (`0x10024b5c`–`0x10024b6a`), asks it for property
`0x54` and writes that to the turret's own (`0x10024ba2`).

- **Who gives the walker a target** (*read*). `SetTarget` (`Behavior.dll:0x1003bad0`) has 15 calls, and they are not the go's
  and the attack's alone: the patrol, the follow, the get on board, the transport and the shared walk helpers of the
  other tasks make them too, four are the walker's own as it drops a point or plans again, and one is `AppendTarget`'s. `AppendTarget`
  (`0x1003c0c0`) is reached by nothing: no call, no jump and no table holds its address, where the same search finds the 15.
- **Those are the only two writers.** `+0x1c` is written in exactly two places in
  `Behavior.dll`, the builder's 0 and the refresh's pick. A **third copy of the same
  loop is dead code**: `0x1001bb30` is a standalone picker over the same field that
  nothing calls — no `call` or `jmp` reaches it and its address appears nowhere in
  the file, in a vtable or otherwise.
- **So a turret leads for one gun and misleads for the rest** (*derived*). A turret
  in `CIS_POINTTRACE` aims at where a target moving at its velocity less the unit's own meets a
  round at the lead speed ([The player's target reaches the turret](rounds.md#the-players-target-reaches-the-turret)),
  and every gun on that turret fires down the same barrel line.

*Measured* over the 458 assemblies: **407 turret records**, 312 of them carrying two
guns or more, and on **160** the guns' round speeds differ. On **85** of those 160
the fastest is not even the first gun fitted. **91 of the 160 are led by a 10,000 m/s
beam** — a laser or a taser — and a lead speed of 10,000 is no lead at all: the
turret aims where the target stands, so the missiles beside the laser are fired with
no allowance whatever. The mixed turrets' fastest-over-slowest runs 1.06 to 285.7,
median 111.1.

## When a gun opens fire

Status: *read*, and *measured*.

A gun's score is its distance score times two aim factors, its turret's and its own. The score has to pass
the bar, and then the gun waits for its timer and for the unit's line.

### Heavy rounds are held back

A gun whose round does **more** than 10,000
damage (property 6 against `0x1005994c`, `0x10024d02`–`0x10024d2e`) fires only at
a target whose id has 3 in its `0x0f000000` nibble (`0x10024d30`–`0x10024d3e`).

- **The nibble is the object id's class** (*read*). `iron3d.dll`'s game-message
  handler switches on `(id >> 24) & 0xf` (`0x1006016b`, `0x100606fe`) and hands
  class 3 to the level's **building** list `+0x71c` and class 4 to its **unit**
  list `+0x720` — the two lists [42-selection](../../42-selection/README.md#what-isnt-known)
  and [36-factory](../../36-factory/) select from. `World3D.dll:0x10001853` filters
  an object list by the same field, its flag `0x40` admitting class 3 and `0x20`
  class 4. So **the AI fires a winged SSM only at a building** (*derived*), which
  is what a 45–60 m blast at 700 m is for.
  *Seen* on C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6",
  -yNnsqudMzw, 13:44–13:54): the raider, `32_m_w2` with two `e_gun_ml_18`,
  lands a winged SSM on the player's Small Bunker from 292 m.
- **The bar separates cleanly** (*measured*): 3 of the 62 `e_gun_*` records with
  a round do 10,000 or more — `e_gun_bl_17` (`bm_b_04`, 100,000) and
  `e_gun_bl_18` and `e_gun_ml_18` (`bm_m_04`, 60,000), the three winged SSM
  launchers — and the next gun down, the huge missile launcher's `fm_h_01`,
  does 3,000.
- **The nibble is in no shipped file** (*measured*): over the 864 objects the 29
  missions place, the logical id's nibble is 0 on the 463 owned ones and `0xf`
  on the 401 scenery, never 3. It is a runtime id, minted as the object is
  registered.

### The distance score

The score is worked out at `0x1001b9f0`. **A round whose frame flags (`.ctl` `+116`, the
record's `+0x34`) carry bit `0x10` scores 1.1, and bit 8 scores 1.0, wherever the
target stands.** Any other rises from 0 to 1 over the first 5 m (0 m for an
animal, `+0x44`), holds 1 out to (*v* + 1) ÷ 2, and falls to 0 at 2 (*v* + 1),
then is multiplied by 1 − √3 *s* ÷ *v*, *s* the target's **speed across the line**.

- **A target that crosses scores less** (*read* 2026-12-27). *s* is the part of the
  target's velocity (its record's `+0xc`, property `0x27`, the velocity its last step moved it
  at, [24-motion.md](../../24-motion)) along the horizontal square to the line between the two
  origins: |*u*y *V*x − *u*x *V*y|, *u* the unit vector from the target to the unit
  (`0x10024385`–`0x100243c0`). The module squares it, takes 3 times that and the root
  (`0x10024418`–`0x10024422`, the 3 at `0x10059600`), and hands the score that and the distance
  (`0x10024dbe`–`0x10024dca`). So a hero who runs round a 200 m/s cannon at 14 m/s keeps 0.879
  of its score, and one who stands, or comes straight on, keeps it all.
- **What it takes off** (*measured* over the 62 `e_gun_*` records with a round): 40 fire one that
  is scored by its distance. On 21 of them, the beams at 10,000 m/s, it is nothing. On the other
  19, whose rounds go at 75 to 500 m/s, a target at 14 m/s across the line brings the 0.85 bar in
  from 363 m to 331 at 500 m/s, from 146 to 110 at 200, and from 55 to 9 at 75. 118 of the units
  and buildings the missions place carry one of the 19, in 19 missions.
- **Height does not enter it.** The module
  works out the unit's z less the target's and stores it in the very slot the score is handed
  (`0x10024381`), takes it from there once, for the direction of the line (`0x10024385`), and
  43 instructions on from the store writes the crossing speed over it: `0x10024422` stores to
  `[esp + 0x80]` with two arguments pushed, which is the `[esp + 0x78]` of before them. *Checked* by running the module's own
  `0x10024263`–`0x10024422` in an emulator on 200 made-up pairs of places and a velocity: what
  the slot holds is √3 *s* to 6 × 10⁻⁵ on all 200, and on none the height.
- ***v* is the round's top speed**, `.ctl` `+48`: property `0x54` is interface
  `0x202` slot 3 (`Control.dll:0x1002e580`, case at `0x1002e5c6`), which answers
  a class-2 or class-30 gun's `+0x94`, set to `+0xb8` by the gun's link
  (`0x100297f5`), the probe round's frame (`.ctl` `+20`…`+127`, property `0x11`,
  `0x1000dd52`) being copied to the gun's `+0x9c`.
- *Measured* over the 66 round controllers, whose `+116` is 0, 4, 12 or 16: 12
  on the four lobbed `bf_*_01` (score 1.0); 16 on `bm_*`, `bp_*`, `ba_b_04/05`,
  `ba_m_04/05`, `bb_b_02`, `bb_m_02` (the howitzer shells) and `fm_h_01` (1.1); 4 on `bb_*_01`, `bl_*`,
  `bld_*`, `bt_*`, `ba_a_*` and `rg_b_01`, and 0 on `br_*` and `fr_l_01` (the
  band). So the Small Bunker's `bf_f_01` (*v* 45) scores 1 at any range, while
  the Small Tower's `bb_f_01` — its controller is `bb_f_02.ctl`, *v* 200 — holds 1
  to 100.5 m and scores nothing past 402 (*derived*: it clears a building's 0.85
  within about 146 m, on a target that does not cross).

*Derived*, from the distance score alone: a laser or taser (10,000 m/s)
scores fully out to 5,000 m, a 350 m/s cannon to 175 m, and a 75 m/s rocket (`fr_l_01`)
only to 38 m and not at all beyond 152 m. **No missile is scored by its distance**: the 20 rounds whose
flags are 16 are exactly the 20 with a seeker (*measured*), so whatever is guided scores 1.1 anywhere, a
70 m/s missile (`bm_t_01`, `bm_h_01`) as well. `weapons.ai_distance_score` computes the band, for the rounds that
have one, and `weapons.ai_fire_wait` the wait.

### The aim factors

The distance score is multiplied by two more factors, one for the turret and one for
the gun, each `1 − θ × d ÷ R` (`0x10024cea`, `0x10024db4`):

- *d* is the distance from the unit to the target (`0x10024377`), origin to
  origin.
- *R* is the target's **outer radius**: its variable `0x206`, which
  `MBehaviour` answers from `+0x688` (`0x1000a79b`). That is the distance from
  the target's origin to the centre of the sphere its mesh interface gives, plus
  the sphere's radius (`0x1000648c`, `0x1000cbe3`). With no target *R* is 5
  (`0x1002411c`). A target reporting 0 is asked to recompute and read again
  (`0x10024452`). The sphere is **the agent's**: both sites ask `IMesh2`, the
  interface `0x18` the behaviour keeps at `+0x60` (`0x10005ccc`), for slot 9
  with 2, the parts' header spheres joined, in the world
  ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)). *Measured* on
  C03 M02: 57.3 for the Small Bunker, whose agent sphere of 52.75 stands 4.6 m
  over its origin, and 6.0 for the Medium Wheel Chassis. openparkan takes the same.
- *θ* comes from interface `0x202` slot 10 (`Control.dll:0x1002eaa0`, called
  at `0x10024c92` for the turret and `0x10024d54` for the gun). The slot
  writes the component's property `0xf00` and returns a word by class:

  | class | word returned | property `0xf00` |
  |---|---|---|
  | turret (1) | `+0xec`, its aim stage | its share of the aim × 1.1, held to 1 (`0x10028bb0`, [30-turrets](../../30-turrets/evidence.md#what-a-trace-does-with-the-point)) |
  | gun (2), builder (30) | `+0x11c`, its report | `+0x17c`, 1 − lock left ÷ value 9 (`0x10029c1c`) |
  | door (12), class 11 | `+0x9c` | |
  | any other | 0 | |

  The turret's stage is set to 3 when it is given a target (`0x1002811c`), 2
  at `0x1002864d`, 1 at `0x10028730`, and 0 when its aim reaches 1
  (`0x10027aee`). The gun's takt stores report codes 0 to 8 where it decides
  ([Where the takt stores the report](firing.md#where-the-takt-stores-the-report)),
  and they are the lamp's
  ([35-hud](../../35-hud/evidence/cockpit.md#the-weapons-list)): 2 no target, 3 a
  stroke, 4 waiting its interval, 5 no rounds, 6 short of charge, 7 not ready or
  past its range, 8 off its barrel. The module turns the word into *θ*: 0 gives
  0; 1 gives (1 − property) × π; anything else gives π. When the firing unit is
  an animal, the gun's factor is 1 (`0x10024d9e`).

  **So the turret's *θ* runs out short of the point** (*derived*). A share of
  10 ÷ 11 × 1.1 is 1, so *θ* is 0 within 0.045 of a value on each channel: 16.4°
  of yaw and 4.1° of a 90° pitch, 5° of the hero's. Past that it grows at 2.2π a
  unit of value. **And a turret that cannot reach its point stops the gun**: a
  target 4.5° under the lowest a Small Bunker's sight looks leaves it 0.05 off,
  *θ* = 0.01π, which at 40 m on a target of *R* 6 is a factor of 0.79, under the
  building's 0.85 (*derived*). That is a floor on a building's fire, about 4° under the sight's limit
  and not at it.

*Derived* from the aim factors: once *d* is more than *R* ÷ π, *θ* = π
drives a factor below 0. For a hero-sized target (*R* about 2) that is 0.7 m.
So **but for free fire, on a building, an AI gun fires only when
both of these hold**:

- its turret has its share of the aim, or nearly;
- the gun's report is 0, or 1 with its property at 1 (for a guided gun, its
  lock has run out). In a stroke, waiting out its interval, short of charge, not
  ready or past its range it has no score to pass, and so leaves its timer alone.

A turret at 100 m from a hero needs a share of 0.903, within 0.048 of a value of
what it is asked.

### The bar

The bar is chosen at `0x10024e7a`–`0x10024ec5`:

- 0.45 for a unit whose chassis profile can fly (`0x10014670`, `+0xc`);
- otherwise 0.85 when `MBehaviour+0x614` is **0.5 or more** or the unit's Type
  carries `0x80000000`, a building, and 0.45 when not. The compare
  (`0x10024e8f`–`0x10024ea0`, the 0.5 at `0x100595c0`) goes to 0.85 unless the
  speed is below 0.5, so exactly 0.5 takes the high bar.

**The score must pass the bar, not reach it** (`0x10024f07`–`0x10024f1e`): the
product of the three factors is compared with it, and only a greater one goes
on to the shot.

**`MBehaviour+0x614` is the unit's live forward top speed**, in m/s — *read*.
The fight module sits at `MBehaviour+0x5fc`, and its refresh copies six live
figures into `+0x5fc`–`+0x610` and the same six again into `+0x614`–`+0x628`
(`0x1001bbe0`, from `0x1001c1a0`). They come from interface `0xa` slot 13 with id
`0x12`, the **live** parameter block at control `+0x470` (`Control.dll:0x1000dd6f`;
id `0x11` is the authored one at `+0x46c`), and `+0x614` is that block's `+0x1c`,
which is file `.ctl` +48, the forward component of the top-speed triple
([24-motion](../../24-motion/evidence/driving.md#how-the-ai-asks-for-speed)). That is the
limited speed — authored × the gear × the engine's drive and condition × the load —
not the authored one. The engine's debug line prints it as `ns`
(`'%X %s%s ns%2.1f bs%2.1f li%d cl%d …'`, `0x1000d2f4`), and the unit takt uses
the same 0.5 to decide whether to drive the unit at all
(`0x100051b0`, [24-motion](../../24-motion/evidence/speed.md#what-sets-the-live-limits)).

So **the bar is 0.5 m/s**, and a machine shot down to a crawl starts firing on
half the aim a healthy one needs. A building has no speed at all, which is why
its Type is tested apart.

*Measured*: 19 of the 382 shipped assemblies with a root controller are
**authored** below the bar, all at 0.2 m/s, and they are exactly the fixed gun
towers and the two practice targets. Those are units, not buildings, so nothing
lifts their bar: **an AI tower fires at 0.45 where a warbot needs 0.85.** Every
other assembly is authored above 1 m/s, so only damage brings one under.
Placed, they are 33 of the 296 units the mission files put down: 5 practice
targets on Mission 01, which carry no gun, and 28 towers with one — `12tower` on
C01 M03, `23tower` on C02 M02, `31towcan` and `31towm` on C03 M01, `33tower` on
C03 M03, the seven `33tow*` on C03 M04, `42towm` on C04 M02 and `m7_tow` on
Multi.05 (*measured*). So the Small Tower's `bb_f_01` (*v* 200) fires out to
about 266 m where 0.85 would stop it at 146 m (*derived*, and *seen*:
[How far a gun tower fires](#how-far-a-gun-tower-fires)).

**A building's guns take 0.85, and the Small Bunker's flamers fire on a
hovering flyer** (*read*, and *derived*). A building takes no task of its own
(`0x100179c0` refuses one) and stands on no other building, so it is never
in free fire, and the bar is what it fires by. Its Type gives it 0.85. The
flame, `bf_f_01`, carries frame flags 12, and bit 8 returns a distance score of
1 before the target's motion is looked at (`0x1001ba00`–`0x1001ba0a`): its score
falls with neither the target's distance nor its speed. So once the bunker's turret has settled on a target and its gun
reports 0, the score is 1 × 1 × 1, which passes 0.85 at any range and any
height the turret can look at. The Small Bunker's sight looks from −15° to 75°
(*measured*, its pitch channel's two ends); a flyer's walk points are 15 m over
the ground, which 80 m and 40 m out from the Mission 03 bunker stands 3.5° and
2.1° above its sight, the bunker's own sight standing high. The engine holds to
this, and its test puts the enemy's flyer there: the player's bunker traces it
and fires 6 flames in 6 s at each, and 6 with the flyer 40 m up and 20.5° over
its sight. **So the bunker fights flyers as well as walkers**; what keeps its
fire off a target is its turret not having settled, not the target's height.
No round is limited by the 0.85 to targets near its gun's own ground level: the score has
no height in it.

Past the bar, the gun fires **one shot** (`CIS_SINGLEFIGHT`, `0x200`,
`0x10024fa2`). Before that it must have both factors above 0, its timer run
out (`0x10024f52`) and the unit's line clear (`0x10024f69`), in that order.

### The wait between shots

Past the bar, the shot also waits for the gun's randomised timer: 30 ÷
magazine s plus up to as much again when the magazine holds more than 2,
otherwise 0.5 s plus up to 1.5. Two places write that wait, and only the second divides it
(*read* 2026-12-30):

- **As the unit's table of guns is built**, each gun's record is given it as it stands
  (`0x1001b5ec`–`0x1001b630`), with no difficulty in it.
- **Whenever a task asks the fire control for a mode**
  ([31-packages](../../31-packages/evidence/reactions.md#the-fire-control)), every gun is given it again,
  **divided by the difficulty block's `Fire_FreqFactor`** (`0x1001b650`, called at `0x10023faa` with the block's
  `+0xc`; 0 or less counts as 1). That factor is the block's default, 1, on every unit
  ([26-damage](../../26-damage/evidence/life.md#the-difficulty-block-every-behaviour-holds)), so
  in the shipped game the two are the same.
- **The second also ends a wait that is running** (*read*). Writing the wait puts the timer's deadline back to 0
  (`0x1004c4ef`), and a deadline of 0 is answered yes at once. *Checked* by running both routines in an emulator:
  asked with 10 s still to run it answers no, and after one request yes. The go's, the attack's, the leave's and the
  stop's takts make a request each time they run (`0x1002b6ab`, `0x10027312`, `0x1002c168`, `0x10031e43`). The task stack
  runs the head task's takt every time it is run itself (`0x10034a56`), and that is as the unit's own timer fires, every
  0.45 to 0.9 s (`0x10005148`, `0x10005228`). So under those tasks no wait should outlast that (*derived*).
  - **A gun tower and a crippled unit keep their waits**: with a live top speed under 0.5 m/s the unit's takt goes
    round the task stack (`0x100051b0`, `0x100051c1`).
  - **It has not been set against a recording** ([open](../../../OPEN-QUESTIONS.md)). What this page works out from a
    wait of 1 s or more, the raid's launch and the SWW-2's rockets among it, takes no account of it, and neither
    does openparkan.

- **An unlimited magazine has no wait** (*read* 2026-12-28, and *seen*). The module
  takes property `0x800` as an **unsigned** number: it puts a 0 above it and loads the two words
  as one (`0x1001b561`–`0x1001b571`). So −1 is 4,294,967,295, which is more than 2, and 30 ÷ that is
  nothing. A gun with no magazine fires as fast as its stroke and its interval let it, and the 0.5
  to 2 s is for a magazine of 1 or 2 alone. *Seen* in Training Mission 2 (VUOXXTEuxeQ,
  3:21.45–3:30.6): a medusa spits **12 times 0.83 s apart**, its gun's 0.333 s of stroke and 0.5 of
  interval, where a wait of 0.5 to 2 s on top would put 1.33 to 2.83 s between them. *Measured* over the 29 missions, the heroes left out: 258 of the
  551 guns on the armed units and buildings they place are unlimited, on 162 of the 268 and in 27
  missions, and 6 have a magazine of 1 or 2.
- **Asking the timer sets it again** (*read*). The timer is the behaviour's
  common one (`0x1004c550`): it answers no while its deadline is ahead, and
  once the deadline is passed, or is still 0 as it is built, it writes the next
  — now, plus its base, plus a random share of its spread — and answers yes.
  The fight module asks it only for a gun whose score has passed the bar, and
  looks at the line **after** the answer. So a gun whose line is blocked spends
  its wait all the same and asks again a wait later: **it does not fire the
  moment the line clears, but when its next wait runs out**, up to 2 s on for
  a magazine of 1 or 2 and up to 60 ÷ magazine s for a larger one. A gun
  whose score does not pass leaves its timer alone, so one that has waited out
  a turn of its turret fires at once. openparkan sets the timer where it is
  asked.

### A gun's range, and its unit's first target

**A unit's unguided guns have their range gate from its first target on, and a building's from its second**
(*read* 2026-12-28). Every aiming pass hands the turret its target first (`0x10024b1b`) and puts it in `0x400` after
(`0x10024c51`). The relink runs inside the first of the two, and on a turret still in the `0x200` it was
built in it gives an unguided gun no target (`Control.dll:0x10028164`), so nothing measures its range.
So what counts is the word a turret stands in when its first target reaches it:

- **A unit's record is bound before it fights**, and that ends in the fight module's reset, which puts the turret in
  `0x400` ([When a turret lets its target go](rounds.md#when-a-turret-lets-its-target-go)). Its table of turrets is there by then, built as the
  behaviour is told its id (message 4, `Behavior.dll:0x10005e60` → `0x1001be10`). *Run in an emulator*, the Wizard's refresh with
  every word 1 gives the behaviour the bits 15, and its mode set resets the turret to `0x400`.
- **A building's Wizard hears that message before its behaviour does** (`AniMesh.dll:0x10001a80`), so the reset finds the
  table empty, and nothing in single play refreshes it again. Its turret stands in `0x200` until its first aiming
  pass, and gets its guns their gates with **another target, or another part of the same one**.

**A medusa is *seen* to fire past its range, for another reason.** Training Mission 2's spits from about
285 m to 200, and one each of Outflanking Maneuver's and The Arrival's from 215 and from 219 to 221 on
the target panel, with a gun whose round reaches 200; the rounds burst short of the
hero. **No follower takes a medusa's gun**, so it has no gate on any target, its first or its tenth
([A gun with no follower is ready from birth](firing.md#a-gun-with-no-follower-is-ready-from-birth)); the
tushkan's and the bird's are the same.

It matters for a gun whose score passes past its range, which *measured* are 31 of the 48 unguided ones: above all the
tasers, 90 to 130 m, whose score is 1 out to 5,000, and two flamers, `bf_l_01` of 140 m and `bf_m_01` of 170, whose
score is 1 at any distance and whose arc reaches 250. (Past its arc a lobbed round's gun is not ready, whatever its
range: `bf_b_01`'s 40 m/s ends at 160 m of its 200.) *Measured on openparkan's engine*: C02 M01's `21mwlk1`, two `bf_m_01`, sent 22
flames in 12 s at a hero 205 m off as its first target with its turret not reset, and sends none with it reset, but flames
him at 100 m (`a_units_unguided_guns_have_their_range_on_its_first_target_and_a_buildings_do_not`). *Not established*: a taser or a flamer seen to hold its fire on a first target past its
range. C04 M01's Transformer opens with its flames at about 156 m, where its `bf_b_01`'s arc begins to reach, so it tells
nothing.

## Firing without aim

### On a building, a go, an attack and a search fire freely

Status: *read*.

A unit on a building with one of these three tasks fires every gun on its timer,
whatever its aim (`0x10024e58`). All three factors are
forced to 0.5 and the bar to 0. The task numbers 2, 3 and 5 are what these
tasks' slot 0 returns: go `0x10035710`, attack `0x10035950`, search
`0x100359e0`. Two things are asked before the task (`0x10024de5`–`0x10024df9`):

- **that the unit stands on a building** (*read*): the record `0x10014bd0` fills must have an
  id at `+0x30`, and what it puts there is the unit's parent's. It asks the unit's object for
  its parent (`IGameObject` slot 3, `0x10014cdc`), the parent for a behaviour (interface `0x10`,
  `0x10014cf3`) and that for its logic id (slot 12, `0x10008720`), and keeps the id only when it
  carries bit 31, a building's (`0x10014d07`–`0x10014d11`); anything else leaves −1
  (`0x10014d4a`). A `CBuilding` hands the request on to its agent (`Terrain.dll:0x10057c20`), and
  the landscape, which every unit in the open hangs on, answers it nothing
  (`Terrain.dll:0x1001a120`);
- **that the unit's line is clear**: with it blocked the factors and the bar are
  worked out as outside the task, so nothing fires either way and the only
  difference is whether the timer is asked.

So **in the open no task fires freely**: a warbot sent to attack goes by its score and its 0.85
as one standing by does, and only on a bridge, a pad or a building's floor does it fire without
aim. **Three units attacking in the open are seen to hold a gun their free fire would have
emptied** ([The two aims, set against the recordings](#the-two-aims-set-against-the-recordings)).
The C03 M02 raid cannot tell the two apart
([What sets the raid's launch](#what-sets-the-raids-launch)). C01 M03
does tell: the magazine that counts for a `12wel2`'s launchers is their clip's, 18, and not the gun's own 9, so
they wait 1.67 to 3.33 s.

### A unit attacking in the open holds its fire

Status: *seen*, and *measured*.

Under free fire a gun with a target and a clear line fires as its timer lets it, and the timer's
first ask answers yes at once. So a silence longer than the longest wait the gun can draw cannot
happen. Its likelihood is 0, not merely small, and the shots need no summing. What could excuse one is a unit
with no target or a blocked line, and **another gun of the same unit firing meanwhile rules both
out**, since the target and the line are the unit's and not the gun's.

| unit | what it holds | its bar | seen |
|---|---|---:|---|
| **C04 M01's monster**, `41_mons`, a flyer its script orders to attack the hero (Part 8, Q5lESz4E-dw) | two launchers of `br_b_02`, *v* 40, range 450, no wait | 54 m | twice it comes in on a target that hardly moves, from 205 m to 54, in 5.4 s (3:32.0–3:37.4) and 6.6 s (4:22.0–4:28.6). Its plasma rifles, which score 1 anywhere, fire at 3:34.1, from 178 m, and 3:35.7, and at 4:24.5, from 188 m, 4:26.1 and 4:27.5: 3.2 and 4 s before it is at 54. **No rocket.** |
| **C01 M03's SWW-2**, `12wel2` (Part 1, 9_rcJkRzgZQ) | two launchers of `br_l_01`, *v* 100, range 250, wait 1.67–3.33 s | 73 m | 12:00.5–12:13.5, 227 m to 27. Its machine gun fires from 12:04.0 on, 170 m off, 4 s before it is at 73. **No rocket.** |
| **C04 M01's Transformer**, `41_trans` (Part 8) | two launchers of `br_m_01`, *v* 90, range 300, no wait | 66 m | 6:59.2–7:05.8, 156 m to 66. Its flames, which score 1 anywhere, are lobbed from about 156 m and its cannon fires from 155. **No rocket.** |

- **That each is attacking** is *read* off its script for the monster (`c4m1p.scr`,
  `ORDER_ROBOT_ATTACK` on the hero). For the other two it is *inferred*, from the attack each takes
  up in openparkan at that range.
- **The control.** The monster's launchers do fire close in: a red flare with a fiery trail at
  3:43.6 and 3:50.3, within about 40 m, and at 4:12.7 from 36 m. An SWW-6's fire at a hero who
  stands 50 m off (Part 2, 15:10.3).
- **What crossing explains is left out.** The player's machine hardly moves in the monster's two
  approaches, so nothing but its bar holds the rockets. The hero runs in the other two rows, and a
  hero crossing at more than 8.7 m/s keeps a round of 100 m/s under 0.85 at any range: the SWW-2's
  silence **inside** 73 m is his running and says nothing of free fire. Its silence from
  170 m to 73 is past the bar of a target that stands, and free fire asks neither.

*Measured on openparkan's engine*, the hero held still in the open, on the tree of 2026-12-27, when a gun
with an unlimited magazine still waited 0.5 to 2 s:

| unit | draws that fight | as read | with free fire everywhere |
|---|---:|---|---|
| the monster | 11 of 12 | no rocket in 40 s, 11.3 plasma a draw | first rocket from 147 to 194 m, 10.6 a draw |
| the Transformer | 11 of 12 | one draw fires rockets, from 64 m; its cannons and flames open at 151–173 m | first rocket from 159 to 173 m, 17.4 a draw |
| the SWW-2 | 10 of 10 | two draws fire rockets, from 69 and 70 m; its machine gun opens at 149–200 m | first rocket from 148 to 200 m, 8.6 a draw |

So the engine is right, and `c04_m01s_monster_attacks_with_its_plasma_and_keeps_its_rockets_for_54_m`
pins it.

**What fits both ways:**

- **The Transformer's cannon** (*v* 250) first flashes at 6:59.30, 155 m off. He runs about
  10.4 m/s across its line, 9.8 by the velocity the score is handed
  ([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)), which puts its bar at
  158 m; without the crossing it would be 182, which he
  passed 2.3 s before. So it agrees with the crossing term, and as it has a cannon of each kind, one
  with no wait and one of 40 rounds with 1.5 s at most, it is against free fire as well, by a gun that
  has its flames for a control only from 156 m on.
- **C01 M04's MTW-1** (`c1m3m1`, `bb_m_01`, *v* 300, wait 0.3–0.6 s; Part 2, LjjOqRyCV7o) is in view
  from 244 m at 20:48.0 and first flashes at 20:51.73, 217 m off; its bar is 218. In the engine
  it is on a patrol there, which never fires freely, so this shows the bar and not the rule. The
  player's flyer weaves and is flying straight at it as it opens, so it does not weigh the crossing
  term either.
- **C05 M01's LSW-4, 5 and 8** (Part 10) are silent at 224 to 252 m for 13 s, on patrol too.

*Not established*: a recording of the other half, a unit on a bridge, a pad or a building's floor
that fires past its bar. None turned up among the shots looked at, picked by the range and the name
on the panel from Parts 1 to 3 and 7 to 10, the first 27 minutes of 4 and the first 5 of 6. **Nor in
Part 4 from 27:00, Part 4.5, Part 5 and the seven older recordings** (2026-12-28), gone through whole a
frame every 5 s, and their fights and bridges every 1 or 2. What would show it is a rocket, whose bar
is 54 to 73 m and whose range 250 to 450, leaving a unit on such a floor from past the bar. The energy
bridge of C02 M04 is crossed four times (Part 4, 33:59, 39:29 and 41:19; Part 4.5, 7:38), each time by the
player alone. In Part 5 what attacks him at the factory he holds is flyers and towers; its
three warbots stand in the open, and the one by the lava bridge, an MTW-6 120 to 139 m off at 14:14, is
on the far bank and fires nothing. The control is a wingman's own rocket and its smoke, plain from more than
200 m off at 2:35 to 2:44.

## Animals

### An animal fires only at what it faces

Status: *read*.

**An animal is asked neither the factors nor the bar, only that it faces its target** (*read*
2026-12-24). Its Type, `0x20000000`, jumps the factors and the bar in either case, in a task
and out of one (`0x10024eda`–`0x10024edf`), to one test (`0x10024f38`–`0x10024f4c`): the dot of
its body's forward axis and the line to its target's origin, both normalised across the ground
with their heights dropped (`0x100242e6`–`0x10024330`, `0x100210e0`), must be over 0.85. So it
shoots only with its nose **within 31.8°** of its target, and then on the same timer and line.
What turns its body
is in [34-progression](../../34-progression/evidence/missions.md#what-turns-an-animals-body). Medusas under fire are
seen to hold their spit until they have come round
([below](#a-medusa-holds-its-spit-until-it-has-come-round)); a small spider does
too, but its gun's own gate does as much ([below](#an-animals-body)).

### An animal's body

Status: *read*, *seen* and *measured*.

**A small spider holds its spit while it faces away** (*seen*, C03 M02, Part 6, -yNnsqudMzw,
2:20–3:16). The hero has one on his target panel, 10 to 45 m off, and the panel draws it from his
side in the pose it stands in, so its body's turn can be read off by fitting its mesh. While it
faces him, to 2:38, it spits every 3.34 s, its strokes beginning at 2:21.60, 2:24.95,
2:28.28, 2:31.62, 2:34.95 and 2:38.30 (timed to the frame 2026-12-28). Then it turns away and
back, and spits at 2:47.9, 2:53.2 and 3:06.6, and not again by 3:16: gaps of 9.9, 5.3, 13.4 and more
than 9.5 s, where one firing whichever way it faced would leave 3.33: its gun's 3 s and 0.33 of
stroke, with no wait on top, which is what it keeps to while it faces him. Each of the three late
spits leaves as
the body swings in, with the fit at 57°, 46° and 49° as the stroke starts, give or take 10 to 15°.

**It is not this rule that shows, though, but its gun's gate** (*read*, and *measured*). Its round,
`ba_m_04`, has a seeker of 0.8 rad, so the gun starts no stroke with its target more than **45.8°**
off its barrel ([A guided gun waits for a lock](rounds.md#a-guided-gun-waits-for-a-lock)),
and its barrel goes with its body. An order given it stays, as `CIS_SINGLEFIGHT`, until a shot
clears it (`Control.dll:0x1002a09f`). So a spider that turns away with an order on its gun spits the
moment the gate lets it, at 45.8°, whether the fight module asked it to face him or not. The late
spits' angles sit on that edge, and each follows a spell inside 31.8° in which its order can have been
given. In the engine, twelve draws of 45 s with the hero still, 5 m off or more, measured when openparkan still put
a wait of 0.5 to 2 s on top of the 3.33 s:

| | spits | median off him | over 32° | over 60° | most |
|---|---:|---:|---:|---:|---:|
| the 31.8° asked, the order held | 96 | 10° | 9 | 2 | 68° |
| not asked, the order held | 52 | 18° | 5 | 0 | 47° |
| the 31.8° asked, the order let go | 101 | 9° | 19 | 12 | 176° |
| neither | 84 | 79° | 50 | 45 | 177° |

The first two rows look alike, so the recording cannot tell them apart. It does rule out the last:
nine spits with none past 60° have a likelihood of 0.001 there.

**A gun keeps its target and its order when the fight module finds no target** (*read*). A pass
with none ends at `Behavior.dll:0x100249fe`, before the turret and the guns are touched, and one
for an animal whose walker is idle ends sooner (`0x10024069`). Only the module's reset hands a turret no
target ([rounds.md](rounds.md#guided-rounds-follow-the-turrets-target)). Were such a pass
to take the target from the turret and the guns, a spider's held order would go off the moment its walk
paused, with its back to him, since a gun with no target and no lock to wait for fires untargeted (the
third row). In openparkan a unit's turret traces the target it
last had, and its guns' gates measure to it, until that target is gone from the world or its module is reset
(`c03_m02s_spider_spits_only_as_its_body_comes_round_to_its_man`).

### A medusa holds its spit until it has come round

Status: *seen*, and *measured*.

A medusa tells what the small spider cannot: its round has no seeker, its gun no gate on any target
and no wait ([The wait between shots](#the-wait-between-shots)), so once it has a target nothing but the 31.8° can hold it. Hit, it attacks at
once. Three of the older recordings have the hero shoot medusas from 197 m and more, his beam on each
from the first hit to its end:

| the medusa | first beam on it | its first spit | after | way off him |
|---|---|---|---:|---:|
| The Arrival (GOg6Dy_K-F8), the first | 4:55.8 | 4:58.6 | 2.8 s | not told |
| the second, 219 to 223 m | 5:10.7 | 5:12.2 | 1.5 s | 15–25° |
| Outflanking Maneuver (1X-DyyPw0_w), the first, 210 m | 1:30.2 | none, killed at 1:34.5 | over 4.3 s | |
| the second, 197 to 200 m | 1:36.9 | 1:38.2 | 1.3 s | 15–25° |
| the third, 215 m | 1:42.3 | 1:44.8 | 2.5 s | 15–25° |

And Training Mission 2's (VUOXXTEuxeQ), after 12 spits 0.83 s apart, spits no more from 3:30.6 until it dies
at about 3:37, some seven of its gun's cycles, with his beam on it in every half second of them.

- **A spit's way** is fitted to its path over the picture, from the medusa's range on the panel and the
  round's 90 m/s, and comes out the same within 8° at 97 and 103. Of the 18 that can be told, none leaves
  more than about 31° off him; the last of the training mission's twelve is the widest, 25 to 31°. The
  Arrival's first goes behind the satellite map half a second out, and fits 15 to 25° and 135 to 155° alike.
- **What a medusa not asked to face him would do** (*derived*): its gun's timer says yes at the first
  asking, so it would spit 0.2 s after the hit, half a stroke, along whatever way its body
  then stood, and every 0.83 s from there. No silence could come, and a delay before the first spit
  that is the same for all, a reaction, does not run from 1.3 s to over 4.3. **But the delay is not the same for
  all** (2026-12-28): the fire control picks its target on a timer, so a medusa hit as it walks may have none for up to
  2.94 s ([When a turret lets its target go](rounds.md#when-a-turret-lets-its-target-go)), and the four delays of 1.3 to 2.8 s say nothing by
  themselves. What still wants the facing is the one with **no spit in 4.3 s**, past the timer and the 0.2 s of
  stroke, the training mission's silence of about 6 s in mid-fight, and the spits' own ways.
- **And by its score** it would not spit at all from here: its bar's distance is 66 m at 0.85, and 121
  at 0.45.

*Measured on openparkan's engine*, two of C01 M03's medusas under the same steady fire from 210 m,
the hero in twelve places round each, 8 s a draw; 22 of the 24 draws fight:

| | the first spit | past 0.9 s | spits | over 40° off him | silences over 1.2 s |
|---|---|---:|---:|---:|---:|
| the 31.8° asked | 0.2 to 7.1 s after the hit, 0 to 39° off | 14 of 22 | 127 | 0 | 6 |
| not asked | 0.2 s in 20 of 22, 0 to 177° off | 1 of 22 | 211 | 32 | 0 |

Both rows were taken before the fire control's timer was in the engine, which since adds up to 2.94 s to a first
spit, and nothing to the ways and the silences.

So the rule is seen, and the engine right. The panel draws each of these medusas, but its bell is so nearly
round that every heading fits the picture within 1 to 5% of overlap, so no body's angle was read off
one.

**The facing is
seen**, here and on the large spider of C03 M02
([below](#parts-6-and-65-looked-through)), whose round has a seeker of 3 rad and so
a gate that holds nothing either. *Not established* is the edge: that it lies at 31.8° is *read*, and the
recordings put it between the widest of these spits, 25 to 31° off, and the 56 to 64° at which the spider
holds its fire.

## How far towers fire

### How far a gun tower fires

Status: *read*, *measured* and *seen*.

**By its bar of 0.45, for as long as it stands** (*read*). A tower takes up no task: the
factory every interrupt's attack goes through refuses a unit whose live top speed is under
0.5, and so does `AddOrder`
([31-packages](../../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)). It keeps the stop it was
built with, whose fire control points at the nearest hostile contact within 500 (mode 2,
[25-sensors](../../25-sensors/evidence.md#what-the-ai-does-with-it)). So three things bound its
fire: that 500, what its own radar finds, and what its gun's score does. *Measured* over the
28 placed, each design's parts and gun off the install:

| tower | placed, by logic id | gun, its round's *v* | radar | opens at |
|---|---|---|---:|---|
| `12tower` | C01 M03: 23, 24 | `e_gun_fc_01`, 200 | 500 | **266 m**, the bar |
| `31towcan` | C03 M01: 3, 6 | the same | 500 | 266 m |
| `33tower` | C03 M03: 17, 18, 19 | the same | 500 | 266 m |
| `33towcan` | C03 M04: 11 | the same | 500 | 266 m |
| `23tower` | C02 M02: 19, 20 | `e_gun_fl_09`, 75, scores 1.1 anywhere | 350 | its radar's reach |
| `31towm` | C03 M01: 5, 7 | the same | 500 | its radar's reach |
| `33towmis` | C03 M04: 13, 23 | the same | 500 | its radar's reach |
| `42towm` | C04 M02: 23, 24, 25, 27 | the same | 700 | 500 m, the target picker |
| `33towlas` | C03 M04: 7, 10, 12 | a laser, 10,000 | 700 | 500 m |
| `m7_tow` | Multi.05: 29, 31, 32, 33, 35, 37 | a laser, 10,000 | 350 | its radar's reach |
| `33towflm` | C03 M04: 21 | `e_gun_fc_08`, 45, scores 1 anywhere | 400 | about 202 m, as far as its round can be lobbed |

- **The bar's distance is for a target that does not cross** (*derived*): the score passes
  0.45 nearer than 402 − 135.7 ÷ (1 − √3 *s* ÷ 200), *s* the target's speed across the line. On a
  hero who runs round the tower at 14 m/s that is 248 m. The target's height over the tower or
  under it makes no difference.
- **A radar's reach is not its range**: a hero on foot shows to 0.9685 of it
  ([25-sensors](../../25-sensors/evidence.md#who-the-rule-hides)), so 339 m of 350 and 484 of
  500. The missile then takes its 3.5 s of lock.
- **None of the 28 stands under an order** (*measured*). The mission files give a unit none, and
  no clan script orders one of them by its id. A group's order (function 28) could take one in
  as a battle unit in four scripts, `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1`, of which the first two
  reserve theirs (function 51); and `AddOrder` refuses a tower every order, first by its battery
  ([34-progression](../../34-progression/evidence/missions.md#addorders-float-test-refuses-a-tiny-tower)).
  All 28 stand on the ground, with no host.

**Seen, on a tower that holds its fire** ("Let's Play - Parkan: Iron Strategy, Part 1",
9_rcJkRzgZQ, 19:08 to 19:32; Mission 03 of Campaign 01). The satellite map is up throughout, and
one of its units is 5.84 m there, so a place read off it is good to 3 m. The tower's round is the
blue comet, and no other gun on that ground fires one. The second `12tower`, at (921, 268):

| the nearest hostile it has | it holds its fire | its first flash |
|---|---|---|
| the player's flyer, over it | from 277 m at 1148.0 s to 268 m at 1149.0 | 1150.28 s, 259 m |
| the hero, once the flyer is down at 1156.1 s | **from 318 m to 267 m, for 11 s** | 1168.22 s, **254 m** |

He stands in the open over those 11 s, the tower's gun whole: it
had fired at the flyer at 1150.3, 1152.8 and 1155.1, each an orange flash and a blue comet leaving it. What
gleams blue on it in between, at 1158 for one, is its own dish going round. Firing freely it would have sent about five
rounds before he was within 267 m; by the walker's bar it would have waited for 146. The flyer's
row says the same, and is the control for the height: it is 15 m over the tower, which is silent at 268 m,
where a score with the height in it would have opened at 276. The first tower, at
(906, 406), fires at the flyer 200 to 211 m off while the hero is further, and first at him at
1159.95 s, 224 m off.

**Seen again, the same gun on a tower and on a building** (Part 7, SClHxo5ydjQ, 9:14 to 9:34;
Mission 03 of Campaign 03). The hero walks in at `mtow02`, a Light Tower, whose two cannons are
the same `e_gun_fc_01`, with the `33tower` 19 beyond it. That one has him 394 to 282 m off for 18 s
and fires nothing, though openparkan finds its line to him clear on the way. The Light Tower is a
building and takes 0.85: with its range on his panel it is silent from 175 m to 123, and its first
flash is at 567.33 s, the panel reading **121 m**.

**It waits for him to stop crossing** (*read*, *measured* and *seen*, 2026-12-27). Its turret is on
him all along: from 552 s on, both its barrels point at the view, in every half second that shows it.
And the two guns flash **on the same frame**. Each has a timer of its own, set at random whenever it is
asked and asked only once the score has passed the bar
([The wait between shots](#the-wait-between-shots)), so two that go off together were asked for the first time
together: it was the score that held them, not the line. *Measured*, the hero's place every 0.05 s
from 560.6 s on, solved from where the tower's stem and the lamp of the generator behind it
(`gener01`) stand in the picture and from the range on the panel, and the score worked out from it
three ways:

| time, s | from the tower's origin, m | across the line, m/s | 1 − √3 *s* ÷ *v*, the read | no such term | 1 − height ÷ *v* |
|---:|---:|---:|---:|---:|---:|
| 562.7 | 163.4 | 10.9 | 0.717 | 0.792 | **0.854** |
| 563.6 | 157.5 | 13.7 | 0.715 | 0.811 | 0.885 |
| 564.8 | 148.7 | 10.5 | 0.764 | 0.840 | 0.924 |
| 565.4 | 145.5 | 11.7 | 0.765 | **0.851** | 0.940 |
| 566.0 | 140.7 | 6.4 | 0.819 | 0.867 | 0.959 |
| 566.6 | 135.8 | 14.8 | 0.770 | 0.883 | 0.978 |
| 566.9 | 133.3 | 7.0 | 0.837 | 0.891 | 0.988 |
| **567.07** | **131.1** | **4.6** | **0.863** | 0.899 | 0.994 |

He runs at 11 to 16 m/s, now at the tower and now round it, and the score as read passes 0.85 for
the first time at **567.02 s**, 0.3 s before the flash, having come to 0.827 at the most by 566.87.
With no such term it would have passed at 565.4, and with the height in its place at 562.6, 4.7 s before it. The
speeds are good to about 1 m/s, which is 0.008 of the score. They are what he covers, 5.6% over the step's velocity
the score is handed, for that computer's clock went by 8 ms
([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)): taken so, his 14.8 is
the 14.0 he
can do, each score is 0.002 to 0.007 higher, and it passes at 567.0 s as before. The panel reads less than the
module's distance because it goes to the tower's node sphere, whose centre is 12 m from its
origin, on his side ([35-hud](../../35-hud/evidence/target-panel.md#distance)).

**openparkan** fires by the same bar. On the hero's way as the first recording has it, its second tower
holds its fire, and opens at 264 m, under a second before the recording's; and each kind opens where the table has it, the hero held still 20 m
over it: silent at 270 m and firing at 262 for the four cannons, and within 5 to 20 m of the
figure for the rest
(`c01_m03s_gun_towers_hold_their_fire_past_267_m_on_the_recordings_own_way`,
`each_kind_of_gun_tower_opens_fire_at_its_guns_own_reach`). On the second recording's way its Light Tower opens with the panel at
**124 m**, with both guns at once
(`c03_m03s_light_tower_holds_its_fire_on_a_hero_who_runs_across_it`), and 135 m off it fires on a
hero who stands and not on one who runs round it at 14 m/s
(`a_light_tower_fires_on_a_hero_who_stands_and_not_on_one_who_runs_round_it`).

## What the recordings show

### The two aims, set against the recordings

Status: *seen*, *measured* and *read*.

Two rules read on 2026-12-24 are weighed on this page against "Let's Play -
Parkan: Iron Strategy" (2026-12-27) and seven older recordings (2026-12-28): that a go, an attack and a
search fire freely only on a building, and that an animal fires only with its body within 31.8° of its
target. With them goes a third, that a turret stays on a target its unit has lost. Ranges are the
target panel's, and a bar's distance is worked out with the target's speed across the line where
he crosses.

| rule | what a recording has of it |
|---|---|
| A go, an attack and a search do not fire freely in the open | seen, on three units ([A unit attacking in the open holds its fire](#a-unit-attacking-in-the-open-holds-its-fire)) |
| They do on a building | in no recording: never in view ([below](#parts-6-and-65-looked-through)) |
| An animal fires only at what it faces | seen, on medusas ([A medusa holds its spit until it has come round](#a-medusa-holds-its-spit-until-it-has-come-round)) and on a large spider ([below](#parts-6-and-65-looked-through)); that the edge is at 31.8° is *read* |
| A turret stays on a target its unit has lost | seen, on two wingmen ([A turret follows the target its unit has lost](#a-turret-follows-the-target-its-unit-has-lost)) |

Two more are weighed under their own headings: a tower's bar and the crossing term
([How far a gun tower fires](#how-far-a-gun-tower-fires)), and the line
([The raid on the Small Bunker, as recorded](#the-raid-on-the-small-bunker-as-recorded)).

### Parts 6 and 6.5, looked through

Status: *seen*, *measured* and *read*.

The rest of the footage of C03 M02, both on the easy level (2026-12-28): "Part 6" (-yNnsqudMzw) from
5:00 to its end and all of "Part 6.5" (9SBZOCWv_vE), in pictures 5 s apart, on the satellite map every
2 s, and at 4 to 20 frames a second where one of these rules could show. **One of the three shows:
an animal holds its fire while it faces away, with nothing but the facing to hold it.** Free fire on a
building and a turret on a lost target do not.

**The large spider holds its spit for 8.7 s, its enemy off its nose** (Part 6.5, 9:40.0–9:48.7).

- **Its gate cannot hold it** (*measured*). Its round, `ba_b_05`, has a seeker of 3.0 rad, so its gun
  refuses nothing short of 171.9° off the barrel, where the small spider's stops at 45.8°.
- **Nor can a wait** (*read*). Its gun has no magazine to count, property `0x800` is −1, and the fight
  module widens that with a zero high word (`Behavior.dll:0x1001b561`–`0x1001b571`): 30 ÷ 4,294,967,295 s.
  What is left is its stroke and its interval, 0.33 + 2.5 = **2.83 s** a spit. The clock Part 6.5 ran on hardly
  stretches that: the bunker's own gun, 2.25 s by its figures, is
  heard every 2.27 s, as a clock of 8 or 16 ms has it, on which the spider's 2.83 comes to 2.85 or 2.83
  ([24-motion](../../24-motion/evidence/states.md#a-held-gun-loses-what-its-frames-leave-over)).
- **It is on a patrol, not an attack** (*measured*). `c3m2p` shuts unit 12 down in `Init` and, once the hero
  is in route 1, orders it to attack him; on the easy level the next lines put a patrol of 20 m about
  (316, 996) in place of that. An animal under any order but migrate takes no interrupt
  ([31-packages](../../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)), so its fire control stays on the
  nearest hostile contact. That is MTW-3, at 86 m and nearer; no other enemy is within 150 m.

| time | MTW-3 from it | its body off MTW-3 | error |
|---|---:|---:|---:|
| 9:40.4 | 86 m | 64° | 10° |
| 9:42.8 | 47 m | 59° | 11° |
| 9:44.4 | 26 m | 57° | 13° |
| 9:45.0 | 19 m | 56° | 16° |
| 9:45.6 | 12 m | 48° | 21° |
| 9:46.4 | 18 m | 36° | 16° |
| 9:48.4 | 19 m | 43° | 16° |

Its places are the map's, good to 3 m, and its heading is its mesh drawn from the bunker's sight every
15° and set against the picture, good to 10°. A spider asked nothing would have spat at least once by
9:45.0 and three times by the end. What else could have held it is ruled out there: its walker is not
idle, since its feet raise dust and its body turns through 80°; and its line is open, since MTW-3's laser
strikes it at 9:41.4, 9:43.9 and 9:46.3.

**The control** is its own spit, seen at 10:35.0 and 10:38.1 with an enemy at its nose and no other animal
left on the map: a glow of 26,000 to 30,000 pixels of the recording with the ground lit under it, which is
about 10,000 at the distance of the silence. Over the 175 frames of the silence, 20 a second, the glow at
its nose never passes 2,610, its breath's.

**The ball of fire at 9:44.55 is not its** (*seen*). It hangs left of the spider's legs until about 9:46.5, and anyone who
watches the passage will ask. It starts as a spark beside a second warbot, which stands farther off and is in the
picture behind the legs before the flash; that is a body's width from the spider's nose, where its own spit
glows, and it stays beside that warbot while the spider walks on.

*Measured on openparkan's engine*, the tree of 2026-12-28, the spider on that patrol and an enemy walked
round it 55 m off, four draws of 30 s: with the 31.8° asked it spits 17 times and is silent for up to
18.2 s; not asked, 44 times and **never silent for more than 2.8 s**. So the engine is right.

What this does not give is the angle: it holds its fire at 56° to 64°, and that the edge is at 31.8° is
*read*. Two other silences say nothing. To 9:39.9 it stands in one pose, and an idle walker holds the fire
of either rule; from 10:21 to 10:34 its nearest enemy is within 6 to 20 m, under its legs, where the map
cannot give a bearing.

**Free fire on a building is not seen, because nobody looks.** The satellite map, read every 2 s (2828 of
3105 pictures have it up), has an enemy going along the line of the bridge's deck, (731, 792) to
(718, 554), in 19 passages:

- Part 6: 28:38, 29:16, 50:02, 53:50, 54:14, 54:38, 55:26, 56:12, 58:10, 58:26 and 60:06;
- Part 6.5: 19:08, 20:10, 21:34, 22:44, 24:28, 26:36, 28:40 and 29:18.

In none of the 19 is the deck in the player's view. He is indoors, at a command screen, in his bunker over
500 m off, or fighting elsewhere. The nearest to a case is LTW-45, on the deck from 58:40 to 58:57 of
Part 6 with the player's warbots about 30 to 170 m from it, while he flies a builder 225 m off and more,
behind a hill. The large warbots he does meet at the bridge are on the ground: LTW-35 (47:01), first on the
map 33 m north of the deck; LTW-34 (47:48–48:04), 34 m or more short of its south end until it is 31 m from
him; and LTW-45 again (63:12), 127 m south-west of it. On a factory's floor he meets only small wheeled warbots (Part 6, 60:48–60:57; Part 6.5, 31:13–31:30), whose taser scores 1 and
whose missiles score 1.1 at any distance, so that they fire under either rule.

**A turret on a lost target is not seen.** The pictures 5 s apart show no enemy whose last target is alive
and out of its reach. That is a weak search, since neither the map nor the panel says what a unit's target
was, and no rule is weighed by it.
