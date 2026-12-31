# History

## Closed on this page

- **Q:** Whether anything charges for an upgrade outside `M_Task_Upgrade`.

  **A:** Nothing
  does.

- **Q:** What the ore setter does when a building's cost exceeds what the builder
  holds.

  **A:** It stores the negative result.

- **Q:** Whether a builder ever fires its beam, and how often the sphere's kill
  repeats.

  **A:** Nothing fires it; the kill repeats every 250 ms.

- **Q:** The values of `Build_SpeedPercent` and `Transport_SpeedPercent`, and any
  reader of `Build_BuildDistance`.

  **A:** 1.0 and 1.0 (already in
  [24-motion](../24-motion/evidence/driving.md#how-the-ai-asks-for-speed)); nothing reads
  the distance.

- **Q:** What a transport does after waiting at a full storage.

  **A:** Goes back to the
  mine once the storage has more than 0.5 free.

- **Q:** How the point beside a building an upgrade walks to is drawn
  (`0x100338a0`).

  **A:** **read**: about the building's construction sphere, across
  the ground. A builder already 20 to 70 past it stays; otherwise up to 100
  points at a random bearing, 30 to 65 past the sphere, the first the walker takes
  at `Go_SpeedPercent`; with none the task fails at its start. It has arrived once
  its walker is done
  ([The point beside the building](evidence.md#the-point-beside-the-building)).

- **Q:** Where a transport a full storage turns aside goes: up to 100 random points
  within 30 of the unloading place, walked at a quarter of its speed.

  **A:** **read**,
  and the premise corrected: within 30 on each axis of its **mine's** first exit,
  the routine reading the mine pick's fields, at a quarter of its top speed; the
  first point the walker takes, and with none it sets off for the mine. On the
  medium and large mines that exit is the far side, 100.6 and 107.8 m from the
  loading place; on the small mine it is the nearest, 45.6
  ([Transporting ore](evidence.md#transporting-ore)).

- **Q:** What a mine's "ToMine", the amount of the lodes within 250, does to its
  output ([31-packages](../31-packages/evidence/tasks.md#mineral-lodes)).

  **A:** It bounds the digging and never scales it: the task ends, "All Ore mined...",
  when what is left is no more than a takt's dig — and since a takt raises the
  total and lowers `ToMine` by the same dig, that bound bites at **half**, so a
  mine yields about `ToMine / 2` or 500, whichever is less. Only the ore dug
  comes off `ToMine`, and all 15 placed mines sit on 999,999 or more, so no
  shipped lode runs out
  ([23-economy](../23-economy/evidence/mission-03.md#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it)).

- **Q:** What the pick's query record (first word `0xa`, `iron3d.dll:0x10035e82`) asks
  the world's segment query for, so which objects stop the cursor's ray.

  **A:** **read**: `[0xa, 0, 0, 0, 0, 0, 0, 0]`, classes 1 and 3, the landscape and the
  buildings, with nothing excluded. A unit, a tree or a stone does not stop the
  ray; a building's shell and a lake's sheet do. On Mission 03 that is the ground
  and its 4 buildings, and not its 6 units; the outer camera's `0x41a`, the one
  other slot-7 query in `iron3d.dll`, is the control
  ([42-selection](../42-selection/evidence.md#what-stops-the-cursors-ray)).

- **Q:** That interface `0x303` is the hall way and what its vertex bit 1 marks, which
  `IsPlacementValid` tests against the system areal map's `+0x20`; and what its path
  search asks.

  **A:** **read**: `0x303` is the hall way the agent build files at `+0x180`
  (`AniMesh.dll:0x1000350c`), the bit is flag 1, an **exit**, and every exit must stand
  on a walkable areal; the path is the walker's own search from the builder's place to
  the sphere's centre, gated by its size class and crossing no flyer's link. All 12
  first buildings carry a hall way, 55 exits in all, and on Mission 03 the two steps
  refuse 16 of the 205 storage sites the rest of the test passes
  ([The path and the exits](evidence.md#the-path-and-the-exits)).

- **Q:** Which state each sphere code opens, where an action-5 effect is placed, and which
  classes the sphere's kill takes.

  **A:** **read** and **measured**: the planner's paths
  through all 30 building controllers start the sign looping on code 1, the ray and
  the dome once through on 2, the dome backward on 0 and 10 and forward on 8; an
  action-5 effect stands in a world frame at the sphere's centre whose first axis is
  up, the sphere's radius long; and the kill takes classes 2, 4 and 10 — units, trees
  and stones — sparing the invulnerable
  ([What the building's controller does with the codes](evidence.md#what-the-buildings-controller-does-with-the-codes)).

- **Q:** How the world's query (the controller's `+0x44` slot 3) decides that an object lies
  inside the kill's sphere — by its origin, its bounding sphere or its nodes.

  **A:** **read**: by its bounding sphere. `IWorld` slot 3 (`Terrain.dll:0x10025f40`) walks
  the object tree from the landscape and takes an object of a masked class when its own
  sphere (interface `0x18` slot 9) and the construction sphere meet in three
  dimensions (`0x10025d10`); what answers class 2 is a `WPNS` agent, and none of the
  five `WPNS` records can be loaded or is named anywhere but `objects.rlb` — 0 of the
  864 placed objects, against a control that finds a `BULL` record in `guns.rlb`
  ([The kill](evidence.md#what-the-buildings-controller-does-with-the-codes)).

- **Q:** When a code's groups run, and what actions 1 and 2 do.

  **A:** **read**: at the
  controller's next step, since `IControl` slot 19 only stores the code
  (`Control.dll:0x10004800`); the states on the way play one step apart, 250 ms, and
  the code-0 anchor's step is 4.375–5 s, so an upgrade's code 8 waits up to 5 s.
  Actions 1 and 2 hide and show the building through `IAnimation` slot 8's node flag 1,
  which the mesh's draw passes over
  ([A code takes effect at the controller's next step](evidence.md#a-code-takes-effect-at-the-controllers-next-step),
  [Actions 1 and 2](evidence.md#actions-1-and-2-hide-and-show-the-building)).

- **Q:** What the game's `+0xe4` byte is (`0x10033d36`), under which a placement within
  400 of one of the level's `+0x728` records turns red.

  **A:** **read**: the network
  game's, set only from parameter mode 2, which the menus write only on the way to
  `multi_login`; the records are the clans' base points from `data.tma`, and the walk
  passes over the builder's own clan and any whose byte `+0x64` is set, which only
  *"%s joined the game"* sets. Single play never applies it: Mission 03's lode lies
  65.1 from the neutral clan's base, and the recording's mine there is green
  ([Its colour](evidence.md#the-model-under-the-cursor)).

- **Q:** Whether holding `,` or `.` turns the model again on the key's repeats.

  **A:** **read**:
  it does, a step a repeat ([Turning it](evidence.md#turning-it)).

- **Q:** What the site shows of an unfinished building before the dome: the recording's
  views of the mine are distant or behind it.

  **A:** **seen**: nothing of it, until code 0
  places it ([Building a building, tick by tick](evidence.md#building-a-building-tick-by-tick)).

- **Q:** What the seven other routines of `AniMesh.dll` that test bit 1 at `+0x14` leave out
  of, and so whether a hidden building still stops a ray or is struck
  ([Actions 1 and 2](evidence.md#actions-1-and-2-hide-and-show-the-building)).

  **A:** **read**: six read node records, and the seventh (`0x1001db51`) tests a C runtime
  routine's argument. They are the subtree draw (`0x100101d0`), the segment query's
  node visitor (`0x10010dc0`), a point-inside test (`0x100106d0`), the two walk-face
  queries (`0x1000ce90`, `0x10015b60`) and the push-out (`0x1000dfe0`), and each
  passes a hidden node over. The sphere (`IMesh2` slot 9, `0x10014580`) reads no
  node. So a building going up stops no ray and no round and is not stood on, but
  the object pick still takes it by its sphere, as kind 2
  ([26-damage](../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of),
  [42-selection](../42-selection/evidence.md#what-a-building-going-up-is-left-out-of)).

- **Q:** Why a clan whose byte `+0x64` is set — only *"%s joined the game"* sets it — no
  longer keeps a network placement 400 from its base point, while one no player has
  joined does (`0x10033de4`); the byte's other readers are not followed.

  **A:** **read**, narrowed: the byte has no other reader (one `0x788` displacement in
  `iron3d.dll`, the writer; one read among the 98 pointers into the clan array and
  the 51 loops stepping 0x68, the walk's). "Joined" is a player DirectPlay creates in
  the running session who matches no departed player by name and password, taking a
  free slot (`World3D.dll:0x100070ca`, `0x10005a50`): message 5, which also clears
  the slot's computer flag. Returning (6) and leaving (7) hand the clan's SuperAI 1
  or 2 and never clear the byte. So the rule spares only a clan a joining player
  has taken; why is not read (that it guards the bases the computer plays is
  *inferred*).

  **Q:** Whether the players present as the game starts
  count as joining.

  **A:** **Read** 2026-12-15: on the host, every one does. Each
  machine makes its DirectPlay player in `Run` just before `stdInitGame`
  (`0x1005c989`, `0x1005cadb`), and a client's start waits on an echo, `0x3eb`,
  which the host sends from one routine (`World3D.dll:0x100088f0`). That
  routine is the host's check in the create-player handler that raises 5. So
  on the host every human clan is marked as its player arrives, and the host's
  own slot comes as message 4, which leaves the byte alone. A client drops the
  system messages queued before the echo (`0x100075d8`), so there the byte
  marks only players who came after it (*inferred* in part). Message 10, a player's data, sets the
  session table's player flag on the host without the byte. Network play only:
  the engine plays single play and needs nothing of it
  ([Its colour](evidence.md#the-model-under-the-cursor),
  [Every player but the host joins this way](evidence.md#the-model-under-the-cursor)).

- **Q:** Whether the game refuses a Small Research Center everywhere on Mission 04, or the
  posing or the areal test is off on that map.

  **A:** **measured**: neither is off. The
  exits stand on the root node 80 m out, just past the outer ring; the same posing
  puts 1,109 of the 1,137 exits of the 166 placed hall-way buildings on walkable
  areals, the mission's own research centre's 3 of 3; and a 5 m grid at 64 turns
  finds 12 sites, where the 20 m grid at eight turns found none
  ([The path and the exits](evidence.md#the-path-and-the-exits)).

- **Q:** How `StartCheckMaxBasementAngle` triangulates the basement between its
  rings.

  **A:** **read**: as the constrained Delaunay triangulation of the ring
  between the two `.bas` rings, their edges its only constraints, the faces
  between them labelled 1 and measured (`0x100150f0`,
  [The test](evidence.md#the-test-isplacementvalid)).

## Closed from the queue

### Motion, ground and controls

- **Q:** What becomes of a unit hung on a building that is taken out of the world.

  **A:** closed 2026-12-29, raised 2026-12-28 from the flyer's line: **it is deleted with the building, and nobody is left there to be.**
  An agent's destructor begins with its children and calls `DeleteGameObject` on each (`AniMesh.dll:0x100011b0` → `0x100174a0`), and a building's destructor with its agent (`Terrain.dll:0x10056da0`), so such a unit
  goes at once and without dying. openparkan gives it back to the landscape. It can happen in single play, where the line doubted it: an upgrade deletes the old building at 50 s (`Behavior.dll:0x10033703`).
  But the dome kills every unit in the construction sphere every 250 ms until then, but for an invulnerable one; the builder at work, which is one, waits 20 to 70 m outside; and **0 of the 697 units** the 29
  missions place are, where the control, their 167 buildings, has one. The other calls that delete a building take one just made and refused. *The player says the same of the dome*, and that an overlap should not come up,
  as the game takes no builder's input until a construction is done. For one builder the read agrees; for two it does not, and that remainder is in the queue under AI, scripts, packages and economy.
  *Corrected with it*: a refused build is not told to the player, where [32-builder](evidence.md#building-a-building) had the game told; its callback is filed as 0 (`iron3d.dll:0x10075c0d`)
  ([24-motion](../24-motion/evidence/ground.md#finding-the-ground), step 7; [32-builder](evidence.md#upgrading-a-building)).

### AI, scripts, packages and economy

- **Q:** [M14] How the point beside a building an upgrade walks to is drawn (`0x100338a0`)

  **A:** closed
  2026-12-05, read, and the engine was wrong: **30 to 65 past the building's construction sphere, and
  none for a builder already 20 to 70 past it.** The upgrade's start (`Behavior.dll:0x100333b0`) asks
  the building's `IBuilding` slot 15 with 2, its construction sphere in the world (`0x10033905`), and
  measures across the ground (`0x10020f70`); a builder more than r + 20 and less than r + 70 out
  (`0x1005960c`, `0x10059aa8`) is given no walk. Otherwise up to 100 tries (`0x10033a08`), a bearing of
  `rand()` ÷ 32767 × 12.566392 (`0x10059a4c`) and a distance of `rand()` ÷ 32767 × 35 + r + 30
  (`0x10059a70`, `0x10059768`) on `Behavior.dll`'s own `rand()`, each handed to the walk-to-a-point
  routine (`0x10001960`), the first `SetTarget` takes being the walk; all 100 refused, it logs
  *Cannot find place where to upgrade* (`0x10033a11`) and the start fails (message `0x101`,
  `0x100333f6`). It is there when its walker is done (`0x10033502`). The engine drew one ring 20 past
  the building's own sphere, 77 tries, the last kept, and arrival within 10; the C03 M01 upgrade test
  passed either way, and a new one tells them apart. *Coordinator re-read*: the six floats
  ([32-builder](evidence.md#the-point-beside-the-building)).

- **Q:** [M12] Where a transport a full storage turns aside goes

  **A:** closed 2026-12-05, read and
  measured, the engine wrong, and **the premise wrong: it waits by its mine, not the storage.** When
  the storage had less than 0.1 free as the tick began (`Behavior.dll:0x100322fd`) it steps aside
  (`0x1003230e`) to the place the task's `+0x58` and `+0x60` name (`0x10032330`), which the mine pick
  fills (`0x10032a00`, Type `0x80000004` pushed at `0x10032a20`), not the storage pick's
  `+0x64`–`+0x6c`: `+0x60` is the mine's **first exit** by vertex order, `MHallWay` slot 13,
  `GetBestVertexOfType` (`ArealMap.dll:0x1000a7e0`), whose loading-place argument goes only to its
  log. Each try is that exit plus (`rand()` ÷ 32767 × 2 − 1) × 30 on x and then y, 100 at most, walked
  at a quarter of its top speed (`0x10059aa4`, used at `0x1003232a`); all refused, it heads for the
  mine (`0x10032415` → `0x10032734`), and while it waits it asks its walker nothing new. *Measured*
  across the ground: the first exit stands 45.6 m from the loading place on `fr_l_mine`, where it is
  also the nearest, and 100.6 and 107.8 m on the medium and the large mine, whose nearest are 52.2
  and 45.6, each model 5 of the 15 placed mines. The engine waited where it stood; Mission 03's
  transport now steps aside within 30 of the new Small Mine's first exit, 333 m at 5.7 m/s of its
  24.0. *Coordinator re-read*: the two loads at `0x10032330` and the mine's Type
  ([32-builder](evidence.md#transporting-ore)).

### Mission 03, *The Field Base*

- **Q:** [M12] The site test's path search and its hall-way areal test (interface `0x303`, vertex bit 1)

  **A:** closed 2026-09-22: `0x303` is the hall way (`AniMesh.dll:0x100034fe`, `0x100018fc`), and the path is the walker's own search (`0x10020910`) from the builder to the sphere's centre, not flying and gated by the builder's size class; step 6 asks every exit to stand on an areal whose `+0x20` word is set (`0x1000bf65`). All 12 first buildings carry a hall way, 55 exits. On Mission 03 a storage passes at 189 of the 205 grid sites that passed without the two steps, all 16 refused for an exit off walkable ground (3 with no path besides; the path alone refuses none); control: the posing puts Tut_2's exit 67 where docs/24 has it. The engine passed every site; it runs both steps now ([32-builder](evidence.md#the-test-isplacementvalid)). One consequence is a line [below](README.md).

- **Q:** What the game's `+0xe4` byte is, under which a site within 400 of one of the level's records turns red; whether holding `,` or `.` keeps turning the ghost.

  **A:** closed 2026-09-28. **The repeat was stale**, answered by `de98f00` on 2026-09-22 and never ticked: a repeated key-down is taken as a new one, and 741 and 742 add or take 0.05 each time (`0x100725a7`, `0x100725dc`). **`+0xe4` is the network game's byte**: its only writers are the constructor's 0 (`0x1005c500`) and `Run`'s mode == 2 (`0x1005c74e`), and the one menu write of mode 2 (`0x10029075`) leads to `multi_login`. The `+0x728` records are the clans' 0x68-byte records, `+4`/`+8` the clan's base point from `data.tma` (`MisLoad.dll:0x10001320`); the walk (`0x10033d80`) skips the builder's clan and any clan marked joined. Single play never applies the rule — Mission 03's lode lies 65.1 from the neutral clan's base, and the recording shows the mine green there at 184 s — and the engine does not ([32-builder](evidence.md#the-model-under-the-cursor)). docs/34's *derived* "a network game" is now read.

- **Q:** What an unfinished building looks like before the dome.

  **A:** closed 2026-09-28, **stale**: `85c6f00` (2026-09-22) answered it and this file was never ticked — *seen*, nothing of it: at 230–234 s the camera stands close on the site and shows the builder, the sign's rings, the ray and the dome over bare ground, and the mine stands only from 237 s. This round read how: the controller's action 1 hides the building's whole node tree and action 2 shows it (`IAnimation` slot 8, node flag 1, `AniMesh.dll:0x10005500`; the mesh draw skips a flagged node, `0x10014e57`) ([32-builder](evidence.md#actions-1-and-2-hide-and-show-the-building)).

- **Q:** [M12] Which state each sphere code opens, where an action-5 effect is placed, and which classes the sphere's kill takes

  **A:** closed 2026-09-22: played through the read planner on all 30 `fortif` controllers, code 1 starts the sign (mode 2), 2 the dome and the ray (mode 1) and stops the sign, 0 stops the ray and starts the dome in mode 3, 8 and 10 the dome in modes 1 and 3; 2, 8 and 10 kill every 250 ms from 0, 250 and 500 ms. A phase's code −1 is not sent, so a new building holds code 1 and its sign for 35 s, and an upgrade's first phase clears the area. Action 5's frame (`0x10002e0e`) stands on world z, the sphere's radius long, so the ray and dome stand up. The kill's mask is `0x414` — classes 2, 4 and 10 by the `1 << k` table at `Control.dll:0x1003b1a0` — through `ILifeSystem` slot 7, which spares the invulnerable: units, trees and stones fall, an upgrading builder stands. Engine wrong on all of it, fixed ([32-builder](evidence.md#the-construction-sphere)). Left: [below](README.md).

- **Q:** [M12] The construction sphere's remainder: a code's groups run at the controller's next 250 ms step, where the engine runs them as the code is sent; its actions 1 and 2; what object class 2, in the kill's mask, is; and how the world query decides what lies inside the sphere.

  **A:** closed 2026-09-28, all four. **Timing**: `IControl` slot 19 (`Control.dll:0x10004800`) only stores the code, and the machine runs states only while its clock is not ahead of game time (`0x1000c2a5`), so a code waits for the next step and the states on its path play a step apart — all 250 ms on the 30 `fortif` controllers but the code-0 anchor's 5,000, jittered on 29 to 4.375–5 s; the dome turns back 40.25 s in. **Actions 1 and 2 are not properties**: they call `IAnimation` slot 8 with node 0 and modes `0x200`/`0x201` (`0x10002936`, `0x10002954`), hiding and showing the building's node tree. **Class 2** is stored, not returned: an agent's slot 11 answers `+0x6d8` (`AniMesh.dll:0x10002fd0`), which the load sets to 2 from a `WPNS` tag (`0x100031b2`), and no shipped object is one — the five `WPNS` records name `weapon.rlb` members that are not there, and the 864 placed objects are `BTLU`, `FORT` and `STAT`; control, the same search finds the `BULL` record `bld_l_01`. **Inside** is sphere against sphere: `IWorld` slot 3 (`Terrain.dll:0x10025f40`) takes an object whose own bounding sphere meets the kill's in 3-D (`0x10025d10`). The engine was wrong on all four; a building's real controller now plays its codes, and a tree whose sphere reaches in falls on Mission 01 ([32-builder](evidence.md#a-code-takes-effect-at-the-controllers-next-step)). Left: [below](README.md).

- **Q:** With the site test's two steps, Mission 04 has **no** Small Research Center site: 0 of 7,225 20 m grid points at any of eight turns has all three exits, 80 m out, on walkable areals and a level basement besides. The mission captures its centre rather than builds one, so no play depends on it; whether the game refuses as widely, or the posing or areal test is off on that map, is not established ([32-builder](evidence.md#the-test-isplacementvalid)).

  **A:** closed 2026-09-29, **the ninth round's "no site" corrected: there are twelve**, and neither the posing nor the areal test is off. The three exits stand on the root node at (0, −80) and (±77.8, 54.7), 8–16 m past the `.bas` outer ring as the storage's and the mine's sit past theirs, but they make a triangle 155.6 m a side on a map only 9.7% walkable (78 of 737 areals). The 20 m grid at eight turns was too coarse: a 10 m grid at 32 turns finds 1 of 924,800, a 5 m grid at 64 turns **12 of 7,398,400**, in two patches about (670–705, 800–815) and (1025–1050, 1285–1330); the Enhanced Research Center's own site passes once it is taken away. Controls: the same posing puts 1,109 of the 1,137 exits of the 166 placed hall-way buildings on walkable areals, the Mission 04 centre's 3 of 3; on Mission 04 the test finds sites for the Light Tower (837 of 57,800), the Outpost (392), the Small Bunker (257) and the storage (12); and Small Research Center sites on Mission 03 (1,439 of 80,000) and Mission 02 (22 of 57,800). The engine was right. Whether the game shows the same few is not seen: Mission 04 gives the player no builder ([32-builder](evidence.md#the-test-isplacementvalid)).

- **Q:** What the seven other `AniMesh.dll` routines that test node flag 1 leave a hidden building out of, and so whether a building going up still stops a ray or is struck; the engine keeps it out of everything until code 0 ([32-builder](README.md#what-isnt-known)).

  **A:** closed 2026-09-29: the sweep finds 9 sites (the draw's two the control), and of the seven others six read node records — the subtree draw (`0x100101d0`), the segment query's node visitor (`0x10010dc0`, `IJointMesh` slot 10 under `IMesh2` slot 6), a point-inside test (`0x100106d0`), the two walk-face queries (`0x1000ce90`, `0x10015b60`) and the push-out (`0x1000dfe0`) — each passing a hidden node over; the seventh (`0x1001db51`) is a C runtime routine's argument. The sphere (`IMesh2` slot 9) reads no node. So **a building going up stops no cursor ray, sight ray or round, is not stood on and pushes no walker**, but the object pick still takes it by its sphere, answering kind 2, and its own kill never does (mask `0x414` has no class 3). Behavior's hall-way searches pass it over by the same flag: the refit's dock pick, a factory's creation vertex, the transport's mine and storage. **The engine was already right** — the queue's "out of everything" was loose, its pick answering kind 2 — and a test pins it ([26-damage](../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of)). Two remainders are a line [below](README.md).

- **Q:** Why the game spares a clan whose slot a joining player has taken from the network rule that keeps
  a new building 400 from another clan's base point, and whether players already in the session as the
  game starts count as joining

  **A:** closed 2026-12-15, the second half *read* and the first *inferred*:
  **on the host, every other player counts as joining.** Each machine makes its DirectPlay player in
  `Run` (`iron3d.dll:0x1005c989`, the net manager's slot 23, `Net.dll`'s CreatePlayer) just before
  `stdInitGame` (`0x1005cadb`), nothing received between, and a client's start (`World3D.dll:0x10013750`)
  waits up to 120 s for the host's echo `0x3eb`: of World3D's four uses of it, the wait's test and reply
  (`0x10007603`, `0x10007621`) and two sends in `0x100088f0`, the host's check of a new player, which
  only the create-player handler runs, and it raises 5 (`0x1000710f`). The host's own slot arrives as
  message 4 (`0x10014282`), which clears its computer flag and leaves the byte. So the host keeps its
  buildings 400 only from the computer's clans' base points; a client marks only players who come after
  it, its start dropping every system message queued before the echo (`0x100075d8`), that the ones
  already there are never announced to it *inferred* from DirectPlay. The controls: of 26 reads of
  World3D's callback pointer 24 are calls and only `0x1000710f` raises 5 or 6, where the same sweep finds
  docs/34's five 3s and two 2s; the computer flag has six stores and the player flag three. Why is not
  read; that the rule guards the bases the computer plays is *inferred*, the byte being set only where
  the slot's computer flag is cleared. Network play only; the engine needs nothing
  ([32-builder](README.md#what-isnt-known)).

### C03 Mission 02, *The Convoy*

- **Q:** **The builder's upgrade from close by.** An upgrade itself not run in the engine beside
  33:30–33:50

  **A:** closed 2026-12-18, read and seen, **the engine right.** `B_Sphere_Main`, flags `0x14`
  without 2, is not deleted at its end: mode 1 holds *t* at 1 (`Effect.dll:0x1000830e`) and the window
  test takes both ends in (`0x100105ff`–`0x10010618`), so the old building's dome stands whole until the
  building goes at 50 s. The recording's dome is opaque from 33:30.5 to 33:35 and again from 33:48.4 to
  33:50.4, violet and see-through over the new Large Factory at 33:50.5–50.9 and gone at 33:51; the
  engine's, run with a new `--upgrade` switch, is whole from 40 to 57 s, (40, 150, 218) against (33,
  147, 224), the new building under a violet dome at 57.5 s and gone by 58
  ([32-builder](evidence.md#upgrading-a-building)).

## Readings since corrected

- **Was:** every node of the model under the cursor was drawn, every buried room among them, from any
  distance.

  **Now:** 2026-12-23: it is drawn as a building is, cell by cell: its exterior and the rooms the
  exterior's portals name ([The model under the cursor](evidence.md#the-model-under-the-cursor)).

- **Was:** the upgrade seen in Part 6 at 33:30 to 33:51 makes the player's Small Factory a Medium one.

  **Now:** 2026-12-31: it makes a Medium Factory a Large one. The factory's page names it *Small Factory* up
  to 5:58, *Medium Factory* at 13:09, 15:30 and 18:22, and *Large Factory* at 35:08; the first upgrade ran before
  13:09 ([Upgrading a building](evidence.md#upgrading-a-building)).

- **Was:** a building's property `0x202` reads the height of its construction sphere's centre.

  **Now:** 2026-12-28: it reads the sphere's radius. `Behavior.dll:0x1000a5ec` loads the fourth word of the
  sphere, a slot the third had been printed under
  ([The construction sphere](evidence.md#the-construction-sphere)).

- **Was:** a lode's plume stands on the ground at its record's own size. openparkan drew it so, at a scale of 1
  with its foot on the ground: its smoke rose from 18.5 m under it, and neither ray was drawn, since their
  material is named by no other effect of the mission and the plume was loaded after the materials were.

  **Now:** 2026-12-28: it stands 17.5 over the land at a scale of (3, 3, 35), a column 350 m tall
  ([A mine must stand on a lode](evidence.md#a-mine-must-stand-on-a-lode)).

- **Was:** a transport leaves a full mine with about 1,000 ore. *Derived*: a mine makes 50 a second against the
  transport's 100, so a full mine of 500 empties in ten seconds.

  **Now:** 2026-09-15: it leaves with its 2,000. A mine that has dug its 500 is full again after each draw
  ([Transporting ore](evidence.md#transporting-ore)).

- **Was:** the sphere's kill takes the classes `0x4`, `0x10` and `0x400`.

  **Now:** 2026-09-22: those are the bits of a mask, and the classes are 2, 4 and 10
  ([The kill](evidence.md#the-kill)).

- **Was:** openparkan's dome and kill stood at the placement's height, with the flat contour sphere's radius,
  0.09 smaller on the Small Tower.

  **Now:** 2026-11-10: they take the construction sphere itself, whose centre stands 2.73 over the placement
  there ([The sphere](evidence.md#the-sphere)).

- **Was:** every first building but the mine fits in the 2,000 ore a builder carries.

  **Now:** 2026-12-30: every one does, the mine at 540 too. What does not is an upgrade, the Large Mine's 3,460
  ([Building a building](evidence.md#building-a-building)).

- **Was:** nothing builds the main teleports, whose controllers name no sphere effect.

  **Now:** 2026-12-30: a builder has a scheme for one of the two, and no menu row and no script asks for it
  ([The construction sphere](evidence.md#the-construction-sphere)).

- **Was:** a transport ordered with no mine or no storage to go to ends its order, and openparkan's did, one whose
  mine another transport was loading at among them.

  **Now:** 2026-12-31: it keeps the order and asks again each takt, and openparkan's does. A mine captured before it
  gets there ends it ([Transporting ore](evidence.md#transporting-ore)).
