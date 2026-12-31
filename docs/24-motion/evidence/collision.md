# Evidence: collision between objects

What [collision.md](../collision.md) rests on, under the same headings. Addresses
with no module are `Control.dll`'s.

## Who takes part

Status: *read*.

- **Every agent has a collision object.** The agent build makes one whatever
  its kind, once the world has a collision manager (`AniMesh.dll:0x10003382`).
  A tree, a stone, a building's agent and a unit alike.
- **Where it registers.** It joins the manager of the first ancestor above its
  owner that answers `0x203` (`Control.dll:0x1001fe40`), which for a placed
  object is the world's. A building's agent makes a manager of its own
  ([26-damage](../../26-damage/)), so objects placed inside or on a building
  join that one instead.
- **Who has a contact record.** Only rounds and units do, and a unit's is what
  moves it.
- **An entry is the collision object plus 0x20.** The object keeps two vtables,
  `0x1003c2fc` and `0x1003c2f4` (`Control.dll:0x1001f2f4`), and joins its
  manager by handing it `this + 0x20` (`0x1001f611`). So every offset below,
  and the flags and mass the pass reads, are that much past the object's own:
  entry `+0x10` is object `+0x30`, the flags; `+0x14` is `+0x34`, the mass;
  `+0x18` is `+0x38`, the first sphere; `+0x38` and `+0x3c` are `+0x58` and `+0x5c`,
  the face source (interface `0x18`) and the push-out (`0x25`); `+0x40` is
  `+0x60`, the manager itself (interface `0x203`). All seven are written by the
  attach, message 4 with a zero argument (`0x1001f598`–`0x1001f607`).
