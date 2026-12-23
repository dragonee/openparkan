# Save games — `.sav`

`SAVE/` holds seven slots: the six of the game menu's save page, all filled in
this installation, from 20 KB to 106 KB, and a seventh that is the quick
save's, empty here. A `saveslots.cfg` beside them indexes them
([below](#saveslotscfg-and-the-seven-slots--read-and-measured)).

**A save is a fixed sequence of sections, and all six parse to the last
byte.** Most of the bytes inside the sections are the classes' own memory —
string fields whose tails were never zeroed, so `LFW-7 Warrior` is followed
by `0f 00 00` rather than a terminator, and a few words of stack — which is
why the file looked like a heap dump for so long. But the order is fixed, and
every section either says how long it is or takes its count from a place the
reader can reach. The sequence below was *read* from the writer
(`iron3d.dll:0x100a1590`) and its loader (`iron3d.dll:0x100a2bd0`), and
*measured* against the six saves: `openparkan.save.read(path, game)` walks
all six to their final byte.

## The header — *read* and *measured*

```
char[4]   "SLOT"
uint8     version, 1 everywhere
uint8     difficulty: 0 EASY, 1 MEDIUM, 2 HARD
int32     length of the mission path
char      path[length]     'missions/campaign/campaign.05/mission.01/'
```

The writer emits it field for field through one primitive, `0x100b4b34`,
`fwrite(ptr, size, count, file)`; `mov dword ptr [esp + 0x4c], 0x544f4c53` at
`0x100a1637` is the only place `SLOT` is written, and `0x100a2ced` in the
loader compares against it.

**The version is a real version.** The loader reads each clan's leading word
(below) only when that byte is at least 1 (`0x100a30d8`), so a version-0 save
simply lacks it.

**The second byte is the difficulty, not campaign against single.** The writer
takes it from the settings object's `+0x150` (`0x100a1663`), the loader writes
it back there (`0x100a2d42`), and the level ratio at `iron3d.dll:0x10076010`
reads that same field as `EASY`, `MEDIUM` or `HARD`. Five saves hold 0 and the
one skirmish holds 1; an earlier draft read the correlation as the meaning.
The path's own directory is what says campaign or single.

## The sections — *read*, *measured* 6 of 6

```
header
int32     size, then the world                     World3D.dll, below
int32     clan count
int32     objective count, then per objective
              char[255] text, int32 state, int32 exempt
per clan  int32 the units the clan has named (version >= 1)
          int32 x minds    the clan's mind list: a logical id or -1
int32     count, then 24-byte records: the mineral lodes
int32     count, then per unit design
              uint32 0xF0F1, uint32 Type, 112-byte components depth first
int32     1, int32 id, int32 id                     the interface's, below
int32     clan count again
per clan  int32 size, then the clan's AI state     ai.dll, below
```

**The one count the file does not carry is a mind list's length.** The writer
loops over the clan record's `+0x20`, which is the clan's `minds` word from
`data.tma` ([04-missions.md](04-missions.md)), and writes no count; the loader
does the same. So the world can be read from the save alone, and everything
after it needs the mission. With it, all six saves end exactly: 216 objects,
12 objectives, 4 designs and 20 AI states.

What each section is:

| section | who writes it | what it holds |
|---|---|---|
| world | `World3D.dll`'s queue, slot 22 (`0x10009a90`) | every game object, below |
| objectives | `iron3d.dll:0x1006b180` | text, a state the script sets — 1 complete, −1 failed, 0 open — and a word that exempts the objective from the mission's completion test (`0x1006b130`) |
| clan word | `0x100a1770`, the clan record's `+0x10` | how many units the clan has named, 1 to 57 ([below](#the-clan-word-and-the-mind-lists--read-and-measured)) |
| mind list | the SuperAI's slot 17 per entry | a unit's logical id or −1, one per mind ([below](#the-clan-word-and-the-mind-lists--read-and-measured)) |
| 24-byte records | the level's `+0x700` member, `0x10081990` | the mineral lodes: none in four saves, 2 and 4 in two ([below](#the-mineral-lodes--read-and-measured)) |
| unit designs | `0x100569b0`, recursive | a whole `.dat` assembly in the `.dat`'s own layout ([07-objects.md](07-objects.md)): the 108-byte body, the child count, the children |
| `1, id, id` | `iron3d.dll:0x10063130`, the interface's `CState` at the game's `+0x20` | a 1, then the logical ids of the unit and of the building of the mode stack's first mode-1 record — the bot the hero boarded from foot — or −1; `1, -1, -1` in all six ([Loading](#loading--read-and-seen)) |
| AI state | `ai.dll` SuperAI slot 19, `0x100020f0` | the clan script's state, below |

**An earlier draft said the body was length-prefixed blobs throughout**, from
walking `(int32 length, bytes)` twice before it failed. Only the world is
such a blob, and so is each clan's AI state at the end. The walk's "second
blob" was the clan count read as a length — `02 00 00 00`, taking two bytes of
the objective count with it — and the next "length" it rejected ran into the
first objective's text.

## The world — *read* and *measured*

The world is what `World3D.dll`'s object queue hands the writer from its slot
22: a 48-byte header — a 1, the queue's game time (`0x10032a38`, the value
`SetGameTime` sets), then ten words of stack — and one record per object,
parent before child (`0x10009bc0`). The walk starts at the tree's root
(`0x10009ad3`, `0x10009b51`), and then takes every object of class 4 in the
queue's own list of them that has no parent, each as a root of its own
(`0x10009b56`–`0x10009b97`): a hero aboard a bot, whom boarding took out of the
tree ([39-boarding.md](39-boarding.md#boarding--read)), is saved with parent 0 and
slot −1. A unit whose owner word reads `0xfffe` is not saved (`0x10009be7`–`0x10009c1c`).

```
uint32    id              top byte a class, the rest a serial
char[128] archive         'objects.rlb', or empty
char[128] member          'fr_l_gener', 'DATA\MAPS\KM_14\land'
int32     parent's id     0 for none
int32     parent's slot   -1 for none
uint32    bytes after this 276-byte head
int32     property 0x803 of an object whose type slot answers 3, else 0
uint32    n, then n chunk sizes, then the chunks
```

The archive and member names come from `World3D.dll`'s two name tables,
3000 × 128 bytes each, indexed by the id's low word. The 128-byte archive
field is what the reference scan below called the *wide* record.

**The id's top byte is the `objects.rlb` tag of the member it names**
(*measured*, 184 of 184 model objects):

| top byte | tag | what | objects |
|---|---|---|---:|
| `0x13` | `FORT` | a building | 40 |
| `0x14` | `BTLU` | a unit or creature | 60 |
| `0x19` | `BULL` | a round in flight | 47 |
| `0x1a` | `STAT` | scenery | 37 |
| `0x11` | — | the landscape, no chunks | 6 |
| `0x17` | — | the sky, one 4-byte chunk | 6 |
| `0x1b` | — | a research tree, 3 chunks | 20 |

**The chunks are the object's owners' own state.** The queue asks the object
for them through its slot 17 — `AniMesh.dll:0x10001c20` for every model — and
chunk 0 is a byte per owner saying how many chunks that owner wrote, in a
fixed order, absent owners skipped:

| owner | kept at | chunks it writes |
|---|---|---|
| the part list | `AniMesh` object `+0x6e4` | 1 if the object has parts, else 0 |
| the model | `+0x188`, from `AniMesh.dll:0x10016a70` | 1: the object's scale |
| the control system | `+0x18c`, from `Control.dll!LoadControlSystem` | 1: the placement, below |
| the wizard | `+0x194`, from `Wizard.dll!CreateWizard` | 2 |
| the behaviour | `+0x190`, from `Behavior.dll!CreateBehaviour` | 4 |

Units hold `01 01 01 02 04` or, without parts, `00 01 01 02 04`; scenery and
rounds `00 01 01`. The load side reads the bytes back the same way
(`AniMesh.dll:0x10001d60`, slot 18). Every unit, scenery piece and round holds
exactly 1 plus the sum of those bytes; **all 40 buildings hold one chunk more,
of 4 bytes**, which no owner in the table accounts for (*measured*).

**That chunk is the building's object state** (*read*, and *measured*).
`CBuilding`'s own slot 17 (`Terrain.dll:0x100586a0`) passes the call to its agent
and appends a chunk of its own, the address of its `+0xb8` (`0x100588e8`) — the
object state [04-missions.md](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)
reads, 1 by construction and 2 where the mission's start flag is set — which
`SetObjectState` takes back from the last chunk (`0x10058993`). It is 1 on 39 of
the 40 and 2 on one, a bridge whose other half holds 1. The three ruins hold ten
chunks where the other buildings hold eleven: their chunk 0 counts no part list.

**The sky's one chunk is where it stands in its day cycle** (*read*, and
*measured*). `CAtmosphere`'s slot 17 (`Terrain.dll:0x10070480`) writes the time
since its epoch, `+0x144`, modulo the whole cycle, `+0x150`, in milliseconds
(`0x100704ab`–`0x100704c5`), and the world's load hands it back through slot 18
(`World3D.dll:0x1000a0a6`), `CAtmosphere::SetObjectState` (`0x10070520`), which
sets the clock's start offset `+0x14c` from it
([10-sky.md](10-sky.md#where-the-clock-starts)). So a load puts the sky back where
it was. The six hold 86,293 to 728,695 ms, each below its mission's cycle of
900,000 or 1,200,000.

**A research tree's three chunks are its researched items, every item's
progress and its clan** (*read*, and *measured*). The tree object hands the call
to its reader (`MisLoad.dll:0x10002850`), whose slot 25 (`0x100034b0`) writes the
index of every item with the researched bit, two bytes each; every item's
progress, the float at its `+0x38`, four bytes each; and two words, 0 and the
reader's `+8` (slot 24, `0x10001430`). Over the 20 trees: the list holds every
item its file grants, 20 of 20, and on 17 exactly those, as nothing has been
researched since; the progress is 368 words, one an item; and the last word runs
0 to *n* − 1 down each save, its clans' order — six trees for
Campaign 3 Mission 02's six clans, three for *single.02*'s three.

### The 450-byte record was three chunks

The records the reference scan measured as "450 bytes plus a multiple of 8"
are scenery and rounds: a 276-byte head, the chunk table, a 3-byte chunk 0, a
12-byte scale and a **143-byte control chunk that grows in 8-byte steps**:

| control chunk | scenery | rounds |
|---:|---:|---:|
| 143 | 33 | 1 |
| 151 | 4 | 27 |
| 159 | 0 | 5 |
| 167 | 0 | 14 |

So the step that "separated the furniture from everything else" separates
scenery from **rounds in flight** — the `bf_b_01`, `bp_b_04`, `bb_b_02` names
are `BULL` records — and a name appearing with two step counts (`bp_b_03`,
`bp_b_04`, `s_stone_13`) is two objects of that name in different states.
~~What an 8-byte step holds is **not established**.~~ **Read** 2026-12-20: a step is
**a node whose life is not its maximum**, its index and its life, or, two steps
together, a component's entry ([The control chunk](#the-control-chunk--read-and-measured));
on the 37 scenery pieces and 47 rounds, 45 of 45 node steps hold a life below the
node's `.ndp` maximum — four stones chipped, 41 rounds, 36 of them at 0 — and the
16-byte entries are the 19 rounds' seekers.

The `uint16` that "rose in file order" at `+0x1be` of a scenery record was,
on every 450-byte one, the serial of the next record's id — 450 bytes on,
four bytes before that record's archive name (33 of 33).

## The part list — *read* and *measured*

A model's part list is `AniMesh.dll`'s own array, handed over whole
(`0x10003660`) except for its first entry, which is the object itself:

```
char[32]  archive
char[32]  member
int32     +64  the id of the part this one hangs off; 0 for the object
int32     +68  the node of that part's mesh it bolts to, or its slot
int32     +72  this part's own id
```

`0x10003760` attaches a part: it gives it the lowest id not already in use,
looks its member up in `objects.rlb`, and turns `+68` into a place on the
machine by the record's tag — for an `EXTO` part it adds what the object at
`+0x13c` answers from slot 14 for `+64` (one less when `+64` is not 0), for an
`INTO` part what the object at `+0x164` answers from slot 17. That is the
node-or-slot split the `.dat` attachment field has
([07-objects.md](07-objects.md)), taken relative to the parent part.
`0x100036a0` reads the chunk back as `size / 76` records, each attached in
turn.

Measured over 906 part records in 94 lists:

- **`+72` is unique within every list**, 94 of 94. Ids are handed out
  lowest-free as parts come and go, which is why [18-vocabulary.md](18-vocabulary.md)
  saw the numbers run down as often as up.
- **`+64` names the object (0) or another part of the same list, 906 of 906.**
- **Every ammunition part hangs off a weapon (`WPN`) at attachment 0** — a
  clip in slot 0 of its gun, 69 of 69. Every weapon hangs off another part at
  a non-zero node, 154 of 154 (140 of them an `SHS` part, 14 a `BLD` one), and
  every `SHS` part off the object itself, 57 of 57.

The earlier "round count" reading of ammunition's `+64` was the gun's id.

## The placement — *measured*

The model's chunk is three floats, **the object's scale**. The control system's
chunk opens on a flags word — `0x10000ff0` on all 184 — then **the orientation
as a quaternion `(w, x, y, z)`** and **the position**, at `+4` and `+20`.

So the name and the position were always in the same record, and the question
of how to join them is answered by reading the record rather than by windows:

- **42 objects stand within 0.25 of where their mission placed them**, every
  one read at `+20` of its own control chunk — the same 42 the byte scan
  found before the record was known.
- **41 carry the placed name**: 11 scenery pieces their own, 30 units and
  buildings the member of their `.dat`'s root part (a mission places
  `gener01.dat`; the save names `fr_l_gener`). The 42nd was placed as a
  `splant01.dat` (`fr_l_plant`) and saved as `fr_m_plant`: a plant upgraded
  since.
- All 42 hold the placement's scale, and the 34 upright ones its angle `a`
  as `(cos a/2, 0, 0, −sin a/2)`.
- **Scenery keeps its placement but not exactly.** All 37 scenery records lie
  within 5.7 units of a placement of their own name; 7 stand on it upright
  and every one of the other 30 is tipped off the vertical. That is why
  `s_tree_55`'s saved (511.2, 163.0, 221.8) is not the mission's (509.5,
  164.2, 222.2). Trees and stones settled onto the ground is the obvious
  reading; it is a **guess**.

### The control chunk — *read*, and *measured*

The control system's writer is `Control.dll:0x10017750`, slot 3 of the interface the
model holds at `+0x18c`, which sits at the object's `+0x10`: every field below is the
object's own offset, the writer's plus `0x10` (the node records at `+0x55c`, the owner
word at `+0x550`, as [26-damage.md](26-damage.md#hit-points--read-and-measured) has
them). A save to file writes its flags as `0x10000ff0`, whatever the object's own word
`+0x61c` says has changed, and then everything those bits name:

```
uint32    0x10000ff0
float[4]  the orientation, from the matrix at +0x264
float[3]  the position
float[3]  x 5   the command +0x1bc, the velocity +0x1c8, the spin +0x1d4,
                the normalised angle +0x1e0, the strafe angle +0x1f4
uint8     +0x35c, and +0x35d, the normalised turn pending
float[3]  x 2   +0x33c, +0x330
uint8     +0x5b0, invulnerability (property 162)
          -- 119 bytes to here --
(int32 node, float life) for every node whose life is not its maximum, or whose
          stage has just changed (status 0x200, which the writer clears); then -1
(int32 index, component) for every component, the last first; then -1
float     the batteries' fill, the device manager's figure 1
uint32    the request code +0x1ac
uint32    the owner word +0x550
uint32    the clan's sign +0x554
```

(`0x100177b5`–`0x10017b08`.) A component writes itself through its slot 14: first its
change word with `0x1010000` set, and by its bits its **state word** (`+0x50`, `0x10000`),
its **level** (`+0x4c`, `0x1000000`), two floats (`+0xc` and `+0x10`, `0x200000`), the 64
bytes at `+0x54` (`0x800000`) and the two 32-byte names its slot 8 answers (`0x400000`)
(`0x10021f70`); then what its class adds — a float for the plain item and the
engine, radar and class 26 (`0x10020840`), the rounds left and the capacitor for a gun
(`0x10029b50`), 8, 12 and 4 bytes by bits `0x40000`, `0x80000` and `0x100000` for a turret
(`0x10027fd0`), a sector mask and a float a sector by bit `0x20000` for a fight shield
(`0x10025950`), and nothing for the rest (`0x10021f70` itself is their slot 14). The load
puts each back where it came from (`0x10022040`), and hands each node's life back through
the change of life and runs its stage (`0x10017b30`, calling `0x10010f30` and `0x10011220`).

*Measured* (`openparkan verify`, `save.control_chunk`): **184 of 184** model objects'
control chunks read to their last byte so, their **1,622** component entries walked by
those sizes, each entry's index one below the last's. The owner word is the clan the
object had: `0xffff` on 37 of 37 scenery pieces, which belong to none, and `0xfffe` on
the 36 rounds whose node 0 is at 0, every one of them, the rest of the 47 their clan's 0
or 1.

#### Which component an index is — *read*, and *measured*

An entry's index is its place in the control system's component list, and the list is
the model's own controller's section-4 records and then each external part's, in the part
list's order: a part's load appends every record of its `.ctl` (`Control.dll:0x10009045`).
An internal part adds none. It is index *attach* past the first component of the part it
hangs off (`AniMesh.dll:0x100039d9`, through the interface `0x202` slot 17,
`Control.dll:0x1002ecc0`), and that component is parsed again from the internal part's
record, keeping its node (`0x1002d890`). A building's `objects.rlb` record names its
agent's, `bu_l_gener` behind `fr_l_gener`, and the controller is the agent's.
*Measured* (`save.component_records`): on **100 of 100** units and buildings the list is as
long as the chunk's components, and all **652** internal parts land on a slot of their own
class.

#### The state word and the level — *read*, and *measured*

**`+0x50` is the component's state word**, the input layer's `CIS_` value it was last set
to ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)),
or the default its class's constructor gave it: 0 from the base (`Control.dll:0x100218f1`),
5 from the plain item over it (`0x10020832`), `0x20` from a fight shield (`0x100254b5`),
`0x200` from a turret or a camera (`0x10027103`, `0x1002345f`), `0x2000` from a detect shield
(`0x1002647e`). **`+0x4c` is its level**, the share of its channel's want the power tick last
gave it ([23-economy.md](23-economy.md)), which the base starts at 1.0 (`0x100218ee`) and
slot 6 sets only while the state is not 0 and the node not destroyed (`0x10021890`); a gun's
own slot 6 makes it the capacitor over its value 1 (`0x10029a90`). Over the 1,603 components
of the 100 units and buildings, by the class each index was made from:

| class | state | components |
|---|---|---:|
| 1, turret | `0x200` `CIS_MANUALCONTROL`, `0x400` `CIS_POINTTRACE` | 8, 59 |
| 2, gun | 0, `0x200` `CIS_SINGLEFIGHT` | 190, 1 |
| 4, camera | `0x200` | 67 |
| 9, fight shield | `0x20` `CIS_SWITCHON` | 83 |
| 10, detect shield | `0x2000` `CIS_INFRARED_OFF`, `0x1000` `CIS_INFRARED_ON` | 48, 9 |
| 15, repair | 0, `0x20` | 94, 3 |
| 19, battery | `0x20` | 164 |
| 3, 5, 8, 21, 26 | 5, the plain item's | 559 |
| 12, 24, 25, 27, 29, 30 | 0 | 254 |
| 13, computer | 0, 5 | 35, 29 |

The 9 detect shields in `0x1000` are camouflage switched on, and no component of another class
holds `0x1000` or `0x2000`. Every level lies in 0 to 1.

**The `0x400000` names are what the component emits**: its record's archive and member,
on all **201** that carry them — 130 guns, 59 fight shields and 12 of class 30 — and so the
201 references in control chunks the scan counted ([below](#the-member-references)).

#### The tail's first two words — *read*, and *measured*

**The first is the batteries' fill.** The control system asks itself for interface `0x204`,
its device manager, into `+0x38` (`Control.dll:0x1000797d`), and the writer takes the
manager's slot 4, the figure getter, for figure 1 (`0x10017aa4`–`0x10017ab3`): over every
battery, class 19, the capacity times the level, summed, over the capacities summed, or 1.0 if
one capacity is negative, a generator's (`0x1002b42b`–`0x1002b4e6`). The writer keeps the
figure at `+0x658` too, and a fill that moves more than 0.2 from it sets the change bit `0x40`
(`0x100176e8`–`0x10017716`). With no battery the getter answers false and writes nothing
(`0x1002b9dc`), and the word is what the writer's out slot held: its kind argument, 0 for a
save, with the to-file byte 1 written over its low byte (`0x10017768`) — `0x00000001`.
*Measured*: the batteries' capacities and the levels saved beside them give the word on
**100 of 100** units and buildings, to 10⁻⁵, the capacity being the internal part's that fills
the slot (the slot's own record misses on one); all **84** rounds and scenery pieces, which
carry no battery, hold `0x00000001`. **The second is the request code** a state waits for,
which `IControl` slot 19 sets and the constructor starts at 0
([24-motion.md](24-motion.md#a-states-use-count-and-its-request-code--read-and-measured)):
0 on **184 of 184**.

### The wizard's two chunks and the behaviour's four — *read*, and *measured*

**The wizard** (`Wizard.dll:0x100020e0`) writes its first chunk empty, pointer and size 0
(`0x1000218a`–`0x10002190`), and its second the 36 bytes at `+0x1f8`: the write-enable byte
the takt's writes wait on and three more, the mode `+0x1fc`, and the seven group words
`+0x200`–`+0x218`, the unit's own first
([24-motion.md](24-motion.md#how-the-ai-drives-a-machine--read-and-measured)). Over the 100:
the 40 buildings mode 2 with every word 0; 54 units mode 1 with every word 1, 4 mode 3 with
every word 3 and the write byte set, 2 mode 2.

**The behaviour** (`Behavior.dll:0x100094d0`, its interface `0x26` slot 3, the network's
`GetSynchroData` too) writes four, each named by its own log line: *"Logic Data
collected"*, 20 bytes from `+0xa84`; *"Orders collected"*, the order list copied 316 bytes
an order into 320-byte records; *"Resource data collected"*, 16 bytes for each entry of the
list at `+0x5ec`; and the *"Name letters"*, the name the unit is shown by. The offsets are
the interface's, which sits at the behaviour's `+8`. A save asks for everything, the request
0 the world's writer passes (`World3D.dll:0x10009c3c`), and gets all four
(*"Full information wanted"*, `0x10009901`); the float gates `+0xa60` to `+0xa6c`, one a chunk,
hold back only the network's request 2. Over the 100: 58 of the 58 whose
logical id the mission placed carry that placement's Type; orders 0 on 60, one on 39, two on
1; one resource record each; and a name on 98 (*Human*, *LFW-7 Warrior*, *Small Generator*,
*Ruins*), none on a bridge's two halves. The load hands the four back to the same
interface's slot 4, `SetState` (`0x10009b60`).

#### Every word of the behaviour's chunks — *read*, and *measured*

**The logic data** is five words:

| word | what | written at |
|---|---|---|
| 0 | nothing | — |
| 1 | the kind of copy: 3 a save's, 1 the network's | `0x1000993e`, `0x1000994a`, `0x100095c9` |
| 2 | the logical id, `+0xaf0` | `0x1000992b` |
| 3 | the Type, `+0xaf4` | `0x10009921` |
| 4 | the clan: what slot 17 answers (`0x10009290`), the clan word it asks its object for | `0x10009936` |

`SetState` switches on the kind. On 3 it gives the behaviour the logical id (slot 11), the clan
(slot 16, `SetClan`) and the Type (slot 13), and it stops the game with *"Behaviour panic: Load
signal before TimeInitialization"* unless its flag word holds flag 1 and not flag 2, the
behaviour's *initialised* ([16-research.md](16-research.md#how-often-a-buildings-takt-runs--read))
(`0x10009c0c`–`0x10009c43`). On 1 it does the same and makes the behaviour a mirror
(`0x10009e70`); on 2, which this writer never sends, it sets only what differs (`0x10009c4f`).
**Word 0 is written by nothing** (*read*): the writer stores the four after it, the
constructor passes from the name at `+0xa78` to the order array at `+0xa98` without touching
it, and `SetState` does not read it. The control is the same search for the words after it,
which finds each one's store: `[reg + 0xa84]` is only the writer's own `lea` of the chunk's
start (`0x100095b8`, `0x1000995c`), and no store reaches it through `+0xa80`, `+0xa88` or the
behaviour's own `+0xa8c` either. The object is the module's `operator new`'s (`0x10002f46`,
`HeapAlloc` with flags 0, `0x1004e423`), so the word is what the heap held. *Measured*: kind 3
on **100 of 100**, word 0 0 on 100, and word 4 the control chunk's owner word on **100 of 100**.

**An order record is a word nothing writes, then the order as its giver built it.** The writer
copies each 316-byte order of the list, `+0xa0c` long at `+0xa14`, to `+4` of its record
(`0x100099b5`–`0x100099c4`); the array's own element constructor starts at `+4` too
(`0x10013fd5`), and `SetState` copies from `+4` into a second list, `+0xac0`, and flags it
(`0x10009ccd`, `0x10009d06`). The 316 bytes
are [31-packages.md](31-packages.md#the-wingman-menu-from-first-person--read-and-measured)'s
packet, which `MakeNewOrder` files as given (`0x100045b8`):

| at | field |
|---|---|
| `+0` | the `ORDER_` number |
| `+4` | its parameter |
| `+8` | 2 has the behaviour give the order again once it is done (`0x1000557d`); every giver leaves it 0 ([31-packages.md](31-packages.md#what-an-orders-8-asks--read)) |
| `+0xc` | the target kind, `0x201` to `0x205` |
| `+0x10` | the target, 256 bytes: a logical id or a type mask in its first word, a place's x and y, or a design's file name |
| `+0x110` | the task's limit: seconds, a circle's centre and radius, a unit's logical id and a radius ([A task's limits](31-packages.md#a-tasks-limits--read)) |
| `+0x12c` | a script's `fSuccess`, `fSurvive`, `fTime` and `fIndependence` |

*Measured* over the **41**: the first word 0 on all; `+8` 0 on all; an `ORDER_` number on all —
patrol 17 (11 by logical id, 6 by a place), mine 5, capture 5, construct 3 by a design's name
(a `.dat`), shutdown 3 with a target kind of 0, repair 2, migrate 2, attack, transport, leave and
follow one each. None carries a limit — no seconds, radius 0, unit −1, on 41 of 41 — so the
circle's centre, which neither packet constructor writes (`iron3d.dll:0x1007d021`–`0x1007d033`
store `+0x110`, `+0x120`, `+0x124` and `+0x128` only), holds whatever its stack held:
`0x0019fc50`, a main-thread stack address, `0xcdcdcd01`, the debug heap's fill, and is never
read. The four floats are the constructors' 0, 0, 0, 1.0 on 18, all 0 on 17, and a script's on 6.

**A load gives the orders again, less three** (*read*). The behaviour's next takt finds the flag,
logs *"Restored OrderList"*, clears its task stack (`0x10004f81`) and gives each order of the
second list back through its own `AddOrder` with insert mode 1, `INSERT_ORDER_TO_END`
(`0x10004f94`–`0x10004fc7`), so each starts afresh, as `AddOrder` starts any (*derived*).
**An order 7, 18 or 24 is passed over** (`0x10004fa0`–`0x10004fad`): a
builder's build, its construction sphere and an upgrade do not come back. None of the 41 saved
orders is one.

**A resource record is a word nothing writes, then the ore.** The list at `+0x5ec` is the
property list the behaviour's slots 18 and 19 keep, 24 bytes an entry, the id at `+0`, the most
at `+8` and the value at `+0x14` ([16-research.md](16-research.md#the-ore-a-centre-takes--read));
the writer copies the three to `+4`, `+8` and `+0xc` (`0x10009a4d`–`0x10009a5d`) of an array
its allocator does not construct (`0x100112a0`), and the load hands them to slot 18 in turn
(`0x10009d48`–`0x10009d56`). The one property every behaviour holds is the ore, `0x2000100`:
the default capacity puts it there (`0x100087af`). *Measured*: one record of property
`0x2000100` on **100 of 100**, word 0 0 on all; the most is `Mine_MaxOre` 500, `Storage_MaxOre`
4000 or `Transport_MaxOre` 2000 on all 17 mines, stores, transports and builders, the build's
request on 3 factories, and 0 on the rest; and what each holds is 0 to 3,977, but −540 on one
builder.

## The AI state — *read* and *measured*

Each clan's last section is what `ai.dll`'s SuperAI hands over from its slot
19 (`0x100020f0`). Its size is 2036 bytes, four more for every script
variable and 28 for each open problem of one kind and four for each entry of
another. `varset.var` declares 231 variables ([15-behaviour.md](15-behaviour.md)),
so a clan with nothing open holds **2036 + 4 × 231 = 2960 bytes — 16 of the 20
clans exactly**; the other four hold 2972 and 2988.

**What is written is sixteen bytes of counts and the entries between them**
(*read*):

```
int32     k, then k × 28 bytes    each kept problem of code 14
int32     the variable count      231, then a word for each DWORD or float variable
int32     the seconds clock       the SuperAI's +0x854
int32     r, then r × 4 bytes     each reserved unit's id
2020 bytes nothing writes
```

**The rest is never written.** The writer adds `0x14` and `0x7d0` to the size it
allocates (`0x10002232`, `0x10002252`) and stores nothing in them: the "2000-byte
block" is 2020 bytes of slack at the end of the buffer, which `ai.dll`'s debug
heap (it links `dbgheap.c`) fills with its clean-land byte, `0xCD`
(`0x1001ecf1`, the byte at `0x10051a6e`). *Measured*: all 2020 bytes are `0xCD`
in all 20 states, so **no byte of the state is unaccounted for**. The three kept
problems, in `slot3`, `slot5` and `slot6`, are code 14 each; the three reserved
ids are `slot4`'s.

## The clan word and the mind lists — *read* and *measured*

**The clan word is how many units the clan has named.** The writer takes the
level's `+0x734 + 0x68` × the clan (`0x100a1767`, `0x100a1770`), which is the count
a unit's name takes its number from: raised for every unit named, the hero's
*Human* and an animal's included (`0x10075eb2`,
[35-hud.md](35-hud.md#name-and-status--read-and-seen)). The loader reads it
back into the same word (`0x100a3101`), so the next unit built after a load goes
on with the count. *Measured* against the missions: on all 20 clans the word is
at least the units the mission placed in the clan and at least its minds held;
on 17 it is exactly those placed and those that have joined since — built, or
taken from another clan — and on the skirmish's three it is more, units built
and lost since.

**A mind list holds logical ids.** A claim writes the unit's id from its
behaviour's slot 12 into the entry (*"Attached to Brain"*,
`ArealMap.dll:0x10015f0e`–`0x10015f30`), the id the clan's SuperAI files it under;
the loader passes every entry but −1 to the slot 21 of the level's `+0xae8`, the
areal map's object, which answers a logical id with its object
([41-commander.md](41-commander.md#which-rows-it-offers)), and sets −1 in an entry
nothing answers (`iron3d.dll:0x100a3126`–`0x100a313c`). *Measured*: of the 58 ids in the six
saves' mind lists, the 32 that are a logical id the mission placed name a unit
it placed — **30 in the clan whose list holds them**, and the other two, in
`slot1`'s player list, two the mission placed in the aliens' clan
(`52bwlk1e.dat` and `52bfly1e.dat`), taken since (*inferred*). The other 26 are
above any placed id, units built in play. The control: read as world serials,
9 of the 58 equal a unit's.

## The mineral lodes — *read* and *measured*

The 24-byte records are **the mineral lodes**, as the system areal map keeps
them ([31-packages.md](31-packages.md#mineral-lodes--read-and-measured)): x, y, a
zero where the file's z was, the found word, the type `0x10001000` and the
amount. The level's `+0x700` member writes the count from its list's slot 25 and
each record from slot 26 (`0x10081990`). *Measured*: all 6 records are their
mission's lodes by x, y and amount, with z 0 and the type `0x10001000` — two of
*single.02*'s four carry 0 there in the file — and every one is found; the four
saves of missions with no lode hold none, 4 of 4.

## What a save refers to

| save | mission | map | research trees | members |
|---|---|---|---|---:|
| `slot1` | `campaign.05/mission.01` | `KM_14` | `data.trf` | 114 |
| `slot2` | `campaign.04/mission.01` | `C4M1` | `data.trf` | 81 |
| `slot3` | `campaign.05/mission.01` | `KM_14` | `data.trf` | 18 |
| `slot4` | `campaign.03/mission.02` | `32` | `c3m2p`, `c3m2e`, `c3m2e2`, `data` | 387 |
| `slot5` | `campaign.05/mission.01` | `KM_14` | `data.trf` | 18 |
| `slot6` | `single.02` | `SC_1` | `scream.trf` | 540 |

Every one of those maps and research trees is installed. `slot4` naming
**four** trees is a mission with three opposing clans carrying a
[research tree](16-research.md) for each, plus the shared `data.trf`: each
tree is a world object of class `0x1b`.

## The member references

Before the sections were read, references were recovered by **scanning** for
an archive name followed by a member name 32 or 128 bytes later. The scan is
kept, because it checks the archive side independently: **1342 references,
and all 1342 resolve** into the archive they name, the game's own lookup
folding case (`objects.rlb` holds `r_l_03` where a save says `R_L_03`).

Every one of the 1342 now has a home in the parse: **184 record heads** (the
128-byte form), **906 part records**, **201 in control chunks** — the names a
component emits, under its bit `0x400000`
([above](#the-state-word-and-the-level--read-and-measured)) — and **51 design components**. The narrow form's measured stride — 812 of 1152 gaps
exactly 76 — was the part lists, diluted by the other two populations.

## Three ways in that did not work

Written down because each is the obvious next idea.

**The pointers do not resolve to file offsets.** Taking every plausible
pointer value and every record offset, the best constant delta maps **3 of
540** records — noise. The records were written one at a time into a buffer,
so a pointer identifies an object only to the engine that wrote it. The parse
made the question moot: records carry ids, and a part's parent is an id.

**A part record carries no pointer identity.** No field is unique across a
save — the most varied holds 26 distinct values in 114 records. The identity
it does carry is local: `+72`, unique within its own list.

**Two saves of one mission differ mostly in rubbish.** `slot3` and `slot5` are
90.4% identical, and the regular difference — a word every 450 bytes, `+0x54`
holding `0x0019f4e8` — is the Windows main-thread **stack** range. The parse
says why it recurs at that stride: `+0x54` is inside a record head's 128-byte
archive field, and `World3D.dll:0x10009bc0` copies the two names into a stack
buffer and writes all 128 bytes of each, tail and all. A field holding
`0x0019xxxx` is stack junk; the world header's last ten words are another
example.

## Positions are off the four-byte grid

An earlier version said a save does not store where anything stands, on a scan
that stepped four bytes at a time and found 10 matching triples. Stepping
**one** byte finds **42**, at every alignment — the records sit wherever the
variable-length chunks before them end. **An alignment assumption is an
assumption**, and a negative resting on one is worth no more than it.

## `saveslots.cfg` and the seven slots — *read* and *measured*

Plain text in the engine's `OBJECT` / `END` form, tab-separated:

```
OBJECT saveslots
	quantity		=	7
END

OBJECT slot1
	name		=	"emptyfde"
	filename		=	"slot1.sav"
	empty		=	FALSE
END
```

The first object declares the slot count and is not itself a slot — it has no
`filename`, which is how the reader tells them apart. *Measured*: seven slots,
`slot1` to `slot7`, each naming `slot<n>.sav`; six not empty, each of those six
naming a `.sav` that is on disk; the seventh named `empty`, marked empty, with
no `slot7.sav`.

**One object keeps the index** (`iron3d.dll:0x1008c300`, vtable `0x100e6678`,
0x14 bytes): the parsed file at `+0x10` and a list of slot records at `+4`.

- **Reading** (`0x1008c710`): `saveslots`' `quantity`, then one record for each
  index below it, bound to the object `slot%d` of the index plus one. A record
  answers its `name` (`0x1008c060`), its `filename` (`0x1008c140`) and its
  `empty` (`0x1008c220`) out of the parsed file each time it is asked.
- **Writing.** Setting a slot's name (`0x1008c930`) or its empty flag
  (`0x1008cb00`) writes the whole file at once: `DeleteFileA` on
  `save/saveslots.cfg`, then the file's own writer (`0x100c5e60`). The
  constructor and the destructor (`0x1008c4c0`) do the same, so the file is
  written again every time the index is opened, and the banner's date is the
  last time it was. *Measured*: the banner reads `14/6/2026 21:38` and the
  file's own time is 14 June, 21:38.
- **Who makes one.** The game, each time it runs a mission (`0x1005c8be`, kept
  at its `+0x34`), and the shell's slot list, a temporary one each time it is
  filled (`0x1001e182`).
- **The path is relative**, `save/saveslots.cfg`, where a save's is the current
  directory, `/save/` and the slot's `filename` (`0x100c8390` asks
  `GetCurrentDirectoryA`).

**Slots 0 to 5 are the save page's, and slot 6 is the quick save's.** The save
page makes six slot widgets and its click tests six
([39-boarding.md](39-boarding.md#the-game-menu--read)); the quick save and the
quick load push the index 6 ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
So the seventh slot is on no save page, and only F7 writes it.

**The writer has three callers and no others** (`0x100a1590`, every `call` to it
in the module):

| caller | which slot | what it does to the index |
|---|---|---|
| the save page's *Save* (`0x10065767`) | the selected one, 0 to 5 | the typed name, then `empty` FALSE |
| Enter on the save page (`0x10065c88`) | the same | the same |
| the quick save (`0x100a50e4`) | 6 | `name` *"Quick Save"* (string 6245), then `empty` FALSE |

Each hands the writer the slot's `filename`, and the writer opens the current
directory + `/save/` + that name for `"wb"` (`0x100a15b9`–`0x100a1626`). All
three write the same file, so a quick save's header and sections are a save's.
**The name is all the writer is given** (*read*): it takes one argument
(`ret 4`, `0x100a1947`), and each caller pushes only the `filename` before it
(`0x10065764`, `0x10065c85`, `0x100a50e1`). So nothing in a quick save's bytes says
it is one; they hold what the game held when F7 was pressed, as a slot's hold what
it held at *Save*. The one difference is when: F7 is pressed in play, and the save
page's saves are made under the menu, with the game's time stopped at the moment it
opened (*derived*). **No `slot7.sav` is installed to measure it against**: this
installation's quick slot was never written.

**A save's name is what was typed after the name already there.** The slot
widget opens on the slot's `name`, a letter or a digit is appended while it is
under 16 characters, and Backspace takes one off the end
([39-boarding.md](39-boarding.md#the-game-menu--read)). *Measured*: the six
filled slots are named `emptyfde`, `emptyfdffff`, `emptygrfdfg`,
`emptydfsdfsdf`, `emptydsadsd` and `emptyfdd` — the seventh's untouched `empty`
with 3 to 8 letters typed after it, 8 to 13 characters, none over 16.

### Loading — *read*, and *seen*

**A load is a mission started with a slot index.** The parameter block the
executable hands the game ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured))
carries the slot at `+0x148` (−1 for none) and a fresh-start byte at `+0x154`.
With the byte clear:

1. `Run` takes the slot's `filename`, opens the file under `/save/` and reads
   its `SLOT`, its version, its difficulty and its mission path, which it copies
   into the block (`0x1005ddfd`–`0x1005df3b`);
2. the mission loads from that path as any does;
3. the level then calls the loader (`0x100a1e24` → `0x100a2bd0`), which opens the
   same file again and reads the sections above.

Two things set the block so:

| who | slot | how |
|---|---|---|
| the shell's load-game screen, a row chosen (`0x100130f5`–`0x10013143`) | the row's index, 0 to 6 | only if `slot%d.sav` of the index plus one is a file whose first four bytes are `SLOT` (`0x10013260`); then mode 1, `+0x148` the row, `+0x154` clear, no mission path, and the shell starts the game |
| the executable, on the game's exit code 4 (`iron_3d.exe:0x4012b0`) | 6 | the same block with 6, and the game runs again with no shell between |

- **The load-game screen lists all seven.** Its list (`0x1001e100`) makes a row
  for every slot of the index, named by the slot's `name`, and disables the row
  of a slot whose `empty` is TRUE (`0x1001e26b`, `0x100c9e10`). So the quick
  save is its seventh row, *"Quick Save"* once F7 has named it.
- **The screen checks the file by its number, the game opens it by its
  `filename`.** The two agree in the installed index, where slot *n* names
  `slot<n>.sav`.
- **Exit code 4 has one source**, the quick load
  ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).

**A load takes the clans' clocks back with the world.** A clan's AI state
carries the seconds clock its takt steps, the SuperAI's `+0x854`
(`ai.dll:0x10002399` writes it, `0x10002510` reads it back), and the reader
re-bases the word beside it on the wall clock, `+0x858` = `timeGetTime` − clock
× 1000 (`0x10002516`–`0x1000253b`). So what a script times off that clock
([34-progression.md](34-progression.md#when-the-mission-handler-runs--read))
is as far along after a load as it was at the save, whatever was played since.

*Seen*, in the bonus part of *The Convoy* (`9SBZOCWv_vE`): a quick save at 6:56.7
and two quick loads of it, their *Exiting...* panels at 7:22.85 and 7:50.07 and
play back at 7:24.2 and 7:51.3. The two throw away 26.2 s and 25.9 s of play,
so every clan's clock is 52 s behind the video from there on (*derived*).

*Seen*: a save made in a bunker's command view comes back on foot. In the
recording of *The Convoy* (`-yNnsqudMzw`) the box *"from: System / Game
saved..."* stands over the command view from 12:56.5 to 13:20.0, longer than
one box's 20 seconds, so the player saved there at least twice; the load at
13:57.1 opens on the hero standing inside the bunker, and the player is back in
the command view by 14:01. ~~So the interface's mode stack is not in the file
(*inferred*).~~ One record of it is, below.

**What the file keeps of the interface is the bot boarded from foot** (*read*).
After the designs the writer hands the file to the interface's `CState`
(`0x10063130`), which walks the mode stack's records from the front to the first
in mode 1 and writes a 1, the logical id of that record's unit (its `+0x34`) and
that of its building, −1 for either it does not have. The level's loader reads the
three back (`0x100a33fb` → `0x10063260`): it looks the unit up among the unit
records by its id (`0x1007d8b0`), looks the building up and drops it
(`0x1007d920`), and keeps the unit. At its end, the hero made the driven unit and
taken (`0x100a3544`–`0x100a355f`), it enters mode 1 with that unit (`0x10062bc0`
with 1, no building and the unit, `0x100a3564`–`0x100a357a`) on a stack the load
has made afresh at mode 0: the boarding's own handler, `0x100637c0`
([39-boarding.md](39-boarding.md#boarding--read)). So, *derived*:

- **a save made aboard a bot loads aboard it**, and whatever stood on the bot — an
  HQ's command view, telepresence from it, the game menu — is gone. *Seen* in "Let's Play -
  Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw): the save at 3:32 is made aboard
  the *LWW-1 Warrior*, the warbot is destroyed at 4:02 and the hero killed on foot at 4:15.8,
  and the load at 4:17.3 opens in the warbot's cockpit at 4:17.7;
- **every other mode is gone with it**: a save made in a command view, in
  telepresence from a bunker, on a building's screen or under the menu with the hero
  on foot loads on foot — the recording's bunker above;
- the handler runs on a record the load has just made, whose selection byte its
  constructor clears (`0x1007e271`), so the bot is selected with `VOICE_SELECTED_B`,
  and taken at the level such a record starts at, 0 in single play (`0x10074dcf`)
  (*inferred*: that nothing the load reads first restores either).

**Where the hero is meanwhile** (*read*). The world's load attaches a record only
to the parent its id names (`World3D.dll:0x1000a0b0`–`0x1000a0da`), so the boarded
hero's comes back parentless, and then tells the game an object has come: its
message callback with 1 (`0x1000a12c`–`0x1000a139`). The game's case for a unit
(`iron3d.dll:0x1006015f`, the id's class 4 → `0x10060420`) of the local player's
with no parent attaches it under the level's `+0xae0` and sets it, through its
`IControl` slot 12, 12 above the surface `0x100a14d0` finds at its matrix's x and y
(`0x1006044e`–`0x100604f7`, the 12.0 at `0x100e617c`). So the hero stands in the world again under the place it was saved
at, the bot's less its node sphere in y, until the boarding at the load's end takes
it out once more.

*Measured*: none of the six installed saves was made aboard. All six hold
`1, −1, −1`, and in each the one record with no parent is the landscape, the tree's
root — 6 of 6, with all 60 units hanging in the tree (`openparkan verify`, "saves:
none was made aboard a bot"). No recording looked at shows a load of a save made
aboard: the 13 *"Game saved..."* boxes of Parts 6 and 6.5 stand over the hero on
foot (6.5, 1:46.6) or a command view (the rest); Parts 1 to 5 and 7 to 10 were not
searched.

**A slot whose file is gone ends the game** (*read*, and *derived*). `Run` opens
the slot's file `"rb"` (`0x1005de8e`–`0x1005de94`) and reads its first word from
what that answers with no test (`0x1005dea5`), nor does it compare the `SLOT` it
reads. The CRT's `fread`, linked into the module, first reads the stream's flags at
`+0xc` (`0x100b4914`), so on a file that is not there it reads through a null
pointer and faults. `Run` holds no try block (its function info at `0x100f51f8`
lists 199 unwind states and no try), and the executable's loop that calls it
(`iron_3d.exe:0x401190`) sets up no handler of its own, so the fault goes to the
startup's, and the game ends with the system's error (*derived*). The control is the
level's loader, which opens the same file a second time and tests both its open and
its `SLOT` (`0x100a2cb5`, `0x100a2ced`), answering false, on which the level returns
early (`0x100a1e41`). Both ways in test the file first — the load-game screen
`slot%d.sav` of its row's number, the quick load the very path `Run` opens — so
`Run` meets a missing file only when a slot's `filename` in `saveslots.cfg` is not
`slot<n>.sav` of its own number, or when the file goes between the test and the
open. openparkan's loads refuse a file they cannot read and say why, as for any
other ([below](#the-engines-own-saves)), and the game goes on.

## The engine's own saves

**openparkan does not read or write the game's saves.** Every word of a `.sav` is
read now, to the chunks its objects' owners write ([above](#the-control-chunk--read-and-measured)),
but the engine has no way to rebuild a game from one or to write one the game would
load, and has not been given one. It has a format of its own, whose
files have the game's names and stand in the player's own folder: `SAVE/slot1.sav`
to `slot7.sav`, the first six the save page's and the seventh F7's. Nothing is
written into the install, with `--save-to-game` either, for the saves there are
the game's.

| | |
|---|---|
| `OPARKSAV` | the magic |
| `uint32` | the version, 5 |
| `uint32`, then that many bytes | the head, in CBOR: the mission's directory, the game level, the slot's name, when it was made, the program that made it, and a SHA-256 of the mission's `data.tma`, the map's `Land.msh` and `Land.map` and `objects.rlb` |
| to 32 bytes before the end | the state, in CBOR, deflated |
| the last 32 bytes | a SHA-256 of everything before them |

There is no index: what `saveslots.cfg` says of a slot, its file says.

**The state is everything a mission's play holds, but for what is named as left
out.** It is written from the play's own types, field by field with their names, so
a field the engine gains is saved without being listed anywhere. Left out are:

- **what the install has:** meshes, effects and archives, which the state names;
  textures, sounds and texts, which it has nothing of. The mission is loaded from
  the install as it is when it starts, and the state laid over it;
- **what comes out of the rest:** the placed objects' faces in the world, where
  they are those of their nodes as they stand, and the areals cut about the
  buildings;
- **the interface**, which starts as a mission's does, but for two things that are
  kept: the help screen's history of every message, and the mode stack, which the
  load rolls back as the game's comes back: to the bot the hero boarded from foot,
  which it boards again, its voice and all, and otherwise to the hero on foot
  ([Loading](#loading--read-and-seen));
- **the player's own settings:** the controls, the mouse and the *Video options* are
  those of now, and a mission that stands still while its window is left does so for
  its window and not in the save.

A save two minutes into a mission is 90 to 550 KB, and the largest seen, 25 minutes
into Campaign 2's Mission 03, 650. On an M5 Pro writing one takes 7 to 29 ms, a frame
or two, and loading its mission and laying it over that 70 to 420.

**It is refused, with the reason said** in the menus or the message box, and what
was played goes on: a file of another version or another program, one cut short or
changed anywhere, one of the game's own, and one made over other game files. A
change to what the engine keeps or what it means takes the next version number, and
no version reads another's.

**The last save stands until the next is whole.** A save is written beside the old
one, as `slot1.new`, and takes its name once it is on the disk.

**Played on from a save, a mission goes as it would have gone.** The tests
(`tests/install/saves.rs`, whole in a release build) save each of the 21 missions
that are played after a minute and a half, lay the file over the mission loaded
afresh, and play both on with the same keys: everything either holds is the same to
the last bit a minute later. So it is three and four minutes on from saves made with
factories building and rounds in the air, with a tower's turret shot off, a building
burnt out and a warbot's parts in flight, aboard a captured warbot, with a mine at
its sign, under its dome and standing, half way through a factory's upgrade and with
a research under way; and two minutes on in another process. Nothing a play holds is
walked in an order its hash would pick, which no two runs share.

**The game's own load does not quite.** It clears every behaviour's task stack and gives
its orders again from the start, and a builder's build, its construction sphere and an
upgrade it does not give at all ([above](#every-word-of-the-behaviours-chunks--read-and-measured)).
The engine's load keeps each task as it stood, and that is kept on purpose: a load that
plays on from where the save left off is the better load, and it is a departure with no
switch since 2026-12-20 ([engine/README.md](../engine/README.md#departures)).

## Not established

- **What most chunks hold.** The part list is read, the scale and the control
  chunk's first 32 bytes measured; ~~the rest of the control chunk, the wizard's two
  chunks and the behaviour's four are not.~~ **Read** 2026-12-20: the control chunk is
  119 bytes of the control system's state, every node whose life is not its maximum —
  the 8-byte step — its components' entries and a tail ending on the owner word, 184 of
  184 to the byte; the wizard's two are an empty chunk and its 36-byte state, 100 of 100;
  the behaviour's four its logic data, orders, resource data and name, named by its own
  log lines, 100 of 100
  ([The control chunk](#the-control-chunk--read-and-measured),
  [The wizard's and the behaviour's](#the-wizards-two-chunks-and-the-behaviours-four--read-and-measured)).
  ~~**Narrowed**: walked to the byte, not every field named. What the 320-byte order record
  and the 16-byte resource record hold, the logic data's first, second and last words, the
  item manager's word in the tail and the component head's `+0x50` and `+0x4c` are not
  read.~~ **Read** 2026-12-20: an order record is a word nothing writes and then the
  316-byte packet its giver built, 41 of 41 with no limit; a resource record a word nothing
  writes and the ore property `0x2000100`, its most and what it holds, 100 of 100; the logic
  data's first word one nothing writes, its second the kind of copy, 3 a save's, and its last
  the clan, the owner word on 100 of 100; the tail's first word the batteries' fill, which
  their capacities and levels give on 100 of 100, `0x00000001` where there are none, and the
  word after it the request code; and a component's `+0x50` its state word and `+0x4c` its
  level, the detect shields' camouflage states on 57 of 57 and no other class, with an index
  that is its controller's record or its external part's on 100 of 100
  ([Which component an index is](#which-component-an-index-is--read-and-measured),
  [Every word of the behaviour's chunks](#every-word-of-the-behaviours-chunks--read-and-measured)).
  ~~Left of the packet, the smallest handle: what its `+8` is for.~~ **Read** 2026-12-23: a 2
  there has the order filed as it is done and given again to the end of the list, by the
  behaviour's slot 45 (`0x1000557d`) and its takt (`0x10004fe1`–`0x10005014`), and none of
  the 59 places that build a packet sets it
  ([31-packages.md](31-packages.md#what-an-orders-8-asks--read)). The search below looked for
  a reader past the task factory, where there is none: the reader takes the word from the
  order list. ~~Both packet constructors
  set it to 0, and function 15, which fills the order, its parameter, the target and the
  floats, never stores to it (`ai.dll:0x10008054`, its packet at `ebp − 0x140`, nothing at
  `ebp − 0x138`), so it is 0 on all 41 saved; the task factory hands it to
  every task's slot 5, which keeps it at the task's `+0x28` (`0x10001630`), and none of the
  195 methods of the 21 task vtables reads that — a displacement search, whose control is the
  limit's `+0x2c`, which it finds read by slot 9 (`0x1000166c`). Its reader, if any, is not
  traced.~~
  ~~A building's extra 4-byte chunk and a
  research tree's three.~~ **Read** 2026-12-18: the building's object state, its
  `+0xb8`, 1 on 39 of 40 and 2 on a bridge's flagged half; and the tree's researched
  items, every item's progress and its clan's index, 20 of 20 — with the sky's one
  chunk, its place in its day cycle, 6 of 6
  ([The world](#the-world--read-and-measured)). ~~The 8-byte step of a scenery
  piece's or round's control chunk is the smallest handle left.~~ Read with the rest of the
  control chunk, above.
- ~~**The clan word** before each mind list (`clan record + 0x10`, 1 to 57).
  The next handle is whoever writes that field.~~ **Read** 2026-12-18: how many
  units the clan has named, the count a unit's name takes its number from
  (`0x10075eb2`), read back into the same word; at least the clan's placed units and
  minds on 20 of 20 clans, exactly the placed and the joined on 17
  ([The clan word](#the-clan-word-and-the-mind-lists--read-and-measured)).
- ~~**The 24-byte records** of the game object's `+0x700` member.~~ **Read**
  2026-12-18: the mineral lodes, 6 of 6 their mission's by x, y and amount, and
  none in the four saves of missions without one
  ([The mineral lodes](#the-mineral-lodes--read-and-measured)). ~~And **the
  `1, id, id` triple** from the object at `+0x20`.~~ **Read** 2026-12-15: the
  interface's `CState`, a 1 and the logical ids of the unit and the building of the
  mode stack's first mode-1 record (`0x10063130`, read back at `0x10063260`), which
  the load boards again ([Loading](#loading--read-and-seen)).
- ~~**The AI state's layout** beyond its size: which 2000 bytes are fixed.~~
  **Read** 2026-12-18: none of them is state. The writer allocates 2020 bytes past
  its four counts and its entries and writes nothing there, and all 2020 are the
  debug heap's `0xCD` in all 20 states
  ([The AI state](#the-ai-state--read-and-measured)).
  `ai.dll:0x100020f0` is the writer and its slot 20, `0x10002400`, the reader. ~~And
  what the 28- and 4-byte entries are.~~ **Read** 2026-12-18: a 28-byte entry is a
  problem the writer keeps, of code 14 alone (`PBM_BUILDING_INF_CAPTURE`, `0x1000214b`),
  its seven words the code, the weight, the reload, the drain and *p1* to *p3*; a 4-byte
  entry is a reserved unit's id, given its problem word `0xfffe` again at the load
  (`0x10002552`–`0x10002568`), after the script's variables and the seconds clock
  ([15-behaviour.md](15-behaviour.md#after-a-load-the-counts-start-again-from-what-stands--read)).
- ~~**A quick save's own bytes.** The quick save goes through the one writer
  ([above](#saveslotscfg-and-the-seven-slots--read-and-measured)), so its file is
  a save like the other six; this installation has no `slot7.sav` to walk.~~
  **Read** 2026-12-15: the writer is given the file's name and nothing else
  (`ret 4`, `0x100a1947`), so a quick save's bytes are a slot's, made in play
  rather than under the menu
  ([above](#saveslotscfg-and-the-seven-slots--read-and-measured)). Still not
  measured: no `slot7.sav` is installed.
- ~~**What a save keeps of the interface.** *Seen*, a save made in a command view
  loads on foot ([Loading](#loading--read-and-seen)). Whether the message box,
  its history or the mode stack is anywhere in the file is not read; the
  unknown chunks above are where they would be.~~ **Read** 2026-12-15: one record
  of the mode stack, the bot the hero boarded from foot, by logical id
  (`0x10063130`); the load boards it again, so a save made aboard loads aboard and
  any other loads on foot ([Loading](#loading--read-and-seen)). ~~Not seen: no
  recording looked at loads a save made aboard.~~ **Seen** 2026-12-23, in Part 8
  ([Loading](#loading--read-and-seen)).
- ~~**What a load does with a slot whose file is gone.** The shell's screen and
  the quick load both test the file first; `Run`'s own open (`0x1005de8e`) is
  not followed past a failed `fopen`.~~ **Read** 2026-12-15: `Run` reads from the
  file without testing its open, and the CRT's `fread` faults on the null stream
  with no handler between it and the startup's (`0x1005dea5`, `0x100b4914`); only a
  `saveslots.cfg` whose `filename` is not `slot<n>.sav`, or a file that goes between
  the test and the open, gets there ([Loading](#loading--read-and-seen)).
- ~~Whether a mind list's ids are the units' logical ids: `slot1`'s player list
  holds 12, 27, 28 and 29, and the mission places a hero with logical id 12,
  but the world records carry serials, not logical ids, so nothing in the
  file joins the two yet.~~ **Read** 2026-12-18: they are. A claim writes the
  behaviour's id (`ArealMap.dll:0x10015f1a`) and the load looks each up as a
  logical id (`iron3d.dll:0x100a3135`); 30 of the 32 that are a logical id the
  mission placed name a unit placed in that clan, the other two units taken from
  another, where 9 of the 58 match a world serial
  ([The mind lists](#the-clan-word-and-the-mind-lists--read-and-measured)).
