# Turrets — two mountings, their sockets, and the role they give a unit

A robot is a chassis with one turret on it, and the turret carries everything
that points: the guns, the radar, the deflector and the camera. It also decides
what the robot *is*. A warbot, a transport, a builder and an HQ unit differ in
their turret and in nothing else the engine looks at.

**Every claim is tagged**, as in [23-economy.md](23-economy.md). *Measured*
means `openparkan verify` re-derives it. *Read* means it comes from the
disassembly at the address given. *Guess* fits the evidence but is not
established.

## Twenty-eight turrets, each built twice — *measured*, and *read*

`objects.rlb` holds 55 turret records, `e_tur_<size><mounting>_<nn>`. The size
letter is the usual one ([18-vocabulary.md](18-vocabulary.md)): `t` tiny, `l`
small, `m` medium, `b` large and `h` hero. The second letter is `t` or `b`.
Every turret but the hero's comes in both, 27 pairs in all. **The two letters
are two mountings of one turret**:

- **Shared data.** The pair shares its `objects.dlb` entry (name, code, costs),
  its mesh, its `.wea` and its `.ndp`. Both name the same `o_tur_<size>a_<nn>`
  files.
- **The controllers differ in one bit.** Each has its own `.cpt` and `.ctl`, and
  on all 27 pairs the controllers differ only in the turret component's flags
  word at record `+8` ([13-control.md](13-control.md#the-component-record)).
  Bit `0x4000000` is set on every `t` and clear on every `b`.
- **Research.** The research tree names both parts under one item, so
  researching a turret opens both mountings (docs/16-research.md's "pair of
  mounting variants").

**`b` hangs under a flyer; `t` stands on the ground** (*measured*):

- All 83 `b` turrets in the shipped assemblies sit on a chassis whose catalogue
  name says Flying or Helicopter.
- All 289 `t` turrets sit on one that doesn't.
- That is the upside-down turret socket
  [07-objects.md](07-objects.md#how-parts-attach) found on the flying chassis.

The bit is what the turret code reads (*read*). The turret class (constructor
`Control.dll:0x10027050`, vtable `0x1003caf8`, kept at control-system `+0x5c8`)
flips its aim on it:

- **Set (upright).** All three components of the aim triple are kept as 1 − v,
  at init (`0x100271c7`) and again when read (`0x100276ed`).
- **Clear (hung).** The strafe offset handed to the turret is negated
  (`0x100289b5`, [Aiming and the camera](#aiming-and-the-camera--read-and-measured)).

So the channels of a hung turret see the triple as stored, and the channels
of an upright one see 1 − v. The node is upside down under a flyer, which is
what makes the two agree on screen (*derived*, below).

A second bit, **`0x8000000`, marks the HQ turrets** (*measured*). It is set on
all 14 HQ records, both mountings. Of the rest, only `o_tur_lb_06` carries it,
and its `t` twin doesn't: a slip in the data, by the look of it (*guess*).

**What reads it** (*read*):

- **The control system.** It answers it as bool query 13 of its interface
  `0x204`: slot 4 (`0x1002b410`) tests the turret's record flags
  (`0x1002b7bb`).
- **The component interface.** `0x202` turns that into value 117 (`0x1002e8db`).
- **`iron3d.dll`.** Its `IsHQ(unit)` (`0x10076f50`) asks value 117 of the unit's
  first class-1 component, and seven places call it. What they gate is in
  [An HQ unit in play](#an-hq-unit-in-play--read).

## A turret is a turret, a radar, a camera and a deflector — *measured*, and *read*

**Components.** All 28 robot turret controllers open with the same four components:

| class | what | values |
|---|---|---|
| 1 | the turret | all zero |
| 8 | a radar slot, labelled `i_rdr_<size>` | 0.5, 0.5, 0.5, range 500 (small) or 800 (medium, large), period 750 |
| 4 | the camera | 0.1, 1000, 1.3, 1, 150, 1 on every one |
| 21 | a deflector slot, labelled `i_def_<size>` | six times 0.5 |

**The labels name the part size the turret takes** (*measured*):

- All 744 radar and deflector parts fitted to a turret in the shipped assemblies
  match the size in the label on their turret's radar or deflector component.
- Mostly that is the turret's own size. The medium transport turret takes small
  (`l`) parts. The tiny turret takes a small radar and a tiny deflector.
- The part's own values are in `intsys.rlb` ([25-sensors.md](25-sensors.md),
  [26-damage.md](26-damage.md)).

**The camera** (class 4, constructor `0x100233d0`) creates a view with
`World3D.dll!CreateObject` type 5 and hands it its values 0, 1 and 2
(`0x100238b0`, *read*). By their numbers they are a near plane, a far plane
and a field of view of 1.3 rad; ~~the names are a *guess*~~ the near and the far are
*read* too: the sun's draw hands the block's `+0xc` and `+0x10` to a projector that tests a
point's depth between them and builds its z from them
([10-sky.md](10-sky.md#the-lens-flare)).

**Values 3–5 (1, 150, 1) have no reader found.** The camera class never
touches its record past value 2. A scan of five modules for a value query
with a literal id of 3, 4 or 5 finds seven, all in `Control.dll` and all on
other classes (`0x100243dd`, `0x10024445`, …); that is the positive control.

**The field of view is horizontal** (*read*, in `Terrain.dll`, whose
`LoadCamera` `World3D.dll` re-exports):

- The camera keeps tan of half its angle (`0x100415a1`).
- It scales screen x by that alone, and y by it × height ÷ width
  (`0x1007f190`, `0x10077982`, `0x1008c1d0`).
- At 4:3 that is 74° across and 59° down.

Two links in this are *guesses*: that type 5 is that camera, and that value 2
is the angle it keeps. See
[Aiming and the camera](#aiming-and-the-camera--read-and-measured).

**Turn rates and limits are not in the frame.** All 58 controllers in
`turrets.rlb` carry the constructor's defaults on every frame slot
([13-control.md](13-control.md)). A turret's rates and limits are its two
**channels**, section-2 records
([Aiming and the camera](#aiming-and-the-camera--read-and-measured)).

**Hit points** (*measured*). The turret, its radar and its deflector sit on
three separate nodes, each with its own `.ndp` hit points:

| turret | body | radar node | deflector node |
|---|---:|---:|---:|
| tiny | 120 | 100 | 75 |
| small | 270 | 190 | 130 |
| medium | 720 | 240 | 190 |
| large battle, HQ, transport | 3,000 | 600 (HQ 800) | 800 |
| large builder | 1,500 | 350 | 350 |
| small HE | 80 | 190 | 130 |
| Transformer | 15,000 | 2,500 | 2,000 |
| Small tower | 3,500 | 1,500 | 1,500 |
| monsters C4M1 / C4M2 / C5M1 | 66,000 / 10,000 / 80,000 | 28,000 / 2,500 / 20,000 | 22,000 / 2,000 / 20,000 |

"Body" is the node under the class-1 component. Shooting the radar node blinds
the unit ([25-sensors.md](25-sensors.md)); shooting the deflector node drops the
shield bubble ([26-damage.md](26-damage.md)).

## Aiming and the camera — *read*, and *measured*

**A section-2 record is a channel** (*read*, turret code
`0x10027170`/`0x100289f0`; *measured* on all 58 turrets):

| Offset | Field |
|---|---|
| +0 | the **node** the channel animates |
| +4, +8 | first and last animation frame |
| +0xc | initial value, 0–1 |
| +0x10 | a second control point, or −1: the camera channel's `CameraCenter` |
| +0x14 | a **control point** in the same-stem `.cpt` |
| +0x18 | rate: value per second |
| +0x1c | span: radians from value 0 to 1 |
| +0x20 | flags; 3 on every yaw channel |

**The node is +0** (*read*, loader `0x10008fb9`; *measured*). All 991 channels
of the controllers that `objects.rlb` pairs with a mesh name a node of that
mesh. On 588 of the 593 that span frames, those frames move the node, posed as
the engine poses it. As a control, the next node moves on 149, and +0x14 read
as a node on 87. On the
hero turret the four channels animate `CP_m1o1`, `Turn_m1o1` (49–53),
`GP_m1o1` (55–57) and the barrel `Gun02_m1o1` (58–60).

**The flags** (`+0x20`, *read* `0x10009950`, `0x10021a30`):

| Flag | Meaning |
|---|---|
| 1 | wraps |
| 2 | inverts, 1 − v |
| 4 | is not driven by the component update (the camera) |
| 8 | joins the turret's list (the gun mounts that follow pitch) |
| `0x10` | plays the node's material, not its pose: the value is the material manager's slot-5 fraction. Only the 12 belt channels of the three tracked chassis carry it ([28-chassis.md](28-chassis.md#the-belt-is-a-material-a-channel-plays--measured-and-read)) |
| `0x40` | takes the previous channel's value (`AR_*`, `AL_*`) |

**A turret's two component entries are its yaw and pitch channels.**

- **Pointing** (*measured*): on all 58 turrets the yaw channel points at
  `TurretDirect` and the pitch channel at `TargetDirect`.
- **Yaw** spans 6.28 over four frames on every turret.
- **Pitch** spans two frames: π/2 on 57 turrets, 1.92 rad (110°) on the
  hero's.
- **Where it starts**: the pitch channel starts at 0.111 on 52 turrets, 0.167
  on 5 and 0.273 on the hero's. **The start is level on every robot turret**
  (*measured*, all 55 `e_tur` records, within a degree). So the limits are
  −10°…+80° on 52, −15°…+75° on the Small tower's two and −30.5°…+79.4° on the
  hero's.
- **Rates**: yaw 0.5–0.85 turns a second (100 on the hero and two others),
  pitch 0.3–0.75 spans a second.

**The value is an animation frame** (*measured* on `o_tur_ha_02.msh`):

- The yaw frames 49, 51 and 53 turn `Turn_m1o1` to 180°, 0° and 180°, so 0.5
  looks ahead.
- The pitch frames 55, 56 and 57 tilt `GP_m1o1`'s sight to −30.5°, +24.4° and
  +79.4°. That is a 1.919-rad sweep against the channel's 1.920, and the
  initial 0.2727 lands within 0.6° of level.
- The engine plays frame = first + v × (last − first) on the node's own
  segment (*read*: `0x10009950` hands the node the pair and its value;
  `AniMesh.dll:0x10008b30` lerps across it).

**The aim is linear in the value** (*read*, and *measured*):

- **Between keys.** `AniMesh.dll:0x10012880` poses a fractional frame from the
  key at or before it and the next. It lerps the position and hands the two
  rotations to `Ngi32.dll`'s `g_FastProc` slot `+0x44`. That slot's generic
  build (`Ngi32.dll:0x10014630`, set at `0x10003bc6`) is a shortest-arc slerp:
  its weights come from the acos of the dot product, and it goes linear when
  the dot is within 1e-5 of 1. The CPU-specific builds (`0x10017f50`, and the
  one installed at `0x100040c6`) were not read.
- **The keys are even.** On all 55 robot turrets the yaw frames face 180°,
  −90°, 0°, +90° and 180° in turn: a quarter turn a frame, so 0.25 looks to −x
  and 0.75 to +x. Every pitch channel rises in two equal steps. A slerp over
  even keys about one axis turns at a constant rate, so the angle is linear in
  v (*derived*).

**How the aim moves** (*read*):

- **Storing the target.** The component interface stores the target triple at
  `+0x9c` (`0x1002eb70`).
- **The mounting.** An upright (`t`) turret keeps it as 1 − v, at init
  (`0x100271c7`) and again when read (`0x100276ed`). So the channel sees v.
- **The step.** Each tick, with dt = elapsed ms × 0.001 (`0x10027765`), each
  channel moves toward its target by at most rate × dt (`0x100289f0`). A
  wrapping channel takes the short way round.
- **The pitch clamp.** Mouse Y is clamped to [0, 1] by the row, so the
  channel's span is the pitch limit.
- **The hero** tilts 0.25 × 0.006 × 1.2 × 1.92 = 0.0035 rad a filtered count,
  at most 0.75 × 1.92 = 1.44 rad/s. Its mouse never sends its yaw channel a value:
  the hull turns instead. Its take sends it the one
  ([below](#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
- **The strafe offset.** The turret's first entry also carries −(the strafe
  angle, eased across the step) ÷ the yaw span, negated when hung
  ([24-motion.md](24-motion.md#from-input-to-motion--read-and-measured)).
- **A machine's turret leads its hull.** While the player drives a machine, its
  hull comes round under a turned turret at up to 0.7 × its live yaw rate, and
  the turret holds its heading meanwhile. Keypad 5 switches this off and on
  ([The hull follows the turret](#the-hull-follows-the-turret--read-and-measured)).

**What a turret traces** (*read*). A turret's target is a pair, an object's id
and **a node of it**, kept at `+0x94` and `+0x98`. The setter
(`Control.dll:0x100280d0`) makes a node of −1 into 0, and does nothing — no
relink, so no gun's lock starts again — when the pair it is handed is the one
it holds (`0x100280e7`–`0x100280f9`).

- **The point it traces is that node's own sphere's centre** (`0x10028c40`,
  called from the trace at `0x10028679`): interface `0x20` slot 3 asked with the
  pair and the request at `0x10048110`, whose fourth word a static initialiser
  sets to 1 (`0x100291b5`), which is the sphere of the node's level-0 slot
  through the node's matrix (`AniMesh.dll:0x1000f3c5`). The other request, at
  `0x10048000`, the module's default that gets the object's node sphere, is
  asked only for a pair with no id or with a node of −1 or −2
  (`0x10028cb4`–`0x10028cc3`), which the setter never leaves it with.
- **It asks for the object afresh each takt** (*read* 2026-12-28): `0x10028c40` looks the id up in the world's queue
  (slot 11, `GetIGObject`, `World3D.dll:0x10007860`) and takes the node's sphere where it is now, and its velocity
  with it. The turret keeps no place, so a target its unit has lost is followed itself, however far it goes
  ([29-weapons.md](29-weapons.md#a-turret-follows-the-target-its-unit-has-lost--read-measured-and-seen)).
- **It gives up a dead part** (`0x100286ca`–`0x1002871e`): with an id and a
  node other than −2, it asks the target's `ILifeSystem` for that node's life
  over its maximum, and traces nothing while that is 0 or less. Before that it
  gives up a target whose owner word reads `0xfffe` (`0x100286b0`–`0x100286c4`),
  and one that is its own unit (`0x1002865f`–`0x1002866c`). These three keep the pair. An id nothing answers any more
  loses it: the trace puts (0, −2) in its place (`0x10028684`), and the next takt relinks the guns to none
  (`0x10027fb2`). **It asks no clan, no distance and no radar.** Every event is listed in
  [29-weapons.md](29-weapons.md#when-a-turret-lets-its-target-go--read).
- **Who names the node.** The player's target is handed with node 0
  (`iron3d.dll:0x10091b0e`), and an AI unit's with the part its fight module
  picked, a deflector on 435 of the 458 shipped assemblies
  ([29-weapons.md](29-weapons.md#the-part-the-ai-aims-at--read-and-measured)).

**What a trace does with the point** (*read*). In `CIS_POINTTRACE` the target triple is
not a yaw and a pitch but the point itself:

- **The trace stores it past the setter.** The routine `0x10028640`, which the turret's
  takt calls first in that state (`0x10027625`), writes the traced point into `+0x9c`
  with its own three moves: the point at `0x1002874d`, or at `0x10028933` the place where
  a target moving at its velocity, less the unit's own (`0x100287fe`–`0x10028830`), meets a round at
  the lead speed; a recording bears it out,
  [29-weapons.md](29-weapons.md#a-turret-follows-the-target-its-unit-has-lost--read-measured-and-seen). Neither comes near
  interface `0x202` slot 14. Failing, the takt writes the channels' first values there
  instead (`0x1002763b`–`0x10027683`, 1 − each on an upright turret), and steps toward
  them at the rate for the one tick, as if in `0x100`: **the turret goes back ahead**, and stays there while the
  trace goes on failing. openparkan left it at its last angle until 2026-12-28.
- **It asks each channel for an angle** (*read* 2026-12-18). `0x10026e20` takes an axis, an
  origin and two points. Each point less the origin is cut to its part square to the axis
  (`0x10005bb0`, the dot `0x10015fe0`, the scale `0x10013a60`, the divide by the axis's own
  square `0x10023bc0`) and normalised through `g_FastProc`'s `+0x34`; the answer is the acos
  of the two's dot, held to ±1, negative where their cross product points against the axis
  (`0x10026f6e`–`0x1002703c`). So it is the turn about the axis from the first point to the
  second, −π to π.
- **The yaw is the point's bearing from `TurretDirect`.** The takt asks `0x1001b4f0` in mode 0
  for the yaw channel's two points (`0x10027531`–`0x1002755a`) — its second, `+0x10`, for a
  position and a direction, and its own, `+0x14`, for a position, the runtime entry keeping
  them at `+8` and `+0xc` (`0x10008fb9`–`0x10008ff1`) — and brings the traced point into the
  unit's frame through the body's matrix (`0x10015f20`, then `g_FastProc`'s `+0x84`, the
  transpose with the translation off, `0x100275c2`). The axis and the origin are the second
  point's direction and position, the first point the first's position, the second the
  traced point. The value asked is the channel's first value + that angle ÷ its span
  (`0x100275df`–`0x100275e8`).
- **The pitch is the point's rise over the yaw point's level** (`0x10027826`–`0x10027933`).
  The same routine, the same origin, but the axis is (point − origin) × the yaw axis, the
  first point the traced point dropped onto the plane through the origin square to the yaw
  axis, and the second the point itself: the elevation over that plane, positive on the side
  the yaw axis points to. The value asked is the pitch channel's first value + it ÷ its span.
  Both angles take the points as they stood before the yaw's step (`0x10027619`); the
  `0x10022120` between the two only times the step. Neither value is held to the channel's
  ends there: the wrap or the clamp is the step's.
- **So a trace aims from the turret's rest, not from where it looks** (*measured*). Over every
  controller with a turret component, the 58 of `turrets.rlb` and `r_l_06` of `bases.rlb`
  name `TurretCenter` and `TurretDirect` for the yaw channel's two points, and on 57 of the 58
  turrets both sit on node 0, the turret's root, which no channel plays (the hero's
  `TurretCenter` is on its node 3). On those 57 `TurretCenter`'s direction is node 0's −y, and
  `TurretDirect` stands along node 0's z from it once cut square to that, 0.5 to 1 m. The
  bearing is measured from that line and the rise from that level, and each is added to the
  channel's first value: the yaw's 0.5 on all 58, which looks ahead, and the pitch's level
  start. In openparkan's poses, on the eight turrets
  of C03 Mission 02's units and buildings, the values so asked put the sight within 0.09° of
  the line from `TurretCenter` to points all round and from 5° under to 60° over, wherever the
  pitch can reach (the install test `c03_m02s_traced_turrets_look_at_their_point_from_their_rest`).
  The five controllers of `animals.rlb` with a turret are traced the same way; on the two
  spiders `TurretDirect` stands on `TurretCenter`, so the yaw's first point is nothing, which
  `g_FastProc`'s normalise leaves nothing, and the yaw asked is a quarter turn of its span
  whatever the point, on a channel that poses nothing
  ([34-progression.md](34-progression.md#the-medusas--read-and-measured), *read* 2026-12-18).
- **It keeps a share of the aim.** `+0xf0` is 1 − the greater of the two gaps between what
  each channel has and what it is asked (`0x10027a02`–`0x10027a7d`), the gap doubled when
  the yaw channel wraps, as all 58 do, and never below 0 (`0x10027aad`). The gaps are plain
  differences, so a yaw of 0.99 asked for 0.01 reads as far off. A pitch its channel cannot
  reach keeps its gap for as long as the point stays out of reach.
- **The stage.** `+0xec` is 3 on a new target or a set triple (`0x10028b90`), 2 as a trace
  starts (`0x1002864d`), 1 once it has a live point (`0x10028730`), and 0 when the share
  comes to exactly 1 (`0x10027aee`). Every pass of the trace starts it again from 2.
- **Property `0xf00`** (`0x10028bb0`) is that share × 1.1, held to 1 (`0x10028bd7`, the 1.1
  at `0x1003cb3c`), where an object's slot 36's slot 12 answers −1; otherwise the share
  alone. **−1 is a game with no network session** (*read* 2026-12-27, once *inferred*): the object
  is `World3D.dll!GetQueue`'s, its slot 36 (`0x100055e0`) the `Net.dll` object it was built with
  (`0x100052a6`–`0x100052bc`), and that one's slot 12 (`0x10004ac0`) its `+0x3858`, −1 as it is
  built (`0x10004a57`) and as a session fails or ends (`0x10005e3b`, `0x10005f75`, `0x10005fef`),
  1 for the player who opens one (`0x10005e5d`) and 0 for one who joins (`0x10005f91`). So **in a
  single-player game a turret always has the 1.1**. What that does to the fight module is
  [29-weapons.md](29-weapons.md#how-the-ai-fires--read)'s.

**Which way a count turns** (*read* chain, *derived* sign):

- **Counts.** DirectInput's relative mouse state is copied as it comes
  (`World3D.dll:0x10013a1c`), and in that API x grows to the right and y
  toward the user.
- **Pitch.** Mouse down adds to the stored y. An upright turret's channel
  sees 1 − y, and pitch channels carry no invert flag (0 on all 58). So the
  value falls, the frame falls toward `first`, and the sight lowers: every
  pitch channel's elevation rises with its frame (*measured*). Mouse down looks
  down unless `MOUSE_REV_Y` is set. It moves the sight and nothing else: a flown
  bot's altitude figure stays put through a whole sweep of it (*seen*,
  [24-motion.md](24-motion.md#a-flyers-height--read-and-measured)).
- **A machine's yaw.** Mouse right adds to the stored x. The upright 1 − v
  and the yaw channel's invert flag (3 on all 58) cancel, so the value rises
  toward 0.75, which faces +x. The running gear puts the left side at −x
  ([24-motion.md](24-motion.md#running-gear-legs-wheels-and-tracks-by-side--read-and-measured)),
  so +x is right. Mouse right turns right.
- **The hero's yaw.** Mouse right adds to the pending turn's z, and the
  integrator turns the hull by −(z − 0.5) × 2π (`0x10014858` negates it). The
  turret-led drive above uses the same form to bring a machine's hull round
  to a turret turned toward +x. For that to follow the turret, −z must be a
  right turn. So mouse right turns the hero right too.
- **The developers' labels agree** (*measured*). In `m1.tbl` and `m2.tbl`
  `OBJ_TURN_LEFT` sends `MCMD_ROTATE_Z` +0.7 and `OBJ_TURN_RIGHT` −0.7.
  That value is the spin's z (`World3D.dll:0x1000fe77` → `IControl` slot 4,
  `Control.dll:0x10004440`). So +z turns left, and a mouse count's −z turns
  right.
- **Three more consistencies.** `A` sets the strafe to +π/2, and it moves left
  only if +z turns left. The turret's counter-turn toward +x cancels that. A
  machine whose left gear is weaker gains +z spin, and veers toward its
  damaged side.
- **A hung turret** is the same on screen. Its channel sees the stored value,
  not 1 − v, and its node is upside down.

**The guns' sight** (*read* `0x10028130`, `0x1002a610`; *measured*):

- **What the turret hands each gun.** Its target, the yaw channel's second
  point and the pitch channel's point. On all 59 turret components those
  points are `TurretCenter` and `TargetDirect`.
- **The ray.** A gun aims its round at the first thing a ray from
  `TurretCenter` along `TargetDirect` meets, and at no nearer than 100 m. The
  camera looks along the same `TargetDirect`, so the shot goes where the
  crosshair is (*derived*).
- **Follower channels.** A channel flagged 8 joins the turret's list
  (`0x10009120`). Each tick the turret aims its gun's mount with it and sets
  that gun's ready byte (`0x10027f51`). How it decides is not read. On the hero
  there is one per gun: `Gun01`, `Plz01`, `Lz01` and `Rk01`.

**The first-person eye** (*read* `0x100234c0`; *measured* on the hero):

- **The camera's channel** points at `TargetDirect`, with `CameraCenter` the
  point just before it. This holds on all 58 turrets.
- **Which point is which** (*read*). `Control.dll:0x1001b4f0` returns a
  point's position (record `+0xc`) and vector (`+0x18`), scaled by the object
  and carried into the world through its node.
  - **The eye** is `CameraCenter`'s position, plus the shake
    (`0x10023603`; `0x1002368b`).
  - **The look** is `TargetDirect`'s vector (`0x10023618`).
  - **The up** is `CameraCenter`'s own vector. The camera crosses it with the
    look to get the side (`0x100236bc`), and the look with the side to get the
    up (`0x100236eb`).
  - **The frame** is a matrix whose columns are look, side, up and eye
    (`0x10023741`), with the bottom row (0, 0, 0, 1).
  - **If the two vectors are parallel** the camera builds a frame about the look
    alone (`0x10003ef0`, called at `0x10023769`), and it is a square frame, not a
    fallback:
    - **The test** is the side's own length. `g_FastProc` slot `+0x98`
      (`Ngi32.dll:0x10020000`, installed at `0x10003d1a`) normalises a vector in
      place and returns the length it had; the camera calls it on the side it has
      just crossed and compares against **0.0** (`[0x1003b18c]`, `0x100236d0`). So
      the branch is taken on an exactly zero cross product, not on a near-parallel
      pair.
    - **The side** is the look's horizontal perpendicular, (−look y, look x, 0),
      normalised through `g_FastProc` slot `+0x34` where the look's z is not zero
      and left alone where it is, a look with no z making that vector unit already
      (`0x10003f18`–`0x10003f63`).
    - **Except on the axes**: where the look's x is exactly zero the side is the
      **world x axis** and where its y is, the **world y axis**
      (`0x10003f65`–`0x10003fa8`, the triples at `0x10041d80` and `0x10041d90`,
      set to (1, 0, 0) and (0, 1, 0) at `0x10003e40` and `0x10003e60`). Those two
      drop the sign the perpendicular would have carried, so half the looks on
      each axis get a frame rolled 180° against the general one.
    - **The up** is look × side, as the square case's is
      (`0x10003fac`–`0x1000405f`), and the bottom row is again (0, 0, 0, 1)
      (`0x10003fc3`–`0x10003fea`). A camera looking straight up gets side +x and
      up +y; one looking straight down, side +x and up −y.
    - **No shipped camera reaches it** (*measured*, `openparkan verify`). Posing
      every camera's two points over every frame its own and its turret's channels
      play, the look's closest approach to the up over the **63 camera components**
      the object library names is **9.99°** (`e_tur_lt_01`): 54 come no nearer than
      10°, 7 no nearer than 15°, and the two animal cameras, whose points are
      `GunM_X` and `GunM_Y`, stay square. That is the pitch limit read above — the
      look starts level, square to an up of ±z, and rises at most 80° — so the
      degenerate branch is unreachable on the shipped data.
- **The data agrees** (*measured*): `TargetDirect` is +y on all 58 cameras.
  `CameraCenter`'s vector is +z on all 31 upright ones and −z on 25 of the 27
  hung ones. The two hung exceptions are the Transformer's and the Small
  tower's, which no mission hangs.
- **A point's node.** A `.cpt` point's second float is an int32, the node it
  sits on ([07-objects.md](07-objects.md#ctpt--control-points)).
  - On the hero, `CameraCenter` sits at the origin of node 35, `CP_m1o1`: not
    animated, flag `0x20`, a child of `Eye_m1o1`.
  - `TargetDirect` is +y on node 34, `GP_m1o1`, which the pitch frames tilt.
  - The eye is 0.876 above the turret root and 0.16 forward, and it does not
    move with pitch.
  - The camera component's own node is the eye's on only 7 of 58 turrets, so
    the point is what places it.

**The eye holds the heading while the body turns under it** (*read*, and *measured*; corrected
2026-12-23, this page having had it swing with the gait):

- **What the points ride on** (*read*). The camera asks `0x1001b4f0` for both
  points in mode 0 (`0x10023603`, `0x10023618`), which takes the point's node's
  model matrix from IAnimation slot 4. That matrix carries every node above it,
  the root's rotation included. The pose walk clears only the root's
  translation ([07-objects.md](07-objects.md#how-the-engine-plays-it--read)).
  Each update builds the frame from the two points afresh, with no filter.
- **What the hero's turret hangs on** (*measured*). `tut1_p`'s turret hangs on
  node 9, `Base_TL`, a child of the body node `B_Dn` (node 0), at
  (0, 0.028, −0.077).
- **How the body node turns** (*measured*).
  - `R_H_02`'s node 0 yaws in 2.5° steps a frame, out to 10° each way and
    back, once over each cycle: run frames 18–34 (−10° at 22, +10° at 30) and
    walk frames 5–13.
  - It never pitches or rolls, and its mean over a cycle is 0.
  - Its 5.59 of run travel and ±0.13 of side sway are the translation the walk
    clears.
- **His torso takes the turn out** (*read*, and *measured*). `B_Md`, the node between the yaw
  channel's and the eye, is on no channel, so it plays the body's frames
  ([07-objects.md](07-objects.md#how-the-engine-plays-it--read)). It turns −10° at frame 30 and
  +10° at 22, against the body's +10° and −10°, and over the 44 frames his states play the two
  leave 0.6° at most. It leans 10° forward besides, and `B_Up`'s children, the eye and the gun
  mounts, lean as far back: his chest is bent over and his sight level.
- **So the view holds his heading** (*measured* on openparkan's engine), within half a degree
  over a run and within one as he starts a strafe, where two states' poses are mixed. The sight's
  `TurretCenter` and `TargetDirect` and the barrels' points sit on the same turret and hold with
  it. The recordings' views are as still.
- ~~Nothing takes the turn out, the hero's yaw channel being never sent a value, so the view swings
  10° each way, once a run cycle.~~ The yaw channel is not, and the torso is what this page
  missed. openparkan held the view still by hand for comfort, with a switch, `--sway`, for the
  game's; it plays the torso now, and both are gone.

**Free look** (`0x10023788`, *read*; rows *measured*):

- **Mode.** In mode `0x200`, the constructor's, the camera turns its view by
  its own triple `+0x94`.
- **Pitch** is (0.5 − y) × π about the side axis. Clamped, that is ±90°.
- **Yaw** is (0.5 − x) × 2π about the up axis, wrapping. Roll is 0.
- **Rows.** Shift + mouse X adds 0.1 a step, Shift + mouse Y 0.15. Releasing
  Shift, or Shift + right button, sets both back to 0.5 at once.
- **Other cameras.** No second camera component exists on the hero's turret.
  A third-person view was not found.
- **Its signs** (*derived*). The side axis is up × look, which points left
  (−x for an up of +z and a look of +y), and both angles go through the rotation routines the hull's
  attitude uses, applied the same way round (`g_FastProc` `+0x3c`, then `+0x10`
  on the frame). Shift + mouse right gives a negative yaw about up: right, like
  the hull. Shift + mouse down gives a negative angle about the left axis,
  which tips the look up. So of the two free-look axes exactly one runs
  opposite to the main controls, and on these readings it is the vertical.
  Checking this in the game is cheap and has not been done.

**The camera shake** (*read*):

- **What feeds it.** Each machine tick hands every camera component the
  machine's change in velocity over the step, (previous − current) ÷ the step
  in seconds (`0x1000c6e7`). The velocity comes from two successive pose
  matrices; the previous one is kept at `+0x664`.
- **A jolt** (`0x10023ab0`) whose squared size reaches 0.3 starts a blend.
  The offset then runs from where it was (`+0xc8`) toward half the jolt
  (`+0xb0`) at (t − start) ÷ `+0xac` (2.5 s); the start is stamped at `+0xa0`
  and `+0xd4` is set.
- **A smaller jolt** during a blend ends it. The offset reached becomes the
  amplitude, and it rings down as amplitude × cos(π/2 × `+0xa8` × t) ÷
  (t + 1)^`+0xa4`, with the constructor's 3 and 3 (`0x10023566`–`0x100235c3`).
  A smaller jolt at any other time does nothing.
- **The eye moves** by the offset clamped to unit length, times 0.02
  (`0x10023646`, `0x10023677`): 2 cm at most.

### A turret handed to the player looks ahead — *read*, and *seen*

The manual controller's permission method (`World3D.dll:0x1000ed20`), told bit 1 for a
class-1 component, sets its state to `CIS_MANUALCONTROL` (`0x1000ee5e`) and sends it
**(0.5, 0.5, 0) through the component setter** (`0x1000ee71`–`0x1000ee8e`, slot 14).

- **Who tells it.** The Wizard's refresh (`Wizard.dll:0x10003890`), which re-sends every
  component's bits, runs on control message 7 (`0x10001d10`) and on each change of a group
  word. So the turret goes back to the middle at every take at auto-driver level 0 or 1,
  each step of the level that gives it the turret, the hero's take with word 3 as a level
  starts (`iron3d.dll:0x100a2a3c`, `0x100a355f`, `0x100a3d9d`) and as a bot is left, and a
  tower's manual control. Level 2 gives the turret to the AI, so its bits are 0 and it
  is left alone.
- **That is what ends a fight's `0x400`.** Every aiming pass puts an AI turret there
  (`Behavior.dll:0x10024c51`), and this line is what takes it out.
- **So a take opens at a pitch value of 0.5** (*derived*): on the hero's 1.92 rad channel,
  whose level is 0.273, that is **24.4° up**. On a hung turret the node stands upside down,
  so the 52 turrets' 35° above their level is **35° under** it on a flyer.

*Seen*. At a field of view of 1.3 rad across and a frame of 4:3, a sight 24.4° up puts a
flat horizon 90% of the way down the frame:

- *Outflanking Maneuver* (`1X-DyyPw0_w`) opens at 74 s, under the objectives' panel, with
  the rock on the horizon at 80–92% of the frame's height; *The Field Base*
  (`DW8XuX10y0U`) at 84 s with the hill's foot at 85–90%. Both players then bring the sight
  down with the mouse, by 81 s and by 91 s.
- *The Constructor* (`VUOXXTEuxeQ`), a hard cut at 249.4 s into the L-2f, whose turret
  `e_tur_bb_01` is hung (flags 0): sand and the bot's own shadow to the top of the frame, no
  horizon, where a level sight would split it. tan 35° is 0.70 against the frame's 0.57
  above the middle (*derived*). The bot had never fought, so that is not where its AI had
  left it. *Unstable Equilibrium* (`CxlS0fqCI5M`) opens the same way into a flyer at 739 s.
- A control for the sight's sign: the hero, at the same cut in *The Constructor* at 331.8 s,
  comes out with its horizon low in the frame, not high.

openparkan kept the channel's first value through a take, so its missions opened level and
a boarded flyer looked at the horizon; it now does this.

## The hull follows the turret — *read*, and *measured*

A driven machine's mouse turns its turret, not its hull: `m1.tbl` and `m2.tbl`
send mouse X to the turret's `ANGLE_X`
([39-boarding.md](39-boarding.md#driving--read-and-measured)). The hull then
comes round under the turret by itself, for as long as the machine's
**turret lock** is on.

**The lock is a byte at machine `+0x65c`** (*read*).

- **Property 179 (`0xb3`) holds it.** The property setter's case
  (`Control.dll:0x1000ea66`) stores 1 when the object's agent kind (`+0x50`) is
  4, a unit, and the value is non-zero, and 0 otherwise. The getter's case
  (`0x1000e76c`) hands it back.
- **Control message 7 writes it too** (`0x100319ed`, `0x10031a38`): 1 for a
  unit given argument 1, the player, and 0 for argument 0, the AI, or 2,
  frozen ([29-weapons.md](29-weapons.md#who-may-drive-a-units-guns--read)).
  The constructor clears it (`0x10007281`).
- **Taking a unit over sets it.** Once `iron3d.dll`'s takeover (`0x10074ff0`)
  has handed a unit to the player, it sets property 179 (`0x100750fd`). The
  value is 1 unless the unit is the hero (Type `0x1020000`) or its auto-driver
  level `+0x9c` is not 0; then it is 0. Binding a record gives the hero 0
  (`0x10074de9`).
- **Keypad 5 toggles it.** `m1.tbl` and `m2.tbl` bind `SCAN_G_5` to
  `MCMD_LOCK` on the turret, labelled `TURRET_LOCK`; `hero.tbl` has no such
  row (*measured*). `World3D.dll`'s case for message 21 (`0x1000fcbf`) acts as
  the key goes down. It reads property 179 through interface `0x16` and writes
  back its negation (`0x1000fd49`).
- **Nothing else passes 179** (*read*, as a search). Across the modules the
  immediate appears only in those two places in `iron3d.dll` and those two in
  `World3D.dll`, plus one unrelated string id (`iron3d.dll:0x10067df0`). None of
  them is in `Behavior.dll` or `Wizard.dll`.
- So the lock is on only for a unit the player drives at auto-driver level 0.
  The hero never has it, and the AI never drives this way.

**The gap** (*read*). The component setter (`0x1002eb70`) adds each change of
the turret target's x to body `+0x38` (machine `+0x1ec`) and wraps it
(`0x1002ec23`), whether or not the lock is on. At 0.5 the turret faces the way
the hull does.

**The AI's aiming does not reach it** (*read*). The setter is interface `0x202` slot 14,
and the trace does not call it: it writes `+0x9c` itself
([What a trace does with the point](#aiming-and-the-camera--read-and-measured)). The other
writers of `+0x9c` are the takt's rest (`0x10027673`), the first update (`0x100271a0`,
`0x10027204`), the restore (`0x100280a0`) and the control takt below (`0x10005b29`), and
of body `+0x38` the constructor's 0.5 (`0x10014297`), the integrator and the restore. The
search is `analysis/slotcalls.py 0x202 14`: 193 calls at `+0x38` in the install, 9 of them on a pointer
that may be the interface, and those 9 push the receiver and at most a string (the 7 in the
fight module; `iron3d.dll:0x1007e532` and `0x1007e6f8`). Read one by one, none of
`Behavior.dll`'s 55 at that offset, `ai.dll`'s 6 or `Wizard.dll`'s 0 hands over an index and
a triple. The control is the same reading of `World3D.dll`'s 21, which finds the two it
should, the row handler (`0x100101aa`) and the permission method below
(`0x1000ee8e`).

**So a turret that was tracing hands the lead a world coordinate** (*read*, *derived*).
The take's (0.5, 0.5, 0) goes through the setter
([A turret handed to the player looks ahead](#a-turret-handed-to-the-player-looks-ahead--read-and-seen)),
whose "change" is 0.5 less what `+0x9c` holds, and on a turret in a trace that is the
point's world x. The lead becomes frac(lead + 0.5 − x). The next control takt writes that
into the target's x, so a unit taken in a fight at level 0 has its turret flung to an angle
set by where its target stood on the map, and its hull swings round under it at up to 0.7 ×
its yaw rate. A turret that has rested (`0x10027673`) holds 0.5 there, its yaw's first value
on all 58, and a unit let go from a lead holds about that lead, so for those the take leaves
the gap as it was or closes it. No recording has been found with a bot taken in mid-fight,
so the swing is *derived* and not *seen*; openparkan follows it.

**The hull's step** (*read*). The spin integrator (`0x10014780`) runs once a
state step. Its dt is the step's length and its rates the live turn triple
(`+0x1b0` `+0x24`):

- **With no normalised turn pending,** the pending triple goes back to 0.5
  (`0x10014a54`). The pending flag is body `+0x1a9`, machine `+0x35d`:
  `SetNormAngle` sets it (`0x10004551`) and the spin setter clears it
  (`0x10004491`).
- **With the lock on as well,** the spin's z becomes
  clamp(−(gap − 0.5) × 2π ÷ (live turn z × dt), −0.7, 0.7) (`0x10014a96`; the
  bounds are at `0x1003bdd4` and `0x1003bdd0`). It replaces whatever the spin
  setter wrote.
- **The spin is a fraction of the live turn rate.** On each axis the step
  turns the hull by (spin + the running gear's veer) × live turn × dt
  (`0x10014b56`), plus the righting term.
- **The gap pays the turn out.** It gains (spin z + veer) × live turn z × dt
  ÷ 2π and wraps (`0x10014bc3`; the 1/2π is built at `0x10016550`). The step,
  in turns, goes to body `+0x3c` (`0x10014bff`).

**What a unit let go keeps** (*read*). Control message 7 with 0 clears the lock and the
strafe angle (`0x10031a58`, `IControl` slot 20, `0x10004560`, with zeros) and writes no
spin: the triple at `+0x1d4` stands. The same message reaches the Wizard (`0x10001ced`),
which sets its mode to 0, and its refresh sets `+0x1f7` (`0x10003c4a`), so it follows from
its next takt, and at the end of that takt writes `(0, 0, s)` through slot 4 whatever it
has to follow (`0x10003750`). With no points left it holds: a segment from the hull's own
forward axis to itself, velocity 0 and flags `0x3331` (`0x10002ee1`–`0x10002f2d`), and s is
the yaw from the forward axis to that heading (`0x100034c0`), so 0 on the takt it starts. So
a unit let go keeps **the last step's spin for as long as its next takt takes**, and no
unit let go goes without one. Only a mirror's mode, argument 2, stops the Wizard
(`0x10001d63`), and that is not a letting go.

**The turret holds its heading** (*read*). The control takt (`0x100059a0`)
writes the turret's target x as gap − (1 − s) × step (`0x10005b13`), with s the
step's phase. As the hull turns under the turret, the turret's aim relative to
the hull falls back by the same angle, eased across the step. Once the gap is
closed, it looks ahead.

What follows (*derived*):

- **The rate.** The hull turns toward the turret at up to 0.7 × the live yaw
  rate, and closes a gap smaller than 0.7 × rate × dt in one step. The
  per-axis clamp that follows (`0x10014c02`, |turn| ≤ rate × dt) never binds
  on it.
- **Every driven unit.** It works the same for walkers, wheels, tracks and
  flyers: the branch tests only the two bytes, not the chassis.
- **The spin keys.** With the lock on, `,` and `.` do nothing, since their
  ±0.7 spin is replaced every step. With the lock off, the turret turns alone,
  and they spin the hull at 0.7 × the live rate.
- **The hero.** Its mouse queues a normalised turn instead
  ([24-motion.md](24-motion.md#from-input-to-motion--read-and-measured)).

**How fast, on shipped units** (*measured* data through the read formulas).
The live yaw rate is authored × E × (1.5 r + 0.5)
([24-motion.md](24-motion.md#what-sets-the-live-limits--read)). E is the fitted
engine's drive, r the spare payload ÷ the payload. The figures are for an
undamaged unit on ground factor 1:

| unit | chassis | yaw rate authored | E | r | live | hull follows at | a quarter turn |
|---|---|---:|---:|---:|---:|---:|---:|
| Mission 02's warbot `tut2_f1.dat` | L-2f `r_b_02` | 4.2 | 0.8 | 0.202 | 2.70 rad/s | 1.89 rad/s | 0.83 s |
| Mission 04's HQ `tut4_hq.dat` | L-32 `r_b_03` | 2.28 | 1.0 | 0.114 | 1.53 rad/s | 1.07 rad/s | 1.47 s |
| Mission 04's helicopter `tut4_f1.dat` | T-2 `r_t_02` | 4.0 | 0.8 | 0.059 | 1.89 rad/s | 1.32 rad/s | 1.19 s |

A turret's yaw channel turns at 0.5–0.85 turns a second, 3.1–5.3 rad/s. So the
turret reaches the new heading first, and the hull comes round under it in
about a second (*derived*).

## The zoom — *read*, and *measured*

`CMD_JAMES_ZOOM_MODE` (738) is bound to Z in `ui_other.man` and `addition.man`
(*measured*). Its case (`iron3d.dll:0x10072428`) switches on the level's view
state word ([40-command-mode.md](40-command-mode.md#three-words-the-mode-the-view-state-and-the-camera--read)):

- **State 2**, a command view: the command camera's own zoom
  ([40-command-mode.md](40-command-mode.md#zoom)).
- **State 1**, the driven unit's camera, and **state 6**, a building's: the
  zoom of that unit record (`+0xaec`) or building record (`+0xaf0`).
- **Any other state**, the outer camera's 3 among them, does nothing.

**A unit record keeps its own zoom.**

| field | what |
|---|---|
| `+0x10` | the widest field |
| `+0x14` | the field now |
| `+0xa3` | zoom on; the constructor clears it (`0x1007e2b3`) |
| `+0xa4` | set once the record has had its first update |

- **The press toggles `+0xa3` only at an end** (`0x1007244a`–`0x100724cb`): the
  field at most 0.2 (`0x100e5c68`), or at least `+0x10`. A press while the field
  moves does nothing.
- **The widest is the unit camera's own field.** The record's first update
  (`0x10075985`) asks the camera view's interface `0x12` slot 17 for its field
  and stores it in both `+0x10` and `+0x14`.
- **Each game frame steps it** (`0x10075c51`). The frame (`0x1005e680`) updates
  the unit records (`0x1007d6e0`, `0x1005eaae`). For each record of the player's
  clan whose camera answers, the step is:
  - zoom on, and the field above 0.2: minus 0.1 (`0x100e5c70`);
  - zoom off, and the field below the widest: plus 0.1.

  The field then goes to the view (interface `0x12` slot 10, `0x10075ca8`). The
  building records' update (`0x1007db30` → `0x10033020`) steps theirs the same
  way (`0x10033417`).
- **It is per frame, not per second, and it stops past an end rather than on
  it** (*derived*). In 32-bit floats, 1.3 steps to 0.2 in eleven frames and back
  in eleven.
- **No sound plays** (*read*). Neither the case nor the step calls the sound
  server.

**The mouse slows while zoomed** (*read*).

- **Setting the state sends it on.** Both the zoom case and every change of
  view state (`0x100a4f90` → `0x100a4fc0`) pass on "zoomed". For view state 2
  that is the command camera's `+0x34`; for 1 and 6, the record's `+0xa3`; for
  any other state, 0.
- **Where it goes** (`0x10061a50`): the game-settings object's setting
  group 10, `0x66`, the mouse filter's multiplier
  ([14-controls.md](14-controls.md#the-ini-reaches-world3d--read)).
  - Zoomed, it asks the handler's slot 4 for the setting and sets what that
    answers, 0.5 (`World3D.dll:0x1000adf0`).
  - Not zoomed, it sets the level's `+0xe0`, the value `Iron_3D.ini`'s
    `MOUSE_SENS` × 0.01 was sent as at load (`0x100617dc`).
- With the install's `MOUSE_SENS=100`, **the mouse turns half as fast while
  zoomed** (*derived*).

**What it looks like** (*measured*, from the Mission 01 recording at 60
frames of the game to 30 of the video):

- **The zoom-in.** It comes in between 159.0 s and 159.1 s, over about five
  video frames, which fits eleven game frames at 60 a second.
- **The magnification.** A dummy about 24 pixels tall on the 720-pixel frame
  stands about 152 tall zoomed, some 6.3 times. Stepping the hero camera's
  horizontal field from 1.3 to 0.2 magnifies the middle
  tan 0.65 ÷ tan 0.1 = 7.6 times. The blurred dummy leaves the difference
  within the measurement (*derived*).

## The outer camera — *read*, and *measured*

`CMD_JAMES_OUTER_CAMERA` (736, *"Activate outer camera"*) is bound to C in
`ui_other.man` and `addition.man` (*measured*).

**The case** (`0x10072244`) acts when the stack's front mode is 0, 1 or 2 (on
foot, a boarded bot, telepresence) and there is a driven unit record
(`+0xaec`). It hands that record to the level's outer camera at `+4`
(`0x10038b30`).

**The camera's fields.**

| field | what |
|---|---|
| `+4` | its view, made at the first press (`0x100364a0`) with far 700, near 0.5 and field 1.3 |
| `+0x38` | the record it looks at |
| `+0x3c` | that record's camera component, interface 6 |
| `+0x40`, `+0x44`, `+0x48` | where it is going: an angle, a drop, a distance back |
| `+0x4c`, `+0x50`, `+0x54` | where it stands now, the same three |
| `+0x58` | the next place a press takes it to, 0–4 |
| `+0x5c` | the time of the last press, ms |
| `+0x60` | moving |

**A press** (`0x10038b30`, `0x10038920`).

- **Another record** than `+0x38` becomes the one looked at: the view is made if
  it is not, the record's camera component is taken, and the place goes to 0.
  The same record goes on to its next place.
- **While `+0x60` is set a press does nothing.**
- **The places** (the jump table at `0x10038ab4`):

  | `+0x58` | angle `+0x40` | distance back `+0x48` | on screen |
  |---:|---:|---:|---|
  | 0 | 0.4 | 2.5 | right near |
  | 1 | 0.2 | 4.5 | right far |
  | 2 | −0.2 | 4.5 | left far |
  | 3 | −0.4 | 2.5 | left near |
  | 4 | 0 | 0 | back into the eye |

  - **The drop `+0x44`** is 0.15 (`0x100e5d18`), or −0.45 (`0x100e5d1c`) when
    the unit flies (`0x10075f70`, [35-hud.md](35-hud.md#the-radar--read-and-seen)).
  - **Place 0 turns the camera on.** It sets view state 3 (`0x100a4f90`), puts the
    view on (`0x10036d40`) and hands the view to the record's camera component
    (interface slot 4). It also **carries the infrared over**: flag `0x20` of the
    game's own view is read through the view's flags getter (slot 20, `+0x50`) and
    or-ed into the outer view's through its setter (slot 13, `+0x34`) at
    `0x1003895c`–`0x10038990`, and where the game's view has it clear `0x10035c60`
    clears it on the outer view instead (`and eax, 0xffffffdf`). Bit `0x20` is the
    camera's **infrared**, which `Control.dll:0x10023a00` sets on `CIS_INFRARED_ON`,
    clears on `CIS_INFRARED_OFF` and flips on `CIS_INFRARED_INV` — N — and which the
    HUD's second lamp reads (`0x10035c20`,
    [35-hud.md](35-hud.md#the-indicators--read-and-seen)). So the outer shot keeps
    the night sight the cockpit had, and N goes on working while the camera is out,
    because the unit's camera component is now holding the outer view. It clears
    `+0x4c`–`+0x54`, so the move starts in the eye.
  - **Places 0 to 3** step `+0x58` on. Place 4 zeroes the three and sets `+0x58`
    back to 0.
  - **Every place** sets `+0x60` and stamps `+0x5c` with the timer's time now
    (`ITimer` slot 2).

**Each frame in view state 3** the level updates the outer camera
(`0x100a55f4` → `0x10038720`):

1. **A removed object turns it off.** When the record's object answers `0xfffe`,
   view state 1 comes back, the view is switched off and taken from the
   component, and `+0x38` is cleared.
2. **The unit's camera.** Its matrix comes from the component (slot 8, with 2).
   Its first column is the look, and its last column the eye
   ([Aiming and the camera](#aiming-and-the-camera--read-and-measured)).
3. **Where it stands** (`0x10038799`–`0x10038800`). With r the record's
   `+0x98` and h = atan2(look y, look x):
   - x = eye x − cos(h + angle) × r × back;
   - y = eye y − sin(h + angle) × r × back;
   - z = eye z − r × drop.

   The look, the up and the rest of the matrix are the unit camera's. So the
   camera looks where the unit looks, from behind it: to its right for a
   positive angle, a little below the eye for a walker, above it for a flyer
   (*derived*).
4. **Nothing stands between** (`0x100384d0`).
   - Let the line run from the eye to the camera. If it is longer than 0.1,
     take d as its direction.
   - The line is asked of the world (IWorld slot 7, `0x10038649`–`0x10038699`),
     from the eye plus d × the record's `+0x94` to the camera plus d × 0.5
     (`0x100e4ccc`).
   - When it meets something, the camera stands at the point met plus 0.75
     (`0x100e5d0c`) × the vector at `+8` of the world's answer (slot 6, with 2).
     That `+8` is a **pointer**, dereferenced for three floats
     (`0x100386b2`–`0x100386e2`), and it points at **the struck face's own normal**
     ([below](#what-the-outer-cameras-line-meets--read)). So a camera that would
     clip into the ground or a wall stands 0.75 m off that face along its normal.
5. **The view takes the matrix** (slot 7).
6. **While `+0x60` is set, the camera moves** (`0x10038819`–`0x10038896`).
   - The move lasts 0.5 s, or 0.3 s (`0x3e99999a`) when `+0x58` is 0, the way
     back into the eye.
   - With s the seconds since the press (`ITimer` slot 3): below 0.8 × the time
     (`0x100e5d14`), t = 1.25 × s (`0x100e5d10`), and each of the three becomes
     t × goal + (1 − t) × now.
   - At 0.8 × the time the three are set to the goal and `+0x60` is cleared.
     Back in the eye (`+0x58` = 0) the camera is off: view state 1 comes back
     and the view is handed back (`0x100388b9`–`0x100388f5`).

So a move is done 0.4 s after its press, or 0.24 s for the way back, and eases
out fast at first (*derived*). **Five presses go round**: four places, then
back into the cockpit.

### What the outer camera's line meets — *read*

**Its query is a round's, less one class** (`0x10038649`–`0x10038678`). The eight
dwords are `[0x41a, 0, 0, 0, 0, 0x208, 0, 0x24]`: the six the builder takes, then
`+0x18` = 0 and `+0x1c` = `0x24` written straight after it. A round's is
`[0x41e, 0, 0, 0, 0, 0x208, 0, 0x24]`
([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)),
so the two differ in **exactly one bit of the class mask**, `0x4`: the camera visits
classes 1, 3, 4 and 10 where a round visits 1, 2, 3, 4 and 10.

- **The excludes are a round's own**, word for word. Against the landscape `0x208`
  becomes the flags word's `0x20` and `0x80` — on **0 of the 275882 shipped faces**
  — and `0x24` the surface word's `0x02` and `0x01`, of which `0x02` is the water
  surface on exactly **3630 faces of the 33 maps** (*measured* in
  [26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)).
  Against a mesh they are the batch bits 8 and `0x200` and the triangle flags 4 and
  32. **So the outer camera slides through a lake's sheet and through the leaf
  batches a round flies past, and stops on the bed and on the trunk** — unlike the
  sight, whose query excludes nothing
  ([29-weapons.md](29-weapons.md#where-the-round-leaves-and-which-way)).
- **A class is slot 11, and the mask is `1 << class`** (*read*). The world's line
  walk asks each object for its class through slot 11 of the interface it answers
  for (`Terrain.dll:0x10025101`) and ands the query's first word with
  **`[class * 4 + 0x1009a5f0]`** (`0x1002510f`). That table is sixteen dwords, 1, 2,
  4 … `0x8000` — entry k is exactly `1 << k` — and it runs straight into the IWorld
  vtable after entry 15, so a class is 0…15 and the camera's `0x41a` really does
  drop class 2 from a round's `0x41e`.
- **Class 1 is the landscape** (*read*, named). `CLightning::Init()` panics
  *"Root object is not a landscape"* unless the root object's slot 11 answers 1
  (`Terrain.dll:0x10071c41`–`0x10071c58`), and the landscape's own slot 11
  (`0x1001f140`, at slot 11 of the vtable its constructor installs at `0x1009a468`)
  returns 1. Class 3 is a building and class 4 a unit, from the id nibble the game's
  message handler routes on
  ([29-weapons.md](29-weapons.md#how-the-ai-fires--read)).
- **Nothing in the install names class 2** — a negative, with three controls that
  each find the classes the page already knows:
  - **Every reader.** Over all 21 shipped modules, every `call [reg+0x2c]` followed
    within eight instructions by a comparison against a constant under 16 gives
    **68 sites**, naming 1 (4 sites), 3 (39), 4 (7), 5, 6, 7, 9 (2), 10 (4) and
    11 (6). **Not one names 2.** `Control.dll`'s own "has a control system" test
    asks 4, then 3, then 10 in a row (`0x100072d4`–`0x100072f6`) — the camera's three
    live classes besides the landscape.
  - **Every stub.** A byte sweep for a routine whose whole body is `return N` for
    N under 16, in the release shape and in the debug shape the landscape's own
    `GetClass` has (`push ebp` / `mov ebp, esp` / `push ecx` / `mov [ebp-4], ecx` /
    `mov eax, N` / `mov esp, ebp` / `pop ebp` / `ret`), finds **71** of them, of which
    **7 sit at slot 11 of a vtable some `mov` installs**: class 1 three times
    (`Terrain.dll:0x1001f140`, `AniMesh.dll:0x10002ab0`, `Behavior.dll:0x10031da0`),
    and 3, 5, 7 and 11 once each. **None answers 2** — four stubs do return 2, and
    none of them is at a slot 11. This is the sweep the previous round called weak;
    the debug shape is what it had been missing, and it is what found the landscape.
  - **The game's own switch.** `iron3d.dll:0x1006016b` routes a game message on
    `(id >> 24) & 0xf` through a byte map at `0x10060858` and a jump table at
    `0x10060840`: classes **1, 3, 4, 7 and 11** have cases and 2, 5, 6, 8, 9 and 10
    fall to the default at `0x10060779`. That one does not settle it by itself — it
    leaves out class 10, which the camera does visit — but it names no 2 either.

  So no shipped code compares a class against 2 and no installed slot 11 *returns* it.
  It is **stored**: an agent's slot 11 answers its `+0x6d8` (`AniMesh.dll:0x10002fd0`),
  which the load sets from the `objects.rlb` tag, `WPNS` 2 (`0x100031b2`), and no object
  of the shipped game is a `WPNS` agent
  ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).
  The camera's line is the only thing in the install that treats class 2 differently
  from a round's, and it has nothing to drop
  ([42-selection.md](42-selection.md#not-established) has the pick's own classes).

**The vector at `+8` is the face's own normal** — *read*, end to end. IWorld slot 6
is `CWorld::GetWorldFace`, which names itself in its own panic string
(`Terrain.dll:0x10024d70`, *"Invalid object ID"* under `CWorld::GetWorldFace()` at
`0x100a1398`). The trail, each function decoded from its own entry:

1. **The camera asks for 2** (`iron3d.dll:0x100386a7`). `GetWorldFace` hands that
   word on to the struck object's interface `0x18` slot 5 (`0x10024dd9`), and the
   landscape's slot 5 hands it on again to slot 4 (`Terrain.dll:0x100202be`).
2. **`GetWorldFace` returns `this+0x10`** (`0x10024fc1`), and its `+8` is written at
   `0x10024fbe` from **`+4` of the slot-5 record**.
3. **The landscape's slot 5 is `0x100202a0`, and it returns `this+0xd4`**
   (`0x100205af`) — the record is the landscape's own scratch struct, so its `+4`
   *is* the landscape's `+0xd8`, which `0x10020389` fills from **`+0x1c` of the
   slot-4 record**, under no flag at all.
4. **Slot 4 is `0x1001a470`, and it returns `this+0x18`** (`0x1001b0f5`) — again a
   struct inside the object it belongs to. So the field is that object's **`+0x34`**,
   read there exactly once, as a pointer, at `0x1001a6ec`.
5. **`+0x34` is set once, in the constructor**, to **`this+0x7b0c`**: the landscape's
   constructor (`0x100166a0`, which installs the interface's vtable `0x1009a3c4` at
   its own `+0x13c`) writes `this_outer + 0x7c48` into `this_outer + 0x170`
   (`0x10018dd0`–`0x10018ddb`), among a run of the same shape for `+0x1c8`, `+0x1cc`
   and `+0x1d0`. In the interface's own coordinates that pair is `+0x7b0c` and
   `+0x34`.

**And `+0x7b0c` is the buffer the query has just filled with the face's normal**:
under flag 2, three `int16` at the face source's `+0x14`, `+0x16` and `+0x18` are
scaled by `[0x100a5a0c]` into a float triple at `+0x7b0c`
(`0x1001a649`–`0x1001a6c5`), and `+0x34` is dereferenced eight instructions later,
dotted with the face's first vertex and negated into `+0x38` — the plane constant
*d* for that normal and that vertex (`0x1001a6e6`–`0x1001a735`). The scale is
**1 ÷ 32767** (`0x10022793`–`0x1002279f`, 1.0 over 32767.0), which is the face
record's own normal encoding, checked on all 275882 shipped faces
([03-terrain.md](03-terrain.md#the-face-record-28-bytes-14--uint16)).

So the outer camera stands at the point its line met **plus 0.75 of that face's
normal** — 0.75 m out along the surface, the one step that keeps it out of the wall
or the hillside it would otherwise sit inside. The reading published last round and
withdrawn — that the vector is the face's normal — was right, and the withdrawal was
the error: the sweep that found no writer looked for the immediate `0x7b0c` in the
interface's coordinates, while the constructor writes the pair in the most-derived
object's, as `0x7c48` into `0x170`
([09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)).

**Read for the landscape only.** The same `+8` is dereferenced whatever the line
meets, so a mesh object's `0x18` interface must fill the same field with its own
face's normal; that side of it was not traced.

**The word at `+4` is the face's flags** — *read*. `GetWorldFace` copies it from
the first word of the struck object's slot-5 record (`0x10024fad`–`0x10024fb2`).
The landscape compacts it from the slot-4 record's `+0x3c` mask
(`0x100202e4`–`0x10020371`): `0x100` → 1, `0x8000` → 2, `0x10000` → 4, `0x40000` →
8, `0x80000` → `0x10`, `0x80` → `0x20`. A mesh answers the struck triangle's own
first word (`AniMesh.dll:0x10013773`), the flags a query's class masks test. A
reader of it is the AI's line of fire, which asks the answer with `0x10` and
lets a short line pass a face whose word carries `0x20`
([29-weapons.md](29-weapons.md#the-line-every-gun-waits-on--read-and-measured));
its other readers were not looked for. That line goes through **`IWorld` slot
12** (`Terrain.dll:0x10025540`), which is slot 7's walk with a list of object
ids left out of it.

**What turns it off** (`0x10038ad0`, *read*):

- **Thirteen of the mode stack's handlers**, as their first steps (table
  `0x10104b18`, [39-boarding.md](39-boarding.md#the-game-view-keeps-a-stack-of-modes--read)):
  - out of mode 0: 0 → 1, 4, 5 and 6;
  - out of mode 1: 1 → 0 and 3;
  - out of mode 2: 2 → 3, 4, 5 and 6;
  - and 3 → 1, 3 → 2 and 4 → 0.
- **The driven unit's removal** in view state 3 (`0x10075504`).
- **Nothing else** (*read*, as a search: fourteen calls in all). So every way
  out of modes 0, 1 and 2 turns it off but the game menu's (→ 7).
- Z does nothing in view state 3. The outer view is not zoomed, and the mouse
  gets its ini multiplier back (above).

**What the view shows** (*seen*, Mission 01's recording, 218.4–223.0 s). The
hero is drawn whole and animated, with no cockpit; the HUD draws as in the
cockpit.

| video frames | seconds | view |
|---|---|---|
| 74–81 | 218.43–218.67 | the camera flies out of the hero's head to its right, about 7 frames |
| 81–87 | to 218.87 | right near: the hero on the left, cut by the frame's foot |
| ~88–130 | 218.9–220.3 | right far: the hero's centre about x 350 of 960 |
| 178–193 | 221.9–222.4 | left far, the hero right of the middle |
| 195–207 | 222.5–222.87 | left near |
| 208–211 | 222.9–223.0 | back through the hero's head into the cockpit |

- **The places fit.** The table puts the hero's centre at 480 × (1 −
  tan 0.4 ÷ tan 0.65) = 213 near and 480 × (1 − tan 0.2 ÷ tan 0.65) = 352 far.
  The recording's are about 200 and 350 (*derived*).
- **r on the hero is 1.449** (*read*, and *measured*). It is the radius of the
  hero's bounding cylinder, which its mesh stands in the box of its chassis and
  its turret joined: 1.502 × 2.478 across and 3.372 tall, so the cylinder is
  upright and r is half the diagonal of 1.502 × 2.478
  ([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).
  So the far places stand 6.52 m behind the eye and the near ones 3.62 m, 0.22 m
  below it (*derived*).
- **The recording agrees** (*seen*). Its right-far hero stands about 290 of 720
  pixels tall, 145 on a half-size frame.
  - The engine draws Mission 01's hero at that place 170 tall with r = 1.15,
    the chassis mesh's sphere.
  - It draws 135 with 1.47, the chassis mesh's box's half-diagonal, and 88 with
    2.18, the joined sphere.
  - So the recording puts r at about 1.3–1.5 m, and 1.449 is inside that. The
    engine stood off by 1.47 until the read; the two differ by a pixel or two
    of the hero's height at that place.

## Gun sockets are the mesh's `Base_*` nodes, and their kind is the label — *measured*, and *read*

Every `Base_*` node of a turret mesh, except the one it mounts by (`Base_TM` or
`Base_TL`), is a gun socket. The names say where: `LU`, `RU` and `MU` (left,
right and middle, upper); `C`, `CL`, `CR`; `LD`, `RD` (lower); `FC` and `BC` on
the big HQ and the Transformer; `Base_gun` on the Small tower.

**What a socket takes is not in its node name: it is the node's stream-10
label** ([38-designs.md](38-designs.md#sockets-carry-the-part-prefix-they-take--measured-and-read)).
On all 55 turret records the labelled nodes are exactly the `Base_*` nodes bar
the mount, so the two pick the same sockets — but only the label says the kind.
The gun page is `e_gun_` and the label's last two letters, and a label ending
in `r` opens two pages, cannons then launchers (`iron3d.dll:0x100482f2`–
`0x100483c1`: it finds the last two characters from the label's length, tests
the second for `r`, and otherwise appends the size letter and the kind letter).
The turret page (`0x10049126`) passes the chassis socket's label through
unchanged.

**The sockets are the catalogue's hanger rows** (*measured*). `objects.dlb`
declares them in its stat rows — `Cannon hanger "2"`, `Rocket hanger "2"`,
`Universal hanger`, `Builder hanger` ([19-descriptions.md](19-descriptions.md))
— and the declared total equals the socket count on **48 of the 55** turret
records, per kind on **46**:

- the **three monsters** and the **hero turret**, which are seven of those
  records (two spellings each but the hero's), have no socket at all and
  declare hangers for the **four guns built into their own controller**
  (class 2): `pcannon` effects on the monsters; `hero_cannon`, `hero_prifle`,
  `hero_redlaser` and `hero_missile` on the hero;
- the **Transformer**'s only slip is a name: its two `universal_bl` are filed
  as *Universal* rather than *Rocket*, while its 6 + 2 = 8 is right.

**The free-text line is the unreliable one.** `e_tur_b?_07` and `e_tur_b?_08`
both read `with 2 battle slot`, while the small and medium builders — which
also have two sockets — read `with 1 battle slot`. Reading the hangers instead:
the **Large transport declares one cannon hanger and has one socket**,
`central_bc`, and the **Large builder declares a cannon hanger and a builder
hanger** for its two.

**What goes in a socket** (*measured*, over the 372 turret mounts):

- **Sizes match.** A turret's size letter is its chassis' on all 372, and a
  gun's is its turret's on 848 of 865. The other 17 are fortification guns
  (`e_gun_fc_*`, `e_gun_fl_*`), all on the Small tower.
- **Gun kinds.** The gun's second letter is its kind: `c` gun, `l` launcher,
  `s` a module ([18-vocabulary.md](18-vocabulary.md), [29-weapons.md](29-weapons.md)).
- **The builder module.** A **builder turret carries its module on the socket
  labelled `universal_<size>s`**, and only three turrets have one, in both
  mountings: the small builder's is node 6 `Base_LU_01`, the medium builder's
  node 5 `Base_LU_01` and **the Large builder's node 6 `Base_LU_02`**, whose
  `Base_LU_01` is a `central_bc` cannon socket instead. All 16 `e_gun_ls_10` /
  `e_gun_ms_12` "Mobile builder modules" in the shipped assemblies sit on their
  turret's `universal_?s`, and no other turret mounts one. What the module does
  is in [32-builder.md](32-builder.md).
- **The radar and deflector parts don't use sockets.** Their attach field is not a
  node: it is the index of the turret controller's radar slot (1) and deflector slot
  (3), which the parts are re-parsed into
  ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).

## The turret decides what the unit is — *measured*, and *read*

A `.dat` assembly's class word ([07-objects.md](07-objects.md)) is the unit's
**Type**: the value a mission's `Type` property holds and `Behavior.dll` keeps
at `+0xafc`. Across all 458 assemblies the turret decides it, without
exception:

| turret | Type | behaviour profile | research role byte |
|---|---|---|---:|
| battle (tiny `01`; small and medium `01`–`02`; large `01`–`03`; small HE `06`; Transformer, Small tower, the three monsters) | `0x1008000` | `prof_war.var` | 2 |
| transport (`04` small/medium, `07` large) | `0x1002000` | `prof_trn.var` | 3 |
| builder (`03` small/medium, `08` large) | `0x1004000` | `prof_bld.var` | 4 |
| HQ (`05` small, `05`–`07` medium, `04`–`06` large) | `0x1010000` | `prof_hq.var` | 5 |
| hero | `0x1020000` | `prof_hero.var` | 6 |

- **Placed units agree.** Every unit placed in a mission carries the same Type
  as its assembly.
- **The profile follows the Type** (*read*). `Behavior.dll:0x10008a80` picks
  the behaviour profile from it, and the same switch gives buildings theirs.
- **So does the research tree** (*measured*). A research item's first tail byte
  is the same role, for every turret item in all 29 trees: 1 for a bunker or
  tower turret, 6 on the hero chassis, 7 on animals, 255 on anything else.

**A designed unit's class word comes from its turret's research item**
(*read*, and *measured*). The unit writer `iron3d.dll:0x100544b0` writes the
`0xf0f1` magic at `0x10054f5f`, and the class word after it is decided at
`0x10054505`–`0x10054551`:

- **An animal.** The test is `cmp byte ptr [ecx], 0x61` on the destination
  panel's `+0x370` (the designer's `+0xbca0`), answering `0x20000000` when the
  string begins with **lower-case `a`**. *Corrected 2026-09-20*: this line read
  that string as the chassis's name, and it is not. Measured over all **29**
  trees, the **27** chassis part ids are identical in every one and **all 27 are
  upper case** — `A_L_01`..`A_L_05` are the five animal ones — so **0 of the
  783** examined begin with lower-case `a`, and this test would never fire on a
  chassis id. **It is the designer's kind string** (*read*): the panel's Chassis
  tab keeps a string at `+0x36c`, its text at `+0x370`, and the destination's
  builder (`0x1004bf70`) copies into it the string the layout hands both panels
  (`0x1004ca24`–`0x1004ca91`; `0x1004ebca`, `0x1004ebd6`) — `"r"` from the
  factory, `r_`, `fr_` or `a_` from a clear (`0x100513c5`). So only the animal
  designer, which nothing opens, answers an animal
  ([38-designs.md](38-designs.md#not-established)); for a robot design the base
  part is a chassis and the `Type` comes from the turret.
- **Otherwise the base part.** `0x1008a500` fills a record for the design's
  base part (the Chassis row's research item, the panel's `+0x39c`) through the
  research tree's reader. It takes
  slot 12 (`+0x23`), slot 11 (`+0x24`), slot 18 (`+0x25`), slot 14 (`+0x22`,
  the role) and slot 17 (`+0x26`, the size): `MisLoad.dll:0x10002d50`,
  `0x10002d80`, `0x10002de0`, `0x10002e10`, `0x10002db0`.
- **A chassis passes the question on.** If the base part's `+0x23` is 9, the
  record is filled again for the design's second part, the turret: the Turrets
  row's research item, the panel's `+0xd240` ([37-designer.md](37-designer.md#a-rows-record--read-and-measured)).
- **The Type** (`0x1008a590`):

| `+0x23` | `+0x24` | Type |
|---:|---:|---|
| 9 | 33 | by the role: 3 `0x1002000`, 4 `0x1004000`, 5 `0x1010000`, 6 `0x1020000`, any other `0x1008000` |
| 8 | 17 | by the size: 1 `0x80010000`, 2 `0x80020000`, 3 `0x80040000` |
| 8 | 16, 18–21, 24–26, 29, 30 | `0x80000040`, `0x80000400`, `0x80000004`, `0x80000010`, `0x80000008`, `0x80000200`, `0x80001000`, `0x80000002`, `0x80100000`, `0x80200000` |
| anything else | | 0 |

**The data bears it out** (*measured*):

- **The codes.** Across the 10,672 item records of all 29 trees, `+0x23` is
  the part's catalogue kind: 8 `BLD`, 9 `SHS` and `ANM`, 10 `AMM`, 11 `DVC`,
  12 `WPN`. `+0x24` is 33 exactly on the 812 `SHS:TUR` records.
- **Robots.** The function over each robot's turret item gives its `.dat`
  class word on all 372 robots with a turret.
- **Buildings.** Over each building's base part it gives the class word on 70
  of 74. The other four are ruins, sub-kind 28, which the function leaves at 0
  while their files say `0x80002000`.
- **A control.** Every building Type it gives is one `ArealMap.dll` registers
  for a `BuildDat.lst` scheme, but for the bridge's `0x80001000`.

So **the research role byte is what makes a warbot, a transport, a builder or
an HQ unit** when the player designs one.

**The Type decides the commander's orders** (*read*). `iron3d.dll` keeps a table
at `0x10104f98`: each record is an order, a Type mask and a string. It offers an
order when `mask & Type == Type` (`0x1007ae52`):

| orders | offered to |
|---|---|
| Standby, Route, Search and capture, Seek and destroy, Guard, Refit | every robot (mask `0x103e000`) |
| Transport minerals | transports |
| Search minerals; Build Mine, Warehouse, Factory, Outpost, Res. Center, Light Tower, Heavy Tower; Upgrade the same seven | builders |

A second table at `0x10105150` lists Standby, Follow me, Search and capture,
Seek and destroy, Attack, Capture building and Refit, for every robot. Where
each table is used, and what each order does, is in
[31-packages.md](31-packages.md).

## An HQ unit in play — *read*

Beyond its profile and its orders, **an HQ unit is one whose turret carries
bit `0x8000000`**, and `iron3d.dll` asks that through `IsHQ` (`0x10076f50`) in
seven places:

- **The unit panel's button.** For a unit whose Type (`+0x2c`) is `0x1010000`, the button
  at panel `+0x588`–`+0x598` is drawn white when the bit is set and grey
  (`0xff808080`) when not (`0x10085b5e`). Clicking it checks the bit again
  (`0x100847d5`) before it enters mode 3.
- **Mode 3.** `0x10062bc0` enters a `CState` mode; mode 3 is an HQ's command
  view ([39-boarding.md](39-boarding.md#the-game-view-keeps-a-stack-of-modes--read);
  the name switch at `0x1005a5cc` once read as its name reads another
  variable). It enters it only if the object handed in passes `IsHQ`
  (`0x10062c2e`).
- **Mode 3's handlers.** Three of the state table's handlers for mode 3
  (`0x10063a20`, `0x100647e0`, `0x10064900`, table `0x10104b18`) test it again
  before they hand the unit's position and π/2 on.
- **Command 730, `CMD_ENTER_STATE`.** Its case tests it on the controlled unit
  in telepresence (`0x10071f4e`); aboard a bot it pushes mode 3 and lets the
  push's own test refuse.

So the bit is what lets a unit open **a command view that rides with it**:
Enter aboard, or *Strategic control* on its page. An earlier reading here took
that for a guard-target selection. What mode 3 does is
[40-command-mode.md](40-command-mode.md#an-hqs-command-mode-mode-3--read-and-seen)'s.

## Every turret

Build cost is energy / ore, from `objects.dlb`; "free" means all four costs are
zero. "Assembled on" names the chassis in the shipped `.dat` files, the `t` and
`b` mountings together.

| turret | code | role | gun sockets | body HP | build cost | assembled on |
|---|---|---|---|---:|---|---|
| Tiny Battle `tt/tb_01` | 2T1 | battle | 2 | 120 | 2.5 / 5 | `R_T_01`, `R_T_02` |
| Small Battle `lt/lb_01` | 2s1 | battle | 2 | 270 | 6 / 15 | `R_L_01`–`05` |
| Small Battle `lt/lb_02` | 3s2 | battle | 3 | 270 | 6 / 18 | `R_L_01`–`05` |
| Small Builder `lt/lb_03` | Bs1 | builder | 1 + module | 270 | 3 / 5 | `R_L_03`–`05` |
| Small Transport `lt/lb_04` | Ts1 | transport | 1 | 270 | 8 / 6 | `R_L_03`, `R_L_04` |
| Small HQ `lt/lb_05` | HQs1 | HQ | 3 | 270 | 4 / 7 | never assembled |
| Small HE `lt/lb_06` | Se1 | battle | 1 | 80 | 45 / 85 (research 35 / 60) | never assembled |
| Monstr C4M1 `lt/lb_07` | M1 | battle | 0, 4 built-in | 66,000 | free | `R_L_07` |
| Medium Battle `mt/mb_01` | 3m1 | battle | 3 | 720 | 9 / 22 | `R_M_01`–`04` |
| Medium Battle `mt/mb_02` | 4m1 | battle | 4 | 720 | 10 / 25 (research 10 / 35) | `R_M_01`–`04` |
| Medium Builder `mt/mb_03` | Bm1 | builder | 1 + module | 720 | 8 / 25 | `R_M_01`, `02`, `04` |
| Medium Transport `mt/mb_04` | Tm1 | transport | 1 | 720 | 15 / 30 | `R_M_03` |
| Medium HQ `mt/mb_05`–`07` | HQm1–3 | HQ | 3 / 4 / 5 | 720 | 7 / 14, 10 / 17, 12 / 20 | never assembled |
| Large Battle `bt/bb_01`–`03` | 4L1, 5L1, 6L1 | battle | 4 / 5 / 6 | 3,000 | 12 / 35, 15 / 40, 17 / 45 | `R_B_01`–`04` |
| Large HQ `bt/bb_04`–`06` | HQL1–3 | HQ | 4 / 5 / 6 | 3,000 | 20 / 40, 25 / 45, 30 / 50 | `R_B_01`, `03`, `04` |
| Large Transport `bt/bb_07` | TL1 | transport | 1 | 3,000 | 18 / 35 | `R_B_01`, once, its socket empty |
| Large Builder `bt/bb_08` | BL1 | builder | 1 + module | 1,500 | 20 / 45 | never assembled |
| Transformer `bt/bb_09` | TR1 | battle | 8 | 15,000 | free | `R_B_05` |
| Small tower `bt/bb_10` | TT1 | battle | 1, fortification guns | 3,500 | free | `R_B_06` |
| Monstr C4M2 `bt/bb_11` | M2 | battle | 0, 4 built-in | 10,000 | free | `R_B_07` |
| Monstr C5M1 `bt/bb_12` | M3 | battle | 0, 4 built-in | 80,000 | free | `R_B_08` |
| HERO TURRET MK2 `ht_02` | HERO 2 | hero | 0, 4 built-in | — | free | `R_H_02` |

The bunker and tower turrets (`e_bnt_*`, `e_tow_*`) are buildings' parts
(catalogue group 1), not robots'. Their controllers are just a turret and a
camera, and they carry fortification guns and a bunker or tower radar
([25-sensors.md](25-sensors.md)).

## The turrets the player never builds — *measured*, and *read*

**Six turrets cost nothing** to research or build: the Transformer, the Small
tower, the three monsters and the hero's. Their chassis (`R_B_05`–`08`,
`R_L_07`, `R_H_02`) are free too. They are the special ones:

- **Missions give them only to the enemy.**
  - The Transformer is placed for enemy clans 3 times and a neutral one once.
  - The Small tower is placed for enemies 28 times.
  - Each monster is placed once, for an enemy.
  - The hero turret is placed 37 times, always for a player.
  - For comparison, the paid battle turrets are placed for player clans 28
    times.
- **None of the six is in `UNITS/UNITS/AI`**, the folder of 77 assemblies
  whose name suggests the computer players' designs (*guess*).
- **They don't use sockets.** The monsters and the hero carry built-in guns and
  have no socket. The Small tower is the only robot turret that takes
  fortification guns.

Every turret, these six included, is in the part list of all 29 research trees,
so a tree's part list doesn't gate them. **A tree's state for them does.**

- **The state is bits** (*read*). Each item's category byte is the tree's
  starting state ([16-research.md](16-research.md)). `MisLoad.dll`'s reader hands it out as
  bits (slot 3, `0x10002aa0`): 2 the item has been researched, 1 it can be,
  4 it is in this tree.
- **Researching sets them.** Slot 7 (`0x10002c10`) sets 1 and 2 on an item
  that has 4. It then sets 1 on every present item whose prerequisites all
  have 4 and 2. The shipped states are only 0, 2, 4, 5 and 7 (*measured*).

**Which trees a player reads is the missions' to say, not the file names'**
(*measured*). Reading the behaviour-tree string of every clan in all 29
`data.tma`, **a type-1 clan loads 17 distinct `.trf`**: the eleven `*p.trf` and
`tut*_pl.trf` plus `data.trf` (9 clans), `multi.trf` (6), `full2.trf` (4),
`multi3.trf` (3), `multi4.trf` (2) and `scream.trf` (2). So **`data.trf` alone
is the player's tree in nine missions**, `full.trf` is loaded by no clan at all
(nor are `42.trf` and `multi2.trf`), and `auto.trf` only by the autodemo's two
*enemy* clans. An earlier reading here counted 11 and missed six trees; the
conclusion below is unchanged, but a check that reasons over the file names
misses `data`, `multi` and `scream`.

- **What the trees say** (*measured*, over the 17 a player reads):
  - The Transformer, Small tower and three monster turrets are never present:
    **0 of 17** each. The Transformer and Small tower are in `full` alone, and
    the monsters in `auto` and the seven `*e.trf`.
  - The hero turret passes both bits in **6 of 17** — `c2m4p`, `c3m2p`,
    `data`, `multi`, `multi4` and `scream`. It is present in 9 of the 29
    trees, and in every one its chassis `r_h_02` reads 2, researched but not in
    the tree.
  - Their chassis `r_b_05` (Transformer) and `r_b_06` (Small tower) are 0 of
    17 as well; `r_l_07`, `r_b_07` and `r_b_08`, the monsters' chassis, are
    listed.

**What the design screen tests is bit 2 and bit 4, and not bit 1** (*read*).
`iron3d.dll:0x1008a780` collects a page; its gate runs at `0x1008a875`–
`0x1008a8a4`:

1. `0x1008a875` — the part id, fetched through `IResearch` slot 21, is matched
   against the page's prefix by `0x10090900`, a case-insensitive compare with
   `?` wildcards. No match, next part.
2. `0x1008a879` — a byte argument is tested, and **clear, the part is taken
   with no further test**. All five call sites fill it with the inverse of
   `0x1008ac50`, which is `atoi` over `Iron_3D.ini`'s `[CS]
   FULL_RESEARCH_TREE` ([22-settings.md](22-settings.md)); the shipped file
   does not set the key.
3. `0x1008a884` — otherwise it calls `IResearch` slot 3 (`MisLoad.dll:0x10002aa0`),
   which unpacks the category byte into a record: `+0x00` bit 2, `+0x04` bit 1,
   `+0x08` bit 4, then the four cost dwords and the part-id pointer.
4. `0x1008a896` and `0x1008a89e` — it keeps the part only when `+0x00` and
   `+0x08` are non-zero.

So the catalogue asks **researched and in the tree**, and nothing reads the
`AVAILABLE` bit slot 3 also writes. That retires the *guess* this section
carried. **Zero cost is not the gate either**: the collector reads the four
cost dwords and compares none of them, and `BuildDat.lst`, the only other build
path, is 48 lines of fortification `.dat` and names no robot. The zero cost
follows from these parts being placed rather than built.

**Five of the six are stopped by that gate alone. The hero turret is walled off
one level further out.** It passes both bits in 6 of the 17, so the gate lets
it through; what stops it is that its page never opens. A turret page's prefix
is the chassis socket's label; `r_h_02` is the only chassis labelled
`e_tur_ht` (`r_h_01` and `r_h_03` have no turret socket at all); and `r_h_02`
can never be listed for two independent reasons — its item is category 2 in all
29 trees, **and** `r_h` is no chassis-page prefix at any grade. The chassis
page switches on the factory's grade (`0x10048b21`) and its four cases build
`r_t`; `r_t, r_l`; `r_t, r_l, r_m`; `r_t, r_l, r_m, r_b`. The second reason is
the harder one: `FULL_RESEARCH_TREE` skips the state test entirely, so with it
set every monster turret would appear — **the hero chassis still would not**.

Driving `openparkan.designs` over all 17 trees and all four grades — every
chassis a page offers, then every turret each chassis's socket offers — gives
**39 reachable turrets and none of the six** (*measured*). The chassis ever
listed are `r_t_01`–`02`, `r_l_01`–`07`, `r_m_01`–`04`, `r_b_01`–`04`,
`r_b_07`–`08`; never `r_b_05`, `r_b_06` or any `r_h_*`.

## Not established

- ~~Which code sets a newly designed unit's class word, and whether it reads
  the turret's research role byte~~ — **read**: `iron3d.dll:0x1008a590` over
  the turret item's kind, sub-kind and role
  ([The turret decides what the unit is](#the-turret-decides-what-the-unit-is--measured-and-read)).
- ~~Which way a mouse count tilts an upright turret on screen~~ — **derived**:
  mouse down lowers the sight and mouse right turns right, on the hero and on a
  machine ([Aiming and the camera](#aiming-and-the-camera--read-and-measured)).
  That Shift's free look runs vertically opposite is *derived* too, and not
  checked in the game.
- ~~What `IControl` does with the HQ bit~~ — **read**: query 13, value 117,
  `iron3d.dll`'s `IsHQ`. ~~What an HQ's guard target does~~ — there is none:
  the bit opens the HQ's command view, mode 3
  ([40-command-mode.md](40-command-mode.md#an-hqs-command-mode-mode-3--read-and-seen)).
- ~~The Large transport's second slot, and which Large builder socket takes the
  module~~ — **measured**: there is no second slot, and the module is on
  `Base_LU_02`. No module names the `Base_*` nodes because a socket's kind was
  never in its node name: it is the node's stream-10 label
  ([Gun sockets](#gun-sockets-are-the-meshs-base_-nodes-and-their-kind-is-the-label--measured-and-read)).
  What fills the design's slot records, which is where the unit writer takes
  each part's node from, is [37-designer.md](37-designer.md)'s.
- ~~The camera shake's constants and what triggers it~~ — **read**: a jolt in
  the machine's velocity, 2.5 s blend, cos(1.5π t) ÷ (t + 1)³ ring-down
  ([The camera shake](#aiming-and-the-camera--read-and-measured)).
  **Camera values 3–5 (1, 150, 1)** have no reader found. The four class-24
  components on the hero turret are its weapon arms
  ([29-weapons.md](29-weapons.md#the-button-reaches-the-selected-guns)).
- ~~Whether the engine plays a channel's frames linearly in its value~~ —
  **read** and **measured**: slerp between even keys. ~~How the HUD draws the
  aim point~~: the reticle widget draws it from page9's art about the screen's
  middle ([35-hud.md](35-hud.md#the-reticle--read)); no crosshair object
  appears in `ui/hq.cfg` or `ui/cursor.cfg` (whose `TARGET` is a hardware
  cursor, `ui/target_5.ani`).
- ~~What prevents the player from building the six free turrets~~ — **read**,
  and **measured**: two gates. Five are absent from every tree a player reads,
  which the catalogue's `RESEARCHED && IN_TREE` test stops; the hero turret
  passes that test and is stopped instead by its chassis, which no grade's page
  prefix reaches
  ([The turrets the player never builds](#the-turrets-the-player-never-builds--measured-and-read)).
- How often the input update runs. ~~The 0.5 mouse sensitivity
  `iron3d.dll:0x10061a50` sets in some screen states~~ — **read**: while the view
  is zoomed ([The zoom](#the-zoom--read-and-measured)).
- **How often the game frame runs**, which paces the zoom's 0.1 steps and the
  outer camera's ease: both are per frame. The recording's zoom-in fits 60 a
  second.
- ~~What the vector at `+8` of `CWorld::GetWorldFace`'s answer is, 0.75 of which
  the outer camera adds to the point its line meets~~ — **read**: it is a pointer
  to the **face's own normal**, the landscape's constructor setting the field once
  (`Terrain.dll:0x10018dd0`, `this+0x7c48` into `this+0x170`, which is `+0x7b0c`
  into `+0x34` in the interface's coordinates) to the very buffer the query unpacks
  the face's three `int16` into. So the camera stands 0.75 m off the face along its
  normal ([What the outer camera's line meets](#what-the-outer-cameras-line-meets--read)).
  Read for the landscape; the same field on a mesh object was not traced.
- ~~**Which objects answer world class 2**, the one class the camera drops from a
  round's mask.~~ — **read**: an agent answers its `+0x6d8` at slot 11
  (`AniMesh.dll:0x10002fd0`), a field its load **stores** from the `objects.rlb` tag —
  `WPNS` 2 (`0x100031b2`) — which is why neither a comparison sweep nor a stub sweep
  could see it. No object of the shipped game is a `WPNS` agent: the five records
  name `weapon.rlb` members that are not there and are named nowhere else, and 0 of
  the 864 placed objects is one
  ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).
- ~~What the outer view's flag `0x20` copied from the main view is~~ — **read**:
  the camera's **infrared**, carried over so the outer shot keeps the night sight
  the cockpit had ([The outer camera](#the-outer-camera--read-and-measured),
  [35-hud.md](35-hud.md#the-indicators--read-and-seen)).
- ~~**Whether the AI's aiming reaches the turret lock's lead**~~ — **read**: it does not.
  A trace stores its point in `+0x9c` past the setter, and no AI caller of slot 14 exists;
  what moves the lead at a take is the take itself, the manual controller's (0.5, 0.5, 0)
  through that setter, whose change on a tracing turret is 0.5 less the point's world x
  ([The hull follows the turret](#the-hull-follows-the-turret--read-and-measured)).
  ~~**What spin a unit let go keeps until the Wizard writes one**~~ — **read**: the last
  step's, for one takt; the message writes none, and the Wizard follows from its next takt and holds
  at 0 ([What a unit let go keeps](#the-hull-follows-the-turret--read-and-measured)).
- ~~**Which box r, the unit record's `+0x98`, is the half-diagonal of**~~ —
  **read**, and **measured**: the end face of the box the unit's mesh joins
  from all its parts' header boxes, the face across the box's longest side
  (`AniMesh.dll:0x10009941`–`0x10009e47`). 1.449 on Mission 01's hero, where the
  box is the chassis's and the turret's, 3.372 tall
  ([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).