- **A unit and a building keep two spheres** (*read* 2026-10-01). Each is seven
  floats: a start, an end and a radius. The first lies in the object, at `+0x38`
  (entry `+0x18`). The second is a record of its own, 0x1c bytes, that the
  constructor allocates for kinds 4 and 3 alone and keeps at `+0x54`, entry
  `+0x34` (`0x1001f2ee`–`0x1001f332`); every other kind leaves that pointer 0.
  - **Message 1 fills both** (`0x1001fec0`, case 0 of the switch at
    `0x1001f548`, whose byte table at `0x1001f64c` is indexed by the message
    less one: 1, 4, 21 and `0x1c` are its four cases). Start and end are both set
    to the centre, so each frame's segment begins where the object stands as the
    frame's message 1 reaches it. Message `0x1c` (`0x10020010`) then writes the
    two ends again, after the move.
  - **The first is the agent's sphere**: interface `0x18` slot 9 asked with 2
    (`0x1001fef5`), the parts' header spheres joined
    ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)). **Slot 9's
    argument is a space, not a choice of sphere** (`AniMesh.dll:0x10014587`):
    with 2 the sphere at `+0x110` goes through the matrix at `+0x160` into the
    world, and with anything else it is handed out as it lies. The slot answers
    no other sphere.
  - **A unit's second is its node sphere**: interface `0x20` slot 3
    (`AniMesh.dll:0x1000f3b0`) asked with 2, no node and the request at
    `Control.dll:0x10046e40` (`0x1001ff3a`–`0x1001ff9e`). That request is
    `{0xfff, 0, 1, 2}`, which is `AniMesh.dll`'s own default, so the slot
    answers the sphere over the exterior nodes' boxes
    ([Finding the ground](ground.md#finding-the-ground)) — the sphere whose centre
    the ground contact starts its search from, and holds a flyer's body about.
  - **A building's second is its construction sphere** (*read* 2026-10-10). The
    fill asks its device manager, interface `0x204`, slot 12 with 2
    (`0x1001ffb3`–`0x1001fffa`, `0x1002c500`), and copies the four floats it
    writes; message `0x1c` moves a unit's second sphere's end and leaves a
    building's alone (`0x10020086`). Slot 12 is one routine with two answers.
    - **Through its pointer, a sphere.** It asks the control system's owner for
      interface `0x17`, `IBuilding` (`0x1002c507`–`0x1002c51f`). A building
      answers, and its slot 15 is handed the space and the pointer
      (`0x1002c532`): `Terrain.dll:0x1005c540`, which its own panic names
      `CBuilding::GetConstructionSphere`. Anything else falls to interface
      `0x18` slot 9, the control's `+0x24` (`0x1002c537`–`0x1002c543`): the
      agent's sphere, the same one its first sphere is.
    - **In `al`, whether a shield's bubble is up**: both shield devices present,
      switched on and whole (`0x1002c546`–`0x1002c581`,
      [26-damage](../../26-damage/evidence/shields.md#shields-a-generator-a-deflector-six-sectors)).
      The sphere is written either way, shield or none, and the collision
      object does not look at the answer.
    - **The construction sphere**, in the building's own frame
      (`Terrain.dll:0x1005bd70`, kept at `IBuilding + 0xe0` and worked out
      while its radius reads 0): the outer ring of the ground plan as
      `IBasement` slot 3 hands it out unplaced (`0x10057eaf`); the centre the
      middle of the box round its points; the radius the farthest point's
      distance from that centre **with the point's own z taken as 0**
      (`0x1005c3bd`), + 5 (`0x1005c46c`), and + 15 more where the name the
      object's interface `0x24` hands out, lower-cased, holds `mine`
      (`0x1005c480`–`0x1005c50c`). **The box's upper corner starts at
      `FLT_MIN`**, the smallest positive float, where its lower starts at
      `FLT_MAX` (`0x1005bdf9`–`0x1005be2b`), so on an axis the whole ring lies
      below 0 the box ends at 0. *Measured*: that is z on 17 of the 30 plans
      and no other axis on any — a ring drawn under the model's origin, at
      −12.16 on three bridges and −29.39 on `fr_l_ruin`, puts the centre half
      way up to it. Asked with 2, the centre goes through the building's
      matrix and the radius is kept (`0x1005c56b`–`0x1005c5dd`).
    - *Measured*, over the 30 ground plans of `fortif.rlb` against each mesh's
      own header sphere: the construction sphere is the **wider on 23**, by
      10.8 to 31.8, and sits on the ground plan where the header's sits in the
      body, 1.1 to 40.6 away on those 23 — the Small Tower's 46.7 about
      (0, 5.3, 2.7) against 33.6 about (0, 5.3, −3.8), the Large Factory's 118.8
      against 107.2. The other seven are the four bridges, `fr_l_ruin` and the
      two main teleports. A bridge half's ring is its abutment's, y −44.8 to
      2.6 on three and ±63.1 on the energy bridge, so its sphere, 39.4 on the
      three and 74.6 on the fourth, stands at the bank and holds little of the
      span, whose decks run out to y 37 to 186.
    - **The name `mine` is looked for in is the agent's own member** (*read*
      2026-11-10). `CBuilding`'s `QueryInterface` (`0x10057d50`, then the table
      at `0x10057d2b`) answers 0, 6, `0x11`, `0x17` and `0x18` itself and hands
      every other id to its agent's own table (`0x10057cf6`, through `+0x34`, the
      agent's `+0x130`, whose slot 0 looks the id up at `+0x198` and asks no
      outer, `AniMesh.dll:0x100012d0`). The agent's constructor files its
      sub-object `+0x134` as `0x24` (`0x10001181`), and that interface's slot 2
      (`0x100025e0`) looks up the part whose id is the key in the agent's part
      list (76-byte entries at `+0x6e4`, the id at `+0x48`) and hands out the
      entry's `+0x20`. The routine asks for key 0 (`0x1005c4a7`), and part 0 is
      the one the agent's load enters with the library and member it was loaded
      from (`0x10003102`–`0x10003147`, the id 0 at `0x1000311f`).
      `CBuilding` loads its agent from its `FORT` record's first slot
      (`Terrain.dll:0x10055e95`, the record's `+0` and `+0x20`), so the name is
      the `bu_` record's: `bu_b_mine`, `bu_l_mine`, `bu_m_mine`. *Measured*: on
      all 34 `FORT` records the first slot's member holds `mine` exactly where
      the record's own name does, on the three mines, and of the 76 building
      assemblies the 8 whose root names a mine are the 8 of Type `0x80000004`.
      openparkan reads the `bu_` name; the `fr_` name agrees on every shipped
      building.
    - **A building's own pass drops a bubble contact under its lowest contour
      corner** (*read* 2026-11-10). After the touch (`0x1001d703`) the resolve
      compares the object the bubble belongs to with the manager's context entry
      (`0x1001d7fb`–`0x1001d80c`, the pass's `+0x3c`), and where they are one,
      asks the manager's `+0x14` slot 7 for a height and clears the contact's
      flag 4 when the height is above the contact point's z
      (`0x1001d846`–`0x1001d85b`). The manager's `+0x14` is what its attach
      gets from its owner for interface `0x11` (`0x1001ce30`–`0x1001ce3b`); a
      building's manager is made by its agent with the building as its owner
      (`AniMesh.dll:0x10003538`, the agent's `+4`), and `CBuilding` answers
      `0x11` with its `IBasement`, `+4` (`Terrain.dll:0x10057cb9`). Slot 7 of that
      (`0x10056aa0`) hands out `CBuilding + 0xe0`, which the constructor sets to
      100,000 (`0x100569c4`) and slot 6 (`0x10056a80`) overwrites. The one call
      of slot 6 on an `IBasement` in the install is the insertion's
      (`0x10014654`; `analysis/slotcalls.py 0x11 6` finds 4 candidates among the
      608 calls at `+0x18`, the other three a `g_FastProc` transform, an archive
      read and a collision object's slot 6), and it hands the building the
      **lowest corner of the cut outer contour**, the
      minimum kept beside the mean in the same loop (`0x10010ea8`,
      `0x10010f55`–`0x10010f79`). A round meets a building only in the
      building's own pass, as its visitor
      ([Walking into a building](buildings.md#walking-into-a-building)),
      so the drop holds for every bubble contact a building has: the part of the
      construction sphere under the ground round it meets nothing, and a
      building not yet inserted, at 100,000, has no bubble contact at all.
      *Measured* over the 167 placed buildings: the floor is at or under the
      base on 163, a median 1.11 m and at most 11.78 under it; three stand over
      it by under a centimetre and Campaign 2's first bridge, on its file
      height, by 1.00. The sphere's centre is over the floor on 136 and within a
      millimetre of it on the other 31, so the drop takes the sphere's lower half
      or more and leaves its dome.

    A round is swept against this sphere, and against a unit's first
    (`0x1001d6c4`–`0x1001d6da`): what the touch finds is the round's **bubble
    contact**, flag 4 in its contact record, kept in order of distance
    (`0x1001d703`–`0x1001d97f`). The mesh test follows whatever the touch found
    (`0x1001d982`–`0x1001d990`), so the sphere gates nothing; whether there is
    a bubble to meet is asked later, when the round answers its contacts
    ([26-damage](../../26-damage/evidence/shields.md#a-round-meets-a-bubble)).
- **What the pass skips.** It passes over an entry whose flags carry 1
  (`0x1001c1e3`), and one whose first sphere's radius is still below 0
  (`0x1001c15a`).
  **Nothing sets that flag** (*read*, with a control). The flag is object
  `+0x30` bit 0; the constructor clears it (`0x1001f2c0`), the object's own
  slot 4 sets it (`0x1001fe10`) and slot 3 clears it (`0x1001fe00`), and slot 3
  is called once, by the object itself, at the end of message 4 with a non-zero
  argument — the detach (`0x1001f62d`). Neither body is referenced anywhere in
  `Control.dll` outside the vtable, and of every indirect call at `+0x10` in
  the install that passes no argument, **none** has a receiver that could be a
  collision object. The control is the same enumeration at `+0x8`, slot 2,
  which finds `AniMesh.dll:0x10001850` sending a message to the collision
  object the agent keeps at `+0x154`. So **no entry is ever skipped** in the
  shipped game.
- **Which pairs go on.** A manager keeps its **members** (`+0x20`, eight bytes
  each: the entry and its contact record; the count at `+0x24`) and, for the
  length of one pass, its **visitors** (`+0x30`, `+0x34`). The pass takes each
  member against every member before it, and each visitor against every member
  (`0x1001c1b7`–`0x1001c256`). A pair goes on only when one side has a contact
  record (`0x1001c1e9`) and the swept spheres touch within the frame
  (`0x1001e9f0`). The spheres swept are the **first** ones, the agents'
  (`0x1001c203`, `0x1001c206`). A unit against a tree, a stone, a building or
  another unit qualifies; two pieces of scenery never do, nor two buildings.
- **A mover standing on a building meets that building and no other**
  (*read* 2026-10-10). An object is a member of one manager, the first
  ancestor's that answers `0x203`: on becoming a child it leaves the one it was
  in (`0x1001fea0`, the manager's slot 6 with its id) and joins that
  (`0x1001fe40`, slot 5), and a unit on a building's face is the building's
  child. It is then no member of the world's manager, and the world's pass is
  what lists a mover as some building's visitor, out of a pair of its own
  members (`0x1001c222`–`0x1001c244`). So a mover on a building is handed to
  that building, the context of the pass it is a member of, with no swept test
  (`0x1001c1ae`), and to that pass's other members and visitors — units and
  rounds. Another building, a tree or a stone is never brought into it: none has
  a contact record, and a pair of two without one is dropped. It is what
  carries a mover over a bridge's join
  ([The cap where two halves meet](ground.md#the-cap-where-two-halves-meet)).
- **Nothing takes a unit out of the pair with the building it stands in**
  (*read* 2026-10-01). From the top of the pass (`0x1001c040`) the gates are
  the manager's own context entry's skip flag (`0x1001c04d`), each entry's skip
  flag and radius, the contact record and the swept test. A building's own pass
  hands every member and visitor with a contact record to the pair against the
  building with no swept test at all (`0x1001c1ae`–`0x1001c1b2`). Inside the
  dispatcher the one exclusion is a round against the **unit** that fired it:
  the owner's id and kind 4 both (`0x1001d6a9`–`0x1001d6c1`), so a building's
  own round is not taken out here. No child relation, property or door is asked
  before the push-out, which asks the door only face by face.
- **Handlers.** A pair one of whose entries has a handler (`+0x40`, slot 7)
  goes to it, the later entry's first (`0x1001c222`–`0x1001c244`); a pair of two
  with none goes straight to the resolve (`0x1001c246`). `+0x40` is **the
  object's own manager**, not the one it joined: the attach asks the object's
  owner for interface `0x203` (`0x1001f600`), and where it answers makes the
  object that manager's context (slot 4, `0x1001f616`). A building's agent
  answers and a unit's does not, so the handler is a building's alone, and its
  slot 7 lists the other entry as a visitor (`0x1001c500`,
  [Walking into a building](buildings.md#walking-into-a-building)). The
  manager an object joined is its `+0x1c` (`0x1001fe54`).
  A pair with no round goes to `0x1001daf0`, with **the larger sphere as the
  obstacle A and the smaller as the mover B** (`0x1001d647`), measured by the
  first spheres' radii. A must answer interface `0x25`, or the pair ends
  (`0x1001db07`).
- **The landscape** is the manager's context entry, kind 1. A unit meets it
  only through the map box ([below](ground.md#the-map-edge)); the ground search
  holds it up.

## How the push is worked out

Status: *read*.

**B's move.** The pair copies B's seven floats from its **second** sphere
where it has one, and from the first only where it has none
(`0x1001dc9d`–`0x1001dcb0`): a unit moves, is stopped and is pushed out as its
node sphere, not as the agent's. B's segment runs from that sphere's start to
its end, with its end moved by B's accumulated push this pass less A's
(`0x1001dcb2`). Every contact record's push is zeroed as the pass starts
(`0x1001c077`). A push P starts at 0:

1. **Faces stop B.** B's segment runs through A's level-0 faces (interface
   `0x18` slot 6). Triangles flagged 4 are passed, and so are batches flagged 8
   and, unless B's collision flags carry 4, batches flagged `0x200`. The filter
   has the round query's shape with triangle mask 4 in place of `0x24`
   (`0x1001db5f`–`0x1001dbb8`). If B's move runs against the struck face's
   normal, B's end goes back to its start and P becomes start − end
   (`0x1001dd42`).
2. **Small faces stop large movers.** A second query takes only batches flagged
   8 (`0x1001dbeb`). When the face it strikes has a shortest edge whose square
   is under 235 and B's class is 4 or more, or under 160 and B's class is 3 or
   more, B's end goes back to its start the same way (`0x1001deb7`,
   `0x1001deea`). **The class is the size class** (*read*).
   It is the first dword of message `0x201` through B's interface `0x10` slot
   26; interface `0x10` is the `MBehaviour` the agent build puts at `+0x17c`
   and files under that id (`AniMesh.dll:0x100034bd`, `0x1000361f`), its slot
   26 is `Behavior.dll:0x1000a490`, and variable `0x201` there answers
   `&[this + 0x960]` (`0x1000a533`) — the field set once at `0x10005e8f` from
   the machine's own slot 54, `0x1000cee0`. So the hero, class 2, is never
   stopped this way, and a class-3 or class-4 machine is.
3. **A's shape pushes B out** (`AniMesh.dll:0x1000d410`, *read*). B's sphere
   at its end goes to A's interface `0x25` slot 3, **its radius held to 7.5
   when B is a robot** (`0x1001df7a`–`0x1001dfb2`, the float at `0x1003c044`).
   The word the hold tests for `0x1000000` is B's **Type**: B's interface
   `0x10`, its `MBehaviour`, asked at `0x1001dde2`, and that interface's slot 14
   (`Behavior.dll:0x10008c50`), which answers `+0xafc`
   ([30-turrets](../../30-turrets/evidence.md#the-turret-decides-what-the-unit-is)).
   `0x1000000` is `CLASS_ROBOT`, on every robot's Type; an animal's is
   `0x20000000` and a building's carries `0x80000000`, so theirs go whole.
   Unlike the ground contact's hold this one has no 20 from which the radius is
   kept. The push it returns is added to P (`0x1001e007`):
   - **Gather.** The pose walk runs. Every node whose level-0 slot sphere
     overlaps B's sphere is visited (`0x1000dfe0`), and in it the triangles **the
     segment's filter of step 1 lets through**: the push-out hands its third
     argument to the walk over the triangles (`0x1000d56b`–`0x1000d581`,
     `0x10007e90`), which tests each batch and each triangle against it before the
     visitor sees them (`0x10007fdd`–`0x10007ff9`, `0x1000802d`–`0x10008043`). So a
     batch flagged 8, every doorway's quad, and a triangle flagged 4 are never
     gathered: they neither push nor hide. Each triangle that
     `0x1000e900` accepts, given the triangle, its plane and the sphere, gives a
     direction to B's centre and a distance, turned into the world
     (`0x1000e0c0`). The faces are kept sorted by distance. `0x1000e900`
     (*read*) passes over a triangle whose plane lies behind the centre or more
     than r in front of it. It projects the centre into the plane and keeps
     that point when it is inside the edges; otherwise it takes the closest
     point on an edge or a corner (`0x1000eb70`). So a face pushes only from its
     front, from its closest point.
     - **Which edge** (*read*, `0x1000e9a7`–`0x1000eb1e`). The edges are taken
       in the order a→b, b→c, c→a, each as (e × n)·(q − start) with e the edge
       made unit and q the projection. The **first** edge that gives more than
       0 decides alone; the other two are not looked at.
     - **That edge's point** (`0x1000eb70`–`0x1000ed4e`). The projection must lie
       within √(r² − h²) of the edge's line, h the height over the plane, or the
       triangle is passed over. Then t = (q − start)·e: below 0 the point is the
       edge's start and above its length its end, either of which must lie
       within r of the centre; between, the point is the foot on the edge at a
       distance √(s² + h²). So near a corner the first edge's end stands in for
       a nearer point through the next edge (*derived*).
   - **Hidden faces go** (*read*, `0x1000d7a5`–`0x1000dac0`). A face whose
     centroid, (a + b + c) ÷ 3, is hidden from B's centre by another gathered
     face is dropped.
     - **The order.** The faces are tested from the last, the farthest, to the
       first. A hidden face is taken out of both lists at once
       (`0x1000dade`–`0x1000db57`), so it hides nothing after. Each is tested
       against every other face still in the list, from the last.
     - **The crossing** is `Ngi32.dll`'s `g_FastProc` slot `+0xb4`, whose
       generic build is `0x1001fa00` (set at `0x10003cca`): with p₀ in front of
       the face's plane or on it, it answers only a segment that runs against
       the normal and reaches the plane before p₁
       (`0x1001fa2a`–`0x1001fa66`). The test runs it from the centre to the
       centroid (`0x1000d8c5`). When the hider's batch word, record `+0x40`,
       carries 2, it runs it both ways, centroid to centre first
       (`0x1000d86c`–`0x1000d8a4`).
     - **Inside the hider** (`0x1000d8d3`–`0x1000dab8`). The crossing is
       measured in the plane that drops the normal's largest axis, x before y
       and either before z on a tie. Each edge in the order c→a, a→b, b→c gives
       the cross product's component on that axis times the normal's. The
       first edge within 1e-5 of 0 (the float at `0x1002097c`) hides the face
       at once, whatever the others give; one below 0 does not hide it; three
       above 0 hide it.
     - **Floors hide too.** The test reads no triangle flag, so a floor, flagged
       2, hides a face behind it before the filter below takes the floor out.
     - **The record** (`0x1000d61b`–`0x1000d765`, 0x48 bytes): the three
       corners, the normal twice, the plane's −n·a, the batch word `+0x40` and
       the triangle word `+0x44`.
   - **Filter.** What is left is filtered by batch and triangle flags. The
     batches go as in step 1. The triangles go by a third filter of the pair's:
     flagged 4, and **flagged 2 unless B's collision flags carry 8**
     (`Control.dll:0x1001db2b`, `0x1001dbce`). The pair passes that filter as the
     push-out's fourth argument (`0x1001dfdb`), and the push-out tests every face
     against it (`AniMesh.dll:0x1000db93`). What this one adds to the gather's is
     the floors, which have hidden what is behind them by then.
   - **Accumulate**, nearest first (`0x1000dd7d`–`0x1000def8`). Take a face
     with unit direction d and depth p = r − distance, and let s = P·d. If
     s < p, take d′ = d − (d·P)P ÷ |P|², the part of d square to the push so
     far (d′ = d while |P|² ≤ 1e-4). Then P += d′ × (p − s) ÷ (d′·d), or
     P += normalised d′ × (p − s) when |d′·d| ≤ 0.002. So P meets each face's
     depth without undoing the faces before it.
   - **Clamp.** P is held to 4r (`0x1000df50`, `0x10020970`).

## How the push is shared

Status: *read*, and *measured*.

**Sharing the push.** P under 1e-6 in squared length is no contact. Otherwise P
is shared by **mass squared** (`0x1001e0db`), the owner's property 0x7c copied
to the collision object on message `0x1c` (`0x10020038`). B moves by
P × m_A² ÷ (m_A² + m_B²) and A by −P × m_B² ÷ (m_A² + m_B²). A side with no
contact record does not move, and the other takes all of P (`0x1001e05f`). So
a unit meeting a tree, a stone or a building takes the whole push. Each moved
record gains flag 8.

**The mass is what the machine weighs** (*read*, and *measured*). Property
`0x7c` is one of the 37 the control system's own property interface implements
([13-control](../../13-control/evidence.md#the-property-interface-is-not-where-the-names-are));
all the addresses here are `Control.dll`'s. `id − 1` indexes the byte table at
`0x1000e5e8` into the jump table at `0x1000e554`, and 124 shares its case with
104 and returns `&control[+0x538]` (`0x1000e0ac`). `+0x538` is where the weigh
routine accumulates ([Load](speed.md#load)): it is zeroed at
`0x1000fadb`, each node's density × volume and armour's weight over its area
are added at `0x1000fbba` and `0x1000fc3f`, and the spare payload is the
authored payload plus the chassis's body less it (`0x1000fc57`). It is the
"Weight" the stat panel shows × 0.001 in t, and it is **not** the file's +124:
that is the authored payload, which property `0x88` hands out from
`[+0x46c] + 0x68` (`0x1000e17a`).

- *Measured*, over the shipped assemblies: **all 382** units under `UNITS`
  weigh something, from **271 kg** (`s_arah`, an `A_L_04` animal) to
  **4,804,877 kg** (`m7_tow`, the Small Tower on `R_B_06`), and by size class
  2,523–3,501 (class 1), 271–76,155 (2), 16,510–40,511 (3) and
  43,367–4,804,877 (4).
- **A static object answers nothing.** The mass field starts at 0
  (`0x1001f2c3`) and only message `0x1c` writes it, from the owner's property
  `0x7c`; a tree, a stone or a bridge carries no control system to answer it.
  It never matters: neither has a contact record, so it takes none of the push
  anyway.
- *Derived*, on Mission 01: the hero weighs **3,300 kg** and `tut1_e1`
  **3,239**, so a push between them is shared almost evenly — 0.491 of it to
  the hero. The neutral flyer `tut1_mf1` weighs **25,699**, so a push between
  the two gives the hero **0.983** and the flyer 0.017: the hero is shoved
  aside and the flyer hardly moves.

## Where it falls in a frame

Status: *read*, and *seen*.

**When it happens** (*read*,
[26-damage](../../26-damage/evidence/hits.md#the-hit-test)). The world's takt (`World3D.dll:0x10006bf0`) sends every object
message 1, and the control system's tick moves the machine. Then the pass runs,
and **the push is the pass's last act**: for each member whose contact record's
flags are set, last member first, it calls the object queue's slot 8 with
message 6 and sub-code `0x1b` (`Control.dll:0x1001c2e7`–`0x1001c318`; the queue
is what `GetQueue` hands the manager, `0x1001ce3d`). Slot 8
(`World3D.dll:0x10006460`) is no post. It finds the object in the registry and
sends it the message there and then (`0x10006a80`). The post is slot 7
(`0x10006090`), whose records wait in a list the takt delivers only after
message `0x1c` (`0x10006cf9`–`0x10006d5f`). So the frame is **the move, the pass with its push,
and then the ground contact**: the push lands before this frame's contact, and
the contact holds the body where the push has left it.

**The ground contact is message `0x1c`** (*read*). The control system's message
switch (`Control.dll:0x10007cc2`, messages `0x14` to `0x1c`) sends `0x1b` to
slot 23 (`0x10007cda`, the push below) and `0x1c` to slot 24 (`0x10007d03`).
Slot 24 (`0x1000cb80`) runs the ground contact (`0x1001a450`) for an agent of
kind 4, a unit, at `0x1000cb98`, the ground contact's only caller. So:

- **it runs once a frame, not once a state step:** after the move, the
  collision pass and the push;
- **its dt is the frame's:** the machine tick keeps the milliseconds since its
  last at `+0xe8` (`0x1000bcfd`–`0x1000bd03`), and the lift's fall reads that
  × 0.001 (the float at `0x1003c018`, `0x1001b41b`).

**The machine takes the push** on message `0x1b` (`0x1000c990`, slot 23),
for record flags 8 or `0x10`, by moving its position — the velocity is
kept:

- with state bit `0x4` the push is made **horizontal**: its z is dropped and
  x and y are scaled up to keep its length, at most ×4 (`0x1000ca44`) — unless
  the machine's parent is of type 3 and the push points down, when it is
  taken whole (`0x1000c9eb`);
- without bit `0x4` it is taken whole.

**Where the frame is drawn** (*read*, and *seen*). After all of it. The mission
loop calls `stdCalculateGame` (`iron3d.dll:0x1005ea69`) and then, on the same
pass, `stdRenderGame` (`0x1005ed4e`), and the takt runs whole inside the first
(`World3D.dll:0x10013a69`). Each of the three hands the mesh its matrix as it
moves the body, through the agent's `IGameObject` slot 7 (`AniMesh.dll:0x10001fb0`;
the mesh copies the answer to its `+0x164` and marks its walk due,
`0x100072bd`–`0x100072de`): the tick its phase pose (`Control.dll:0x10005a85`),
the push (`0x1000cb6b`, once it has added itself to all three of the body's
matrices) and the contact (`0x10015f0f`). So **what is drawn is the contact's
answer to the push**. A push down on a building's floor is lifted back in the
frame it lands in, by the contact's lift straight up, and only what the push
moved sideways shows. C02 M03's medium walker under the Small Warehouse's ceiling
([Walking into a building](buildings.md#walking-into-a-building))
stands where its legs hold it in every frame: no dip to see, which
is what "Let's Play - Parkan: Iron Strategy, Part 4" has at 60 fps (1:43,
15:13–15:15). openparkan runs the four in this order.

**The machine stands between its step's two ends all this while** (*read*). The
body keeps three matrices: where its step began (`+0xf0`), where it ends
(`+0xb0`) and where the tick has put the mesh between them (`+0x130`). The push
(`0x1000cb6b`) and the lift (`0x10015e7f`–`0x10015f03`) are added to all three, so
neither is undone as the step plays on. The collision object takes its spheres
from the mesh's matrix: where the last contact left it as message 1 reaches the
agent, before the control's tick, and where the tick has put it straight after,
the agent handing the object `0x1c` at the end of its message 1
(`AniMesh.dll:0x10001410`–`0x1000145f`, `Control.dll:0x1001fec0`, `0x10020010`). So
the segment a unit is stopped along is what it has moved since the last frame's
contact, and no more. Everything else that asks for a unit's place gets the same:
a door opens for a flyer up to a state step, a quarter of a second, later than for
the place its step ends.

**Between the two ends the way depends on the state** (*read* 2026-12-13,
`0x10015a50`). A state with bit `0x10000`, one driven by velocity, is put a straight
share of the step's way along, the phase's (`0x10015af7`–`0x10015b5c`). Any other, a
walker's stride, is put where node 0's own animated travel has got to at that phase
(`0x10015b65`–`0x10015ca7`), which the step was made from.
- **What the travel is** (*read* 2026-12-15). The tick hands the routine the phase s
  and the pose's weight w at s (`0x100059a0`, the eased w the mesh plays). The routine
  asks the mesh's slot 32 (`AniMesh.dll:0x10005df0`) for node 0's translation in the
  pose the mesh plays now — the slot poses the first node record whatever node it is
  asked for, and scales by the mesh's scale — and takes away where the step's frames
  start node 0: (1 − w) × the state's `+0x68` + w × its `+0x84` (`0x10013a60`,
  `0x10015f80`). Those two are node 0 at pair A's first frame and at pair B's, which
  the stride pass measures with the strides (`0x10019df0`: `+0x58` stride A, `+0x64`
  its length, `+0x68` A's start, then `+0x74`, `+0x80`, `+0x84` for B). The difference
  is turned by the step's start matrix and the phase's share of its turn, slerped from
  the identity (`0x1003b0a8` slot `0x44`), and added to the start's translation. At
  s = 1 it is the blended stride the step moved the body by.
- **Which states** (*measured*). Of the install's **1690** states, **889** carry
  `0x10000` — every one of the 421 fixed states among them, so no building, tree,
  stone or round is drawn this way — and **801** do not, all in twelve controllers:
  450 in nine of `bases.rlb` (`r_b_01`, `r_b_05`, `r_b_06`, `r_h_01`, `r_h_02`'s 33 of
  105, `r_h_03`, `r_l_01`, `r_m_01`, `r_t_01`) and 351 in the animals `a_a_l1`,
  `a_a_l4` and `a_a_l5`.
- **How far the two part** (*measured*, node 0's translation over each state's frames
  against the straight line between its ends, at w 0 and 1). On the hero, `r_h_02`,
  not at all; nor on `r_b_01`, `a_a_l4` or the three one-state targets. More than
  5 cm on 115 states: 47 of `r_b_05`'s, up to 10.6 m on its anchor 51, whose frames
  66–78 carry node 0 out 11 m and back; 32 of the Small Walking Chs's, whose run
  (state 82, frames 123–131) carries it 13.66 m forward and **2.6 m up by the
  stride's middle** — a bound; 16 of the Medium's, surging 2.4 m ahead of the
  straight share; 8 of `a_a_l1`'s, up to 2.5 m; 8 of `a_a_l5`'s and 4 of the Tiny
  Spider's, by 0.09 and 0.11. Drawn along its animation a walker's planted feet stay
  where they stand, which the straight share slid by the same amounts (*derived*).

openparkan draws a state without `0x10000` along node 0's animation
(`Walker::drawn`); the ground contact and the pair take the body from that place, as
they take it from the mesh's matrix in the game.

## What it comes to in play

Status: *read*, *measured* and *derived*.

So units slide around each other's meshes, the lighter one giving way, and
no collision costs speed or life. Every geometry step reads level 0: no `.bas`
polygon, areal or fifth slot (the first-person view's geometry, see [07-objects](../../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws))
takes part in this pass.

**A straight-up push goes nowhere** (*derived*). A walker pressed up by a floor
under it has almost no x and y to keep, so even ×4 moves it next to nothing.
On a slope, though, the push keeps a sideways part. A machine standing on a
building is the building's child
([Finding the ground](ground.md#finding-the-ground), step 7), and its collision
object is then in the building's own manager, whose pass the world's runs: the
building's faces push it too
([Walking into a building](buildings.md#walking-into-a-building)).

*Measured*, the spheres on Mission 01. The first is the parts' header spheres
joined as `0x10009510` joins them, times the placement's scale; the second, a
unit's alone, is its node sphere as the pair hands it on:

| object | the pass's sphere | the pair's | level-0 triangles | flagged |
|---|---:|---:|---:|---|
| the hero, `tut1_p` | 2.18 | 1.59 | 688 | none |
| `l_targ` / `M_targ` dummies | 5.22 / 15.45 | 6.13 / 7.5, of 16.74 | 104 / 174 | none |
| `tut1_e1`, `helic`, `tut1_mf1` | 2.72, 2.45, 5.98 | 1.86, 1.81, 4.84 | 756, 812, 1054 | none |
| `s_tree_29` | 3.43 | | 178 | none |
| `s_tree_04`, scaled | 43.5–65.2 | | 404 | 192 flagged 4, its leaves |
| `s_stone_05`–`_10`, scaled | 41.2–78.9 | | 52–86 | none |
| `m_bridge` | 61.9 | | 230 | 16 flagged 2, 18 flagged 4 |

The hero is the smaller sphere against every one of them, so it is always the
mover. Its sphere is pushed out of their triangles, and its segment is
stopped by their faces. A leaf never stops it.

## Which doors a unit fits through

Status: *measured*.

**The pair's sphere is what fits a door** (2026-10-01, over the
missions' units, the AI's designs and `fortif.rlb`'s doors).

- **The units.** The missions place 296 units of **148** models, **143** of
  them robots by their Type and 5 animals. The node sphere is the smaller of
  the two on 136. It is over 7.5 on **28** robots, all 28 held to 7.5 in the
  pair; the ground contact keeps two of those whole, `51_alien` at 40.97 and
  `42_mons` at 29.92, the only robots at 20 or more. The animals' go unheld:
  2.19 (`tushka`) to 29.04 (`l_arah`).
- **The AI's designs.** `UNITS\UNITS\AI\` holds 77 assemblies, **70** robots and
  7 buildings. The **15** on a large chassis have agent spheres of 10.79 to
  14.20 (`AI_LS_31`, the largest) and node spheres of 8.17 to 9.65, every one
  held to 7.5.
- **The doors.** A door is its class-12 component's node, and its opening the
  box of that node's level-0 triangles at rest — the ones flagged `0x10` where
  the node carries any ([07-objects](../../07-objects/evidence/meshes.md#stream-7-is-the-per-face-record)). There
  are **56** on 20 controllers:

  | door | wide | high |
  |---|---:|---:|
  | Large Factory `fr_b_plant`, front `i05` | 22.1 | 15.4 |
  | Medium Factory `fr_m_plant`, front `i05` | 19.2 | 12.9 |
  | Small Factory `fr_l_plant`, front `i05` | 15.4 | 7.6 |
  | the three factories' side doors `i19`, `i21` | 11.5 | 5.9 |
  | Small Bunker `fr_l_bunker`, `i03` | 9.8 | 5.8 |
  | Medium and Large Bunker, front `i02` / sides `i05`, `i07` | 9.1 / 8.1–8.2 | 5.7 / 5.8 |
  | the mines' `i02`, `i06`; the warehouses' `i10` | 9.1; 9.5 | 5.8 |
  | the institutes' `i08` / `i02`, `i05` / `i12`, `i14` | 11.5 / 11.0 / 7.6 | 6.2 |
  | Small Generator, four leaves in two pairs | 6.2–6.8 each | 5.7 |
  | Light and Medium Tower `fr_b_tower`, two leaves / `fr_m_tower` | 5.8 each / 7.7 | 6.8 / 6.3 |
  | the ruin `fr_b_ruin`, four leaves in two pairs | 9.1–9.6 each | 7.7 |

- **Against the factory that builds them.** A factory builds no chassis larger
  than itself, and what it builds walks out by its front door. The small and
  medium robots pass theirs by either sphere: of the 106 placed models on a
  tiny, small or medium chassis only two have an agent sphere wider than the
  Small Factory's 15.4 or the Medium's 19.2 — the target `M_targ` at 15.45 and
  the monster `41_mons` at 14.75, neither of them built. The large ones do not.
  Of the **37**
  placed models on a large chassis the agent sphere is wider than the Large
  Factory's 22.1 m door on **20**, the node sphere unheld on 10, and the pair's
  on **none**. Of the AI's 15 large designs it is the agent sphere on **10**,
  and on the other five its diameter is 21.6 to 22.06; the pair's 15 m leaves
  3.5 m on either side.
- **The LSW-3 Warrior** the AI builds on C03 M02, `AI_LS_10.dat` on `R_B_01`:
  an agent sphere of 13.72 about (0, 0.94, 2.39) and a node sphere of 9.58
  about (0.01, 0.14, 0.28), its origin 2.95 over its feet. The agent sphere
  would top out 19.1 over the floor under a 15.4 m lintel; the pair's, at 7.5,
  tops out at 10.73. *Measured on openparkan's engine*: pushed out by its agent
  sphere the walker stood at the hall's door for the whole mission, pressed 2 m
  into the floor, its Leave given again every 10 to 20 s; by the pair's it is
  out on the landscape 3.5 s after it is made and at its Leave's goal, 74 m
  off, in 12.
- **Under a bunker's lintel.** A small walker on `R_L_01` (`21swlk1`) stands
  with its origin 1.63 up: its agent sphere, 3.45, tops out at 5.55 and its
  node sphere, 2.20, at 3.75, under doors 5.7 to 5.9 high. A medium walker's
  node sphere (`22mwlk1`, 3.92) tops out at 6.34 and a large one's at 10.73, so
  neither passes a bunker's, a mine's, a warehouse's or a factory's side door.
