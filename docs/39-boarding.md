# Boarding and leaving a warbot

How the hero gets into one of the player's own large bots, drives it, and gets
out again — what *The Constructor* (`CAMPAIGN.00/Mission.02`) does with the
LFW-2 Warrior it builds. Capturing a neutral bot, which can end in the same
boarding, is [27-ownership.md](27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured)'s.

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured* is
re-derived by `openparkan verify` (`check_boarding`), *read* comes from the
disassembly at the address given (all `iron3d.dll` unless named), *derived*
follows from those, *seen* is the recording
`training mission 2  The constructor [VUOXXTEuxeQ].mkv`, and *guess* fits the
evidence without being established.

## The game view keeps a stack of modes — *read*

The game object's `+0x20` is the interface's `CState`: a deque of 16-byte
records, its front the mode the player is in.

| offset | field |
|---|---|
| `+0x0` | the mode |
| `+0x4` | a unit record: set for modes 1–3 |
| `+0x8` | a building: set for modes 4–6 |
| `+0xc` | a byte the takt (`0x10062950`) sets when that building's owner word reads `0xfffe`, and a lost unit's removal when the record names it ([below](#what-the-frame-rolls-back--read)) |

- **Entering a mode** (`0x10062bc0`, mode, building, unit) looks up the handler
  for *front mode × 8 + new mode* in the table at `0x10104b18` and calls it.
  The handler may refuse by setting the `CState`'s byte `+0x30`; otherwise the
  record is pushed. Mode 3 is refused for a unit that fails `IsHQ`
  (`0x10062c2e`).
- **Rolling back** (`0x10062ff0`) does nothing with one record on the stack.
  Otherwise it calls the handler for *front × 8 + the record below*, pops the
  front unless the handler refused, and repeats while the new front's `+0xc`
  is set.
- **The modes, as far as read:**

  | mode | what | pushed by |
  |---:|---|---|
  | 0 | on foot, the hero | the bottom record |
  | 1 | driving a bot | Enter (below) |
  | 2 | telepresence: a unit driven from a command view | a unit page's buttons ([40-command-mode.md](40-command-mode.md#telepresence-mode-2--read)) |
  | 3 | an HQ's command view ([40-command-mode.md](40-command-mode.md#an-hqs-command-mode-mode-3--read-and-seen)) | Enter from a bot that passes `IsHQ` (`0x10072104`), Enter in telepresence aboard one, or a unit page's D button |
  | 4 | a bunker's command view ([40-command-mode.md](40-command-mode.md)) | the bunker's pod, or its page in mode 3 |
  | 5, 6 | a building's screen | the building's pod ([27-ownership.md](27-ownership.md#capture--read)) |
  | 7 | the game menu ([below](#the-game-menu--read)) | `CMD_GAME_MENU` (748, F3, `0x10072359`): it pushes 7, or rolls back when the menu is up (`0x100723a5`); Esc on foot; the commander column's button |
- **These are not the names at `0x1005a5cc`.** That switch (`FREE_MODE`,
  `SELECT_ATTACK_TARGET_MODE`, … `SELECT_PLACE_MODE_FM`) reads the global
  `0x1010c388`, which the commander's order menu writes (`0x10079998`,
  `0x1007a1a2`, `0x1007a3ce`) and selecting a unit clears (`0x1007d187`). It is
  a separate cursor mode; the stack's mode 1 is a driven bot, and 7 is outside
  its range.
- **The level's view state word** (`+0x710`, set through `0x100a4f90`) is
  separate again. Boarding and leaving both set it to 1, the cockpit. State 3
  is the outer camera, which both turn off first (`0x10038ad0`); 5 is a
  briefing ([21-briefing.md](21-briefing.md)).

## Boarding — *read*

**The key** is Enter: `CMD_ENTER_STATE`, 730, *"Enter warbot/HQ"*, bound to
`SCAN_W_ENTER` in `addition.man` and `ui_other.man` (*measured*). Its case
(`0x10071f08`) boards when every test passes, in this order:

1. the view state word is not 4;
2. the stack's front is not mode 1 (from a bot, Enter asks for mode 3 instead,
   which only an HQ passes), and not mode 2 on an HQ;
3. the player's hero record (`0x10072be0` with Type mask `0x1020000`) exists, the
   view state word is 1 or 3, and the hero's `+0xa2` is set: the player is
   driving the hero;
4. the hero's current target (target list `+0x38`, `+4`) is a unit whose Type
   has no bit outside `0x103e000`;
5. it is **less than 20 m from the hero across the ground** (`0x10071fe7`,
   the float at `0x100e4bc4`). Height is not compared;
6. its record's `+0x30` is **4** and `0x10076d30` does not refuse it
   (`0x10071ff8`). `+0x30` is the size class, object property `0x201`: T 1,
   S 2, M 3, **L 4** ([35-hud.md](35-hud.md#name-and-status--read-and-seen)),
   the chassis's `b` letter. The test refuses a missing record, a removed
   object, a unit with no class-1 turret and one whose turret has no life left
   ([27-ownership.md](27-ownership.md)) — the life of the turret's **body, its
   node 1** ([below](#the-turrets-life-is-its-bodys-node-1--read-and-measured));
7. a neutral target is captured first (27-ownership). Otherwise the target's
   clan (`+0x24`) must be the player's (`+0xad0`, `0x100720d3`).

Then `0x10062bc0(1, 0, bot)` (`0x100720e8`). So **only a large bot can be
boarded, it need not land or stop, and nothing in the order or behaviour is
asked** (*derived*). *Measured:* 86 of the turreted robot assemblies in
`UNITS/UNITS` stand on a size-4 chassis; 10 of them fly.

### The turret's life is its body's, node 1 — *read*, and *measured*

`0x10076d30` asks the record's `+0x60`, the control system's interface `0x202`
(bound at `0x1007e4e6`; `+0x64` is `IDeviceManager`, `0x204`, bound at
`0x1007e510`), in two calls:

1. **Slot 9 with index 0 and class 1** (`0x1002ea80`, handed to
   `IDeviceManager` slot 17) gives the first class-1 device, the turret, or −1.
2. **Slot 3 with that device and property `0x52`** (`Control.dll:0x1002e580`,
   case `0x1002e68c`) is `IDeviceManager` slot 6 (`0x1002bb40`) with value
   `0x400`, whose case (`0x1002bc3c`) asks the device's life system (`+0x44`)
   slot 3 with id 1 for the node the device keeps at `+4`. `ILifeSystem` slot 3
   (`0x1000dc40`) answers id 1 with that node record's `+0x14`: **life over
   maximum** ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)).
   At 0 or below (the 0.0 at `0x100e50a8`) the test refuses.

**Which node that is** (*read*). The device's `+4` is its `.ctl` record's `+4`,
which the shared parser copies when the factory builds a device (`0x10021d72`,
flag 1 from `0x1002d79f`). The loader then rebases it for every part but the
chassis (`Control.dll:0x1000906a`–`0x10009095`): **node 0 becomes the node the
part hangs on**, the load message's `+0xc4`, and node *k* becomes the part's
first node less one plus *k*, the first node being what the mesh's slot 14
answers for the part (`0x10008b57`). The control points are rebased the same
way (`0x10008be8`), and the `.ndp` rows match by a fitted part skipping its
first (`0x10008c6a`,
[28-chassis.md](28-chassis.md#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured)).

**What the files give** (*measured*): the install carries 64 class-1
components.

- **All 58 in `turrets.rlb` name node 1**; the chassis `r_l_06`'s own names its
  node 1, `Turr`; the five animals' (`a_a_l1`…`a_a_l5`) name node 0, their root,
  since an animal is one part.
- **All 60 turret parts** (`e_tur_*`, `e_tow_*`, `e_bnt_*`) have a node 0 of 1
  hit point, `Base_TL` or `Base_TM` — the socket, whose place in the unit the
  host's node takes — and a node 1 that carries the turret: `BTmn` with 3,000
  on the L-2f's `e_tur_bb_01`, `LTmn` with 270 on most small turrets, `TMmn`
  with 720 on the medium ones, up to 80,000 on `e_tur_bb_12`. The one exception
  is the hero's `e_tur_ht_02`, whose node 1 is the 1-point pivot `Turn`.

So **a bot can be boarded, and taken over from command mode, until its turret's
body is shot to nothing**, whatever its socket or its other turret nodes.

**What the mode 0 → 1 handler does** (`0x100637c0`), in order:

1. turns the outer camera off (`0x10038ad0`);
2. **detaches the hero's object from its parent**: `IGameObject` slot 3 gives
   the parent (`AniMesh.dll:0x10017570`), whose slot 5 is
   `CGameObject::DetachChild` (`AniMesh.dll:0x10001f80` → `0x10017680`)
   (`0x100637ed`–`0x100637fa`);
3. in a network game (the game's `+0xe4`), sends game message `0x3f1` with the
   hero's id;
4. switches the hero's camera view off: its first class-4 component's view,
   flag bit 0 cleared (`0x10075160`);
5. hands the hero back (`0x10074ff0` with 0), selects the bot alone
   (`0x1007d0a0`), hands the hero back again, then **takes the bot**
   (`0x10074ff0` with 1) and switches its camera view on (`0x10075180`);
6. makes the bot the driven unit (`+0xaec`, `0x100a5660`) and clears `+0xaf0`;
7. sets the view state word to 1, and the `CState`'s `+0x28` to the bot;
8. in game mode 4 (a mission of campaign 0, the training campaign — *read*,
   [21-briefing.md](21-briefing.md#the-launch-mode-and-what-mode-4-is--read-and-measured)),
   if the bot flies
   (`0x10075f70`, `ChassisType` 1), plays message 100 (`0x100638a9`);
9. ends in `World3D.dll`'s `stdClearKeyboard` (`0x100638b2`), which removes
   every pending key and mouse message (`0x100`–`0x108`, `0x200`–`0x209`) and
   clears the key state (`World3D.dll:0x10011830`).

**Selecting the bot** (`0x1007d0a0`) plays `VOICE_SELECTED` unless the bot was
already selected (record `+0x80`) or the game is in parameter mode 3. The voice
takes the speaker's suffix (`0x10061b45`): `_S` for size 1–2, `_B` for size 4–5
or a building, none for 3 — so `VOICE_SELECTED_B`, `vr_sel_b.wav`, for a large
bot (*measured* binding in `ui/game_resources.cfg`).

**Taking the bot** follows its auto-driver level (`+0x9c`,
[31-packages.md](31-packages.md#the-escape--read)). A unit record bound to its
object starts at **0** in single play (`0x10074dcf`: 2 only in parameter mode
3), so the player gets its movement, turret and guns, the wizard goes to the
player's mode, and `+0xa2` is set. **The level is the record's, not the
boarding's**: the handler writes none, so a bot a unit page's drive button or
the Y key left at 1 or 2, and that was let go since, is boarded at that level
([40-command-mode.md](40-command-mode.md#where-the-level-is-kept--read)).

**What becomes of the hero**:
- detached from the world's object tree, it is not met by what walks the tree:
  the hit test's segment query and the ground search, and the draw (*derived*);
  and **no radar's** (*read*). A radar's sphere is the world's slot 3
  (`Terrain.dll:0x10025f40`), which takes the queue's root (slot 12,
  `0x10025f55`) and walks down from it (`0x10025d10`), asking each object for its
  children (slot 15, `0x10025ef4`) and recursing (`0x10025f2d`). So whichever clan
  looks, the bot is a contact and the hero in it is not, at the bot or where it
  boarded: not on another clan's radar module's lists, which the AI's target
  pickers walk ([25-sensors.md](25-sensors.md#what-the-ai-does-with-it--read)), and
  not on a target list of the player's own
  ([below](#what-else-reads-the-boarded-heros-place--read-in-part));
- **it is still ticked** (*read*). The game takt does not walk the tree.
  `World3D.dll`'s queue takt (slot 4, `0x10006bf0`), run once a calculation
  (`stdCalculateGame`, `0x10013a69`), sends message 6 with 1 to every object
  in the queue's registry (`0x10006c49`–`0x10006c85`) — the table
  `GetIGObject` looks an id up in (slot 11, `0x10007860`: from `0x101554a8`,
  `0xc7f8c` bytes a player) — whether it hangs in the tree or not. The agent
  hands it to its behaviour (`+0x17c`) first, then to its wizard, its
  collision object and its control system (`+0x178`, `+0x170`, `+0x158`;
  `AniMesh.dll:0x100013e0`–`0x1000141f`). So the hero's behaviour keeps its
  object takt, and its route report with it
  ([34-progression.md](34-progression.md#who-stands-in-a-route--read));
- **its object rides with the bot** (*read*). Every frame the game runs (the
  pause byte `+0xe8` and the state word at 3 skip it, `0x1005ea7f`,
  `0x1005ea8d`), after the calculation (`0x1005ea69`) and the unit records'
  update (`0x1005eaae`), the game frame (`0x1005e680`) reads the `CState`'s
  `+0x28`, the bot boarded: set
  by this handler (`0x10063880`), cleared by leaving (`0x100639cb`) and after
  the stack is rolled back to mode 0 at `0x100628d9`, and zeroed by the
  constructor (`0x100622a3`).
  A bot the component test passes (`0x10076d30`, `0x1005eabf`) has its kind-2
  world matrix read (`IGameObject` slot 8), its element 7, the y, lowered by
  the bot record's `+0x94` — its node sphere's radius, 11.65 on the L-2f — and
  the result given to the hero's object as its world matrix (slot 7 with kind
  2, `0x1005ead6`–`0x1005eb39`). A parentless object hands back from slot 8
  what slot 7 last wrote (`AniMesh.dll:0x10002470`). A bot the test refuses
  rolls the stack back instead ([below](#when-the-driven-bot-is-lost--read));
- **so its route follows the bot** (*read*, and *seen*). The report reads
  elements 3, 7 and 11 of that matrix (`Behavior.dll:0x10014f90`), in a takt
  that reaches the behaviour before the hero's own control system, and the frame
  writes the matrix again after every calculation: every report reads the
  frame's place, **the bot's x, its y less its node sphere's radius, and its
  z**. As for any unit, the report goes out once that place has moved 5 by
  |dx| + |dy|, or crossed into another navigation areal, on a takt 2 to 5 s
  apart. That is the recording's: on Mission 02 route 4's message plays while
  the hero flies the warbot over the lake, 500 m from where it boarded
  ([34-progression.md](34-progression.md#seen-in-a-recording)), and route
  messages asked again show "already in history" in flight, 268–286 s. The
  11.65 m does not show in the recording, which does not give the bot's place
  at 312 s. On openparkan's engine, which now reports the hero from that
  place, route 4's south edge takes the hero only once the bot is 11.65 m
  past it, and its north-east edge while the bot is still 11.65 m short;
- **it leaves the collision manager** (*read*). `CGameObject::DetachChild`
  (`AniMesh.dll:0x10017680`, and the copy the landscape's `IGameObject` slot 5
  runs, `Terrain.dll:0x1008a8a0`; both name themselves in a panic string) tells
  the parent 3 and the child 7 (`0x100176f3`, `0x1001770e`; `0x1008a913`,
  `0x1008a92e`). The agent passes the 7 on as
  message 21 to its mesh, its control system and its collision object
  (`IGameObject` slot 20, `0x10001ba0`), and sub-code 7 takes the collision
  object out of its manager and puts it in none (`Control.dll:0x1001f579` →
  `0x1001fea0`). Putting the hero out sends 6, which also joins the first
  ancestor that answers `0x203` (`0x1001f585`–`0x1001f58e`): the world's
  manager, or a building's
  ([24-motion.md](24-motion.md#walking-into-a-building--read-and-measured)).
  So nothing collides with a boarded hero.
- **the areal map is not told** (*read*). The system areal map's attach and
  detach hook (slot 3, `ArealMap.dll:0x1001f660`) returns at once for anything
  whose kind is not 10, a tree or a stone (`0x1001f68e`). What it lists of a
  unit are the tactical areals, the routes, which only the unit's behaviour
  report changes
  ([34-progression.md](34-progression.md#who-stands-in-a-route--read)), from
  the place above.

### What else reads the boarded hero's place — *read*, in part

The hero's object has two writers while it is aboard, and both write it on every frame the game
runs:
- **the game frame**, after every calculation, with the bot's place less its node sphere's radius
  in y (above);
- **the hero's own control system, inside the calculation, which sets the object down on the
  ground under that place** (*read* 2026-12-15).

**The control writes whether the body moves or not.** Its machine tick (`Control.dll:0x1000bcf0`)
is slot 22 of the control class every kind but a round's is made as (`0x1003d298`, installed at
`0x100314b8`; the factory `0x10032280` makes the other class for kind 9 alone), and the agent's
message 6 runs it through the control's message 1 (`AniMesh.dll:0x1000141f`–`0x10001431`,
`Control.dll:0x10007884`). It waits for nothing but 1 ms since its last (`0x1000bd09`–`0x1000bd14`)
and its started byte `+0xe0`, which the constructor sets (`0x10006ce4`); `IControl` slot 8's mode 4
clears it (`0x10004772`), and its one caller in `iron3d.dll` is the designer's model view
(`0x1009e849`–`0x1009e84c`), so nothing on the way into a bot stops it. Then:

1. **An object with no parent is set down** (`0x1000c27a`–`0x1000c28f`, for every kind but a
   building). The parentless placement `0x10018800` asks the ground search for the walkable face
   under each contact point of the current state (`0x100195a0`: the walk-face query with the ground
   contact's words 0, 2, 0, 0, `0x208`, 0, 8), moves the body along world up, (0, 0, 1)
   (`0x100461f0`–`0x100461f8`, as `0x10019db0`–`0x10019dc4` write them), by the mean height of the
   contacts over those faces, turns it upright about the contacts' centroid where it leans past
   0.01 rad (`0x100192f4`), writes the body's three matrices and hands the object the result
   (`IGameObject` slot 7 with kind 2, `0x100194e7`). **`PlaceObjectOnWorldFace` waits for a
   parent** (`0x100194f0`–`0x100194f8`), so the object is not hung on the ground it is set on and
   stays out of the tree.
2. **The frame-time pose writes it again**, for kind 4 (`0x1000c728`–`0x1000c737` → `0x100059a0`):
   the hull matrix `+0x2e4` made afresh from the body's matrices step 1 has just set, at the
   step's phase (`0x10015a50`), through slot 7 at `0x10005a85`.
3. The ground contact does not run: it asks for a parent first (`0x1000cb80`, `0x1000cb89`–`0x1000cb8e`).

**So within a calculation the hero's object stands at the frame's place until its own control has
ticked, and on the ground under it after**, until the frame writes the bot's place again: z the
ground's, as high over it as the hero's contacts stand, and the same x and y on an upright hull, as
every flyer's is, its states aiming at up (`0xC0`,
[24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)). A bot whose hull
follows the slope (`0x30`: the wheeled and tracked chassis and most of the large walker's states)
hands the hero a leaning matrix, and the righting turn about the contacts' centroid then moves x and
y by up to the centroid's arm times the sine of the lean (*derived*). Which of the two another object meets inside the
calculation is the queue's order: the takt walks each player's table by index
(`World3D.dll:0x10006c49`–`0x10006c85`). What a reader finds turns on **when** it reads, in the
frame's order: the calculation (`0x1005ea69`), the unit records' walk (`0x1005eaae`), the frame's
write (`0x1005eab3`–`0x1005eb39`), the draw (`0x1005ed4e`), and the clans' scripts (`0x1005ed85`).

| reader | how it reaches the hero | what it finds | openparkan |
|---|---|---|---|
| every radar: an AI behaviour's radar module, a unit record's target list, the clan's list at `+0x54` | the world's tree, from its root (above) | **nothing** | the hero is no contact while aboard (`Play::radar_world`), nor a target the AI may pick |
| the hit test, the ground search, the collision manager, the draw | the tree, and the manager it left | nothing | it takes no hit, is not drawn and blocks nothing |
| the route lists function 32 reads | its own behaviour's report, in its takt before its control system's (`AniMesh.dll:0x100013e0`, `+0x17c` first) | the frame's place | `Play::hero_place` |
| the clans' scripts, their `Mission` handler and takts ([34-progression.md](34-progression.md#when-the-mission-handler-runs--read)) | the route lists and the clan areal maps, after the frame's write | the frame's place by the report; the areal maps' entries below | `Play::hero_place` |
| a clan areal map's entries, which the AI's strength functions measure from | the refresh looks each id the system map lists up through the queue (`ArealMap.dll:0x100018dc`–`0x1000190d`), inside the calculation, on another unit's report, and the entry copies the object's x, y and z (elements 3, 7 and 11, `0x10006f39`–`0x10006f69`, `0x10007118`–`0x10007148`) | the frame's place or the place set down, by whether that unit is ticked before the hero or after; the strength functions measure across x and y alone (`ai.dll:0x10006213`–`0x10006233`), and those are **the frame's** either way on an upright hull | `Play::hero_place`, across the ground |
| the hero's own target list, which goes to its clan's `+0x54` | its radar's sphere about the object's node sphere (control `+0x28` slot 3 with kind 2, `Control.dll:0x10024413`–`0x1002443b`), in the unit records' walk, after the calculation and before the frame's write | **the place set down**: the frame's x and y, on the ground | `Play::hero_set_down` (2026-12-15; the frame's place until then) |
| an AI unit whose order names the hero by its logical id | the object through the queue, at the unit's own takt inside the calculation (*inferred*, as the refresh reaches it) | the frame's place, or the place set down once the hero has ticked: the frame's x and y either way; no round it fires can strike the hero, off the tree | `Play::hero_place` |
| the satellite map's pick | the unit records, the hero's among them (`0x10072b70`), on a click, between frames | the frame's place (*inferred*) | `Play::hero_place` |
| the camera and the sound listener | the driven unit's turret camera; the hero's camera view is switched off as it boards (`0x10075160`) | not the hero | the bot's eye |

**So nothing that walks the world meets a boarded hero; what reads its place across the ground
reads the frame's x and y, whenever it reads, on every flyer; and only the hero's own target list, asked between
its control's tick and the frame's write, reads its height off the ground under it.** openparkan
asks the hero's list from there now, and every other reader from the frame's place
(*measured* on openparkan's engine: the L-2f hovered at 170 over (1170, 695), the list is asked
from the frame's x and y, 15.9 m lower, on the ground there at the hero's standing height,
`mission_02s_boarded_heros_own_list_is_asked_from_the_ground_under_its_reported_place`; and a
fitted radar part 50 m from Mission 02's L-2f lists the bot and not the hero inside it, and lists
both once the hero is out beside it, `mission_02s_boarded_hero_is_on_no_radar_and_the_bot_it_rides_is`).
The control of that sweep is the radar's own walk, which meets the bot, a child of the root, and
the hero standing beside it.

Left *inferred*, and only for its height: what an AI order that names the boarded hero reads, which
was not followed into a behaviour. Across the ground it is the frame's x and y whichever writer came
last; up and down it could only move where such a unit's shots go, and none of them can strike the
hero.

## Driving — *read*, and *measured*

**The input table is the chassis's.** A robot chassis record in `objects.rlb`
names its `.tbl` as slot 6's member (the slot's library field is left blank).
*Measured*, over all 24 chassis records:

| table | chassis |
|---|---|
| `hero.tbl` | `r_h_02`, the hero, alone |
| `m2.tbl` | the 9 flying chassis: `r_t_02`, `r_l_02`, `r_l_05`, `r_l_06`, `r_l_07`, `r_m_02`, `r_b_02`, `r_b_07`, `r_b_08` |
| `m1.tbl` | the other 14 |

**`m2.tbl` is `m1.tbl` with four more rows** (*measured*): R sends `MCMD_UP` 1,
F sends `MCMD_DOWN` −1, and each release sends 0. `table_2.man` is
`table_1.man` plus `CMD_OBJ_MOVE_UP` on R and `CMD_OBJ_MOVE_DOWN` on F, and
`ui_bots.man` binds the same. What the rows do:

| input | row | effect |
|---|---|---|
| W / S | `MCMD_WALK_F` 1 / `MCMD_WALK_B` −1 | the command's y ([24-motion.md](24-motion.md#from-input-to-motion--read-and-measured)) |
| A / D | `MCMD_LEFT` / `RIGHT` | the strafe |
| R / F | `MCMD_UP` 1 / `MCMD_DOWN` −1 | **the command's z**: the handler (`World3D.dll:0x1001059b`) writes z into the command triple it read (property `0x20`, `0x1000fbb4`) and hands it to `SetTangAccel` |
| , / . | `MCMD_ROTATE_Z` ±0.7 | the hull's spin, 0.7 × its live yaw rate; replaced every step while the turret lock is on |
| mouse X | turret `ANGLE_X` 0.15, wrapping | the turret's yaw; the hull follows it ([30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)) |
| keypad 5 | turret `MCMD_LOCK` 0.5, `TURRET_LOCK` | switches the turret lock, on when the bot is taken: whether the hull follows the turret |
| mouse Y | turret `ANGLE_Y` 0.25, clamped | the pitch, which never moves a flyer up or down ([24-motion.md](24-motion.md#a-flyers-height--read-and-measured)) |
| keypad `* + − /` | `MCMD_FORWARD` | the cruise |
| 0–8, left button, H, G, N | as on the hero | guns, camouflage, repair, infrared |

So a flyer climbs and sinks toward ±its top vertical speed while R or F is held,
and holds its height when neither is: a flyer's states have no contact points
and never fall ([24-motion.md](24-motion.md#holding-the-body-on-the-ground--read-and-measured))
(*derived*). *Measured* on the L-2f `r_b_02` controller: mode 0, authored top
speed (4, 30.56, 15) m/s — 110 km/h forward — acceleration (4, 22, 10) (live
twice that), turn rate 4.2 rad/s about z.

Mission 02's own help text for the moment disagrees with the tables: `T02_H06`
tells the player to use PageUp and PageDn for altitude (*measured*). Those keys
are bound to `CMD_JAMES_HQ_MOVE_UP` / `DOWN` in `ui_hq.man` and `addition.man`,
the HQ camera's.

**The view and the HUD** (*read*, elsewhere):
- the eye is the bot's turret camera: `CameraCenter` and `TargetDirect`
  ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)),
  whose up is −z on a hung turret such as the L-2f's `e_tur_bb_01`;
- the view draws the bot's fifth slots, its cockpit
  ([07-objects.md](07-objects.md#the-fifth-slot-is-what-the-units-own-view-draws));
- everything the cockpit HUD reads from the driven unit (`+0xaec`) is now the
  bot's: the weapons list, the own panel with its name and order, the target
  panel from its target list, the radar
  ([35-hud.md](35-hud.md)).
- **The wingman list at the top left** is one line a friendly unit on the
  driven unit's target list (`0x100432f0`, `0x1006ddb0`)
  ([31-packages.md](31-packages.md#the-wingman-menu-from-first-person--read-and-measured)).
  That is the strip reading "LFW-2 Warrior" in the recording from 232.3 s,
  when the bot came onto the hero's list; aboard, the hero is off every list
  and the strip goes (*seen*, *derived*).

## Leaving — *read*

**The key** is Esc: `CMD_ROLLBACK_STATE`, 735, *"Leave warbot/HQ/..."*, bound
to `SCAN_ESC` in `addition.man` and `ui_other.man` (*measured*). Its case
(`0x10072238`) rolls the stack back, and from mode 1 that is the handler
`0x100638c0`.

How Esc gets there: a window message the interface's handlers do not take goes
to the key bindings (`0x100a0fe7` → `0x10071c10`), which turn a key-down into
its command (`0x10071ca1`). The game loop translates every message
(`TranslateMessage`, `0x1005e748`), so an Esc also queues a character for the
game view's key-down handler, whose Esc on foot opens the game menu
([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).
Leaving ends in `stdClearKeyboard`, which removes that pending character
(*derived*); none is seen in the recording.

**Where the hero goes** (`0x10063350`, called from `0x10063500`):

- **A bot that is broken or gone** — `0x10076d30` refuses it, or its owner word
  reads `0xfffe` — puts the hero at **(bot x − 1, bot y − 1)**, untested
  (`0x100634ad`).
- **Otherwise eight places are tried** at r = the bot's sphere radius + the
  hero's (the records' `+0x94`, the radius of the sphere interface `0x20`
  slot 3 answers to kind 1 and its default request, `{0xfff, 0, 1, 2}`, zeros in the
  file that an initialiser fills, `0x1007e9e5`–`0x1007e9fe`; `0x1007e5f2`–`0x1007e60e`:
  the object's node sphere,
  [24-motion.md](24-motion.md#finding-the-ground--read)), at angles i × π/4
  from +x, i = 0…7 (`0x100633ce`): (bot x + r cos, bot y + r sin). On the L-2f
  and the hero that is 11.65 + 1.59 = 13.23 (*measured*). The first that
  passes wins:
  - `IWorld` slot 8's vertical query for **landscape** faces (object class 1,
    mask 2: `Terrain.dll:0x10025ba0`, table `0x1009a5f0`) must find one there;
  - that face must not be a liquid surface (world face flag `0x200`,
    `0x1006346a`);
  - **for a flying bot, the bot must be less than 10 m above that point**
    (`0x1006347c`, the float at `0x100e5d6c`). A walker's height is not tested.
- **The height** is the highest landscape or building surface at that x, y
  (`0x100a14d0` with mask `0xa`, or 0 where there is none) **plus 8**
  (`0x100634e4`). The hero is dropped from there and falls under gravity
  ([24-motion.md](24-motion.md#holding-the-body-on-the-ground--read-and-measured))
  (*derived*).
- **No place passes**: the System line 6211 *"Risk area! Landing impossible."*,
  `VOICE_RISK_AREA` (`vc_002.wav`), indicator 4 red for 3 s
  ([35-hud.md](35-hud.md#the-indicators--read-and-seen)), and the handler
  refuses: the player stays aboard (`0x10063542`–`0x10063694`).

**The matrix the hero is given** (`0x10063699`–`0x1006379f`, *read*). With F
the unit vector from the place to the bot across the ground and R = (−F) ×
**z** = (−F.y, F.x, 0), it writes the rows (R, place x), (−F, place y), (**z**,
place z), (0, 0, 0, 1) over a copy of the identity at `0x1010b620`: the place
goes into elements 3, 7 and 11. **The matrix goes on as it is** (*read*):

- `IControl` slot 12 (`Control.dll:0x10004690`) copies the sixteen words
  unchanged into the hull's matrix `+0x264` (kind 3), `+0x2a4` (kind 1) or all
  of `+0x2e4`, `+0x2a4` and `+0x264` (kind 2). Where the control system moves
  all three by one offset (`0x1000cb03`–`0x1000cb5f`) it adds to their elements
  3, 7 and 11: the layout the leaving routine writes.
- `IGameObject` slot 7 with kind 2 (`AniMesh.dll:0x10001fb0`) compares it word
  by word with the object's world matrix and, where it differs, copies it there
  unchanged (`+0x778`, `0x1000212b`), working the local matrix out from the
  parent's. Slot 8 with kind 2 hands that world matrix back (`0x1000248e`),
  composed again from the parent's and the local one.
- **A unit's forward axis is that matrix's y column.** The own panel's camera
  takes slot 8's kind-2 matrix and reads its elements 1, 5 and 9 as the way the
  unit faces (`iron3d.dll:0x1004186f`–`0x10041884`,
  [35-hud.md](35-hud.md#the-unit-in-the-middle--read-and-seen)), as the motion
  takes y for forward
  ([24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)).

So **the hero faces (F.x, −F.y)**, F mirrored about x (*derived* from the
reads). From the places due +x and −x of the bot (0 and 4) it faces the bot;
from those due +y and −y (2 and 6) it faces straight away from it; from the
four between it stands side-on. The rotation is a proper one (its determinant
is F.x² + F.y² = 1), so the hero is turned, not mirrored. In the recording the
hero comes out looking at the bot (*seen*, 331.8 s), from the first place, due
+x, which passes there ([below](#against-the-recording--seen)).

**What the mode 1 → 0 handler does** (`0x100638c0`), in order:

1. finds the place, or refuses (above);
2. turns the outer camera off;
3. **re-attaches the hero's object** to the object new objects are added under
   (the level's `+0xae0`, the parent `AddNewObjectToGame` is given), its slot 4
   `CGameObject::AttachChild` (`AniMesh.dll:0x10017580`) (`0x1006391f`);
4. in a network game, sends game message `0x3f2`;
5. gives the hero's `IControl` the matrix through slot 12 with kinds 1, 2 and 3
   (`Control.dll:0x10004690`: kind 3 the matrix at `+0x264`, kind 1 `+0x2a4`,
   kind 2 all three), then slot 8 with 5, and its object slot 7 with kind 2;
6. deselects the bot (`+0x80` 0, `+0x84` −1) and clears the selection
   (`0x1007d270`);
7. makes the hero the driven unit; clears the `CState`'s `+0x28` and `+0x31`,
   stamping the time;
8. **takes the hero** (`0x10074ff0` with 1), **lets go of the bot** (with 0),
   switches the hero's camera view on;
9. sets the view state word to 1, and ends in `stdClearKeyboard`
   (`0x10063a17`).

**The bot afterwards.** Let go, it goes back to the AI with every override on
([31-packages.md](31-packages.md#the-escape--read)), ~~it carries on with its
order~~ **with no order** — **corrected** 2026-12-13: taking it at level 0 had
emptied its order list, and letting it go empties it again
([40-command-mode.md](40-command-mode.md#a-take-empties-the-order-list--read-and-seen)) —
and one left standing on a building's grounds is given an escape. The
recording's bot hovers where it was left, "LFW-2 Warrior (no order)" (*seen*).

**On the other machines** (*read*). `0x3f1` and `0x3f2` go out through the
queue's slot 28 (`World3D.dll:0x10006260`), which refuses the sender's own
player number (`0x10006274`) and takes another's, or −1 for all: it builds a
network packet of type 9, a game message, with the code and the hero's id, and
hands it to the network (`0x10007690`, `0x10007774` for all). Nothing on that
path puts it in the sender's own queue. The receiving queue acts on it in its
slot 8 (`0x10006460`), the consumer its takt runs over every record posted or
received (`0x10006d4f`). A type-9 code above `0x3ee` is dispatched by
subtraction, so neither code appears in it as a constant (`0x1000695d`:
`0x3ef`, then 2 more, then 1 more):

- **`0x3f1`** (`0x100069c5`) looks the id up (slot 11, `GetIGObject`) and, if
  that object has a parent (`IGameObject` slot 3), has the parent detach it
  (slot 5);
- **`0x3f2`** (`0x10006974`) looks the id up and, if the object has no parent,
  attaches it under the queue's root (slot 12, the first object of kind 1) with
  slot 4 and −1.

So the other machines take the hero out of their tree and put it back as the
boarding machine does: the pair mirrors the detach and the re-attach. The same
chain answers `0x3ee` (`0x10008d50`), `0x3ef` (a flag at `0x107951ec`), 6 (a
flag at `0x107951e8`), `0x3ec` and `0x3ed` (the game's message callback with 11
and 12), which is what the immediate sweep that found no compare could not
see. A single-player game sends neither: both sends sit behind the game's
`+0xe4`.

## When the driven bot is lost — *read*

When a unit record goes (`0x100751a0`) and it is the driven unit:

- the player's hero fails the mission
  ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured));
- **any other unit rolls the stack back** when its front is mode 1, 2, 5 or 7
  (`0x100755a9`, table `0x1007563c`), and not in 3, 4 or 6, which the same frame
  rolls back by its other steps ([below](#what-the-frame-rolls-back--read)). From mode 1 that
  is leaving, and a gone bot puts the hero at (bot x − 1, bot y − 1), 8 m above
  the highest surface there (*derived*).

**The frame puts the hero out of a broken bot** (*read*). The game frame
tests the bot the hero boarded, the `CState`'s `+0x28`, every frame with the
component test (`0x1005eab3`–`0x1005eac6`,
[Boarding](#boarding--read)), and once it refuses — the bot gone, its
owner word `0xfffe`, or **its turret's body at no life, though the bot itself
flies on** — rolls the stack back to mode 0 (`0x10062ce0` with 0,
`0x1005eacf`: the rollback `0x10062ff0` over and over while more than one
record is left and the front is not mode 0). Whatever stands on the bot — its
HQ view, mode 3, or telepresence from there — is rolled back first, and from
mode 1 the bot the test refuses puts the hero at (bot x − 1, bot y − 1),
untested (*derived*). So **a turret shot off throws the hero out** of a bot it
could not board again.

### What the frame rolls back — *read*

A lost unit, a bot shot helpless and a building gone each take the player out of
the mode that stands on them, and the game frame is where (`0x1005e680`, in every
pass that is not paused). It asks four times, in this order:

1. **The unit records' walk** (`0x1005eaae` → `0x1007d6e0`). A record whose
   object's owner word reads `0xfffe` is struck off the target lists that name
   it, the command camera following it is let go (`0x1007d78c`–`0x1007d79a`, the
   second camera's after it), and it is removed (`0x1007d4e0`):
   - if it is the driven unit and the front is mode 1, 2, 5 or 7, one mode back
     (`0x100755ad`, above);
   - then **the stack's own removal** (`0x10062830`) goes over every place that
     names the unit, from the front. **The front is rolled back one mode, whatever
     mode it is** (`0x100628f1`); mode 1's, wherever it stands, takes the whole
     stack to mode 0 (`0x100628cb`–`0x100628de`); any other place has its `+0xc`
     set and its unit cleared (`0x100628f8`–`0x100628fc`), and the rollback that
     comes to it passes over it. An open warbot designer is closed
     (`0x100628b4`–`0x100628c6`);
   - then the record is destroyed (`0x1007d533`) and `+0xaec` cleared if it named
     it (`0x1007d540`).
2. **The bot boarded from foot**, `+0x28` (`0x1005eab3`–`0x1005eacf`, above).
3. **At the frame's end, the driven unit** (`0x1005ec47`–`0x1005ecdb`): with its
   `+0xa2` set, or with mode 2 or 3 at the front, it is given the component test,
   and a refusal rolls the stack back one mode.
4. **Then the view's building**, `+0xaf0` (`0x1005ece0`–`0x1005ed37`), in view
   states 2 and 6, a bunker's command view and a tower's guns: one mode back when
   it is building itself (its property `0x20c`, `0x100344c0`), when `0x10033e40`
   refuses it — destroyed, or its turret at no life
   ([27-ownership.md](27-ownership.md#what-0x10033e40-refuses-on-a-tower--read-and-measured)) —
   or when its owner is not the player's clan.

A tower taken by another clan at mode 6 is rolled back by the capture itself too
(`0x100a4da6`–`0x100a4e19`). *Measured*, as a scan of the calls: the one-mode
rollback `0x10062ff0` has twelve callers and the rollback to a mode, `0x10062ce0`,
five. These are seven of the seventeen (`0x100755ad`, `0x100628f1`, `0x100628d9`,
`0x1005eacf`, `0x1005ecdb`, `0x1005ed37`, `0x100a4e19`), and the other ten are the
player's or the stack's own: Esc, F3, *Resume game*, the column's buttons, the right
button over a building's screen, a push of a mode already there, and the one
routine's two calls of the other.

**A right click can take what steps 3 and 4 ask** (*read*). In a command view the
right button, dropping the selected units, clears the driven unit with them
(`0x1008fbfc`), and dropping a selected building, the view's building
(`0x1008fc45`, [42-selection.md](42-selection.md#a-right-click--read)). Neither is
set again before the mode changes, and an empty one is not asked. So after it an HQ
that lost its turret and lives, or a bunker that lost its turret or its owner, keeps
its view until Esc (*derived*); a unit lost whole is step 1's, which asks neither.

**What follows** (*derived*):
- **An HQ lost in a command view reached from a bunker's gives the bunker's view
  back**: 3 → 4 (`0x10064880`) with the camera placed over the bunker again. An HQ
  whose turret's body is shot off does the same, by step 3, though it lives.
- **Telepresence ends with its unit's turret**, not only with its unit.
- **A bunker's command view ends with the bunker's turret**, and with the bunker,
  and while the bunker is upgraded. So does a tower's *Manual*.
- **A building's own screen, mode 5, does not**: it is drawn in view state 1, which
  step 4 passes over, and stays over a destroyed building until Esc.

**The removal's walk miscounts by one** (*derived*). It takes its next place by
number after it has rolled the front back, so the place that has just come to the
front is not asked. That matters where one unit holds the front two:
- **mode 3 over the same HQ's mode 1**, the hero aboard: 3 → 1 runs, and mode 1 is
  left naming a record destroyed a few instructions later. The frame's next lines
  test that same record, `+0x28`; its `+0x48` still leads to the dead object, whose
  word refuses, and the stack goes to mode 0. The hero is put out, as the rule
  above means;
- **mode 3 over the same HQ's telepresence**, both over a bunker's view
  ([40-command-mode.md](40-command-mode.md#enter-in-telepresence-aboard-an-hq--read)):
  3 → 2 runs, and mode 2 is left naming the destroyed record, with no driven unit
  and no view's building. Steps 3 and 4 have nothing to ask, the HUD has no unit and
  is not drawn (`0x1008d3a7`), and the view stays the dead HQ's own camera until Esc,
  whose 2 → 4 hands the destroyed record to the letting-go (`0x10063f83`). What is
  drawn once the object itself is deleted was not followed. openparkan goes back to
  the bunker's view at once, a marked departure.

## The other writers of `+0xa2` — *read*

The flag the Enter test reads is written, besides the drive switch:

| where | value | when |
|---|---:|---|
| `0x1007e2ad` | 0 | the unit record's constructor |
| `0x10074dbf` | 0 | binding a unit record to its object |
| `0x100a2a73` | 0 | a briefing starts, after the manual controller's slot 9 |
| `0x1005e7e8` | 1 | the briefing ends ([21-briefing.md](21-briefing.md)) |
| `0x1006788a` | 0 | the help screen opens (`0x10067820`), with slot 9 and the game paused |
| `0x1006792a` | 1 | it closes (`0x100678c0`), with slot 10 and the pause lifted |

`CMD_HELP` (749, F1) toggles the help screen (`0x100722dc`,
[35-hud.md](35-hud.md#the-help-screen--read)). An earlier line in
[27-ownership.md](27-ownership.md) read the last two as the hero's body shown
and hidden.

## The game menu — *read*

Mode 7 is a menu over the world: the screens' `+0x0c`, a 0x3c-byte widget made
at `0x10065500` (vtable `0x100e61ec`) with its own input listener at `+0x24`
(vtable `0x100e61c4`), registered as it is made.

**What opens and closes it.**
- **F3**, `CMD_GAME_MENU` (748, `0x10072359`), only while the mission is played
  (the state word 4), and not while the help screen or the pause is up or a
  building is being placed (cursor 8): it pushes 7, or with the menu up rolls the
  stack back (`0x100723a5`).
- **Esc on foot**, the key-down handler's own 748
  ([40-command-mode.md](40-command-mode.md#input--read-and-measured)).
- **The commander column's *Game menu* button** (`0x10084674`,
  [41-commander.md](41-commander.md#what-a-click-on-the-column-does)).
- **Esc with the menu up**: the key-down handler passes over what it would put
  away (the `0x10044190` tests), and 735 rolls the stack back.
- ***Resume game***, below.

**The handlers** (table `0x10104b18`, row and column 7):

| front → new | handler | what else |
|---|---|---|
| 0 → 7 | `0x100645e0` | the hero's manual controller (record `+0x50`, interface `0x19`) slot 9; the keyboard cleared |
| 1 → 7, 2 → 7 | `0x10064620` | the record's unit's controller slot 9; the keyboard cleared |
| 3 → 7, 4 → 7 | `0x10064650` | view state 2 set again |
| 5 → 7 | `0x100647a0` | — |
| 6 → 7 | `0x10064680` | the building's controller slot 9; the keyboard cleared |
| 7 → 0 | `0x100646b0` | the hero the driven unit again (`0x100a5660`), its controller slot 10; the keyboard cleared |
| 7 → 1, 7 → 2 | `0x10064700` | the unit's controller slot 10; the keyboard cleared |
| 7 → 3, 7 → 4 | `0x10064730` | view state 2; the left button's press cleared ([40-command-mode.md](40-command-mode.md#the-press-held-down--read)) |
| 7 → 5 | `0x100647c0` | — |
| 7 → 6 | `0x10064770` | the building's controller slot 10 |

Each shows the menu or hides it (its slot 11 with 1 or 0, `0x100656c0`), and
**showing it pauses the game**: the slot hands its flag to the game's
`0x1005f620`, which outside a network game sets the pause byte `+0xe8` and calls
`World3D.dll`'s `PauseGameTime`, and hiding it clears the byte and calls
`ResumeGameTime`. The pause skips the game frame (`0x1005ea7f`,
[What becomes of the hero](#boarding--read)), so the world stands still under
the menu, and the view state is left as it was (*derived*).

**It is drawn alone.** The screens' draw asks it first (`0x1008d211`): while it
is shown it shows the cursor and draws it, and nothing else (`0x1008d24d`); the
pick answers nothing while it is up (`0x1008dafb`), so the cursor is `ARROW`
([42-selection.md](42-selection.md#which-state--read)). Its draw (slot 9,
`0x100658a0`):
1. **the whole screen** black at 60%, `0x99000000` (the GUI's fill over the
   display's width and height, `0x100658dc`–`0x100658fd`);
2. **the box**, (200, 150)–(440, 330) (`0x10065550`–`0x1006556c`), framed and
   filled `0xcc328032`, green at 80% (`0x1009afa0`,
   [35-hud.md](35-hud.md#the-message-box--read-and-measured));
3. in a network game on the server, 3077 in red at y 75, as the outcome panel
   has it ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured));
4. **its page**: the main page, or the save page once *Save game* is clicked.

**The main page** (`0x10066360`, drawn by `0x10066840`): a title bar, the pen
from (210, 160), `ending_text`, a text box 215 wide with 5085 *Game Menu* in
white and `ending_text` mirrored ([35-hud.md](35-hud.md#everything-is-drawn-on-a-640--480-screen--read));
and four buttons, each a widget (vtable `0x100e621c`) of its string on its
rectangle (`0x100670d0`):

| button | string | rectangle | a click (`0x10065a40`) |
|---|---|---|---|
| *Resume game* | 3080 | (210, 210)–(430, 235) | rolls the stack back (`0x10062ff0`) |
| *Save game* | 3081 | (210, 235)–(430, 260) | if enabled, the save page (`0x10065b00` with 1) |
| *Load game* | 3082 | (210, 260)–(430, 285) | if enabled, the game exits with code 3 (`0x10061a30`) |
| *Quit game* | 3083 | (210, 285)–(430, 310) | exits with code 1 |

- **A button** (`0x10065e10`) is a pen row from its rectangle's corner:
  `lamp_text_ending`, `_pressed` under the cursor and `_normal` otherwise; a
  text box its width less 10 wide with its string centred; the lamp mirrored.
  Its text is white under the cursor, `#80ff80` otherwise, and `#808080` when
  disabled.
- **The hit test** is the widget's, x0 ≤ x < x1 and y0 ≤ y < y1 (`0x1009b740`),
  on the 640 × 480 layout.
- ***Save game* and *Load game* are disabled** in a network game and in the
  training campaign (the game's `+0xe4`, `+0xe6`, `0x10066786`–`0x100667b5`,
  [34-progression.md](34-progression.md#the-parameter-blocks-modes--read)).
  *Resume game* and *Quit game* test nothing.
- **Exit codes 1 and 3** hand the mission back to the shell: its menus, or its
  load-game screen ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)),
  which lists all seven slots, the quick save's last
  ([17-saves.md](17-saves.md#loading--read-and-seen)). So *Load game* does not
  load anything itself; F8 does, with no shell
  ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).

So **in *The Field Base*, a training mission, the menu offers *Resume game* and
*Quit game*, with *Save game* and *Load game* grey** (*derived*).

**The save page** (`+0x38`, made once with the menu by `0x100669a0`, vtable
`0x100e6274`). Showing it grows the box to (200, 150)–(440, 420), and going
back shrinks it to the main page's (`0x10065b00` with 1 and 0). It draws
(`0x10066d50`) a title as the main page's, 5086 *SELECT SLOT* in white from
(210, 160), then its widgets:

| widget | string | rectangle | a click (`0x100656e0`) |
|---|---|---|---|
| six slots, *i* = 0 to 5 (`0x10066bbe`–`0x10066ca8`) | the slot's `name` from the save index | (210, 202 + 21 *i*)–(430, 223 + 21 *i*) | selects it; on the selected one, opens it for typing |
| *Save* | 6212 | (210, 360)–(430, 385) | saves into the selected slot, if one is selected |
| *Cancel* | 6213 | (210, 385)–(430, 410) | back to the main page |

- **The six slots are the save index's first six**
  ([17-saves.md](17-saves.md#saveslotscfg-and-the-seven-slots--read-and-measured)).
  The seventh is the quick save's and is not on the page
  ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
- **A slot** (vtable `0x100e6244`, drawn by `0x10066090`) is a text box 215
  wide holding its name, white under the cursor and `#80ff80` otherwise, as a
  button's is: its colour is its hit test of the cursor and nothing else
  (`0x100660ef`–`0x100660fb`). Open for typing (its byte `+0x24`) it is an empty
  field 215 wide (`0x1009b0e0`), its text drawn 15 in and 4 down in `GAME_FONT`
  (the game's `+0x10`) in that same colour (`0x10066202`–`0x1006621e`), and a
  caret after it, below.
- **Selecting** only records the index (the page's `+0x28`, −1 at first). A
  click on another slot first puts the selected one's text away as its name
  (`0x10066ed0`, which writes the index). **Nothing draws the selection**
  (*read*): the page's draw (`0x10066d50`) asks each slot to draw itself
  (`0x10066e40`–`0x10066e4b`) and reads no index, and a slot's draw reads its
  rectangle, the cursor, its open byte, its text and its caret's two floats and
  no more. So
  the slot selected looks like the others until a second click opens it.
- **The caret** (`0x10066166`–`0x10066352`) is a filled rectangle from one pixel
  past the name's width (the font's slot 6) to six past it, and from the text's
  top down the font's height and one more (its slot 3, plus 1), in `0x80149614`,
  (20, 150, 20) at half strength, its alpha kept (the GUI server's slot 4 with 1,
  [35-hud.md](35-hud.md#how-the-radar-draws--read)). It shows while less than the
  slot's `+0x40` has passed since its stamp `+0x3c`, by `services.dll`'s
  `getTimer` slot 3; and a draw that finds more than twice `+0x40` gone stamps it
  now (slot 2, `0x10066336`–`0x10066352`). The slot's constructor makes `+0x40`
  1.0 and `+0x3c` 0 (`0x10066c67`, `0x10066c4a`), and nothing else writes either
  (every store to the two in `0x10065500`–`0x10067300`). So with its clock running
  the caret is on for a second and off for a second or a little more.
- **But under the menu its clock stands** (*read*). That timer runs on
  `World3D.dll`'s game time (`GetQueue`'s slot 14, `0x10007a30`, the word at
  `0x10032a38`; [35-hud.md](35-hud.md#not-established)), and only the queue's
  takt moves that word on (`0x10006c44`), which `stdCalculateGame` skips while
  `PauseGameTime` holds a pause (`World3D.dll:0x10013a3e`); showing the menu
  pauses the game ([above](#the-game-menu--read)). So the caret **does not blink**
  (*derived*): the first draw of an open slot, more than two seconds of play after
  its last stamp, shows nothing and stamps it, and from the next draw it shows and
  stays. Opened between one and two seconds of play after its last stamp, it shows
  nothing for as long as the page is up. No recording looked at shows the page:
  the let's play saves with F7, and its 13 *"Game saved..."* boxes in Parts 6 and
  6.5 stand over the hero on foot (6.5, 1:46.6) or over a command view (the rest).
- **Typing** goes through the menu's listener. While a slot is open, a
  character the CRT's `isalnum` passes (`0x100b4a86`, mask `0x107`: a letter or
  a digit) is appended to the name already there if that is under 16 characters
  (`0x10065cb0`–`0x10065cdc`), Backspace takes the last one off (`0x10065bee`,
  `0x10065f70`), and Enter saves (`0x10065c54`). The name is not cleared first,
  so a new save's name starts with the old one.
- **Saving** (`0x10065742`–`0x10065781`, and the same from Enter): the slot's
  text becomes its `name`; the level's writer `0x100a1590` is handed the slot's
  `filename` and writes it under `/save/`
  ([17-saves.md](17-saves.md)); the slot's `empty` is set FALSE and the index
  written (`0x1008cb00`, `0x1008c610`); and the menu goes back to its main page,
  still up and the game still paused. No message is posted.
- **While the page is up the listener takes every key-down** (`0x10065be0`
  answers 1 whenever the page word is 1), so no bound key reaches the game's
  commands from it: F3 and Esc do not close the menu there, and only *Save*,
  Enter and *Cancel* leave the page (*derived*: `0x10065b00`, which switches
  the page, has four callers, those three and *Save game*).

**openparkan's page** saves into files of its own
([17-saves.md](17-saves.md#the-engines-own-saves)). A slot never used reads *empty*
and opens blank, and a save given no name takes its mission's, *The Convoy* (a
departure: in the game a name typed into such a slot starts with *empty*). One that
cannot be written says so in the title's place, with the reason under the box, and
leaves the page up. Its slots and caret are drawn as read, the caret's stamp kept on
the game's clock, which stands under the menu: the stamp is made with the page each time
it opens, where the game's lives with the menu, which makes a difference only to a slot
opened between one and two seconds of play after the last.

**Input under the menu.** The game's own listener is asked before the menu's
(the chain appends, `0x10070940`, and the game's registers first, `0x1005cbfb`):
- its left-button handler hands the press to the interface's and the world's
  (`0x100715fa`), where the pick answers nothing, and answers 0; the menu's
  listener then takes it while the menu is shown (slot 4, `0x10065d00`) and hands
  its page the layout point (slot 8, `0x100656e0`);
- its right-button handler asks only the view state (`0x100716b0`), so over a
  command view the right button still undoes what is open there
  ([42-selection.md](42-selection.md#a-right-click--read));
- the command handler refuses F12 (`0x1007213b`), the wingman menu
  (`0x1007252b`) and F1 (`0x100722df`) while the menu is up; the camera's keys
  still set its flags, which move nothing while the game is paused.

## Against the recording — *seen*

| time (s) | what |
|---|---|
| 232.3 | the hero's target becomes the LFW-2 Warrior and the wingman line shows it at the top left |
| 234–249 | the hero walks to the bot, which hovers off the Large Factory's end where its escape left it; the left panel reads "LFW-2 Warrior (no order)" (below) |
| 249.3 → 249.4 | a hard cut into the bot's cockpit, blue and yellow frame; weapons LRL36S, LRL36S, LFT with 36, 36 and 30 rounds, which the font draws as "LAL365"; the right panel shows the bot; the box turns to *"Manual control of warbots…"* from the Information assistant (message 100); the wingman line is gone |
| 255–322 | flying to the island, firing, setting down by the Outpost |
| 311.6 | a box about large warbots, which expires at 331.6 |
| 326 → 331.5 | setting down by the Outpost, sampled twice a second: the altitude figure falls 33, 29, 26, 23, 19, 16, 13, then 11 from 329.5 s, and holds 11 to 331.5 s while the speed figure falls from 24 to 6; the target panel reads the Small Outpost 31–33 m off |
| 331.7 → 331.8 | a hard cut to the hero standing beside the bot, looking at it; the hero's weapons return, and the wingman line with the bot |
| 332 → 335 | the hero's altitude figure 6, then 3 from 332.5 s as it stands |

Neither cut fades or moves the camera between the two views.

**The weapons' names** are the research tree's short codes of the bot's gun parts,
`e_gun_bl_15` and `e_gun_bc_06`
([35-hud.md](35-hud.md#the-weapons-list--read-and-measured)). The game's font draws
R much as it draws A: the hero's own list reads "PLASMA AIFLE LS" and "BATTLE
LASEA EA" for strings 3072 and 3073 in the same frames.

**How the bot came to the hero** (*seen*, against what is *read*). Nobody sent it.
The factory gives a new bot the escape, no target, replacing
(`Behavior.dll:0x1002aa6e`, [36-factory.md](36-factory.md#production--read)): a
random point within 150 m on usable ground. The panel reads "[escaping]" at 232.5 s
and "[no order]" by 234.5 s, once it has got there
([36-factory.md](36-factory.md#mission-02--measured-derived-and-seen)). Sampled
every second from 234 s, the Large Factory grows in the view while the bot hovers
off its end, its shadow on the ground under it: the hero walks to the bot, which
keeps its place, and at 248 s it hangs overhead. Its status reads "(no order)"
throughout, where a Follow me would have read "[following]".

**The altitude it was left at** (*derived*). The figure is the record's
`+0xc`, rounded, over the water at z 150, and the height test above reads the
same field. The descent stops at 11 from about 3.3 a half second, as the
ground contact's lift stops a sinking flyer, and the target panel puts the
Outpost 31–33 m off: the bot rests on the island's flat ground at 151.67, which
runs from the Outpost's walls to its shores. Resting on the agent's sphere's
radius about the node sphere's centre
([24-motion.md](24-motion.md#finding-the-ground--read)), the L-2f's origin
stands 9.30 over it: 160.97, which reads **11**, and every place 13.23 m out on
the same ground lies 9.30 below, so it passes. The hero comes out standing
with its origin 1.40 over the ground, 153.07, which reads **3** (*measured* on
openparkan's engine). On the agent's sphere alone the bot would read 12 there
and every place about it would be refused; on the chassis's own sphere it
would read 9.

## For an engine

1. **Keep a mode stack** per player: 0 on foot, 1 in a bot. Enter pushes,
   Esc pops; a pop from 1 to 0 may be refused.
2. **Board on Enter** when on foot and driving the hero, and the hero's current
   target is a unit of the player's clan, of size class 4 (a `b` chassis), with
   a turret whose body — the node its class-1 component names, node 1 on every
   turret part — has life left, less than 20 m away in x and y. No landing,
   speed or order test.
3. **On boarding:** take the hero out of the world (not drawn, struck,
   collided with or listed), but keep its behaviour's takt, and every frame put
   its place at the bot's with the y less the bot's node-sphere radius: the
   routes take it from there; its own target list is asked from the ground under
   that place, where its own control sets it down in between; select the bot and play
   `VOICE_SELECTED_B`; give the player the bot at the auto-driver level its
   record holds, 0 unless a unit page or Y left another (at 0 the bot's AI is
   off); make it the driven unit for the eye, the cockpit (fifth slots) and
   the whole HUD; drop every held key; in the training campaign, if the bot
   flies, play the mission's message 100. Cut, no transition.
4. **Drive with the chassis's table** (`objects.rlb` slot 6): `m2.tbl` for a
   flyer, `m1.tbl` for the rest. R/F set the command's z to ±1 and release to 0;
   the turret leads the hull.
5. **Leave on Esc:** try eight places around the bot at r = both sphere radii
   summed, starting at +x and turning by π/4; a place needs landscape under it
   that is not water, and a flyer less than 10 m above it. Put the hero at the
   first, 8 m above the highest landscape or building surface, heading (F.x,
   −F.y) for F the unit vector from the place to the bot: towards the bot only
   from the places due ±x of it. With none, show 6211,
   play `VOICE_RISK_AREA`, light indicator 4 red for 3 s and stay aboard.
   Then put the hero back in the world, hand it to the player, hand the bot
   back to its AI (with an escape if it stands on a building), deselect it,
   drop held keys, cut back.
6. **If the driven bot dies, or the boarded bot's turret body is shot to
   nothing,** leave at once, through any command view standing on it, the hero
   at (bot x − 1, bot y − 1), 8 m above the surface, untested. Telepresence and an
   HQ's command view go back one mode on the same two tests of their unit, and a
   bunker's command view and a tower's guns once the building is destroyed, has
   lost its turret, is building itself or is another clan's. A rollback passes over
   every place whose unit or building is gone.
7. **The game menu, mode 7**: F3 while the mission is played (not while a
   building is placed), Esc on foot, or the commander column's button push it,
   and F3, Esc or *Resume game* roll it back. While it is up the world is
   paused, the unit driven takes no input, the view stays as it was, and only
   the menu is drawn over a 60% black screen with the arrow cursor: the box
   (200, 150)–(440, 330) in `0xcc328032` inside its frame, the title bar and
   the four buttons 25 apart from y 210. *Save game* and *Load game* are grey in
   the training campaign; *Quit game* and *Load game* leave for the shell.

## Not established

- ~~Mode 2 of the stack~~ — telepresence
  ([40-command-mode.md](40-command-mode.md#telepresence-mode-2--read)). When
  their unit is lost, mode 2 rolls back like mode 1 (the removal's table
  `0x1007563c`); ~~what modes 3, 4 and 6 then do is not read — nothing in that
  path pops them~~. Mode 3 over an HQ the hero boarded goes with the game
  frame's test of the boarded bot (`0x1005eacf`,
  [When the driven bot is lost](#when-the-driven-bot-is-lost--read)). ~~Mode 3
  reached from a bunker's view, and modes 4 and 6, are still not read.~~ **Read**
  2026-12-13: the stack has its own removal of a lost unit, called right after that
  path (`0x1007d506` → `0x10062830`), which rolls the front back whatever its mode;
  and the frame's end asks the driven unit in modes 2 and 3 (`0x1005eccf`) and the
  view's building in 4 and 6 (`0x1005ecfd`–`0x1005ed37`)
  ([What the frame rolls back](#what-the-frame-rolls-back--read)).
- Whether the interface's own key-down handlers ever take Esc before the
  bindings do. This recording is consistent with leaving by Esc but does not
  show the key; Mission 04's shows Esc closing the satellite map and the
  commander's page before it leaves an HQ's command view
  ([40-command-mode.md](40-command-mode.md#leaving)).
- ~~The facing: the heading above follows the column convention the placement
  matrices use elsewhere. That the leaving matrix is read the same way is
  *derived*, not traced into `IControl` slot 8's mode 5 or `IGameObject` slot 7.~~
  **Read**: `IControl` slot 12 and `IGameObject` slot 7 keep the matrix word for
  word, and the kind-2 world matrix it becomes is the one whose y column the own
  panel takes for a unit's forward axis, so the hero faces (F.x, −F.y): towards
  the bot from the places due ±x, away from it from those due ±y
  ([Leaving](#leaving--read)). Slot 8's mode 5 hands the object at control
  `+0x34` its slot 3 (`Control.dll:0x1000477d`) and takes no matrix.
- ~~Whether a detached hero stays in the collision manager's or the areal map's
  lists.~~ **Read** for both: its collision object leaves its manager on the
  detach and joins the world's on the re-attach, and the areal map's attach hook
  passes over everything but trees and stones
  ([What becomes of the hero](#boarding--read)). ~~Still open: how the hero's
  route follows the bot, when its own report would hold the world matrix it
  boarded with.~~ **Read**: the game frame gives the hero's object the boarded
  bot's world matrix every frame, its y lowered by the bot's node-sphere
  radius (`0x1005ead6`–`0x1005eb39`), and the game takt reaches the detached
  hero's behaviour through the queue's registry, not the tree
  (`World3D.dll:0x10006c6f`), so the report reads that place
  ([What becomes of the hero](#boarding--read)).
- ~~Why the recording's bot came to the hero between 236 and 249 s: an order the
  player gave, or its own behaviour after production.~~ **Neither**: the hero
  walks to it (*seen*). The bot hovers off the factory's end, where the escape
  the factory gives every new bot left it at 234.5 s
  ([Against the recording](#against-the-recording--seen)).
- ~~Whether a boarded hero's control system writes its object's place while the bot
  carries it, and so what a clan's areal map and an AI order that names the hero read.~~
  **Read** 2026-12-15: every calculation, still or not. Its machine tick
  (`Control.dll:0x1000bcf0`) waits only for its 1 ms step and its started byte, and for an
  object with no parent it runs the parentless placement (`0x1000c27a`–`0x1000c28f` →
  `0x10018800`): the body is set down along world up on the ground its contact points find
  under them, and handed to the object (`0x100194e7`) with no `PlaceObjectOnWorldFace`, which
  waits for a parent (`0x100194f8`); the frame-time pose writes it again (`0x10005a85`). So the
  hero stands at the frame's place until its control's tick and on the ground under it after,
  the same x and y on an upright hull. A clan areal map's entries copy the object's x, y and z
  (`ArealMap.dll:0x10006f39`–`0x10006f69`) and the AI measures from x and y alone
  (`ai.dll:0x10006213`–`0x10006233`): the frame's either way. The hero's own target list, asked
  in the unit records' walk between the tick and the frame's write, reads the place set down,
  and openparkan now asks it from there
  ([What else reads the boarded hero's place](#what-else-reads-the-boarded-heros-place--read-in-part)).
  An AI order naming the hero reads the object through the queue (*inferred*), the frame's x and
  y either way; its height is not followed, and none of its rounds can strike the hero.
- The wingman line's own layout (`0x1009d970`).
- ~~**The game menu's save page** ([The game menu](#the-game-menu--read)): its
  draw (`0x10066d50`), its six slots' records and what the level's
  `0x100a1590` writes under `/save/`.~~ **Read**: the page is a title, six slot
  widgets 21 apart from y 202, *Save* and *Cancel*; the slots are the first six
  of the seven in `save/saveslots.cfg`, each a `name`, a `filename` and an
  `empty` flag, and the writer is handed the selected slot's `filename`
  ([The game menu](#the-game-menu--read),
  [17-saves.md](17-saves.md#saveslotscfg-and-the-seven-slots--read-and-measured)).
  The seventh slot is the quick save's
  ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
  ~~A slot's typing field is not followed to the pixel.~~ **Read** 2026-12-15:
  nothing marks the slot selected, an open slot's text and caret take the cursor's
  colour and `0x80149614`, and the caret's timer runs on the game's clock, which
  the menu stops, so it does not blink (`0x10066090`–`0x10066352`,
  [The game menu](#the-game-menu--read)).
- ~~What game messages `0x3f1` and `0x3f2` do on other machines.~~ **Read**:
  the receiving queue's consumer (slot 8, `World3D.dll:0x10006460`) dispatches a
  game message's code above `0x3ee` by subtraction (`0x1000695d`); `0x3f1`
  detaches the object with that id from its parent (`0x100069c5`), `0x3f2`
  attaches a parentless one under the queue's root (`0x10006974`)
  ([On the other machines](#leaving--read)). **What they carry is read**: the
  hero's object id (its record's `+0x28`, `IGameObject` slot 9 as the record
  is bound, `0x1007e51c`), posted to −1 on `World3D.dll`'s
  queue (`GetQueue`, slot 28) — `0x3f1` as the hero is detached (`0x10063817`),
  `0x3f2` as it is put back (`0x10063949`; and `0x10060474`, where a case of the
  game's message callback attaches a player's parentless object under the
  level's `+0xae0`). `World3D.dll`
  posts `0x3f2` itself when `SetStateForGameObjects` finds a player's hero (Type
  `0x1020000`) with no parent and attaches it to the queue's root
  (`0x10005de5`–`0x10005e2a`), so the pair says which hero left the world and
  came back. An earlier sweep of `iron3d.dll`, `World3D.dll`, `Net.dll` and
  `Behavior.dll` for either code as an immediate found those four sends and
  `Net.dll`'s dialog control ids (`0x10001ed4`), and no compare: the consumer
  never holds either code as a constant.
