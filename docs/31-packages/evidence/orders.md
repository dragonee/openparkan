# Evidence: orders

What [orders.md](../orders.md) rests on, under the same headings. In the sections on the two
menus an address with no module is `iron3d.dll`'s, elsewhere `Behavior.dll`'s, unless the passage
has just named another.

What a unit does is a stack of **tasks** in `Behavior.dll`, and a task comes from an **order**. The
player gives orders through two menus in `iron3d.dll`. The game calls the menu entries
*orders* (string 5084), and the manual calls them *packages*. Mission scripts give the same orders
through `fn15` and `fn28` ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-functions-do)).
`openparkan.packages` holds the orders, the packages and `packages_for`.

## The orders

Status: *measured*.

`varset.var` declares them "should ident with constants in Visual C++". The
task factory `MTaskStack::CreateTaskFromOrder` (`Behavior.dll:0x10033a80`) is a
switch on exactly these numbers (*read*):

| # | order | task built (vtable) | status line (*read*) |
|---:|---|---|---|
| 1 | `ORDER_ROBOT_STOP` | stop (`0x100596ac`) | stopping |
| 2 | `ORDER_ROBOT_GO` | go (`0x10059e74`) | moving |
| 3 | `ORDER_ROBOT_ATTACK` | `M_Task_Attack` (`0x10059d78`); **a go task if the target is a place** (`0x10033dab`) | attacking |
| 4 | `ORDER_ROBOT_PATROL` | patrol (`0x10059d38`) | patrolling |
| 5 | `ORDER_ROBOT_SEARCH` | search (`0x10059cf8`) | searching |
| 6 | `ORDER_ROBOT_TRANSPORT` | transport (`0x10059ca8`) | transporting |
| 7 | `ORDER_ROBOT_BUILD` | build (`0x10059c60`) | building |
| 8, 9 | `ORDER_ROBOT_RELOAD`, `_REPARE` | `M_Task_Reload` (`0x10059be0`), one case for both | refitting, repairing |
| 10 | `ORDER_BUILDING_MINE` | `M_Task_Mine` (`0x10059b60`) | unknown |
| 11 | `ORDER_BUILDING_CHARGE` | **none**: "Incorrect Order" | unknown |
| 12 | `ORDER_BUILDING_CONSTRUCT` | `M_Task_Construct` (`0x10059b24`) | unknown |
| 13 | `ORDER_ROBOT_RANDOMGO` | random go (`0x10059ba0`) | unknown |
| 14 | *(undeclared)* | `M_Task_Research` (`0x10059f58`): **one technology by its id**, from the player's research panel (below) | unknown |
| 15 | *(undeclared)* | migrate (`0x10059aac`), an animal's default order (`0x100088f0`) | unknown |
| 16 | *(undeclared)* | `M_Task_Research` again: **what a design needs, by its `.dat` name**, from the AI (below) | unknown |
| 17 | `ORDER_ROBOT_CAPTURE` | **the search task again**, restricted to building types `0x8017365e` (`0x100341a3`) | capturing |
| 18 | *(undeclared)* | a task logging "ShowUpgrade" (`0x10059ae8`): **the construction sphere**, given only by `Behavior.dll` itself ([32-builder](../../32-builder/)) | unknown |
| 19 | `ORDER_ROBOT_SHUTDOWN` | shutdown (`0x10059eec`) | shutting down |
| 20 | `ORDER_ROBOT_LEAVE` | leave (`0x10059e38`, "Leave"): **[the escape](tasks.md#the-escape)** | escaping |
| 21 | `ORDER_ROBOT_STAYGROUND` | stay ground (`0x10059eb0`) | standing |
| 22 | `ORDER_ROBOT_FOLLOW` | follow (`0x10059dfc`) | following |
| 23 | `ORDER_ROBOT_GETONBOARD` | get on board (`0x10059dc0`) | getting onboard |
| 24 | `ORDER_ROBOT_UPGRADE` | upgrade (`0x10059c20`) | upgrading |

An order carries a target, given as `TARGET_BY_LOGIC_ID` `0x201`, `_BY_PLACE`
`0x202`, `_BY_TYPE` `0x203`, `_NOT_DEFINED` `0x204` or `_BY_NAME` `0x205`. It
also carries an insert mode: to the end 1, to the start 2, or replace 3.

**Orders 14, 16 and 18 have no name anywhere**: `varset.var` does not declare
them, and none of the thirteen game binaries carries an `ORDER_` string at
all. The tasks' own log strings ("Research (%X)", "Migrate %d", "ShowUpgrade")
name the task, not the order. What gives them is *read*:

- **14** comes from the player's research panel (`iron3d.dll:0x100880b0`,
  [41-commander](../../41-commander/evidence.md#the-research-page-4)). For
  a technology whose researched bit in the clan's tree reads 0 and which is not already
  queued (`0x10087c00`), it picks among the clan's research centres the living
  one whose sphere is not running (`0x20c` reads 0) and which has the fewest
  orders. It gives that centre order 14, target `0x204`, with the technology's
  id as the parameter, **to the end** of its queue. The task's `SetTarget`
  (`Behavior.dll:0x1002f470`) logs "Researching" for it.
- **16** comes from `ai.dll` (`0x10011100`), **replacing**: target `0x205` with
  a design's name. `SetTarget` loads that `.dat` ("Cannot Load DAT file", magic
  `0xf0f1`) and researches what the design needs.
- **18** is given by `CreateObjectFromScheme` and `M_Task_Upgrade` alone.

### What an order's task takes

Status: *read*, and *measured*.

`CreateTaskFromOrder` (`Behavior.dll:0x10033a80`, its jump table at `0x100344b0`) has one caller, the
list's insert (`0x100178d7`), and **asks nothing of the unit**: neither its size, nor its guns, nor what
it is. It goes by the order's number alone, but for order 3, which it looks at the target of. The table
above is every branch of it, and an order of 0 or over 24 goes where 11 does.

1. **It makes the task**, with the figures the class starts with: a search's timer at 15 s and up to 15
   more, follow's two, boarding's 25 s (`0x10033d86`), random go's 5 s and up to 10 more (`0x10034184`).
   Orders 14 and 16 make theirs through one constructor (`0x10035fb0`), which only fills it in.
2. **It marks it as an order's**, `+0x54` = 1 (`0x1003441a`), and hands slot 3 the packet's target and its
   parameter. Order 16 hands on −1 for the parameter, whatever the packet has (`0x100343f4`–`0x100343f9`).
3. **Refused**, the task is destroyed (slot 1), *"Cannot Set Target: … in Order: …"* is logged with the
   target's kind and the order's number, and the answer is 0 (`0x1003442c`–`0x1003445b`). An order with no
   task logs *"Incorrect Order: …"* and answers 0 too (`0x10034479`).
4. **Taken**, slot 5 gets the packet's `+8` and slot 4 its limit (`0x1003445d`–`0x1003446f`).

Answered 0, `MakeNewOrder` files no packet. An order that replaces has by then emptied the list
(`0x100046f4`), so **a refused one leaves the unit with nothing to do**; one put at the front or at the
end leaves the list as it was.

So what a unit may be told is each task's own slot 3:

| order | targets it takes |
|---|---|
| stop, shut down, stay on the ground, refit, repair, transport, random go, migrate | any, and none is looked at |
| go | a place; or a logic id, a building it walks into the pod of (`0x1002b3c0`) |
| attack | a logic id, or none, for the nearest enemy; a place makes a go ([The attack](tasks.md#the-attack-tick-by-tick)) |
| patrol | a place, or a logic id |
| search, capture | a logic id, a type or none ([Setting the target](tasks.md#setting-the-target-slot-3-0x10030110)) |
| follow, get on board, upgrade | a logic id (`0x1002ad80`, `0x1002b0f0`, `0x100332e0`) |
| leave | none, or a logic id, whatever it is of (`0x1002ba10`); its parameter is not read |
| build | a matrix, a place or none (`0x100285f0`) |
| construct | a name (`0x100299a0`) |
| research, 14 and 16 | none or a name, for either (`0x1002f470`) |

*Measured*: of the 321 orders the scripts give, every one names a kind its task takes: 70 attacks, 34
captures, 75 patrols and an upgrade by logic id, 58 patrols, 34 goes and 3 builds by place, 3 searches by type,
9 constructs by name, and the rest nothing where nothing is looked at.

### Two orders nothing gives

Status: *read*.

**Random go**, 13 (vtable `0x10059ba0`), takes whatever it is handed. Its start asks for fire mode 2, arms
a timer that nothing then looks at, and walks to a point drawn over the whole map 150 inside its edges
(`0x1002e570`: lo + 150 + a share of the span less 300, on each axis), at the unit's speed ×
`Go_SpeedPercent`. Its takt draws another each time the walker is idle (`0x1002e520`). It asks nothing of the
point and answers 1 whether the walker takes it or not, so a point refused is drawn again at the next takt,
and it never ends.

**Get on board**, 23 (vtable `0x10059dc0`), wants a logic id of the unit's own clan. Its start walks to a
point 10 ahead of that unit along its facing, tried up to 1 off it on each axis
and then 1 wider each time to under 30 (`0x1002b110`–`0x1002b262`). Its takt (`0x1002b290`) waits for the walker
to be idle, state 1, then **25 s more where it stands**, state 2, and ends; it ends at once where the other is
gone or no longer of its clan. Nothing in it boards anything: that is the player's own Enter
([39-boarding](../../39-boarding/)).

**Neither is given.** No script names them ([How the missions use them](#how-the-missions-use-them)). A 13
is stored in a packet in two places, the behaviour's default order, which
[never comes](../../22-settings.md#the-default-order-which-never-comes), and a routine that builds the same two
orders (`0x10008400`) and that nothing calls or keeps the address of. A 23 is put in none
that was found: the constant was looked for stored, moved to a register and pushed, in `Behavior.dll`,
`iron3d.dll` and `services.dll`, and `ai.dll` has it in none of the three forms. Of its 15 stores one is
`CreateTaskFromOrder`'s own state word (`0x10034120`) and the other 14 are such words and counters of other
routines; its registers and pushes are ids of interfaces, properties and screen items, one answer of a
one-line routine, and the compiler's own code. *The controls*: the same search for 22,
*Follow me*, finds the wingman menu's giver among the stores (`iron3d.dll:0x1007953a`), and for 13 it finds the
default order among the pushes (`0x10004cd2`). A number read from a table would escape it, and a saved game
could carry either order.

### The status line

Status: *measured*, and *read*.

**The status line** is one of 18 strings, `iron3d.dll` 6180–6197 (*measured*):
no order, stopping, shutting down, standing, moving, escaping, following,
getting onboard, attacking, patrolling, searching, transporting, building,
refitting, repairing, capturing, upgrading, unknown. **The order at the head of
the unit's order list picks it** (`iron3d.dll:0x10076f90`, a switch over 0–24,
table `0x100770b8`; *read*). The unit's `IBehaviour` slot 4 gives the list's
length and slot 5 the list; a record's first word is its order.
- An empty list reads "no order".
- Every order the table does not name reads "unknown": 10 to 16, 18, and
  anything above 24.
- So a unit on the menu's Search and capture (order 5) reads "searching"; only
  a script's `ORDER_ROBOT_CAPTURE` reads "capturing".
- The line is `"%s [%s]"`, the unit's name and this string.

## The commander's menus

Status: *measured*, and *read*.

`iron3d.dll` holds the entries as two tables of 20-byte rows (`0x10104f98`,
`0x10105150`). Each row is a command id, a robot-type mask, a needs-a-target
flag, a pick mode and a string id. A row appears for a selection when its mask
holds the type of any one unit in it: the menu's build walks the units and, for each, the
table (`0x1007aaa0`, the walk at `0x1007ae52`–`0x1007aecf`). Build and upgrade rows
are further gated by research (`0x1007bbb0`).

`0x1007b740` executes a command. Commands that need no target go straight to
the dispatcher `0x10079230`, which gives every selected unit its order with
`INSERT_ORDER_REPLACE`. The others first enter a pick mode.

| id | package | string | offered to | order it gives (*read*) |
|---:|---|---:|---|---|
| 0 | **Standby** | 5000 | every robot | `STAYGROUND`, no target |
| 1 | **Route** | 5001 | every robot | pick mode 4, then `GO` to the picked place |
| 2 | **Search and capture** | 5002 | every robot | `SEARCH` by type, building mask `0x8017365e` |
| 3 | **Seek and destroy** | 5003 | every robot | `SEARCH`, no target, parameter −1 |
| 4 | **Attack** | 5004 | wingman menu | pick mode 3, then `ATTACK` the unit by logic id (`0x10078ce0`) |
| 5 | **Capture building** | 5005 | wingman menu | pick mode 2, then `SEARCH` on that building's logic id |
| 6 | **Guard** | 5006 | every robot | pick mode 3, then `PATROL` a unit or building by logic id, or a place (`0x10078df0`) |
| 7 | **Refit** | 5007 | every robot | `RELOAD`, no target |
| 8 | **Transport minerals** | 5020 | transports | `TRANSPORT`, no target, parameter −1 |
| 9 | **Search minerals** | 5030 | builders | `SEARCH` by type `0x10001000` |
| 10–16 | **Build** Mine, Warehouse, Factory, Outpost, Res. Center, Light Tower, Heavy Tower | 5031–5036, 5046 | builders | pick mode 4 (placement), then the builder's order |
| 17–23 | **Upgrade** the same seven | 1008, 1029–1033, 5047 | builders | `UPGRADE` by logic id, with a building type (`0x10078f60`) |
| 24 | **Follow me** | 5008 | wingman menu | `FOLLOW`, parameter 50, on the logic id of the unit the player drives ([below](#the-orders-it-gives)) |

The pick modes here are the table's own numbers and not the game's modes, whose Route is 5
([42-selection](../../42-selection/evidence.md)). *Search and capture* is offered only while the
first unit selected is tiny or small, *Upgrade Outpost* never, and the Guard row's pick takes no
click on a building ([41-commander](../../41-commander/evidence.md),
[42-selection](../../42-selection/evidence.md)).

The HQ table holds rows 0–3 and 6–23 (22 rows). The masks are `0x0103e000`
(every robot type), `0x01002000` (transports) and `0x01004000` (builders). The
second table holds Standby, Follow me, Search and capture, Seek and destroy,
Attack, Capture building and Refit (7 rows).

**Build and upgrade rows also need an intact beam** (*read*): the row test
(`0x1007bbb0`) refuses them while `0x10076da0` finds the builder dead, without a
type-30 component, or with that component's value `0x52` at 0 or below.

**The Outpost is the building the files call a hangar** (*read*). The upgrade case for "Upgrade Outpost"
pushes building type `0x80000040`, which `varset.var` calls
`BUILDING_HANGAR` (`iron3d.dll:0x1007baf7`). The other six cases push mine
`…04`, storage `…08`, plant `…10`, institute `…400`, medium tower `0x80100000`
and large tower `0x80200000`.

## The wingman menu from first person

Status: *read*, and *measured*.

**The second table is the wingman menu** (*read*, and *measured*).
`CMD_JAMES_WINGMAN_MENU` (740) — "Activate wingman menu" in `Command.dsc`, bound
to the tilde in `addition.man` and `ui_other.man` — reaches the game command
handler's case `0x100724fe`. In the first-person views, and while the player's
current unit record has its `+0xa2` set, that case calls the wingman selector
(`iron3d.dll:0x1006db40`). The drive switch (`0x10074ff0`,
[40-command-mode](../../40-command-mode/evidence.md#telepresence-mode-2)) sets `+0xa2` when the
player takes a bot below auto-driver level 2. The selector toggles between off
(state 0) and on (state 2), gathering friendly units from a list as it switches
on; a Shift key changes how. While it is on, the first-person panel
(`0x100431a0`) opens the order menu with its flag set (`0x1007a8e0` stores it at
`+4`), and the menu builder (`0x1007aaa0`) then reads the second table for the
selector's units instead of the HQ table. *C01 Mission 3*'s tip, which names
"Stand By" and "Follow Me" as commands to the player's wingman, agrees.

### Opening it and choosing who

**Opening it** (`iron3d.dll:0x100724fe`, *read*). The tilde's command runs the
selector only when the key event is not a release (type 7), the view is in state
1 or 3, the driven unit's record (game `+0xaec`) has `+0xa2` set, and the view
has a selector (`+0x40`).

**Who can be a wingman** (*read*). The selector counts and reads the driven
unit's target list through `0x10091f20` and `0x10091f30`: the list's `+0x14`,
the records it keeps of the unit's **own clan**
([25-sensors](../../25-sensors/evidence.md#the-players-target)). The
rebuild adds a listed contact there when its owner word is the driven unit's
and a record answers for its id (`0x10091de4`). So a wingman is **a unit of the
player's clan on the driven unit's radar**, in the radar's order, which changes as they move
([25-sensors](../../25-sensors/evidence.md#the-order-a-scan-finds-things-in)). The hero
itself is never listed. With no such unit the tilde does nothing.

**The selector's three states** (`0x1006db40`, *read*). The selector keeps a
state at `+8` and the chosen units as a list of their records' `+0x28` at `+0xc`.
The tilde does this:

| state | tilde | then |
|---|---|---|
| 0, off, Shift up | every wingman is chosen (`0x1006dc40`) and the panel opens | 2 |
| 0, off, Shift held (DIK `0x2a` or `0x36`) | the choice is emptied and the panel opens | 1 |
| 1, picking | with at least one chosen, the order menu follows; with none, the panel closes | 2, or 0 |
| 2, ordering | the choice is emptied and the panel closes | 0 |

As it opens and closes, the selector calls its record's `+0x50` object, slot 8
and slot 7: the driven unit's manual controller, which shuts its gun selection
while the menu is up ([below](#a-digit-reaches-the-table-whose-gun-selection-the-menu-shuts)).
**These do not show or hide the lines**: the panel draws a line for every
wingman whatever the state (below).

**Keys** (`0x10070db0`, *read*; the case table *measured*). The key-down handler
([40-command-mode](../../40-command-mode/evidence.md#input)) switches on the virtual-key code through a 127-byte index at `0x10071168`. `'1'`–`'9'`
share one case (`0x100710fa`). In view states 1 and 3 that case goes to the
selector:

- **Picking (state 1):** digit *n* toggles wingman *n* in the choice
  (`0x1006dd00` with *n* − 1). A number past the list does nothing.
- **Ordering (state 2):** digit *n* gives row *n* of the menu (`0x1006df80`).
- Either way the key is taken. In state 0 a digit falls through to the rest of
  the handler.
- Taken here, the key has already reached the unit's own table, whose gun
  selection the open menu shuts ([below](#a-digit-reaches-the-table-whose-gun-selection-the-menu-shuts)).

Escape (`0x1b`) is the tilde while the menu is up: its case sends 740 unless the
top mode is 7 (`0x10070f3f`–`0x10070f86`), after a message box and before the
game menu ([40-command-mode](../../40-command-mode/evidence.md#input)). So
it closes the orders, and a picking with nobody picked; with somebody picked it
goes on to their orders, and a second Escape closes those.

Its case asks the selector's state alone and answers that the key is taken, where
740 tests the view and the driven unit's `+0xa2`. So with the menu left open into
a command view or a building's screen, Escape would do nothing there (*derived*).
openparkan passes the menu over in those, so that Escape leads out (a departure).

### The lines on the panel

**The list the panel draws** (`0x100431a0`, `0x100432f0`, *read*). The panel is
one of the cockpit's widgets and draws every frame unless the top `CState` mode
is 6, a building's screen.

- Each frame it resets 16 line widgets. It fills one per wingman in list order
  with the number *i* + 1, the record, and whether that wingman is chosen
  (`0x1009d970`, `0x1006df50`). It also sets each line's `+0x21` to whether the
  selector is picking (slot 1, `0x1009b700`).
- The count is the driven unit's wingmen now (`0x1006ddb0`, `0x10091f20`), not
  the selector's state.
- **So the lines show whenever the driven unit has a wingman**, with the selector
  off too. Line *i* is placed at (0, 19 *i*) and drawn (`0x1004321c`).

**A line** (`0x1009d990`, *read*) is built left to right with the pen
([35-hud](../../35-hud/evidence/cockpit.md#the-weapons-list)) from its top left:

| piece | primitive | width | shows |
|---|---|---:|---|
| `ending_text` | `0x10099a30`, variant 1 | 5 | |
| `body_text` | `0x10099f60` | 12 | the number, centred |
| a lamp | `0x1009a8f0` | 19 | by the line's look, below |
| the first icon | `0x1009a7a0` | 19 | by the unit's Type |
| the second icon | `0x1009a7a0` | 19 | by the unit's property `0x207` |
| `separator_left_text` | `0x10099c90`, variant 0 | 5 | |
| `ray_emitter` | `0x10099d80` | 10 | by the line's look |
| `ray_body`, the bar | `0x1009a380` | 135 | the unit's name (its record's `+0x44` object, slot 41), centred over a fill of its life percentage (`0x1007e980`) |
| `ray_ending` | `0x10099e70` | 6 | |

- **An icon piece** (`0x1009a7a0`) is square. Its side is the `body_text`
  piece's height, 19. The piece is drawn white and the icon inside it inset by
  2, 15 × 15, in the icon's tint, and the pen moves 19.
- **The icons and their tint** are the commander's unit box's (`0x10077120`,
  [41-commander](../../41-commander/evidence.md#the-box)).

| the line | lamp | emitter | icons' tint | text |
|---|---|---|---|---|
| chosen | green (3) | `_pressed` (2) | as given | white |
| not chosen, picking | yellow2 (2) | `_off` (0) | as given | `#808080` |
| not chosen, otherwise | black (4) | `_off` (0) | halved: (tint >> 1) & `0x7f7f7f`, opaque | `#808080` |

So the line is 230 wide. Its name bar runs from x 89 to 224.

### The menu and its rows

**The menu** (*read*). In state 2 the panel places the order menu at (200, 200)
(`0x1007b1a0`) and builds it for the chosen records with the wingman flag
(`0x1007a8e0`). The builder (`0x1007aaa0`) makes one line per row of the second
table, 19 high from y 50 at x 220 (`0x100670d0` with 0xdc, y, 0x17c, y + 19). It
closes the selector if no chosen unit is left (`0x1007ab59`, `0x1007ada1`).

**The menu's rows** (`0x1007b1e0` with the wingman flag, `0x1009c830`, *read*):

- **No strip.** The flag skips the commander's *Orders* strip (`0x1007b206`).
- **Each row** is placed where the builder put it and drawn with its number.
  Left to right from (220, 50 + 19 *n*):

| piece | primitive | width | shows |
|---|---|---:|---|
| `ending_text` | `0x10099a30`, variant 1 | 5 | |
| `body_text` | `0x10099f60` | 12 | the row's key, *n* + 1, centred |
| `ray_emitter_normal` | `0x10099d80`, variant 1 | 10 | |
| `ray_body`, the bar | `0x1009a380` | 150 | the order's string, centred, with no fill |
| `ray_ending` | `0x10099e70` | 6 | |

- **Enabled or not.** The number and the string are white on an enabled row and
  `#808080` on a disabled one (`0x1009c849`–`0x1009c86d`).
- **Width.** A row is 183 wide and ends at x 403.
- **The commander's rows**, which get no number, are drawn differently:
  `ending_stub` (variant 0), `ray_emitter_normal`, a bar 247 wide that a pressed
  row fills for a second, and `ray_ending`.

A row is **enabled** when both of these tests pass (`0x1007acb4`–`0x1007ad7e`):

- **The target.** A row that needs one (Attack, Capture building) needs the
  driven unit's current target. The target must not be of the player's clan
  (its record's `+0x24` against game `+0xad0`). A row with pick mode 2 (Capture
  building) needs that target to be a building (object type 3).
- **The capturers.** Search and capture and Capture building need every chosen
  record's `+0x30`, its size class ([38-designs](../../38-designs/evidence.md#the-catalogue)),
  to be 1 or 2. Capture building also refuses a building of type
  `0x80000200`.

### In the recording of Mission 01

*Seen*, 960 × 720, 1.5 × the layout:

- **Before any capture** (196–203 s) no line is drawn.
- **From 204 s** a line shows for *TFW-2 Warrior*, and from 205.5 s a second one
  for *MFW-1 Warrior*.
- **Unchosen with the selector off**, both lines are what the table reads: black
  lamps, dim icons, grey names.
- **At 208 s the menu is open.** Both lines are chosen, with green lamps, lit
  emitters, full icons and white names. The seven rows *Standby* … *Refit* stand
  under x 220, 19 apart, their numbers in dark boxes.
- **By 208.5 s an order has been given.** The menu is gone and the lines are
  unchosen again. They stay on screen to the recording's end.
- **Row by row** at the top left: the number box 0–17, the lamp 17–36, the two
  icons to 74, and the name bar from about 90 to 223.
- **The icons' tints.** The second line's icons (*TFW-2*, `+0x30` read as 1) are
  near white. The first line's (*MFW-1*, 3) are green.
- **Disabled rows.** The menu is open again from 228.7 s to 228.9 s, under the
  message box. *Search and capture*, *Attack* and *Capture building* are grey:
  the chosen *MFW-1* is no capturer, and the target, *MFW-1* itself, is of the
  player's clan. *Seek and destroy* and *Refit* are white.

### The orders it gives

**No pick mode is entered from first person** (*read*). Row *n* is given at once
(`0x1006df80`): the row must be enabled (`0x1007a8d0`). The target is **the
driven unit's current target**, sorted into a unit or a building by its object
type. After the order the panel closes, the state goes to 0 and the choice is
emptied (`0x1006e2a9`).

**The orders** (*read*). Each row calls the order dispatcher (`0x10079230`) for
the chosen units with a kind of its own, directly (`0x10078b60`, `0x10078820`,
`0x100789c0`). The dispatcher builds a 316-byte order packet per unit
(`0x1007d000`) and hands it to the unit record's `+0x44` object, slot 3, with
insert mode 3, `INSERT_ORDER_REPLACE`. The packet's fields are the ones script
function 15 sets ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-functions-do)):

| offset | field | default |
|---|---|---|
| +0 | the order | 0 |
| +4 | its parameter | 0 |
| +8 | 2 has the order given again once it is done; no giver sets it ([What an order's `+8` asks](tasks.md#what-an-orders-8-asks)) | 0 |
| +0xc | the target kind | `0x204`, `TARGET_NOT_DEFINED` |
| +0x10 | the target: a logic id, a type mask, or −1 | 0 |
| +0x110 | the task's limit ([A task's limits](tasks.md#a-tasks-limits)) | none |
| +0x12c, +0x130, +0x134 | a script's `fSuccess`, `fSurvive` and `fTime` | 0 |
| +0x138 | its `fIndependence` | 1.0 |

| row | key | kind | order | parameter | target (kind, value) | when |
|---|---|---:|---|---:|---|---|
| Standby | 1 | 1 | `STAYGROUND` 0x15 | 0 | not defined | — |
| Follow me | 2 | 10 | `FOLLOW` 0x16 | 50 | by logic id: the driven unit's (record `+0x34`, `0x1006e1f3`) | — |
| Search and capture | 3 | 3 | `SEARCH` 5 | 0 | by type, `0x8017365e` | every chosen `+0x30` is 1 or 2 |
| Seek and destroy | 4 | 4 | `SEARCH` 5 | 0 | not defined, −1 | — |
| Attack | 5 | 5 | `ATTACK` 3 | 0 | by logic id: the target unit's, else the target building's (`0x10078ce0`) | a target |
| Capture building | 6 | 6 | `SEARCH` 5 | 0 | by logic id: the target building's | a building target, capturers as above |
| Refit | 7 | 8 | `RELOAD` 8 | 0 | not defined | — |

The dispatcher's cases for these kinds are `0x100792ab`, `0x10079506`, `0x10079381`,
`0x100793d7`, `0x10079429`, `0x10079435` and `0x100794aa`, in row order.
Follow me is the only row the HQ executor (`0x1007b740`) has no case for: it is
the wingman's alone.

### The acknowledgement

Status: *read*, and *measured*.

After giving the orders the
dispatcher takes the **last** chosen unit's record `+0x30`, picks a voice
(`0x1008e840`), and plays it through `0x10061ac0` with no speaker, so it queues
([34-progression](../../34-progression/evidence/objectives.md#messages)). There are
three sets (registered `0x1005d3ca`–`0x1005d999`):

- `+0x30` of 1 or 2 takes the `_S` voices;
- 4 or 5 takes the `_B` voices;
- anything else takes the plain ones.

Each set has five voices, `VOICE_ACKNOWLEDGE`, `VOICE_AFFIRMATIVE`,
`VOICE_YES_SIR`, `VOICE_OK` and `VOICE_EXECUTE`. The pick never repeats the last
index (`0x1008e690`). It is the ambient variations'
own picker, a pair of 16-bit words started from the processor's clock
([34-progression](../../34-progression/evidence/sound.md#ambient-sound)): the
voices call it after naming the set (`0x1008e859`, `0x1008e869`, `0x1008e879`). All 15 are bound in
`ui/game_resources.cfg` to `voices.lib` (*measured*).

### A digit reaches the table, whose gun selection the menu shuts

Status: *read*, and *seen*.

Every number key from 0 to 8 has a row on all three shipped tables, `MCMD_SELECT`
on `CICLS_MULTIGUN`: 0 selects every gun and *n* toggles gun *n*
([29-weapons](../../29-weapons/evidence/firing.md#the-button-reaches-the-selected-guns)).

- **The table hears the key first.** The window routine (`iron3d.dll:0x100a0e30`)
  hands every message to `World3D.dll`'s `UpdateManualEventsList`
  (`0x100a0e6a`, through the import thunk `0x100cd18c`), in view states 1, 3 and 6,
  before it asks its listeners (`0x100a0eb8`), the key-down handler among them.
  That export queues the key for the driven unit's table (`World3D.dll:0x10010e90`,
  `0x1001111b`–`0x10011133`) and keeps no answer. Its one gate is the keyboard
  lock `0x100234fc` (`0x10010f04`), which `stdLockKeyboard` sets for a text line
  being typed (`iron3d.dll:0x10044d30`) and nothing on the selector's path does.
  Neither the digit case nor the selector (`0x1006db40`–`0x1006e3e0`) calls
  `stdClearKeyboard`, `ClearManualEventsList` or the lock.
- **But the selector shuts the table's gun selection.** The selector keeps the
  record the cockpit is bound to (`+4`, handed in at `0x10043b79`), and the
  record's `+0x50` is its unit's interface `0x19` (the bind, `0x1007e48e`), the
  manual controller. Opening, to picking or ordering, the selector calls its
  slot 8 with 0 (`0x1006dc25`, `0x1006dbee`), which clears the controller's
  `+0x30` (`World3D.dll:0x1000f07e`). While `+0x30` is clear, an `MCMD_SELECT`
  row of class 2, `CICLS_MULTIGUN`, is passed over: one gun's at `0x10010791`,
  every gun's at `0x10010888`. Either way the row is cleared without acting
  (`0x1001099e` → `0x100109e7`).
- **Closing opens it two frames on.** Closing, by the tilde, Esc or an order,
  the selector calls slot 7 with 0 (`0x1006db83`, `0x1006e2b4`), which sets the
  countdown `+0x34` to 2 (`0x1000f04c`). The controller's message 1 runs the
  update and then counts down, setting `+0x30` again as it reaches 0
  (`0x1000ecd8`–`0x1000ece7`).
- **So no digit selects a gun while the menu is up.** That holds for the digit
  that picks a wingman, for the one that gives an order, and for the 0 the selector
  does not take. A key's row runs in the update after the one that hears it
  ([14-controls](../../14-controls/evidence.md#a-row-that-stays-down)), so the digit that
  closes the menu with its order meets the gate still shut, and so does any digit
  pressed in the same frame. One pressed the next frame selects. The list says so
  as it is drawn: with the selector on, every lamp is black and every row grey
  ([35-hud](../../35-hud/evidence/cockpit.md#the-weapons-list)).
- **A menu the cockpit drops leaves the gate shut** (*derived*). When the
  cockpit is bound to another record, it deletes its selector and makes a new
  one in state 0 (`0x10043b4e`–`0x10043b8a`). The deletion (`0x1006db00`) does
  not call slot 7, so a record bound away from with its menu up keeps its gun
  selection shut until a menu opens and closes on it again.

*Seen*, in the recording of Mission 01. The lamps of the hero's list read the
same either side of both orders:

- the order at 208.0 s, menu open 207.8–208.0 s;
- the one under the message box, menu open 228.7–228.9 s.

The cannon and the laser are lit and the plasma rifle and the missiles black
before and after; while the menu is up, every lamp is black and every row grey.
That agrees, but it does not settle it: the picture does not say which row the
player gave, and only a digit from 1 to 4 would have moved a lamp.

openparkan does this: the play's key goes to the driven unit's table and then
to an open selector (`Play::input_key`), and the selector's opening and closing
shut and re-open the table's gun selection (`Pilot::shut_selects`,
`Pilot::open_selects_soon`). The play keeps one selector, so the menu stays as
it was when the driven unit changes; the game's drop is not followed.

**Not read**: whether the menu's lines take mouse clicks, as the HQ menu's do. String 3044, *"Use the
mouse to click on the item"*, is not tied to either.

## What each package does

Status: *read*.

Each task class answers the same vtable slots. Slot 3 sets the target, 6 starts
the task, 7 is its tick, 12 is its **interrupt priority** and 14 is a debug
label. The numbers quoted are the behaviour constants' compiled defaults
(`Behavior.dll:0x10016250`, bound by name at `0x10016480`; no shipped file
overrides them). They are attached to a task **by their names**. Where their
readers were not traced, that is marked.

### Standby

**Standby — stay ground.** The unit stays where it is. Its interrupt
priority is **0 for every reason** (`0x10031c80`), so nothing it sees makes
the behaviour pull it off station. That fits the tip's "fixed firing point":
**the guns still aim and fire through the unit's own fire control**, which the
task sets to pick its own targets ([The fire control](reactions.md#the-fire-control)).
**It moves nothing.** Its start and every takt ask for fire mode 2 and clear
the walker (`0x10031ca0`, `0x10031d00` → `0x1003c540`; the takt at `0x10031bd0` is
the shutdown task's), emptying its three queues and
giving the wizard no new points
([24-motion](../../24-motion/evidence/driving.md#how-the-ai-drives-a-machine)).

### Route

**Route — go.** It walks to the place at `Go_SpeedPercent` 1.0 of the unit's
speed and ends when it stops there ("We are staying... task over",
`0x1002b670`), or fails if the place is unreachable. It acts only when the
walker is idle. Within 30 of the place it is over; 1.5 counts as arrival
when the order names an object. Both are measured across the ground: the length
they are compared with (`0x1002b7d0`, `0x10020f70`) takes x and y alone.
Otherwise it calls `SetTarget` again. **A go that ends at a place while it is the
unit's only order** (`IBehaviour` slot 4 answers 1, `0x1002b83b`) first gives it
`PATROL` of radius 150 about that place, to the end of its list
(`0x1002b8a8`–`0x1002b8d7`), so a unit sent somewhere and given nothing after
keeps patrolling there
([42-selection](../../42-selection/evidence.md#spreading-a-group)).
"Unreachable" is that call's refusal: out of the map, no areal map, or no
global path
([24-motion](../../24-motion/evidence/driving.md#how-the-ai-drives-a-machine)).
The go task will not be
interrupted by reasons 0–2 or 5, which are fights, only 3, a refit, and 4
(`0x1002b390`, [Between orders](reactions.md#between-orders)).
**The Route row does chain waypoints** (*read*, in
[42-selection](../../42-selection/evidence.md#an-order-row-leaves-a-pick-open)).
The dispatcher's case for Route (`iron3d.dll:0x10079230`) first empties the
unit record's list of points (`+0xc0`, 8-byte x/y records, `0x1007c0a0`),
then gives one `GO` to the picked place, replacing. The unit record's
constructor (`0x10074af0`) builds that list. The Guard row's pick
(`0x10079f40`) gives a `PATROL` of radius 300, replacing, on one of two units
the record names or on the list's *first* point, and empties the list. The
list **is** filled: a place clicked in the Route or the Guard pick joins every
selected unit's list (click kinds 12 and 8), and the Route pick
(`0x10079750`) then gives the pending unit a `GO` to each point in turn, the
first replacing its queue and the rest appending. The go task holds one place
and the queue the rest.

### Seek and destroy

**Seek and destroy — search, no target.** `SetTarget` (`0x10030110`) sets
the task's enemy mode for a target of `0x204`. Each plan picks **the nearest
hostile warrior, builder or transport the clan knows of, within 3,000**, and
walks to where it was last seen ([Where a search looks](tasks.md#where-a-search-looks)). The task does not attack anything
itself: its interrupt priority lets an engagement through at 1 (`0x10030027`),
so the behaviour's own radar engagement ([Between orders](reactions.md#between-orders))
does the fighting on the way. It never ends on its own; with no enemy known it
roams the map.

### Search and capture

**Search and capture — search by building type.** A unit of size class ≤ 2 —
tiny or small, which includes every hero — or `SetTarget` fails
(`0x100301a9`). Each plan picks **the nearest building the clan knows of that
is not its own**, by these rules (`0x100306f0`):
- **Types:** the mask `0x8017365e` holds every building type but three — the
  power mast (`0x80000080`), the little teleport (`0x80000100`) and the heavy
  tower (`0x80200000`) — and the plan skips main teleports and bridges as well
  (`0x10030859`). *Measured:* every type it can pick has a pod on every model
  but the ruins, which have none; the heavy towers have pods, so only an
  explicit Capture building takes one.
- **Whose:** any clan but the unit's own — enemy, neutral or ally alike
  (`0x100308d0`).
- **Distance:** across the ground, and **a generator counts at half its
  distance** (`0x100308ac`), so a capturer prefers a generator up to twice as
  far as anything else.
- **Not while it is going up:** a building in its construction-sphere phase is
  skipped (`0x10015260`, variable `0x202`).
- **Nothing else:** no test of what the building is worth, of who defends it,
  or of whether another unit is already on its way.

It walks to the building's pod at the unit's speed × `Go_SpeedPercent`
(`0x1003094c`). A **flying** capturer first lands at the nearest walkable
corner of the building's ground contour, then walks to the pod: the contour
is the `.bas` outer ring, and a corner is walkable on an areal whose first
flag word is set ([The capture, tick by tick](tasks.md#the-capture-tick-by-tick)). If the walk to
the pod is refused — a ruin has no pod — the plan falls through to roaming,
and the next plan picks the same building again, so a capturer can hang about
a ruin (*derived*). When the
building turns the unit's own clan the task logs "Building [..] captured"
(`0x10030474`) and, being a search by type, **plans the next one** at once
(`0x100304b9`): it does not end, and the code read gives it no escape — it
walks out of the building towards its next target ([The escape](tasks.md#the-escape)).
- **Rescan:** every 3 s plus up to 3 s, against 15 plus up to 15 s in the other
  modes (`0x100301b2`, `0x1003011b`); a plan also runs whenever the unit stops.
  The timer is only looked at while no building is picked: with one picked
  and still another clan's, the takt goes straight to the walker
  (`0x10030352`).
- **No fighting on the way:** its interrupt priority is 0 for engagements
  (reasons 0–2 and 5). It goes for a refit as other tasks do, but where it wants charge alone and
  has over 0.3 of it ([reactions.md](reactions.md#a-captures-gate-for-a-refit)).

### Capture building

**Capture building — search on one building.** The same class with the picked
building's logic id, under the same size rule, and `SetTarget` also refuses
one of the unit's own clan or a main teleport. It ends — successfully — when
the building is the unit's clan's (`0x100304a4`: the single-target flag
`+0x60` that `SetTarget` sets for a logic id). A mission script's
`ORDER_ROBOT_CAPTURE` by logic id takes the same path. With the task gone
and the unit standing in the building, **the unit takt gives it the escape**
([The escape](tasks.md#the-escape)).

### Guard

**Guard — patrol.** Pick a unit, a building or a place (`0x1002d520`). The
patrol task walks a loop of random points around it and draws a fresh loop
on a timer (`0x1002dd90`), the timer only while `Behavior.ini`'s
`DeterminMode` is 0 (`0x1002d900`); [The patrol, tick by tick](tasks.md#the-patrol-tick-by-tick)
has it whole. The compiled defaults by target, read where `SetTarget`
(`0x1002d520`) and the start (`0x1002d7c0`) take them:

| guarding | radius | new loop every | speed |
|---|---:|---|---:|
| a unit | 60 | 5 + up to 10 s | 1.0 |
| a building | 30 | 60 + up to 60 s | 80 |
| a place | 60 | 20 + up to 10 s | 0.8 |

**A building's loop keeps the 30 whatever radius the order gives**: its points are the contour's,
pushed out by the constant ([The loop of points](tasks.md#the-loop-of-points-0x1002dd90)).

**The building's 80 changes nothing a 1.0 would not** (*read*). A walk is
asked for at the unit's speed (`+0x5fc`) × the task's figure, and
`MWalker::SetTarget` (`0x1003bad0`) holds the request
([How a walk's speed is held](#how-a-walks-speed-is-held)):
- no more than the unit's speed × `Movement_SpeedPercent` (1) ×
  `Speed_MaximumFactor`, the difficulty block's 1;
- no more than `Movement_MaxSpeed`, 600;
- no less than the unit's second figure × `Movement_MinSpeedPercent` (1);
- no less than 2.

The unit's takt copies the same control record into both `+0x5fc` and the
`+0x614` the cap reads (`0x1001bbe0`). So 80 × the speed is cut to the unit's
full speed, exactly what a unit guard's 1.0 gets.
Whether 80 was meant as 0.8 cannot be told from the code; in play it is full
speed.

**`Patrol_Attack_Range` (400) is never read** (*read*, as a search). The
constants block is reached only through two getters (`0x10014650`,
`0x10014660`, 83 calls), and following each result finds reads of 34 of its
fields, every other patrol constant among them, but none of `+0x30`.
`Build_BuildDistance` (`+0x3c`) is unread the same way. The range at which
a guard fights is the fire control's 500
([The fire control](reactions.md#the-fire-control)). The 400 a call for help uses
is a separate constant ([Between orders](reactions.md#between-orders)).

**A small unit told to guard a building of another clan captures it first**
(`0x1002d92a`–`0x1002db7f`, *read*), any clan but its own, an ally's too. The patrol starts as any other,
drawing its loop and setting off along it, and **every takt** of it asks two things: whether the unit is of
size class 2 or less (its variable `0x201`), and whether the building's clan is not its own. So it is also
what a small guard does whose own building is taken: it goes to take it back. Then the
patrol ends, whatever else holds, and **where it is the unit's only order** (`IBehaviour` slot 4, the
list's length, is 1: `0x1002d993`–`0x1002d999`) it first gives the unit three more, to the end of its list:

1. `SEARCH` on the building by its logic id, parameter 0: [Capture building](#capture-building);
2. `LEAVE`, away from it, parameter 100, which nothing reads;
3. `PATROL` of it again, the radius it had as the parameter.

With other orders waiting it gives none, and the next of them starts. The three are given as any order is,
through `AddOrder` ([34-progression](../../34-progression/evidence/missions.md#what-refuses-a-living-unit-its-order)). A main teleport, which the search
refuses, is walked away from and guarded again, over and over (*derived*).

*Measured*: of the 75 patrols the scripts give by logic id, 14 are of a building their problem is to protect
(function 29), 32 of the unit sent to capture one, and 29 of a figure written out in the script's `Init`. Of the
29, four are of a unit, one of a figure not yet set, and 24 of a building: 20 of the unit's own clan's, one of a
building the mission does not place, and **three, `c4m2e1`'s, of another clan's**. Of the 20, five are given to
small units, on C01 M03 (16), C02 M04 (11) and C03 M04 (18, 19, 20): those would take their building back.

On *The Dead City* (C04 M02) the three tell units 2, 3 and 4 of `Enm1` to guard `sinst01`, the Small Research
Center, which is its ally `Enm2`'s. The mission places 2 and 4, two small flyers (`42sfly1`, size class 2) some
90 m from its pod, and no 3. So the two begin by taking it from their own ally. *Measured* on openparkan's engine,
on hard with the hero idle, they set off for its nearest corner at once and it is `Enm1`'s 27 s in
(`c04_m02s_two_guards_take_their_allys_research_centre_as_the_mission_opens`). *Not seen*: both clans are red on
the player's map in the let's play's Part 9, and its player's own flyer has the centre by about 3:10 of the video.

### Refit

**Refit — reload.** `M_Task_Reload` walks to a ground-level dock and waits
until life, charge and ammunition are at 98%
([27-ownership](../../27-ownership/)). `ORDER_ROBOT_REPARE` builds the same
task, and it has a giver besides a script's order and the unit's own
decision: an AI clan's problem, as it is retired, gives every robot it held
order 9, replacing whatever the unit was doing (`ai.dll:0x10003e80`, the 9
at `0x10003ecd`, its target `0x204`, a building's negative id passed over at
`0x10003ea3`;
[15-behaviour](../../15-behaviour/evidence/planner.md#what-ends-a-problem)).
**With no dock it fails at once** (`0x1002e800`). The start asks
`0x10023b60` for a building: an Outpost, factory or generator of the clan or
an ally, the one whose first ground-level dock the walker's own search costs
least to reach ([27-ownership](../../27-ownership/evidence.md#which-dock-a-refit-picks)).
When the answer is −1, a walking unit
logs "No Where to reX..." and the task fails. A flying unit first tries a
second pick from where it is (task slot 15), by distance alone. If that is also −1, it logs
"No Where to reX(for flyeing)..." and fails.

### Follow me

**Follow me — follow.** It keeps near the logic id it is given, within a
radius taken from the order's parameter (`0x1002ad80`, "FollowRadius").
- **The radius is 20 unless the parameter lies strictly between 20 and 30**
  (`0x1002adab`). So the menu's 50 gives 20 — *read*.
- **Each takt** (`0x1002ae20`) finds the leader through the system areal map.
  The task fails once the leader is gone or on another clan. It measures when
  the walker is idle or its check timer (`+0x60`) fires.
- **It picks a new place** when the leader is more than radius + 20 away,
  or more than radius + 10 above or below (`0x1002aed7`). It does the same
  when close but `MBehaviour` `+0x140` is not −1: its walker's place is a vertex of a
  building ([24-motion](../../24-motion/evidence/driving.md#how-a-units-place-comes-onto-a-building)).
- **The two timers** (*read* 2026-12-13, set in the task's constructor,
  `0x10033cf9`–`0x10033d1d`): a busy follower measures every **5 to 6 s**, and keeps to a
  spot it has picked for **7 to 9 s**. Near its leader the second is zeroed
  (`0x1002af2a`), so it may pick at once when next left behind, and its walk is let be.
  *Measured on openparkan's engine*: Mission 01's two flyers, left 130 m behind, are
  within 27 m of the hero 20 s on, in each of 10 draws, and stay within 43.
- **Picking is gated** by a second timer (`+0x68`). It tries up to 77 random
  spots in the square ±radius about the leader, at the leader's height + 5
  (`0x1002b067`). It hands the first that `SetTarget` accepts over at the
  unit's full speed (`+0x5fc`, no percentage), the same near or far.
  `SetTarget` (`0x1002b059`) accepts a spot only on a walkable areal, or
  any for a flyer, and only once the global path to it is found: it answers
  1 when the path does (`0x1003bfdf`), 0 otherwise
  ([24-motion](../../24-motion/evidence/routes.md#the-global-path)). Near a
  bridge most spots about a leader on it lie over the canyon, and are
  refused.
- **When the leader stops**, the follower walks out its last trajectory to
  that spot and stays there.

### Attack

**Attack.** `M_Task_Attack` on a logic id. It cancels when the unit has no
weapon, takes the nearest target when given none (`0x10026fd0`), and ends
when the target is dead ("mission accomplished", `0x10027250`). In between it
picks a point 50–100 short of the target and up to 80 to either side, walks
there, and picks again on a timer. Within 200 it walks at 0.7–1.0 of its
speed, re-picking every 8–16 s; beyond 200 it closes at full speed, re-picking
every 8–16 s as well. [The attack, tick by tick](tasks.md#the-attack-tick-by-tick)
has the details, and which of its named constants are dead.

### Search minerals

**Search minerals — search by type `0x10001000`.** The minerals mode picks
**the nearest mineral lode not yet found** (a lode's `+0xc` is 0,
`0x1003075d`), from the whole map's list, not from what the clan has seen. It
walks there; within 10 m it marks the lode found for everyone, logs "Resource
Found" (`0x10030535`) and ends. **The lodes come from the mission file**
([Mineral lodes](tasks.md#mineral-lodes)), and
[The minerals search, tick by tick](#the-minerals-search-tick-by-tick) is each tick of it.

#### The minerals search, tick by tick

Status: *read*.

It is the capture's task (vtable `0x10059cf8`) with another flag set, and shares
its slots.

- **What makes it one** (slot 3, `0x10030110`): bit `0x10000000` of the type, tested
  before the building bit `0x80000000`. It sets `+0x58`, asks nothing of the unit's size, and
  leaves the timer at 15 s and up to 15 more. A type with neither bit is refused.
- **The plan** (slot 15, `0x1003070e`–`0x100307ea`) walks the areal map's lodes (slots 25 and
  26), keeps the number of the nearest one not found across the ground at `+0x70`, the first
  of equals, and walks to it at the unit's speed × `Go_SpeedPercent`. With none left it goes on to
  the random point any search with nothing to go for takes, never to the capturer's retreat, which
  asks for `+0x5c` (`0x10030af5`).
- **Each tick** (slot 7, `0x10030300`):
  - its lode found meanwhile, by whomever: it plans the next (`0x100303a5`);
  - no lode picked: the timer plans again (`0x100303c9`);
  - its walker busy: nothing;
  - its walker idle: a flyer the first time only sets `+0x7c` and plans the same walk again
    (`0x10030412`); after that, more than 10 from the lode across the ground it plans again,
    and within 10 it has found it.
- **Finding it** (`0x10030556`–`0x10030624`) writes the lode back with its found word 1 and
  sends the behaviour's notice **2**, with the lode's place, before it ends. The clan's script runs
  `Mech_Mineral_Found`, which has no body in any of the 58 (*measured*; the control,
  `Hero_Teleported`, has one in 7). The game's callback (`iron3d.dll:0x1007e861`) puts string
  2102, *"Minerals found..."*, in the messages as the System's, and plays `VOICE_MINE_FOUND`,
  with `_S` or `_B` by the unit's size. Nothing on the way asks whose unit it is, but in a
  network game, where another player's record is given no callback (`0x100758dc`).
- **What may pull it off** (slot 12, `0x10030000`): no engagement and no hit, which it answers 0;
  a refit as any task lets one.

### Transport minerals, Build, Upgrade

**Transport minerals, Build, Upgrade.** These are the transport, build and
upgrade tasks; [32-builder](../../32-builder/) covers what they do.

### How a walk's speed is held

Status: *read*.

A task asks its walker for a speed, the unit's speed (`+0x5fc`) × the task's
figure. `MWalker::SetTarget` (`Behavior.dll:0x1003bad0`, at `0x1003be4f`) then
holds it:

```
speed = min(speed, top × Movement_SpeedPercent × Speed_MaximumFactor)
speed = min(speed, Movement_MaxSpeed)                     # 600
speed = max(speed, low × Movement_MinSpeedPercent)
speed = max(speed, 2)
```

`top` is `+0x614` and `low` is `+0x618`. The unit takt copies one control
record (IControl query `0x12`) into both `+0x5fc`..`+0x610` and
`+0x614`..`+0x628` (`0x1001bbe0`), so `top` is the same speed the task
multiplied: record `+0x1c`, and `low` is its `+0x10`. `Movement_SpeedPercent`
and `Movement_MinSpeedPercent` are 1. `Speed_MaximumFactor` is the difficulty
block's, and every behaviour holds the block's default, 1: `diff_slow.var`'s 0.7
is never loaded
([26-damage](../../26-damage/evidence/life.md#the-difficulty-block-every-behaviour-holds)).
**A figure above 1 is therefore the same as 1**, and every task's walk is capped
at the unit's own speed.

**Not read**: what the factory's object slot 47 does with a new bot's logic id
(`Behavior.dll:0x1002ab02`).

## Who may run which

Status: *measured*, and *read*.

A unit's **Type** picks its behaviour profile. `Behavior.dll:0x10008a80`
switches on the unit's Type (`MBehaviour+0xafc`) and loads that profile from
`behpsp.res`. Each robot profile's own `Type` variable is its `varset.var`
robot type:

| Type | varset.var | profile | placed from folder |
|---|---|---|---|
| `0x01002000` | `ROBOT_TRANSPORT` | `prof_trn.var` | `TRANSPRT` (11) |
| `0x01004000` | `ROBOT_BUILDER` | `prof_bld.var` | `BUILDER` (17) |
| `0x01008000` | `ROBOT_BATTLEUNIT` | `prof_war.var` | `BATTLE` (187), `AutoDEMO` (4) |
| `0x01010000` | `ROBOT_HQ` | `prof_hq.var` | `HQ` (8), and 3 in `BATTLE` |
| `0x01020000` | `ROBOT_HERO` | `prof_hero.var` | `HERO` (37) |
| `0x20000000` | `CLASS_ANIMAL` | `prof_animal.var` | `ANIMAL` (29) |
| `0x01001000` | — | `prof_exp.var` | never placed; the binary never names the file |

So a placed unit's role is its mission `Type` property, which follows its
`UNITS/UNITS` folder on 293 of 296. Buildings' profiles all carry
`0x7fffffff`. `prof_universal.var` is never named either: 15 of the 19
`prof_*.var` are loaded.

### The task flags, which nothing reads

**Each profile carries fourteen task flags** (`MBehaviour+0x834`–`+0x868`,
bound at `0x10022e20`):

| profile | Stop | Go | Attack | Search | Patrol | Reload | Repare | Transport | Build | RandomGo | Charge | Mine | Construct | Research |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| war, trn, hq, hero, animal, universal | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| bld | 1 | 1 | 0 | 0 | 0 | 1 | 1 | 0 | 1 | 1 | 0 | 0 | 0 | 0 |
| exp | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 1 | 1 | 1 | 1 | 1 |
| generator | 1 | | | | | | | | | | 1 | | | |
| mine | 1 | | | | | | | | | | | 1 | | |
| plant | 1 | | | | | | | | | | | | 1 | |
| every other building | 1 | | | | | | | | | | | | | |

**Nothing reads these flags** (*read*, as a search with controls):
- **By offset.** The displacements `+0x834`–`+0x868` appear on no base register
  but the stack in `Behavior.dll`, `iron3d.dll` and `ai.dll`, nor does the `+0x820`
  block base outside its binder (`0x1000a2a0`) and getter (`0x10014680`). All 17
  calls of the getter read the ore and power fields at `+0x54`–`+0x68`
  ([26-damage](../../26-damage/)).
- **By id.** The behaviour's variable getter (`0x1000a490`) returns no address
  in the block for any id.
- **By name.** No file in the install but `Behavior.dll`, which binds them, and
  `behpsp.res`, which sets them, names a `Task_*` flag (*measured*).

So a builder's 0 for Attack describes the design, and nothing enforces it. The
four medium builders that carry a gun engage like anyone else: the engagement
inserts an attack whatever the profile says, and the attack task cancels only
for want of a weapon (*derived*), which an attack made from an order is not even
asked ([tasks.md](tasks.md#the-attack-tick-by-tick)). What does gate packages, as read:

- the menu masks (transports alone get Transport minerals; builders alone get
  building);
- the size rule on the two capture packages;
- the attack task's "weapon absent" cancel, but for an attack an order gave.

## Which objects run a behaviour

Status: *read*.

`MBehaviour::takt` (`0x10004c40`) runs for every object that has a behaviour,
of every clan, in the same order:

1. the default order and killed-flag bookkeeping, the live limits and the
   building's place tick (`0x10018ac0`);
2. **then it returns for a neutral clan** (type 3, `0x10005070`): a neutral
   object runs no radar module, no unit or building takt and no fire control. A
   neutral unit takes no order through its stack, and a neutral building's guns
   never fire;
3. the radar module (`0x100234e0`);
4. a building's takt (`+0xe4`), or, with flag `0x10`, a unit's (`+0xe0`),
   which runs the task stack and, every so often, the refit and engagement
   checks;
5. with flag `0x40`, unless the current task is order 18's construction sphere,
   the fire control (`0x10023ff0`).

**Every behaviour starts with flags `0x10`, `0x20` and `0x40` on**: the
constructor ORs `0xff8` into its flags (`0x10003c95`). An object that answers
no interface `0x201`, its machine at `+0x70` — a building — has `0x10` and
`0x20` taken off again as its behaviour attaches (`0x10005d59`), and keeps
`0x40`. Otherwise only the wizard turns them off, for a unit the player takes
([The escape](tasks.md#the-escape)). So in single player **every enemy unit
thinks as the player's own do**, and a building of a non-neutral clan aims and
fires its guns through the same fire control. The radar module lists no
buildings among its contacts ([25-sensors](../../25-sensors/)), so that fire
control shoots only at units.

### With no order, and shut down

- **With no order**, a unit's stack answers with its embedded task, a
  `Task_Stop` (vtable `0x100596ac`, made at `0x1000fa00`): fire mode 2, the
  default score within 500, and the base priority with its 1000 limit. **An
  idle unit engages whatever hostile unit comes within 500**, and its attack
  may take it 1000 from where it stood. A new warbot's escape ends that way
  ([36-factory](../../36-factory/)). **Its start and its takt each clear the
  walker** (`0x10031db0`, `0x10031e10`, each asking the fire control for mode 2
  and then calling `0x1003c540`, which leaves a walk out of a hole running; the
  takt answers 0, which an embedded task's caller ignores): a unit whose last
  task ends holds where it is, and does not walk out the walk that task gave it.
- **Shut down** (order 19, vtable `0x10059eec`): its start resets the fight
  module and asks for fire mode 0; its takt asks again and clears the walker;
  its priority is 0 for every reason, retaliation included
  (`0x10031b10`). A shut-down unit neither moves, aims, fires nor answers fire.

## How the missions use them

Status: *measured*.

The calls of the 58 shipped scripts name an order 335 times. **321 of them give it**, 236
through `fn15`, to one unit, and 85 through `fn28`, to a group. The other 14 are
`fn50(ORDER_ROBOT_CAPTURE)`, which asks for a unit that has the order:

| order | given | by `fn15`, `fn28` | scripts |
|---|---:|---:|---:|
| `PATROL` | 133 | 72, 61 | 24 |
| `ATTACK` | 70 | 46, 24 | 15 |
| `CAPTURE` | 34 | 34, 0 | 14 |
| `GO` | 34 | 34, 0 | 4 |
| `SHUTDOWN` | 27 | 27, 0 | 11 |
| `BUILDING_CONSTRUCT` | 9 | 9, 0 | 9 |
| `TRANSPORT` | 4 | 4, 0 | 4 |
| `BUILD` | 3 | 3, 0 | 2 |
| `SEARCH` | 3 | 3, 0 | 3 |
| `STOP` | 2 | 2, 0 | 2 |
| `BUILDING_MINE`, `UPGRADE` | 1 each | 1, 0 | 1 |

`REPARE`, `LEAVE`, `STAYGROUND`, `RELOAD`, `FOLLOW`, `RANDOMGO`, `GETONBOARD` and
`BUILDING_CHARGE` are never named: the last has no task at all. The count is of the
arguments of calls alone. A statement's trailer is a formula's index
([15-behaviour](../../15-behaviour/evidence/scripts.md#a-statement)), and read as a variable
it adds orders no script names. Patrols are by logic id 75 times and by place 58, and
every capture is by logic id.

### What Mission 01 gives the AI

Status: *measured*.

- **The wingmen the hero can take.** The neutral clan `Ntrl` owns two bots:
  - `tut1_mf1.dat`, on `r_m_02`, a flying chassis of size class 3. It is
    **too big to capture**: Search and capture refuses it (`0x100301a9`).
  - `helic.dat`, on `r_t_02`, flying, size class 1. It **may capture**.

  The hostile `tut1_e1.dat` is `r_t_01`, walking, class 1.
- **Nothing to capture or dock at.** The mission's only buildings are the
  player's two halves of `m_bridge.dat`, and they have no pod and no dock.
  A capture skips bridges anyway (`0x10030859`). *Derived* from that:
  - Search and capture finds nothing and roams.
  - Capture building has no target.
  - A Refit fails at its start with "No Where to reX(for flyeing)...", since
    both wingmen fly.
  - Seek and destroy can pick only `tut1_e1`, the one unit of a clan hostile
    to the player (the other units are the neutral `Trgt` dummies), once the
    clan's areal map holds it within 3,000.
