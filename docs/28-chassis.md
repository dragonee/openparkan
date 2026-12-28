# Chassis

A robot is a chassis with a turret on it, internal parts inside it, and guns on
the turret ([07-objects.md](07-objects.md#unitsdat--unit-and-building-assemblies)).
This page is the chassis: the families, the slots each one offers, what they
weigh and cost, where the research tree puts them, and what a chassis
contributes to the unit it carries. Speed and load are in
[24-motion.md](24-motion.md), hit points, shields and armour in
[26-damage.md](26-damage.md), battery and engine draw in
[23-economy.md](23-economy.md).

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured*
is re-derived by `openparkan verify`, *read* comes from the disassembly at the
address given, *guess* fits the evidence and is not established.

## The families — *measured*

A chassis is a `BTLU` record in `objects.rlb` (`r_t_*`, `r_l_*`, `r_m_*`,
`r_b_*`, `r_h_*`) whose mesh, damage table and controller live in `bases.rlb`.
Its **sixth slot names a behaviour profile** in `behpsp.res`, and the profile's
`ChassisType` is its locomotion:

| profile | `ChassisType` | chassis | also |
|---|---:|---|---|
| `chas_fly.var` | 1 | every flyer and the Tiny Helicopter | `CanFly`, `CanStrafe` |
| `chas_wlk.var` | 2 | walkers, the Tiny Spider, the Transformer, the Small Tower, the hero | `CanJump`, `CanStrafe`, `WalkChassis` |
| `chas_wel.var` | 3 | wheeled | — |
| `chas_trk.var` | 4 | tracked | — |
| `chas_worm.var` | 5 | none shipped | `Worm` |

All 24 robot chassis records carry one, and on the 23 that `objects.dlb` names
the profile agrees with the name (*measured*). The animals name `chas_wlk` or
`chas_fly` the same way.

The size letter is the third character, and it is also the size of the turret
the chassis carries: **318 of 318** turrets on shipped robots share their
chassis's letter (`t`, `l`, `m`, `b`, and `h` for the hero) — shuffled, 86 do.
Nothing in the load path enforces it; the data never breaks it. What keeps it
so is, by the look of it, the robot constructor screen, which offers parts by
name ([below](#what-the-label-is-not--read-as-a-search)).

## A chassis declares its slots — *measured*, and *read*

A chassis's controller carries **six labelled component records**, all on node
0, one per internal-part family, each on the class that family is
([13-control.md](13-control.md#the-component-record)):

| label family | class | the part that fills it |
|---|---:|---|
| `i_eng_<s>` | 5 engine | an engine |
| `i_pws_<s>` | 19 battery | a power store |
| `i_fsh_<s>` | 9 fight shield | a shield generator |
| `i_dsh_<s>` | 10 detection shield | a detection shield |
| `i_rps_<s>` | 15 repair | a repair unit |
| `i_arm_<s>` | 27 armour | armour |

The hero declares the last five (its engine is a built-in, unlabelled one of
power 0.1); the two hero targets `r_h_01` and `r_h_03` declare only an engine.

**The label is the slot.** On all 320 robots with a chassis root, **every one of
the 1,889 internal parts on the chassis starts with one of its chassis's labels,
and no label is filled twice** — `i_eng_b_03` into `i_eng_b`. Given another
size's chassis instead, 1,878 would not fit. So the label's size letter says
which size of part a slot takes:

| chassis | engine | battery | shield | det. shield | repair | armour |
|---|---|---|---|---|---|---|
| tiny `r_t_*` | l | l | **t** | l | l | **t** |
| small `r_l_*` | l | l | l | l | l | l |
| `r_l_07` (S-7f) | **b** | b | b | b | b | b |
| medium `r_m_*` | m | m | m | m | m | m |
| large `r_b_*` | b | b | b | b | b | b |
| hero `r_h_02` | — | l | l | l | l | l |

Radars and deflectors do not go on a chassis: they fit on the turret, which
declares their slots the same way ([30-turrets.md](30-turrets.md)).

### What the label is not — *read*, as a search

The component parser keeps a copy of the label on the component object
(`+0x30`, `Control.dll:0x10021f00`), but nothing found compares it:
`Control.dll`'s one string compare (`0x1003a670`) is called only on
`(archive, member)` pairs in its resource caches, and a loaded part is
appended, not matched to a slot (next section). Neither `AniMesh.dll` nor
`Behavior.dll`, which send the parts, looks at a name's letters.

**The robot constructor offers parts by name prefix** — *read*, in outline.
Its page builder (`iron3d.dll:0x10048220`, called from `0x1004cd00` with a
page item's name at `+0xc4`) works like this:

- **A turret page.** A name starting `e_tur_` lists the catalogue entries
  starting with the name it was given (`0x10049126` into `0x1008a780`, which
  walks the item list and keeps the matches).
- **The chassis page.** It offers the prefixes `r_t`, then `r_l`, `r_m` and
  `r_b` as a four-way grade rises (`0x10048b38`).
- **Guns.** `e_gun_` is built the same way (`0x10048311`).

The screen those pages fill, with its two panels of six tabs, the project in
the middle and its buttons, is [37-designer.md](37-designer.md).

So the size letter and the slot label are kept by what the editor offers,
not by what the engine accepts. ~~Where each page item's name comes from is not
traced.~~ Answered in [38-designs.md](38-designs.md): the turret and gun pages
are keyed on the sockets' mesh labels (`e_tur_bb`, `universal_bl`), the
internal-part pages on the slot labels, and a chosen chassis or turret fills
each slot with its `<label>_df` part.

**The slot records carry defaults** — *measured*. Every chassis's engine slot
is value 1 at power 20, its battery 10,000 at 250 a second, its repair slot 1
point a second at 1 a point, its armour `(0, 1, 0)` (no reduction), its
detection shield all zeros; its fight shield grows with size — tiny 100 a
sector recharging 10, small 200/20, medium 300/30, large 500/50, the hero
1,000/100, all at 2 a point.

A few chassis carry more than the six: the Transformer, the L-7f, L-8f and S-7f
a second store of 1,000,000 at 1,000 a second, the Small Tower a generator;
every wheeled and tracked chassis and most flyers unlabelled class-3
records naming wheel, track or rotor nodes. `r_l_06` (S-6f) is a whole unit in one controller —
turret, camera, radar, deflector, detection shield and two guns — and no
assembly uses it.

### The class-3 records turn the wheels — *read*, and *measured*

Class 3 is `CICLS_SIMPLE`. The factory builds it, like every class without a
case of its own, as the plain 0xa4-byte device (`Control.dll:0x10020800`,
vtable `0x1003c448`). Each step (slot 11, `0x10020900`) it moves the section-2
channels its entries name by a mix of the machine's motion:

- **What the flags word picks.** Its bytes 1 and 2 each pick a source
  (`0x10020d90` into `0x10020ea0`):

  | byte | source |
  |---:|---|
  | 2–4 | spin about x, y, z |
  | 5–7 | the same, negated |
  | 8–10 | the lean on x, y, z ÷ triple 6 ([24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)) |
  | 11–13 | velocity x, y, z ÷ the authored top speed |
  | 14 | the speed ÷ the top speed, as lengths |

- **How they combine.** The two are weighted by the floats at record `+0x24`
  and `+0x28` into the device's **rate**, which scales how far each step moves
  it ([below](#what-a-devices-value-turns--read-and-measured)). A byte below 2
  picks nothing: byte 1 then stands for 1 and byte 2 for 0, so a record with
  both at 0 advances at a constant rate.
- **Byte 0.** When it is set, byte 0's source is written straight into the
  value instead. A byte 0 of 1 holds the progress where it is and sends each
  channel the ground gap of a contact instead: a suspension
  ([below](#a-wheel-rides-its-contacts-gap--read-and-measured)).

*Measured*: **72 class-3 records**, 71 on 11 chassis and one on the medium
MTP building. Every one has zero power, and zero values but for eight of the
flyers' records, whose first value is 0.5.

| flags | gains | on | reads as |
|---|---|---|---|
| `0x01070C00` / `0x02040C00` | 1 and 0.5 | the drive wheels and tracks of all six wheeled and tracked chassis, left and right | forward speed ∓ half the turn: skid steering |
| `0x00000004` | — | two wheels of the Small Wheel Chs and four of the Medium | set to the turn rate: steering |
| `0x00000001` | 1 and 1 | a node above every wheel of the three wheeled chassis, and the four belts of the M-42t and the L-42t | the gap under its contact: a suspension |
| `0x8000000C`, `0x8100000C`, `0x8200000C` | — | engines and wings of four flyers | a switch on forward speed ÷ top: they tilt |
| `0` | 1 | the T-2's two rotors, and the building's | a constant: they spin all the time |

So the unlabelled records are animation, not slots.

### What a device's value turns — *read*, and *measured*

**The device is an item, stepped.** Class 3 is built as the base item, the
same object a door, a control pod or the hero's arm is
([29-weapons.md](29-weapons.md#the-button-reaches-the-selected-guns),
[27-ownership.md](27-ownership.md#capture--read)), and the radar's constructor
(`0x10024310`) calls it too and keeps its update: the radar's vtable
`0x1003c800` differs from the item's `0x1003c448` only in slot 0. The update
does not run every tick. Each machine tick (`0x1000bcf0`) hands the game
time to the **time driver** (`0x1002d260`, called at `0x1000c745`), and the
driver, for each device whose last step has ended, plays its channels to that
time, starts the next step at the old step's end, and runs the **update**
(slot 11, `0x10020900`). Several steps run in one tick if the tick is long.

**The update** keeps a progress (`+0x94`, 0 at construction) and a switch word
(`+0x50`):

- **When it does nothing.** The word is 0, or the device's node is destroyed
  (slot 2, `0x10021820`, 1 at a life of 0). The first step it runs, and the
  first it skips after running, each run a section-5 group from the record's
  `+0x10` and `+0x14` (`0x1002095a`, `0x10020931`, `0x100221e0`); every one
  of the 72 class-3 and 76 radar records has −1 in both. A rate below 1e-9
  (`0x1003b380`) also does nothing.
- **The word.** The constructor sets it to **5** (`0x10020832`) and the parser
  replaces it with the record's `+0x18` unless that is −1 (`0x10021d86`).
  *Measured*: all 72 class-3 records and all 76 radar records hold −1, so
  every one runs in 5. Across the install's 1066 components only 30 set the
  word at all: the 24 class-25 records set 0, the hero turret's four class-24
  arms set 33, and **the two towers' class-29 masts set 9**, open and
  bouncing, which their behaviour replaces with 1 before it can bounce
  ([below](#what-stops-a-towers-mast-at-the-top--read-and-seen)).
- **Byte 0 clear.** The progress moves by **0.45 × rate** (`0x1003c488`) while
  the word's low bits are 1, back by it while they are 2 (`0x10020a28`). Then
  the word's bits `0xc` pick what an end does: **4 wraps** the progress once
  into 0–1; **8 bounces**, holding it at the end and swapping the low bits; any
  other value holds it and clears the word, which is how an arm or a door
  stops. So a word of 5 is open and wrapping: the progress goes round for
  ever.
- **Byte 0 set.** The progress is the source byte 0 picks, outright
  (`0x100209ea`).
- **What each channel is sent** (`0x10020bc1`), by byte 0:
  - **0** — the progress;
  - **2 and up** — the progress ÷ the channel's span, plus its initial value;
    or, with the flags word's top bit set, **a switch: 0 below the channel's
    initial value and 1 from it** (`0x10020bf0`);
  - **1** — the channel's initial value plus the ground gap of the contact whose
    control point is the channel's second, over its span (`0x10020c25`); its
    initial value where no contact has that point
    ([A wheel rides its contact's gap](#a-wheel-rides-its-contacts-gap--read-and-measured)).

  The value is held to 0–1 (the link's wrap byte, `+0x10`, is left 0 by the
  parser, `0x10021e49`), and the channel runs from where it is now to it.
- **How long the step lasts** (`0x10022120`): the longest over the channels of
  1000 × |to − from| ÷ (|rate| × the channel's rate) ms, the short way round
  on a channel flagged 1 (a gap over a half counts as one minus the gap); **100 ms**
  if that is under a millisecond (`0x10020d72`). The driver keeps
  1 ÷ the length (`0x100221b0`).

**Playing the step** (`0x10021a30`): at time t the phase is s = (t − start) ÷
length, or 1 once t reaches the end; each channel's value is from + s × (to −
from), the short way round and wrapped once into 0–1 on a wrapping channel,
held to 0–1 otherwise. It is then offered to the node as every channel's is: a
wrap or a hold by the channel's flag 1, 1 − v by flag 2, and the node plays
first + v × (last − first) on its own segment
([07-objects.md](07-objects.md#how-the-engine-plays-it--read),
[30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)). The
item's slot 12, which a turret uses for its strafe offset, is 0.0 here
(`0x10021810`).

**So the speed is the rate times the channel's rate** (*derived*). With byte 0
clear, a step of 0.45 × rate lasts 450 ÷ the channel's rate ms, whatever the
rate: the value
moves at |rate| × the channel's rate a second, linearly within each step. A
wrapping value a step moves by more than a half would play backwards, since a
step goes the short way round; that needs a rate above 1.11, which no constant
device has.

**On a computer long on, a fast belt does not keep it** (*read* 2026-12-28, and *measured* over the install's
records). The end of a step is a sum in singles on the uptime (`0x10022180`), as a machine's state step is
([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)), so it is rounded to the
clock's step while the progress moves by the whole 0.45. How fast each turns for its rate, by how long the
computer has been on:

| what turns | its step, ms | 1 ms, to 4.7 h | 4 ms, to 18.6 h | 8 ms, to 37.3 h | 16 ms, to 3.1 days | 32 ms, to 6.2 days |
|---|---:|---:|---:|---:|---:|---:|
| the S-42t's belts | 4.5 | 1.13 | 1.13 | **0.56** | **0.05** | **0.05** |
| the M-42t's | 8.75 | 0.97 | 1.09 | 1.09 | 0.55 | **0.09** |
| the L-42t's | 23.4 | 1.02 | 0.98 | 0.98 | 1.46 | 0.73 |
| the T-2's rotors | 61.6 | 0.99 | 1.03 | 0.96 | 0.96 | 0.96 |
| the wheels of `r_l_03` | 64.5, 76.9 | 1.01, 1.00 | 1.01, 1.01 | 1.01, 0.96 | 1.01, 0.96 | 1.01, 1.20 |

The other wheels, the radars and every door, rotor and vane of a building stay within 0.4%. The 0.05 and the
0.09 are *derived*: a step the clock cannot hold ends where it began, which is under a millisecond, so it
takes the idle 100 ms, 96 on those clocks. openparkan turns them all at their rate.

### Every component is stepped, not only a device — *read*, and *measured*

The class a component carries decides what it *is*, not whether it steps. The
component factory (`Control.dll:0x1002d4b0`) switches on the class through a byte
table at `0x1002d864` into fourteen cases, and **every case ends at `0x1002d70a`,
which appends the component to the controller's timed list** at `+0x5bc`. The time
driver walks that list whole. Four of the fourteen cases build the plain base item
and keep its update: class 3 and class 12, 13, 28, 29 and the rest through the
default case (`0x1002d6ec`), class 8 the radar (`0x1002d5b8`), class 5 the engine
(`0x1002d6ae`) and class 26 (`0x1002d63f`); their four vtables — `0x1003c448`,
`0x1003c800`, `0x1003cdf8` and `0x1003ce38` — are the only ones in the module that
carry `0x10020900` in slot 11.

So a class its owner never looks at still turns what it names. *Measured*: twelve
classes name section-2 channels across the install, and two of them are filed by
neither a building nor a robot — **class 26**, a building's efficiency, on nine
records, and **class 29** on two. Class 26's nine are the three mines' rotors, the
Main Teleport's twenty-eight rings and `fr_e_brige`'s hub; class 29's two are the
Small and Large Towers' gun masts. `CBuilding` files classes 12 and 13 and no other
(`Terrain.dll:0x100583a2`), and a robot's own device list is classes 3 and 8, so a
reader who files components the way their owners do steps neither. Class 29 does
have a keeper, in a third place: the behaviour's place set switches it once
([below](#what-stops-a-towers-mast-at-the-top--read-and-seen)).

**A building's deflector is a third that turns** (*read* and *measured* 2026-12-13, and
*seen*). Its class, 21, is the base item as well, one more case of the factory
(`Control.dll:0x1002d599`, its pointer kept at `0x1002d5a0` as the shield's deflector is),
and it was passed over here because it comes in a part of its own. All eleven external
deflectors, `u_*_def_*`, whose controllers are seven of `parts.rlb`'s (the Outpost's, the
institutes', the mines', the factories' and the storages' share `u_all_def_a_01.ctl`),
have the same two records: a class-21 component on node 1, and a channel that plays node 1
through frames 0 to 4 at 0.5 a second over 2π, wrapping. An external part's components join its
building's timed list ([below](#a-fitted-part-takes-over-its-slot--read-and-measured)),
so on **63** buildings' roofs a hub and its vanes go round **once in two seconds**, hung
with the sparks of the part's own load group
([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)). The Main
Teleport's is the mast's head, which is why its mast looks closed at one moment and
spreads red vanes at the next. *Seen*: "Let's Play - Parkan: Iron Strategy, Part 4"
(Qqs8_i9IeUU), 16:18.0 to 16:19.55, at 20 frames a second: the vanes stand broadside at
16:18.05, 16:19.05 and edge on at 16:18.55 and 16:19.55, half a turn a second.

**When the picture moves between steps** — *read* 2026-12-15: on every tick for 100
ticks after the object was last drawn, which its own render sees to, and otherwise only
as each step starts
([below](#when-the-picture-moves-between-steps--read-and-seen)). **It turns smoothly**
(*seen* 2026-12-13): the same deflector, whose step would be 162° too, moves on by about
9° in every one of 32 frames a twentieth of a second apart.

**The faces follow the nodes, whatever turns them** — *read*, with a door for
the control, and *measured*. The game keeps no collision solid to bring up to
date: a node's faces stay in the node's frame and are carried through its matrix
as they are asked for. The way from an item to its faces has no class in it.

- **The item plays.** The driver calls the base item's playback directly
  (`Control.dll:0x1002d29e`, `0x10021a30`), and it offers each channel's value to
  the node through `IAnimation` slot 10 (`0x10021c97`,
  `AniMesh.dll:0x10005630`). A door (class 12) and a rotor (class 26) reach that
  one call site alike.
- **The node goes stale.** The slot stores the value and calls `0x1000a2a0`,
  which clears the node's `+0x110` and sets the object's `+0x1fc`. No key is
  worked out and nothing is built.
- **Every reader runs the walk first.** The walk (`0x10008b30`) does nothing while
  `+0x1fc` and `+0x1fd` are clear (`0x10009018`–`0x1000902a`); otherwise it keys
  the stale nodes, multiplies the chain and clears both (`0x10009387`). It is the
  first call of the walk-face test (`0x1000ccc3`), the push-out (`0x1000d424`),
  the segment query (`0x10013efe`) and the ground query (`0x10013ff1`), the four
  ways in to a face, of its eleven callers in the module.
- **The visitors read the matrix.** The node visitors take a slot's sphere through
  the node's `+0x20` as they test it (`0x1000cf31`), and the gather turns each face
  into the world (`0x1000e0c0`).

So the cost is **one walk an object a frame**, on a frame in which a channel moved,
paid by the first reader and nothing by the rest. **The door is the control:** the
same four readers are how a door's leaf stops a mover, and `CBuilding` adds only
the test that lets its faces go while it is open
([24-motion.md](24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
The pair's face source, though, is not the agent's mesh but `CBuilding`'s own interface
`0x18`, whose slot 6 walks the building cell by cell
([below](#a-buildings-faces-are-met-cell-by-cell--read); *corrected* 2026-12-15).

*Measured*: the nine class-26 records that name channels turn 3205 level-0 faces,
every one with triangle flags 0, so they stop and push a mover like any wall:
`fr_l_mtp`'s five records 2689 of them, the mines' 120, 108 and 108, `fr_e_brige`'s
hub 180. A second computer turns 12 to 16 faces flagged 4, which a mover passes,
and each tower's mast 208 or 236.

openparkan keeps its faces in the world, so it works out again the faces of a node
whose pose has moved (`Solid::follow`), which the game's walk does not have to do:
2689 faces at most, on one building, a step.

**What turns, and how fast** — *measured*, then *derived* from the read
update:

| device | record | channel: node, frames | channel rate, span, flags | turns |
|---|---|---|---|---|
| T-2 rotor, top | `r_t_02` class 3, flags 0, gains 1 and 1 | `Tup_m1o1`, 2–6, −90° about z a frame | 7.3, 2π, wrap | **7.3 turns a second** |
| T-2 rotor, bottom | the same | `Tdn_m1o1`, 2–6, +90° a frame | 7.3, 2π, wrap | **7.3 turns a second**, the other way |
| MTP building | `fr_m_mtp` class 3, flags 0 | node 11, 0–4, −90° a frame | 0.4, 2π, wrap | 0.4 turns a second |
| a robot turret's radar dish | the turret's class-8 slot, flags 0, gains 1 and 1 | `TTrad`, `TMrad`, `LTrad`, `BTrad`, …, four frames of −90° or +90° | 0.5, 2π, wrap | **0.5 turns a second** ([25-sensors.md](25-sensors.md#the-dish-turns-while-the-radar-runs--read-and-measured)) |
| M-2f engines, left and right | `r_m_02` class 3, `0x8100000C` / `0x8200000C` | `engnL`, `engnR`, 1–2: x out by 0.3 at 1, in by 0.2 at 2 | 0.2, span 1, initial 0.5, invert | a switch at half the top forward speed, 5 s to swing |
| M-2f tail engine | `0x8000000C` | `engnT`, 0–0 | 0.2, initial 0 | nothing to play |
| M-2f wings | `0x8000000C`, four channels | `LTwng`, `RTwng` 30° and `LBwng`, `RBwng` 50° about y at frame 1, flat at 2 | 1, span 1, initial 0.5, invert | a switch at half the top forward speed, 1 s to swing |

Byte 0 of 12 is the velocity's y (`+0x1c8`, the machine's own frame) ÷ the
frame's third triple's y, the authored top forward speed (`0x1002104c`). With
the invert flag, a switch at 0 plays the last frame and at 1 the first. So an
M-2f hovering or slower than half its top speed holds its wings flat and its
side engines in; from half its top speed they sweep and swing out over one and
five seconds (*derived*). A switch re-reads the speed every 100 ms while it
holds, and not until a swing has finished once it moves.

`openparkan.control.Item` is this update, driver and playback, and `openparkan
verify` steps it over the shipped records.

### When the picture moves between steps — *read*, and *seen*

**Two countdowns** (*read*). Channels are played at the start of each step
(`0x1002d29e`), where the phase is 1 and the value is the finished step's end. They are
also played on every machine tick, through `0x1002dc50` at `0x1000c275`, while either of
two countdowns on the control system, `+0xd0` and `+0xd4`, is above zero, and each tick
takes one off each (`0x1000c843`, `0x1000c854`). A tick is a call of the machine tick a
millisecond or more after the last (`0x1000bd09`, the 1.0 at `0x1003b188`): one a frame.
`+0xd4` does two things more. The driver plays a device again at the tick's time when a
step has just started in it (`0x1002d2f4`), and the life update and the power tick run on
every tick instead of every 218.75 to 281.25 ms (`0x1000c7ce`,
[24-motion.md](24-motion.md#water-and-lava-beds-kill--read-and-measured)). The
constructor zeroes both (`0x10006ccc`).

**The setter is `SetControlCalculationMode`** (*read*). `IControl` slot 8
(`0x10004710`) is the slot `Terrain.dll`'s stub table names so: its own `IControl` table
holds the stub that logs `IControl::SetControlCalculationMode call` in the same slot
(`0x1009a390`), and the neighbours agree, `SetTangAccel` in slot 3 of both and
`SetTargetObject`, three words, in slot 9 of both (`0x10019260`, `0x10006ba0`). It switches
on its argument (`0x1000471e`):

| argument | does |
|---:|---|
| 0 | `+0xd4` = 100 |
| 1 | `+0xd0` = 100 |
| 2 | nothing |
| 3, 4 | sets, clears the byte `+0xe0`, without which the machine tick only keeps the time (`0x1000bd27`) |
| 5, 6 | `+0x34`'s slots 3 and 4 |

Its reader, slot 17 (`0x100047d0`, `GetControlCalculationMode` in the stub table), answers
0 while `+0xd4` runs, 1 while `+0xd0` does, and 2 once both have run out.

**Who sets a countdown: the object's own render** (*read*).

- **A building's.** `CBuilding::Render` (`Terrain.dll:0x10058b90`, so named by its own panic
  at `0x10058ee9`) culls the building's sphere against the camera's six planes. In view, it
  calls slot 8 on the `IControl` its constructor asked the agent for (interface `0xa` into
  `CBuilding +0x28`, `0x10055f4b`): with **0 when the camera is one of the building's own**
  — the agent's slot 34 (`AniMesh.dll:0x10005f60`) finds it in the list at `+0x1c8` — and
  **1 otherwise** (`0x10058e3f`, `0x10058e91`). Out of view it hands the draw to its agent
  with flags 3 added, and the agent's render sets nothing under flag 1 (below).
- **A unit's.** The agent's render (`AniMesh.dll:0x10014b30`, slot 11 of the interface at
  `+4`) calls slot 8 on the agent's `IControl` (`+0x2c`, asked for at `0x10007039`) with
  **its level ≠ 4** (`0x1001504a`–`0x1001505a`): 0 through the unit's own first-person
  view, which registers in that same list and gives level 4
  ([07-objects.md](07-objects.md#the-fifth-slot-is-what-the-units-own-view-draws)), and 1
  through any other camera. It calls only for an agent it draws (`0x10014cde`–`0x10014d2d`,
  `0x10014dd9`): in the six planes, at a level under 8, with flags 1 and 8 clear, and of a
  kind the camera's mask takes. The level otherwise is the shade's
  (`Terrain.dll:0x10047fe0`), which answers 0 to 3 by size on the screen and 8 for what is
  too small to draw, and never 4.

So **whatever is drawn plays its channels on every tick, for 100 ticks after it was last
drawn**, and the unit the player looks out of runs its life update and power tick on every
tick as well. Something no camera has drawn for 100 frames plays its devices only as each
step starts: a T-2's rotor, unwatched, jumps on 162° as each step starts, and so do the faces
a turning node carries.

**How it was found, and what is left** (*read*, as a search). An earlier search looked for
`push 0 or 1; push object` in front of a slot-8 call, and found none it could put on an
`IControl`. Of the install's 746 calls through `+0x20`, 84 push exactly two words; five are
on an `IControl` that a `QueryInterface` for `0xa` answered: the three calls above — the
agent's passes its argument in a register — and two in `iron3d.dll` passing 4 and 5
(`0x1009e84c`, `0x10060514`). The building's was missed the way
[09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)
describes: `Terrain.dll` is not optimised, its constructor makes the field's address with an
`add`, and `analysis/slotcalls.py`'s field finder wants a `lea` — it finds `AniMesh.dll`'s
`+0x2c`, the control. The receivers of the other 79 were not each followed, so that nothing
else sets a countdown is *not established*; what is read is that these two do, every frame.

**Nothing stores to either field but the setter, the constructor and the tick** (*read*
2026-12-18, as a sweep). Every store to `[reg + 0xd4]` and `[reg + 0xd0]` in the install's
modules is 31 and 35. Three of each are the control system's own — the setter's 100
(`Control.dll:0x1000472a`, `0x1000473c`), the constructor's zero (`0x10006cd2`, `0x10006ccc`)
and the tick's count down (`0x1000c843`, `0x1000c854`); none of the 19 and 10 accesses to the
two offsets in `Control.dll` adds to or takes from one in place. The module's other seven and four stores are constructors of other classes, the camera's,
the turret's, the gun's and the fight shield's (`0x100233d0`, `0x10027050`, `0x10027110`,
`0x100294c0`, `0x10025460`) and the camera's shake (`0x10023ab0`), and the other modules' 21 and
28 are on objects of their own, which no module but `Control.dll` lays out (*inferred*: they were
not each followed). The fields are also met in the coordinates
[09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them) warns of:
the control system is entered through eight interfaces, at `+0`, `+4`, `+8`, `+0xc`, `+0x10`,
`+0x14`, `+0x54` and `+0xc0` (`0x10006bf0`, and the two derived constructors `0x10007330`,
`0x10031490`), and a method entered at `+k` would store them at `0xd4 − k` and `0xd0 − k`. None
of the 66 functions in the two classes' twelve tables past `+0` does. The control is the node
table at `+0x55c`, which the same sweep finds at `+0x558` in two of the `+4` table's
(`0x1000dc40`, `0x1000ebc0`) and at `+0x54c` in two of the `+0x10` table's (`0x10017400`,
`0x10017750`). A block copy over the object was not ruled out: of `Control.dll`'s 277 `rep movs`
and `rep stos`, the 73 whose destination and count are set in the dozen instructions before
read as 13 that cover the two offsets, ten into a stack frame and three into another class's
object, the fight shield's and a gun's (`0x10025479`, `0x10025488`, `0x100297af`); ~~204 were not
read~~ — the other 204 are read below, and none reaches it either.

So a countdown is set only through slot 8. **Of the calls to it that could set one** (*read*,
as a narrowing): of the 746 calls through `+0x20`, 86 push two words, and the slot takes its
mode second (`0x10004710` reads it at `[esp + 8]`, `ret 8`). 12 of the 86 push 0 or 1 as the
mode: the building's two; two ~~whose receiver is the constant `0x99000000`~~ on the display
(`iron3d.dll:0x100658e7`, `0x1008d8a7`), whose `+0x20` is its height's getter
(`services.dll:0x10004ac0`, a plain `ret`), the 1 and the `0x99000000` pushed before it being the
GUI server's fill's, called next (`0x100658fd`, `0x1008d8b9`; *corrected* 2026-12-28), so no
control system; and eight in places a control system is not looked for — the
landscape's constructor on its `+0x7c28`, its answer tested against −1 before *Unable to open
file* (`Terrain.dll:0x1001788d`), a part's mesh as a model merges it, its answer an index × 64
(`AniMesh.dll:0x1000a6f9`), the flat-colour draw of an object (`iron3d.dll:0x1003606d`), the
ini's `RENDER_QUALITY` setter, which hands the same receiver 1, 2 or 3 (`0x10061705`), the
wingman selector on the game's `+0x50` (`0x1006dbee`, `0x1006dc25`), and a resource the
resource manager has just made (`services.dll:0x10007cc2`, `0x100099e9`); none of the eight was
followed to its `QueryInterface`. 38 push a register or a field, the agent's render among them,
and were not followed; the other 36 push some other constant.

**Every call that could set `+0xd4`, followed** (*read* 2026-12-18, as a sweep). Only a mode of 0
sets the countdown that runs the life update and the power tick, so the calls that matter are
those that hand the slot 0 or a register. Counted by the pushes since the last call, jump or
return, 80 of the 746 calls through `+0x20` push two words: 47 a constant as the mode, 33 a
register. Each was followed to its receiver.

- **The six that pass 0.** The building's (`Terrain.dll:0x10058e3f`); the flat-colour draw's,
  on the camera it has just handed a viewport through its slot 30 (`iron3d.dll:0x1003606d`); the
  wingman selector's two, on the driven unit's manual controller, interface `0x19`
  (`0x1006dbee`, `0x1006dc25`,
  [31-packages.md](31-packages.md#a-digit-reaches-the-table-whose-gun-selection-the-menu-shuts--read-and-seen));
  and `services.dll`'s two, on the file its resource manager's slot 22 has just opened
  (`0x10007cc2`, `0x100099e9`). One is an `IControl`.
- **The 33 that pass a register.** Six hand the slot a constant where its object goes (`push 0`,
  `1`, `7`, `0x7da`, `0x1817`: `iron3d.dll:0x10065d5f`, `0x100675da`, `0x10089b61`,
  `Terrain.dll:0x1002bc96`, `0x1002bd28`, `0x1002c8fc`), which the setter, reading its object at
  `[esp + 4]`, cannot be. Of the other 27, one is the agent's render on its `IControl`
  (`AniMesh.dll:0x1001505a`), and 26 are on other objects: the camera the same render and
  `CBuilding::Render` draw through (`AniMesh.dll:0x10015004`, `Terrain.dll:0x10059ba8`, each
  handing it a viewport through slot 30 next); a clan's SuperAI asked a relation
  (`iron3d.dll:0x1003944b`, `0x1003946b`, `0x1003948b`, `0x100760c2`, `0x100760d0`;
  `Behavior.dll:0x1000d4c4`, `0x1000d554`); a list asked for its point i, the answer read as three
  floats (`Behavior.dll:0x10007403`, `0x1000792f`, `0x1000794f`, `0x1000796f`); a clan's
  distributor (`0x10008f71`, `0x1000ce6b`); the basement test (`0x1000c128`); an `ILifeSystem`,
  asked for `0x16` just before (`Control.dll:0x10012fb4`, `0x10013178`); the collision pass's
  message to its entries (`0x1001c318`); a method taking its object in `ecx` and two pointers to
  locals (`0x10022007`); the mission's data (`iron3d.dll:0x100a261f`, `0x100a30ba`); a window
  message's handler (`0x100a0f1f`); a file, just after `SetFilePointer` (`Ngi32.dll:0x10012aa1`);
  a sound (`services.dll:0x10011a99`); and the material manager (`Terrain.dll:0x10045d8c`).
- **The control.** The same count finds the two renders' calls known to set it, and with a push
  counted across a jump it adds only four calls of the C runtime's stream code, which take their
  object in `ecx` (`iron3d.dll:0x100ae9aa`, `0x100b2690`, `services.dll:0x1002acbb`,
  `0x1002ea27`); the twelve one-word calls across a branch are deleting destructors and getters
  with the object in `ecx` or alone. The setter sits in slot 8 of all three of the control
  system's tables (`Control.dll:0x1003b600`, `0x1003b8ec`, `0x1003d2b8`) and nothing calls it
  directly.

**Nor does another module store to it.** Each of the 21 stores to `[reg + 0xd4]` outside
`Control.dll` (the stack's left out) is on its own module's object: the landscape's face data,
`CShade`, `CBuilding`'s own word beside its `+0xc8`, a 240-byte `.ske` keyframe copied, the sky's
dome (`Terrain.dll:0x1002037a`, `0x100336c2`, `0x100586ea`, `0x10066fc8`, `0x1007930b`); the
push-out's visitor (`AniMesh.dll:0x1000e205`); the designer's row and three panels
(`iron3d.dll:0x100466a3`, `0x10046e0b`, `0x10046ffb`, `0x10049491`) and the unit record's
constructor, slot 3, frame block and takt (`0x10074b4a`, `0x10074e21`, `0x10074fc3`,
`0x1007575b`); a type-5 effect's sprites (`Effect.dll:0x10009b0b`); the SuperAI's constructor
(`ai.dll:0x1000143b`); the behaviour's constants, two members `MBehaviour`'s constructor builds
in place at `+0xb8` and `+0x220`, and the speed record a behaviour fills
(`Behavior.dll:0x100163eb`, `0x1003636b`, `0x1001f392`, `0x1001f582`); and the Wizard's segment
(`Wizard.dll:0x10002d02`).

So of what this sweep can see, **only the renders set the countdown**, and the unit the player
looks out of is the only one whose life update and power tick run every tick. ~~What it cannot see
is a block copy over the object inside `Control.dll`: of the module's 277, the 204 the last sweep
left are still not each read.~~

**Nor does a block copy** (*read* 2026-12-18, as a sweep). Each of `Control.dll`'s 277 `rep movs`
and `rep stos` was followed back to where its destination and its count are made, across the
function and, where the destination is handed in, to the callers. A copy can reach a control
system's countdowns only by landing on `+0xd0`–`+0xd7` of it, or on that less the offset of the
interface a method is entered on (`+0x10`–`+0x17` at the furthest, through `+0xc0`); none does:

| copies | where they land |
|---:|---|
| 23 | inside the C runtime's own routines, its `memcpy`, `memmove` and `memset` and four more (`0x10032e00`, `0x10037900`, `0x100365e0`, `0x10035ffd`, `0x10038f0f`, `0x10039125`, `0x1003914e`) |
| 82 | a stack frame: 75 the function's own; seven its caller's, two matrix builders' (`0x10003ef0`, `0x10004070`) and a third's (`0x1002b0f0`), whose five callers hand them a frame (`0x10002ccd`, `0x10002d49`, `0x1001181a`, `0x10023769`, `0x1002a363`), an aligned matrix's copy whose two callers do too (`0x10016000`), and the deflector's six sector fills into the buffer its caller passes (`0x1002c4e4`), which each of the push-free calls at its offset that passes an address passes on its own stack |
| 71 | a block `operator new` has just made (`0x10032ded`), as a list grows: 45, and the 26 byte tails that follow them |
| 16 | an element of a list's buffer, after the list has grown |
| 41 | a module static: 39 static initialisers, no function's callees, each filling a 16-byte-aligned identity matrix, and two zeroings of six words at `0x10043390` and `0x100486cc` |
| 29 | the control system's own fields from `+0x100` on: its matrices at `+0x264`, `+0x2a4` and `+0x2e4` (`IControl` slot 12, `0x10004690`; the motion body's constructor, which sits at `+0x1b4`, `0x10014260`), its 40 words at `+0x100`, 27 at `+0x470`, eight at `+0x634`, and `+0x294` and `+0x2d4` |
| 15 | another class's object: the fight shield's six (its constructor, and its names at `+0xdc` and `+0xfc`, slot 9), the gun's five (`+0x9c`, and its names at `+0x130` and `+0x150`), the collision object's three (`+0x38` and its second record) and a 160-byte object's one (`+0x4c`, `0x10030a2f`) |

The control: nine copies cover the window in the coordinates of the pointer they write through,
and each is placed by reading where that pointer points — the gun's 27 words at its `+0x9c`, the
motion body's matrix at its `+0xb0`, which is the control system's `+0x264`, a 160-byte object's
`+0x4c`, a list element, and five into a frame or a caller's buffer. The game's code also
calls the runtime's `memcpy` 25 times: 18 shift a list's elements as one leaves or enters, and the
rest copy a state record's condition bytes, into a stream's own buffer or the module's static one,
over a device's `+0x54` from its record (`0x10021d93`, `0x100220b9`), into a block just made, and
into a buffer a call has just returned; `memset` is called from the runtime alone. **So the
renders alone set the countdown**, and the engine, which runs it from them, is right.

### A wheel rides its contact's gap — *read*, and *measured*

**What a byte 0 of 1 looks up** (*read*). The update (`0x10020c25`–`0x10020c81`) takes the
channel's **link**, the 20-byte record the loader builds for every section-2 channel in the
list at control `+0x5a0` (`0x10008f98`–`0x10009026`): the channel record, its node, its
**second control point** (the file's `+16`), its control point (`+20`) and its flags, each
control point rebased by the part's first. It looks the second control point up among the
machine's **live contact records**, the list at control `+0xc4`, one `0x5c`-byte record a
contact, `+0x38c` of them
([13-control.md](13-control.md#section-1s-conditions-are-contacts--read-and-measured)),
whose key `+0x24` the attach fills with the contact's control point (`0x10019f56`, the record
built at the frame's `+0x64`, `0x1001a072`). The channel is sent its initial value plus that
record's `+0x54` over the channel's span; with no record of that point, its initial value.

**What `+0x54` holds** (*read*). The ground contact writes it once a frame, after it has
moved the body, while the state carries bit `0x4` (`0x1001b44b`–`0x1001b4a6`), for every
contact: **(its ground point − the contact point) · the hull's up**. Both points are the ones
found before the move — `+0xc`, the point the contact dropped to, or the contact point
itself where no face lies under it (`0x1001af44`–`0x1001afaf`), and `+0x34`, the contact
point through its node (`0x1001aca7`) — and the up is the third column of the body's matrix
(`0x1001aba7`,
[24-motion.md](24-motion.md#a-contacts-up-pass-reaches-the-node-spheres-radius--read-and-measured)).
So it is how far the ground stands over the contact along the hull, positive where it would
push the wheel up. A state without bit `0x4` leaves it as it was.

**Who has one** (*measured*, `openparkan verify`). Over the install's 530 controllers, **24
channels** are driven with byte 0 = 1, on five chassis, and each one's second control point is
one of its controller's contacts, every contact named once. The control: of the 125 other
device-driven channels that carry a second control point, none names a contact. Every one
starts at 0.5, runs across a span of two frames, and its device's gains are 1 and 1, so its
rate is 1:

| chassis | contacts | the node it plays | frames | span (m) | channel rate |
|---|---:|---|---|---:|---:|
| S-31 `r_l_03` | 4 | the one each wheel hangs from | 10–12, inverted | 0.64 | 4 |
| M-32 `r_m_03` | 6 | the same | 8–10 | 0.9 | 3 |
| L-32 `r_b_03` | 6 | the same | 1–3 | 1.2 | 3 |
| M-42t `r_m_04` | 4 | the belt itself | 8–10 | 0.32 | 3 |
| L-42t `r_b_04` | 4 | the one each belt hangs from | 5–7 | 0.9 | 3 |

The S-42t has none: its belts tilt along the ground
([below](#the-belt-lies-along-the-ground--read-and-measured)) and do not rise. No contact sits
on the node its suspension moves, so the gap does not chase itself: the contacts of four of
the five sit on node 0, and the M-32's on the steering node above each suspension (*measured*,
the point's second slot,
[24-motion.md](24-motion.md#a-contact-point-sits-on-one-node-and-dies-with-another--measured)).

**So a wheel rides the ground** (*derived*). On level ground a suspension stands at the
middle of its stroke; where the ground stands over its contact it rises by the gap over the
span, half its stroke for 0.16 m on the M-42t and for 0.6 m on the L-32, and drops the same
way over a hollow. It follows at 3 or 4 a second, a whole stroke in a quarter to a third of a
second. The gap is the one measured before the lift moves the body, and a device takes it as
each of its steps starts.

The engine does it this way: `Walker::gaps` keeps each contact's gap by its control point
after the move, and a device reads them as `Motion::gaps`; `openparkan.control.Item` takes
the same as `gaps`.

### A building's faces are met cell by cell — *read*

**The pair asks `CBuilding`, not its mesh** (*read*, *corrected* 2026-12-15). A collision
object answers a `QueryInterface` through its outer (`Control.dll:0x1002fd80`, the outer at
`+8`). A building's agent is loaded with its `CBuilding` as its outer (`LoadAgent`'s third
argument, `Terrain.dll:0x10055e89`, the call at `0x10055e95`; stored at the agent's `+4` by
`AniMesh.dll:0x100173f7`), and the agent's load hands that outer to `CreateCollObject`
(`AniMesh.dll:0x10003150`–`0x1000337b`, into the object's `+8` at `Control.dll:0x1001f2a5`).
So the attach's ask for interface `0x18` (`0x1001f5e2`) reaches `CBuilding`'s
`QueryInterface` (`0x10057d50`). Its own outer, `+0x14`, is the 0 `LoadObjectFromDisk`
passes every loader
([22-settings.md](22-settings.md#what-the-loaders-do-and-who-asks-for-them--read)), so its
inner table answers, and answers `0x18` itself with the interface at `+0x10`
([24-motion.md](24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)). The
push-out, `0x25`, it hands on to its agent's table. So the face query a mover's segment runs
against a building — the pair's first step, interface `0x18` slot 6
([24-motion.md](24-motion.md#collision-between-objects--read)) — is
`CBuilding::GetFirstIntersectedFace` (`0x1005a6c0`, so named by its own panic at
`0x1005b017`), as the world's segment walk's, the rays', already was
([26-damage.md](26-damage.md#what-a-hidden-node-is-left-out-of--read)).

**What it walks** (*read*). It is `Render`'s cell walk, for a segment
([24-motion.md](24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)):

1. **Where the segment starts.** Outside the agent's sphere (`IMesh2` slot 9 with 2), the
   **exterior list**. Inside it, every room whose level-0 box grown by 1.0, in the room's own
   frame, holds the start, and whose mesh holds it too (`IJointMesh` slot 7)
   (`0x1005a919`–`0x1005ad16`); with none, the exterior list. Unlike `Render`, every room
   gets the 1.0.
2. **Each cell's faces.** Each kept entry goes to `IJointMesh` slot 10 (`0x1005ae9f`,
   `0x1005af13`; `AniMesh.dll:0x10010a50`): the node's faces, and every node under it that is
   not a cell itself, unless the node carries `0x10`. The caller's filter goes with it less
   bit 8 of the mask at its `+0x14` (`0x1005ae07`–`0x1005ae13`), so portals are struck.
3. **Through the portals.** Unless the caller's own filter takes portals
   (`0x1005af69`–`0x1005afb4`), a face struck in a portal's batch (word `8`, `0x1005b053`)
   is gone through: the walk starts again from the point it struck, in the node the portal
   names (`0x1005b164`–`0x1005b1bd`), to the same end, up to 200 times (*"Eternal loop"*,
   `0x1005b012`). The first face not a portal's is the answer, its distance measured from the
   segment's own start.

A building whose two lists are both empty would hand the query to its mesh whole
(`0x1005a6fc`, the byte `+0xc1` set at `0x10058334`), but node 0 always joins the exterior
list (`0x100581e0`–`0x100581f0`), so no building does.

**What it changes** (*derived*). A mover outside meets the exterior's faces, and a room's
only through the portal it enters by; a mover in a room meets that room's faces, and the
next room's through a doorway. A room's face that stands outside the exterior is not met from
outside, nor the exterior's from inside a room.

**Measured** (2026-12-18, the walk as read in `parkan_sim::cells::Lists::first_face`, over the
21 shipped meshes with a cell, in their rest pose, by an install test). Each of their 38129
faces a mover's segment does not pass, 228 of them two-sided — the pods' canopies, which pass
nothing since 2026-12-20, where the count was 37901 and none two-sided while the engine let a
mover through them ([24-motion.md](24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read))
— was run into along its normal from 0.25, 1 and 3 m in front of it. A segment that meets
every shut face stops at all of them; the walk meets none on 366, 763 and 2735, 6 more than
before at each, canopy faces. From a quarter metre, **356 of the 366 are a door's**, 4 a room
cell's own and 6 a canopy's. A door's node hangs under the room it closes, so the walk
meets its faces from inside that room, all 478 whose front stands in one, and from outside only
through a doorway struck from its front: of the 506 whose front stands in no room, 150 are met
and 356 are not. From farther off the segment starts in a wall's thickness or another room as
often as not, and the room cells' own faces take over the count (441 and 2419). So the
difference is a **behaviour**, not a speed, and it is at the doors: a mover's segment from
outside runs through a shut door's leaf, where only the push-out, which takes the agent's
faces whole (interface `0x25`), could hold it. ~~Whether it does, and what a shut door's
portal batch carries for the query — the face source sets a conditional `0x20` on a portal
batch (`AniMesh.dll:0x100135d4`–`0x10013647`), not read — is not established. The engine meets
every shut face of a building, a stand-in.~~

**The push-out holds it, and the doorway's `0x20` does nothing here** (*read* 2026-12-18, and
*measured*). The walk goes through a struck face whose batch word carries 8 and tests nothing
else of it (`Terrain.dll:0x1005b04e`, the one mask the routine applies to a face it is handed);
the word it tests is the one the face source's slot 3 answers, `0x20` and all
(`AniMesh.dll:0x100134d0`, `0x10013645`), so a shut doorway is gone through as an open one. Nor
do the pair's filters leave it out: the batch words both exclude are 8 and, for a mover whose
collision flags lack 4, `0x200` (`Control.dll:0x1001db1e`–`0x1001db48`), and the walk clears the
8. The conditional `0x20` is the draw's alone. The push-out, the pair's second step, visits the
agent's nodes whole, not cell by cell, and asks a door's node `IsDoorOpen` before it takes its
faces (`AniMesh.dll:0x1000dd13`, `IBuilding` slot 17): a shut door's leaf pushes. *Measured* over
the 21 meshes in their rest pose, at each of the 356 door faces the walk leaves out from a
quarter metre, a sphere of the hero's 1.59 m walked at the face in quarter-metre steps from 2 m
in front, each step pushed with the walk as the segment, never takes its centre through the
face: 208 are walls, which hold a walker, and 148 the tops of leaves flagged floor (2), which a
walker's push-out passes, the ground contact standing it on them
([24-motion.md](24-motion.md#a-doors-leaf-is-ground-to-the-walk-face-query--read-and-measured)),
and which hold a flyer, whose collision flags carry 8, as the walls do
(`the_push_out_holds_a_mover_at_a_shut_door_the_cell_walk_leaves_out`).

**The engine does as read** (2026-12-18): a pair against a building runs its segment through
the cell walk, the building's part 0 as it stands and the lists worked out from its mesh, and
the push-out holds the mover at a shut door as before. Against anything else the segment meets
every shut face it crosses, as the mesh's own query does. A gun hung on a building, a later
part, no list holds, so its faces stop no segment and only push.

### What stops a tower's mast at the top — *read*, and *seen*

Both towers' class-29 records carry switch word 9, open and bouncing. Left to
itself the item would raise the mast over five seconds and stow it over the next
five, for ever. **The tower's behaviour replaces the word before the progress first
reaches an end**, and nothing afterwards sends the mast down.

- **Class 29 is the base item and no other.** The factory's byte table
  (`Control.dll:0x1002d864`) gives class 29 case 13, the default (`0x1002d6ec`):
  the 0xa4-byte item with vtable `0x1003c448`, whose slot 11 is the update above.
  There is no step of its own to read the word another way.
- **`MBehaviour`'s place set files it.** The set (`MBehaviour + 0x3d0`,
  [27-ownership.md](27-ownership.md#who-stands-in-a-place--read)) binds its control
  system's items into five lists by class, asking `IItemManager` slot 9 for the
  next item of a class (`Behavior.dll:0x100186b0`): class 26 into the list at the
  set's `+0x48`, 25 at `+0x5c`, **29 at `+0x70`** (`0x100187e1`, `0x10018808`), 10
  at `+0x84` and 15 at `+0x98`. A list is five dwords, its count at `+4` and its
  items at `+0xc`.
- **Nothing else in the install asks for the class.** Across the 21 modules a 29
  is pushed three times, and two of the pushes are handed to a call at slot 9
  within six instructions: these two. The third is a landscape query's
  (`Terrain.dll:0x10011ba1`). An immediate of 29 in a compare, a move or a subtract
  is at 82 more sites; `Control.dll`'s two compares of a class are bounds, the
  factory's and slot 10's (`0x1002d4c2`, `0x1002eadd`), and the others were not
  read one by one — 47 are stores into a stack slot. The control is the same
  search for 25 and for 15, which finds the pushes beside these (`0x1001879c`,
  `0x100187c4`; `0x10018869`, `0x10018892`), and for 15 two askers more, in
  `ArealMap.dll` and `iron3d.dll`.
- **The set's first tick sends the list 1.** The tick (`0x10018ac0`) ends on a
  latch byte at the set's `+0xad`: unless it is already 1 it is set, and every item
  of the class-29 list is sent switch word **1** through `IItemManager` slot 6
  (`0x1001982b`–`0x1001985e`). The constructor leaves the latch 0 (`0x100037bc`).
  The tick runs from the behaviour's takt on the set's own timer, every 64–128 ms,
  and before the takt returns for a neutral clan
  ([31-packages.md](31-packages.md#which-objects-run-a-behaviour--read)), so every
  tower's mast is sent it within an eighth of a second.
- **Word 1 opens and stops.** Slot 6 sets property `0x600`
  (`Control.dll:0x1002ed30`), which the device manager hands to the item's own
  slot 3 (`0x1002c31d`, `0x10021090`): a new word is stored and the step restarted
  (`+0x9c` = 3, `+0xa0` = 0). With 1 the low bits open and the end bits are neither
  4 nor 8, so at 1 the progress is held and the word cleared. Up to there the
  progress moves under 9 exactly as it does under 1, so the swap changes nothing
  drawn: the mast is up after five seconds and stays.
- **The fire control asks again every takt, to no effect.** The fight module
  (`Behavior.dll:0x10023ff0`) calls the set's setter for the list with 1 before it
  looks at a turret (`0x10024202`–`0x10024211`, `0x100199b0`). The setter sends
  only when its argument differs from the latch, which the first tick has set.
- **Nothing stows it** (*read*, and closed 2026-12-15 as unreachable). The setter's other
  arm sends 2, close and stop, for an argument of 0, and no caller passes one. Scanning
  `Behavior.dll`'s code byte by byte for every `call`, `jmp` and conditional jump, and every
  section for a dword, finds one reference to the setter — the fight module's call, after a
  `push 1` (`0x10024202`) — and nothing that lands inside its body; it is not exported. The
  latch byte is written at three sites, the constructor (`0x100037bc`), the tick
  (`0x1001983f`) and the setter (`0x100199c8`). Seven functions store a dword at an
  `+0xac`, which would cover the four latches, and each on another object: `MBehaviour`'s
  own `+0xac` (`0x100036d5`), the members its constructor builds at `+0xb8`, `+0x220` and
  `+0x694` (`0x10003701`, `0x10003712`, `0x10003900`), the `+0xb8` member again from the unit
  takt (`0x10005202`, `0x10005251`), and the constructor of a class with a table of its own
  (`0x10035aa0`, vtable `0x100596e8`); none at the set's `+0x3d0`. The control is the same scan on the siblings below, which returns
  their two and three callers. `Control.dll` sets property `0x600` itself at three sites,
  for classes `0x18` and `0xf` (`0x10007c7d`, `0x10031ab2`, `0x10012c87`), and writes a 2
  into an item's word in one place, the item's own reading of a progress sent to it
  (slot 15, `0x1002089e`), which turns it down only toward a lower one. Nor does any graph
  stow it: all fourteen states of each tower play frames 0 to 0, and the mast moves on the
  class-29 item's channels alone — `fr_m_tower`'s four, three hatch leaves and the mast,
  frames 0–4 and 1–4; `fr_b_tower`'s three, 0–3 — which start at progress 0, stowed, under
  shut leaves. No `.adm` is shipped, in an archive or out of one.

The set's three siblings are the same shape, each a list, a latch and two words:
class 25 at `+0xac` with `0x20` and 0 (`0x10019950`), class 10 at `+0xae` with
`0x1000` and `0x2000`, the camouflage (`0x10019a10`), and class 15 at `+0xaf` with
`0x20` and 0, the repair system (`0x10019a80`,
[26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
The class-25 setter has no caller: no call, jump or pointer in `Behavior.dll`
reaches it, where the same search finds the two of `0x10019a10`, the three of
`0x10019a80` and the one of `0x100199b0`. The tick sends that list its words itself,
place by place
([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).
A fifth setter in the run, `0x10019ae0`, is a bare `ret 4`, called with 1 three times.

**What the stowing arm was for** — *read* as far as the binary goes: nothing in the
shipped game reaches it. The four setters are one template, a word for on and a word for
off behind a latch, and the off half is used where the game switches something off: the
camouflage's setter is called with 1 or 0 (`0x10017fc8`, `0x10017fcc`) and with 0
(`0x1003494f`), the repair system's with 1 (`0x10017ceb`) and 0 (`0x10017d2d`,
`0x10034965`). The routine that passes 0 to both of those (`0x10034930`, five callers) does
not call the mast's. So the mast's 2 is the template's other half, written with the rest and
never asked for: once up, a tower's mast stays up until the tower is gone.

**Against the recording** — *seen*, and a reading corrected. "Let's Play - Parkan:
Iron Strategy, Part 4" keeps the valley's Light Tower in the target panel from
20:42, its mast up. The turret is shot off at 21:30.75 and the mast stands on
without it. An earlier note had the mast "sunk to a stub by 21:36", stowed once the
turret was lost. **It is not stowed.** The panel's silhouette turns as the hero
moves round the tower, and by 21:36 the hero has run round to the entrance, from
where the hull's own drum stands in front of the mast and hides its lower two
thirds.

- **On the mesh** (*measured*): `fr_m_tower`'s raised mast and what stands on it
  reach z 12.9 in the model, 3.5 over the hull's highest point at 9.4, and stand at
  y 12.9 to 20.8 behind a drum whose top lies at y 4.0 to 14.5; the plate round
  them is at 2.7. Stowed, their top is at 2.5, in a pit under the three hatch
  leaves, which slide over it flat at z 5.2 to 7.5: a stowed mast shows nothing
  over the hull from anywhere.
- **On the recording** (*measured*): the silhouette's highest point stands 60 and
  61 px over its base line on a plate 243 and 247 px wide at 21:32.0 and 21:32.5,
  the turret gone and the mast in full view, and 65 and 64 px on a plate 256 and
  240 px wide at 21:37.0 and 21:37.5, the "stub". With the turret on it reads 74
  to 77 px at 21:27 to 21:30. The top of the mast has not moved.
- **It comes back out from behind the drum** between 21:44.0 and 21:44.5, the hero
  walking through the tower, and goes behind it again between 21:52.1 and 21:52.3.
  The item lifts the mast over the last third of its stroke, 1.67 s at the
  channel's 0.2 a second, so neither is the item's doing.

### The belt is a material a channel plays — *measured*, and *read*

A wheeled chassis turns its wheels: its devices' channels span frames and the
node plays them. A **tracked** chassis has nothing to turn — a belt is one
piece — and its four skid-steering channels say so. They are the only channels
in the game that carry **flag `0x10`**, and they are the only ones a device
drives that span no frames.

*Measured*, over every `.ctl` in the install — 991 channels:

- **12 carry `0x10`**, and they are the four belt channels of each of the three
  tracked chassis, `r_l_04`, `r_m_04` and `r_b_04`, and nothing else.
- Every one has **`first` = `last` = −1**: no segment to play, so no node moves
  with it. Every other channel a device drives has frames.
- Their flags are `0x15`: wrapping, not driven by the component update, and
  `0x10`. Their span is 1 and their initial value 0.
- Their devices are the **skid-steering** records of the table above,
  `0x01070C00` and `0x02040C00` at gains 1 and 0.5: forward speed ∓ half the
  turn.
- **The nodes they name are exactly the nodes that wear a played material** —
  `TFL/TFR/TBL/TBR` on the S-42t, `TMFL/TMFR/TMDL/TMDR` on the M-42t,
  `BRLFD/BRRFD/BRLBD/BRRBD` on the L-42t. Those wear `R_RL_25`, `R_RL_26` and
  `R_RL_27` and their `REV` twins: four-entry tracks ending at 50, 100, 150 and
  200 ms, which step four tread images (or four cells of `NP03`), the `REV`
  twins the other way round so the far side of the hull scrolls to match. The
  upper rollers, which are held at `0x00000001`, wear `R_NP03`, which has one
  key and does not play.

So the value has one thing left to drive: the belt's material. The manager has
a fetch for that — **slot 5** (`World3D.dll:0x10003680`,
[07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)),
which takes a **fraction** rather than the world clock and shows the key at
last-key-time × it. A wrapping 0..1 value is exactly what that fetch wants.

**What it comes to** (*derived* from the read update): the value moves at
|rate| × the channel's rate a second, so the belt goes round once per

| chassis | channel rate | top speed | metres a loop |
|---|---:|---:|---:|
| S-42t (`r_l_04`) | 100.0 | 29.17 m/s | **0.29** |
| M-42t (`r_m_04`) | 51.4 | 26.39 m/s | **0.51** |
| L-42t (`r_b_04`) | 19.23 | 25.0 m/s | **1.30** |

— a track-link pitch that grows with the chassis, which is the check on the
reading: the rates are not arbitrary, they are that chassis's belt measured
against its own top speed. And because the rate is the skid-steering one, the
belt **holds where it stopped while the bot stands** (a rate under 1e-9 moves
the progress not at all), runs backwards in reverse, and the two sides run
opposite ways when the bot turns on the spot.

The engine plays it this way: `CHANNEL_MATERIAL` in `parkan-formats`,
`Robot::material_phase` for the value and `Animation::by_fraction` for slot 5,
handed to the node's model as it is placed.

### The belt lies along the ground — *read*, and *measured*

The other thing only a tracked chassis does is a contact flag. A contact's
`0x2` ([13-control.md](13-control.md#section-1s-conditions-are-contacts--read-and-measured))
lays the node the contact **carries** — the control point's third slot,
[24-motion.md](24-motion.md#a-contact-point-sits-on-one-node-and-dies-with-another--measured) —
along the ground beneath that contact, and leaves it where it stood.

**How it reaches the picture** (*read*), in three steps:

1. The ground contact, for every contact whose flags carry `0x2`, marks the
   carrier node with **`IAnimation` node mask `0x10`** — slot 8
   (`AniMesh.dll:0x10005500`), called at `Control.dll:0x1001a3af` with the
   carrier the pass has just fetched (`0x1001a3aa`). Slot 8 sets the bit in the
   node record's flags word and mirrors three of that word's bits into bytes of
   the same record, `0x4`, `0x8` and `0x10` into `+0x111`, `+0x112` and `+0x113`;
   a change to the last two clears the node's pose cache (`0x1000a2a0`).
   **Nothing tests the flags word against `0x10` anywhere** — a scan of every
   test of that word against an immediate finds 1, 2, 4, 8, `0xc` and
   `0x1000000` and no `0x10` — so the byte is the whole consumption path.
   Nothing clears it either. (Enumerating every four-argument call of slot 8
   across all sixteen modules returns eleven, all in `Control.dll`; three of
   them are the damage flags [26-damage.md](26-damage.md) already reads, which
   is the check on the scan. `0x8` is both set and cleared; `0x10` is only set.)
2. The same pass, for a contact whose `0x2` is set and whose node still stands,
   hands **`IAnimation` slot 31** (`0x10005c90`, from `0x1001affd`) the
   contact's own axis and the ground normal it has just found under that
   contact (`0x1001bfc0`). The slot shifts the node's current turn `+0xf0` into
   its previous one `+0xe0`, writes identity in its place, and — given two
   vectors — builds the turn that takes the first onto the second by the
   half-angle trick: from the dot and the cross of the pair it makes twice that
   turn, and slerps identity halfway toward it. **Handed a null vector it
   leaves identity** (`0x1001aff5`, `0x1001affa`), so a node whose contact stops
   being placed relaxes back to level over the next blend.
3. The **pose walk** reads `+0x113` in three places — `0x100090a5`,
   `0x100091a6` and `0x100092b6`, the root's pass, a parented node's and a third
   (`0x10008b70` / `0x10009018`) — each just after the node's world matrix has
   been composed from its parent's and its own. Where the byte is set the walk
   slerps the node's previous and current turns by the mesh's pose-blend weight
   `+0x1f4`, the weight it uses everywhere else; saves the world matrix's fourth
   column; turns the slerped quaternion into a matrix and multiplies it onto the
   world matrix; and writes the column back. **So the node tilts where it
   stands** and the hull above it does not move (*derived*, from the save and
   the restore).

**Who asks for it** (*measured*), over every `.ctl` in the install — 2634
contacts on the 961 states of the 99 controllers that declare any:

- **12 contacts carry `0x2`**, four each on `r_l_04`, `r_m_04` and `r_b_04` —
  the S-42t, the M-42t and the L-42t — and nowhere else. Their flags are `0x7`:
  support, place and fallback together.
- Their points are `weel_fl`, `weel_fr`, `weel_bl` and `weel_br`, **every one
  placed on node 0**, the hull, and each **carried by a node of its own**. The
  twelve carriers are exactly the belt nodes: `TFL/TFR/TBL/TBR` on the S-42t,
  `TMFL/TMFR/TMDL/TMDR` on the M-42t, `BRLFD/BRRFD/BRLBD/BRRBD` on the L-42t.
  All twelve are leaves, so the tilt reaches no child node.
- Their axes come out along the model's up once posed: the point's vector is
  `(0, −1, 0)` on the S-42t, whose root turns −90° about x, and `(0, 0, 1)` on
  the other two, and all three land on world up.
- Every contact of the wheeled `_03` chassis carries `0x5` — support and
  fallback — and never `0x2`.

**So a tracked warbot's four belts each lie on the patch of ground under them
while its hull holds its own attitude.** Twelve nodes in the whole game carry
the flag as authored.

**A walker's feet reach the same code by another road.** Flag `0x20` asks for
`0x2` to be worked out from the state's own last pose, and 2410 contacts carry
it — every foot of every walking chassis and of the three animals — of which
2217 stand up and are placed
([24-motion.md](24-motion.md#a-walkers-feet-lie-flat-where-the-animation-lays-them--read-and-measured)).
So the twelve belts are what is *authored* as placed, not what is placed: 2229
contacts in the game lay their node along the ground. A tracked chassis is
still the only one that does it without asking the pose, which is the point —
a belt is flat in every state, so there is nothing to work out.

**Where the point stands when the turn is worked out** (*read*). The pass that
lays the node runs once a frame, on message `0x1c`, and it does not pose the
object: it asks the point's position and axis through the carrier's node matrix
as the mesh currently holds it, and the machine tick has just played the mesh
at that frame's own time (`Control.dll:0x1000c737`). So the axis a belt or a
foot is turned from is the **frame's interpolated pose**, not the state's last
frames
([24-motion.md](24-motion.md#holding-the-body-on-the-ground--read-and-measured)).
The state's end pose is used only once per state, to decide the flag.

**It is not the belt's material.** These three chassis also carry the
**channel** flag `0x10`,
[`CHANNEL_MATERIAL`](#the-belt-is-a-material-a-channel-plays--measured-and-read),
on channels naming the same four nodes. The two are unrelated: one is the
belt's texture phase, driven by the skid-steering value; the other is the belt
node's tilt, driven by the ground contact. They meet on these twelve nodes
because both are things only a tracked chassis needs.

The engine does it this way: `CONTACT_PLACE` in `parkan-formats`,
`place_by_pose` for the flag `0x20` decides, `Walker::lay_belts` for the turn —
kept per carrier node, in the machine's own frame — and `Robot::chassis_pose`
turning that node's world pose by it with its translation untouched. The
previous/current pair is left out: all twelve belt contacts belong to a
velocity-driven state, whose blend weight never leaves 1, so there the slerp is
the current turn. A walker's foot is placed in states that do blend, so its
tilt arrives a step sooner than the game's.

### What moves by itself on Mission 01 — *measured*

Over every unit and building `data.tma` places (the hero `tut1_p`, the enemy
`tut1_e1`, the neutral `helic` and `tut1_mf1`, three `l_targ`, two `M_targ` and
two `m_bridge`), the parts that move without a controller state are these
devices and nothing else:

| unit | chassis | turret | what moves |
|---|---|---|---|
| `helic`, neutral | T-2 (`r_t_02`): its two rotors, 7.3 turns a second each, opposite ways | `e_tur_tb_01`: its dish `TTrad_m1o1`, 0.5 turns a second | three |
| `tut1_mf1`, neutral | M-2f (`r_m_02`): side engines and four wings, switched at half its 125 km/h | `e_tur_mb_01`: its dish `TMrad_m1o1`, 0.5 turns a second | seven channels |
| `tut1_e1`, enemy | Tiny Spider (`r_t_01`): none | `e_tur_tt_01`: its dish `TTrad_m1o1`, 0.5 turns a second | one |
| `tut1_p`, the hero | `r_h_02`: none | `e_tur_ht_02`: a radar slot with no channel, so no dish | none |
| `l_targ`, `M_targ` | `r_h_01`, `r_h_03`: one state, one frame, no channels | — | none |
| `m_bridge` | a `FORT` with no controller; its parts are internal | — | none |

The rest of the map is still as well: the flyers' one state plays frames 0 and
1 with no node moving between them, and each tree and stone's controller has
one state whose frames move no node either. The turret's aim, the guns'
barrels and the hero's arms move too, but only when something drives them
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured),
[29-weapons.md](29-weapons.md#a-gun-is-ready-once-its-arm-is-out--read-and-measured)).
A walker's legs are its states ([24-motion.md](24-motion.md#playing-a-state--read-and-measured)).

## A fitted part takes over its slot — *read*, and *measured*

Assembling a unit does not give each part its own machine: every part goes into the
one control system, and **how depends on the part's `objects.rlb` tag**.

- **An external part (`EXTO`: a turret, a gun) is appended.** `AniMesh.dll` attaches
  the parts in list order (`0x100036cb`, 76-byte entries at `+0x6e4`); for an `EXTO`
  (`0x100038db`) it merges the part's mesh into the agent's model and sends the
  control system the load message `0x80000020` with the part's names, its id, the
  node its mesh starts at and a component index of −1 (`0x10003b6f`).
  `Control.dll`'s loader (`0x10008b10`) then builds every section-4 record into a new
  device, rebasing its node (`0x10009045`, `0x10009081`), and loads the part's node
  and `.ndp` tables.
- **An internal part or a clip (`INTO`) replaces the component it is fitted to.** Its
  mesh is not merged, and the message carries no node (−1) but a **component index**:
  the `.dat`'s attach field plus the first device index of the parent part
  (`0x100039d9`; interface `0x202`, slot 17, `0x1002ecc0`, finds a part's first
  device by the id each device keeps at `+8`). With an index, the loader skips the
  node and `.ndp` tables (`0x10008b75`) and hands the part's first component record
  to `0x1002d890`, which **re-parses that existing device through its own class's
  parser** (slot 7), keeping the device's node — and, for armour, refreshes the
  armour numbers.

So for an internal part the `.dat`'s "attachment node" is not a node: it is **the
index of the slot in its parent's controller**. *Measured*: all 3,828 internal parts
and clips in `UNITS` give the index of a parent component of their own class, whose
label, where it has one, prefixes their name (the animals' slots are unlabelled);
shifted one index on, 687 would. The 1,417 external parts attach to mesh nodes.

**What a unit ends up with** is therefore the fitted parts' figures, not the slots':

| slot | on the chassis or turret | on a shipped robot |
|---|---|---|
| engine | drive 1, draw 20 a second | the fitted engine: drive 0.7–1.0, draw 0.75–11.2 |
| battery | 10,000 at 250 a second | the fitted battery: 3,000–4,080 at 5–6.8 (small), 9,600–12,000 at 12–15 (medium), 22,000–31,000 at 25.5–34.5 (large) |
| shield generator | 100–1,000 a sector | the fitted generator's 350–3,800 |
| detection shield | all zero | the fitted shield's cuts and camouflage |
| repair | 1 HP a second at 1 a point | the fitted repair unit's 11–80 at 0.04–0.06 |
| armour | (0, 1, 0), no reduction | the fitted armour |
| radar (turret) | 0.5/0.5/0.5, range 500 or 800 | the fitted radar: 0.05/0.7/25, range 250–700 |
| deflector (turret) | 0.5 | the fitted deflector's 0.7–1.0 |
| a gun's magazine | the gun's value 0 | the fitted clip's rounds |
| a gun's shot group | the gun's `+0xc`, named on 34 | none: −1 on all 58 clips ([29-weapons.md](29-weapons.md)) |

*Measured*: on the 374 robots every labelled slot is filled but three — the Small
Tower's armour (`tower_s.dat`) and the two target dummies' engines. What is *added*
rather than replaced is what has no slot: the hero's built-in engine, and the second
1,000,000 store on five chassis and the Small Tower's generator, which are unlabelled
records appended with the chassis.

The single pointers the factory keeps (turret, fight shield, deflector, radar,
class 17: `0x1002d56e`) point at the slot's device, which the fitted part re-parses
in place, so they need no second look.

### The order parts load in, and what a slot keeps — *read*, and *measured*

**Parts load in the assembly's own order, depth first** (*read*).

- **The chassis first.** `Behavior.dll` builds the unit from the root record
  ("Chassis created", `0x1001d8eb`). The agent enters that object as part 0
  (`AniMesh.dll:0x1000311f`).
- **Then each child.** Each child of the root goes through `0x1001cd40`, which:
  - sends the part (message `0x80000020`, `0x1001ce5b`);
  - reads back the id the agent gave it, the smallest not yet taken
    (`AniMesh.dll:0x10003775`);
  - recurses into the part's own children with that id as their parent.
- **So the order is the file's.** It is the `.dat` file's pre-order, the order
  `objects.load_unit` lists the components in. Each part loads after
  everything listed before it, so a turret's guns and clips load after the
  turret.
- **What a part brings.** An `EXTO` part's mesh is merged without its own node
  0, whose place is the node it attaches to: `AniMesh.dll` skips it
  (`0x1000a79d`), and `Control.dll` skips the first `.ndp` row to match
  (`0x10008c6a`). On all 111 external parts the mesh and its `.ndp` have the
  same number of nodes, so the two stay in step (*measured*).

**The last record of a single-pointer class wins, and no assembly has two.**

- **The rule.** The factory overwrites the class's pointer on every record it
  builds (`0x1002d53c`, `0x1002d56e`, `0x1002d5a0`, `0x1002d5d2`,
  `0x1002d604`). The armour numbers are refreshed from every class-27 record
  (`0x1002d7b6`). So the later part in load order would win.
- **The data.** It never comes to that (*measured*). Over all 458 assemblies,
  counting the root's records, every external part's, and the one each
  internal part re-parses, no assembly has two records of class 1, 8, 9, 17,
  21 or 27. The chassis brings the fight shield and armour; the turret brings
  itself, the radar and the deflector.

**A fitted part keeps nothing of the slot's figures** (*read*).

- **What the re-parse replaces.** It runs the class's parser with the node
  kept (`0x1002d8ad`). The shared parser (`0x10021d50`) then:
  - points the device at the part's record (`+0x48`), from which its mass,
    power and flags are read;
  - copies the part's sixteen values over the slot's (`0x10021d93`);
  - takes its initial state unless that is −1;
  - and renames it.
- **What survives.** Only the node and the slot's entries: entries are
  appended (`0x10021df3`), and a fitted part brings none.
- **The data.** All 3,832 internal parts and clips carry exactly one record,
  with no entries. The 958 slots that have entries keep them: 588 guns'
  magazine slots (their barrels), 353 radar slots and 17 deflector slots
  (*measured*).
- **So the defaults stand only in an empty slot.** The three are the Small
  Tower's armour, which weighs nothing and cuts nothing, and the two targets'
  engines of drive 1.

## What a chassis weighs — *read*, and *measured*

`Control.dll:0x1000fac0` weighs the merged model node by node. A node's mass is

    .ndp density  ×  volume  (+  armour rating × area,  when the unit has armour)

and each part adds the mass on its controller record
([24-motion.md](24-motion.md#load--read-and-measured)).

- **Volume and area are the node's level-0 geometry slot**, `+0x34` and `+0x30`
  of the 68-byte slot record in the current damage variant
  (`AniMesh.dll:0x100051f0`, `0x100124d0`), scaled by the object's scales.
  *Measured*: `+0x34` is exactly the slot's bounding-box volume on 705 of 705
  slots of the player chassis. A node with no level-0 slot weighs nothing.
- **Armour's first value is a weight, not a rating.** The factory stores it in
  the armour struct at `+0xc` (`0x1002d7fc`), and the mass sum multiplies it by
  every node's area (`0x1000fbac`). Heavier armour marks weigh more:
  0.125–30 kg per unit of area. [26-damage.md](26-damage.md) found it plays no
  part in a hit; this is what it does.

*Measured*: a player chassis's own body — density × level-0 volume over its
nodes — is **a round figure on 13 of 15**, although 13 of them carry fractional
densities. The densities were computed to hit a design weight:

| chassis | code | body kg | payload t |
|---|---|---:|---:|
| Tiny Spider | T-12w | 600 | 3.25 |
| Tiny Helicopter | T-2 | 275 | 2.775 |
| Small Walking | S-12w | 1,375 | 6 |
| Small Flying | S-2f | 1,125 | 4.25 |
| Small Wheel | S-31 | 1,875 | 6.5 |
| Small Track | S-42t | 2,050 | 7.5 |
| Small Flying | S-4f | 1,272 | 5.5 |
| Medium Walking | M-12 | 4,500 | 28 |
| Medium Flying | M-2f | 4,006 | 24 |
| Medium Wheel | M-32 | 5,000 | 32 |
| Medium Track | M-42t | 6,000 | 36 |
| Large Walking | L-12w | 12,500 | 65 |
| Large Flying | L-2f | 10,000 | 55 |
| Large Wheel | L-32 | 17,500 | 70 |
| Large Track | L-42t | 20,000 | 80 |

A whole unit's weight follows the same sum over the parts that bring nodes —
the chassis, turret and guns — plus each internal part's and clip's own mass: an
internal part's mesh is not loaded, so it adds no volume and no area — *derived*.
A turret's or gun's node 0 is not merged
([above](#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured)),
so it weighs nothing either.

**The chassis's body does not count against its payload** — *read*. The nodes
the payload sum returns are part 0's, the root object's
([24-motion.md](24-motion.md#load--read-and-measured)). That settles the
earlier *guess*. So:

- The tracked `w_b_trk1` comes to about 80.6 t: the chassis 20 t, the turret
  and guns 20.5 t, the internal parts and clips 21.6 t, and armour Mk3 at
  22.5 × 824 of area 18.5 t. That is against 80 t of payload plus the
  chassis's own 20, leaving 19.4 t spare.
- A tiny helicopter `11tin1` comes to 2.5 t against 2.775 + 0.275.

*Measured*, weighing every robot that way (`units.Workshop.weigh`): 364 of the
374 carry no more than their payload. If the chassis's body counted, 187 would
not. The ten over are nine large assemblies and one medium walker
(`23mwalk1e`, 33 t on 28). The worst is `AI_LW_31`, at 121 t on a 70 t Large
Wheel Chs. On those ten the spare payload is 0, which halves the top speed.

## What a chassis costs, and who builds it — *measured*

| chassis | code | kind | node 0 HP | research E/O | build E/O | tech level | placed by |
|---|---|---|---:|---|---|---:|---|
| R_T_01 | T-12w | walking | 120 | free | 6/15 | 0 | enemy |
| R_T_02 | T-2 | flying | 90 | free | 5/12 | 0 | enemy, player, neutral |
| R_L_01 | S-12w | walking | 450 | 7/20 | 7/20 | 1 | enemy, player |
| R_L_02 | S-2f | flying | 190 | 10/15 | 10/15 | 1 | enemy, player |
| R_L_03 | S-31 | wheeled | 320 | free | 5/22 | 0 | all three |
| R_L_04 | S-42t | tracked | 320 | free | 6/26 | 0 | player, enemy |
| R_L_05 | S-4f | flying | 190 | 15/15 | 15/15 | 2 | — |
| R_M_01 | M-12 | walking | 1,100 | 20/45 | 15/45 | 7 | enemy, neutral |
| R_M_02 | M-2f | flying | 480 | 25/50 | 25/45 | 14 | player, neutral |
| R_M_03 | M-32 | wheeled | 950 | 15/60 | 15/55 | 5 | all three |
| R_M_04 | M-42t | tracked | 950 | 15/75 | 15/70 | 7 | all three |
| R_B_01 | L-12w | walking | 4,000 | 25/95 | 25/95 | 14 | enemy, neutral |
| R_B_02 | L-2f | flying | 1,500 | 35/85 | 35/85 | 14 | all three |
| R_B_03 | L-32 | wheeled | 3,000 | 15/110 | 15/100 | 14 | all three |
| R_B_04 | L-42t | tracked | 4,500 | 20/150 | 20/120 | 14 | player, enemy |
| R_B_05 | L-22w | Transformer | 4,000 | — | — | 0 | enemy, neutral |
| R_B_06 | L-22w | Small Tower | 4,000 | — | — | 0 | enemy (28) |
| R_B_07 | L-7f | flying | 10,000 | — | — | 0 | enemy |
| R_B_08 | L-8f | flying | 80,000 | — | — | 0 | enemy |
| R_L_06 | S-6f | flying | 200 | — | — | 0 | — |
| R_L_07 | S-7f | flying | 83,000 | — | — | 0 | enemy |
| R_H_02 | HERO | hero | 380 | — | — | 0 | player (37) |

Costs are `objects.dlb`'s `Research*`/`Build*` pairs (energy/ore); *free* is a
zero research cost, the stock a player starts with; *placed by* counts mission
objects by their clan's type ([27-ownership.md](27-ownership.md)). Every chassis
shows the same three stat rows — weight in t, payload in t, max speed in km/h —
all computed at run time from the control system
([24-motion.md](24-motion.md#the-chassis-in-the-games-own-units--measured)).

**The research ladder climbs one kind at a time.** In each chassis's commonest
wiring across the 29 trees, a chassis needs the one below it of its own kind
plus its grade's factory and research centre ([16-research.md](16-research.md)):
the Small Walking the Tiny Spider, the Small Flying the Tiny Helicopter, each
Medium its Small, each Large its Medium, and the S-4f the S-2f. 11 of 11
prerequisite chassis are the same kind one size down or level; the tiny ones,
the Small Wheel and the Small Track need nothing.

**The costless chassis are not the player's.** The Small Tower, the L-7f, L-8f
and S-7f are placed only by enemy clans, and the hero only by the player
(*measured*). Those four, the Transformer and the S-6f have no cost and no
prerequisite, and all six are category 0 in 25–28 of the 29 trees. *Guess*: they are mission set pieces the
player cannot build.

**Category 0 means out of the tree** — *read*, and *measured*. The `TRF1` byte
is not a category but three state bits, which the loaded tree reads and writes
(`MisLoad.dll`):

| bit | meaning | read at |
|---:|---|---|
| 1 | available to research | slot 26's second answer (`0x10002aa0`) |
| 2 | researched | its first; slots 48 and 49 save and restore exactly this bit (`0x100034b0`, `0x100035f0`) |
| 4 | in this mission's tree | its third |

- **Finishing a research.** Slot 30 (`0x10002c10`) finishes research `i` only
  if bit 4 is set, and then sets bits 1 and 2.
- **What becomes available.** It then sets bit 1 on every item with bit 4 whose
  prerequisites all have bits 4 and 2.
- **What the values are.** Read that way, 7 is a researched item, 5 one open to
  research, 4 one still locked, and 2 one researched but out of the tree (the
  animals and the hero).
- **What 0 is.** None of the three: the item is out of the tree, cannot be
  opened and can never be researched there.
- **The data agrees** (*measured*, all 10,672 items in the 29 trees). All 177
  items at 5 have every prerequisite at 2 or 7, and all 2,044 at 4 have at
  least one that is not.
- **Where it goes next.** That a builder then refuses an item without bit 2
  is *derived* from this; the consumer of slot 26 was not read.
  [16-research.md](16-research.md)'s names for the values (special, creature,
  main, starting, basic) describe the shipped trees, not the bits.

## Not established

- What enforces a turret's size and a part's slot — narrowed: nothing in the
  load path. The robot constructor lists parts by name prefix
  ([What the label is not](#what-the-label-is-not--read-as-a-search)).
  ~~Open: where its page items' names (`+0xc4`) come from, and so whether the
  internal pages key on the slot labels.~~ Answered since 2026-09-14 in
  [38-designs.md](38-designs.md#fitting--read-and-measured), and
  re-read 2026-11-10: choosing a chassis makes each row with the row
  constructor (`iron3d.dll:0x10046610`) and assigns its name into the row's
  `+0xc4` — a node's label for the turret page (`0x10051e8a`), a controller
  slot's label for the armour and internal pages (`0x10052066`, after the
  `i_brn_` slots are passed over). So the internal pages do key on the slot
  labels.
- ~~The order parts load in, and which same-class record wins~~ — answered:
  the `.dat` pre-order, root first; the last would win and no assembly has
  two ([The order parts load in](#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured)).
- ~~Whether a chassis slot's default stays alongside the fitted part~~ —
  answered: it does not; only the node and the slot's entries survive the
  re-parse.
- ~~Which node range the payload sum treats as the chassis's own~~ —
  answered: part 0's, the root object's
  ([What a chassis weighs](#what-a-chassis-weighs--read-and-measured)).
- ~~The class-3 records~~ — answered: simple devices that turn wheels, steer,
  tilt and spin rotors from the motion
  ([The class-3 records](#the-class-3-records-turn-the-wheels--read-and-measured)).
  `r_l_06`'s purpose stays open. Only `objects.rlb`, `objects.dlb`,
  `bases.rlb` and the 29 `.trf` name it; no `.dat`, mission or binary does
  (*measured*).
- ~~Research-tree category 0~~ — answered: none of the three state bits, out
  of the tree ([above](#what-a-chassis-costs-and-who-builds-it--measured)).
  Open: what reads slot 26 to allow a build.
- ~~How a device's value becomes a pose, and what turns a radar~~ — answered:
  a stepped item whose channels play their nodes' frames, and the radar is one
  ([What a device's value turns](#what-a-devices-value-turns--read-and-measured)).
  Open:
  - ~~**who sets the two countdowns** (`+0xd0`, `+0xd4`, through `IControl`
    slot 8) under which a device's channels are played every tick rather than
    only as each step starts~~ — **read** 2026-12-15: the object's own render, every
    frame it draws it. Slot 8 is `SetControlCalculationMode`, and `CBuilding::Render`
    calls it with 0 or 1 once the building is in view (`Terrain.dll:0x10058e3f`,
    `0x10058e91`), the agent's render with its level ≠ 4 (`AniMesh.dll:0x1001505a`): 0,
    `+0xd4`, through the object's own view, and 1, `+0xd0`, through any other. Each runs
    100 ticks, so what is on the screen turns smoothly and what has been off it for 100
    frames moves only as each step starts
    ([When the picture moves](#when-the-picture-moves-between-steps--read-and-seen)).
    ~~Whether anything but the renders sets `+0xd4`, the one that runs the life update and the
    power tick every tick: 8 calls passing 0 or 1 and 38 a register not followed, nor the other
    modules' 21 stores to it.~~ — **read** 2026-12-18, as a sweep: nothing does, as far as calls
    and stores go. Of the 80 calls through `+0x20` that push two words, the six passing 0 and the
    33 passing a register were each followed to a receiver, and the only `IControl`s are the two
    renders'; each of the other modules' 21 stores is on an object of its own. ~~Still not read:
    the 204 block copies inside `Control.dll` the last sweep left~~ — **read** 2026-12-18: none of
    the module's 277 lands on either countdown. They copy into stack frames (82), blocks just
    made (71), statics (41), the control system's own fields from `+0x100` on (29), list
    elements (16) and other classes' objects (15), or are the C runtime's own (23)
    ([When the picture moves](#when-the-picture-moves-between-steps--read-and-seen));
  - ~~**what a byte 0 of 1 adds**: the float `0x10020c25` finds in the machine's
    list at `+0xc4` (count `+0x38c`, 0x5c-byte entries keyed at `+0x24`), over
    the channel's span, which the held wheels and rollers play~~ — **read** and
    **measured** 2026-12-15: the ground gap of the contact whose control point is the
    channel's second, `+0x54` of its live record, (ground − point) · the hull's up, written
    by the ground contact after each move. All 24 such channels are suspensions, one on
    each contact of the S-31, M-32, L-32, M-42t and L-42t
    ([A wheel rides its contact's gap](#a-wheel-rides-its-contacts-gap--read-and-measured));
  - what a control system of agent kind 10 is: its tick skips the states and
    the devices both (`0x1000c294`).
- ~~Whether a building's collision mesh follows the nodes its own items turn, and
  at what cost~~ — **read**, with a door for the control: it does, whichever item
  turns them. All four ways in to a face run the pose walk first and take the node
  through its matrix, so the cost is one walk an object a frame in which a channel
  moved
  ([Every component is stepped](#every-component-is-stepped-not-only-a-device--read-and-measured)).
  ~~`CBuilding`'s own slot 6 cell walk (`Terrain.dll:0x1005a6c0`), not followed; the pair's
  face source taken to be the agent's mesh~~ — **read** 2026-12-15, and the face source
  *corrected*: the agent's collision object asks its `CBuilding` for interface `0x18`, so a
  mover's segment meets the building's faces through that slot, which walks the cells the
  segment starts in and goes on through the portals it strikes, to 200
  ([A building's faces are met cell by cell](#a-buildings-faces-are-met-cell-by-cell--read)).
  The engine meets every shut face: a stand-in. *Narrowed* 2026-12-18: the walk leaves out a
  door's faces from outside its room, 356 of the 506 whose front stands in no room, met from a
  quarter metre; ~~what holds a mover at a shut door in the game then — the push-out, or the
  portal batch's conditional `0x20` — is not read.~~ — **read** 2026-12-18: the push-out, which
  visits the agent's nodes whole and a shut door's with them (`AniMesh.dll:0x1000dd13`); the
  walk tests a face's batch word for 8 alone (`Terrain.dll:0x1005b04e`) and neither of the
  pair's filters excludes `0x20`, so a shut doorway is gone through like any portal. At all 208
  walls of the 356 door faces a sphere walked at them is held, and at the 148 leaf tops too for
  a flyer. The engine now runs the walk in the pair, and the stand-in is gone
  ([A building's faces are met cell by cell](#a-buildings-faces-are-met-cell-by-cell--read)).
- ~~What stops a tower's gun mast at the top, its record's switch word being 9,
  open and bouncing~~ — answered: the tower's own behaviour. `MBehaviour`'s place
  set files class-29 items in a list of their own (`Behavior.dll:0x100187e1`) and
  its first tick sends each of them word 1, open and stop
  (`0x1001982b`–`0x1001985e`); the fire control asks for the same every takt
  through a latched setter whose stowing arm no caller reaches (`0x100199b0`,
  `0x10024211`). The mast seen "sunk to a stub" once its turret was lost is
  standing behind the tower's own drum
  ([What stops a tower's mast at the top](#what-stops-a-towers-mast-at-the-top--read-and-seen)).
  ~~Open: what the stowing arm was written for.~~ — **read** 2026-12-15, as far as the
  binary goes: for nothing the shipped game does. The setter is one of four built on one
  template, and the camouflage's and the repair system's off halves have callers
  (`0x10017fcc`, `0x10017d2d`, `0x10034965`) where the mast's has none: one reference to
  it in `Behavior.dll`, the fight module's with 1, no pointer, no jump into it, the latch
  written at three sites and no wider store on the set; and no state graph plays the mast
  ([What stops a tower's mast](#what-stops-a-towers-mast-at-the-top--read-and-seen)).
