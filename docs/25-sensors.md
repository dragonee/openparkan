# Sensors — radar, the detection shield, and what the AI sees

How a machine notices another: the radar that looks, the three things a target
gives away, the shield and camouflage that hide them, and what the behaviour
code does with what it sees. The looking is in `Control.dll`, the using in
`Behavior.dll`; the numbers are in the `.ctl` controllers and the unit
assemblies.

**Every claim is tagged.** *Measured* means `openparkan verify` re-derives it
from the shipped data. *Read* means it comes from the disassembly, with the
address given, and has no data-side check. *Guess* fits the evidence and is
not established. *Unknown* means exactly that.

## A radar is five values — *read*, and *measured*

A radar is a class-8 component, `CICLS_RADAR`. Its sixteen values
([13-control.md](13-control.md#the-64-bytes-are-the-components-values)) are
used five at a time:

| value | what it is | read at |
|---|---|---|
| 0, 1, 2 | sensitivities to a target's three signatures, taken as ids `0x300`–`0x302`, so each is scaled by the radar node's life and its power level | `Control.dll:0x10024620` |
| 3 | range, taken plain | `0x10024441`, `0x1002b6ec` |
| 4 | how long a scan stays good before the next, in the control clock's milliseconds | `0x100243e0`, `0x1002b712` |
| 5–15 | zero on all 76 | |

*Measured*, over all 76 class-8 components:

| where | sensitivities | range | period | power a second |
|---|---|---|---|---|
| the 12 radar parts, `intsys.rlb` `o_rdr_*` | 0.05, 0.7, 25 | 250–700 | 750 | 0.08–0.30 |
| the 55 robot turrets' radar slots, `turrets.rlb` | 0.5, 0.5, 0.5 | 500 small, 800 medium and large | 750 | 1 |
| the 3 bunker and tower radars, `parts.rlb` `o_bnt_rdr_*` | 0.5, 0.5, 0.5 | 500, 600, 750 | 750 | 0.01 |
| the 5 animals, and chassis `r_l_06` | 0.5, 0.5, 0.5 | 500 | 750 | 0 or 1 |

A radar part's range climbs with its mark — *measured*:

| size | MK1 (`_df`) | MK2 | MK3 | MK4 |
|---|---|---|---|---|
| small `l` | 250 | 300 | 400 | 600 |
| medium `m` | 300 | 350 | 450 | 650 |
| large `b` | 350 | 400 | 500 | 700 |

— the "Sensor range" the parts catalogue prints for them
([19-descriptions.md](19-descriptions.md)) is a computed field, `sensrange`,
not a number in the file. A radar draws on power channel 2, served third,
after engines and the miscellaneous channel
([23-economy.md](23-economy.md#a-power-shortage-lowers-efficiency-once-the-batteries-run-down--read-and-measured)).

## A scan is a sphere, a falloff and three tests — *read*

`IControl`'s radar query (`Control.dll:0x1002c400`) runs the radar's scan
(`0x10024390`):

1. **Nothing, if the radar is off or broken.** Its switch word at `+0x50` is
   zero, or its node's life is 0 (`0x10021820`).
2. **The last answer, if it is fresh**: until `value 4` has passed since the
   last scan. Every shipped radar says 750.
3. **Otherwise a sphere**: the world's objects within `value 3` of the radar
   (`0x1002446c`), less the radar's own object, **of the classes the caller asks
   for** (*read*). The query hands its second argument, a class mask, to the
   world's slot 3 (`Terrain.dll:0x10025f40`), whose walk from the landscape takes an
   object whose `1 << class` meets it (`0x10025d23`–`0x10025d31`), as the sight ray's
   walk does ([29-weapons.md](29-weapons.md#where-the-round-leaves-and-which-way)). A
   fresh answer is kept only for the same mask (`0x100243c9`). Each object found must
   then answer `ILifeSystem`, interface `0x16`, or it is passed over (`0x100244cc`).
4. **Each is tested** (`0x10024620`). With `d` the distance and `R` the range,
   a target is detected when `d < R` and, for any of the three,

   ```
   sensitivity × life × level × signature × (1 − d²/R²)  ≥  1
   ```

   tried in the order mass, electronics, drive (below). A target whose word
   from its slot `0x2c` is `0xfffe` in the low 16 bits is never detected
   (`0x10024638`). It is the value a destroyed object's owner word is set to
   (`0x10011098`, [26-damage.md](26-damage.md#hit-points--read-and-measured)),
   so *guess*: the radar passes over wrecks.

So the distance at which one signature is seen is `R · √(1 − 1/(v·s))`: a
product `v·s` of 10 is seen at 95% of the range, 2 at 71%, and 1 or less not
at all. **Nothing in the test involves a third object**: no line of sight, no
terrain, no other unit's equipment. What a radar sees depends on the radar, the
target and the distance between them.

**Who asks for what** (*read*). Two callers ask the query, and neither asks for scenery:

| caller | mask | classes | where |
|---|---|---|---|
| the player's target list, through `ILifeSystem` slot 9 | `0x18` | 3 and 4: buildings and units | `iron3d.dll:0x10090bd9`, handed on in `edx` at `Control.dll:0x1000ef6f` |
| the AI's radar module | `0x10` | 4: units | `Behavior.dll:0x1002336b` |

A world class is the object's slot 11: a `CBuilding` answers 3 (`Terrain.dll:0x10057da0`), and
an agent its `objects.rlb` tag's, `BTLU` 4, `BULL` 9 and `STAT` 10
(`AniMesh.dll:0x1000317f`–`0x100031c5`;
[32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)). So **a tree or a
stone is never a contact**, nor a round, on either list. The control is the walk itself: the
construction sphere hands the same world query `0x414`, classes 2, 4 and 10, and takes the trees
and stones in it ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).
**The walk is the world's tree** (*read*): slot 3 takes the queue's root
(`Terrain.dll:0x10025f55`) and goes down from it, asking each object for its children
(slot 15, `0x10025ef4`) and recursing (`0x10025f2d`). So an object out of the tree is
no radar's contact: a hero aboard a bot, which boarding takes out of it, is on no
clan's lists while the bot it rides is
([39-boarding.md](39-boarding.md#what-else-reads-the-boarded-heros-place--read-in-part)).
The third argument `iron3d.dll` passes slot 9, `0xf00000`, is read nowhere in it
(`0x1000ef50`–`0x1000f1be`, which returns `ret 0x14`); no other module names the constant.

### The order a scan finds things in — *read*, *measured* and *seen*

The answers go on the list as they are met (`Control.dll:0x10024390`), and the target list keeps
that order (`iron3d.dll:0x10091b90`), so it is the order of the wingmen's rows, of the digit that
picks one and of what Tab and E step to.

**The landscape does not hand out its children as a list; it is walked by its cells** (*read*). Its
`IGameObject` slot 15 (`Terrain.dll:0x1008b020`) calls its interface `0x18` slot 8 (`0x1001cc70`),
which goes over the cells of the map's own grid that the sphere's box covers, held to the grid
(`0x1001ce5d`–`0x1001ceba`), **x in the outer loop and y in the inner** (`0x1001cec0`–`0x1001d15a`).
In a cell it takes the objects in the order of the cell's list, each once, at the first cell it is met
in (`0x1001d0e1`), if its sphere meets the scan's.

**An object that moves goes to the end of its cells' lists** (*read*). The landscape hears of each
child's coming and going (slot 20, `0x1001f150`): before a move it takes it out of every cell its
sphere covers, and after it puts it at the end of every cell the sphere covers now. `PlaceObject`
does neither where the sixteen numbers of the matrix are the ones it has (`0x1008a9b0`). So what
stands still keeps its turn, and among those that move the last to have moved comes last. An object
on a building is the building's child, found after it in the order it came aboard
(`PlaceObjectOnWorldFace`, `0x10025fc0`, which changes the parent only where the face's object or part
is another, and the unit's sphere lies inside that object's: a flyer high over a building is the landscape's,
[26-damage.md](26-damage.md#hit-points--read-and-measured), "What hangs on a node").

*Measured*, on *Interception*: 16 × 16 cells of 174.66 m. The MWW-4 starts in cell (4, 3) and the
LTC-2 and the MWW-3 in (4, 4). *Seen*: the rows read MWW-4, LTC-2, MWW-3 at 0:59.6 ("Let's Play -
Parkan: Iron Strategy, Part 7 "Interception, Foggy Island"", SClHxo5ydjQ), and LTC-2, MWW-3, MWW-4
at 1:06, when the MWW-4 has come into their cell. They change again at 1:44, 2:30, 2:36 and 2:44 as
the three move. openparkan keeps the cells so
(`c03_m03s_wingmen_are_listed_by_their_cell_and_a_unit_that_comes_into_one_is_its_last`); until
2026-12-23 it listed contacts as the mission places its objects, and no row ever moved.

**Only one radar counts per control system** — *read*. The component factory
keeps a single radar pointer, overwritten by each class-8 record it builds
(`0x1002d5d2`), and the query asks that one. *Measured*: no `.ctl` carries two.
An assembled robot's is the **fitted radar part**: the part is re-parsed into the
turret's radar slot, the device the pointer already names
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
All 372 turreted robots fill that slot (*measured*), so on every shipped robot the
sensitivities are 0.05, 0.7 and 25 and the range 250–700; the turret slot's 0.5/0.5/0.5
at 500 or 800 is never used.

## The dish turns while the radar runs — *read*, and *measured*

**The radar is an item, and its update turns the dish.** The class-8
constructor (`Control.dll:0x10024310`) builds the base item (`0x10020800`) and
keeps its update, slot 11 `0x10020900`, in the radar's vtable `0x1003c800`. So
a radar steps its channels exactly as a class-3 device does
([28-chassis.md](28-chassis.md#what-a-devices-value-turns--read-and-measured)):
with its flags word 0 and weights 1 and 1, its rate is 1, and in its starting
switch word 5 its progress goes round by 0.45 a step, wrapping. The channel
runs from each value to the next over 450 ÷ the channel's rate ms, so **the
dish turns at the channel's rate in turns a second** (*derived*).

**What the dish is** — *measured*:

- **Every radar record keeps the item's defaults**: all 76 carry flags 0,
  weights 1 and 1, a state of −1 (so 5) and no switch groups. A fitted radar
  part re-parsed into the slot changes none of that; the slot's entries stay
  ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
- **60 channels on 58 radar records name a dish**: on 54 of the 55 robot
  turrets, all but the hero's, on the three bunker and tower radars and on
  `r_l_06`; the radar parts and the animals have none. Each wraps, spans 2π and
  plays four frames a quarter turn apart about its node's z — `TTrad_m1o1`,
  `TMrad_m1o1`, `LTrad_m1o1`, `BTrad_m1o1`, `BTHQ_m1o1`, `Radar_m1o1` — so one
  unit of value is one turn.
- **Rates**: 0.5 on 56 of them. The two large turrets `e_tur_bb_12` and
  `e_tur_bt_12` carry two dishes, `Radar_m1o1` at 0.3 and `RadD_m1o1` at 1.3.
  So a robot's dish turns **once every two seconds**.
- **The hero's turret** (`e_tur_ht_02`) has a radar slot with no entries: there
  is no dish to turn.

**What stops it** (*read*): the update does nothing while the switch word
(`+0x50`) is 0 or while the radar's node is destroyed (slot 2, `0x10021820`) —
the same two tests the scan makes — and the dish then holds where its last
step ended. It does not scan to turn and does not turn to scan: the update
never calls the scan (`0x10024390`) and the scan never reads the progress.
Nor does it read the radar's power, its level or its condition. On Mission 01
the neutral T-2 and M-2f and the enemy Tiny Spider each turn one dish at 0.5
([28-chassis.md](28-chassis.md#what-moves-by-itself-on-mission-01--measured)).

## What a target gives away — *read*

The three signatures are properties `0x45`, `0x43` and `0x44` of the target's
control system (`Control.dll:0x1000dcc0`):

| property | radar value | is | read at |
|---|---|---|---|
| `0x45` | 0 | the object's **mass** | `0x1000e1f0` |
| `0x43` | 1 | its **area** × the power it asks a second on channels 0, 2 and 5 | `0x1000e267` |
| `0x44` | 2 | its **volume** × the power it asks a second on channels 0, 3 and 4 | `0x1000e31c` |

each then multiplied down by every detection shield it carries (next section).

- **Mass, area and volume** are totals over the model's nodes
  (`0x1000fac0`). A node's area and volume come from the mesh
  (`AniMesh.dll:0x100051f0`, ids `0xf` and `0x10`); the one scales with two of
  the object's three scale factors and the other with all three, which is why
  they read as area and volume — the names are a *guess*, the scaling *read*.
  A node's mass is its volume times the **second float of its `.ndp` record**,
  and each part adds its mass, the float at `+0x1c` of its `.ctl` record — 0
  on all 24 armour parts and 100 to 40,000 kg on the other 104 internal ones
  (*measured*; [24-motion.md](24-motion.md#load--read-and-measured)).
- **The power figures** are what the control system's consumers ask for, per
  second, in its last power tick (`Control.dll:0x1002d47a`, `0x1002d496`):

  | channel | draws there |
  |---|---|
  | 0 | doors, computers, repair systems, and whatever else has no channel of its own — in both |
  | 2 | cameras, radars, class 17 |
  | 5 | fight shields, detection shields, deflectors, class 27 |
  | 3 | engines, a building's efficiency component, classes 16 and 20 |
  | 4 | turrets, guns, classes 22, 24 and 30 |

So `0x43` is an electronics signature and `0x44` a drive-and-weapons one —
the names are a *guess*. What follows is derived, not observed: **a machine that
stands still with its guns charged asks next to nothing on channels 3 and 4**,
since an engine at rest draws nothing and a gun draws only to refill
([23-economy.md](23-economy.md#bots-spend-power-through-the-same-code-priced-by-part--read-and-measured)),
so its `0x44` falls to what channel 0 asks — and a radar part's sensitivity to
`0x44` is 500 times its sensitivity to mass. A shield recharging, or camouflage
running, raises `0x43`.

## Who the rule hides — *measured*

The three figures can be worked out of the design files: the weigh's mass, the nodes'
level-0 areas and volumes, and what the devices ask (`units.Assembly.signature`,
`openparkan verify`). For a fitted radar part at its full life and level, over the 382
shipped assemblies with a root controller, the share of the range out to which the best of
the three shows them, with every idling device on, full guns, and an engine only when going:

| the target | unseen | least | under 0.9 | under 0.95 | median |
|---|---:|---:|---:|---:|---:|
| its shield on, at rest | 0 | 0.9595 | 0 | 0 | 0.9972 |
| its shield on, going | 0 | 0.9685 | 0 | 0 | 0.9998 |
| camouflage on, at rest | 0 | 0.3333 | 43 | 57 | 0.9903 |
| camouflage on, going | 0 | 0.3333 | 19 | 19 | 0.9991 |

- **So with no camouflage the rule hides a rim.** The worst is the T-2 helicopter, 2,522.5 kg
  and a MK1 small shield, mass 252 × 0.05 = 12.6, against 250 m: it shows to 239.9 m, 10 m
  in. Half of them lose under 0.3% of the range. Mass alone, at 0.05, is above 1 on all 382,
  so no unit goes unseen at any range however it asks: every shipped unit has a mass.
- **Which test wins** at rest: drive on 175, electronics on 109, mass on 98; going, drive on
  363. The hero, at rest, is 16.1, 15.5 and 5.7 by the three, and shows to 0.9685.
- **Camouflage is what hides, and only from a radar part.** The hero's small MK4 under it is
  1.08, 1.16 and 0.38 at rest, so an AI unit's 250 m radar finds it at 93 m and a 700 m one
  at 262 m; a tower's or a bunker's radar, 0.5 on all three, still finds it to 0.95 of 500 to
  750 m. A MK1 shield has no camouflage, which leaves 102 of the 382 assemblies that have it
  at all. The 43 under 0.9 at rest are the 19 heroes, medium bots and the designer's own
  preview units; **going, only the 19 heroes stay under it**: the rest's engines ask enough
  to show them through it.
- **A power-starved or damaged radar loses more.** The level and the life multiply all
  three sensitivities (`0x10024620`): at 0.4 the same T-2 shows to 0.895 of the range.
- **A building weighs what its agent weighs** (*read*, and *measured*). A building has no root
  controller in its `.dat`: its root is a `FORT` record, which names no model or controller of
  its own. `CBuilding` loads its agent from the record that record's first slot names
  (`Terrain.dll:0x10055e95`), the `bu_*` `BTLU` record of the same suffix (`bu_b_plant` for
  `fr_b_plant`), and takes the agent's `ILifeSystem` for its own (`0x1005602b`, panicking
  *"Could not obtain ILifeSystem"* without it). Asked for interface `0x16`, its own
  `QueryInterface` has no case for it and hands the request to the agent (`0x10057c20`, the
  byte map at `0x10057d2b` sending `0x16` to the default at `0x10057cf6`). So the radar's
  property `0x45` is the agent's control `+0x538` (`Control.dll:0x1000e1fe`), which the weigh
  sums as for any machine (`0x1000fac0`): its body's nodes, the `.ndp` density × the level-0
  slot's volume, out of `fortif.rlb`'s `fr_*.msh` and `fr_*.ndp`, the parts' nodes but their
  node 0, and every device's mass. *Measured* over the 76 building assemblies weighed that
  way (`units.Workshop.assemble(.., buildings=True)`): every body's density is 1000, and its
  boxes run to tens of thousands of m³, so **74 weigh 75.8 million kg or more** — the lightest
  the tower `mtow01.dat` and its three twins, 75,848,287; the Small Bunker 156 million; the
  heaviest the ruin `b_ruin.dat`, 2.3 × 10¹² — **seen by mass alone to all but 1.3 × 10⁻⁷ of a
  radar part's range**. The other two, the mast `mas_l_n1.dat` and the teleport
  `tel_l_n1.dat`, root on `FORT` records `objects.rlb` does not hold (`fr_l_mast`,
  `fr_l_tele`): no mission places either, and all 167 placed buildings of the 29 missions
  weigh. This page had 71 of 76 at 20,000 kg or more and the ruins at nothing: it had summed
  each component's own model, which the `FORT` record has not got, and so weighed only the
  devices. openparkan took an unweighed building for 1,000,000 kg, and now weighs it through
  its agent. Its two power figures it leaves at 0, which cannot show it a millimetre further.
- **The target dummies are not hidden by this.** `l_targ` and `M_targ` carry no shield and
  weigh 8,024.7 and 74,538.4 kg, 401 and 3,727 against 0.05, seen to 0.99875 and 0.99987 of the
  range. Their one device is an engine, which asks nothing standing, so mass is all they give.
  The *guess* in [35-hud.md](35-hud.md#not-established-1) that they give off no signature is
  wrong, and **they are on the recording's radar** (*seen*): in *Line of Fire* the first
  dummy comes on at 136.1 s, 286 m off, as a magenta mark at the disc's rim, the target panel
  naming it *SSW-1 Warrior*, inside the hero's Small sensor module's 300 m. At 128 s, where
  [35-hud.md](35-hud.md#the-radar--read-and-seen) has them not showing, every one stood
  beyond it — the hero starts 613 to 854 m from them — and the panel holds no target at all.
  openparkan, which has no turret on them to make them robots, took them for 1,000,000 kg;
  it now weighs them as their chassis.
- **Against the recording.** The ranges are *seen* on the satellite map, to the pixel: a
  helicopter's and a hero's 250 m and a Small Bunker's 500
  ([35-hud.md](35-hud.md#the-panel-in-the-cockpit--read-and-seen), 2026-12-13). The rim is not:
  at the map's scale it is a pixel to a pixel and a half, no more than the radar's 750 ms
  move the edge by. The other *seen* limit is the target list's: in *Outflanking
  Maneuver* at 164–166.3 s the hero's own SWW-2 reads 218, 223, 226, 238, 243 and 245 m as it draws away, and the panel turns to the next target
  at the next third of a second. That is a current target dropped by the list's own range test
  ([The player's target](#the-players-target--read-and-measured)), which does not ask for
  a contact, so it neither supports nor counts against 0.96.

openparkan now asks all of this: the sensitivities and the radar's level, each unit's
signature from its weight, its last power tick's asks and its shield, and camouflage's cut,
on the hero and on any bot the player switches it on; and a building's mass through its
agent, a bunker's and a tower's with the rest, which it had weighed at nothing and so shown on
no radar at all.

## The detection shield hides all three, and camouflage hides them again — *read*, and *measured*

A detection shield — `CICLS_DETECTSHIELD`, class 10, "Large detect.shld" — is
the game's stealth, and camouflage is one of its modes. There is no separate
camouflage part.

**What it does** — *read*, at `Control.dll:0x1002bd94`, `0x1002be95` and
`0x1002c088`. For each of the three signatures, each shield multiplies by

```
max(0, 1 − value i × life × level)                     i = 0, 1, 2
   × max(0, 1 − value 3)          only while camouflage is on
```

**Camouflage is a state** — *read*. The shield starts in state `0x2000`,
camouflage off (`0x10026470`); `0x1000` turns it on and `0x4000` toggles it
(`0x10026570`), which is what the input tables send as `CMD_CAMOUFLAGE_WEAR`,
`CIS_CHAMELEON_INV` ([14-controls.md](14-controls.md)). While it is on the
shield draws `value 4` a second on top of its power figure (`0x100264b0`), and
**it switches itself off once its power level no longer covers its plain draw**
(`0x10026510`): when `level × (power + value 4) < power`. For a small MK2
shield that is a level under 0.09 / 0.29, 31% — derived from the table below.
The cockpit says so: `iron3d.dll` watches the player's class-10
component for state `0x1000` (`0x10076e40`) and plays `VOICE_CHAMELEON_SYS_ON`
or `_OFF` when it changes. And the machine shows it: while the state reads
`0x1000` every batch of its mesh is drawn in the material of the ground face
under it
([07-objects.md](07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).

**When the AI wears it** — *read*, and read again against the binary 2026-12-13. A
behaviour's device manager switches every detection shield's camouflage on (`0x1000`) or
off (`0x2000`) (`Behavior.dll:0x10019a10`), sending only when the answer changes
(`+0xae`). So what turned a shield off since, its own want of power or the player's key,
stands until the answer next turns. Two things ask it:

- **The engagement check** of a unit's takt (`0x10017e70`), which runs when its
  timer comes round (`+0x958`, 0.96 to 1.9 s, looked at only as the unit takt's own,
  `+0x938`, 0.45 to 0.9 s, runs out: `0x1000514d`, `0x10005161`) and the unit does not
  send itself to a dock. It asks for camouflage **on** when all three hold
  (`0x10017fdd`), and **off** otherwise:
  1. the radar module's hostile list is not empty;
  2. no hostile contact is within **150 m** of the unit across the ground
     (`0x10017f49`);
  3. at least **10 s** have passed since the unit's fire control last let a gun
     fire (`0x10017fb8`). ~~since it last handed its turret a target~~: the time is
     stamped at `0x10025009`, past the gun's own timer (`0x10024f5c`), the line
     (`0x10024f6f`) and the fire state `0x200` sent to the gun (`0x10024fa2`). It starts
     at 0 (`0x100036e9`), so nothing hides in a mission's first 10 s.

  So an AI machine hides while it has seen enemies that are not yet close and
  it has not been shooting, and drops the cloak when one comes within 150 m or
  it opens fire. The check is skipped altogether for a neutral clan's units
  and while `Behavior.ini`'s `DeterminMode` is set, and a building has no such
  takt.
- **Starting any task** switches it off (`0x10034930`), as it does the repair
  system ([26-damage.md](26-damage.md)): an order that starts, one the unit gives itself,
  and the task beneath one that ended (`0x10034b0f`), but not an order put behind others
  (`0x10017948`). The check works out the camouflage first and the engagement after, so one
  that pulls the unit into an attack turns off what it has just turned on; and the attack
  running, the next check may hide it again, since an attack lets another in only for a
  contact scoring 1.2 times the one it has (`0x10026bcf`).

**Every mark does it, and few are the harder to find for it** — *measured* over the 29
missions' 259 placed machines that are not heroes. 225 carry a detection shield and so hide
by the rule above: 178 a MK1, whose value 3 is 0, and 47 one that cuts. (Of the 382
assemblies 270 carry a MK1, 102 one that cuts, the 19 heroes among them, and 10 none, which
are the animals, the crab and the two dummies.) A MK1 spends the 0.1 a second and wears the
ground as any other does, and gives away as much as before. The 47 stand in 13 missions, 39
of them an enemy's: C01 M03 (2), C03 M01 (3), M03 (7) and M04 (5), C04 M01 (2) and M02 (6),
C05 M01 (1), Multi.05 (6), Single.01 (1) and Single.02 (4), and the demo's two. Going, the
least of them still shows to 0.985 of a radar part's range, and standing 31 of the 47 to
0.99: only the medium ones fall, `34mtrk2e` of C03 M03 to 0.78, `b_m_trk1` of the Single
and Multi missions to 0.77, `t_m_wel1` and `23mwhl1` to 0.86 and 0.87, and the demo's
walker `w_m_wlk1` to 0.66. So in play the AI's camouflage is its look and a little charge.
In the campaign an enemy is the later on a radar for it in one mission, *Interception*
(C03 M03).

***Seen***, on the player's own wingmen, in "training mission 1 line of fire" (9wNogdbFvec).
The hero stands 201 m from the spider `tut1_e1` the whole time, as its target panel reads,
and the two flyers it has taken, `tut1_mf1` and `helic`, both with a MK1, pass it on their
way out to seek the spider. Both come by dark, brown to black like the bank they cross, with
a few light glints and nothing of their own colours, and each turns to its own skin whole,
from one frame to the next and half a second apart: the medium one to its green and white at
244.8 s, the helicopter to its lilac at 245.3. So an AI's machine wears the ground, on a MK1
too, and drops it at a check of its own as an enemy comes near; nobody had driven either, and
how far each was from the spider then was not measured. ~~*Not seen*: an enemy's machine in the
ground's texture~~ — **seen** 2026-12-20: *Interception*'s two gunless transports walk in the
ground's rock while the uncamouflaged hero closes from 200 m, and each turns to its own skin
whole at a check of its own once he is within 150 m, 146.583 and 146.983 s of Part 7
([07-objects.md](07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)). So does
*Brute Force*'s sleeping Transformer, *LSW-1 Warrior*, in "Part 8 "Brute Force"" (Q5lESz4E-dw):
in the rock's texture from 6:48, and in its own blue and yellow from 6:54.5. *Not seen*:
one going off a radar by it. At 15:07 to 15:10 of "Let's Play - Parkan: Iron Strategy, Part 1" (9_rcJkRzgZQ) an enemy
spider 173 m off is in its own white skin, in the middle of a fight that does not show
whether it has fired in the last 10 s; and Part 7's *Interception*, where the radar would
show it, was looked at in a dozen frames alone, all of them fights at close quarters.

openparkan does all of this: the check on its two timers, the sender's memory, the task's
start, the extra draw, the cut and the dress; a unit taken over or let go keeps its shield
as it stands; and the shield that drops its camouflage for want of power, which the hero's
did not before, so that a flat battery left it dressed.

*Measured*, the twelve parts in `intsys.rlb`:

| part | mass cut (0) | electronics cut (1) | drive cut (2) | camouflage (3) | camouflage's power (4) | power |
|---|---|---|---|---|---|---|
| small MK1–MK4 | 0.9 | 0.45 | 0.01 | 0, 0.84, 0.91, 0.933 | 0.1, 0.2, 0.25, 0.3 | 0.08–0.11 |
| medium MK1–MK4 | 0.9 | 0.62 | 0.01 | 0, 0.98, 0.988, 0.991 | 0.1, 0.3, 0.35, 0.4 | 0.18–0.21 |
| large MK1–MK4 | 0.98 | 0.982 | 0.05 | 0, 0.948, 0.972, 0.9795 | 0.2, 0.4, 0.45, 0.55 | 0.27–0.32 |

**A MK1 shield has no camouflage**: value 3 is 0 on exactly the three `_df`
parts, which are exactly the three whose catalogue entry prints "Supression
0.0%"; the others print 20, 35 and 50 by mark. The printed percentage is a
literal in the entry, not computed from the values. Camouflage's cut and its
running cost both climb with the mark.

What that means, derived: a small MK2 shield leaves a machine 10% of its mass
signature, 55% of its electronics and 99% of its drive; with camouflage on,
1.6%, 8.8% and 15.8%. Against a radar part, whose drive sensitivity is 25, a
drive signature has to fall below 0.04 before it goes unseen at any distance.

**There is no jammer** — *read*, as a search. The engine's class list has no
jamming class, no binary carries the word, and the detection test reads only
the target and the radar. What hides a machine is its own shield.

## Who carries what — *measured*

- **Every robot has one radar and one detection shield.** All 372 assemblies
  with a turret carry exactly one `i_rdr` part, fitted to the turret, and one
  `i_dsh` part, fitted to the chassis; none of the 86 without a turret carries
  either. The turret's controller declares a radar of its own under the part's
  label, with values (the second row of the first table), and the label's
  size letter is the size of radar part the turret takes — all 744 fitted
  radar and deflector parts match it ([30-turrets.md](30-turrets.md)); each chassis in
  `bases.rlb` declares a detection-shield slot the same way but empty — all 22
  of those records' values are zero.
- **Of the buildings, only bunkers and towers can see.** All 27 carry one
  "Bunker radar" or "Tower radar" (`e_gun_fs_*`, range 500–750); the other 49
  building assemblies — factories, power plants, mines, storages, research
  centres, Outposts, teleports, bridges — carry no radar at all.
- **Animals** have a radar built into their controller.

## What the AI does with it — *read*

Every behaviour owns a **radar module** (`Behavior.dll:0x10023120`, at
`+0x4a8`) with two timers, each `a × 64 ms` plus a random share of `b × 64 ms`
(`0x1004c550`):

- **Every 0.45–1.9 s it re-reads the contacts** (`0x10023240`). It asks its
  machine's `IControl` for the radar's list, and for each contact looks up the
  owning clan and drops it if that clan's type is 0 or 3, if it is a building,
  or if it is the machine itself. What is left goes into two lists by clan:
  **hostile** (`0x1000d460`) and **friendly** (`0x1000d4f0`). A clan is
  hostile when its relation says 0 and friendly when it says 2
  ([below](#clan-relations-the-files-words-straight-through--read-and-measured));
  a clan of type 3 is neither to anyone, and a machine of a type-0 clan takes
  every other clan as hostile.
- **The type is the mission file's clan word** — *read*. The behaviour asks the
  system areal map, which it keeps at `+0x48` (`Behavior.dll:0x10005db1`), for
  `GetClanType` (slot 10, `ArealMap.dll:0x10020a10`). `iron3d.dll` fills that
  same map from each clan record's `+0xc`, the file's word, through
  `SetClanType` (slot 11, `iron3d.dll:0x100602cd`); both reach the map as the
  landscape's interface `0x302` (`ArealMap.dll:0x10014580`,
  `iron3d.dll:0x100601a5`). So types 0 and 3 are the file's nature and neutral
  clans ([27-ownership.md](27-ownership.md#the-clan-word-is-a-type--measured-and-read)).
  An earlier note here named the clan SuperAI's slot 10; that slot takes no
  clan and is not what the list consults.
- **Every scan also appends each kept contact to a third list** (`+0x3c`,
  `0x10023446`) — hostile, friendly or neither — and that list is **never
  emptied** — *read*, as a search. The scan clears only the hostile and
  friendly lists (`0x10023283`, `0x10023290`); the same search finds those two
  clears and nothing for `+0x3c` or the behaviour's `+0x4e4`, and only the
  behaviour's constructor and destructor touch it otherwise. Its one reader,
  the walker at `0x1003f760`, **is called by nothing**: no call, jump or
  pointer anywhere in `Behavior.dll` names it, where the same byte search finds
  the scan's one caller and the three of its neighbour `0x1003f3a0`. So the
  list grows by a scan's worth of ids every second or two for the unit's life
  and nothing uses it.
- **Every 2.0–4.9 s it reports its position and radar range** to its clan's
  `IArealMap` (`0x1002355f`). The clan map refreshes its snapshot of every
  areal the report reaches — the one the unit stands in, and each neighbour
  whose shared edge starts within the radar's range, spreading outwards — from
  the system map's lists of the units and buildings there, and stamps it with
  the time (`ArealMap.dll:0x10001ec0`, `0x10001dd0`, `0x10001840`;
  [31-packages.md](31-packages.md#where-a-search-looks--read-and-measured)).
  **The refresh applies no detection test**: every object the system map lists
  in those areals is copied in, whatever its signatures, shield or camouflage.
  So a camouflaged machine drops off the enemy's radar lists but not off an
  enemy clan's areal map, where its searches look.

**Targets come from the hostile list.** The target selector (`0x10025410`),
refreshed on a timer, picks by mode: none, a given target, or one of three
pickers that walk only the hostile radar list and only within 500 — the contact
nearest a point (`0x100254b0`), and two that weigh distance against two figures
the clan's areal map keeps for each unit (`0x100255a0`, units only — a building
calling it logs a warning; `0x100256e0`). What those figures are was not read.
And the behaviour's own
tick scores the hostile contacts through its task stack and issues an order
against the best (`0x10017e70`) — *guess* that the order is an attack; its
kind was not read.

**What follows** — *read*:

- **A machine without a working radar picks no targets of its own.** With no
  radar the query returns nothing; with the radar's node destroyed the scan
  returns nothing; with its power short, its sensitivities fall with its level
  but its range does not.
- **Buildings are not in the lists**, so these pickers never choose one. An
  order to attack a building names it instead.
- **Nothing here makes an AI unit flee**; no code that reads the radar lists
  was found to do so. That is a search, not a proof.
- **A missile's seeker ignores all of this.** Class 17 follows the target its
  gun hands it while it is within range and inside its cone
  ([29-weapons.md](29-weapons.md#guided-rounds-differ-in-how-hard-they-steer--read-and-measured));
  its tick (`Control.dll:0x100247c0`) reads the target's node position and
  life and no signature, so camouflage does not throw off a round already
  flying — *read*.

## Clan relations: the file's words, straight through — *read*, and *measured*

The relation words in `data.tma` ([04-missions.md](04-missions.md)) are **0
hostile, 1 neutral and 2 allied**, and they are what each clan's SuperAI
holds. Nothing maps a 0/1 file onto a 0/2 runtime.

1. **The loader files them by name** (`MisLoad.dll:0x100015b0`). Each clan
   gets an array with one word per clan; each relation record lands under the
   clan its name matches, ignoring case (`lstrcmpiA`, `0x10001903`); a clan
   named by no record stays 0. Then a neutral clan's whole row becomes 1
   (`0x1000195c`), every entry towards a neutral clan becomes 1, and **every
   clan's word towards itself becomes 2** (`0x100019b2`). The clan info hands
   the array out at `+0x18` (`0x1000136d`).
2. **`iron3d.dll` gives every word to the clan's SuperAI** (`0x100a2773`):
   slot 7 with 2 towards itself (`0x100a27e3`) and the array's word towards the
   others (`0x100a2800`), or 2 when a clan has no array.
3. **The SuperAI keeps the word and an attitude** (`ai.dll:0x10005e80`): the
   word itself, which slot 8 returns (`0x10005f10`) and which the behaviour's
   hostile and friendly tests read, and a float attitude of 1/6, 1/2 or 5/6
   for a word of 0, 1 or 2 — exactly 0.16665, 0.49995 and 0.8333. Setting clan
   *i*'s word towards *j* also writes it into *j*'s SuperAI towards *i*.
4. **Each clan-brain takt re-reads the word from the attitude**
   (`0x10005f30`): below 1/3 it is 0, above 2/3 it is 2, otherwise 1. The
   attitude then moves 0.0033 a takt, never across the band's edge: a hostile
   one up to 0.2833, a neutral one back to 0.49995, an allied one down to
   0.7166. So a relation stays where the mission put it unless something
   writes one of the takt's two change fields — and **only being shot does**
   ([below](#what-moves-an-attitude-being-shot-and-nothing-else--read)).

*Measured*, over the 101 clans of the 29 shipped missions: towards other clans
the words are 0 on 135, 1 on 137 and 2 on 28, and every clan that names itself
writes 1, which the loader turns into 2. Every record's name matches a clan, and
every word to or from a neutral clan is already 1. After the loader's rules every
pair of clans holds the **same word both ways**: 69 pairs hostile, 69 neutral and 14
allied.

**One mission leaves a clan unnamed.** `CAMPAIGN.01/Mission.03`, *Outflanking
Maneuver*, has five clans, and every one of them carries four relation records,
none naming `player`. So every word towards `player` stays 0, and `player`'s own
towards `Enemy` is 0 in its file: **the player and the enemy are hostile both
ways**, which the mission, an attack on the enemy's bunker, needs. The nature clans'
words towards `player` are 0 too, but a nature clan is hostile to no one by the
target list's rule and to everyone by the behaviour's. The loader's record loop
(`MisLoad.dll:0x100018c1`–`0x10001948`) runs to the same count the array is sized
by (`[esi]`, `0x10001899`), and an unmatched record writes its word one before the
array (`0x10001931` with index −1); whether that count is the clan count or the
record count, and so what a fifth read on this mission lands on, is not read. On Mission 01 the player (`Plr`) and the target dummies (`Trgt`) are
neutral to each other, as are `Trgt` and `Enm`.

What follows for sensors: a clan's units put only the machines of clans at 0
in their hostile lists and only those at 2 in their friendly ones — a neutral
clan's machine is in neither, and an allied clan's is friendly.

### What moves an attitude: being shot, and nothing else — *read*

**The record.** A SuperAI keeps **64** relation records of 16 bytes, the array
at the object's `+0x43c` (the relation interface is the object's `+0x7c`
sub-object, vtable `ai.dll:0x100341b8`, installed at `0x1000102c` and
`0x100016d7`; the takt reaches the array as `interface + 0x3c0`). The record is

| offset | what |
|---|---|
| `+0` | the attitude, 0 to 1 |
| `+4` | a **decrease** the next takt subtracts, then clears (`0x10005f46`) |
| `+8` | an **increase** the next takt adds, then clears (`0x10005f60`) |
| `+0xc` | the relation word every other system reads |

The constructor fills all 64 with attitude 0.16665, word 1 and both change
fields 0 (`0x10005884`–`0x100058a7`); `iron3d.dll` then sets each word through
slot 7, which sets the attitude with it.

**Why the earlier search failed.** The compiler folds the array's base into the
index — `add eax, 0x44; shl eax, 4` for `object + 16·clan + 0x440` — so the
offsets `0x440` and `0x444` appear in no instruction at all. Asking for them
directly finds nothing, which is what the previous round reported.

**The one writer.** Sweeping every module for the four displacements
(`0x43c`, `0x440`, `0x444`, `0x448`) and the four interface-relative ones
(`0x3c0`…`0x3cc`), **and** enumerating all 80 `shl reg, 4` sites in `ai.dll` so
that a folded index cannot hide, leaves exactly one non-zero write to a change
field in the whole install:

- **`ai.dll:0x10001fe0`**, slot **13** of that vtable (`0x100341b8 + 0x34`),
  adds the fixed **0.004** at `0x10034284` to the **decrease** toward a clan
  numbered below 64. `ai.dll` never calls it directly — it is reached through
  the vtable — and the one call traced to it is `Behavior.dll:0x1000658c`, the
  hit handler ([31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)),
  once per hit a non-hero, non-building unit takes outside the editor. The
  caller pushes an amount of its own, `1.0` (`0x1000657f`), and **the slot
  ignores it** (`ret 0xc` with the third argument never read), which is why
  there is no variable rate to find.

**The increase field is never written non-zero** — a controlled negative. The
same two sweeps that turn up that writer also turn up every writer of the three
neighbouring fields of the same record: the attitude (`0x10005efc`,
`0x100060c1`, and the takt's own stores through `edx`), the word (`0x10005ec7`,
`0x10005edf`, `0x100060ac`) and the decrease (`0x10001fe0`). The increase is
written only to 0, by the constructor's fill and by the takt after it applies
it. So **a relation can only ever fall**.

**What the takt does**, in order, for every clan but its own
(`0x10005f30`, run from the clan brain's takt `0x100017f0` → `0x10005910` →
`0x100059da`, whose deadline is now + **7000 ms plus a random 0–999**,
`0x100017f0`):

1. subtract the decrease and clear it; add the increase and clear it;
2. hold the attitude to 0 and 1;
3. read the word: below 0.3333 hostile, below 0.6666 neutral, else allied;
4. drift by 0.0033052 toward the band's rest point and stop there — 0.2833
   hostile, 0.49995 neutral, 0.7166 allied. **A hostile band only rises, an
   allied band only falls**, so an attitude knocked below 0.7166 stays where
   the hit left it, while a neutral one recovers toward 0.49995 from either
   side;
5. if the word changed, write the new word *and this clan's attitude* into the
   other clan's record about this one (`0x100060ac`, `0x100060c1`) — so a
   relation always breaks both ways.

**What that costs in rounds** (*derived* from the figures above).

- **An ally is cheap to lose.** A fresh alliance starts at 0.8333 and drifts
  down to its rest of 0.7166 in some 35 takts — four minutes — and there it
  stops, five hundredths above the 2/3 edge, with no way back up. So **13
  hits** on its units, however far apart, make it neutral.
- **A neutral clan is expensive.** It rests at 0.49995, a sixth above the 1/3
  edge, and recovers 0.0033 a takt against the 0.004 a hit takes, so a trickle
  of one hit a takt nets 0.0007 and would need some 240 takts — half an hour —
  to turn it. What turns it in practice is a burst: **42 hits inside one 7–8 s
  takt**.
- **A hostile clan can never become anything else.** Nothing adds, and its
  drift stops at 0.2833, five hundredths short of the edge.

**The engine models this** (`engine/crates/parkan-sim/src/relations.rs`), with
the takt wired into the play's tick and `Behavior.dll`'s hit into it.

## The player's target — *read*, and *measured*

`iron3d.dll` gives every unit record a **target list** (`+0x38`, made by
`0x100909b0` at `0x1007e570`). The player's target is the current target of the
list on the unit the player drives:

| offset | what |
|---|---|
| +0 | the unit's record |
| +4 | **the current target**, a record, or none |
| +8 | the listed contacts, 8 bytes each: an object id and its owner word |
| +0x14 | the listed records of the unit's own clan |
| +0x20 | a byte: the last rebuild listed a hostile contact |

**What is listed** (`0x10091b90`):

- **The source.** The list is rebuilt from the unit's radar contacts each time
  its record's takt (`0x10075680`) runs the list's takt (`0x10090bb0`, called at
  `0x1007572d`). Life-system slot 9 (`Control.dll:0x1000ef50`) runs the radar
  query ([above](#a-scan-is-a-sphere-a-falloff-and-three-tests--read)) and
  pairs each id with its owner word.
- **A dead unit's list stops** (*read* 2026-12-23). The record's takt returns at
  once when its owner word is `0xfffe` (`0x100756a8` → `0x100756b9`), a dead
  unit's ([26-damage.md](26-damage.md#hit-points--read-and-measured)), so nothing
  that comes by a dead hero is listed, taken as a target or called out.
- **Left out** (`0x10091c80`): a `ROBOT_HERO` (`0x1020000`) of the player's
  clan (game `+0xad0`), and any `BUILDING_BRIDGE` (`0x80001000`) or
  `BUILDING_RUINE` (`0x80002000`).
- **Also left out:** a hostile unit whose first order is `0x13`, the value
  `varset.var` names `ORDER_ROBOT_SHUTDOWN` (`0x10077410`, `0x10091d15`). A
  building is never left out this way.
- **Hostile** here means the clan's relation word is 0, from a clan other than
  the unit's own whose type is not 0 (`0x10039440`, `0x100394b0`;
  [below](#clan-relations-the-files-words-straight-through--read-and-measured)).
- **A friend** is only a unit of the unit's own clan (`0x10091070` compares
  owner words). An allied clan's unit is not one.
- **The enemy voice.** When a rebuild lists a hostile contact after one that
  listed none, the driven unit plays `VOICE_ENEMY_DETECTED` (`0x10091ea6`).

**Each takt, on the unit the player drives** (the record at game `+0xaec` in
view states 1 and 3, `+0xaf0` in state 6):

1. **The target is dropped** (`0x10090c28`–`0x10090cb9`) in three cases:
   - its object has left the world tree (no parent);
   - its owner word is `0xfffe`;
   - it is farther across the ground (x and y) than the unit's **sensor range**.

   The sensor range is life-system property `0x50`, the number the stat panel
   prints after "Sensor range:" (string 5073). A machine's control system
   answers it with the radar's value 3 (`Control.dll:0x1000e7fc`, through the
   device getter's id 8, `0x1002b6ec`). The base class has no case for it
   (`0x1000dcc0`). A unit without a radar gets 1 m.
2. **An empty list leaves no target** (`0x10090cc4`).
3. **With no target, one is picked:**
   - the nearest hostile across the ground (`0x10090e30`);
   - failing that, the nearest unit of its own clan (`0x10091070`);
   - failing that, the nearest listed object that has a record (`0x10090d13`).

So **the player has a target whenever anything is on its radar** (*derived*).

**The keys** (`iron3d.dll`'s command handler `0x10071cd0`, cases `0x10072187`,
`0x100721c2`, `0x100721fd` and `0x100723ed`; the bindings are *measured*):

| command | key | what it does |
|---|---|---|
| `CMD_JAMES_SELECT_TARGET` 732, "Target selection" | Tab | the listed entry after the target, wrapping; the first when the target is not listed (`0x10090dc0`) |
| `CMD_JAMES_SELECT_ENEMY` 733, "Select nearest enemy" | E | with a hostile target, the next hostile in list order, wrapping; otherwise the nearest hostile across the ground (`0x10090e30`) |
| `CMD_JAMES_SELECT_FRIEND` 734, "Select nearest friend" | T (F in `ui_other_d.man`) | the same over the unit's own clan (`0x10091070`) |
| `CMD_JAMES_AIM_TARGET` 750, "Aim target" | right mouse button | a pick along the middle of the view (`0x100911f0`) |

A pick that finds nothing leaves the target as it was, except the right button,
which clears it.

**The right button** (`0x100911f0`):

- **The ray** runs from the camera through the middle of its view, the mean of
  its four corner points (`0x100912d7`). It starts at the unit's `+0x98` along
  that line (`0x1009135e`) and ends at the sensor range, the unit's property
  `0x50`, or 1 where that is not above 0 (`0x100913ea`–`0x10091413`). When the
  range does not reach past the start, nothing happens (`0x100914e2`), and the
  target is left as it was.
  - **`+0x98` is the radius of the unit's bounding cylinder** (*read*): half
    the diagonal of the end face of the box its mesh joins from all its parts,
    **1.449 m on Mission 01's hero** and 8.868 on the L-2f
    ([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).
    So the ray starts just outside the unit's own body, and a thing nearer the
    eye than that along the line is not a first choice.
- **The candidates** are the listed objects, less the current target, whose
  bounding spheres lie inside the camera's six frustum planes (`0x10091610`).
- **First choice** (`0x10091780`): the candidate nearest the ray's start that
  meets three conditions:
  - the ray passes through its sphere, taken at 0.4 of its radius for a
    building (kind 3) and 0.6 for anything else;
  - its centre lies ahead, within the ray's length;
  - its centre is farther from the unit than that radius plus the unit's
    `+0x94` (`0x100917a2`, `0x1009185e`–`0x1009186d`), the unit's node
    sphere's radius. The unit's place there is the record's `+4`.
- **Otherwise** the candidate whose centre projects nearest the middle of the
  screen (`0x100919a0`).
- **The result becomes the target**, or none. The current target is never a
  candidate, so pressing again picks the next object along the line
  (*derived*).

**Setting a target** (`0x10090a70`) plays `TARGET_SELECTED`, `i_trg_sel.wav`,
when it changes on the driven unit's list. It then hands the target to the
unit's guided guns
([29-weapons.md](29-weapons.md#the-players-target-reaches-the-turret--read)).
When an object leaves the game, every list aimed at it is set to none
(`0x1007d610`, `0x1007d690`).

**A vacant vehicle selects itself** (`0x100757ad`–`0x100758a9`):

- **When.** A unit of a type-3 clan does this once in its life (`+0x134`):
  when the player's hero comes within the hero's sensor range across the
  ground, unless the view is in state 5.
- **What happens.** The unit becomes the hero's target. The game shows string
  3040, "Vacant vehicle detected...", and plays `VOICE_UNIT_DETECTED`,
  `vc_u_det.wav`.
- **Why it matters.** Enter captures that target
  ([27-ownership.md](27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured)).

*Measured*:

- The four commands are bound to Tab, E, T and the right button in
  `ui_other.man` and `addition.man`; `ui_other_d.man` puts the friend on F.
- The three sounds are named in `ui/game_resources.cfg`.
- The constants are `varset.var`'s.
- **On Mission 01** only `Enm` is hostile to `Plr`, and its one unit is
  `tut1_e1`. E finds nothing else. The target dummies (`Trgt`) are neutral to
  the player. Tab, the right button or the nearest-listed rule picks them.

## How the game colours what it marks — *read*, and *measured*

**One rule gives every mark its colour** (`iron3d.dll:0x10065440`, *read*). It
takes the viewing clan and the marked object's clan and returns a Direct3D
colour, `0xAARRGGBB`. Every one of its six callers passes the player's clan
(game `+0xad0`) as the viewer. The tests run in this order, and the first that
holds decides:

| the marked object's clan | colour | r, g, b |
|---|---|---|
| the viewer's own | `0xff8080ff`, light blue | 128, 128, 255 |
| type 0, nature (`0x100394b0`) | `0xffffff00`, yellow | 255, 255, 0 |
| type 3, neutral (`0x100394a0`) | `0xffa0a0a0`, grey | 160, 160, 160 |
| its word towards the viewer is 1, neutral (`0x10039460`) | `0xffff00ff`, magenta | 255, 0, 255 |
| its word is 2, allied (`0x10039480`) | `0xff00ffff`, cyan | 0, 255, 255 |
| its word is 0, hostile (`0x10039440`) | `0xffff0000`, red | 255, 0, 0 |
| any other word | `0xffffff00`, yellow | 255, 255, 0 |

- **The type comes first.** A neutral clan is grey whatever its words, and a
  nature clan yellow.
- **The word is the marked clan's.** The tests ask the object's clan record's
  SuperAI (slot 8) for its word towards the viewer. After loading, every pair
  of clans holds the same word both ways
  ([Clan relations](#clan-relations-the-files-words-straight-through--read-and-measured)),
  so the direction does not change a shipped mission's colours.

**On Mission 01** (*measured*), as the player (`Plr`) sees them:

- the five target dummies (`Trgt`, type 2, word 1) are **magenta**;
- `tut1_e1` (`Enm`, type 2, word 0) is **red**;
- `helic` and `tut1_mf1` (`Ntrl`, type 3) are **grey**;
- the hero and the bridge (`Plr`), and the two bots once captured, are
  **light blue**.

**Where the rule is used** (*read*: its six callers):

- **The cockpit radar** (`0x1003fb90`, one of the HUD widgets `0x10043b20`
  draws). Each entry of the driven unit's target list is placed at its bearing
  and distance, as a small mark in the colour of its owner word's clan
  (`0x100402bd`). The current target's mark also gets an outline in the same
  colour (`0x100403d4`, `0x100404d1`). A flyer's mark is a cross and any other
  unit's a square (`0x10075f70`,
  [35-hud.md](35-hud.md#the-radar--read-and-seen)).
- **The target panel** (`0x10040f30`). The widget `0x10040940` hands it the
  driven unit's current target, list `+4`.
  - **Where.** A 150 × 174 panel at the bottom left of the HUD's 640 × 480,
    (0, 306) to (150, 480). It shows the target through a camera in
    (9, 315)–(137, 443).
  - **The frame.** The target is framed by a square outline in its colour
    (`0x100415a8`). Over the first second after the panel's clock (`+0x2c4`)
    restarts, the frame eases in from the middle of the screen, (320, 240).
    After that it is a square of half-side 200 × a scale about the target's
    projection; a scale below 0.025 is ~~made 0.1~~ held to 0.025 (*corrected* 2026-12-28),
    one above 1.1 to 1.1.
    The whole panel, the frame's scale included, is read in
    [35-hud.md](35-hud.md#the-target-panel-and-the-players-own-unit).
  - **The sister widget** (`0x10040a40`) shows the driven unit itself, with no
    frame, in the panel at the bottom right, (490, 306)–(640, 480).
- **The unit marker** (`0x10077d80` for units, over every unit record by
  `0x1007d5e0`; `0x10034900` for buildings). In the rule's colour
  (`0x10077e71`) it draws:
  - **Brackets.** page9's bracket, the 14 × 28 at (55, 0) of `ui/ui.lib`'s
    `ui_tex9.tex`, cut by the HUD's loader `0x100433a0`. One stands to the left
    of the unit's projected centre and one, mirrored, to its right, 28 tall
    about the centre. The gap either side is 44 × a figure the record answers
    for the camera distance ([below](#the-unit-markers-layout--read-and-measured)).
  - **Signs**, for a clan of type 1 or 2: the clan's sign, which the clan
    record's `+0x14` indexes, and a class icon by `Type` (transport
    `0x1002000`, builder `0x1004000`, anything else).
  - **Bars** below: page9's 27 × 16 bar frame tinted blue, then a green
    (30, 180, 80) and an orange (255, 130, 50) bar. A unit of the player's
    clan is also named in green.

  Where each stands, and what the figure, the frame and the signs are, is
  [below](#the-unit-markers-layout--read-and-measured).

  **Only two units get one.**
  - A unit **selected** in the commander's view: its record's `+0x80` is 1.
  - The unit under the **mouse cursor**, the cursor object at game `+0x24`,
    which `0x1008da40` fills. In view states 1, 3, 4 and 6, the cockpit's, the
    cursor picks nothing (`0x1008daa4`–`0x1008dac8`).

  It skips the player's own hero. It also skips a unit neither of the player's
  clan nor in the list at the player clan record's `+0x54` (`0x1007e660`,
  `0x10039370`). That list holds the ids on the contact lists of the player's units,
  bunkers and towers, emptied on every pass of the game's run loop and refilled by each
  record's target-list takt, so it is what the clan's radars last answered
  ([35-hud.md](35-hud.md#the-panel-in-the-cockpit--read-and-seen)).
- **The map** (`0x10077690` for units, `0x100347f0` for buildings): each mark
  in the rule's colour. A selected unit is outlined in white, and a hero in
  green.

**In the cockpit the target is not bracketed in the world** (*read*, as a
search). The screen projection (`0x100cd1a0`) is reached from:

- the target panel (`0x100414b1`);
- the unit marker (`0x1007e03f`);
- the right button's pick (`0x10091a20`);
- a commander's screen (`0x1004f75b`);
- the guided lock (`0x1009ce77`).

Its four other calls come from two functions beside it (`0x100cd260`,
`0x100cd2a0`) that no call reaches and no dword in the image points at.

**The guided lock** (`0x1009cd30`, run for each weapon slot) draws four 9 × 9
corners. As the lock counts they close from the HUD's (30, 30)–(630, 450) onto a
40-pixel square about the target. Their colour is green, (20, 205 + 50 × the
lock's share, 20). While locking it plays `TARGET_ZOOM` every 0.35 s, and once
locked `TARGET_READY` every 0.2 s (`0x1009d0bc`, `0x1009d15b`). Only a gun whose
round carries a seeker draws one
([35-hud.md](35-hud.md#the-guided-lock--read)).

So **a first-person target shows three ways**: as its radar mark's outline, as
the target panel's frame, and, for a guided gun, as the lock's corners. The
first two take the rule's colour.

### The unit marker's layout — *read*, and *measured*

`0x10077d80` works about the unit's projected centre (cx, cy) in the 640 × 480
layout, which `0x1007dff0` gives only while it lies on the screen
(0 ≤ x ≤ width, 0 ≤ y ≤ height, `0x1007e079`–`0x1007e0bd`).

**The gap g** either side of the centre is 44 × the figure the record's slot 5
answers for the distance d from the camera's place to the unit's bounding
centre (`0x1007e0e2`–`0x1007e136`, `0x10077e4c`). A unit record's slot 5
(`0x10075650`, vtable `0x100e64d0`) answers 2 ÷ d × 30 = **60 ÷ d, never less
than 0.3**. So g = 44 at 60 m, and at 200 m or more it stays 13.2; nearer than
60 m it grows past 44 with nothing to hold it. A building record's slot 5
(`0x10033800`) is 2 ÷ d × 300, never less than 0.2, for the building marker
`0x10034900`, ~~which is not read further here~~ *read* 2026-12-28. It marks the building
selected and the one under the cursor (`0x1007db00`), and none whose owner word is `0xfffe`, that
the clan does not see (`0x1007e660`) or whose property `0x20c` is not 0. Its brackets, frame, bars
and name stand as a unit's below. In place of the signs and the class icon it has one icon at the
icon's place, its Type's from the map (`0x1009f4c0`, the cells at `0x1010b660`), whatever its
clan's type.

With L = cx − g − 14, the left bracket's left edge, each piece stands at:

| piece | from | to | art | tint |
|---|---|---|---|---|
| left bracket | (L, cy − 14) | (cx − g, cy + 14) | page9 (55, 0) 14 × 28 | the rule's |
| right bracket, mirrored | (cx + g + 14, cy − 14) | (cx + g, cy + 14) | the same | the rule's |
| the clan's sign | (cx + g + 14, cy − 14) | (cx + g + 30, cy + 2) | `icons` (32 i, 224) 32 × 32 | the rule's |
| the class icon | (cx + g + 30, cy − 14) | (cx + g + 46, cy + 2) | `icons` (24, 0), (48, 0) or (72, 0), 24 × 24 | the rule's |
| the bar frame | (L, cy + 16) | (L + 27, cy + 32) | page9 (0, 0) 27 × 16 | `0xff0000ff`, blue |
| the life bar | (L + 1, cy + 18) | (L + 1 + p ÷ 4, cy + 21) | a fill | `0xff1eb450` |
| the battery bar | (L + 1, cy + 22) | (L + 1 + 25 f, cy + 25) | a fill | `0xffff8232` |
| the name | (L + 6, cy − 14 − H) | | `GAME_FONT` | `0xff00ff00` |

- **The frame** is the HUD's first sprite, cut from page9 at (0, 0), 27 × 16
  (`0x100434e1`), the bracket's neighbour: two empty slots, one over the other,
  that the bars fill.
- **The bars.** p is the life percentage (`0x1007e980`, the nearest whole
  number to 100 × property `0x31`), so a whole life is 25 wide. f is property
  `0x73`, the batteries' fill
  ([35-hud.md](35-hud.md#battery-the-orange-arc--read)); a unit with no
  battery draws none.
- **The signs, the icon and the name need a clan of neither type 0 nor 3**
  (the clan record's `+0xc`, `0x10077f46`–`0x10077f4f`): nature's and a
  neutral clan's units get brackets and bars only.
  - **The clan's sign** is one of eight 32 × 32 cells along y 224 of `ui/ui.lib`'s
    `icons.tex`, cut by `0x10065230` into the screens' `+0x20` and indexed by
    the clan record's `+0x14`. As a mission loads, a single-player game gives
    clan *i* sign *i* (`0x100a2407`); a network game takes each clan's from the
    session's table (`0x100a23e1`). *Measured*: the most clans a shipped mission
    has is 6, and every one of the eight cells has ink; they are round emblems
    (*seen*).
  - **The class icon** is one of the 24 × 24 cells `0x10064fd7` cuts along y 0
    of `icons`: (48, 0) the stacked crates for a transport, (72, 0) the crane
    for a builder, and (24, 0) the crossed swords for anything else (*seen*).
  - **The name**, the behaviour's (`+0x44` slot 41), only for a unit of the
    player's clan, is indented 6 from L and stands H above the bracket's top:
    H = (the font's height + 2) ÷ the display's vertical scale, the height
    being `GAME_FONT`'s header word, its slot 3 (`Ngi32.dll:0x10010d50`,
    `+0x103c`).

The recording's builder at 186.5 s
([42-selection.md](42-selection.md#the-selection--read), *seen*) shows the
pieces the table places: blue brackets, "SWB-2 Builder" in green, its class
icon, and its green and orange bars. Its frame was not measured against the
offsets above.

## Not established

- ~~How the mission file's 0/1 relation words become the runtime's 0 and 2.~~
  Answered: the file holds 0, 1 and 2, and they pass straight through
  ([Clan relations](#clan-relations-the-files-words-straight-through--read-and-measured)).
- ~~How the HUD marks the player's target, and what plays `TARGET_READY` and
  `TARGET_ZOOM`.~~ Answered: the cockpit radar outlines its mark and the target
  panel frames it, in one colour rule by clan; the guided lock's corners play
  both sounds
  ([How the game colours what it marks](#how-the-game-colours-what-it-marks--read-and-measured)).
  Still open there:
  - ~~the radar mark's shape (`0x10075f70`)~~, answered in
    [35-hud.md](35-hud.md#the-radar--read-and-seen);
  - ~~the target panel frame's scale~~, answered in [35-hud.md](35-hud.md);
  - ~~the unit marker's gap (the record's slot 5)~~ — **read**: 44 × max(60 ÷ d,
    0.3) for the camera d from the unit; with it the bar frame (page9's (0, 0)
    27 × 16, tinted blue), the clan's sign (clan *i*'s is `icons`' 32 × 32 cell
    *i* along y 224) and where the name, sign, icon and bars stand
    ([The unit marker's layout](#the-unit-markers-layout--read-and-measured));
  - ~~what fills the clan record's list at `+0x54`, which decides which other
    clans' units get a marker~~ — **read**: the clan's units' radar contacts,
    rebuilt on each pass of the run loop
    ([35-hud.md](35-hud.md#the-panel-in-the-cockpit--read-and-seen)).
- ~~What the unit record's `+0x98` is: the right button's ray's start.~~
  **Read**, and **measured**: the radius of the unit's bounding cylinder, the
  seventh float interface `0x18` slot 12 hands the record's bind
  (`iron3d.dll:0x1007e5c8`–`0x1007e5d6`). The mesh stands the cylinder along
  the longest side of the box it joins from every part's header box, and its
  radius is half the diagonal of the face across (`AniMesh.dll:0x10009941`–
  `0x10009e47`): 1.449 on Mission 01's hero, 6.649 on Mission 04's HQ, 8.868 on
  the L-2f
  ([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).
  ~~Its `+0x94`, the margin~~ — **read**: the radius the sphere interface
  `0x20` slot 3 answers as the record is bound, the unit's node sphere
  (`0x1007e5f2`–`0x1007e60e`), 11.65 on the L-2f; leaving and the game frame
  read it too ([39-boarding.md](39-boarding.md#leaving--read)).
- What the player's map and radar display show. `IArealMap`'s side of the
  radar report is answered ([above](#what-the-ai-does-with-it--read)), but
  `iron3d.dll`'s drawing was not read. One negative, as a search:
  `iron3d.dll` never makes the two radar queries the behaviour makes —
  `IControl` slot 10 with id `0x10` for the contact list, slot 4 with id 8 for
  the range — where the same search finds both in `Behavior.dll`
  (`0x1002336b`, `0x10023243`); so the cockpit does not draw the radar
  component's scan in that form. ~~The cockpit radar~~ is answered in
  [35-hud.md](35-hud.md#the-radar--read-and-seen): it draws the driven unit's
  target list about the camera's heading, and its `RADAR` string
  (`0x1004011d`) is a sound's name, not a label. ~~The map~~ is answered in
  [35-hud.md](35-hud.md#the-satellite-map): the minimap tinted green at the
  top right, with the player's own units and buildings marked in the rule's
  colours.
- ~~What asks an AI machine's device manager to switch camouflage *on*.~~
  Answered: the unit takt's engagement check
  ([When the AI wears it](#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)),
  and **seen** on two wingmen in training mission 1, and 2026-12-20 on an enemy's:
  *Interception*'s two transports, which have no gun, in the ground's rock until the hero is
  within 150 m (Part 7, 144.5–146.983 s;
  [07-objects.md](07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- ~~The three signatures, and who the rule hides at a radar's range.~~ **Measured**: 0 of
  382 go unseen; a rim of at most 4% with the shield on, and down to 0.33 of the range under
  camouflage ([Who the rule hides](#who-the-rule-hides--measured)).
- ~~How much a building weighs, for the mass a radar weighs: it has no root controller.~~
  **Read**, and **measured**: its agent's, the `bu_*` record its `FORT` record names, whose
  life system the building hands out for its own (`Terrain.dll:0x10055e95`, `0x10057cf6`);
  74 of the 76 assemblies weigh 75.8 million kg or more, and the other two cannot be loaded
  and are placed nowhere ([Who the rule hides](#who-the-rule-hides--measured)).
- ~~Whether scenery is among a radar's contacts.~~ **Read**: never. The player's list asks its
  radar for world classes 3 and 4, the AI's for 4 alone, and a tree or a stone is class 10
  ([A scan is a sphere](#a-scan-is-a-sphere-a-falloff-and-three-tests--read)).
- ~~Why the target dummies are not on the recording's radar.~~ **Seen**: they are, from
  136.1 s, once inside the hero's 300 m; at 128 s none was
  ([Who the rule hides](#who-the-rule-hides--measured)).
- ~~Where the radar module's list of every kept contact (`+0x3c`) is
  emptied.~~ Answered: nowhere, and its only reader is dead code
  ([above](#what-the-ai-does-with-it--read)).
- ~~Class 17 on projectiles.~~ Answered in
  [29-weapons.md](29-weapons.md#guided-rounds-differ-in-how-hard-they-steer--read-and-measured):
  a missile's seeker, `cos(value 0)` its cone. It does not use the detection
  test above.
- ~~What would move a SuperAI's attitude from one relation band to another:
  nothing was found writing the two change fields its takt applies
  (`ai.dll:0x10005f46`, `0x10005f60`).~~ Answered: **being shot, and nothing
  else**. The decrease field has one writer in the whole install,
  `ai.dll:0x10001fe0` (the SuperAI's vtable slot 13, `0x100341b8 + 0x34`),
  which adds a fixed 0.004 for every hit a unit takes and ignores the amount
  `Behavior.dll:0x1000658c` passes it; the increase field is written only to 0.
  The earlier search missed it because the compiler folds the array's base into
  the index (`add eax, 0x44; shl eax, 4`), so neither offset is an operand
  anywhere ([What moves an attitude](#what-moves-an-attitude-being-shot-and-nothing-else--read)).
  ~~*Not established*: the random source of the takt's 0–999 ms jitter.~~ **Read**:
  `ai.dll`'s own `rand()`, never seeded
  ([34-progression.md](34-progression.md#when-the-mission-handler-runs--read)).
