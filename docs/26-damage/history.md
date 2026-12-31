# History

## Closed on this page

- **Q:** Which of the effect frame's axes a type-9 dome's pole ends on

  **A:** **answered**
  2026-10-01: its pole is the block's own direction channel, which the shield's
  blocks set to (1, 0, 0), so it ends on the frame's first axis and the flash's dome
  bulges toward the hit, as drawn
  ([11-effects](../11-effects/)).

  **Q:** Not checked against a recording: C03 M02's Light
  Tower shows a translucent green dome under fire ("Let's Play - Parkan: Iron
  Strategy, Part 6", 48:40), and the engine's was not set beside it.

  **A:** **seen**
  2026-12-18: the dome is the `ENV_wave_G` quad's ring, 350 px across in the engine
  against 360 in the recording at the same 1.3 rad and about the same 260 m, held 0.5 s
  a hit in both, and the ball on the hit is the two hemispheres. The engine had drawn
  no flash at all until a shield's effect was loaded with the play
  ([What a shield hit draws](evidence/shields.md#what-a-shield-hit-draws)).

- Where a round's `+0x104` bit `0x2000000`, which skips
  bubbles, is set;

  **Q:** the height below which a building's own collision context drops
  a contact (`0x1001d846`)

  **A:** **read** 2026-11-10: the lowest corner of the
  building's cut outer contour, which the landscape's insertion hands its
  `IBasement` slot 6 (`Terrain.dll:0x10014654`) and the pass reads back through
  slot 7 (`0x10056aa0`), 100,000 until the insertion runs; a median 1.11 m under the
  base over the 167 placed buildings, so a bubble contact under the ground round a
  building is dropped ([A round meets a bubble](evidence/shields.md#a-round-meets-a-bubble)); the
  engine had no such drop and has it now; whether the deflector parts' own `deflector` and
  `tur_deflector*` load effects loop.

- **Q:** Which of ±x, ±y is a model's front.

  **A:** Answered: +y, sector 0
  ([Shields](evidence/shields.md#shields-a-generator-a-deflector-six-sectors)).

- **Q:** Whether `Control.dll:0x1002c500` is the test that a bubble is up, as this
  page has it, or the source of a building's second sphere, as
  [24-motion](../24-motion/evidence/collision.md) has it.

  **A:** Answered 2026-10-10: both, in one call — the bubble's state in `al` and its
  sphere through a pointer, a building's construction sphere and anything
  else's agent sphere
  ([Shields](evidence/shields.md#shields-a-generator-a-deflector-six-sectors)).
  The engine took its own bound of an object's node spheres for every bubble;
  it takes these two now.

- **Q:** How a collision object's start and end differ when the pass runs.

  **A:** Answered: the agent's centre before and after its control system's tick
  ([The hit test](evidence/hits.md#the-hit-test)).

- **Q:** How the struck object and node reach `ILifeSystem` slot 8's hit.

  **A:** Answered: the node stage copies the first three integers of the round's
  contact reference ([A hit](evidence/hits.md#a-hit-from-the-round-to-the-node)).

- **Q:** What reads a node's fifth slot, if a round's hit test does not.

  **A:** **Answered**: the mesh draw, for a view the turret's camera component
  registered with the unit's mesh — the first-person view draws every node's
  fifth slot (`AniMesh.dll:0x10014be5`). See
  [07-objects](../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws).

- **Q:** Where a round's collision radius comes from.

  **A:** Answered: its mesh's
  stream-2 header sphere, times the largest scale
  ([The hit test](evidence/hits.md#the-hit-test)).

- **Q:** Who clears the behaviour flag `0x10` that lets a unit's takt switch its
  repair.

  **A:** The unit's wizard, off while the player drives at auto-driver
  level 0 ([31-packages](../31-packages/evidence/tasks.md#the-escape)).

- **Q:** What `IControl` component query `0x77` answers.

  **A:** Answered: component
  query `0x1100`, a repair system's value 0 × condition
  ([Repair](evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).

- **Q:** What agent kind 3 is.

  **A:** Answered: a building. What becomes of one whose
  node 0 is destroyed is narrowed: its behaviour stops for good and the object
  stays ([Hit points](evidence/life.md#hit-points)), and what `iron3d.dll`
  does with its `0xfffe` owner word is now read too: it skips it, everywhere
  ([27-ownership](../27-ownership/evidence.md#the-37-compares-in-iron3ddll)).


  **Q:** That a marked building keeps its clan and stays in the lists

  **A:** **read**
  2026-12-05, against it: the word is its clan, so a shell is nobody's, and only its
  control system runs; it is never deleted and never leaves the collision pass, and
  every node goes with node 0, 0 of the 30 building meshes having a second root
  ([Hit points](evidence/life.md#hit-points)). The engine kept its clan and
  its place on the radar and in the picks; it does not now.

- **Q:** What `iron3d.dll` does with an object whose owner word is `0xfffe`: 37
  compares with the value, one read (`0x1007dee0`, which skips it).

  **A:** Answered: all 37 are the same idiom — skip a dead object — spread over the
  lists and pickers, the HUD, the target list, the mode stack and the two
  component tests, and the value means *not a clan index*: 7 of the 37 stand
  within a dozen instructions of an `imul …, 0x68` into the clan table. Nothing
  authors it: 0 of the 864 placements of the 29 shipped missions carries it
  ([27-ownership](../27-ownership/evidence.md#the-owner-word-and-0xfffe)).

- **Q:** What a destroyed node draws, and what a dead unit leaves.

  **A:** Answered: a
  node draws the block of its stage held below its stage count; at the last
  stage it is hidden from the draw, the ground, collisions and hits unless its
  mesh flags carry `0x100`; a destroyed part is first knocked off and flies
  for three seconds; a dead unit is deleted the controller's `+92` ms after it
  dies ([What a damaged node, a destroyed part and a dead unit draw](evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)).

- **Q:** Whether Behavior's hall-way searches also pass over a building whose sphere
  still runs. They pass over one whose place hangs on a hidden node: the
  refit's dock pick, a factory's creation vertex, the transport's mine and its
  storage ([What a hidden node is left out of](evidence/hits.md#what-a-hidden-node-is-left-out-of)).
  A new building is shown at 40 s and its sphere ends at 41 s, and whether
  those searches read its `0x20c` in that second was not read.

  **A:** **read**
  2026-11-10, for three of the four: none of the four reads `0x20c` itself, but
  the refit's dock pick draws its buildings from `0x100156b0`, which passes over
  one whose `0x20c` reads 1 (`Behavior.dll:0x10015732`), so it is no dock for the
  whole 41 s; and the transport's route asks the mine or storage it picked
  (`0x10032917`, `0x10032944`) and stands in state 0 while it reads 1, so in that
  second a transport takes the new building and waits for it, and it takes and
  waits on a building being upgraded, which is never hidden. The engine's transport passed
  over a building whose sphere ran and took the next; it passes over a hidden one
  and waits now.

  **Q:** **Narrowed** for the factory: its creation vertex reads no
  `0x20c`, and whether a production order can reach a factory whose task is still
  the sphere's was not read
  ([What a hidden node is left out of](evidence/hits.md#what-a-hidden-node-is-left-out-of)).

  **A:** **Read** for the factory too, 2026-12-15: no production order reaches it. The
  sphere's order 18 heads its list (`0x1001e02c`), and `MakeNewOrder` refuses a
  building so headed every order but another 18, whatever the insert mode
  (`0x100044ab`–`0x100044dd`); the panel then clears its file and batch word, and
  function 15 answers 0. An upgrade's 18, given replacing, stops a build under way
  and frees its mind. The engine started such builds; it refuses them now
  ([36-factory](../36-factory/evidence.md#what-a-factory-going-up-takes)).

- **Q:** Whether a blast reaches a hidden node. A kind-3 hit hurts every object
  whose bounds reach it and then each node by its sphere (`0x10010030`). No
  `AniMesh.dll` routine that tests node flag 1 is on that way, and whether the
  life system's own walk passes a node hidden by action 1, which is not a
  destroyed node, was not traced. Narrowed: the falloff's own tests are the
  life record's destroyed bit `0x10` on the node and on its parent and a sphere
  of radius 0 (`0x10010052`–`0x1001008d`, `0x10010101`), so what is left is what
  interface `0x20` slot 3 answers for a node hidden by action 1
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)).

  **A:** **read** 2026-11-10:
  its own sphere. The falloff's request sets the fourth word 1 (`0x100126f5`), and
  slot 3's one-node path takes the node's matrix and its current stage's level-0
  slot and never its flag word (`AniMesh.dll:0x1000f3c5`–`0x1000f56f`,
  `0x100124d0`), so a blast hurts a building going up as one standing; the 9-site
  sweep for the flag, its control the draw's two, finds none on that way. The
  engine already did so
  ([What a hidden node is left out of](evidence/hits.md#what-a-hidden-node-is-left-out-of)).

- **Q:** Where the test stands that makes a hit do nothing to "the target's own",
  and what it compares.

  **A:** Answered: `Control.dll:0x1000ed4e` for a blast and
  `0x1000ee0c` for a direct hit, the target's object id against the id the hit
  carries at `+0x18`, the round's property `0x7f` or the exploding object's own
  id; after the shield step, before the first node, and with no clan in it
  ([Whose hit it is, and whom it spares](evidence/hits.md#whose-hit-it-is-and-whom-it-spares)).

- **Q:** Whether a blast's reach is tested by anything but bounds: a line, a face,
  the building over a unit that stands in it.

  **A:** Answered: by nothing else. The
  world gathers by class and sphere down the tree of objects, the nodes are
  tested by their spheres, and no segment query is on the way
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)).

- **Q:** What a unit does when message `0x19` names itself, as it does when its own
  blast reaches it: the handler is
  [31-packages](../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)'s, and its test
  of the firer's clan is what would let it pass.

  **A:** **read** 2026-11-10: the
  handler (`Behavior.dll:0x100064b0`) asks nothing of the id but that it is not
  0. It asks the gate for the reason-1 attack on itself (`0x10006560`), which
  restarts the interrupt pause if it had run out (`0x10017aa0`–`0x10017ab0`) and
  then refuses a target that is the unit itself; it adds 0.004 to its clan's
  decrease toward its own clan (`0x1000658c`, `ai.dll:0x10001fe0`, which tests
  nothing but the clan's index), which the clan's takt never applies, passing
  its own clan over ([25-sensors](../25-sensors/evidence.md#what-moves-an-attitude-being-shot-and-nothing-else));
  and it calls for help (`0x10006592`), so the clan's warriors within 400 turn
  on the nearest hostile their clan knows within 3,000. So a unit its own blast
  reaches turns on nothing, takes no interrupt for the next 2 to 5 s, and pulls
  its neighbours into a fight. The engine had the first two (a unit test pins
  them), and since 2026-12-24 it has the call for help
  ([31-packages](../31-packages/evidence/reactions.md#the-call-for-help)).

  **Q:** And whether a
  round in the air hangs in the landscape's object grid, so that a blast's walk
  comes to it: the mask has its class.

  **A:** **read** 2026-11-10: it does. The gun
  makes it the landscape's child (`Control.dll:0x1002a37f`,
  `World3D.dll:0x10007d56`), and the landscape files it in the cells its sphere
  covers as it moves (`Terrain.dll:0x1001f57d`), so a blast takes it and a round
  whose life it ends goes off; the engine now has blasts set off rounds
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)).

- **Q:** What a non-round node's blast does: node 1 of `o_tur_la_06`,
  `explode_rbr_bomb`, 20,000 in 43.4 m, which no shipped design carries and the
  engine played as an effect alone.

  **A:** **read** 2026-11-10: the hit a round's
  is, centred on the node's sphere, its radius the `.exp`'s times that sphere's,
  worth `ratio × damage + the life lost since the last stage check`, its own
  object the firer; its other nodes take it through the falloff alone. Measured
  again: of the 1,828 nodes of the 427 `.ndp` tables no round uses, 1 names a
  blast and none a kind 2 or 4, and 0 of the 458 designs carries either turret
  on it. The engine deals the hit now
  ([Whose hit it is](evidence/hits.md#whose-hit-it-is-and-whom-it-spares)).

- **Q:** How a knocked-off part flies: the push and spin it is given (`0x100102a0`,
  its subtree's box and mass from `0x10010760`),
  how its update integrates them, and what the world query at `0x100134c1`
  asks before it ends the flight.

  **A:** **read** 2026-12-18: the hit's damage × 0.08 over the mass of
  the node and what still stands under it, at most 30 m/s, from the hit's centre through the middle
  of their box; a turn of the push along the hit's axis (a blast's: to the node's origin) crossed
  with that way, at most 10 rad/s, about the box's middle; under `1e-5` m/ms nothing flies. The
  update turns, lowers the velocity's z by gravity, then moves, and the flight ends at 3 s or once
  the world's vertical walk-face query, of the landscape and the buildings from the node's own
  sphere centre, finds a face over the sphere's bottom; a dead unit's deletion waits for its parts
  in the air ([How a knocked-off part flies](evidence/wrecks.md#how-a-knocked-off-part-flies)). The engine
  dropped a part at 2 m/s turning at 3 rad/s until it met the ground; it does as read now.

- **Q:** What `+0x104` bit `0x10000000` is, which spares an object the death timer,
  and what message `0x15` with 7 does at the object it is sent to.

  **A:** **read**
  2026-12-05, the second whole and the first as far as the data goes. Message `0x15`
  goes to the control system's `+0x34`, the interface `0x28` it asked its object for at
  its attach (`0x10007966`), the collision object; its slot 2 (`0x1001f530`) sends
  `0x15` through the table at `0x1001f638` to `0x1001f567`, where 7 calls `0x1001fea0`:
  the collision manager it is filed in (`+0x1c`) is handed its id through slot 6
  (`0x1001c410`), which takes it out of the array the collision pass walks
  (`0x1001c057`), and `+0x1c` is cleared. With 6 it is taken out and filed again in the
  manager of the first parent that has one (`0x1001fe40`). So **a dead unit or round
  leaves the collision pass** as it dies — the reading [29-weapons](../29-weapons/)
  gave action 15 — and a building, whose death path stops first (`0x100110ab`), never
  does. `+0x104` is the current state's word, the state record copied in whole at
  `+0x100` by both ticks (`0x1000c37a`, `0x1000cc56`), and otherwise written only by the
  constructor (`0x10006d49`, `0x10001`; the one other store at `+0x104` in the module,
  `0x1002958a`, is a gun's); *measured*, **0 of the 206** controllers with states carry `0x10000000`
  in any state, where `0x4000000` is on 31 states, all rounds', so the bit spares no shipped
  object, and what it was meant for is not named.

- Who sends an agent message 6 with `0x16`, which deletes it through
  `KillGameObject` from `AniMesh.dll` (`0x10001602`). *Narrowed* 2026-12-20, as a search: of the
  install's 197 calls through `[eax…edx + 0x34]`, the slot the message goes through, none has 6
  and `0x16` pushed in the ten instructions before it, where the same search finds the state
  message (6, 7) at 21; a sender that keeps either in a register or a field would not show.

  **Q:** It
  matters now: a live unit so deleted is lost to its record as a dead one is, which is one of the
  two ways the hero on C02 M04's valley tower pod could have been lost

  **A:** it does not bear on
  that hero, whom the other way took, the kill of a child hung at a node whose stage changed
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)).

- **Q:** Which node flag makes a node vital, and whether AniMesh query `0xe` is the
  mesh node's flags word.

  **A:** Answered: query `0xe` is the mesh node's stream-1
  flags word, read at a 38-byte stride (`AniMesh.dll:0x10005242`), and the bit
  is `0x200` (`Control.dll:0x1000f9aa`), on 90 of the 1845 nodes
  ([What the loader takes from the mesh](evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)).
  What is **not** established is why it falls on the hero chassis, the
  Transformer, the L-7f, the four animals and two turrets and on no other
  walker's legs.

- **Q:** When a round a blast takes in flight goes off, which block entry its end runs, the
  sphere its node takes the blast by, and the four rounds with more nodes.

  **A:** **read**
  2026-12-05: at once, in the blast's own queue walk, its hit a tick later at its own;
  no block entry, since it leaves the collision pass as it dies, and it flies on hidden
  until its range ends (entry 4, which then deals nothing) or its `+92` is up; node 0's
  own slot sphere, the header's on all 63 rounds of one node; and `ba_b_04`, `ba_b_05`,
  `bm_b_04` and `bm_m_04`, whose other nodes go off with node 0, a winged missile dealing
  four blasts ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)). The engine went off a
  step late as a hit does and gave the four one life; it does as read now,

  **Q:** but for a blast
  that ends another node while node 0 stands

  **A:** **read** 2026-12-18: that node is knocked off
  (every round node's push, the damage × 0.08 over a mass held to 1, clears the `1e-5`), and a
  round's tick runs no flight update (`0x1000cbb0`; the update's one caller is `0x1000c833`), so
  it stays flying, its stage skipped, and it and every node under it never go off, then or with
  node 0;

  **Q:** it stays drawn on the round (*derived*)

  **A:** **read** 2026-12-18: the draw skips a node
  on its own flag 1 alone (`AniMesh.dll:0x10014e57`, `0x100150a2`) and the pose walk carries every
  node with its parent whenever the round moves (`0x10009153`–`0x1000925a`), so it rides on with
  the round after node 0 has gone off; openparkan draws it so
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)). The engine took a blast on node 0 alone; it
  takes it on every node now, and knocks such a node off for good
  ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)).

- **Q:** Whether vegetation and rock carry node life.

  **A:** Answered: they do, through
  the same control system as a robot, and the placement's scale cubes it
  ([Vegetation and rock](evidence/life.md#vegetation-and-rock-carry-node-life)).


  **Q:** What the low-life mark at `+0x594` is worth — the effects `+0x4f4` and
  `+0x4f8` it starts and stops, and whether the burn is per tick or per second —
  is read only in outline.

  **A:** **read** 2026-11-10, in
  [13-control](../13-control/evidence.md#critical-damage-block-entries-6-and-7)
  ("The life update, read through"): the mark is 0.3 of the total for a tree or a
  stone and 0.2 for anything else, moved to the life left as the object goes
  critical, when entry 6 (`+0x4f4`) runs, and entry 7 (`+0x4f8`) runs as it
  recovers; the burn is per second, 0.1 × the mark × the seconds elapsed
  (`0x10012c1c`–`0x10012c37`), a constant rate that ends it in 10 s (*derived*)
  unless something gives it life back.

  **Q:** What the burn does node by node, on which
  objects, and what stops it

  **A:** **read** 2026-12-05: it takes its loss whole from the
  last node down, node 0 last; it runs on every control system but a round's, at the
  life update's pace of 218.75 to 281.25 ms; every update of it switches the object's
  repair off; only life given back over the mark, a dock's, puts it out, and an
  invulnerable object runs no update at all
  ([13-control](../13-control/evidence.md#critical-damage-block-entries-6-and-7)).
  The engine had no burn and has it now.

- **Q:** **A node of 0 hit points, in openparkan** (queued 2026-12-18). The game never damages one
  ([Hit points](evidence/life.md#hit-points)); the engine's `Life::lose` destroys any node a
  positive hit reaches, one of 0 hit points included, and its takt destroys every child of a
  destroyed node outright rather than handing it minus its life. A shell burnt out looks the
  same in both: the burn empties every node with hit points, and the engine's walk marks the 221
  destroyed but, their stage held at 0 for want of hit points, never hides them; and a pod fires
  in both, the engine's pod item asking no node. What differs is that mark, which stops whatever
  device stands on such a node in the engine, a round or a blast on one of the 58 that carry
  nodes with hit points below them, which in the engine takes those nodes down with it, and a
  building whose node 0 is shot dead without burning, whose nodes below its nodes of 0 hit
  points the engine takes too. Not put in the engine this round: what a shell's turret and its
  running parts then do there, while its node of 0 hit points holds them up, is not followed.

  **A:** **read** 2026-12-20, and the line's premise with it: a node of 0 hit points is never damaged,
  but it is never left standing either. All 221 carry the loader's status 4 or 8, and no other
  node of the install does, so each copies its parent's fraction or stage at every stage check
  (`0x1001130e`–`0x10011344`) and goes, hidden and handing its children minus their life, when
  its parent leaves its first stage; nothing of a shell stands but its 56 never-hidden nodes. Its
  turret and running parts go with it: no turret socket hangs below a node of 0 hit points (96
  of the 97 turrets the 76 building assemblies bolt on; the 97th is `tel_l_n1.dat`'s, whose
  `fr_l_tele` has no record in `objects.rlb`), and 280 of the 282 building components read a
  fraction that is 0 on a shell, so every item stops, pods included. openparkan took any node a
  hit reached and never copied; it copies now, and a building's own items ask their node
  ([Hit points](evidence/life.md#hit-points)).

  **Q:** Not put in the engine: a **door's** item stepping
  on once its node is gone, as the game's does not (`0x10020900`); what a walker routed through
  such a door then waits for is not read, and the engine's door steps on.

  **A:** **read** 2026-12-20:
  it waits for nothing. The hall way's door test weighs the item's node's life fraction first,
  property `0x52` (`ArealMap.dll:0x10009b9c`, `Control.dll:0x1002e68c`, `0x1002bc3c`), and takes
  an item whose node reads 0 as still at its open end (`0x10009bb3`–`0x10009bc2`), so a link
  through a door whose node is gone passes at once and never asks the door to open; the door
  stays as it stood, hidden. All 56 doors stand on nodes of 3,500 to 100,000 hit points of their
  own, and 48 go at their hull's damaged block, so a gate meets such a door in a building at half
  its life, not only in a shell. openparkan now stops a door's item with its node and passes such
  a gate ([24-motion](../24-motion/evidence/driving.md#a-leg-inside-a-building-and-its-doors)).

- **Q:** **What struck the hero on C02 M04's valley tower pod** (raised 2026-12-20). It was lost in the
  tick the tower's hull left its first stage and took the tower with it, the pod room and the pod
  included ([What a blast reaches](evidence/hits.md#what-a-blast-reaches)): a node of it destroyed, by a hit
  or the life system's kill, or its object deleted by the message (6, `0x16`) above. Its six
  sectors were full, no round from the air comes within 12 m and no unit stood within 24 m; what
  blast went off inside its bubble, what passed it, or what sent the message, is not
  established. openparkan's hero, stood on the same pod as the hull passes half, rises onto what
  is left of the tower and lives.

  **A:** **read** 2026-12-20: the life system's kill, from the
  tower. The hero was the tower's child hung at the pod room's floor, and a node whose stage
  changes kills every child hung at it (`Control.dll:0x100118ac` → `0x10011af0`, slot 7); the
  floor copies the hull's stage, so it took the hull's step at half. openparkan kills so now
  ([Hit points](evidence/life.md#hit-points), "What hangs on a node").

- **Q:** **Whether C02 M04's valley tower repaired after 1295.4 s**, when the arc puts it under 90%
  (raised 2026-12-20). Its repair would have gone to the hull first, so the turret's absence on
  the panel no longer answers it.

  **A:** **answered** 2026-12-23, by the read: it did, and from
  1290.8 s, where the arc, read by its sprite's rows, already has it at 87%; 1,300 hit points into
  its hull by 1313.5 s, less than the panel can show
  ([Against the recording](evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).

## Closed from the queue

### Motion, ground and controls

- **Q:** The construction sphere's leftovers: which name the `mine` test that adds 15 to the radius
  looks in; the engine's own `construction::building_sphere`, flat at the placement's z; and the
  height under which a building's own collision context drops a bubble contact
  (`Control.dll:0x1001d846`).

  **A:** closed 2026-11-10, read and measured, **and the engine was wrong
  on two of the three.** **The name is the body's.** `CBuilding`'s `QueryInterface`
  (`Terrain.dll:0x10057d50`) answers ids 0, 6, `0x11`, `0x17` and `0x18` itself and hands the rest
  to its agent, whose interface `0x24` (`AniMesh.dll:0x10001181`) gives part 0's member name
  (`0x100025e0`, set at `0x1000311f`), and the agent is loaded from the `FORT` record's first slot
  (`Terrain.dll:0x10055e95`): `bu_l_mine`, not `fr_l_mine`. On all 34 `FORT` records the first slot
  names `mine` exactly where the record does, so the engine's `fr_*_mine` agreed on every shipped
  building; it reads the `bu_` name now. **The dome's frame and the kill take the read construction
  sphere**, 46.71 about (0, 5.27, 2.73) on the Small Tower, 2.73 higher and 0.09 wider than the
  engine's flat one. **A building's bubble takes no round under its cut outer contour's lowest
  corner.** The pass's manager `+0x14` is `CBuilding`'s `IBasement`, whose slot 7
  (`Terrain.dll:0x10056aa0`) reads `CBuilding+0xe0`, set to 100,000 by the constructor
  (`0x100569c4`) and overwritten through slot 6 by the landscape insertion (`0x10014654`, the slot's
  one call in the install) with the minimum its loop keeps beside the mean
  (`0x10010f55`–`0x10010f79`). *Checked by the coordinator*, after the accessor's `+0xdc` looked
  like a mismatch: the interface sits at `+4`, its vtable `0x1009b57c` stored there. Over the 167
  placed buildings the floor stands a median 1.11 m under the base, at or under it on 163; the
  engine had no drop and has `Target::bubble_floor`
  ([26-damage](evidence/shields.md#a-round-meets-a-bubble),
  [24-motion](../24-motion/evidence/collision.md),
  [32-builder](../32-builder/evidence.md#upgrading-a-building)).

- **Q:** Whether a flyer really goes down with the building it flies over.

  **A:** closed 2026-12-28, raised the same day from C05 M01's lost plan: **it does not, and the engine was killing
  monsters for free.** Between the two reads the claim was *derived* from lies a third, unread and marked so in the ledger. The placement asks the unit and the face's object for their agent's spheres and hangs the one
  on the other only where the first lies **wholly inside** the second, the centres no farther apart than the radii differ; otherwise it returns, and the unit stays on what it hung on
  (`Terrain.dll:0x100261a0`–`0x100262ae`). Run whole in an emulator on 4,000 made-up pairs it hangs the 2,030 that are so and no other; **the control**, a hero on a floor, hangs. The landscape's
  sphere is 10,000 (`0x1001b6d0`) and takes everything back. C05 M01's monster, 43.3 in radius, is hung on the generator only within 13.6 m of its sphere's centre, and flies 70 to 90 m up; no building's sphere of
  66 reaches more than 107.4 m over its top, and the AI flies over one at 115. So who goes with a stage is who is in the building or low among its walls. **No recording shows it either way**: `exp_frt.wav`, which only
  a building's stage plays, stands out three times in the nineteen soundtracks, all in Part 6 and none with a flyer over it; the control is Part 4's valley tower, found, though faintly; and Part 10's monster never
  comes to its generator, but is shot down at 17:39.5. The engine keeps what a unit hangs on apart from the face it holds, and asks that for the kill, the escape, the doors, the pod, the light of a room
  and the collision pass. Mission 04's helicopter, 121 m over its generator as its 20 s run out, is never put down on the hall way now, where it was on 98 draws of 150.
  *Coordinator re-read*: the spheres' two words, the difference, the square and the branch
  ([26-damage](evidence/life.md#hit-points), "What hangs on a node").

### Turrets, weapons and camera

- **Q:** Whether a blast spares the object that fired it

  **A:** closed 2026-10-01, **read**.
  - A hit carries its firer's object id at `+0x18`: the exploding object's property `0x7f`, or the
    object's own id when that is 0 (`Control.dll:0x10011766`–`0x1001177b`); the gun sets the property
    on the round it has just made (`0x1002a398`–`0x1002a3ed`).
  - On the target, `ILifeSystem` slot 8 (`0x1000ebc0`) runs a blast in this order: message `0x19`
    with the firer; a building's door; the shield step; nothing left; invulnerable; **the target's
    object id against the hit's `+0x18`, end if equal** (`0x1000ed4e`–`0x1000ed59`); the nodes. A
    direct hit on a node makes the same compare (`0x1000ee0c`).
  - So it is **id against id, with no clan**: friendly fire is on. Every node of the firer is spared,
    its shield still pays, and it is told of the hit. A dying object's own explosion names the object
    itself. **A hit whose firer no longer answers its id is worth 0** (`0x10011783`–`0x100117b8`), so
    a round in the air when its firer is deleted is a dud.
  - *Measured*: 35 of the 66 readable rounds are blasts, 2 to 60 m; no minimum range exists in the
    data; outside the rounds 1 node of 1,828 explodes as a blast, on a turret no shipped design
    carries.
  - The engine's blast reached its firer as it did any object: on C03 M02 the raider's winged SSM
    bursting 25 m off killed it. It now leaves 7,643 of 7,643 points, and the same round fired by the
    bunker onto the same spot leaves 0 ([26-damage](README.md)).

- **Q:** What killed the hero in C02 M04's valley Light Tower

  **A:** **narrowed** 2026-10-01: a blast is
  stopped by nothing but distance. The hit queue (`Control.dll:0x10012ce0`) puts one sphere round the
  tick's blasts and asks `CWorld` slot 3 (`Terrain.dll:0x10025f40`) with class mask `0x61c`; the
  collector walks the object tree and takes an object on its class bit and its sphere alone, and
  asks every object, taken or not, for its children near the sphere. **No line or occlusion test
  exists**: none of the queue walk, slot 8, the shield step or the falloff calls the world's segment
  query. The control is the same enumeration over all of `Control.dll`, which finds slot 7 once, at
  the gun's sight ray. So a hero in a pod room is reached through the building's own children. The
  tower's own death is ruled out as the killer, every node of a building naming a kind-1 explosion.
  Which gun's blast it was stays queued ([26-damage](evidence/hits.md#what-a-blast-reaches)).

- **Q:** The blast's remainders: whether a round in the air hangs in the landscape's object grid,
  whose class the blast's mask `0x61c` carries; what a unit's behaviour does when message `0x19`
  names itself; and a non-round node's blast — node 1 of `o_tur_la_06`, `explode_rbr_bomb`, 20,000
  in 43.4 m.

  **A:** closed 2026-11-10, read and measured, **and the engine was wrong on two of the
  three.** **A flying round hangs in the grid**: the gun creates it through `CreateObject` 9 with
  the world root for its parent (`Control.dll:0x1002a368`–`0x1002a387`, attached at
  `World3D.dll:0x10007d56`), each matrix set tells the parent events 0 and 1
  (`AniMesh.dll:0x1000209e`, `0x10002427`), and the landscape's handler files every child but
  classes 6 and 7 in the cells its sphere covers (`Terrain.dll:0x1001f150`, event 1 at
  `0x1001f57d`); the control is the units a scheme makes, given the same root
  (`ArealMap.dll:0x100154e1`). So a blast takes the rounds in its reach, and one whose life it ends
  goes off; the engine now does, when it goes off a stand-in queued. **Message `0x19` naming the
  unit itself** restarts the interrupt pause and is refused as a target (`Behavior.dll:0x100064b0`,
  `0x10017aa0`–`0x10017ab0`), adds 0.004 to the decrease toward its own clan, which the clan takt
  never applies (`ai.dll:0x10001fe0`), and calls for help (`0x10006592`); the engine already
  restarted the pause and took no attack, now pinned, and the call for help stays the M14 stand-in.
  **A node's own blast is a round's hit** (`0x100113e0`–`0x100117c0`): centred on the node's sphere,
  its radius the `.exp`'s times that sphere's, worth ratio × damage plus the life lost since the
  last stage check (`0x10011794`), the object its own firer and its other nodes taking it through
  the falloff alone. Of the 1,828 nodes in the 427 non-round tables **1** names a blast and none a
  kind 2 or 4, and **0 of the 458** designs carries the turret; the engine played the effect alone
  and now deals the hit ([26-damage](evidence/hits.md#what-a-blast-reaches),
  [26-damage](evidence/hits.md#whose-hit-it-is-and-whom-it-spares)).

- **Q:** [M19] A round a blast takes in flight: when it goes off, which block entry its end runs, the
  sphere its node takes the blast by, and the four rounds with more nodes

  **A:** closed 2026-12-05,
  read, what is left queued, and **this queue's "after the life update that finds its node 0
  destroyed" was wrong**: it goes off at once, inside the blast's own queue walk, slot 8 walking from
  node 0 (`Control.dll:0x1000edba`–`0x1000edce`), and its hit is made at the round's next walk
  (`0x1000cf70`). **No block entry runs**: message `0x15` with 7 takes the round out of its collision
  manager (`0x1001f567` → `0x1001fea0` → slot 6, `0x1001c410`, the array the collision pass walks at
  `0x1001c057`), so neither entry 2 nor 3 can, and it flies on hidden until its range ends, entry 4
  dealing nothing, or its `+92` ms are up. A blast takes node 0's own slot sphere, the header's on
  all 63 one-node rounds of the 67. `ba_b_04` and `ba_b_05` carry eight nodes, a 10-point root, a
  body of 690 or 890 and six 10-point parts, and `bm_b_04` and `bm_m_04` four, node 0 and three
  5,000-point wings, all under node 0, so a winged missile deals four blasts, 4 × (20,000 + 5,000).
  The engine went off a step late, ended the round as a hit, centred the blast on its place and gave
  the four one life; it does as read now ([26-damage](evidence/hits.md#what-a-blast-reaches)).

- **Q:** Whether a building's damage reads as the player remembers it

  **A:** **partly answered**
  2026-12-18, *measured* on Part 4: the valley Light Tower's target panel, read every 2 s from 1236
  to 1312 s, draws its turret until 1294 s and none from 1296 s to the hero's death 17 s later, its
  teal arc full by eye throughout. A repair switched on gives a destroyed node life, and so draws it
  again, within a second; the tower was not repairing, as the read has it for a loss under 10% (the
  "about 5%" here was `mtow02`'s hull alone, its radar dish left out: *corrected 2026-12-18*, the
  plateau tower loses 7.2% and the valley tower 8.3%).
  The panel's inner red ring tracks distance, not life: green at 330 m, red segment by segment from
  184 to 51 m. The engine already did this. The 5% was `mtow02`'s and this is `mtow01` (weighed
  2026-12-18, below), and no
  recording was searched for a burnt-out generator's teleport; both stay queued
  ([26-damage](README.md#what-isnt-known)).

- **Q:** Which gun killed the hero in C02 M04's valley Light Tower

  **A:** **narrowed again** 2026-12-18:
  **no unit's round bursting outside the tower reaches the pod room.** Every gun on the mission's 12
  armed designs, of the 14 placed, has a blast of 3.5 m or less, `br_m_01`'s 3.5 m of 680 the
  largest and `bb_m_02`'s and `bf_m_01`'s 2.5 m, and the autocannons and lasers hit directly. At 30
  frames a second the hero's figure stays whole on its panel to the last frame, a white flash covers
  the floor in front of it at 1313.3 s, and the mission fails at 1313.5 s: one hit, from a round
  that burst or struck inside. Which round is not established, and the towers' own guns were not
  weighed ([26-damage](evidence/hits.md#what-a-blast-reaches)).

- **Q:** [M19] A blast that ends one of a multi-node round's other nodes while its node 0 stands

  **A:** closed 2026-12-18, **read**: **it knocks that node off, and the node then never goes off.** Slot 8
  takes each node by its own sphere, node 0 first, passing over a node whose parent is destroyed.
  The four multi-node rounds' 24 nodes all have density 1.0 and level-0 volumes summing to at most
  0.81, so the push is the damage × 0.08 and always clears the 1e-5 under which nothing is knocked
  off. A round's tick (`0x1000cbb0`) never calls the flight's update, so the node is carried with its
  subtree (`0x100111bd`), its stage is skipped (`0x10011306`) and node 0's later walk leaves it alone
  (`0x100111ae`): it never plays its `.exp` nor deals its blast. Node 0 going first, a blast that
  kills it passes over a winged missile's wings, which still go off, and over `ba_b_04`'s body, but
  not the body's six parts. The engine took a blast on node 0 alone; a round keeps each node's damage
  and a knocked mask now. Whether the knocked node stays drawn is *derived* and queued
  ([26-damage](evidence/hits.md#what-a-blast-reaches)).

- **Q:** [M8] How a knocked-off part flies

  **A:** closed 2026-12-18, **read**: **it leaves at the hit's
  damage × 0.08 over its mass, turns about its box's middle, and comes down on the first ground its
  sphere meets, or at 3 s.** The knock-off (`Control.dll:0x100102a0`) is offered the node a direct
  hit struck, or every destroyed node of each object a blast reaches and of the object that went
  off; a node the burn or the ground's damage kills is never offered. With M the summed `+0x20` mass
  of the node and the nodes standing under it, D the hit's damage and h its centre, the push is D ×
  0.08 ÷ max(M, 1) m/ms (`0x10010760`, `0x10010405`); the velocity is that push, held to 0.03 m/ms,
  along the way from h to the middle of their box; the turn is the push along the hit's axis crossed
  with that way, held to 0.01 rad/ms, and none under 1e-4. Under a push of 1e-5, a hit under 1/8,000
  of the mass, nothing is knocked off. Of the 54 kind-2 `.exp`, 25 take the round's flight for the
  axis and 29 the struck face's (*measured*). The update (`0x10013180`), called from the controller
  tick alone (`0x1000c833`), turns the part, lowers its velocity's z by g × dt × 1e-6 and moves it,
  and ends the flight at 3 s or when `IWorld` slot 8, asked along z both ways from the node's sphere
  centre, finds a face above the sphere's bottom (`0x100134c1`); a dead object is deleted only once
  its last part in the air has landed, and its `+92` after (`0x100135bb`). The engine dropped a part
  at 2 m/s turning at 3 rad/s; it flies as read now, Mission 01's 840 kg side panel leaving at 14
  m/s under a 150-point bullet and landing 1.32 s later. That the box's corners are taken in binary
  order is *inferred* ([26-damage](evidence/wrecks.md#how-a-knocked-off-part-flies)).

- **Q:** [M19] Whether a round's node a blast knocked off stays drawn on the round once its node 0 has
  gone off

  **A:** closed 2026-12-18, read, **the engine wrong and fixed: it stays, and rides on with the
  round.** The mesh draw skips a node on its own flag 1 alone, in both its loops
  (`AniMesh.dll:0x10014e57`, `0x100150a2`), and asks no parent; flag 4 only keeps a node's pose from
  being read again from its frames (`0x1000a2a0` clears `+0x110` on every node flagged neither 4 nor
  8), and the pose walk still makes every node's world matrix its parent's times its own whenever the
  object moves (`0x10009153`–`0x1000925a`, the move flagged at `+0x1fd`, `0x100072de`). The engine hid
  a blown round whole; the four rounds with more than one node now have a model and a pool for each
  other node, and a blown round draws its knocked-off nodes at rest on its frame. An install test on
  C03 M02's `bm_m_04` holds a wing drawn alone from its own pool, 20 m on with the round in 2 s.
  *Coordinator re-read*: both loops' test of the node's byte `+0x14` for 1
  ([26-damage](evidence/hits.md#what-a-blast-reaches)).

- **Q:** Whether a building's damage reads as the player remembers it

  **A:** , the valley Light Tower's half
  — closed 2026-12-18, measured, **the engine right**, an earlier figure corrected; whether a
  burnt-out generator shuts its teleport for good is queued alone. Everything on `mtow01`'s turret
  hangs on its socket node: the turret's 3,506, two `e_gun_fc_08` flamers of 8,000 each, and a radar
  dish, `e_gun_fs_14`, a class-8 part filed as a gun, of 8,000. That is 27,506 of the 329,509 the tower
  holds (the hull 290,002, the deflector 12,001), so it keeps 91.7%, over the 90% under which a
  building switches its repair on, as Part 4's 17 s without a turret has it. **The plateau tower's
  "about 5%"** left the dish out and counted the hull alone: `mtow02` loses 23,506 of 325,509 and keeps
  92.8%, neither side of 90% moving. Once on, a repair brings the valley tower's turret back in 44 s,
  its flamers at 144 and 244 s and its dish at 344 s, the engine's 43.8 and 144.0 s; and
  a test pins it.
  *Coordinator re-check*: the sums
  ([26-damage](evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).

- **Q:** What a burnt-out shell's turret and running parts do while a node of 0 hit points holds them
  up, and the engine's own nodes of 0 hit points

  **A:** closed 2026-12-20, read and measured, **the
  engine wrong, and the line's premise and the twenty-eighth round's "a shell's pod fires" both
  overturned**: no node of 0 hit points holds anything up. The game never damages one, a change of
  life that leaves it where it was returning early (`Control.dll:0x10010fbf`–`0x10010fca`); but all
  221 carry the loader's statuses 4 or 8, mesh flag `0x400` giving 4 and `0x1` without `0x80` giving 8
  (`0x1000f9d0`, `0x1000f9e3`), 213 both, 4 the one and 4 the other, and none of the install's other
  1,691 nodes either, *the control*. At every stage a node of status 4 copies its parent's life
  fraction and one of status 8 its stage (`0x1001130e`–`0x10011344`). All 221 have one stage and none
  is never hidden, so one that copies the stage is hidden, handing its children minus their life, as
  soon as its parent leaves its first: of the 217 that copy it, 192 copy a hull of two stages and 4 one
  of three, so a building's interior goes when its hull reaches its damaged block at half its life,
  and the other 21 go only with their hull. A shell keeps its 56 never-hidden nodes; 280 of the 282
  components on the 30 building controllers read a fraction that is 0 there, so every door, pod,
  second computer, rotor, ring, hub and mast stops (`0x10020900`, `0x10021820`); and no turret hangs
  under a node of 0 hit points, 96 of the 97 the assemblies bolt on, the 97th `fr_l_tele`'s, which has
  no record in `objects.rlb`. On all 21 pods the chain of copies runs up to a node with hit points,
  which a shell has lost: **a shell's pod never opens, and no clan takes a shell**. The engine
  destroyed any node a positive hit reached and every child of a destroyed node outright; `Life::lose`
  now does nothing that leaves the life as it was, a child is handed minus its life, `Life::copying`
  takes the two statuses from the mesh flags, a node's condition reads its fraction, and a building's
  running items and its pod ask their node before they step. A unit test and three install tests pin
  it, all failing on the old engine, `mission_02s_shell_never_opens_its_pod` taking the place of the
  twenty-eighth round's two. A door that steps on after its node is gone is a stand-in, and what a
  walker waits for there is queued ([26-damage](evidence/life.md#hit-points),
  [27-ownership](../27-ownership/evidence.md#what-a-pod-does-with-a-shell)).
  *Coordinator re-read*: the loader's two tests at `0x1000f9d0` and `0x1000f9e3`, and the copy of the
  parent's `+0x14` and `+0x18` at `0x1001130e`–`0x10011344`.

- **Q:** Which round killed the hero in C02 M04's valley Light Tower, a rocket or a laser through the
  door

  **A:** closed 2026-12-20, read, heard and measured, **the engine wrong and four rounds' premise
  overturned**: no round did; the tower did. The hero on the pod is the tower's child, hung at the
  pod room's floor `i08`, node 9 (the placement re-parents a unit to the face's object at its node,
  `Terrain.dll:0x100262ee`, `0x10026314`; `SetParent` keeps the node as its joint,
  `AniMesh.dll:0x10017560`), and whenever a node's stage changes, rising or falling, the stage check
  (`Control.dll:0x10011220`) calls `0x10011af0` (`0x100118ac`), which lists the object's children,
  asks each its joint and kills every one hung at that node through its life system's slot 7, minus
  its whole maximum on node 0 with no shield or armour (`0x1000eb70`); node 0 at 0 writes `0xfffe`, and
  the frame's record update drops the hero. Node 9 copies the hull's stage, and the hull passed half
  its life: Part 4's whole soundtrack, matched against all 167 of `sounds.lib`'s sounds, has
  `Exp_frt.wav` over 0.5 once, at 1313.638 s, 0.987, 0.155 s after the death view, and only a
  building plays it, Part 6's two pod-room deaths giving it 0.17 and 0.18 s after theirs, *the
  control*; the panel's arc falls in single frames from 1295.4 s to about 84 % by 1312 s. The six full
  sectors, the whole figure and the rounds no ray brings within 12.27 m of a vital node all fit. The
  engine let the hero rise onto the tower and live; `Play::kill_hung_on` now kills what hangs at a node
  that steps (`c02_m04s_hero_on_the_valley_towers_pod_is_killed_as_the_hull_passes_half_its_life`).
  16 of the 20 campaign missions have a pod, and every pod but the small generator's goes so at its
  hull's or node's half. Whether the tower repaired after 1295.4 s is queued
  ([26-damage](evidence/life.md#hit-points)). *Coordinator re-read*: the single
  caller at `0x100118ac` and `0x10011af0`'s list, joint and kill. The kill moved
  C04 M02's plan: the monster's bomb takes the player's bunker from whole to its last stage in one
  blow at 141.983 s, and a hero still on its hull dies with it, so the plan walks him off at once;
  left on the pod he is killed and the mission fails, as
  `c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it` now asserts.

- **Q:** **Whether C02 M04's valley Light Tower repaired after 1295.4 s**

  **A:** closed 2026-12-23 by the
  read, **the engine right and the panel misread**: it did, and from 1290.8 s. The life arc's visible
  height is not its scale; fitted row by row to its own sprite, 94 rows at 4.525 px, the tower is at 87%
  as its turret goes and 78% by 1312 s, not 91% and 84%, so it was under a building's 90% at once.
  *The control*: the hull's colour gives the same life within 0.3 at each of the seven steps after. A
  building's takt runs the repair decision at every timer (`Behavior.dll:0x100054d4`–`0x100054e4`), the
  clan is the Enemy's, the battery full and the repair unit on the living hull, and a building is refused
  every task that would switch it off (`0x10017a48`). It mends 80 a second times the hull's own share
  (`Control.dll:0x10021d20`), 1,300 hit points in 22.7 s: one row of the arc at most, and 0.0023 of the
  hull between two hits, where the tower's roof, which no hit touches, drifts by up to 0.009. So the
  recording can show neither the repair nor its absence, and no other building was found to set beside it
  (`c02_m04s_valley_tower_repairs_its_hull_by_less_than_the_panel_shows`)
  ([26-damage](evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).
  *Coordinator re-read*: the takt's timer and decision, the refusal and the rate.

### Damage, sensors and ownership

- **Q:** [M4] The hit test's point-in-triangle test (`0x10011090`) and the landscape's own cell
  size

  **A:** closed 2026-09-18, and the engine was wrong twice. The test borrows both halves from
  `Ngi32.dll`. The plane half is one-sided with **no epsilon** — `n·v < 0`, `d(p₀) ≥ 0`, `d(p₁) ≤ 0`,
  each against exactly 0.0 — and the containment half is **`mrnPointInPoly`** (ordinal 202,
  `0x10001e60`): **not barycentric** but a dominant-axis 2D projection, whose axis comes from two
  comparisons rather than a maximum, with three edge cross products each multiplied by the normal's
  component on the dropped axis and required `≥ 0`, no epsilon, a point on an edge inside. That
  product is the full dot with the normal up to a positive factor, so it is an edge test signed by
  the face's **own stored normal**, not by its winding — and the two differ on **8 of 241887** mesh
  faces. New with it: **`0x1001110c` makes a batch flagged bit 1 two-sided**, rerunning the plane
  test with the segment reversed, on **1477 of 15153 shipped batches** — `static.rlb` 946,
  `fortif.rlb` 440, `turrets.rlb` 31, `weapon.rlb` 28 and 32 across three more archives, the trees
  and the buildings (counted here independently). And the landscape's cell is **the map's extent
  over the grid its own file states**: cells across from the square stream's NRes link-count field,
  cells down from its element count over that (`0x100178e6`–`0x1001794f`), the cell itself from cell
  0's box. *Measured on all 33 maps*: the stated grid equals the corner-derived grid **33 of 33**
  (16 × 16 on 28, 8 × 8 on 5), cell 0's box equals extent ÷ grid **33 of 33**, and the cell runs
  **49.90 units (map 41) to 311.28 (SC_3)** over 22 distinct values — never the engine's flat 16 m.
  Both fixed and tested ([26-damage](README.md), [03-terrain](../03-terrain/)).

- **Q:** [M4] Which node flag makes a node vital (is AniMesh query `0xe` the mesh node's flags?)

  **A:** closed 2026-09-18: **yes, and the bit is `0x200`**, which is what the engine already had. Query `0xe`
  reaches the mesh node's own stream-1 record — pointer at the runtime record's `+0x12c`, indexed by its
  `+8` at a stride of 38, the first `uint16` — where query `0xa`, four ids along, answers the *runtime*
  word instead; the life loader tests bit 9 of the former. Measured: 90 of 1845 mesh nodes on 9 of the
  435 meshes, and a coherent 90 — every one a geometry-bearing segment of an articulated limb or body
  chain (the hero's body and legs, the animals' necks, heads, tails and wings, the hero turret's two
  arms), 0 of `fortif.rlb`'s 273, and none on a wheeled or tracked chassis. Named against its neighbour
  as asked: mask `0x10` is broad, 861 of 1845 over all nine archives, where `0x200` is narrow; they
  coincide on 8, each the leaf of a flagged chain. Why the bit falls on those nine models and not on the
  other walkers' legs is not established ([26-damage](README.md)).

- **Q:** [M4] Whether vegetation and rock carry node life

  **A:** closed 2026-09-18: **they do**, and the
  engine was wrong. A placed tree or stone goes into the game as agent type 10, and the agent build
  gives every agent a control system and queries its `ILifeSystem` before any branch on the kind; the
  life loader then branches on kind 10 to set the low-life mark at 0.3 of the total rather than 0.2,
  which is only reachable if scenery has a life system at all. Measured: all 81 `STAT` records name a
  `.ndp` and a `.ctl`, 123 node rows, 1 to 1500000 hit points, **none 0**, with `explode_tree` and
  `explode_stone` to play. The control is the same query by tag: 63 of 63 `BTLU`, 146 of 146 `EXTO`,
  **0 of 34 `FORT`**. And scenery is the one thing built at its placement scale, the tick rescaling
  every node's life by the three factors multiplied, so Mission 01's `s_tree_04` at 3 has a trunk of
  81000 rather than 3000 and Mission 02's `s_stone_10` at 21 holds 4630500000. Fixed and tested
  ([26-damage](README.md), [04-missions](../04-missions.md)).

- **Q:** [M4] Whether a round's ground test strikes the water surface

  **A:** closed 2026-09-18: **it
  passes through, and the engine was right for a reason it did not have.** A round's ground query
  (`Control.dll:0x1001d9d0`) is eight dwords excluding world flags `0x208` and class `0x24`, which
  `GetFirstIntersectedFace` folds inline into the landscape's own mask (`Terrain.dll:0x100209a9` for
  the flags, `0x100208e3` for the class): the flags word's `0x20`/`0x80` and the surface word's
  `0x02`/`0x01`. Surface `0x02` is the water sheet, on exactly **3630** faces; the other three are
  on **0, 0 and 0 of 275882** — the control being the same scan on the same two fields, which does
  find the 3630. So a shot into a lake splashes on the bed, while the sight ray, which excludes
  nothing, stops on the surface ([26-damage](README.md)).

- **Q:** [M4] What a dead unit leaves (wreck, damage stages), and what `iron3d.dll` does with owner word
  `0xfffe` (37 compares).

  **A:** closed 2026-09-20, **the wreck half stale and the `0xfffe` half read**.
  The wreck was already in [26-damage](README.md): a unit is deleted the controller's `+92` ms
  after death, a building becomes a shell, and stages are `N − ceil(N·life/max)` drawn from the mesh's
  slot index. What was left was that doc's own *guess* that a radar passes over wrecks, and the owner
  word is what settles it: it lives at the control system's `+0x550`, reaches the game through
  `ILifeSystem` slot 11 and `IGameObject` slot 17, and has two reserved values — the constructor writes
  `0xffff` (`0x100070c7`) and **death writes `0xfffe`** from two inlined copies (`0x10011098`,
  `0x10003354`). It is **one-way**: the setter (`0x1000f1f0`) refuses to write when the word already
  reads `0xfffe` and refuses to write `0xfffe` itself. The **37 compares are one idiom, not 37
  decisions** — 30 through slot 11, 3 through slot 17, 3 from the record's cached `+0x24`, 1 from a
  target-list contact — guarding lists and pickers (13), the HUD (6), the target list (9), the view and
  the player's own unit (6), two component tests and a rebind. **7 of the 37 stand within a dozen
  instructions of an `imul …, 0x68`**, the clan-record stride, which is what the value means: `0xfffe`
  is *not a clan index*. Control, *measured*: **0 of the 864** placed objects of the shipped missions
  carries `0xfffe` or `0xffff` in a clan word, against ClanIDs 0×124, 1×220, 2×69, 3×37, 4×11, 5×2 — a
  mission cannot author it. The engine was already right
  ([27-ownership](../27-ownership/), [26-damage](README.md)).

- **Q:** The `.exp` record's two 1.0 floats, for which no reader was found

  **A:** closed 2026-09-18 as a
  **negative with its control**: the thread the doc named ends, and nothing reads them. The record is
  792 bytes on all 144, exactly `0x18 + 12 × 64`, so nothing is unparsed. Its bytes reach one pointer,
  the `.exp` cache, whose only fetch is the known one — and no module in the install holds the string
  `.exp` besides. That pointer is stored at offset 0 of the hit record, and the hit's `+0` is
  dereferenced in four functions, each reading the first dword only, the kind. The control is that the
  same enumeration finds four of the six scalars and all twelve names at named addresses: it is not
  blind to two adjacent floats between the radius and the placement word. What they are *for* is left
  as a guess the layout supports and the code does not settle ([26-damage](README.md)).

- **Q:** [M13] The wreck's burn

  **A:** closed 2026-12-05, read, what is left queued, and the engine was
  wrong: **under a fifth of its total a building burns out from its last node down, its own repair
  off.** The burn sends 0.1 × the mark × the seconds to `Control.dll:0x10010ba0` with its first flag
  set, which takes the loss whole from the last node down to node 0 (`0x10010d87`–`0x10010e07`) and
  walks from node 0, so each node is destroyed in turn, its `.exp` playing, node 0 last. Every
  critical update sends each class-15 device property `0x600` = 0 (`0x10012c4e`–`0x10012c97`), which
  the repair system's slot 3 (`0x10022c90`) stores as off. Only life given back over the mark puts it
  out, which is a dock's and no building has one; an invulnerable object (`+0x5b0`) runs no update
  (`0x10012a47`); and a round never burns, kind 9's base class (`0x10032290` → `0x10007330`) ticking
  by `0x1000cbb0`, which never calls the life update. The engine had no burn; a generator brought to
  0.19 of its 2,464,001 now loses node 0 9.7 to 10.3 s after it goes critical. *Coordinator re-read*:
  `push 0x600` at `0x10012c87`, the kind test at `0x10032290`, `0x1000cbb0` in the vtable at
  `0x1003b924`, and the repair's slot 3
  ([26-damage](evidence/life.md#hit-points),
  [13-control](../13-control/evidence.md#critical-damage-block-entries-6-and-7)).

- **Q:** [M13] What a building whose node 0 has died stops doing

  **A:** closed 2026-12-05, read and
  measured, and the engine was wrong: **it is nobody's.** The owner word is the clan's index,
  `0xfffe` is no clan, and the word is one-way (`Control.dll:0x1000f1f0`), so the clan's lists and
  counts, function 52, the radar, the picks, the selection and the target list all pass the shell
  over, and only its control system runs on. For kind 3 the death path stops before the death time
  and before the collision manager lets it go (`0x100110ab`): it stands a solid that rounds meet and
  do nothing to. **Every node goes with node 0** — 0 of the 30 building meshes with a damage table
  roots anywhere else — which corrects docs/26's "they can still be shot apart". The engine kept the
  building's clan, its radar contact and its place in the picks, and takes all three now, which stops
  its takt; function 52 answers `0xfffe` for it
  ([26-damage](evidence/life.md#hit-points)).

### Mission 03, *The Field Base*

- **Q:** What a building going up is still reached by: what interface `0x20` slot 3 answers for a
  node hidden by action 1, and whether Behavior's hall-way searches pass over a building in the
  second between its showing at 40 s and its sphere's end at 41 s.

  **A:** closed 2026-11-10, read,
  **the engine right on the blast and wrong on the transport.** **Slot 3 answers a hidden node with
  its own sphere**: the falloff's request (`0x100436e0`) sets its fourth word to 1 (`0x100126f5`),
  which takes the one-node path (`AniMesh.dll:0x1000f3c5`), reading the node's matrix and its
  stage's level-0 slot (`0x100124d0`) and never the flag word; the sweep for that flag finds the
  same 9 sites as before, the draw's two among them, and none on this path. So a blast hurts a
  building going up as one standing, as the engine had it, now pinned. **None of the four hall-way
  searches reads `0x20c` itself.** The refit takes its buildings from `0x100156b0`, which passes
  over one whose `0x20c` reads 1 (`Behavior.dll:0x10015732`), so a building going up is no dock for
  its whole 41 s, as the engine had it. The transport's mine and storage picks pass over a hidden
  vertex alone, and its route then asks the building it picked for `0x20c` (`0x10032917`,
  `0x10032944`) and, while that reads 1, clears the walker (`0x1003c540`) and waits, asking again
  each tick (`0x100324d3`, `0x100325dd`). So between 40 and 41 s a transport takes the new mine and
  waits for it, where the engine passed it over and, with no other mine, ended its task; it waits
  now, pinned on Mission 03 at 40.5 s. Whether a production order reaches a factory whose task is
  still the sphere's is queued
  ([26-damage](evidence/hits.md#what-a-hidden-node-is-left-out-of),
  [32-builder](../32-builder/evidence.md#transporting-ore)).

### Mission 04, *Teleport*

- **Q:** The sphere behind `IBuilding` slot 15.

  **A:** closed 2026-10-10, out of the second
  sphere's line under *Motion, ground and controls*: **the building's construction sphere**,
  `Terrain.dll:0x1005c540`, named `CBuilding::GetConstructionSphere` by its own panic — the
  sphere round the `.bas` outer ring, plus 5, that the builder's dome is framed by, a patrol's
  octagon is drawn about while the dome runs, and a shield's bubble stands on
  ([26-damage](evidence/shields.md#a-round-meets-a-bubble),
  [31-packages](../31-packages/README.md#what-isnt-known)).

### C03 Mission 02, *The Convoy*

- **Q:** **The Light Tower's shield under fire.** A large translucent green dome over the tower's top
  while it is attacked (48:30–49:20), not set beside the engine's

  **A:** closed 2026-12-18, seen and
  measured, **the engine wrong and fixed: it drew no shield's flash at all.** The two tries had shown
  none for reasons of their own: at `--face mtow02.dat,90` the hero stood 17 m from Enemy 2's unit 9 and
  died 3.3 s in, its sight still the 24.4° up the game starts it at. With the sight levelled, from 262 m
  south, the hero's laser hit the bubble 55 times in 10 s and still nothing was drawn: a shield's effect
  was loaded only at its first hit, after the frame's materials were resolved, so its sprites had no
  look and were passed over, every shield's in the engine. Every shield's effect is loaded with the play
  now, and with each object made in it. Set side by side at the same 1.3 rad field on a 1280 px frame,
  the translucent dome, `ENV_wave_G`'s ring, is 350 px across at 257 m against the recording's 360 at
  262 m, the green ball on the hit about 100 px against 90 to 110, and each flash lasts 0.5 s, its
  effect's length, against 0.4 to 0.6
  ([26-damage](evidence/shields.md#what-a-shield-hit-draws)).

## Readings since corrected

- **Was:** after its turret, C02 M04's valley Light Tower loses life on its target panel in four single
  frames, at 1295.400, 1302.883, 1309.667 and 1311.867 s. The top of the arc stands 35 px under full
  after the turret and 63 px at 1312 s, of the 383 it spans full on the 4K frame: about 91% and 84%.

  **Now:** 2026-12-23: in seven, at 1293.5, 1295.4, 1300.4, 1302.9, 1307.7, 1309.7 and 1311.9 s. Read by
  the rows of the arc's own sprite, it leaves about 86% after the turret and 78% at 1312 s
  ([In the tick the hero is lost](evidence/hits.md#in-the-tick-the-hero-is-lost-the-tower-falls-to-its-hull)).

- **Was:** `AniMesh.dll:0x100106d0` is part of the segment query a shot's hit test runs.

  **Now:** 2026-09-29: it is the node visitor of the point-inside test, and the segment query's is
  `0x10010dc0` alone
  ([What a hidden node is left out of](evidence/hits.md#what-a-hidden-node-is-left-out-of)).

- **Was:** the first word of an `.exp` is a count.

  **Now:** 2026-09-13: it is the kind of hit
  ([A hit, from the round to the node](evidence/hits.md#a-hit-from-the-round-to-the-node)).

- **Was:** that a blast cannot reach node 0 of the 12 building models that draw nothing at it, having no
  sphere to overlap, was a *guess*.

  **Now:** 2026-10-31: it is *read*: such a node answers a radius of 0, and the falloff multiplies the
  damage by 0 for one ([Which buildings that can happen to](evidence/life.md#which-buildings-that-can-happen-to)).

- **Was:** nothing in the game reads `Decision_RepairOn` and `Decision_RepairOff`.

  **Now:** 2026-09-13: the AI's repair decision reads both
  ([What the AI does with the switch](evidence/life.md#what-the-ai-does-with-the-switch)).

- **Was:** the wreck's burn is spread over the object's nodes.

  **Now:** 2026-12-05: it is taken whole from the last node down, node 0 last
  ([Burning](evidence/life.md#burning)).

- **Was:** 2026-12-20, of C02 M04's valley tower in "Let's Play - Parkan: Iron Strategy, Part 4": measured on
  the 4K frame, the top of its teal arc stands 35 px of its 383 under full after the turret, about 91%, and
  63 px by 1312 s, about 84%, falling in single frames at 1295.400, 1302.883, 1309.667 and 1311.867 s. So it
  is under 90% from 1295.4 s; a repair switched on there would have gone to the hull first, some 28,000 short
  at 80 a second, before the turret, and whether it did was not established.

  **Now:** 2026-12-23: the arc's visible height is not its scale. Fitted row by row to its sprite, the tower is
  at about 87% as its turret goes and 78% by 1312 s, and it was repairing from 1290.8 s, too slowly for the
  panel to show ([C02 M04's two Light Towers](evidence/life.md#c02-m04s-two-light-towers)).

- **Was:** openparkan hung a flyer on the face under it at any height, so it was killed with the building: C05
  M01's monster, sent to bomb the player's generator, was lost whole to its own bomb, 35 to 50 m aside of it
  and 70 to 90 m up, in 3 plays of 7.

  **Now:** 2026-12-28: it hangs a unit only where the unit's sphere lies wholly inside the building's, as read
  ([A flyer over a building](evidence/life.md#a-flyer-over-a-building)).

- **Was:** two tries in openparkan showed no flash on C03 M02's Light Tower. Stood 90 m east of it (`--face mtow02.dat,90`), the hero was 17 m from Enemy 2's unit 9 and lost 3.3 s in, and the game takes the hero with its sight 24.4° up, so its fire went over the tower. With the sight brought down and the hero 262 m south the laser met the bubble, and still nothing was drawn: the engine loaded a shield's effect at its first hit, after the frame's materials had been resolved, and a sprite whose material has no look is passed over. Every shield flash in the engine had the same fault until something else resolved the looks again.

  **Now:** 2026-12-18: every shield's effect is loaded with the play and with each object made in it, and the flash is drawn from the first hit ([What a shield hit draws](evidence/shields.md#what-a-shield-hit-draws)).

- **Was:** a hit "lives in the target's own queue".

  **Now:** 2026-12-30: it waits in the queue of the object that exploded, which the damage stage fills and
  that object's next tick goes through. The target is handed the hit itself and deals with it at once
  ([What nothing reads in an `.exp`](evidence/hits.md#what-nothing-reads-in-an-exp)).

- **Was:** the segment-plane test compares with exactly 0.0 at `Ngi32.dll:0x10037220` and `0x10037224`.

  **Now:** 2026-12-30: the first holds −1.2e-37 and only the second 0.0. The SSE build reads the second alone,
  and the other three take their first comparison against the first. No shot can tell
  ([The triangle test, exactly](evidence/hits.md#the-triangle-test-exactly)).

- **Was:** two of the calls that take life off through the node update are a collision's
  (`Control.dll:0x1000d212`, `0x1000d2f9`).

  **Now:** 2026-12-30: both are a round's own, at a shield's bubble: the sector's strength where it goes
  through, and all its life where it stops
  ([Nobody repairs anybody else](evidence/life.md#nobody-repairs-anybody-else)).

- **Was:** no round or blast of C02 M04 does more than 680.

  **Now:** 2026-12-30: 680 is the most of a machine's rockets. Two designs carry a laser of 750, and the flamers of
  the Light Tower and of the Small Bunker do 790. A full shield sector there holds 1,665, so nothing that rested on it
  changes ([What killed the hero](evidence/hits.md#what-killed-the-hero)).

- **Was:** the AI switches repair on by the life alone, under half or under 90% for a building. So C02 M04's Light
  Towers, which keep 91.7% and 92.8% without their turrets, do not repair a turret shot off and nothing else.
  openparkan did so, and switched repair on for a battery under half and for empty guns besides.

  **Now:** 2026-12-31: *needs service* (`Behavior.dll:0x1001c700`) asks for worn parts too, and a turret under
  three tenths or a gun under a fifth is enough. Both towers repair at their next takt, as the player who reported them
  remembered. The battery's half and the guns send a unit to a dock and are not asked here
  ([What the AI does with the switch](evidence/life.md#what-the-ai-does-with-the-switch),
  [C02 M04's two Light Towers](evidence/life.md#c02-m04s-two-light-towers)).
