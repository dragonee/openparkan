# Evidence: missions

What [missions.md](../missions.md) rests on, under the same headings. How routes, messages,
objectives and the end of a mission work for every script is in [objectives.md](objectives.md).
"Part 3", "Part 6.5" and the like are the parts of the *Let's Play* recordings.

## Mission 01, *Line of Fire*, end to end

Status: *derived*.

`tut1_pl2`'s `Mission` handler, every 2 s. Every route test is on logical
id 1, the hero, which starts inside route 0 (*measured*: a four-point square
whose corners lie at most 2.6 m from its start).

**The route tests.** A route message plays only on a run in which the hero is
in some route after a run in which it was in none. The latch is
`dcl0`/`dcl1`: `dcl0` marks this run, `dcl1` the one before. If the hero is in
two routes at once, both messages play. Walking straight from one route into a
touching one plays nothing.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | messages 11 and 14 | `T01_I01` welcome; `T01_H02` movement, and the message history |
| the hero in route 1 (x 441–713, y 322–677) | 21 | `T01_H08` zoom, infravision and the map |
| the hero in route 2 (x 671–1020, y 268–667) | 16 | `T01_H03` selecting guns 1–4 and firing |
| the hero in route 3 (x 610–1008, y 666–938; both neutrals stand in it, *measured*) | 18 | `T01_H05` capturing a neutral warbot |
| the hero in route 4 (x 364–969, y 961–1392, the north) | 20 | `T01_H07` ordering an attack |

**The count tests.** Each plays once, held by its own `df` flag.

| run finds | then | message says |
|---|---|---|
| Trgt robots < 5 | 17 | `T01_H04` guided missiles |
| Trgt robots = 0 | objective 0, then 12 | `T01_I02` targets done, find some troops |
| Ntrl robots = 0 and Plr robots ≥ 2 | objective 1, then 13 and 19 | `T01_I03` go north; `T01_H06` the troops menu |
| Enm robots = 0 | objective 2 | — |

The objectives are those of `mission.cfg`: "Destroy all the targets on the
island", "Capture the neutral warbots", "Destroy the enemy warbot".

- **The end.** The mission is complete on the run that completes the last of
  the three, in any order.
- **Capturing alone does not win it.** Objective 1 wants Ntrl to have no
  robots left, both `tut1_mf1` and `helic` gone. It also wants Plr to have
  two: the hero and at least one captured warbot. A capture wins the mission
  only when it is the last of the three objectives done.
- **The voices of a completion** all go through the one queue, in the order
  they are asked for:
  1. `VOICE_OBJ_COMPLETE`;
  2. straight after it, `VOICE_MISSION_COMPLETE`, when that was the last
     objective;
  3. then the messages the handler asks for next.

## Mission 02, *The Constructor*, end to end

Status: *derived*.

`CAMPAIGN.00/Mission.02` on Tut_2: capture a factory, build a warbot in it,
fly the warbot to an island and capture the Outpost there. The mechanics it
leans on have their own pages — entering and taking a building
([27-ownership](../../27-ownership/)), the factory's screen and its production
([36-factory](../../36-factory/)), the designer ([37-designer](../../37-designer/),
[38-designs](../../38-designs/)), boarding and flying a bot ([39-boarding](../../39-boarding/)). This section is the mission as its files and
its script drive it.

### What the mission places

Status: *measured*.

| clan | index | type | minds | script | zones |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 2 | `tut2_pl2` | — |
| `Anml` | 1 | 0, nature | 5 | `tut2_en` | (1068.8, 1076.8) inner 20, outer 40; (915.1, 990.0) inner 20, outer 50 |
| `Ntrl` | 2 | 3, neutral | 5 | `tut2_nt` | — |

`Plr` and `Anml` are hostile to each other both ways; `Ntrl` is neutral to
both, and both to it ([04-missions.md](../../04-missions.md)).

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the hero, `tut2_p.dat` | `Plr` | (300.3, 556.1) |
| 2, 3 | two medusas, `tent.dat` | `Anml` | (924.3, 987.4), (908.2, 986.5) |
| `CLASS_BUILDING`\|1 | the Large Factory, `lplant01.dat` (`fr_b_plant`, Type `0x80000010`) | `Ntrl` | (392.4, 788.7) |
| `CLASS_BUILDING`\|3 | the Outpost, `shang01.dat` (`fr_l_angar`, Type `0x80000040`, with a shield generator) | `Ntrl` | (1289.1, 793.5), on the island |
| `CLASS_BUILDING`\|5 | a generator, `gener01.dat` | `Plr` | (874.0, 330.4) |

Four trees make up the rest. There is no mine or storage, so the factory
screen's Ore reads 0% the whole mission ([23-economy](../../23-economy/evidence/ore.md#what-the-hud-shows)).
The player's two minds are one for the hero and one to spare — the hero takes
its entry as the mission places it, *read* — so the player
can have **one bot besides the hero** ([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

**The island is ringed by a lake bed.** Tut_2's water is 126 faces, all at
z 150. Under it 103 level-0 faces carry the bed bit, z 115.8 to 150. The
bed-free ground joined to the Outpost's face is 52 faces, x 1219.5–1368.6,
y 729.0–954.4, z 150 to 151.67, and it touches the mainland nowhere: the
shortest way off crosses 49 m of bed. A walker whose sphere meets a bed under
shallow water dies ([24-motion](../../24-motion/evidence/ground.md#water-and-lava-beds-kill)),
so the island can only be reached by air.

### What the scripts ask

Status: *read*, and *measured*.

**Only the player's script does anything.** `tut2_en` and `tut2_nt` call
function 19 in `Init` and have no other node. The medusas and the neutrals run
on their behaviour's defaults. `tut2_pl2` calls functions 19, 30, 31, 32 and
**52**, the one the others do not: a building's owner.

**Function 52** (`ai.dll:0x1000e0e4`) asks the clan areal map (the SuperAI's
`+0x3d8`) for the object with the logical id. That map's slot 7 hands the
question to the system areal map's slot 21, the object by logical id
(`ArealMap.dll:0x10001a40` → `0x10021020`). No object gives `ERROR`,
`0xffffffff` (`0x1000e153`); otherwise the answer is the object's slot 17
(`0x1000e165`), its owner word
([15-behaviour](../../15-behaviour/evidence/scripts.md#65534-is-a-destroyed-objects-owner)).

- **The argument.** `dT1 = CLASS_BUILDING|1` is the constant `0x80000001`,
  the Large Factory's `LogicalID`, and `CLASS_BUILDING|3` the Outpost's.
- **The answer is a clan's index** (*derived*). The script compares it with
  `d0`, 0, which `varset.var` also names `PLAYER_CLAN`. Players come first in a
  mission's clan list: on all 28 missions with a player clan, index 0 is one
  (*measured*). A destroyed building answers 65534, and only an id with no
  object answers `ERROR`.
- **The failure branches never fire in play** (*derived*). A building that
  dies keeps its object, whose owner word reads 65534
  ([26-damage](../../26-damage/)), so its id never stops answering. Nor can
  either building die of rounds: a plant's and a hangar's node 0 has no
  level-0 geometry to strike, and that a blast cannot reach it is docs/26's
  *guess*. The hero's death still fails the mission
  ([After the outcome](objectives.md#after-the-outcome)).
- **For an engine that answers 0 to a function it does not know**, both
  captures read done on the first run.

**The route tests** are Mission 01's latch, on the hero's id 1: a message
plays on a run that finds the hero in some route after a run that found it in
none. The hero starts inside route 0, a square whose corners lie 9.7–9.9 m
from it.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | 6 | `T02_I01` capture the Large Factory, the building with three pipes |
| the hero in route 1 (x 146–671, y 593–844, about the factory; a notch x 347–438, y 698–823 leaves the building out) | 10 | `T02_H01` capturing buildings: go inside, get on the green platform |
| the hero in route 2 (x 207–616, y 874–1008, north of the factory) | 12 | `T02_H03` the factory's assembly line and repair station |
| the hero in route 3 (x 509–651, y 1054–1236) | 13 | `T02_H04` the animals' habitat and the medusas |
| the hero in route 4 (x 919–1289, y 665–1127, from the medusas' eastern pasture, which it holds, over the lake's western half onto the island's western part) | 14 | `T02_H05` large warbots: Tab, Enter, and Escape to get out |

**The count tests**, each held by its own `df` flag:

| run finds | then | message says |
|---|---|---|
| function 52 of the factory = 0 | objective 0, then 7 and 11 | `T02_I02` the factory runs itself; `T02_H02` the constructor button |
| `Plr` robots = 2 | objective 1, then 8 | `T02_I03` get out: the warbot comes out through the factory gates |
| function 52 of the Outpost = 0 | objective 2 | — |
| `Anml` animals (`CLASS_ANIMAL`) = 0 | objective 3, then 9 | `T02_I04` the enemy is done for |

- **"= 2" is exact, and cannot be overshot.** The hero is one robot and the
  minds allow one more, so the count reaches 2 with the first bot built and
  stays there (*derived*).
- **The objectives** are `mission.cfg`'s three primary ones — "Capture the
  Large Factory", "Build a warbot", "Capture the Outpost on the island" — and
  one bonus, "Destroy hostile animals". The script completes 0 to 3, so the
  mission is won on the run that completes the last of 0, 1 and 2; the medusas
  may be left alive.
- **Messages 0–5** (`T02_T01`…`T02_T06`) are the briefing's lines.
- **Message 100**, `T02_H06` — flying a warbot, PageUp and PageDn — is never
  asked for by the script. `iron3d.dll` asks for it itself (`0x100638a7`) in
  game mode 4 when the unit the player takes over is a flyer: `0x10075f70`
  tests the unit's property `0x207`, its chassis type, for 1. That call is
  part of boarding ([39-boarding](../../39-boarding/)).

### Seen in a recording

Timings from a 30 fps recording of the mission, played through. Each line is
the first frame that shows it, sampled every 2 s, or every 0.1 to 0.5 s where a
time is given to a tenth.

| time | what |
|---|---|
| 0–69.5 s | the briefing, ending in black |
| 70.5–76.5 s | the objectives screen, "Primary objectives" and "Additional objectives" ([35-hud](../../35-hud/evidence/screens.md#the-objectives-screen)) |
| 76.5 s | the cockpit, `T02_I01` already up: asked while the objectives screen hid it |
| 88 s | `T02_H01`, route 1 |
| 106.4 s | the factory screen opens, its message box reading "Building is captured" from the System. Objective 0, `T02_I02` and `T02_H02` are not seen: the designer covers the screen from 107.8 s, and when the factory screen is back the box's 20 s are long past |
| 107.8–155.5 s | the designer |
| 156–157 s | the factory screen, the design listed |
| 178 s | `T02_H03`, route 2 |
| 194 s | `T02_H04`, route 3 |
| 196–222 s | two medusas hanging high, the farther at least 42 m over the ground, unprovoked from 196 to 199 s; the hero fights them from 199 s, 215 to 229 m off, and green acid lands around it ([The medusas](#the-medusas)) |
| 219.0 s | objective 1 and `T02_I03`: the warbot exists |
| ~227 s | objective 3 and `T02_I04` |
| 236 s | "Recieved message is already in history": a route the hero had been in before |
| ~249 s | the hero boards the LFW-2 Warrior; `T02_H06`, message 100 |
| 268–286 s | "already in history" again, in flight |
| ~312 s | `T02_H05`, route 4, with the hero inside the warbot over the lake |
| 340.5 s | "Building is captured": the Outpost |
| 341.5 s | "MISSION COMPLETE !" |

Three things follow from it.

- **The hero's route follows the bot it rides.** Route 4 lies 500 m east of the
  factory, where the hero boarded, and its message plays while the hero is
  aboard.
- **The warbot took 63 s** from the design's acceptance (about 156 s) to the
  handler run that counted it. A free bot of a large chassis in a large
  factory is timed at 60 s ([23-economy](../../23-economy/evidence/ore.md#construction)),
  and the plant has `FreeBotNum` 100; the handler runs every 2 s.
- **The screenshot's "Energy 5%" is a moment in a climb.** As the factory
  screen opens, Energy reads 1% at 106.4 s and 20% at 107.7 s, about 15 points
  a second, while Ore flashes 0% on and off each half second. The display steps
  a point toward its target at most every 0.05 s
  ([23-economy](../../23-economy/evidence/ore.md#what-the-hud-shows)); if that is tested
  once a frame, at 30 frames a second a step waits every other frame, 15 a
  second (*derived*). The target itself is not derived here.

### For an engine

1. **Answer function 52**: by logical id, the owner's clan index — 65534
   once destroyed, `ERROR` for an id with no object.
2. **Count what the missions count.** A bot the factory builds joins `Plr`,
   and a dead medusa leaves `Anml` at `Anml`'s next takt.
3. **Report the hero's route from the bot** while it rides one: from the bot's
   place with its y lowered by the bot's node-sphere radius, 11.65 on the L-2f,
   where the game frame puts the hero's object every frame
   ([39-boarding](../../39-boarding/evidence.md#what-becomes-of-the-hero)).
4. **Let the medusas graze and defend** as above, from `Anml`'s two zones.
5. **Ask for message 100** the first time the player takes over a flyer, in a
   training mission (game mode 4 is a mission of campaign 0, *read*:
   [21-briefing](../../21-briefing/evidence.md#the-launch-mode-and-what-mode-4-is)).
6. **Win** when objectives 0, 1 and 2 are all complete, whatever objective 3 is.

## The medusas

### What a medusa is, and what it does

Status: *read*, and *measured*.

`tent.dat` is one record, `A_L_03`, "L Brainless Tentacle": a `BTLU` creature
with the flyer profile `chas_fly.var`, Type `CLASS_ANIMAL`.

- **Its controller**, `a_a_l3.ctl`: a battery, an engine, a turret, a radar
  of range 500, and one gun. Top speed 13 m/s forward and 2 across and up
  ([24-motion](../../24-motion/)).
- **The gun** never runs dry and fires every 0.83 s, 0.333 of stroke and 500 ms of interval, with no
  wait of the AI's on top ([29-weapons](../../29-weapons/evidence/ai-fire.md#how-the-ai-fires)): *seen* here, 12
  spits in 9.1 s (VUOXXTEuxeQ, 3:21.45–3:30.6). Its round, `ba_a_03`, flies at 90 m/s for 200 m and
  does 400 in a blast of radius 5; no follower takes the gun, so it has no target of its own and no range, and it is seen to
  spit from about 285 m, short.
- **Its nodes**: 13; node 0 has 2,500 hit points, eleven have 500, one has 1,
  and node 0 blows up with `selfexp_anl_03a.exp`.

**What they do.** With no order an animal migrates
([31-packages](../../31-packages/evidence/reactions.md#migrate-an-animals-pasture)).
Both medusas start 7.7 and 9.6 m from the centre of the western pasture, and
their clan changes pasture every 60–180 s at random. A grazing medusa shoots at
nothing. It attacks a hostile unit — the hero, or the player's warbot — that
comes within 20 m of the current pasture's centre (*derived*), and anything that
hurts it, whatever its radar holds: shot from off its pasture it goes for the
firer for 20 s, held within 70 m of the western pasture's centre or 60 m of the
eastern's (*read*, [31-packages](../../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)).
The briefing's `T02_T03` says as much: they attack only those who trespass on
their territory.

**Destroying both** empties `Anml`'s count, which completes the bonus
objective with `T02_I04`. A dead medusa leaves the count at `Anml`'s first takt
after it dies, its owner word then 65534
([What takes an object off](objectives.md#what-takes-an-object-off-the-clans-own-takt));
the mission's recording shows it happen ([Seen in a recording](#seen-in-a-recording)).

### How a medusa flies

**How fast a medusa can be asked to fly** (*measured*, then *derived*).
`a_a_l3.ctl` is a mode-2 controller of 216 states, every one driven by
velocity, and 24 of them anchors
([24-motion](../../24-motion/evidence/states.md#section-1-is-the-animation-state-graph)).
Twelve anchors hover, with a velocity box of ±0.1 m/s on every axis. The twelve
that move take a forward speed of 0.1 to 7 m/s or 5 to 10 m/s with a sideways and
an upward part of −0.1 to 5.5, or the same boxes mirrored backwards, down and to
the left: a medusa can climb only going forward and sink only going back, at
5.5 m/s or less. The planner only moves to an anchor whose boxes hold the
machine's velocity (`Control.dll:0x100051c0`), and with none to go to it queues
the path back to the anchor it is in (`0x1000531a`).

**What it is asked for** (*read*). Its walk's speed is its full 13 m/s:
`Speed_MaximumFactor` is 1 for every behaviour, the difficulty block's compiled
default, since no `diff_*` profile is ever loaded
([26-damage](../../26-damage/evidence/life.md#the-difficulty-block-every-behaviour-holds)).
And its walk points are not at the pasture centre's height: the walker gives an
animal's each 45 to 95 m over the ground, drawn afresh
([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)).

**Whether a walk leaves the hover** (*read*, and *measured* on openparkan's
engine). A hovering medusa plans only at an anchor, and its hover's anchors are
states 0 and 23 of a cycle of 24 states of 166.7 ms, so one comes round 3.83 s
after the last (`Control.dll:0x100051c8`). The planner tests the velocity as the
Wizard asks it, and the step holds it to the live top speed after, 2 across, 13 forward and 2 up
(*read* 2026-12-24). The climb, to 5.5 m/s, and the forward speed are inside a moving box
while the walk's first segment from rest ramps through 0.1 to 10 m/s
([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)). Past
10 the segments after it start from the walk's 13 m/s, and the hover holds the
whole walk, drifting at 0.1 m/s; caught inside, the medusa flies on in its moving
anchor, which the planner keeps while none applies (`0x1000531a`), until the
walk's stop. A first leg to a point 45 to 95 m up is steep, its forward ramp slow,
and the anchor catches it: placed 10 m over the ground, unprovoked, Mission 02's
medusas stand 16 and 15 m over it after 60 s, 21 and 23 after 120 s and 35 and 69 after
200 s (2026-12-24, one draw). A level
leg ramps past 10 m/s about 2.4 s in, and its walk leaves the hover only if it
began within that much of the next anchor.

### How high the medusas hang

**Seen frame by frame** (2026-12-15, in the recording of Mission 02, at the field of view of 1.3 rad across,
631 pixels to a radian on the 960-wide frame). From 196.0 to 199.0 s, both
medusas hang against the sky 10.9° to 14.2° above the highest ground beneath them
in the frame. The hero runs toward them at 50 km/h from 193 s, its autocannon has
read 499 since 100 s, and its first shot is at 199 to 200.5 s. At 203.5 s the
target panel reads the farther one at 229 m, so at 196 to 199 s it was at least
that far, and at least 42 m over the ground under it (32 m at a field of view of
60°); the nearer one is not ranged then. At 203.5 s the targeted one, 229 m off at the sight's centre, is 13.2°
above the bottom of all the sky the HUD leaves in its column: at least 50 m over
the ground. The panel reads 215 to 226 m from 204.5 to 221.5 s, and the hero
stands still from 204.5 to 208 s. **So the recording's medusas hang high before
anything provokes them**, at the walker's heights, and fight from there. The dark
domed shape low over the valley floor at 193–194.5 s is on the floor still at
224.5 s, after the last medusa's target panel emptied at 222 s: not a medusa. By
elimination it is one of the mission's four trees (an `s_tree_29` stands at
(673.6, 1146.0), by route 3).

**Remembered by the player** (2026-09-22): the game's medusas *"usually stay in
one place until provoked by attacking them"*, and are not remembered flying.
**Nothing holds them low** (2026-12-15): the recording shows the farther at least 42 m up
before any fight. Hanging high over their pasture,
openparkan's medusas stay within about 20 m of it until the clan's timer moves
them on.

### A medusa off its pasture

**It flies there** (*read*, *measured* on openparkan's engine, and
*seen*). The migrate task's point always lies in the clan's current pasture
(`Behavior.dll:0x1002cba0`), for the walk it starts with and for the one that
follows a fight, so as read a medusa off its pasture is always sent there; what
moves it is the lottery of the hover's anchors
([How a medusa flies](#how-a-medusa-flies)). On C01 M02, *The Arrival*, whose clan may pick a
pasture 500 m from its medusas, the engine at `aee5268` held one medusa's
hover for its first, level walk: the anchor 3.83 s in found 10.2 m/s forward, and
the medusa drifted 4 m across and 3.4 m up in 45 s. Its next walk was caught at
52.8 s at 4.75 m/s forward and flew off towards the pasture; shot at 60 s, it fought,
and the walk after the fight was found at 74.4 s at 10.3 m/s forward, −0.7 across
and −1.1 up, and held. A grazing walk held and a fought one
flown is the same draw the other way: at `9d6784a` the same probe holds both,
the first anchor finding a climb of 14.4 m/s, not held to the top speed, and
nothing in that commit tells the two walks apart. With the
walker's heights the first walk's leg is steep, the anchor 3.83 s in finds
1.57 m/s forward, and the medusa flies the 500 m to the pasture in about a minute,
82 m over the ground at the end. What the game did is **not seen**: in both
recordings of *The Arrival* the one medusa targeted that fights the hero
(`GOg6Dy_K-F8`, 308–314 s, 246 to 219 m off, closing about 1 m/s while the hero
stands) dies at 314.5 s, and Part 1's (433–458 s) is never fought. **The engine
follows the read**: shown the recording's heights and this, the player chose on
2026-12-15 that a medusa off its pasture flies there unprovoked, as the migrate task
sends it, over the 2026-09-22 memory of medusas staying in one place.

### An animal's turret and its gun

**The turret is its chassis's own** (*read*, and *measured*). An animal carries no turret
part: `a_a_l3.ctl` holds the turret component, entries 1 and 2, beside the states. So do the
other four animals' and one chassis no unit file uses, `r_l_06`: 6 of the 63 `BTLU`
records in `objects.rlb` (*measured*). Their channels pose the mesh as any controller's do. The part load
runs the channel init over every part's controller (`Control.dll:0x1000903c` →
`0x10009950`), which gives each channel not flagged 4 its node's own segment, frames A = −1
and B its first and last, and the node plays first + v × (last − first) whatever state the
rest of the body plays ([07-objects](../../07-objects/evidence/meshes.md#how-the-engine-plays-it)).

| animal | yaw channel | pitch channel | its point | the gun's barrel point |
|---|---|---|---|---|
| `a_l_01`, the tushkan | node 1, frames −1, flags 5 | node 7 `GP`, frames 1–3, from 0.275, 1.919 rad | none | `Dir` on `GP` |
| `a_l_02`, the bird | node 0, frames −1, flags 5 | node 18 `GP`, the same | none | `Gun_Y` on `GP` |
| `a_l_03`, the medusa | node 0, frames −1, flags 5 | node 12 `GP`, the same | none | `Gun_Y` on `GP`, 2.55 ahead |
| `a_l_04` and `a_l_05`, the spiders | node 0, frames −1, flags 5 | node 7 or 9, frames 43–45, from 0.5, 2.442 rad, a follower (8) | `GunM_Y`, `GunB_Y` | the same, on it |

So the yaw channel, flagged 4, poses nothing on any of the five: the body turns, not a
turret. The pitch channel tilts a `GP` node that carries no geometry (all its slots `0xffff`),
and on the medusa and the bird `GP` hangs straight off node 0. On the spiders the bite's
barrel channel and the three that take its value (`0x40`) play the fangs, frames 46 to 48.

**How its gun aims** (*read* 2026-12-18). The turret hands each gun the yaw channel's
second point and the pitch channel's point as its sight (`0x10028130`: `+0x114` and
`+0x110`). The shot converges on what the sight meets only where neither is −1
(`0x1002a316`–`0x1002a32b`); otherwise the round leaves its barrel's control point along that
point's own direction (`0x1002a302`–`0x1002a310`). On the tushkan, the bird and the medusa the
pitch channel names no point, so the round goes where `GP`, tilted by the pitch channel's
value, points it, and across the ground where the body faces.

**What the trace asks of the channels is what it asks of any turret's.** In `CIS_POINTTRACE`
the takt fetches the yaw channel's two points and no other (`0x10027545`, `0x1002755a`): the
pitch's angle takes `TurretCenter`'s position and direction and the traced point, and nothing of
the pitch channel but its first value and span (`0x10027826`–`0x10027933`), so a pitch channel
with no point is asked as one with a point is
([30-turrets](../../30-turrets/evidence.md#what-a-trace-does-with-the-point)). Nor do the two yaw
points stand in one place on three of the five (*measured*, `animals.rlb`'s `.cpt`):

| animal | `TurretCenter`, its direction | `TurretDirect` from it | the yaw asked |
|---|---|---|---|
| the tushkan | on node 6, +z | 0.28 m along −y | its bearing ÷ 1 rad |
| the bird | on node 0, −z | 2.76 m along −y | the same |
| the medusa | on node 0, −z | 0.79 m along −x | the same |
| the two spiders | on node 0, +z | none: both at the origin | 1.5708, a quarter turn of a 1-rad span, whatever the point |

On a spider the first point less the origin is nothing, and every build of `g_FastProc`'s
normalise leaves nothing as it is: the x87 table gives a large finite reciprocal
(`Ngi32.dll:0x100246b0`), the 3DNow! and P6 builds put 1 for a square of 0 (`0x1001bd10`,
`0x1001fdd0`), and the two SSE builds hold the square to `0x02200000` before `rsqrtss`
(`0x1001d7b0`, `0x1001d7f0`). So the dot is 0, the angle its acos, π/2, and positive, the cross
being nothing (`0x10027013`): the spider's yaw is asked 0 + π/2 ÷ 1, which its step wraps to
0.5708. The yaw channels pose nothing on any of the five, so what the yaw asks moves nothing; it
counts only in the share of the aim the fight module reads, its gap closing as the channel steps
to it. **The pitch is the traced point's rise over `TurretCenter`'s level**, + 0.275 on a span of
1.919 rad on the three, + 0.5 on 2.442 on the spiders, whose pitch channel is a follower.

*Measured on openparkan's engine*, the three with no sight attacking the hero from about 60 m off,
20 s each: the barrel's rise is within a median 0.5° of the line to the hero on the medusa
(C01 M02; −5.4° to 2.9°), 1.7° on the bird and 2.6° on the tushkan (C02 M03; the tushkan's
gait swings it −22° to 19°). So the pitch the trace asks tilts `GP` to the target's height. But
openparkan's animals faced elsewhere while they fought, the barrel's bearing 99° to 121° off the
hero's at the median: what turns an animal's body is its walk
([below](#what-turns-an-animals-body)).

**The engine** poses an animal's channels so since 2026-12-18
(`c03_m01s_spiders_bite_on_their_channels_own_segments_while_their_bodies_play_their_states`).
Its trace asks every animal's channels as read (`c01_m02s_medusa_shot_by_the_hero_turns_on_it`,
the medusa's barrel at the hero's height). The rounds of the three with no sight leave
along the barrel, and an animal's attack takes its target's own place on three picks in ten and picks
again on its own timers, as read
(`an_animal_goes_straight_at_its_target_on_three_picks_in_ten_and_re_picks_sooner`).

### What turns an animal's body

Status: *read*, and *measured*.

**Nothing aims it at its target: its walk alone turns it** (*read* 2026-12-18).

- **A unit the AI drives turns by the Wizard's spin.** The Wizard writes (0, 0, s) through
  `IControl` slot 4 each takt, s turning the hull toward the heading of its movement curve
  (`Wizard.dll:0x10003750`, [24-motion](../../24-motion/evidence/driving.md#how-the-ai-drives-a-machine)),
  and its 21 slots (`0x1000c190`) are its messages, its takt, movement points and their clearing,
  and no-ops (`0x10002b20`): none takes a heading or a point to look at. In the three modules the AI runs in, nothing else turns
  a unit: of the calls at `+0x10` (slot 4) and `+0x48` (slot 18, `SetNormAngle`) that may be on
  interface `0xa` (`analysis/slotcalls.py 0xa 4`, `0xa 18`), `Wizard.dll` has its one, `ai.dll`
  none, and of `Behavior.dll`'s 14 at `+0x10` ten take their object in `ecx`, push three words or
  pass a value in a register, and are no spin, and four are a network mirror's motion (`0x1001fc00`, reached from `MBehaviour`
  slot 7, `0x1000cad0`, only for a behaviour with bit `0x10` of `+0xa04`, `bMirror`); none at
  `+0x48`. Outside them the calls that may be on it are the player's input rows
  (`World3D.dll:0x1000fb40`), the gun's shot on the round it spawns (`Control.dll:0x1002a59a`),
  set-up and draw code, and `iron3d.dll`'s game-message callback (`0x1005fa50`), which turns nothing
  (*read* 2026-12-18, the next point). The turret lock, which brings a
  hull round under its turret, is a driven unit's alone
  ([30-turrets](../../30-turrets/evidence.md#the-hull-follows-the-turret)).
- **The game-message callback calls neither slot** (*read* 2026-12-18). `slotcalls.py` charges it
  with 14 calls at `+0x10` and 5 at `+0x48`, because its coverage runs the routine on into the
  next, which nothing calls directly. Read whole, `0x1005fa50`–`0x100608f0` switches on its second
  argument, 0 to 14 (the table `0x10060804`), and its own calls at those offsets are:
  - the five at `+0x48` (`0x1005fb1f`, `0x1005fb82`, `0x1005fde0`, `0x1005ff99`, `0x100600d5`),
    each on what `services.dll`'s `getNetManager` answers (`0x100cd036`), in the network cases 4,
    6, 7, 10 and 12;
  - three at `+0x10`: the new owner's SuperAI's slot 4, event 2 for a building (`0x10060418`) and
    event 1 for a unit (`0x1006058d`), and the landscape's `AttachChild` with −1 for a parentless
    unit (`0x1006045a`), all in case 1, an object come into the world, which a load and the
    world's own adds send (`World3D.dll:0x100082ed`, `0x100087c4`, `0x100094c3`, `0x1000974a`,
    `0x1000a139`).

  The other 11 at `+0x10` lie in `0x100608f0`, the interface pass, a callback the game pushes
  for its draws: render-state reads and the GUI server's black box. The callback's one query for
  interface `0xa` (`0x100604c4`) is that same parentless unit's, and it calls slots 12 and 8 on
  it, the matrix with its rotation copied unchanged and 12 m over the surface under it
  ([17-saves](../../17-saves/)). Case 2, an object gone, drops records and strikes it off the target
  lists, and case 14, the editor's select, hands a target to turrets through interface `0x202`
  (`0x10091a80`): no case turns a body. The control is the same tool asked the same: it finds
  the Wizard's spin at `+0x10` on the interface it keeps at `+0x5c` (`Wizard.dll:0x10003883`).
- **Where an animal's attack walks** (`0x10027f80`). Against a unit, its target's place less the
  direction to it × 50 to 100 and up to 80 to either side, as any attacker's; but an animal
  (type bit `0x20000000`) draws first, and under 0.3 of `rand()` ÷ 32767 takes **the target's
  place itself** (`0x100281c8`–`0x100281f4`). It picks again every 5 to 10 s while it fights
  and every 4 to 8 s while it nears (`0x10027091`–`0x100270c0`, `Attack_Nearing_ChangeTrajectory`
  not doubled), where any other unit's two are 8 to 16
  ([31-packages](../../31-packages/evidence/tasks.md#the-attack-tick-by-tick)).
- **It shoots only while it walks, and only at what it faces.** The fire control does nothing for
  an animal whose walker is idle (`0x10024069`), and lets its gun fire only with its body within
  31.8° of its target across the ground (`0x10024f3f`,
  [29-weapons](../../29-weapons/evidence/ai-fire.md#how-the-ai-fires)). An order given while it faced its
  target stays on its gun, whose gate a spider's guided round holds to 45.8° of the barrel, and that is what
  a recording shows of it
  ([29-weapons](../../29-weapons/evidence/ai-fire.md#an-animals-body)).

So an animal that fights from afar flies toward its target, its body within the angle that its
point's 80 m aside makes, and its round, leaving along the barrel, goes that way at the target's
height. Within about 100 m its points fall beside it or behind it, three picks in ten excepted,
and it holds its spit while it faces away. The tushkan, the bird and the medusa aim nothing across the
ground but by walking.

*Measured on openparkan's engine* (2026-12-28): C01 M02's medusa, shot from 120 m over eight draws, spits 0 to 12 times
in the attack that follows, 50 in all, every round along its barrel and across the ground a median 13° off the hero.
Four of the 50 are more than 32° off, 41° to 106°, and each left within 0.6 s of its facing him: an order waits out the
gun's interval while the body turns on (`c01_m02s_medusa_spits_along_its_barrel_where_its_walk_has_turned_it`).

## Mission 03, *The Field Base*, end to end

Status: *derived*.

`CAMPAIGN.00/Mission.03` on Tut_3. The hero captures a generator and a bunker,
has the builder put up a mine, builds four warbots and destroys the enemy
patrol that comes for the base. The mechanics it leans on have their own pages:
- taking a building by its pod
  ([27-ownership](../../27-ownership/evidence.md#capture)) and walking in through its
  doors ([24-motion](../../24-motion/evidence/buildings.md#walking-into-a-building));
- building a building ([32-builder](../../32-builder/));
- the factory and the designer ([36-factory](../../36-factory/), [37-designer](../../37-designer/));
- command mode, which the bunker opens, and its commander panel
  ([40-command-mode](../../40-command-mode/), [41-commander](../../41-commander/)).

This section is the mission as its files and its script drive it.

### What the mission places

Status: *measured*.

| clan | index | type | minds | script | base |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 7 | `tut3_pl2` | (521, 978) |
| `Enm` | 1 | 2, enemy | 5 | `tut3_en` | (1458, 1550) |
| `Ntrl` | 2 | 3, neutral | 5 | `tut3_nt` | (1075, 900) |

`Plr` and `Enm` are hostile to each other both ways; `Ntrl` is neutral to
both, and both to it.

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the hero, `tut3_p.dat` | `Plr` | (461.2, 694.6) |
| 6 | the builder, `tut3_b.dat` (SWB-2, a wheeled S-31 with a builder's beam) | `Plr` | (1106.6, 914.4) |
| 7 | the transport, `tut3_t.dat` (SWT-3, the same chassis) | `Plr` | (1032.5, 836.8) |
| 3, 4, 5 | the enemy patrol, `tut3_f1`–`f3.dat`: three S-2f flyers: an autocannon, a laser, and two flame throwers | `Enm` | about (1860, 1885), on the plateau at z 250 |
| `CLASS_BUILDING`\|1 | the Small Warehouse, `sstore01.dat` (`fr_l_store`) | `Plr` | (619.4, 805.3) |
| `CLASS_BUILDING`\|5 | the Large Factory, `lplant01.dat` | `Plr` | (1192.2, 612.3) |
| `CLASS_BUILDING`\|7 | the Small Generator, `gener01.dat` (`fr_l_gener`) | `Ntrl` | (651.8, 1051.2) |
| `CLASS_BUILDING`\|4 | the Small Bunker, `sbunk01.dat` (`fr_l_bunker`) | `Ntrl` | (1260.9, 813.9) |

There is no scenery.

- **One mineral lode**, at (1026.1, 942.7), already marked found. It is 85 m from
  the builder, where the briefing's "fiery plume" stands.
- **The player's minds.** The hero, the builder and the transport take three of
  the seven, so **exactly four bots can be built**
  ([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).
- **The prebuilt designs.** `mission.cfg`'s `prebuild` object names
  `tut3_p1.dat` and `tut3_p2.dat`. They are warriors (`Type 0x1008000`) in
  `UNITS\UNITS\PREBLD\`: a walking S-12w with two autocannons, and a wheeled
  S-31 with two guided missile launchers. On a fresh mission start (the
  parameter block's `+0x154` is 1,
  [21-briefing](../../21-briefing/evidence.md#when-it-runs)),
  the designer's holder loads each `model` key's file into the list of recent
  projects (`iron3d.dll:0x10055a29` → `0x1004dd70`; path
  `units\units\prebld\`, five at most, *read*). The factory screen lists them
  from the first time it opens
  ([36-factory](../../36-factory/evidence.md#the-factory-panel)).

**Routes** (x and y extents, rounded):

| route | spans | holds |
|---|---|---|
| 0 | a square about the hero's start, corners 7.1–8.7 m away | the hero |
| 1 | x 436–731, y 620–884 | the Small Warehouse |
| 2 | x 561–782, y 932–1196 | the Small Generator |
| 3 | x 889–1138, y 868–1154 | the lode |
| 4 | x 1079–1129, y 881–940 | the builder |
| 5 | x 995–1079, y 788–877 | the transport |
| 6 | x 1085–1420, y 649–946 | the Small Bunker |

### What the scripts ask

Status: *read*, and *measured*.

**`tut3_pl2`** calls functions 15, 19, 30, 31, 32, 34 and 52. `Init` counts
the player's robots into `df5`, then sets `df5 = df5 + 4` and `df6 = df5 − 3`.
The count is 3 (*derived*: the recording plays message 21 with the first bot
built and objective 3 with the fourth, below). So **`df6` is 4 and `df5` is 7**.

**The route tests** are Mission 01's latch on the hero's id 1. A message plays
on a run that finds the hero in a route after a run that found it in none.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | 10 | `T03_I01` welcome; find the generator, north-north-east |
| the hero in route 1 | 15 | `T03_H01` the Warehouse |
| the hero in route 2 | 19 | `T03_H05` the Power Generator |
| the hero in route 3 | 18 | `T03_H04` lodes |
| the hero in route 4 | 17 | `T03_H03` the Builder |
| the hero in route 5 | 16 | `T03_H02` the Transport |
| the hero in route 6 | 23 | `T03_H061` bunkers, the base's headquarters and command mode |

**The count tests**, each held by its own `df` flag:

| run finds | then | messages say |
|---|---|---|
| function 52 of `CLASS_BUILDING`\|7, the generator, = 0 | objective 0, then 11 | `T03_I02` the base has energy; the generator's repair facilities |
| function 52 of `CLASS_BUILDING`\|4, the bunker, = 0 | objective 1, then 24 and 12 | `T03_H062` the bunker's camera; `T03_I03` order the builder to build a mine |
| function 34 of `BUILDING_MINE` = 1 | objective 2, then 13 and 25 | `T03_I04` the mine works slowly; `T03_H09` transporting minerals |
| `Plr` robots ≥ `df6`, 4 | 21 | `T03_H07` controlling warbots in command mode |
| `Plr` robots ≥ `df5`, 7 | objective 3, then 14, then the patrol's orders | `T03_I05` you'll need your army to defend the base |
| `Enm` robots = 0 | objective 4 | — |

- **Either building answering `ERROR`** sends `SYSTEM_MESSAGE` with
  `MISSION_FAILED`. As on Mission 02 it cannot happen in play
  ([above](#what-the-scripts-ask)).
- **Messages 0–9** (`T03_T01`…`T03_T10`) are the briefing's lines. There is no
  message 20.
- **Message 22**, `T03_H08`, is about placing a building: the model, `<` and
  `>` to turn it, red and green. The script never asks for it. `iron3d.dll`
  asks for it itself, when a build command puts the building's full-size model
  under the cursor. That starter (`0x10057f00`, called from the command
  execution at `0x10079eda`) ends by asking for 22 while the game's byte
  `+0xe6` is set (`0x10058013`), the same gate as Mission 02's message 100.
- **The objectives** are `mission.cfg`'s five primary ones, with no bonus. The
  script completes 0 to 4, so the run that completes the fifth wins.

**The patrol's orders** (function 15, all `INSERT_ORDER_REPLACE` and
`ORDER_ROBOT_PATROL` by place, with the four floats `fSuccess`…`fIndependence`
at their `varset.var` 0.5):

| id | place | lies in |
|---|---|---|
| 3 | (1124, 783) | route 6, 140 m west of the bunker |
| 4 | (606, 993) | route 2, 74 m from the generator |
| 5 | (1124, 783) | route 6 |

A patrol of a place picks a new point within 60 of it every 20 to 30 s, and
fights what it meets
([31-packages](../../31-packages/evidence/orders.md#what-each-package-does)). The flyers
start 1,325 and 1,549 m away.

**`tut3_en`'s `Init`** calls function 0, a stub that leaves 1
(`ai.dll:0x10008049`). It then gives ids 3, 4 and 5 `ORDER_ROBOT_SHUTDOWN`,
replacing. A shut-down unit's fire control asks for no target, and its task
lets no engagement through
([31-packages](../../31-packages/evidence/reactions.md#the-fire-control)), so **the patrol waits
on its plateau until the player's fourth bot sends it**. `tut3_nt` calls only
function 19.

### When a building counts

**Function 34 counts a type exactly** (`ai.dll:0x10009c30`, *read*). It walks
the running SuperAI's own unit list (`+0x8c`). It counts the entries whose type
equals the argument and whose logical id is set (`0x10009cbb`, `0x10009cd2`).
**A building is on that list.** SuperAI slot 4's event 2 (`0x10001880`) files
it, and also counts it by type, a mine at `+0x3e0` (`0x10001974`), a count nothing
lowers and function 11 reads
([15-behaviour](../../15-behaviour/evidence/functions.md#function-11s-two-bars)). "= 1"
is exact, so a second mine before the handler's next run would miss the test
(*derived*).

**A builder's building is filed as it is made** (*read*, with a search). Only
`iron3d.dll` reads the level's clan table at `+0x774`, where each clan's SuperAI is
kept; the same sweep over the other twelve modules finds nothing. Of its reads, those
followed by a call through slot 4 are:

| site | event | what sends it |
|---|---:|---|
| `0x10032ffa` | 2 | a capture: the object's new clan (`0x10032fd0`), the control |
| `0x10033d01` | 2 | the loader's building creation (`0x10033cb0`), in single play (`0x100a40ee`) |
| `0x10060418` | 2 | game message 1 for a class-3 id, a building just added to the game — but not in single play with the parameter block's `+0x154` set, as it is on a fresh start ([21-briefing](../../21-briefing/evidence.md#when-it-runs)) |
| `0x100333f6` | 2 | a building record's first pass through the game frame (`0x10033020`, once, behind its byte `+0xa4`) |
| `0x10077511` | 1 | a placed unit's record at the load |
| `0x1006058d` | 1 | game message 1 for a class-4 id, but not with the parameter block's `+0x154` set outside a network game (`0x10060538`–`0x1006054a`), as on a fresh single-player start: so a unit the world gives back at a load, and any in a network game ([15-behaviour](../../15-behaviour/evidence/functions.md#after-a-load-the-counts-start-again-from-what-stands)) |
| `0x100334f5`, `0x1007204d` | 1 | a building's message-2 handler (`0x10033490`); and the hero's Enter taking a neutral unit (`0x10071cd0`), which files it with the player's clan ([What takes an object off](objectives.md#what-takes-an-object-off-the-clans-own-takt)) |
| `0x1003d560` | 1 | the console's `create`, the unit it has just made ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)) |
| `0x1003dad8` | 2 | the console's `bcreate`, the building it has just made |

A sweep of all 17
reads of `+0x774` in `iron3d.dll`, each followed up to 30 instructions to a
call through `+0x10`, finds these ten and no more. The eight before the console's
two are the control.

A builder's building comes through the third and fourth. `CreateObjectFromScheme`
hands the new object to `World3D.dll`'s `AddObjectToGame`, which ends by sending the
game message 1 with its id (`World3D.dll:0x100082ea`); the class-3 case makes the
building's record and puts it on the level's building list (`0x1007d960`), and in a
fresh single-player mission leaves the filing to that record's first step, which the
game frame runs for every record on the list (`0x1005eaa0` → `0x1007db30`). So the
building is on its clan's list, and counted by type, **from the frame after it is
made**, 40 s before it is finished
([32-builder](../../32-builder/evidence.md#building-a-building-tick-by-tick)). The
recording agrees: the mine appears between 194.5 and 195.0 s and objective 2 is
reported at 196 s, 40 s before the mine stands at 236 s.

### Seen in a recording

Timings come from a 30 fps recording of the mission, played through at
960 × 720. Each line is the first frame that shows it, sampled every 2 s, or
more finely where a time is given to a tenth.

| time | what |
|---|---|
| 0–81 s | the briefing: 26 waypoints, 81.5 s of camera |
| 82–88 s | the objectives screen: five objectives, each "in progress" |
| 90 s | the cockpit, `T03_I01` up (route 0) |
| 94 s | `T03_H01`, route 1, passing the Small Warehouse |
| 110 s | `T03_H05`, route 2, at the generator |
| 116 s | "Building is captured": the generator, from its pod inside |
| 118 s | objective 0, `T03_I02` |
| 142–160 s | the hero walks straight from the lode toward the bunker, heading 339.5°, at 14.1 m/s: in route 3 from about 142 s to 149.4 s, then in none until route 6 at about 160.4 s, passing 8 m north of route 4 and 21 m south of route 5 (the radar, below) |
| 144 s | `T03_H04`, route 3; the lode's pillar of fire stands beside the transport |
| 164 s | `T03_H061`, route 6, at the bunker's forecourt; on the ramp's top at about 166.1 s |
| 166.93 s | the laser strikes the bunker's closed door; its top edge drops from 167.23 s, the hero reaches it at 168.4 s, and is in the corridor by 171.5 s ([24-motion](../../24-motion/evidence/buildings.md#a-shot-opens-a-door)) |
| 178 s | "Building is captured": the bunker; the view is command mode's camera over the bunker's roof, with the icon column and the Energy row |
| 180 s | objective 1, `T03_I03`; `T03_H062` was asked first and is not seen |
| 182 s | `T03_H08`, message 22, as Build Mine is chosen on the Builders page; the model is red at 184 s and green at 186 s |
| 186–192 s | the builder "(building)" |
| 194 s | the Transports page: Transport minerals |
| 196 s | objective 2, `T03_H09`; the builder "(no order)"; the Ore row appears |
| 204–230 s | the builder "(escaping)"; cyan sparks on the ground at the lode, no building standing |
| 212 s | the warbot designer |
| 232 s | a blue construction sphere at the lode |
| 236 s | the Small Mine stands |
| 240 s | the Factory page with a warrior project |
| 288 s | `T03_H07`, message 21: the first bot built |
| 334 s | objective 3, `T03_I05`: the fourth |
| 396–416 s | the patrol's marks cross the satellite map toward the base |
| 418–428 s | the fight at the base |
| 429 s | "MISSION COMPLETE !" over the sky, the command panel gone |
| 432 s | the campaign menu, *The Field Base* done |

What follows from it:

- **The mine counts from its creation.** The builder reached the lode about
  190 s: it starts 85 m away and drives at 82 km/h once the order is given at
  about 185 s. The count took the mine by 196 s, while the building was seen
  standing only at 236 s. Its construction sphere runs in between
  ([32-builder](../../32-builder/evidence.md#the-construction-sphere)).
- **Neither `T03_H03` nor `T03_H02` is seen, because the hero never stands in
  route 4 or 5** (*measured*). Nothing else gates them: each is the route test
  on the hero's id with the latch, and no objective, flag or earlier message is
  asked ([What the scripts ask](#what-the-scripts-ask-1)); a
  message asked for behind another is queued, never dropped
  ([Messages](objectives.md#messages)). Route 4 is a quadrilateral about
  50 by 60 m round the builder, route 5 one about 85 by 90 m round the transport,
  and they touch neither route 3 nor route 6. The radar puts the hero on a
  straight line between them:
  - **How.** The radar draws each contact 60 × d ÷ R from its centre, R the 250
    under the disc, `tut3_p.dat`'s radar range, turned by the north mark's angle
    ([35-hud](../../35-hud/evidence/cockpit.md#the-radar)); the transport and the
    builder stand still until 185 s, so each of their two marks gives a fix for
    the hero. Over 143.5–158.5 s at 0.25 s steps, 41 frames give both fixes within
    6 m of each other; their mean fits one line with 1.1 m of scatter about it,
    heading 339.5° at 14.1 m/s, the hero's 50 km/h.
  - **Where.** The line enters route 3 at about 142 s (the message at 144 s),
    leaves it at 149.4 s, and passes **8.2 m north of route 4's west corner and
    8.3 m north of its north corner** (the fixes 7.2 to 9.1 m off at 154.5–157 s)
    and **21.3 m south of route 5's south corner** (20.7 m at 152.25 s), into
    route 6 at about 160.4 s. The target panel agrees: the transport, 141 m off at
    144 s, comes no nearer than about 60 m at 152 s.
  - So between the lode and the bunker the only run that finds the hero in a
    route after one in none is route 6's, `T03_H061` at 164 s. Before, the hero
    comes to the lode from the generator in the west, and routes 4 and 5 lie
    east of route 3. After, the hero stays at the bunker's pod, in route 6: the command panel
    is up in every frame sampled 12 s apart from 180 s to 420 s.
- **The patrol took about 84 s** from its orders to the fight, and nothing is
  missing from it. The orders go out on the `Mission` run that completes
  objective 3, seen at 334 s: the three function-15 calls (nodes 120, 124 and
  128) follow `OBJECTIVE_COMPLETE` and message 14 in the same run. The fight
  starts at 418 s. The flyers fly at 0.8
  of their *live* top speed, 14.3 to 16.0 m/s, 15 m over the ground, and the
  satellite map shows them coming in at 12.7 and 14.2 m/s across the ground,
  within 4 to 6 s of that prediction; they meet the base's defence some 275 m
  short of (1124, 783)
  ([31-packages](../../31-packages/evidence/reactions.md#seen-in-a-recording)). The speed is the live
  one, not the chassis's authored 160 km/h.
- **The win came within 2 s of the last explosion**, the handler's period.

### For an engine

1. **Place the prebuilt designs** among the factory's recent projects at the
   start.
2. **Count robots after the placed units have joined** their clans, so `Init`
   reads 3, and objective 3 needs the four bots the minds allow.
3. **Answer function 34** by exact type over the clan's own list, counting a
   building from the moment it is created.
4. **Answer function 15 for any clan's unit**. Give `SHUTDOWN` (no fire, no
   engagement, no move) and `PATROL` of a place.
5. **Capture the generator and the bunker at their pods**
   ([27-ownership](../../27-ownership/evidence.md#the-zones-height-is-the-pod-nodes-parents-box)).
   The bunker's pod opens command mode.
6. **Ask for message 22** when a build command puts a building's model under the
   cursor.
7. **Win** when objectives 0–4 are complete. Fail on the hero's death.

## How a script's order is answered

Status: *read*, and *measured*.

### Function 15, and when its order lands

**Function 15 orders any clan's unit** (`ai.dll:0x10008054`, *read*).
- **Finding the unit.** It looks the id up through the clan areal map's slot 7,
  as function 52 does (`0x1000835e`). The object may be anyone's, so the
  player's script orders the enemy's patrol. With no object it answers 5
  (`0x10008376`).
- **The packet.** A `TARGET_BY_PLACE` target's two words become floats, x at the
  packet's `+0x10` and y at `+0x14` (`0x100083ea`). The four floats go to
  `+0x12c`.
- **Giving it.** The unit's slot 3, `MBehaviour::AddOrder`
  (`Behavior.dll:0x10004a90`), takes the packet and the insert mode
  (`0x100086d4`), and **the answer is what it returns**: 1 for anything but 0,
  0 for 0 (`0x100086d7`–`0x100086f0`).

**Function 15's answer, and when the order lands** — *read*, and *measured*.
The handler clears the result to 0 (`0x1000808f`) and leaves it there, without
reading an operand, for a SuperAI started as the local player's whose clan is
not 0 (`0x1000809c`). Then:

| answer | when | where |
|---:|---|---|
| 5 | no object answers the id | `0x10008376` |
| 0 | a build by name whose design store finds no design, and no order is given | `0x10008692` |
| 0 | `AddOrder` refuses | `0x100086e1` |
| 1 | `AddOrder` takes it | `0x100086f0` |

**The order reaches the unit inside the call**, not after the handler: the
handler calls `AddOrder` and reads its answer before it returns. `AddOrder`
refuses a unit that is not a building and has lost its leave to be ordered,
behaviour flag `0x800` (`0x10004b1f`–`0x10004b48`,
[24-motion](../../24-motion/evidence/speed.md#flag-0x800-is-the-units-leave-to-be-ordered)),
and before that a **Tiny Tower**, whatever its flag
([below](#addorders-float-test-refuses-a-tiny-tower)). Otherwise it hands the order to
`MBehaviour::MakeNewOrder` (slot 28, `0x10004b5a`) and returns its answer. An
order that replaces the list, goes to its start, or is its only entry is
started there and then, so a start that fails — a factory's build with no free
mind, a scheme that will not open, a chassis too big, a part not researched —
answers 0; one queued behind another answers 1 and fails, if it does, when it
comes up ([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).
A build that starts holds its mind from that moment, and function 49 counts the
free entries each time it is asked (`ai.dll:0x1000db7e`), so it answers one fewer
for the rest of the run.

*Measured*, over the 58 scripts: **236 calls of function 15, 21 of which keep
the answer, and all 21 test it**, in 9 scripts. The 85 calls of function 28 keep
none.

| what is ordered | calls | the test | on a refusal |
|---|---:|---|---|
| `ORDER_BUILDING_CONSTRUCT`, to the end of a factory's list, in `PBM_ROBOT_NEEDED_Start` | 9 | `!= 1` on 8, `== 0` on `c1m3e` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_CAPTURE`, replacing, in `PBM_BUILDING_CAPTURE_Start` | 6 | `!= 1` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_BUILD`, replacing, in `PBM_BUILDING_NEEDED_Start` (`c4m2e2`, `scream`) | 2 | `!= 1` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_ATTACK` on the player's buildings, `c3m2e2`'s two raids | 4 | `!= 0` on the first, `== 1` on the second's three | no message |

So 5, *no such unit*, reads as a refusal everywhere but two places: `c1m3e`'s
`== 0` takes it for an order given, and the first raid's `!= 0` plays its
warning, message 0, for a raider that is no longer there
([The Convoy's two raids](#the-convoys-two-raids)).

### `AddOrder`'s float test refuses a Tiny Tower

Status: *read*, and *measured*.

`AddOrder` (`Behavior.dll:0x10004a90`) makes three tests before the leave to be
ordered, and a unit that fails the third is refused there, `AddOrder`
answering 0 without reaching `MakeNewOrder`:

1. a building, its Type carrying `0x80000000` through slot 14, skips the float
   test (`0x10004aa7`–`0x10004ab1`), and the leave's test lets it by on the same
   Type (`0x10004b37`);
2. the behaviour's item manager, `+0x68`, is asked for interface `0x204`, the
   device manager (`0x10004ac3`–`0x10004ad9`), and an animal, Type exactly
   `0x20000000` (`0x10004ae8`), skips the test;
3. the device manager's slot 4, the figure getter, is asked for **id 2, the
   batteries' capacity** (`0x10004aef`–`0x10004b04`), and an answer of **0 or
   less** refuses the order (`0x10004b06`–`0x10004b1c`: `test ah, 0x41` takes
   below and equal alike; an unordered answer passes).

Id 2 answers a capacity below 0 the moment its walk meets one, and otherwise
the sum only when it is above 0 (`Control.dll:0x1002b519`, `0x1002b541`), so
the test refuses **a unit carrying a battery of negative capacity** — every
one shipped is −1, the battery a generator's and a bunker's are never drained
by ([23-economy](../../23-economy/evidence/power.md#a-battery-no-capacity-holds)).
The animals carry it too, which is what step 2 lets through. Among robots that
is the **Tiny Tower**: *measured*, 17 of the 374 robot designs under `UNITS`,
every one on the Small Tower chassis `R_B_06`, and **28 of the 267 robots the
missions place** — 2 on C01 M03, 2 on C02 M02, 4 on C03 M01, 3 on C03 M03, 7
on C03 M04, 4 on C04 M02 and 6 on Multi.05, each its mission's enemy's or, on
Multi.05, the neutral clan's ([35-hud](../../35-hud/evidence/target-panel.md#name-and-status)).

`R_B_06` is one of the three chassis that can never carry the leave to be
ordered ([24-motion](../../24-motion/evidence/speed.md#flag-0x800-is-the-units-leave-to-be-ordered)),
so the flag would refuse a Tiny Tower too — but only once its first unit takt has
cleared the bit its constructor sets (`0x10003c95`, `0xff8`). The float test
refuses it from the start, `Init`'s orders included.

*Measured*, against the scripts that could reach one: of the 72 calls of
function 15 in the clans' scripts of the seven missions that place a Tiny
Tower, **54 name a literal logical id, and none is a Tiny Tower's**; the other
18 name what functions 13 and 14 pick — a factory, a transport, a builder, or a
capturer of size class 1 or 2, where a Tiny Tower is 4. What does reach them is
function 28: a group function 25 fills with battle units, Type `0x1008000`, which
a Tiny Tower is, in `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1` (8, 9, 2 and 4
calls). There each Tiny Tower refuses and stays where it stands, and function
28 answers 0, which none of its 85 calls keeps.

The engine judges the float test at the call, and hands a refused order
nowhere. From the call on it holds the order at the head of the unit's list as
`MakeNewOrder` leaves it — replacing, at the start, or into an empty list —
so a second order to the same unit in the same run is judged against the first:
a second build to an idle factory is queued behind the first and answers 1
without a mind, as the game's does. It still hands the order to the unit's tasks after the
progression's tick, nothing in the world moving between, so no script can tell.
It answers 5 and the gate as read, and judges at the call an idle factory's build
with no free mind, which then holds one, a task that will not take its target,
and any order but 18 to a building whose sphere runs; a unit that has lost its
leave is refused too, and a factory refusing the design it draws still answers 1
([engine/STAND-INS.md](../../../engine/STAND-INS.md#read-since-the-stand-in-was-written)).

### What refuses a living unit its order

*Read* 2026-12-18. Function 15 hands its packet to
what the clan areal map's slot 7 answers for the id and writes 1 where that object's slot 3 takes
it, 0 where it refuses, and 5 where no object answers (`ai.dll:0x100086d4`–`0x100086f0`,
`0x10008376`). Slot 3 is `MBehaviour::AddOrder` (`Behavior.dll:0x10004a90`), which answers 0 for a
unit that is not a building on two tests of its own, and otherwise what `MakeNewOrder` answers
(`0x10004b5a`):

- the float test: an animal excepted, batteries whose capacity, the device manager's id 2, reads
  0 or less (`0x10004aef`–`0x10004b15`), which only the Tiny Towers carry;
- the leave to be ordered, flag `0x800`, clear (`0x10004b25`), which the unit's takt clears once its
  live forward top speed is under 0.5 m/s or not above its triple 2's;
- `MakeNewOrder` refusing in the editor, for a network mirror, before the unit's init, or where its
  task list will not insert or start the order (`0x10004312`–`0x10004345`, *"Incorrect Order
  parameter"*); and refusing a builder that has begun an upgrade every order until it is done
  (`0x100044ef`–`0x1000452d`,
  [32-builder](../../32-builder/evidence.md#upgrading-a-building)).

## Mission 04, *Teleport*, end to end

Status: *derived*.

`CAMPAIGN.00/Mission.04` on Tut_4, the last training mission. The steps:

1. The hero takes a neutral mobile HQ.
2. Its command mode sends the helicopter to capture the Large Factory and the
   Research Center.
3. The Research Center develops the missing turret, and the Factory builds a
   large flyer.
4. The hero takes the Main Teleport and goes through it.

The mechanics have their own pages:

- the hero's capture of a unit
  ([27-ownership](../../27-ownership/evidence.md#a-neutral-unit-is-taken-by-the-hero));
- an HQ's command view
  ([30-turrets](../../30-turrets/evidence.md#an-hq-unit-in-play),
  [40-command-mode](../../40-command-mode/));
- search and capture
  ([31-packages](../../31-packages/evidence/orders.md#what-each-package-does));
- the teleport
  ([27-ownership](../../27-ownership/evidence.md#the-main-teleport)).

This section is the mission as its files and its script drive it.

### What the mission places

Status: *measured*.

| clan | index | type | minds | script | base |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 3 | `tut4_pl2` | (817, 1044) |
| `Ntrl` | 1 | 3, neutral | 5 | `tut4_nt` | (886, 1018) |

`Plr` and `Ntrl` are neutral to each other both ways.

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the mobile HQ, `tut4_hq.dat`: a Large Wheel L-32 with the HQ turret HQL1 and two large flame throwers, "LWC-1 Comm. Center" | `Ntrl` | (422.5, 518.2), 65.7 m from the hero |
| 2 | the hero, `tut4_p.dat` | `Plr` | (483.2, 492.9) |
| 3 | the helicopter, `tut4_f1.dat`: a T-2 Tiny Helicopter with two tiny lasers, "TFW-2 Warrior" | `Plr` | (477.9, 530.6) |
| `CLASS_BUILDING`\|1 | the Main Teleport, `mtp_m_n1.dat` (`fr_m_mtp`) | `Ntrl` | (1153.7, 1265.9, 96.3) |
| `CLASS_BUILDING`\|2 | the Large Factory, `lplant01.dat` | `Ntrl` | (778.1, 990.4) |
| `CLASS_BUILDING`\|3 | the Research Center, `einst01.dat` | `Ntrl` | (959.6, 873.6) |
| `CLASS_BUILDING`\|5 | the Small Generator, `gener01.dat` | `Plr` | (449.5, 412.0) |

- **Scenery and lodes.** One tree stands on the map (`s_tree_58`), and there
  are no lodes.
- **The only generator** is the player's from the start. So the teleport's
  power rule, every generator the hero's clan's, holds as soon as the teleport
  is taken
  ([27-ownership](../../27-ownership/evidence.md#teleport-in-0x8000)).
- **Robots.** The player starts with 2, the hero and the helicopter, against 3
  minds.

**Routes** (x and y extents, rounded):

| route | spans | holds |
|---|---|---|
| 0 | a square about the hero's start, corners 14–16 m away | the hero |
| 1 | x 846–1341, y 1047–1508 | the Main Teleport |
| 2 | x 844–1048, y 762–977 | the Research Center |

### What the scripts ask

Status: *read*, and *measured*.

**`tut4_pl2`** calls functions 0, 19, 30, 31, 32 and 52; `tut4_nt` calls only
19.

- **`Init`** clears `df0`–`df4`, `df8` and `df9`, and sets
  `df5 = fn31(d0, CLASS_ROBOT) + 2`. With the placed units counted first, as on
  Mission 03, that is 2 + 2 = **4**.
- **The route tests** are Mission 01's latch: a message plays on a run that
  finds its unit in a route after a run that found it in none. The hero's
  three tests share one latch (`dcl0`, `dcl1`); the helicopter's has its own
  (`df8`, `df9`).

| run finds | then | message says |
|---|---|---|
| the hero (id 2) in route 0 | 9 | `T04_I01` welcome to the fourth sector; a mobile command center near here, "a Bunker on wheels" |
| the hero in route 1 | 17 | `T04_H03` the Planetary Teleport, "enter the force field located under the Teleport's arc" |
| the hero in route 2 | 16 | `T04_H02` the Field Research Center |
| the helicopter (id 3) in route 2 | 16 | the same |

With its own latch each of the two asks for message 16 as it comes in, so it plays for
the first and the second is told it is already in the history (*derived*; the engine's
test holds it, with the HQ and a built unit in the route asking for nothing).

**The ownership and count tests**, each held by its own `df` flag:

| run finds | then | messages say |
|---|---|---|
| function 52 of id 1, the HQ, = 0 | objective 0, then 10 and 15 | `T04_I02` press Enter to access command mode; `T04_H01` Enter inside the warbot opens command mode, Escape leaves it, and "the mobile command center's camera only moves in sync with the warbot" |
| function 52 of `CLASS_BUILDING`\|2, the Factory, = 0 | objective 1, then 11 | `T04_I03` the Factory lacks parts; the Research Center develops them |
| function 52 of `CLASS_BUILDING`\|3, the Research Center, = 0 | objective 2, then 12 | `T04_I04` "a suitable tower is the only thing that you still need"; look for the Teleport meanwhile |
| function 52 of `CLASS_BUILDING`\|1, the Teleport, = 0 | objective **4**, then 14 | `T04_I06` "dive under the Teleport arc and head on home" |
| `Plr` robots ≥ `df5`, 4 | objective **3**, then 13 | `T04_I05` "rush this thing over to your plateau" |

- **Any of the four answering `ERROR`** sends `MISSION_FAILED`. As on Missions
  02 and 03, that cannot happen in play: a destroyed object answers 65534.
- **`Hero_Teleported`** sends `SYSTEM_MESSAGE` with `MISSION_COMPLETE`. A hero
  at the teleport's out place raises it
  ([27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)).
- **Messages 0–8** (`T04_T01`…`T04_T09`) are the briefing's lines, and 15–17 set
  `info_system`.
- **Any robot is the fourth** (*derived*). Function 31 counts every Type with
  `CLASS_ROBOT`, so the large flyer the briefing asks for is not tested for.

**The objectives: six lines, and the script completes five.** `mission.cfg`
names `objective4` twice. The game keeps both lines
([Objectives](objectives.md#objectives-and-the-end-of-a-mission)):

| index | line | completed by |
|---:|---|---|
| 0 | 1. Capture the mobile HQ | the HQ's owner |
| 1 | 2. Find and capture the big Factory on the plateau | the Factory's owner |
| 2 | 3. Find and capture the Research Center | its owner |
| 3 | 4. Develop and build a large flying warbot | the robot count |
| 4 | 5. Find and capture the Teleport | the Teleport's owner |
| 5 | 6. Get to the Teleport and leave the training grounds | nothing |

**So the completion test never passes** (*derived*): objective 5 stays open.
The mission is won by `Hero_Teleported` alone, whatever else is done.

A reader that keeps one value per key lists five objectives. It puts "6. Get
to the Teleport…" at index 4. The Teleport's capture would then complete it,
and with 0–3 already done, the mission would be won at the capture, before the
hero goes through. The readers here keep every line.

**The minds.** `Plr` has 3. The hero and the helicopter take two, if each holds
one as on Mission 03
([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).
Once the HQ is taken, the recording's factory panel still shows **1 free**
(*seen*, below), and then 0 when the build starts. So of the hero, the
helicopter and the HQ, one holds no mind, and it is the **HQ**: every unit a
mission places takes a free entry as it is made, and the `Capture` that Enter
runs on a unit writes none
([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

### Seen in a recording

Timings come from a 30 fps recording of the mission, played through at
960 × 720. Each line is the first frame that shows it, sampled every 1 to
3 s, or more finely where a time is given to a tenth.

| time | what |
|---|---|
| 0–69.3 s | the briefing: 22 waypoints, 68.1 s of camera |
| 69.4 s | the objectives screen: **six** objectives, each "in progress" |
| 76.4 s | the cockpit beside the HQ. The hero starts 65.7 m from it, so the recording is cut here |
| 78.2 s | the HQ's cockpit, "LWC-1 Comm. Center (no order)": captured and boarded |
| 78.6 s | command mode's camera and the icon column; `T04_H01` |
| 83 s | the helicopter "(searching)" on the Battle units page |
| 175 s | "Building is captured": the Factory |
| 176 s | `T04_I03`, objective 1 |
| 236 s | `T04_H02`, route 2 |
| 255 s | "Building is captured": the Research Center |
| 256 s | `T04_I04`, objective 2 |
| 272–276 s | the objectives screen: 1–3 complete, 4–6 in progress |
| about 300–312 s | the Research Center's screen, then "Research complete" |
| 344–347 s | the Factory's screen with an "LFW-X Warrior", an L-2f flyer with no guns: free minds 1, then 0 and 1% as it starts |
| 399 s | `T04_H03`, route 1 |
| 408.6 s | `T04_I05`, objective 3: the fourth robot, 62 s after the build started |
| 410.4 s | "Building is captured": the Teleport |
| 411.0 s | `T04_I06`, objective 4 |
| 416.8 s | the teleport's chamber |
| 421.4 s | "MISSION COMPLETE !" over the chamber's field, the HUD gone |
| 428 s | the campaign menu, *Teleport* done |

What follows from it:

- **The recording's player does not fly.** The hero walks from the Research
  Center to the Teleport. The large flyer is built, but the hero never boards
  it.
- **The win follows `Hero_Teleported`**, 4.6 s after the hero reaches the
  chamber, with objective 5 still open.

### For an engine

1. **Keep a repeated `mission.cfg` key** in the objective lists, so Mission 04
   has six objectives.
2. **Count robots after the placed units have joined** their clans, so `Init`
   reads 2 and objective 3 needs a fourth robot.
3. **Leave a mind free** for the build after the HQ is taken; the recording
   shows one.
4. **Answer function 52** by owner for the HQ, the three buildings and the
   teleport. **Answer function 32** for the hero and the helicopter.
5. **Win only on `Hero_Teleported`**: the teleport's out place, reached through
   its in place once the player holds it
   ([27-ownership](../../27-ownership/evidence.md#for-an-engine)).

## Large flyers in the recordings

Status: *seen*, and *measured*.

### The briefing's route, piece by piece

(2026-12-13.) Mission 04's briefing sends the large
flyer to the HQ and the player aboard it up to the Teleport. The mission's recording walks
([Seen in a recording](#seen-in-a-recording-2)), so each piece is set beside the nearest thing a recording on hand has:

| piece | openparkan (*measured*) | the nearest recording (*seen*) |
|---|---|---|
| the build | the L-2f 60.0 s after the click | Mission 04's: its design without guns, 62 s from the 1% to `T04_I05`, the script's message |
| its flight to the HQ | routed there by its AI, 56 s over 690 m, 12.3 m/s on average: 8 to 89 m over the ground, 19 at the middle of its seconds | Part 3's on its Route, 312 m in 17.1 s, which the engine flies in 17.7 (2026-12-15, [below](#part-3s-route-timed)). Part 3's L-2f with the 4L1, *Ballen's Crossing*'s `23lfly1`, its command page reading 77 km/h (18:11), goes on Route ("[moving]", 18:21.5) and on Follow ("[following]", 19:00.5–19:03.5), and closes on the standing hero at 18.7 m/s, 47 to 33 m in 0.75 s from 19:02.75: at least 87% of its top speed. Smaller flyers its AI takes to a place: Part 6's small flying HQ SFC-26, 794 m in 51 s, 15.6 m/s against its box's 16.9, about 16 m over the ground (3468–3519 s); Mission 01's M-2f `tut1_mf1` on Seek and destroy, at least 18.6 m/s against its live top speed of 19.03 (228.5–236.5 s) |
| boarding it | one Enter, the hero 12 m under it and 9 off | Mission 02's, 249.3 s, on the ground; and C02 M02's LFW-2 at 19:03 of the let's play's Part 3, from 22 m under it |
| the climb, level flight and the descent | Mission 02's accepted design: 54 at 6.61 m a second, 48, and 24 at 6.61 on F alone | Mission 02's: 54 at 6.62, 48, and 24 at 6.6 ([24-motion](../../24-motion/evidence/ground.md#a-flyers-height)) |
| setting down and getting out | at less than 11 over the plateau | Mission 02's island, at altitude 11; Part 3 is refused over rough ground, "Risk area! Landing impossible.", 19:23; and *Foggy Island*'s L-2f with the 4L1 beside its Main Teleport, at (1720.3, 1640.3) on low ground, refused at altitude 34 and 13 km/h (Part 7, 15:44.5), its hero on foot by 15:45.5 and through the Teleport at 16:10 |

So the parts of the flight the player flies are as the recordings have them, on another
map.

### The turret, and the plateau from the air

Two more pieces of that route are in the recordings (2026-12-15, every recording on hand swept,
*seen*):

- **The L-2f with the Large Battle Turret 4L1 flies at its panel's figures.** Two let's-play
  players ride one: *Ballen's Crossing*'s `23lfly1` (Part 3, level 77 km/h, climbing 85,
  17:30–17:37) and *Foggy Island*'s neutral `3ffly1n`, taken by the hero's Enter (Part 7,
  level 42 at altitude 41 throughout 15:31.0–15:35.0, climbing 47 from 41 to 49 in 1.5 s).
  openparkan's engine flies both at those figures (*measured*: 77 and 85, 42 and 47). Mission
  04's own design, the same chassis and turret with no gun, is seen only in that mission's
  recording, in the designer, 45 / 20 t at 344.5 s, **68 km/h** (2026-12-15, *seen* and *measured*: each
  slot a mark up, the engine LEng3, and the designer's formula gives 67.9 and every box before
  it; in the box's font the 0 and the 8 differ by a
  stroke, and the glyph matches its 8 and not its 0,
  [16-research](../../16-research/evidence.md#mission-04s-tree)); it is never flown.
- **The Teleport's plateau from the air** is in the briefing of Mission 04's recording: waypoints 15–16
  at 45.5–49.5 s, the camera at (966, 1251, 164) and (1067, 1251, 134) looking at (1162.5,
  1256.6, 100), and 19–21 at 60.5–68.5 s, from (1304–1319, 1250, 146–151): the tower and the
  dome on their pad on a grassy hilltop.

Of the other two pieces, the one large flyer its AI takes to a place is found and timed, and the
engine flies it in the recording's time ([below](#part-3s-route-timed)); no bot is set down on a
plateau in any of them (2026-12-15, *measured*, the sweep that follows). Sheets 5 to 15 s apart
catch Mission 02's LFW-2 off its factory (235–245 s), Part 2's, Part 4's and Part 6's small
flyers, and Part 3's and Part 7's L-2f flyers, the control. *Dead City* (Part 9) and *The Last
Gate* (Part 10), swept every 10 s, are played on foot and in command mode, and Part 10's enemy
flyers come at the hero (2:00–3:20) and are never timed to a place.

### The sweep of every recording

Every recording on hand, one file after another: the twelve *Let's Play*
parts at every keyframe, 5.07 s apart (4.17 s in Part 7), **4,239 samples over 21,048 s**;
and the seven 960 × 720 recordings a frame every 2 s, **1,656 over 3,304 s**. Two bands of
each sample's game picture, at the recording's own size, were read by OCR: the top 46 %
between 10 and 70 % of its width, where the command pages, the squad list and the message
box print a unit's name and order; and the bottom 6 %, the target's panel and the own
unit's, the second read again alone. A unit's name is its size, chassis and class letters,
a dash and a number, so a flyer's is *T*, *S*, *M* or *L*, then *F*. Looked for: (1) a large
flyer's name, *LF·-n*, beside an order; (2) the own panel reading a flyer, and what it
reads next. **The controls are found**: Part 6's *SFC-26 Comm. Center \[moving\]* at
57:50.7–58:00.8, and Part 3's *LFW-2* from 17:18.7. Not read by it: the designer's box and
Mission 04's factory page, which stand outside the bands; Mission 04's *LFW-X* is there and
nowhere else, and is never flown.

- **Large flyers named: four recordings.** Part 3's *LFW-2*, *Ballen's Crossing*'s
  `23lfly1` (17:18.7–19:20.3); Part 7's, *Foggy Island*'s `3ffly1n`, the hero's target and
  then his own (13:52.8–15:41.1); Part 10's enemy *LFW-?*, the hero's target as it fights him
  on foot from close by (12:55.2–17:38.9, 20:46.4–20:51.5); and Mission 02's *LFW-2*, off its
  factory and then the player's own (3:54–5:40). Only Part 3's is given an order to a place.

### Part 3's Route, timed

**312 m in 17.1 s** (*seen*, and *measured* against the engine). The player lays it
on the Battle units page from 18:06, the flyer reading *\[escaping\]* until it reads
*\[moving\]* at 18:18. Its mark on the satellite map, read at 6 frames a second and put back
into the world by the map's rule
([35-hud](../../35-hud/evidence/screens.md#the-satellite-map), the side *L* 1996.1 m on map 23, so a map
pixel is 7.8 m), leaves (756.3, 1124.3) at 1096.3 s and stands on the route's first point,
(905.7, 1398.8), from 1113.4 s: **312 m in 17.1 s**, 18.3 m/s, each end to a map pixel and
a sixth of a second. Its middle 172 m take 9.0 s, 19.1 m/s, against its 77 km/h of 21.4.
It waits there 4.2 s and flies on to (1055.1, 1439.1), 155 m in 11 s, until the hero's
*Follow me* brings it back. openparkan's go flies the same leg, from a hover 10 m up, in
**17.7 s**, the middle in **8.9 s**, and in 17.9 and 8.95 on a computer on for 12 hours, as this player's was
([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single); one run, 2026-12-28)
(`ballens_crossings_l_2f_flies_its_routes_first_leg_in_the_recordings_time`). So a large
flyer under its AI goes to a place at the recording's pace. The engine's 56 s over 690 m
are for Mission 04's flyer as its test builds it, the chassis and the turret with their
default parts, 58 km/h in the designer's box. The 68 km/h above is the same design after
the recording's player has tuned every slot
([16-research](../../16-research/evidence.md#mission-04s-tree)).

### The same Route past the enemy

**Shot down, not stopped** (*measured* on openparkan's
engine, 2026-12-18, each piece the read's). The test named above hands clan 1's units to the
player, as the recording's player had fought them by 18:06. Left in place, the L-2f's go
walks on every frame until, 14.0 s after the order, it is destroyed 117.5 m short of the
route's first point; it then stands where it died until it is deleted, which a trace of its
place reads as a stop. Three of clan 1's warbots, on a patrol that takes them past the
route's start (two `23mwhl1e` and a `23mwlk1e`, radars of 350, `bl_m_01` of 749 a shot),
empty the two shield sectors that face them while it hovers and climbs, and take 493 of
node 0's 1,500 some 7 s after the order. The route's first point stands 100 and 101 m from the mission's two
`23tower`s, each a radar of 350 and a homing `fm_h_01` of 2,500, range 700. They fire
at 10.7 and 10.8 s, from 266 and 278 m, and the first missile lands at 14.0 s on an
emptied sector, through it, and takes the 1,236 left in node 0
(`ballens_crossings_l_2f_on_its_route_past_the_enemy_is_shot_down_by_a_towers_missile`).
Those figures are of the engine's run of 2026-12-18. With the Wizard's dt the state step its
machine last began, as read
([24-motion](../../24-motion/evidence/driving.md#how-the-ai-drives-a-machine)), the same
patrol and the same towers bring the flyer down at 17.3 s, 45.2 m short; the
test holds it between 30 and 140 m. Each step is the read's: a go answers 0 to an engagement, so the flyer does not turn on
them. A patrol does take up a hostile, within its own ground, and a tower, which stands in
a stop, has its guns on the nearest hostile unit within 500
([31-packages](../../31-packages/evidence/reactions.md#a-unit-that-cannot-move)). **So the game's, as
read, would be shot down too.** Not seen: no recording on hand flies a unit past those
units unfought.

### Set down: on no plateau

**Twelve flights ended on foot, none on raised ground.** The own panel reads a flyer in 41 stretches in seven
recordings (Part 2 9, Part 3 2, Part 4 4, Part 6 8, Part 6.5 16, Part 7 1, Mission 02 1).
Twelve are followed within a minute by the panel reading the hero. Ten of those are the
player coming back to the hero from a unit driven from afar: the hero stands in a building
or by the HQ, nowhere near the flyer (*seen*, each looked at). The other two are the two
set-downs already known, which are the control: Mission 02's on its island, which no
walker reaches either but which lies at the lake's surface (z 150 to 151.7), and Part 7's,
its hero out on the low ground beside *Foggy Island*'s Main Teleport. Part 3's last flight
is refused, *"Risk area! Landing impossible."*, at 19:23. No recording on hand sets a bot
down on raised ground, which is what Mission 04's plateau is; the engine's set-down there,
at less than 11 m over it, stands on Mission 02's island alone.

## The Convoy's two raids

Status: *read*, and *measured*.

C03 Mission 02, *The Convoy*, is the first campaign mission whose enemy does
something on a clock rather than in answer to the player, and it is the plainest
case of what a clan's takt is for.

Six clans: the player is clan 0 (`c3m2p`), and two enemies hold the rest of the
map, `Enm1` (clan 1, `c3m2e`) and `Enm2` (clan 2, `c3m2e2`). Neither enemy
script has a node in its `Mission` handler — the frame would not run it for them
anyway — and both work out of `Problems0`, which runs from each clan's own
takt. The player holds three buildings — a Small Bunker
(`sbunk02`, logical id `0x80000001`, type `BUILDING_BUNKER_SMALL`), a generator
and a factory — and they are what `Enm2` comes for.

### The timers and the two raids

**`c3m2e2`'s `Init` starts three timers** (`uv run openparkan behaviour c3m2e2
Init`), each `fn59` of a delay against the clan's seconds clock:

| variable | delay, s | what it drives |
|---|---|---|
| `dTime0` | 900 − 400 × `fDifficulty` | a `PBM_BUILDING_CAPTURE` on an enemy building |
| `dTime1` | 622 − 300 × `fDifficulty` | the first raid |
| `dTime2` | 1120 − 400 × `fDifficulty` | the second |

`Init` also reserves three units from the problem system with `fn51` — 15, 14
and 8 — so no problem can take them away from what it has in mind for them, and
sends 8 out on patrol to (893, 146).

**The player's own script sets the large spider on him, but not on the easy level** (`c3m2p`; *read*
2026-12-28). `Init` keeps unit 12, the spider, still, and once the hero is in route 1 `Mission` orders it to
attack him, `ORDER_ROBOT_ATTACK`. Where `fDifficulty` is 0 the next line puts an `ORDER_ROBOT_PATROL` of 20 m about
(316, 996) in that order's place. "Part 6" and "Part 6.5" are both on that level
([29-weapons](../../29-weapons/evidence/ai-fire.md#parts-6-and-65-looked-through)).

**Each raid is one `fn60` behind a latch.** The first, at `dTime1`:

```
26  dTemp = fn60(dTime1)
27  if dTemp == d1
28    if df0 == d0
29      df0 = 1
30      fTemp = 100
31      dX = fn71(fTemp, BUILDING_BUNKER_SMALL, fTemp3)
32      if dX == ERROR
33        dX = fn71(fTemp, BUILDING_PLANT, fTemp3)
34      end
35      dT = 15
36      dT1 = fn15(dT, ORDER_ROBOT_ATTACK, INSERT_ORDER_REPLACE, …, TARGET_BY_LOGIC_ID, dX)
37      if dT1 != d0
38        fn30(MESSAGE_INFO, d0)
```

`fn71` asks for the enemy's least defended object of **exactly**
`BUILDING_BUNKER_SMALL`, scoring each by the strength standing within 100 of it
([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-functions-do)); the player's bunker is
the only one in the mission. Unit 15 is then ordered onto it, its whole order
list replaced, and the message plays if the order was taken. The second raid, at
`dTime2`, is the same with unit 14 and three targets: the bunker replaces its
list, and the player's factory and mine are queued behind it — the player holds
no mine, so `fn71` answers `ERROR` for that one and only two orders are built.

**The two units are the mission's heaviest** (`uv run openparkan unit 32_m_w2`):

| id | unit | what it carries |
|---:|---|---|
| 15 | `32_m_w2`, Medium Wheel Chs M-32 | two Medium winged SSMs (guided, 700 m, 60000 a round) and a Medium Taser |
| 14 | `32_m_w1`, Large Wheel Chs L-32 | four Large Winged SSMs, 18462 dmg/s |

So the mission's shape, from the player's side, is two warbots with winged
missiles arriving out of nothing, about eight and fifteen minutes in, and going
for the bunker.

With `fDifficulty` at `varset.var`'s own 0.5 the timers stand at 472 and 920 s,
and a clock stepping 7 s every 7 to 8 s passes them at 476 and 924 — 68 and 132
takts in, about 8 and 15 minutes of play (*derived*). Each latch (`df0`, `df1`)
holds after its raid, so each runs once. A raider lost before its timer is ordered
nothing, and only the second raid falls silent for it: function 15 answers 5 for a unit
no object answers, which the first raid's `!= 0` takes for an order given and the
second's `== 1` does not.

`uv run openparkan verify` re-derives all of this from the install: the three
formulas and the units `fn51` holds back, what each raid asks `fn71` for and
what it sends, the one Small Bunker in the mission being the player's while the
raiders are the enemy's, and the winged SSMs each raider carries.

### For an engine

1. **Run every clan's takt**, not just the player's `Mission` handler: step the
   clan's seconds clock 7 s and run `Problems0`
   ([When the Mission handler runs](objectives.md#when-the-mission-handler-runs)).
2. **Answer 59 and 60** against that clock. 60's test is unsigned and strict, so
   a timer set to *t* fires on the first takt whose clock is above *t*.
3. **Answer 71** by type word, exactly, over the enemy's objects alone.
4. **Let another clan's `fn30` reach the player's message box.** `iron3d.dll`
   hands every SuperAI the same callback, so `MESSAGE_INFO 0` raised by clan 2
   is what warns the player its bunker is under attack.
5. **Hand another clan's `fn15` orders to its units** as the player clan's are
   handed: the packet is found by logical id through the areal map, whatever
   clan owns it.
6. **Tell a clan what it loses.** The objective has the player take both enemies'
   generators, and each clan's `Fort_Captured` raises a capture want. `Enm2` has
   capturers and goes after it. `Enm1` has none, asks for its fastest design, and
   cannot make it, the capture having taken its ore or its factory
   ([15-behaviour](../../15-behaviour/evidence/planner.md#the-capture-want-run)).
   *Seen*: Part 6 takes `Enm1`'s generator at 44:16, its mine at 44:54 and its
   factory at 52:55; Part 6.5, a fresh start of the mission, takes the factory first,
   at 13:00.

## Why one recording has no second raid

Status: *read*, *measured* and *seen*.

"Part 6.5" (9SBZOCWv_vE) says I01 at 13:19 and nothing about
22:18, when its second timer falls ([below](#when-the-second-timer-falls)), with
its bunker standing; so by then unit 14 was gone, or had lost its leave to be ordered
([24-motion](../../24-motion/evidence/speed.md#flag-0x800-is-the-units-leave-to-be-ordered)). It
was gone: *seen* lost at the northern bridge at 19:29.26, 2026-12-20
([below](#unit-14-was-lost-at-the-bridge)). Its post, (896.9, 128.5), is 320 m from Enemy 2's Large Factory,
which Part 6.5's satellite map shows as the player's at 21:50 and does not show at 19:55:
inside the 500 m from which an idle unit takes up a hostile, which it may then follow to
1,000 m from where it stood
([31-packages](../../31-packages/evidence/orders.md#which-objects-run-a-behaviour)).

**What could have refused unit 14.** Unit 14, a Large Wheel Chs L-32 with four winged SSMs, is no Tiny Tower, and a single game is no
editor and has no mirrors; so a living unit 14 is refused the bunker only with its drive brought
under 0.5 m/s, or if its task list will not start an attack on it, which nothing seen suggests
(*derived*). Its wheels shot away set it burning to death; its drive under 0.5 m/s is its body
under 4.5% ([below](#a-drive-under-05-ms-is-a-unit-at-deaths-door), 2026-12-20).

### When the second timer falls

**About 22:18, and within a quarter of a minute of it** (*derived* 2026-12-30). The two raids
are 72 takts of the clan apart: a clock that steps 7 passes 622 at 623 and 1,120 at 1,127
(`fn60` wants it strictly past). A takt comes 7.0 to 8.0 s after the last, 7.5 on average
([When the `Mission` handler runs](objectives.md#when-the-mission-handler-runs)). Part 6.5
saves at 13:36.0, two takts after I01, and is back in play from its load at 13:40.2, where the
first takt is at once ([15-behaviour](../../15-behaviour/evidence/functions.md#what-else-a-superai-built-anew-starts-from)).
The other 69 take 518 s, give or take 5, which ends at 22:18.

Two things are not in that. Every unit or building the clan gains brings its next takt 1.4 s
nearer, and a pause may put one off. The same sum for Part 6, which saves at 13:18 and is back
at 13:57.0, gives 22:20, and its I02 is heard at 22:32. So the time is good to some 15 s, and
22:10 to 22:35 covers it. Nothing rests on it: the warning is nowhere in the recording
([below](#the-second-warning-is-not-in-part-65-at-all)).

### The second raid on openparkan's engine

**Left alone** (*measured* 2026-12-18 on openparkan's engine, the easy level, the hero
idle at his start). Left wholly alone, the second raid is silent a third way: unit 15's raid brings
the bunker down and Enemy 2's first timer takes the factory, so none of the three `fn71` finds a
target and no order is given. With the bunker kept standing, as Part 6.5 shows it, unit 14 lives to
the takt whose clock passes 1120, 1,198 s in, within 70 m of its post; its live top speed reads 11.14
m/s at its least; it is sent at the bunker, function 15 answers 1 and I02 is said
(`c03_m02s_second_raider_left_alone_takes_its_order_on_the_standing_bunker_and_warns`). So the
recording's silence asks for something done to unit 14 before its timer: lost, or its drive under
0.5 m/s. It was lost ([below](#unit-14-was-lost-at-the-bridge)).

**With a crippled raider** (*run* 2026-12-20). The engine refuses a unit without its leave: function 15
answers 0, and no order goes to it, once the unit's live forward top is under 0.5 m/s or not above
its triple 2's, where its unit takt runs (`function_15_is_refused_by_a_unit_without_its_leave_to_be_ordered`, M12 in
[engine/STAND-INS.md](../../../engine/STAND-INS.md#read-since-the-stand-in-was-written)).
With unit 14's engine at a hundredth and its timer brought forward, the bunker standing, it is
refused the bunker and the factory and I02 is not said; with the engine whole, 1 and said
(`c03_m02s_second_raider_without_its_drive_is_refused_its_orders_and_the_raid_says_nothing`). So the
engine is silent for a crippled raider as for a lost one, and Part 6.5's raider was lost.

### The second warning is not in Part 6.5 at all

(*Measured* 2026-12-20, by its sound.) I02's voice,
`C03M02_I02.wav` in `voices.lib`, was cross-correlated with the whole of both recordings' sound
(mono, 11,025 Hz, the normalised correlation over the voice's own length), and so were I01 and
I03 as the control. Part 6 has each once: I01 at 12:43.97 (0.676), I02 at 22:32.39 (0.429), I03
at 64:32.65 (0.208), against a best of 0.072 anywhere else for I02. Part 6.5 has I01 once, at
13:18.93 (0.185, against 0.038 next), and I03 once, at 36:11.22 (0.267); its best for I02 is 0.061,
at 4:14.45, no higher than its noise. So the second raid said nothing in the whole 41 minutes, not
only in the window its timer was looked for in: no late timer, a clock thrown back by a load, is
hiding it.

### A load between the raids leaves unit 14 orderable

(*Read*, and *seen*.) Part 6.5 loads at 13:39
the save it made at 13:36, after I01. A load builds each behaviour anew, and its constructor
sets the leave to be ordered with the rest of `0xff8` (`Behavior.dll:0x10003c95`); its first takt
gives the saved orders back through `AddOrder` before the unit takt could take the leave away; the
node lives, the drive with them, the script's variables, its clock and its reservations all come
back ([15-behaviour](../../15-behaviour/evidence/functions.md#what-else-a-superai-built-anew-starts-from),
[17-saves](../../17-saves/)). The control is Part 6, which does the same: it saves at 12:57 and
13:18, after its I01, fails at 13:54 and loads at 13:57.1, and I01 is not heard again, so the save
held the first raid's latch -- and I02 is said at 22:32.39. So the load does not refuse unit 14,
and Part 6.5's silence is play: unit 14 lost by the second timer, or its drive under 0.5 m/s.

### A drive under 0.5 m/s is a unit at death's door

(*Read*, *derived*, and *run*.) Unit 14's
live top is 11.14 m/s (its 95 km/h × the engine's 0.7 × (1 + 0.206) ÷ 2, the spare payload as
openparkan weighs it), so its unit takt takes
the leave away only when E falls under 0.045 of whole. E is the engine's drive times its node's
condition times the running gear's mean life ([24-motion](../../24-motion/evidence/speed.md#what-sets-the-live-limits)).
- **Through the wheels it burns.** A machine with running gear is critical once the gear nodes'
  life fractions sum to *n* ÷ 2 − 1 or less, and then loses a tenth a second of the life it had
  ([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7)); unit
  14's six gear nodes summed under 0.27 are far past that. On the engine, its six wheels held at a
  hundredth of their 750 from 5 s in, unit 14 was dead by 20 s.
- **Through the engine it is its body**, the engine sitting on node 0: under 4.5% of its 3,000 hit
  points, 135. Its large repair unit, which the AI switches on below half its life with its battery
  over 30% ([26-damage](../../26-damage/evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)),
  puts at most 50 hit points a second back, node 0 first, and the next unit takt gives the leave
  back.

So a unit 14 alive and refused would be one with its body within a few hits of death at that
takt, where a lost one asks for nothing more than what happened to every other enemy robot of the mission:
the bonus objective, every robot of both enemies lost, completes at 33:32.

### Unit 14's post at the timer

**What the satellite map shows** (*seen* 2026-12-20, the 4K
frames' map read every half second, a mark placed to its layout pixel, 6.6 m). From 21:56 the
player flies an SFB-8 Builder to Enemy 2's generator, and from 22:13 to 22:27, about when the timer
passes, it stays 117 to 172 m from unit 14's post. Hostile marks show to 221 m from it on the same
side, (803, 135) at 22:15.5, so the post is inside what it sees. **No mark stands at the post.**
Three of Enemy 2's ground units move about it:
- one keeps within 40 m of (893, 146), the place `Init` sends unit 8 to patrol, which draws its
  points within 60 m ([31-packages](../../31-packages/evidence/tasks.md#the-patrol-tick-by-tick)), from 22:16
  to 23:30 and again at 33:04–33:23, where the target panel names it *LTW-1 Warrior*, unit 8's name;
  its mark goes at 33:23.5, and "Enemy unit destroyed" follows at 33:24.40, the last enemy robot;
- one comes west from x 1,300 by Enemy 2's factory to x 849 and turns back, at 14.7 to 17.3 m/s
  (22:05–22:10), and one comes from the west at 13.1 to 16.4 m/s (22:21–22:25).

Unit 14 drives at 11.14 m/s at most, the slowest of Enemy 2's four (8 at 14.60, 9 at 15.65, 15 at
14.33, on the engine's figures, *measured*) -- faster only lighter by the parts it had lost, 0.13 m/s for each
tonne of its 70 t payload, so by some 15 t for the slower of the other two -- and the control is Part 6's: after I02 its *LWW-3*,
the panel naming it with *Dangerous!* from 24:09.5, closes on the bunker at 491, 474, 443 and 412
m at 24:09.5–24:18, its mark going 100 m in 10.5 s, 8.9 to 10.2 m/s. So none of the three is unit
14, and unit 14 was neither at its post nor anywhere the builder saw from 22:13 to 22:27.

### Every enemy unit lost says so

(*Read*, and *heard*.) As a unit's record goes (`iron3d.dll:0x100751a0`)
the player's clan's plays `VOICE_UNIT_LOST` and another clan's `VOICE_ENEMY_DESTROY`,
`vr_eu_destr.wav`, when that clan's kind word (the record's `+0x730`) is not 0
(`0x1007545d`–`0x100754cd`): any enemy robot lost anywhere, seen or not. The control is Part 6:
its *SWW-8* blows up in front of the bunker's guns at 24:07–24:09, its mark goes at 24:09.0 and the
voice is at 24:09.43; its *LWW-3* falls to the hero at 30:49.5 and the voice is at 30:50.59. Part
6.5's voice, scanned the same way (normalised correlation 0.37 to 0.90), says it at 9:00.00,
9:48.99 (*MTW-3*, which the target panel trades for *MTW-4* at 9:49), 10:18.90, 10:40.15, 10:48.70,
19:29.26, 19:55.86, 20:06.99 (*SWW-5*, which leaves the panel at 20:05), 20:22.30, 21:51.96 and
22:13.17 before the timer, and at none before 9:00; and *LWW-3* is named on no target panel of
Part 6.5 from 13:39 to 34:00, read twice a second wherever the cockpit was up (*MTW-1* to *-4* are,
at 8:40–11:20, and *LTW-1*, *MTW-2*, *SWW-5*, *LWW-8* and *-9*). Of the
nine unnamed losses, the one at 19:29.26 is unit 14.

### Unit 14 was lost at the bridge

**At 19:29, three minutes before its timer** (*seen* 2026-12-20). The line under the
commander's map names the object under the cursor, red for a hostile clan
([35-hud](../../35-hud/evidence/screens.md#the-commanders-variant)). Part 6.5's player, ordering its own
*MWW-6 Warrior* about the northern bridge (731, 791) from the commander's map, has the cursor's
attack octagon on one hostile mark at 19:10.0–19:10.5, the map's mark at (723, 730) and the octagon
at (728, 744), and again at 19:15.5–19:16.5, the mark at (724, 781) and the octagon at (734, 782)
and (722, 776), the next mark 72 m off; on all five frames the line reads, in red, ***LWW-3 Warrior
[no order]***. That is Enemy 2's third unit, its placed Large Wheel, unit 14: Enemy 1's third is
*MTW-3*, lost at 9:48.99, and Part 6's *LWW-3* is the second raider. Its mark, followed every half
second, comes up the road from the south at 8.4 m/s, (723, 722) at 19:09.5 to (724, 781) at 19:16.5,
under the 11.14 it can drive, and crosses the bridge at 6.5 m/s to (737, 814) at 19:22, while a
second hostile unit follows it up the road at 14.4 m/s. The two marks run together on the map from
19:22.5 to 19:25.0, two units' worth of pixels in one blot, and come apart at (724, 827) and
(737, 801). The first goes on north-west, (724, 827) at 19:26.0 to (658, 934) at 19:34.5, 14.8 m/s
and 14.0 at the least, which unit 14 cannot do whole, nor any lighter by less than some 20 t; so the
second is unit 14. It stands at (737, 795) to (737, 788) from 19:26.0 to 19:28.0, its mark goes at 19:28.5, and
"Enemy unit destroyed" is said at 19:29.26: as Part 6's *SWW-8*'s mark went 0.43 s before its voice,
and its *LWW-3* left the target panel 1.1 s before. The player's *MWW-6 Warrior* reads
*[attacking]* at 19:24.0–19:24.5.

So when the second timer passed, at about 22:18, unit 14 had been gone for three minutes:
function 15 found no object for its id and answered 5 to each order, and the second raid's
`== 1` said nothing -- as a test pins
(`c03_m02s_first_raid_warns_for_a_lost_raider_and_the_second_stays_silent`). It was taken from its post
with no order, 680 m up the road to the bridge, within the 1,000 m an idle unit's attack may take it
([31-packages](../../31-packages/evidence/orders.md#which-objects-run-a-behaviour)); what it first took up there is
not seen. The other losses at the bridge are not it: 19:55.86, a unit come up the road at 14.6 m/s at
least, and 20:22.30 at 13.2 at least; and 22:13.17's comes on toward the player's base at 14.6 at
least.
