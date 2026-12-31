# History

## Closed on this page

- **Q:** Whether a generator's sliding door throws a runner, as openparkan's did.

  **A:** **read** and *measured* 2026-12-31: it does not. The player who knows the original said so, and the push-out
  read again from its start shows why: it gathers its faces by the segment's filter, so the quads in a doorway are
  not among them and hide no leaf ([A runner between two sliding leaves](evidence/buildings.md#a-runner-between-two-sliding-leaves)).
  The engine gathered them. That took the fronts off all 56 of the game's doors, and the hero sank in between the two
  leaves' edges: 45 walks of 48 were thrown, and none is now. Where the filter goes had stood in the evidence as *not
  traced*, and the function as unread in the ledger, while the engine was taken to do as read.

- **Q:** The shape of the hole a building leaves when it is killed while still being built.

  **A:** **read** 2026-12-31: the one its construction sphere's phase had filed last, for good. A new
  building leaves none in its first 30 s and the octagon round its sphere from then on; one being
  upgraded its ring for 25 s and then the octagon
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)). The engine had that
  right. It did not take off a felled tree's or stone's hole, nor the octagon of a building an upgrade
  had replaced, which lay over the new one's exits for good; it does both now.

- **Q:** How the game cuts an outline out of an areal, point by point.

  **A:** **read** and *measured* 2026-12-31, the whole of it
  ([How a footprint is cut out of an areal](evidence/routes.md#how-a-footprint-is-cut-out-of-an-areal)):
  the merging with the holes, the crossings at an edge's end, the walk round a union, the order the
  statics are cut in, and what is thrown and who catches it. The engine's pieces are the same on 1388 of
  1394 areals. It took every footprint on an areal for an obstacle of the local path, where only a
  contour wholly inside a sub-areal is one, and walked a unit out of the union of the footprints about it
  where the game takes the one footprint, 1.5 m out; both are now as read.

- **Q:** Whether the doors a passage opens are listed in the building's file.

  **A:** **read** 2026-12-31: they are. A link's tail is four pairs of a node and a mask, and the
  building's items that play those nodes are found as its behaviour attaches
  ([The hall-way gates](evidence/routes.md#the-hall-way-gates-in-the-shipped-buildings)). The items were
  read on 2026-12-20 for the walk in, and the line had stayed open here.

- **Q:** What the areal map's linked zones are, and whether a search refuses a goal in another.

  **A:** **read** and *measured* 2026-12-31: the numbered parts of the map that hang together, 92 on the
  33 maps, and **nothing reads the number**
  ([The zones](evidence/routes.md#the-zones-which-nothing-asks-for)). The engine keeps none.

- **Q:** How the areal map is set up, and whether the engine starts the same way.

  **A:** **read** 2026-12-31: empty lists, ids from 1 and the twelve build schemes, with no random number
  drawn, no switch asked and no default ([How the map is set up](evidence/routes.md#how-the-map-is-set-up)).
  The engine does.

- **Q:** What frees a flyer beside a pod room's wall.

  **A:** **read** 2026-12-24: nothing of its own does, and
  the game's can stand there as the engine's does
  ([A flyer shut out of a pod room](evidence/driving.md#a-flyer-shut-out-of-a-pod-room)). Not seen in
  a recording.

- **Q:** What holds the monster of C04 Mission 02 back on its raids.

  **A:** **read**, the last of it
  2026-12-27. The planner tests the velocity the Wizard asks for before the step holds it to what the
  machine can do, and a big flyer asked down or on at more than its fast anchor's box stays in its
  slow ones, at 4 and 5 m/s, at the start of a leg
  ([A driven machine's step](evidence/driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep));
  its lean turns part of each climb and dive into speed ahead, and holds the first raid's
  other 3 to 12 s
  ([The lean steers](evidence/speed.md#the-lean-steers-a-driven-machine)); and its points stand over a
  scaled stone at the model's own size, so it does not dive past `s_stone_12`
  ([Finding the ground](evidence/ground.md#finding-the-ground)). The bunker falls at 154.8 s at the median and the
  recording's at 155.8, and the second raid's first leg takes 25.8 at the median of draws from 21.7 to
  40.2, and the recording's 24.0.

- **Q:** What keeps a walker standing on a building's floor upright under a low
  ceiling ([above](evidence/collision.md), "A low ceiling and a
  walker on the floor under it"): where the frame is drawn among the move, the
  collision pass, the ground contact and the push, or what keeps the pair from
  pushing. Which message runs the collision object's sphere refresh
  (`Control.dll:0x1001fec0`, case 0 of the switch at `0x1001f548`) is not read
  either.

  **A:** **read** 2026-10-01, in the part that mattered: nothing keeps the
  pair from pushing, and what it pushes out is not the agent's sphere but the
  unit's **node sphere**, held to 7.5 on a robot, which the collision object
  keeps in a second record and message 1 refreshes
  ([Collision between objects](evidence/collision.md)). Where the walker
  stands the warehouse's ceiling does not reach that sphere
  ([Walking into a building](evidence/buildings.md#walking-into-a-building)).


  **Q:** Still open: where the frame is drawn among the move, the collision pass, the
  ground contact and the push. A stand-in draws the body where the contact last
  held it.

  **A:** **read** 2026-10-31: after all four, and the order is the move, the
  pass, whose last act is the push, and then the contact, so a down push on a
  building is lifted back before the frame is drawn. The engine had the picture
  right, and the push's place in the frame was written up wrongly here
  ([Collision between objects](evidence/collision.md), "Where the frame
  is drawn").

- **Q:** How the velocity integrator's pull toward *command × top speed*, with the
  command left at 0, combines with a velocity the Wizard writes every frame.

  **A:** **read**
  2026-12-13: it does not. A standing written velocity skips the integrator, and only the
  clamp to the live top speed on each axis is left
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).

  **Q:** Whether the
  Wizard's spin, held to ±1, is a rate or a fraction (a key sends +0.7)

  **A:** **read** for the spin integrator: the spin triple is a fraction, and a step
  turns the hull by spin × the live turn rate × dt (`0x10014b56`,
  [30-turrets](../30-turrets/evidence.md#the-hull-follows-the-turret)).


  **Q:** That the Wizard writes the same triple is not traced.

  **A:** It does, `+0x1d4`, with
  the angle over dt × the live turn rate
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).


  **Q:** The slope brake, at least, is read to pass a written velocity over, body `+0x1a8`; what does the
  holding when it does is not established

  **A:** **measured** 2026-10-31: the areals
  do, 85 of 21700 walkable land faces lying past the cone against 75804 of 150291
  others, and the engine no longer brakes a driven machine
  ([Ground and slope](evidence/ground.md#ground-and-slope)).


  **Q:** Whether the game's hull turns past the heading the Wizard asks for: the spin is
  the angle over the frame's dt × the rate, and a step turns the hull by it × the rate ×
  the step's dt, so by the angle × step ÷ frame.

  **A:** **read** 2026-12-18: the Wizard's
  dt is no frame. Property 101 is the control's `+0xf0` (`Control.dll:0x1000e1d4`), the
  length of the state step it last began (`0x100058ae`), so a step as long as the last
  turns the hull by the angle, and past it only by the angle × (this step ÷ the last − 1)
  where a step outlasts the one before; and `+0x1d4`, which the planner tests, is that
  fraction, never a rate. The engine had the turn by the angle right and the dt wrong;
  it now samples a step ahead and turns by the spin × the rate × the step, and its
  planner still tests a rate, a stand-in
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).

- **Q:** The areal search (`MGraph`: algorithm, costs, and what the land answers for
  `0x303`)

  **A:** **read**
  ([The global path](evidence/routes.md#the-global-path)), and how a tree or a
  stone cuts the areals it stands on
  ([read](evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).


  **Q:** How the local path goes round its obstacle contours, and whether it widens
  them by the unit's size

  **A:** **read** 2026-10-31: round the nearest contour the
  line hits, by the shorter way about it, past each corner by the sum of its two
  edges' unit normals, √2 at a right angle; it reads nothing of the unit
  ([The local path](evidence/routes.md#the-local-path)). The engine walks an areal's triangles
  pulled straight, a stand-in, and keeps √2 off a corner where it kept the unit's
  radius.

  **Q:** Which areal the goal carries into the local path's 3 m test

  **A:** **read**
  2026-12-18: the one under the goal itself, which `MWalker::SetTarget` and `AppendTarget` ask the
  areal map for (`Behavior.dll:0x1003bd8a`–`0x1003bdd7`); the engine's goal carries it now
  ([Which place it passes over](evidence/routes.md#the-local-path)).

  **Q:** Still open: the contour walk itself,
  which the engine does not follow.

  **A:** **Read** 2026-12-20 and in the engine: a contour is hit
  where the line crosses it twice or more, the corners walked stop where the start sees the next
  edge from the contour's own side, and where the corner pushed off falls out of the outline or
  into an obstacle the generator queues the first crossing, the corners between, as read not
  those of the way it chose, and the last crossing, and starts 1 mm past it; after 100 passes it
  takes back what it queued ([The local path](evidence/routes.md#the-local-path)).

  **Q:** Left: which legs it runs
  on, the gate being the areal map's answer for a start on the edge two areals share, and what
  the global path queues about that edge besides the waypoint (`0x10037dea`–`0x100381d5`,
  `0x10036f6f` on), read in part.

  **A:** **Read** 2026-12-20 and in the engine: every leg inside one
  areal and none across an edge. A step queues no point on the edge it crosses, only the waypoint
  moved 0.2 m and more back into the areal it leaves and 0.5 m (0.2 from a sub-areal) and more on
  into the next, each with the areal it lies in (`0x100370b0`–`0x10037433`,
  `0x10037ea9`–`0x100381ec`); before them, where the way to the waypoint leaves a whole areal and
  meets a building's contour, the areal's corners 1 m in, the way round chosen by a sum that
  measures two edges the other way (`0x1003743b`–`0x100377d1`, "bCrosBadAreal"), and, out of a
  sub-areal, onto an exit and to a goal on one, its corners pushed in as deep as 5.82 m where the
  way meets a building (`0x10041a00`). So no leg the generator takes starts or ends on its outline,
  and a crossing at a line's own ends, which it counts, does not arise. A flyer whose walk is
  searched is a walker to the generator, whose tests are walker `+0x28`, cleared wherever the
  search runs (`0x1003bfcc`) ([The global path](evidence/routes.md#the-global-path),
  [The local path](evidence/routes.md#the-local-path)). The pieces of a broken areal are read too: overlapping
  footprints are one hole, the outer contour of their union, which the engine now keeps (90 pairs
  on 106 areals of the 28 missions), and a whole areal links to a broken one only across an edge
  that holds one sub-areal (`ArealMap.dll:0x10023316`), which no shipped edge fails; the engine
  still makes the pieces of the triangles that hang together, a stand-in, and the line is closed.


  **Q:** Which vertices the sub-areal tracer (`ArealMap.dll:0x1000fe00`)
  keeps, and so where a sub-areal's centre falls

  **A:** **read** 2026-12-18: every point its walk
  passes, forward along the sub-areal and back along the footprint, each crossing once; and the
  centre is their mean in three dimensions, or the first of up to 300 points drawn about it that
  lies inside where the mean does not, as the engine now measures a piece of a broken areal
  ([Which points a sub-areal keeps](evidence/routes.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).


  **Q:** How a walker in a hole walks out of it, and what it does with a goal in
  one

  **A:** **read**: from the nearest corner, 5 along the two edges' outward normals
  at 7 m/s, once idle; a goal in one is no node of the search, which fails
  ([Walking out](evidence/driving.md#walking-out)).

  **Q:** A box for a mesh of several parts

  **A:** **measured**: none arises, all 401 trees and stones the 29 missions place, of
  71 kinds, being one part; the box is the one mesh's header box
  (`AniMesh.dll:0x10014620`).

  **Q:** Whether every scenery object reaches the areal map's
  slot 3: `CLandscape`'s `+4` interface calls it with each object,
  2 to add and 3 to remove
  ([11-effects](../11-effects/evidence/sprites.md#which-draw-reaches-a-units-own-manager)),
  and slot 3 itself keeps out only what is not of kind 10 and what a gate on its
  own global refuses (`ArealMap.dll:0x1001f697` → `0x10014580`), which is not read.

  **A:** **read** 2026-12-05, and **measured**: the gate is the module's own export
  `GetSystemArealMap`, the landscape's interface `0x302`, which refuses nothing
  once the landscape is in the game; the mission load makes every record of kind
  2 and 3 as class 10 with the landscape for its parent, so all 401 trees and
  stones go to `OnAddStatic`, and the engine cuts all 401
  ([A tree or a stone cuts the areals it stands on](evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).


  **Q:** Whether the search measures a sub-areal from its centre

  **A:** **read**: the estimate
  (`0x100431c0`, through `0x100430d0`) asks the areal map's slot `0xc8`
  (`ArealMap.dll:0x1001ea60`) for a node's centre, a whole areal's the record's and a
  sub-areal's by its own index, its vertices' average, above;

  **Q:** the engine measures a piece
  from the record while its areal is one piece and from its triangles' centre once cut
  apart, a stand-in

  **A:** since 2026-12-18 it measures every piece of a broken areal as the game
  does
  ([Which points a sub-areal keeps](evidence/routes.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).


  **Q:** How the walker drops the points a
  unit has passed (`MWalker::ClearMoverReachedPoint`, `0x1003cfd0`)

  **A:** **read**,
  and that routine is the branch `UseWizard = 1` does not take: `0x1003c5c0` does
  it, and plans the walk again from a point passed more than 10 m off
  ([below](evidence/driving.md#dropping-the-points-a-unit-has-passed)).

  **Q:** How the walker goes to the point
  it finds off a non-walkable areal

  **A:** **read**: straight, no search, at 12 m/s,
  20 for an animal ([Walking out](evidence/driving.md#walking-out)).

  **Q:** What it does when its
  search fails

  **A:** **read**: nothing of its own, the queues already empty and the
  Wizard stopped; the task decides
  ([Walking out](evidence/driving.md#walking-out)).

  **Q:** How a unit's place comes to be on a
  building's map object and which vertex the search starts from

  **A:** **read**: by
  the Wizard passing a point the search put there or by the teleport, and the
  search starts from that vertex, giving it no point
  ([How a unit's place comes onto a building](evidence/driving.md#how-a-units-place-comes-onto-a-building)).


  **Q:** How a walk to a door gets past the building's own walls

  **A:** **read** 2026-12-13: the
  building's ring is cut out of the areals, so the search goes round it to the exit, which
  stands outside it
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)).

  **Q:** Who calls
  `MHallWay` slot 11 (`0x1000b390`, which links a building's exits)

  **A:** **read**: `OnAddStatic` and `OnRemoveStatic` alone, on every building
  ([Who relinks a hall way](evidence/routes.md#who-relinks-a-hall-way)); and it links them
  only **out**: the links **in** are the areal link pass's, which a building's own
  `OnAddStatic` runs on the areals under its exits;

  **Q:** what a
  vertex's size gate reads from the unit (`+0x960`) and its record (`+0x28`),
  what the link flags `0x10000` and `0x20000` mean

  **A:** **read**, and
  **measured**: the unit's size class against the vertex's own flag word, and
  the link's tail words 1 and 5
  ([The hall-way gates](evidence/routes.md#the-hall-way-gates-in-the-shipped-buildings));


  **Q:** the Wizard's heading curve (`0x10003d80`)

  **A:** **read**: the tangent at
  t + dt of a second cubic from the machine to the point, leaving along the
  hull's forward axis and arriving along the point's heading, its velocity; with
  flag bit 0 a straight blend of the two
  ([The heading curve](evidence/driving.md#the-heading-curve));

  **Q:** the engine holds the sample
  at a segment's end where the game's t + dt runs past it, a stand-in

  **A:** **read**
  2026-12-15: the game holds neither sample, and its takt keeps a segment only while
  its end is a frame on (`Wizard.dll:0x10001da6`–`0x10001ded`), so a sample passes the
  end only by the frame's rounding or on the first takt of a segment shorter than the
  frame, a whole millisecond at least; the engine now runs on along both cubics there,
  on a clock of whole milliseconds as the game's
  ([The heading curve](evidence/driving.md#the-heading-curve)).

  **Q:** who
  reads `Movement_FlyHeight`

  **A:** **read**: only `Behavior.dll:0x100153a0`,
  which nothing calls
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine));


  **Q:** and what height a flyer's walk points are given

  **A:** **read**: the walker's,
  the ground under each point, as the behaviour's ground routine answers it, and
  15 — 115 over a building, a tree or a stone — and for an animal 45 to 95
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

- **Q:** **What links the ground to Tut_4's Large Factory exit 67.** Read, a link
  from the ground into an exit is made only by the areal link pass, at the map's load, before
  any building is made, and on the areals a tree or a stone breaks; on Tut_4 that is exit 70's
  alone, yet the recording's helicopter goes in by exit 67.

  **A:** **read** 2026-12-13: the factory.
  Its behaviour sends its own id to `OnAddStatic` as it attaches, which relinks the areals under
  its own hall-way vertices
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)).

- **Q:** What cuts a destroyed building's hole again. No call to `OnRemoveStatic` for a building was
  found, the search above being over every shipped DLL, so its hole should stand until a static
  added beside it breaks the same areals. No recording looked at shows a walk across one.

  **A:** **read** 2026-12-15: nothing does, and a later cut puts it back. A building's ring is its
  behaviour's `+0x968` (`Behavior.dll:0x1000a611`), which only its constructor and its
  construction sphere's phases write, and its death leaves the shell in the game queue with the
  word at 1; the rebuild of an areal asks every static still filed on it for its contour afresh
  (`ArealMap.dll:0x10011994`–`0x100119ec`), and the shell answers its ring
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)).

- **Q:** **Whether the walk-face query reads a door's faces.** A large walker that
  reaches the Large Factory's front leaf while it is still sinking is lifted
  5.6 m onto the leaf's top by its feet's up pass, whose bound is 7.5, and rides
  it down for about a second, on the engine.

  **A:** **read** 2026-12-05, and
  **measured**: it does. The query poses the building's mesh first and visits
  every node whose flags lack 2, which no shipped node's carry, and nothing on
  its way asks about a door, where the push-out's asks `IsDoorOpen`. 54 of the 56
  leaves have an upward face, 156 of the 184 flagged 2, the floor; none is in a
  batch the contact's filter shuts out. So the game's walker rides the leaf down
  as the engine's does. The filter does shut out 24 portal faces on the
  institutes the engine took for ground, and the engine now passes them
  ([A door's leaf is ground](evidence/buildings.md#a-doors-leaf-is-ground-to-the-walk-face-query)).

- **Q:** **What keeps a flyer's sphere off a building's floor it is made on.** Its
  collision flags carry 8, so the floors push it, whole; Mission 02's L-2f, made
  5 m over the Large Factory's hall floor, would be pushed 33 m up in its first
  frame (*measured* on openparkan's engine), and the engine lets no robot keep
  the floors

  **A:** **read**, and **measured** 2026-10-01: nothing keeps it off;
  the floor only touches it. The pair pushes out the node sphere held to 7.5,
  not the 12.26 m agent sphere, and the contact rests that sphere's centre the
  held agent radius over the floor, which is no less on all 148 placed models
  ([The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).


  **Q:** Still open, and what the engine's stand-in now stands for: **which way a
  flyer takes to a pod under a floor**. With the floors kept the engine's
  helicopter stops over the Large Factory's hall floor, 14 m from the pod.

  **A:** **read** 2026-12-15: the hall way's, as a walker's is. `TrajectoryInBuilding`
  (`Behavior.dll:0x1003fde0`) takes a flyer's points from the vertices at their own
  heights, through the doorways and down the stairs and ramps. With the floors
  kept, Mission 04's helicopter goes in by exit 67, as the recording's does at
  152 s, and down the walker's way to the pod, the factory taken 25.2 s after it
  comes over the exit, against the recording's 23.5, with the floors kept or not
  ([The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).


  **Q:** The engine still lets a flyer past them: kept, they leave C04 Mission 02's command
  view three seconds after its flyer takes the research centre, which is not followed.

  **A:** **read** 2026-12-15: the view goes with the bunker, which `c4m2e1`'s monster raid destroys at
  138.3 s (its `Problems0`, sent at 60 s onto `CLASS_BUILDING|1`, `bp_b_02` bombs of 120,000 across
  45 m), and the frame's end rolls a bunker's view back once its building is destroyed; the game
  does the same. The floors only moved the bombs 2.9 s earlier, ahead of the install test's Esc.
  The engine keeps the floors now, a flyer's push-out and every mover's segment as read
  ([The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).

- **Q:** **What brings a medusa's written velocity inside its moving states' boxes.**
  As read, a grazing medusa is asked for 13 m/s and a climb of tens of metres,
  and holds its hover; the recording's medusas fly in their fight.

  **A:** **read**
  2026-12-15:

  **Q:** the body's step holds the velocity the planner tests to the live
  top speed in place, 2 across, 13 forward and 2 up (`Control.dll:0x100158e7`,
  on the control's `+0x1c8` that `0x100051ef` tests), so the climb is always in
  the box

  **A:** (*corrected* 2026-12-24: the planner tests what is asked, before the step
  holds it); the climb and the forward speed are in it while the first segment from rest ramps
  through 0.1 to 10 m/s, and the hover plans only at its anchors, 3.83 s apart
  (`0x100051c8`). A walk to a point 45 to 95 m up has a steep first leg whose
  forward ramp the anchor catches; a level leg's often passes 10 m/s first
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)). The
  farther of the recording's medusas hangs at least 42 m over the ground before any fight
  ([34-progression](../34-progression/evidence/missions.md#the-medusas)).

- **Q:** **Whether the game's walking animals walk to points 45 to 95 m up.** As read they
  are given them, and the leg's three-dimensional direction makes a walk out of a stop all
  climb; the engine gives a walking animal a walker's 15 instead
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

  **A:** *Narrowed* 2026-12-15:
  all 11 the missions place are given them, the animal's test at `0x10040f52` being an equality
  that all 29 placed animals meet, and the climb never reaches the planner, `0x3030` zeroing a
  walker's up axis; the height reaches a walker only through the leg's direction and time. Nor is
  it what holds C02 M03's tushkan: at the stand-in's 15 the tushkans stand too, three over 600 s
  of the 14 missions against the read's two. **Left**:

  **Q:** whether a tushkan in its stand anchor with
  6 to 18 m/s written can take any moving state (`a_a_l1.ctl`'s run anchor 107, with no edge in
  the cost table)

  **A:** **read** 2026-12-18: none can. At 6 to 18 m/s only the run anchor's box
  applies of the 8 anchors the planner tries (`Control.dll:0x1000524c`), and no edge of the cost
  table reaches it, so the stand plays again until what is written falls under 6. With the
  Wizard's dt read as a state step, the engine's tushkans on C02 M02 and C02 M03 stand so from
  their first walk; *derived* for the game.

  **Q:** Still left: a recording that tells the read from the
  stand-in, which *The Convoy*'s small lobsters do not, and why, raised, C04 M01's hard fight and
  two quick loads on C03 M02 go as they do

  **A:** **done** 2026-12-18: the engine gives all 11 the
  read's heights, and the stand-in is gone. Raised on today's engine, whose Wizard is timed by the
  state step, *Brute Force* is won on all three levels as its install test plays it, `41_mons`
  the last of its monsters left, and all seven of the program's save tests pass, the
  three quick loads on C03 M02 among them; what made both go otherwise on 2026-12-15, before that
  timing was read, is not followed. No recording tells a raised walk from a level one, and none
  needs to: the read stands without the stand-in
  ([A walking animal's points](evidence/driving.md#a-flyers-walk-points)).

- **Q:** Whether the walker's clear (`0x1003c540`) also empties the points the Wizard
  already holds. `ClearWizardPath` is logged at `0x10040e3b`.

  **A:** **read** 2026-10-31:
  not itself. It sets `+0xb4`, and the walker's next takt asks the Wizard its count,
  empties it if it holds any (slots 4 and 18, `0x1003d327`–`0x1003d33d`) and gives it the
  stop (`0x1003d342`).

- **Q:** **What lets a mover past a face flagged `0x20`.** The collision's own two
  filters take a triangle mask of 4 (`0x1001dbad`, `0x1001dbce`), and a round's
  takes `0x24`. The shipped data needs `0x20` passed: `fr_e_brige` flags its
  join cap with it where the other three bridges flag theirs 4, and its halves
  abut like theirs, so as read the energy bridge cannot be crossed. The batch
  word is the obvious other candidate — the query excludes batches flagged 8,
  and the energy batches carry `0x100` and no 8 — so either a third filter or a
  flag set on the loaded batch is doing it.

  **A:** **read** 2026-10-10: nothing
  lets it past, and nothing has to, twice over. The cap ends at the deck's
  surface and the sphere a pair pushes out, a unit's node sphere, rides over
  it: the hero's clears the deck by 0.59. And a mover standing on a building is
  a member of that building's collision manager and of no other, so on one half
  of a bridge it is never paired with the other, whose cap is the one that faces
  it; its own half's cap faces away, and a face stops and pushes only from its
  front (`Control.dll:0x1001fe40`, `0x1001c1b7`–`0x1001c256`, `0x1001dd42`;
  `AniMesh.dll:0x1000e900`). The batch word and the node word are both ruled
  out: the cap's batch carries `0x100` and no 8, and the pair's three filters
  carry 0 in both node words
  ([The cap where two halves meet](evidence/ground.md#the-cap-where-two-halves-meet)).
  The 183.8 m the hero walked before it stopped was the engine of 2026-09-20,
  which pushed out the agent's sphere and paired a mover with every building;
  either read alone takes it over. The engine no longer passes the bridge's
  `0x20`.

- **Q:** **Whether a control pod's glass canopy keeps out a unit too tall to pass under
  it.**

  **A:** The canopy's faces are the other `0x20`, 234 of them, and read they are
  a wall to a mover as the bridge's cap is. A pod waits with its canopy 5.5 to
  5.8 m up, the hero passes under at 3.77, and a small wheeled warrior at 5.84
  does not, turned back on a Small Tower's way down. No recording looked at
  shows a warbot at a pod. The engine lets every mover through those 234 faces
  as a stand-in
  ([A pod's canopy and a mover too tall for it](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).
  **Narrowed** 2026-12-15: every canopy face is an upright wall facing out of its
  ring, the push-out reads no batch word and hides no node for it, so the read
  leaves nothing that would let a tall mover by from outside; and the canopy waits
  with its lower edge 5.5 to 5.8 m up, at the first face over the pad or half a
  metre under it. Left: a
  recording of a warbot at a pod, and why Part 4's red on the Light Tower's pad
  rises from the foot of the view and stays below the eye, which a canopy coming
  down from the ceiling would not. The Small Mine's canopy, read, rings its pad as
  it waits, so a Small Mine taken at its pod in any recording would answer it
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).
  *Swept* 2026-12-18: no local recording has one. Of the three missions that place a Small
  Mine only *The Convoy*'s is anyone's to take, and the target panel read every 6 s over
  both its recordings names it once, at 150 to 230 m, the player driving away from it.


  **Q:** Why Part 4's red rises from the foot of the view and stays below the eye.

  **A:** *Seen*
  2026-12-18, as far as one bounded look goes: it comes to rest there. Its top edge holds
  its rows from 21:46.6–21:46.9 until the view leaves the cockpit at 21:47.5, about 7°
  under the line of sight, where the canopy at either end of its channel as read could not
  stand; what is red is not established, nor the question
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).


  **Q:** The canopy's way down

  **A:** **read** 2026-12-18: only the pod's own tick switches its item on,
  in its waiting state, for an object already in its zone (`Terrain.dll:0x100577df`), so nothing
  lowers it for a unit outside. **Narrowed** the same day, *measured*: no unit the AI may send is
  too tall for it, the 27 tiny and small ground robot models the missions place topping out 2.56
  to 4.07 m standing level against its 5.48 m; the 5.84 m of a small wheeled warrior was the
  engine's of 2026-10-10, and it is 3.56 now. And *seen*, as a sweep: over the seven training and
  *Tricky Tellus* recordings, read once a second, buildings are taken by the hero on foot and in
  *Unstable Equilibrium* by the clan's small warriors, none too tall, and no mission of the seven
  places a mine. Left: a unit too tall, a medium or large one driven in by the player, or one on
  a way in that runs beside the hanging canopy, at a pod in a recording
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).


  **Q:** What the push-out does with the canopy's faces for a unit taller than their lower edge

  **A:** *derived* 2026-12-20 from the read: it pushes from the nearest point on the lower edge, out by
  (r − D) h ÷ D and down by (r − D) s ÷ D, the outward share falling to nothing as the centre
  comes under the face, so a mover is held only while that share outweighs its step, and one
  whose sphere barely reaches over the edge slips under. Part 4's red, looked at to 21:53.4,
  rings the pad under the eye at every heading the hero turns to and goes as he walks off
  through it. Left: what the ground does with the downward share, what the red is, and a unit
  too tall at a pod in a recording
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).


  **Q:** What the ground does with the downward share

  **A:** **read** 2026-12-20: the machine on a
  building's floor takes a push that points down whole (`Control.dll:0x1000c9eb`–`0x1000ca3e`,
  its parent's kind 3), and the frame's ground contact lifts it back by as much, so only the
  outward share moves it.

  **Q:** A unit too tall at a pod

  **A:** **derived** from it, and **measured** on
  the engine, which now does as read: the canopy hangs at the room's first face over the pad or
  half a metre under it, so a sphere that clears the ceiling reaches at most 0.52 m over its edge,
  meets an outward share of a few centimetres a frame, and slides under at any driving speed —
  C02 M04's `24mtrk1`, reaching over the plateau Light Tower's ring, takes 0.026 m a frame from it
  at most against its 0.30 and drives to the pod; the medium walker `24mwlke1`, taller than the
  pod rooms it was tried in, never came to a ring. So the canopy keeps out only a mover that
  crawls under its edge. And the Small Mine
  waits with its canopy up like the rest: its channel is flagged 2, which the 2026-12-15 reading
  had missed; 19 of the 21 pods hang it 5.48 to 5.80 m over the pad (8.67 on the hangar) and the
  main teleport's waits under its pad's floor
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).


  **Q:** What Part 4's red is

  **A:** **narrowed** 2026-12-20, *seen* at 60 frames a second: the hero's own
  cockpit shell, lit red, on the valley Light Tower's dock and in the corridor beyond, in both of
  the recording's visits; not the pod, two rooms on, whose canopy is green, nor a shield or a
  warning; nor a lamp of the tower's, whose owner-only lights light the tower alone and not a
  child standing in it (`Terrain.dll:0x100472f9`–`0x10047317`, `0x10047619`–`0x10047631`,
  `0x10047a52`), its red ones outside and 24.6 m and more from the dock. The one red light the read
  lets reach the hero there is the dock's glow, `f_recharge_r`'s; but the dock serves only its
  clan's units and allies', and this hero is
  neither, its light is a 3 s ping-pong where the red holds steady for 3.2 s, and its sound, which
  fills the track over Part 6's dock, is not heard in Part 4's.
  *Seen* 2026-12-21, in the original: the dock lights whoever stands on it, *The Field Base*'s neutral
  generator's too, steadily, with no glow drawn and no sound, and at 14 m/s, seven times the speed a
  place counts an occupant at. **Read** 2026-12-23: it is the room, whose red floor and ceiling the
  building's mesh carries as area lights for whoever stands in it. The engine does as read
  ([A building's rooms light whoever stands in them](evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).

- **Q:** What a building's second sphere is: the one its collision object takes from
  its device manager's slot 12 and a round is swept against.

  **A:** **read**
  2026-10-10: its **construction sphere**, in the world. Slot 12
  (`Control.dll:0x1002c500`) asks the control's owner for `IBuilding` and hands
  a building's slot 15 the question (`Terrain.dll:0x1005c540`,
  `CBuilding::GetConstructionSphere`); anything else gets its agent's sphere;
  and the same call answers in `al` whether a shield's bubble is up. The
  round's sweep against it makes the bubble contact and gates nothing
  ([Collision between objects](evidence/collision.md)).

- **Q:** How interface `0x25` slot 3 turns an object's level-0 triangles into a
  push, and what slot 2 does with its 0.5

  **A:** **read**: the push accumulates
  over the unhidden faces within the sphere, nearest first, and is held to 4r;
  the 0.5 is how far off a triangle, in x and y, a point may still find it
  ([Collision between objects](evidence/collision.md),
  [Finding the ground](evidence/ground.md#finding-the-ground)). `0x1000e900` is now read
  too: a face in front of the centre within r, from its closest point. Whether
  any `Terrain.dll` class answers `0x25` is not checked.

- **Q:** Which scene nodes are types 1 and 3

  **A:** **read** for buildings: a
  `CBuilding`'s slot 11 is 3, so a bridge is ground. That a unit's and a tree's
  slot 11 give their collision kinds 4 and 10, so they are not ground, is
  *derived*.

  **Q:** Still open: what class message
  `0x201` returns through a mover's interface `0x10` (the size class is a
  *guess*; that class is read from a name's third letter, `Behavior.dll:0x1000cfb1`,
  but which name is not traced), the masses property `0x7c` gives a unit and a
  static object, and who sets a collision entry's skip flag 1.

  **A:** all three
  **read**, and the first two **measured**. Message `0x201` is the size class
  (`MBehaviour` `+0x960`), taken from the **root component's member name** the
  object's source 0 gives (`AniMesh.dll:0x100025e0`) — a unit's third letter
  and a **building's fourth**, which is the kind the node's slot 11 answers,
  4 or 3 (`Behavior.dll:0x1000cee0`); property `0x7c` is control `+0x538`,
  what the machine weighs in kg, and a static object answers nothing; and
  **nothing sets the skip flag**
  ([Collision between objects](evidence/collision.md)).

- **What stops a walker at a small sloped object**, such as a buoy. No read
  step does
  ([What a buoy does to a walker](evidence/ground.md#what-a-buoy-does-to-a-walker)).


  **Q:** Nor is it known who, if anyone, sets a collision object's pair handler
  (`+0x40`).

  **A:** **read**: the attach does, from interface `0x203`, so it is
  the manager the object registered with
  ([Collision between objects](evidence/collision.md)). What that
  manager's slot 7 does with a pair is still open.

- **Q:** Who sets the machine's counter `+0xd4`, which runs the life update — and so
  the ground damage — on every tick

  **A:** **read** 2026-12-15: the unit's own render, each
  frame it draws it through the unit's own first-person view (`IControl` slot 8 with 0,
  `AniMesh.dll:0x1001505a`); through any other camera it sets `+0xd0`, which does not run
  the life update
  ([Water and lava beds kill](evidence/ground.md#water-and-lava-beds-kill),
  [28-chassis](../28-chassis/evidence.md#when-the-picture-moves-between-steps)).


  **Q:** Whether a flying machine runs the ground contact at all.

  **A:** **read**: it
  does. The pass's only gate is that the agent's kind is 4, a unit
  (`0x1000cb90`), which a flyer's is; it runs on message `0x1c`, once a frame,
  and state bit `0x4` is what decides whether the machine falls
  ([Holding the body](evidence/ground.md#holding-the-body-on-the-ground)).


  **Q:** Still open beside it: which objects carry the flag `0x1000000` that holds r₂
  to 7.5.

  **A:** **read** 2026-10-01: the word is the unit's Type, which its
  behaviour's slot 14 answers, and the bit is `CLASS_ROBOT`, so every robot
  and no animal ([Finding the ground](evidence/ground.md#finding-the-ground)).


  **Q:** What the **contact points'** own up pass tests against

  **A:** **read**
  2026-09-30: r₂, the body sphere's own bound, which the pass copies into the
  fourth word of the record it builds from control `+0x2ec`, `+0x2fc` and
  `+0x30c` and compares with alone
  ([below](evidence/ground.md#a-contacts-up-pass-reaches-the-node-spheres-radius)).

- **Q:** Whether `PlaceObjectOnWorldFace`'s reparenting sends a collision object its
  message 21, so that a machine on a building's deck leaves the world's
  collision manager for the building's; and so whether a bridge's own faces
  ever push a hero standing on it

  **A:** **read**: it does, and the world's pass
  runs the building's, so they do
  ([Walking into a building](evidence/buildings.md#walking-into-a-building)).

- **Q:** How the building's mesh builds the capsule a door part is tested against
  (`Terrain.dll:0x1005a27f`).

  **A:** **read**: `IJointMesh` slot 5
  (`AniMesh.dll:0x1000fd60`) stands the node's level-0 box on its longest world
  axis, from one end face's centre to the other's, as wide as half an end
  face's diagonal; over the 56 shipped door parts it is narrower than the
  node's sphere on 56
  ([Walking into a building](evidence/buildings.md#walking-into-a-building)).
  Also **read** there: the filing leaves every door and the first computer shut,
  and a building's second computer running.

  **Q:** The node whose box bounds a pod's zone in
  height (`0x10058607`)

  **A:** **read**: the pod node's parent, its level-0 box
  in world space
  ([27-ownership](../27-ownership/evidence.md#the-zones-height-is-the-pod-nodes-parents-box)).


  **Q:** How a lightmap combines with a batch's lit colour

  **A:** **read**: [07-objects](../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn).

- **Q:** How a walker climbs a building's ramp while the ramp's faces push its
  sphere back; which way the hero takes to the Large Factory's pod

  **A:** **read** and **measured**. The push-out drops triangles flagged 2 unless the
  mover's collision flags carry 8, and every floor on the way carries 2. The way
  runs in by the west side door, down 30° stairs and a 21° ramp
  ([The way to the pod](evidence/buildings.md#the-way-to-the-pod)).

  **Q:** Still open:
  who sets a collision object's flags (`+0x10`), and which movers carry 8 and 4.
  That the hero lacks 8 is *derived* from the recording.

  **A:** **read**, and
  **measured**: the control, through the collision object's slot 5
  (`Control.dll:0x1001f670`), from its state's word — 8 unless the word
  carries 4, 4 from `0x4000000`. None of the 206 controllers mixes; every
  walker lacks 8 and every flyer carries it, and 4 is on 31 rounds alone
  ([The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).


  **Q:** Whether the slope brake reads a building's stair faces

  **A:** **read**: it
  does, since its normal is whatever faces the lift stood on;

  **Q:** how the
  recordings' heroes climb at a walk anyway is not read

  **A:** **read**: the brake
  is gated off on a face whose class carries 2, and the stairs and ramps are
  floors, flag 2, so they never brake
  ([Ground and slope](evidence/ground.md#ground-and-slope),
  [The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).

- **Q:** Where a gathered face's batch word comes from. It is the first word of what
  the face source's slot 3 returns (`AniMesh.dll:0x1000d71f`), and the 8 and
  `0x200` the collision query excludes are not written by `AniMesh.dll`. Also
  open: whether the `DEFAULT` and `PORTAL_*` quads carry that word

  **A:** **read**,
  and **measured**: the batch record's own first dword (`0x100134d0`); 8 is on
  633 of the 15153 batches, exactly the doorway and portal quads, and `0x200`
  on none
  ([The ground inside a building](evidence/buildings.md#the-ground-inside-a-building)).
  Still open: what the filter's first word `0x41e` selects, where the
  push-out uses its third argument (the step-1 filter), and what else reads
  triangle flag 2.

- **Q:** What joins the Large Factory's three hall-way groups; the front group never
  reaches the pod.

  **A:** **read**: the areal map, each group's exits linked to
  the walkable areal under them at a cost of 1, and the front group still never
  reaches the pod, with all 85 links counted. For a walker only the west exit
  67 does: the east and upper west exits join the interior across four links
  only a flyer crosses
  ([A building is drawn cell by cell](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals),
  where the hall way's groups are measured).

- **Q:** Who calls `CBuilding::PortalDrawNotify` with a portal's face.

  **A:** **read**:
  `CShade`'s portal fade (`Terrain.dll:0x1002c4d0`, from its mesh draw at
  `0x10045d30`), through the building's own `IMesh2` slot 4, as each portal
  batch is drawn: always for a sign (`0x10`) or an open portal (`0x40`), and for
  a `DEFAULT` doorway only within 1.3 × `PortalFarDist` ÷ the field of view of
  the camera, 95 at the game's 1.3 rad, beyond which the doorway is drawn black
  and its room not at all.

  **Q:** Which node a portal names

  **A:** **measured**: its
  batch record's `+6` halfword, the room beyond, on all 625 level-0 portal
  batches
  ([A building is drawn cell by cell](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** What the camera's field of view is in play, which scales a portal's fade: the
  outer camera's 1.3 is a *guess* ([30-turrets](../30-turrets/)), and the
  buffering camera starts at 1.7 ([03-terrain](../03-terrain/evidence/water.md#the-reflection-camera)).

  **A:** **read** 2026-12-15: the field the frame is drawn with, which `CShade::StartOfFrame`
  (`Terrain.dll:0x10045ef0`) copies from the view handing itself over (`0x10081be5`,
  `0x100465d8`) and the doorway's fade reads (`0x1002c44c`): 1.3 on the cockpit's camera and
  the outer camera, and what the zoom makes it, so that zoomed to 0.2 a doorway's far is 618;
  the engine takes the eye's own, and now leaves out the cells the portals do not reach
  ([A building is drawn cell by cell](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** Which cells a building draws, in two points: whether the command view's and the briefing's
  cameras count as in a building, theirs made with a parent out of a register
  (`iron3d.dll:0x100364a0`); and which portal batches the face source marks `0x20`
  (`AniMesh.dll:0x100135d4`–`0x10013647`), which the draw skips whole.

  **A:** **read** 2026-12-15.
  Their parent is the level's `+0xae0` (`0x10036db1`, `0x10031527`), the landscape
  (`0x100a2327`), class 1 (`Terrain.dll:0x1001f140`), so they never stand in a building, nor does a
  building's own camera, class 3; only the cockpit's and the outer camera on a unit do. The face
  source marks a doorway the load tied to doors (`AniMesh.dll:0x1000af10`, a segment one unit along
  each portal face's normal to the nodes flagged `0x80`) while every such door's channel stands at
  0 (`Control.dll:0x10021c9a`–`0x10021cd0`), whole and shown: **102** of the 625 level-0 portal
  batches, every one a `DEFAULT` doorway, one on either side of each of the 56 doors. The engine
  does both now
  ([A building is drawn cell by cell](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** The 57 batches that wear `DEFAULT` with no portal bit — three trees, four
  internal systems, three turrets and some buildings' lower levels of detail —
  which nothing in the draw skips, so the game draws them black; openparkan
  leaves them out.

  **A:** **measured** 2026-12-15: all 57 carry `0x100` alone and are
  one or two triangles. 26 lie at level 0 of a whole model, 13 on three trees, 12
  on four internal systems and one on the hero's turret, all slivers, small
  pyramids at the foot of a tree's box and the bottoms of two boxes; 8 at level 0
  of a building's damage variant; 23 at lower levels of detail. They are drawn
  black, and openparkan draws them
  ([A building is drawn cell by cell](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** Which `Land.msh` faces carry the world face bit `0x8` and class bit 8 that
  the ground search excludes; the landscape converts them to its own mask at
  `Terrain.dll:0x10022da0` (world `0x8` → `0x20`, `0x200` → `0x20000`,
  `0x400` → `0x2000`)

  **A:** **read**, and **measured**: **none do**. The
  landscape's mask is the file's face record read as one dword, flags low and
  surface high, so the two are the flags word's `0x20` and the surface word's
  `0x04`, and 0 of the 275882 faces across the 33 maps carry either — against
  3630 and 6102 for the same filter's other two bits
  ([What the filter excludes](evidence/ground.md#finding-the-ground)). Still open: what
  would ever set them. Every masked access to the face array in `Terrain.dll`
  is a read, and the only readers beside the query filters are the draw-order
  rebuilders, one of which gives such a face a batch of its own.

- **Q:** The contact records' flag 2, which hands the contact to the object's
  interface slot `0x7c` (`0x1001affd`)

  **A:** **read**, and **measured**: it lays
  the node the point carries along the ground under it, through `IAnimation`
  slot 31 and node mask `0x10`, and the twelve contacts that ask for it are the
  tracked chassis's belts
  ([28-chassis](../28-chassis/evidence.md#the-belt-lies-along-the-ground)).


  **Q:** Still open: flag `0x20`

  **A:** **read**, and **measured**: it asks for `0x2`
  to be worked out from the state's own last pose, and it is on 2410 of the
  2634 contacts — every walker's feet — of which 2217 stand up and are placed
  ([A walker's feet lie flat where the animation lays them](evidence/ground.md#a-walkers-feet-lie-flat-where-the-animation-lays-them)).
  Flag `0x1000` runs the
  record's group once while its node stands (`0x1001b08f`); no shipped record
  sets it.

- **Q:** Where G would ever differ from 1

  **A:** answered: nowhere but a `MAT0`
  record; the constructor and the ground contact are its only writers
  ([Ground and slope](evidence/ground.md#ground-and-slope)).

- **Q:** How the strafe angle's turn is split between the hull and the turret, and
  what `MCMD_FORWARD`'s ramp does

  **A:** **read**: the hull takes the whole
  change and the turret an offset that undoes it across the step; the ramp is
  a growing step per input update
  ([From input to motion](evidence/speed.md#from-input-to-motion)).

- **Q:** How often `World3D.dll`'s input update (`0x1000f100`, the manager's slot 4)
  runs, which sets how fast the keypad cruise ramps.

  **A:** **read**: once a game
  frame, which the mission loop runs uncapped, so the ramp is that much faster
  on a faster machine
  ([From input to motion](evidence/speed.md#from-input-to-motion),
  [14-controls](../14-controls/evidence.md#a-row-that-stays-down)).

- **Q:** Which node range the payload sum counts as the chassis

  **A:** answered: part
  0's nodes, the root object's ([Load](evidence/speed.md#load)).

- **Q:** Triples 5 and 6

  **A:** answered: 6 is the most the hull leans
  ([13-control](../13-control/evidence.md#the-lean-and-triple-6))
  and 5 how fast it rights itself
  ([The hull leans](evidence/speed.md#the-hull-leans-and-rights-itself)).


  **Q:** Still open there: who writes the vector at control `+0x348` that bits
  `0x10` and `0x20` right the hull toward.

  **A:** **read**: it is the motion
  body's `+0x194`, the averaged ground normal the lift writes (`0x10015e47`),
  since the body sits at control `+0x1b4`; and the turn's own sense is read
  too, a positive pitch tipping the nose down, roll the top left and yaw the
  nose left
  ([The hull leans](evidence/speed.md#the-hull-leans-and-rights-itself)).

- **Q:** Whether any module calls `CWorld` slot 5

  **A:** answered: none does
  ([Gravity](evidence/ground.md#gravity)).

- **Q:** Where `Speed_MaximumFactor` is applied, and the `+0x5fc` speed base

  **A:** answered: it caps an order's speed in `MWalker::SetTarget`, and the base is
  the live forward top speed
  ([How the AI asks for speed](evidence/driving.md#how-the-ai-asks-for-speed)).

- **Q:** Whether a module outside `Control.dll` stops a machine whose engines are
  unpowered

  **A:** answered: none reads an engine's power level; the AI stops
  driving a unit whose live top speed falls to its floor
  ([What sets the live limits](evidence/speed.md#what-sets-the-live-limits)).

- **Q:** What behaviour flag `0x800` (`+0xa04`) changes besides clearing the
  walker.

  **A:** **read**, and **measured**: it is read in two more places, both
  of which refuse the unit unless it is a building — `MBehaviour::AddOrder`
  and the self-given task factory — so it is the unit's leave to be ordered at
  all, and the three chassis that can never carry it are the Small Tower and
  the two shooting-range targets
  ([Flag `0x800`](evidence/speed.md#flag-0x800-is-the-units-leave-to-be-ordered)).
  Triple 2 is never read inside `Control.dll` — nothing reaches +32..+40 in
  either copy of the block ([13-control](../13-control/)) — and the AI reads
  its forward component as a floor.

- **Q:** Which of the Small Generator's exits the recording's hero used (the south
  one was inferred), and whether a shot opens a door sooner than an
  approach.

  **A:** **measured** off the recording's radar and target panel: the
  south way, across the south exits' row between 54 and 51
  ([The ways into Mission 03's buildings](evidence/buildings.md#the-ways-into-mission-03s-small-generator-and-small-bunker)).
  A shot opens a door from any range, and at both of Mission 03's doors the
  recording's hero shot it while still outside its reach: about 0.7 s and 1 s
  before the approach would have opened it
  ([A shot opens a door](evidence/buildings.md#a-shot-opens-a-door)). The generator's
  sliding leaves, whose faces carry no `0x10`, are class-12 doors a shot opens.

- **Q:** What component property `0x200` is, taken to be the door's node.

  **A:** **read**: `IDeviceManager` slot 6's id `0x200` (`Control.dll:0x1002bc1f`)
  answers the component's `+4`, the `.ctl` record's node, for every class; the
  weighing takes it as a node index too
  ([A shot opens a door](evidence/buildings.md#a-shot-opens-a-door),
  [13-control](../13-control/evidence.md#the-component-record)).

- **Q:** What height the seven tasks that build their own place hand the walker.

  **A:** **read**: the patrol's loop, the attack's move, go by place and the
  transport's walk ask for the ground + 15; follow keeps its leader's height + 5
  and get on board a height its routine never writes
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

## Closed from the queue

### Sky and rendering

- **Q:** **What light a dock lights whoever stands on it with**, and where it stands

  **A:** closed
  2026-12-23, read, measured and seen, **the stand-in replaced and two premises wrong**: no light
  stands at a dock; its room is red. A building's rooms are lit by lightmaps a unit cannot take, so its
  mesh carries its glowing faces a second time as flat area lights, stream 20: 1146 records of 48 bytes
  on 21 of the 435 meshes, exactly the buildings with an interior. Each draw of a unit asks the building
  it stands on for them (`AniMesh.dll:0x1000b480` → `0x10011260`) and colours six directional lights of
  the unit's own, along both ways of its three axes (`0x100070c9`–`0x1000718a`): colour × 3 × area ×
  (v · n)(v · w) ÷ |v|⁴, a tenth of it on the far side. So it lights units and nothing else, the hero, a
  warbot and an animal alike, steadily, with no clan, reach, wall or sound in it, and a dock at work
  keeps it under its sweep. The ten indoor docks have a red floor and ceiling, 119 m² each; the outdoor
  docks, the ore places and the teleport's in places have no lamp of their own. Against Part 4's run
  down the corridor, 21:45.7–21:46.5, the engine's shell goes (78, 106, 78) to (255, 106, 78) from 12 m
  to 1 where the recording's goes (87, 114, 94) to (244, 114, 94)
  (`a_dock_room_lights_whoever_stands_in_it_red_steadily_and_whatever_its_clan`). No clip looked at has
  a warbot on an indoor dock, so that it is lit there rests on the read
  ([24-motion](evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them),
  [07-objects](../07-objects/evidence/meshes.md#stream-20-is-a-buildings-glowing-faces-as-lights)).
  *Coordinator re-read*: the unit's ask, the building's sum and the six lights' making, and counted
  stream 20 apart, 21 meshes and 1146 records.

### Motion, ground and controls

- **Q:** [M3] How interface `0x25` slot 3 turns level-0 triangles into a push, and what slot 2 does
  with its 0.5.

  **A:** this line was **stale**: an earlier round answered it and this file was never
  ticked. The push accumulates over the unhidden faces within the sphere, nearest first, and is held to
  4r; the 0.5 is how far off a triangle, in x and y, a point may still find it
  ([24-motion](evidence/collision.md)). Whether any `Terrain.dll` class
  answers `0x25` is still not checked.

- **Q:** [M3] The ground contact's timing and dt, the pose its contact points use, the second
  sphere's radius r₂, and what lifts a sphere with no face under it

  **A:** closed 2026-09-18, all four.
  It runs **once a frame** for every unit, a flyer included — message `0x1c` to slot 24
  (`0x10007d03` → `0x1000cb80` → `0x1001a450`), gated only on the agent's kind being 4 — and its
  **dt is the frame's own milliseconds** at machine `+0xe8` (`0x1001b41b`), not the state step's
  length. Its points are read at the **frame's interpolated pose**: the pass makes no slot-25 call
  anywhere, every virtual call in it enumerated, and asks the node's current matrix, which the
  machine tick has just set by playing the mesh at that frame's time. That **refines the round
  before this one** rather than overturning it — the state's end pose is used once per state, to
  work `CONTACT_PLACE` out, and the run-time pass reads the live one. **r₂ is the node sphere's
  radius**, held to 7.5 only when it is under 20 *and* the object carries flag `0x1000000`
  (`0x1001a51b`–`0x1001a58a`; the constants at `0x1003c044`/`0x1003c048` are 7.5 and 20.0, read out
  here) — and it differs from r on **all 148 unit models the campaign places**, r₂/r from 0.42 to
  2.34, larger on 26 and smaller on 122, so the engine's `r₂ = r` was wrong on every unit in the
  game. **A sphere with no face under it is lifted by its whole r**: the failure path copies the
  centre into the ground point and the constant (0, 0, 1) into the normal, so the gap is 0, above
  −r, and the lift is r every frame; a contact point with no face is handled the same way and lifts
  by 0, its default normal still joining an average taken over the contacts' count **plus one**.
  Fixed and tested ([24-motion](README.md)).

- **Q:** Which `Land.msh` faces carry the world bit `0x8` and class bit 8 that the ground search
  excludes

  **A:** closed 2026-09-18: **none of them do**. The missing step was naming the fields. The
  ground search excludes world `0x208` and class bit 8; `Terrain.dll` folds each pair into one
  landscape mask, and the landscape's mask is the file's face record unconverted — the flags word low,
  the surface word high. So the two bits are the flags word's `0x20` and the surface word's `0x04`, and
  **0 of 275882 faces across all 33 maps** carry either, at both levels of detail. The reading is
  cross-checked on two bits of the same word that faces *do* carry: landscape `0x2000` is the flags
  word's `0x2000` on exactly the 6102 bed faces, and landscape `0x20000` the surface word's `0x02` on
  exactly the 3630 water faces — which is also the control. The engine's ground index was already
  exactly this filter. What would ever set them is not established
  ([24-motion](README.md)).

- **Q:** [M3] A state's use count `+0x94`, the state a machine starts in, the game's jitter random
  source, and a controller's request code before any is sent

  **A:** closed 2026-09-18, all four, and
  the engine was wrong on three. **A use count of 0 means the state never applies again**
  (`0x10001132`, tested before the code), and the planner spends one on its destination anchor
  unless it is −1 or already 0; *measured over the install's 1690 states*: −1 on **1607**, 30 on
  **80**, 20 on 2 and 10 on 1, every finite one on an anchor and on its controller's state 0, the 80
  being `static.rlb`'s one-state controllers of a 500 ms step, so 30 uses is fifteen seconds of life
  (counted here independently). **The starting state is index 0** (`0x10006d19`), but the record a
  machine starts with is the constructor's zeroed copy, whose use count is 0 — so it does not apply,
  and the first plan runs from 0 to the cheapest anchor that does. **The jitter is neither `rand()`
  nor a 32-bit xorshift**: a pair of 16-bit words inlined at `0x100057de`, `s0 ← (s0<<1) ⊕ s1` then
  `s1 ← (s1>>1) ⊕ s0`, seeded once at load from `ngiGetClocks` through the module's `_initterm`
  table — which matters, because all-zero is a fixed point and an unseeded generator would hand
  every jittering step the same −12.5%. **The request code starts at 0, not −1** (`0x10006ecf`):
  *measured*, 1510 states ask for no code and the other **180 are the 30 `fortif.rlb` buildings' six
  apiece**, codes 0, 1, 2, 6, 8 and 10 (counted here independently), so a finished building applies
  its code-0 state — stop the construction ray — from its first tick, which the old stand-in
  prevented ([24-motion](README.md)).

- **Q:** [M3] The vector that righting bits `0x30` stand the hull toward (`+0x348`, no writer
  found)

  **A:** closed 2026-09-18, and **no negative was needed**: the field no search for a writer had
  ever found is one the project already had under another name. Control `+0x348` **is the motion
  body's `+0x194`**, the averaged ground normal of the last landing — the body sits at control
  `+0x1b4`, and the lift writes the normal there through the body's own `this` (`0x10015e55`, inside
  `0x10015d60`, called with `lea ecx, [esi+0x1b4]` at `0x1001b440`). Body `+0x194` has exactly two
  writers, the body constructor and that lift, and two readers, the mode-2 brake and the righting at
  `0x1000c439`; the same arithmetic already underlies `+0x21c` = body `+0x68` and `+0x254` = body
  `+0xa0`. So the **390 states with bits `0x30`** — the six wheeled and tracked chassis, 91 Large
  Walking and 13 Tiny Spider states, two animals, 15 stones and 21 trees — stand their hull along
  the ground they last landed on. The engine already kept the right field and now knows what it is;
  righting itself still waits on a body with more than a yaw ([24-motion](README.md)).

- **Q:** What behaviour flag `0x800` changes besides clearing the walker.

  **A:** closed 2026-09-20:
  **it is the unit's leave to be ordered at all**, not a walker detail. Every access to `MBehaviour
  +0xa04` anywhere in the fifteen modules is in `Behavior.dll` — 51, all at that one displacement — and
  bit `0x800` sits at five of them in three routines: the unit takt (slot 56, `0x10005110`) sets it at
  `0x100051e9` and clears it at `0x100052b0`, and the two readers are **`MBehaviour::AddOrder`** (slot
  3, `0x10004a90`), which with the flag clear returns 0 and never reaches `MakeNewOrder`, and the
  **self-given task factory** (`0x10034579`), which then builds no attack and no reload task. Both
  escape on the Type word carrying `0x80000000`, a building. Control: the same sweep finds the readers
  of bits `0x1`, `0x2`, `0x4`, `0x10`, `0x20`, `0x40` and `0x1000`. *Measured*: **94 of the 531**
  controllers can ever carry it; three of the 24 `bases.rlb` chassis cannot — `r_h_01`, `r_h_03` (the
  shooting-range targets) and `r_b_06` (the **Small Tower**) — and the missions place **33** of them,
  all Type `0x01008000`, a warrior, so **a Small Tower can never take an order or a task of its own**.
  Its shooting is the fire control's, not this path, which fits what this file already holds about a
  tower's reach. The engine models no behaviour flags, so nothing was wrong
  ([24-motion](README.md)).

- **Q:** [M14] How a walker drops the points a unit has passed, who calls `MHallWay` slot 11, the
  hall-way vertex size gate and the two link flags

  **A:** closed 2026-09-20 as a **named slice** of the
  large walker line below, **and the engine was wrong**. `MWalker::ClearMoverReachedPoint`
  (`0x1003cfd0`, self-named) releases the hall-way place the walker held, takes *n* records off the
  **front** of the trajectory, adopts the last of them as the walker's own place, and hands back every
  vertex any of the *n* had booked. **`MHallWay` slot 11** (`0x1000b390`) has exactly two callers,
  `OnAddStatic` and `OnRemoveStatic`, each over every scene object of kind 3 — so a building's exits
  are relinked at load and whenever a tree or a stone moves. **The size gate** (`0x10042d08`, in
  `MWorldGraph::AddNeighbourToFront`): the unit's `+0x960` is its **size class** (T 1, S 2, M 3, L 4),
  measured against the vertex's flag word. *Re-measured by the coordinator* over the 29 shipped hall
  ways and their **1056** vertices: **165** carry `0x10000000` (any size), **7** carry `0x20000000`
  (the building's own — all seven on the three factories) and **884** carry neither (size class ≤ 2).
  **All 21 control pods are in the 884**, the same bound the capture order applies, enforced a second
  time by the path graph. **The link flags**: over **1096** links, **1078 carry neither, 18 carry
  `0x10000` and none carries `0x20000`**. A by-catch corrects the toolkit: its claim that a link's
  eight tail words are "`0xFFFFFFFF` throughout the shipped data" is **wrong** — *re-measured*, **62 of
  the 1096** links carry a tail word that is not, and `openparkan/mesh.py` is fixed. The engine's "every
  vertex passes" stand-in is gone and the search now gates by size; nothing about the shipped game
  moves, since the engine feeds only bridges' hall ways into the search and all 37 of their vertices
  carry `0x10000000` — which is itself the result that the stand-in was right *for what the engine
  models* ([24-motion](README.md)).

- **Q:** **A warbot the player drives himself blocks on the first ramp down past a factory's
  door.**

  **A:** raised and closed 2026-09-20 from play on C02 M03, *The Lost Key*. It is the
  **ground contact's lift**, not the collision, though the collision is what freezes it. The lift
  is the largest rise over the flag-1 contacts, whatever its height, and each contact searched
  with the **agent sphere's r** as its up-pass bound. An SWW-X Warrior a metre past the Large
  Factory's door, nose over the ramp: its two front wheels found the ramp 2.8 m below, its two
  rear wheels found the floor they had just left 2.9 m **above**, and the max hoisted the whole
  machine 2.9 m back up the ramp into the structure over it — where the collision's segment
  test ran the move against a face and put it back at its start. Every tick, for good, at speed
  17.9 m/s. The bound is **r2**, the body sphere's, now: what a contact's own up pass tests
  against is read to be a triple built from control `+0x2ec`, `+0x2fc` and `+0x30c`
  (`0x1001aba7`, `0x1001ae12`) and is **still not read**, so r2 is a stand-in like r was — but r2
  is the one bound the pass *is* read to use (**read** 2026-09-30: it is r2 itself, copied into
  the fourth word of that record at `0x1001acb8` and compared with alone — docs/24, "A contact's
  up pass reaches the node sphere's radius"), and it is the smaller on 122 of the 148 unit models
  the campaign places (113 since the node sphere was read anew, 2026-12-13). *Measured* over 18 AI captures on C02 M03, every small chassis against
  every enemy building: 15 taken before, 14 after, the Large Factory 5 s faster for a wheeled bot
  and 15 s for a walker, and one lost — below ([24-motion](evidence/ground.md#holding-the-body-on-the-ground)).

- **Q:** C02 M03's Small Bunker (`l_bunk1`) cannot be captured by anything on wheels, and C02 M04's
  plateau Light Tower (`mtow02`) by its small wheeled warrior (`24swele1`).

  **A:** closed 2026-09-30:
  the hull **rights itself along the ground**, which the engine had left out. The read was already
  in [24-motion](evidence/speed.md#the-hull-leans-and-rights-itself): a state
  with bits `0x30`, every state of the six wheeled and tracked chassis, turns the hull each step by
  triple 5's share of the angle to the averaged ground normal the lift last took, pitch and roll,
  and the contact points are placed through that turn. Held level, a wheeled bot going down a
  building's ramp dipped its front wheels under a floor overhanging the way down, the up pass took
  that floor within r₂, and the lift put the machine on it: `22swel1` held 45.8 m short on top of
  the bunker's ramp and `24swele1` circled the tower's entrance for good. Nose down, `22swel1` takes
  the bunker in 17 s and `24swele1` in 33 s, and `24swele1` takes the tower in 41 s (*measured*,
  each sent from 60 m out with the building's guns off; the control is the same run with the
  righting taken out, which gives back the stall). The sign is checked on the running gear: over
  the 12 bots standing tilted at three mission starts, the tilt as computed leaves the smallest
  spread in their wheels', tracks' and feet's height over the ground in 11, the negated tilt the
  largest, and the one exception is a tracked bot in motion whose tilt lags the ground. The lean
  (state `+0x08`, triple 6), which only the drawn body takes, is still left out. What stops a small
  walker at the bunker is another question and stays queued in
  [OPEN-QUESTIONS](../../OPEN-QUESTIONS.md).

- **Q:** C02 M03's Small Bunker (`l_bunk1`) stops a small walker short of its pod

  **A:** closed
  2026-10-01 by the sphere the pair pushes out, **read** and **measured**.
  - **A collision object keeps two spheres.** Interface `0x18` slot 9's argument is a space, not a
    choice of sphere (`AniMesh.dll:0x10014587`). A collision object of kind 4 or 3 keeps a second
    sphere record (`Control.dll:0x1001f2ee`–`0x1001f332`), which message 1 fills (`0x1001fec0`): for
    a unit its **node sphere**, interface `0x20` slot 3. The pass sweeps and orders pairs by the
    first, the agent sphere, but the push-out's mover is the second (`0x1001dc9d`–`0x1001dcb0`), its
    radius **held to 7.5 when the mover's Type carries `0x1000000`**, a robot
    (`0x1001df7a`–`0x1001dfb2`).
  - *Measured*: the node sphere is over 7.5 on 27 of the 143 placed robots, all held (28 since the node sphere was
    read anew, 2026-12-13); against the
    Large Factory's 22.1 × 15.4 m door the agent sphere is wider on 20 of the 37 placed
    large-chassis models and the pair's on none.
  - The engine pushed out the agent sphere. With the pair's, `21swlk1` takes the Small Bunker's pod in
    61 s and `22swlk1` in 14 s, where neither did; a large walker made in C03 M02's Large Factory is
    on the landscape 3.5 s after it is made, where it stood at the door all mission. The ground
    contact's hold of r₂ under 20 to 7.5 is the same Type bit (`0x1001a540`), a stand-in closed with
    it ([24-motion](evidence/collision.md)).
  - **Nothing excludes a pair** inside a building: no child relation, property or door is asked
    before the push-out's face-by-face door test. Only the sphere differed.

- **Q:** [M15] What lets a mover past a face flagged `0x20`: the collision's filters take a
  triangle mask of 4, the energy bridge's join cap carries `0x20`, and taken as read the hero
  walks 183.8 m of the 185.5 to the join and stops.

  **A:** closed 2026-10-10: **nothing drops
  the face and nothing has to — and the 183.8 m was the engine's, not the read's.** The
  pair's triangle mask is 4 (`Control.dll:0x1001dbad`, `0x1001dbce`), all three of its
  filters carry 0 in both node words (`0x1001db53`–`0x1001dbf3`) and the cap's batch word is
  `0x100` with no 8: batch, node and loader are each ruled out. Two reads carry a mover over
  the join, either enough. The cap ends at the deck's surface — z 7.54 to 8.14 on
  `fr_e_brige`, over it only as two kerbs 0.18 and 0.90 high at the edges — under the node
  sphere the pair pushes out, the hero's riding 0.59 over the deck. And a mover standing on a
  building has left the world's collision manager for that building's own (`0x1001f585` →
  `0x1001fea0`, `0x1001fe40`), so the pass pairs it with that building and no other
  (`0x1001c1ae`–`0x1001c256`, a pair with no contact record on either side dropped at
  `0x1001c1e9`): the far half, whose cap faces it, is never asked.
  - *Measured* on the engine with the cap a wall, all four ways: only the agent's sphere
    paired with every building stops, at exactly 183.8 m, which is the engine of 2026-09-20.
    The stand-in had been idle for the bridge since the node-sphere read of 2026-10-01.
  - **The engine was wrong in two places.** `collision_push` pairs a mover on a building with
    that building alone, and `passes` no longer passes the bridge's `0x20`; both bridges
    still cross. And what the pass was really holding up was glass: 234 `B_COMP_3G` faces in
    two-sided batches, every one a control pod's canopy, which the engine left at the mesh's
    rest pose, down. Read, and *seen* (Part 4, 21:45.1–21:46.4), a pod waits with its canopy
    5.5 to 8.7 m **up** and opening lowers it over the occupant; buildings are posed as their
    items hold them before their faces are taken. The coordinator's frames, a tenth of a second
    apart, have the two ends and not the way between: the pad bare at 21:46.05, red entering at
    the foot of the view from 21:46.15 and a ring standing low about the hero from 21:46.35 on,
    with nothing seen crossing the view from above. Whether the canopy keeps out a unit too
    tall for it is the row's new stand-in, queued
    ([24-motion](evidence/ground.md#the-cap-where-two-halves-meet)).

- **Q:** What a building's second sphere is: it comes from its device manager's slot 12
  (`Control.dll:0x1002c500`), and what that slot answers is not read.

  **A:** closed 2026-10-10:
  **its construction sphere, which is also its shield's bubble.** The routine is one with two
  answers, and the two docs that cited it for different things were each right about half
  ([24-motion](README.md) for the sphere, [26-damage](../26-damage/) for the
  bubble's being up — a tension the coordinator's stale check found). In `al`: whether the
  bubble is up, both shield devices on and whole (`0x1002c546`–`0x1002c581`). Through its
  pointer: the bubble's sphere. It asks the control's owner for `IBuilding`, interface `0x17`
  (`0x1002c51a`, re-read); a building's slot 15 answers (`Terrain.dll:0x1005c540`, named
  `CBuilding::GetConstructionSphere` by its own panic), and anything else gets interface
  `0x18` slot 9, the agent's sphere. The sphere is written whether or not there is a shield.
  - **The construction sphere** (`0x1005bd70`): the middle of the box round the `.bas` outer
    ring, whose upper corner starts at `FLT_MIN`, so the box ends at 0 where the ring lies
    below it — z on 17 of 30 plans and no other axis; the radius the farthest point taken at
    z 0, plus 5, plus 15 where the name holds `mine`. *Measured* over the 30 plans: wider than
    the mesh's header sphere on 23, by 10.8 to 31.8, and centred on the ground plan — the
    Small Tower 46.71 against its agent's 37.75, the Large Factory 118.82.
  - **Its callers**: the collision object's second sphere (`0x1001ffb3`), a blast's shield
    step (`0x1000ff6a`), the sector pick (`0x1002c5cf`) and action 5's frame. A round's bubble
    contact is swept against a building's second sphere and a unit's first (`0x1001d6c4`);
    the mesh test follows whatever the sweep found, so the sphere gates no face.
  - **The engine was wrong**: every bubble was its own bound of node spheres. A building's
    is its construction sphere now, for the round's contact, the blast's shield step, the
    sector pick and the flash. One install test moved with it: the shot that opens Mission
    02's factory door is fired from 30 m, since from 40 it starts outside the 118.8 m bubble
    and meets the shield. This also answers Mission 04's *the sphere behind `IBuilding` slot
    15* ([26-damage](../26-damage/evidence/shields.md#a-round-meets-a-bubble),
    [24-motion](evidence/collision.md)).

- **Q:** [M14] The walker's local path and its obstacle contours: how it goes round a hole and whether it widens it, how a walker in one walks out and what it does with a goal in one, sub-areals, a mesh of several parts, `MWalker::ClearMoverReachedPoint`, a unit's place on a building and the start vertex, who calls `MHallWay` slot 11, and how a walker goes off a non-walkable areal and when its search fails.

  **A:** closed 2026-10-31 in those pieces, what was left requeued, **and it corrects the line**: `ClearMoverReachedPoint` (`Behavior.dll:0x1003cfd0`) is the branch the shipped game does not take, `Behavior.ini`'s `UseWizard` being 1 (`0x1000349d`), so `0x1003c5c0` runs, the same five steps and then a plan again: a point dropped more than 10 across the ground from the machine has `0x1003f3a0` call `SetTarget` on the held goal. The local path (`0x10038e00`) rounds the nearest contour the line hits by the shorter way, standing off a corner by the sum of the two edges' unit normals, √2 at a right angle, and reads nothing of the unit, so it does not widen. A goal in a hole is refused (`0x10043220`, `0x1002092e`). A walker in one walks, once idle, to the nearest corner + 5 × the outward normals at 7 m/s (`0x1003e81d`). Off a non-walkable areal it goes straight at 12 m/s, an animal at 20 (`0x1003e7c1`). A failed search answers 0 with the queues empty, and the next takt stops the Wizard (`0x1003d31e`). The place is the last passed point's `+0x30`/`+0x34` or the teleport's, the search starting from `+0x88`/`+0x8c`. *Who calls slot 11* was already answered, `OnAddStatic` and `OnRemoveStatic`; and the several parts do not arise, all 401 placed scenery objects having exactly one. The engine was wrong in several places: it plans again off its track, refuses goals in holes, walks out, and stands √2 off a corner where it took the unit's radius ([24-motion](evidence/driving.md#dropping-the-points-a-unit-has-passed), [24-motion](evidence/driving.md#walking-out)).

- **Q:** [M19] Where the frame is drawn among move, pass, contact and push, the recording showing C02 M03's walker upright where the push presses it 0.28 m a tick.

  **A:** closed 2026-10-31, read, **and it corrects the order in [24-motion](README.md) and [26-damage](../26-damage/): the push comes before the contact, not after it.** The pass's last act is message `0x1b`, sent at once through the queue's slot 8 (`Control.dll:0x1001c2e7`–`0x1001c318`, `World3D.dll:0x10006460`), and the list delivered after message `0x1c` holds slot 7's posts, which the pass does not use. So the takt runs the move, the pass with its push, and the contact (`0x10006ce1`), each handing the mesh its matrix, and `stdRenderGame` follows `stdCalculateGame` on the same pass (`iron3d.dll:0x1005ea69`, `0x1005ed4e`). What is drawn is the contact's answer to the push, and a down push on a building is lifted back in the frame it lands in, as the frames already cited have it. The engine's picture was right and its reason wrong; no behaviour changed, and the row is gone ([24-motion](evidence/collision.md)).

- **Q:** Whether every scenery object reaches the areal map's slot 3

  **A:** , out of the walker's line —
  closed 2026-12-05, read and measured, and the engine was right: **every one does.** The gate at
  `ArealMap.dll:0x1001f697` calls `0x10014580`, the module's own export `GetSystemArealMap`, which
  takes the game queue's first class-1 object, the landscape (`World3D.dll`'s GetQueue slot 12,
  `0x100079d0`), and asks it for interface `0x302`; the landscape answers with `+0x7bec`
  (`Terrain.dll:0x1001a2a2`), which only its constructor fills (`0x10017394`, panicking otherwise),
  and slot 3 does not use the answer. An add runs `OnAddStatic` once, a remove `OnRemoveStatic`, and a
  move re-files nothing; `iron3d.dll`'s mission load makes the landscape first (`0x100a2322`) and then
  every kind-2 and kind-3 record as class 10 with the landscape for its parent (`0x100a4334`,
  `0x100a43e4`). *Measured*: the 29 missions place 401 trees and stones, 303 of kind 2 and 98 of kind
  3 from 71 models, every one a `STAT` record and so kind 10 (`AniMesh.dll:0x100031c5`); the engine
  cuts all 401, one hole a static on each of the 28 playable missions, now pinned. Scenery is made
  only where the game's `+0xe7`, the session's server, is set; a network client's is not followed.
  *Coordinator re-read*: the export, the call and the `test eax, eax` after it
  ([24-motion](evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).

- **Q:** Whether the walk-face query reads a door's faces

  **A:** closed 2026-12-05, read and measured, a
  negative with its control, and the engine was right about doors: **a door's leaf is ground to it as
  any floor is.** `CBuilding` hands interface `0x25` to its agent (`Terrain.dll:0x10057cf6`), whose
  slot 2 (`AniMesh.dll:0x1000ccb0`) poses the mesh first (`0x10008b30` at `0x1000ccc3`), so a leaf
  stands where its channel put it, and then visits every node, batch and triangle the query's words
  let through (`0x10007f2e`, `0x10007fdd`, `0x1000802d`). Nothing on that path asks about a door,
  where the same listing finds the push-out's door test (interface `0x17` at `0x1000dd1f`,
  `IsDoorOpen` at `0x1000dd3f`). *Measured*: no node of the 435 meshes carries flag 2, the one node
  flag the query leaves out; 54 of the 56 door leaves have upward faces, 184, 156 of them flagged 2
  and none in a batch left out; the Large Factory's `i05` tops out at 15.36. So the game's walker
  rides a sinking leaf down as the engine's does. Read beside it, and wrong in the engine: the ground
  contact's own words (0, 2, 0, 0, `0x208`, 0, 8, `Control.dll:0x1001a66c`–`0x1001a687`) leave out
  batches flagged 8 or `0x200`, and 24 upward level-0 faces sit in them, the portal quads on `i09` of
  the four institutes, which the engine's contact took for ground and now does not
  ([24-motion](evidence/buildings.md#a-doors-leaf-is-ground-to-the-walk-face-query)).

- **Q:** [M14] Which buildings' hall ways the world search holds

  **A:** narrowed 2026-12-05, read, the
  stand-in kept, and **the read meets a recording it does not explain**, queued under *Mission 04*.
  Every building in the queue's class-3 list that answers `0x303` and has an id, no flag or kind
  choosing. `MHallWay` slot 11 links each exit out to the walkable areal or sub-areal under it at
  cost 1 (`0x1000b4db`–`0x1000b56f`) and each flag-4 vertex to another building's within 50 at 0.1,
  from `OnAddStatic` and `OnRemoveStatic` alone, for every building at once. The ground is linked
  **in** to an exit only by the areal link pass (`ArealMap.dll:0x10023240`, *LINK: Areal-Out* and
  *LINK: SA-Out* its only `LINK:` lines), which has three calls and no stored pointer — the map's
  load inside the landscape's constructor, before any building stands (`0x1001e657`), and
  `OnAddStatic` and `OnRemoveStatic` for the areals a static breaks and their walkable neighbours
  (`0x10022c70`, `0x1002312a`) — and the search runs forward from the unit
  (`Behavior.dll:0x10036865`–`0x1003695a`). *Measured*: 266 of the 1047 exits over walkable areals
  stand on an areal a placed tree or stone relinks; on Tut_4 that leaves exit 67, which the
  recording's helicopter takes, unlinked. *Coordinator re-read*: the three calls, and the address
  nowhere as data. **What it missed, corrected 2026-12-13**: a static is not only a tree or a stone.
  Every building hands its own id to `OnAddStatic` from `Behavior.dll`, through a slot and not a
  symbol, so its exits are linked in as it attaches (*Mission 04*) ([24-motion](evidence/routes.md#who-relinks-a-hall-way)).

- **Q:** **Three AI units that stand with a speed commanded and go nowhere**: C02 M01's flying animal 4
  and C02 M02's walking animals 19 and 20, counted 2026-12-13.

  **A:** closed 2026-12-15, measured, **all
  three the engine's fault**. By the same measure, 14 missions of 150 s with the hero idle, today's
  engine finds **none**, flyers and animals included. The control: the engine's account of an animal's
  walk from before 2026-12-15 put back (points at the walk's own height, no replan) finds the same
  three, the bird at (540.8, 227.8) 31 s with 170 m/s written, the tushkans 22 and 24 s. A new install
  test lets no unit stand on C02 M01 or C02 M02, and C02 M04's no longer allows its walker 10. Over
  600 s the measure finds only C02 M03's tushkans, which the walking animals' line keeps
  ([24-motion](evidence/driving.md#what-a-wall-does-to-a-walk)).

- **Q:** **A warbot that stopped on C02 M03's west bridge**, SWW-10 (id 53), seen 2026-12-05.

  **A:** closed
  2026-12-15, a negative with its control. C02 M03 run headless 30 minutes at each of the three levels,
  the hero idle and every unit sampled once a second: walkers crossed the west bridge's two halves
  (targets 24 and 25, at (231, 1009) and (241, 935)) in 22 runs, by 3, 3 and 5 units, SWW-10 both ways
  on easy, and none staying within 2 m of a place for more than 1 s; measured again on the Wizard's
  whole-millisecond clock, 23 runs of 5 to 30 s. The control is the east bridge, 25 runs, where the
  same measure does find a stand, SWW-13 on hard waiting 26 s on its escape with no velocity written
  before it goes on, and the map-wide search for 60 s stands with a walk in hand, which finds the
  tushkans and nothing on a bridge
  ([24-motion](evidence/driving.md#a-legs-points-and-their-times)).

- **Q:** [M14/M8] How the Wizard samples its heading curve past a segment's end, where the engine stops
  at it

  **A:** closed 2026-12-15, read, **the engine wrong and fixed**; the rest of the walker's line is
  narrowed in the queue. Neither the velocity sample (t + dt/2) nor the heading sample (t + dt) is held
  to the segment (`Wizard.dll:0x100031c3`–`0x1000326c`, `0x100033dc`–`0x100034a2`), nor the blend's u to
  1; the takt keeps a segment only while its end is at least a frame on (`0x10001da6`–`0x10001ded`,
  dt in whole ms) and a segment starts at now (`0x10002d4a`), so a sample runs past the end only on
  the first takt of a segment shorter than the frame. **The clock is in whole milliseconds**
  (`0x10001000`'s `fistp`, the integer compares at `0x10001deb` and `0x10002dba`, a segment's time the
  difference of two integers at `0x10002f3e`–`0x10002f5e`, re-read by the coordinator), so no segment
  is shorter than 1 ms; the engine's own sum of 60 Hz frames, short of a stop due at 1000 ms by
  10⁻¹² ms, made a segment of 10⁻¹² s on the merged tree and swung Mission 03's two idle `r_l_02`
  round, and its clock is rounded since. Over the 14 missions × 150 s at 30 Hz, 8,984 of 635,304
  heading samples fall past their segment's end, all but 14 by less than the third of a millisecond a
  frame loses in its rounding, and 8 velocity samples. The stand-in's reason, that the engine turns
  once a state step, was no difference: the game does too. Read beside it: the
  obstacle run (`Behavior.dll:0x10022540`) is a length along the contour's edges, and the sub-areal
  tracer names itself `GenerateSubAreal()`
  ([24-motion](evidence/driving.md#the-heading-curve), [24-motion](evidence/routes.md#the-local-path)).

- **Q:** [M14] Whether the game's walking animals walk to the points the walker raises 45 to 95 m for
  them.

  **A:** narrowed 2026-12-15, read and measured, the stand-in kept and its reason restated; what is
  left is queued. All 29 placed animals carry the Type `0x10040f52` compares for equality, so all 11
  walking ones (5 tushkans, 4 `s_arah` and 2 `l_arah`) are given the raised points, the height call at
  `0x1003a726` being gated by `+0x14` alone. But the climb never reaches the planner: the hand-over's
  `0x3030` zeroes a walker's up axis, and the height reaches it only through the leg's direction and
  time. **It is not the height that holds C02 M03's tushkans**: at the stand-in's 15 they stand too,
  three over 600 s of the 14 missions against the read's two, and over 25 minutes at 252, 953 and
  391 s, its target 10 from 425 s where raised it is in its stand anchor by 8.7 s. A one-point leg out
  of a stop asks up to twice the walk's speed, a replan starts from the last point's velocity
  (`Wizard.dll:0x10002d18`; the clear at `0x10001e70` leaves it), and a tushkan in its stand anchor
  with more than its walk anchors' 6 m/s written stays there. *The Convoy*'s two small lobsters
  engage the hero alike under either account
  ([24-motion](evidence/driving.md#a-flyers-walk-points)).

- **Q:** [M15] Whether a control pod's glass canopy keeps out a unit too tall to pass under it.

  **A:** narrowed 2026-12-15, measured and read, the stand-in kept; queued again with its lead. The 234
  faces are upright walls facing out of their ring, normals level to 1e-4, open above and below. The
  push-out builds each plane from the stream-7 normal and reads no batch word before `0x1000e900`;
  only the hider test asks the two-sided bit (`0x1000d865`), and the only nodes it skips are hidden
  (`0x1000dfe9`), so nothing read lets a tall mover through from outside. On 15 pods, not 16, the
  waiting canopy's lower edge is 5.48 to 5.80 m over the pad: **the Small Mine's waits down**,
  `fr_l_mine`'s first computer playing its canopy over frames 0 to 1 where the canopy stands on the
  floor at 0, a 5.8 m ring round the pad. Part 4's red on the Light Tower's pad rises from the foot of
  the view at 21:46.3–21:47.4 and stays below the eye, which a canopy coming down from 5.6 m would
  not ([24-motion](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

- **Q:** Whether the game's hull turns past the heading the Wizard asks for

  **A:** closed 2026-12-18, read,
  **the engine wrong and fixed: the piece missing from the read was the Wizard's dt.** It is not the
  frame. The Wizard's takt asks its control for property 101 (`Wizard.dll:0x10001d8c`–`0x10001da0`),
  which answers with the control's own `+0xf0` (`Control.dll:0x1000e1d4`), the length of the state step
  the machine last began: the step stores it (`0x100053d1`, `0x100058ae`) just before it turns the hull
  (`0x100058c0`), and the constructor sets it to 1 (`0x10006d02`). The step turns the hull by spin × live
  rate × its own dt (`0x10014b56`), its clamp passed over while a written velocity stands (`0x10014c0f`),
  so a step as long as the last turns the hull by the angle and no further. It overshoots, by the angle
  × (this step ÷ the last − 1), only when a step outlasts the one before or two run between takts; that
  is *derived*, no recording being close enough to show it. `+0x1d4`, which the planner tests, is the
  spin written, a fraction, never a rate. The engine now hands the Wizard the machine's last step, where
  with the frame as dt the read's formula swung a flyer ±1 about its heading. Its planner, device
  selectors and effect times still read the step's turn over its length, a rate, a stand-in read since:
  the fraction strands C02 M03's capturer in the neutral mine's hall way 55 m short of its pod, which is
  not followed. *Coordinator re-read*: property 101's push and its scale of 0.001, the answer's `add eax,
  0xf0`, and the step's two stores, `fst`s that the index's field query does not list as writes
  ([24-motion](evidence/driving.md#how-the-ai-drives-a-machine)).

- **Q:** [M14] Whether the engine can give the walking animals the read's 45 to 95 m

  **A:** closed
  2026-12-18, **the engine wrong and fixed**. With the Wizard timed by the state step since the
  twenty-fifth round, neither blocker the twenty-first round met comes back with all 11 placed walking
  animals raised as read (`Behavior.dll:0x10040f20`, the Type's equality at `0x10040f52`): in a copy of
  *Brute Force*'s flow, whose three monsters include the large lobster `l_arah`, the mission is won on
  easy, medium and hard, `41_mons` the last left each time, on hard the lobster gone by 108 s,
  `41_trans` by 278 s and the warbot ending `41_mons` from 80 m; all seven of the program's save tests
  pass, the three quick loads on C03 M02 among them, as do the install's C03 M02 save tests and the
  sweeps of campaigns 2 to 5. What made both go wrong on 2026-12-15 is not followed. The stand-in is
  gone, the height test the read's equality on the Type, and
  `campaign::c02_m03s_tushkans_and_c03_m02s_lobsters_walk_to_points_45_to_95_m_up` holds every point
  45.3 to 94.5 m up ([24-motion](evidence/driving.md#a-flyers-walk-points)).

- **Q:** [M8] Which legs of a walk the local path runs on

  **A:** closed 2026-12-20, read, **the engine
  wrong**: every leg inside an areal and no hop across an edge. The global path never queues its
  waypoint. From a whole areal a step tests the way to it against the areal's other edges
  (`Behavior.dll:0x10036f9e`–`0x10037082`), queues the areal's corners 1 m in where it leaves the areal
  and meets a building's contour, and then two points for the waypoint, one moved back into the areal
  and one on into the next, each carrying its own areal (`0x10037088`–`0x10037436`), all 34,662 areals
  turning counter-clockwise; from a sub-areal it first walks round the sub-areal (`0x10041a00`) and
  queues its points either side (`0x10037dea`–`0x100381ef`). So the gate at `0x10038edc` runs the
  generator on every leg inside an areal, and a crossing at a line's own ends never arises. A searched
  flyer is a walker to the local path (`+0x28` clear, `0x1003bfcc`); overlapping footprints are one
  hole, 90 pairs on 106 areals; and a whole areal links to a broken one only across an edge holding one
  sub-areal (`ArealMap.dll:0x10023316`), 0 of 2400 shipped edges failing it. Bookings are the game's
  too: a walker books the two places next and the hall-way run after them where no other holds them
  (`0x100410c0`), gives each back as it passes and all whenever its walk is set afresh
  (`0x100411e0`, `0x1003c654`, `0x10041520`), and every walker but an escaping one waits for a clan
  mate's (`0x10040f90`, the `jne` at `0x10041089`), docs/24 having read the rule the other way; C02
  M01's two wingmen take the bridge in turn
  ([24-motion](evidence/routes.md#the-local-path)). The step's change moved three plays
  by chance, not by a departure from the read, and their tests were set again: a probe's own search
  drew on the walk's random (`Behavior.dll:0x10042c10`), and now searches a copy; C03 M03's tank, on
  a stream that left it on areal 953, which no link leaves, now waits on the caravan's road; and C04
  M01's last monster on hard now falls to the warbot from 50 m, which its comment calls a lottery of
  which parts the hits land on (*corrected* 2026-12-20, after the round: what ran out was the
  warbot's battery, which nothing on a bot fills but a dock and its engines draw on first, not the
  luck of the parts. Driven back to a set distance each round and firing 8 s at a time, it was spent
  at round 29 on walk seed 777 with the monster's body at 16,569; driving only to come within
  100 m and firing only while the monster is within 100 m and in the sight, it wins all three
  levels on seven walk seeds. Every winnable search now puts the walk's random back as it found it,
  the harness's own included).

- **Q:** [M15] Whether a control pod's glass canopy keeps out a medium or large unit driven into it

  **A:** closed 2026-12-20, read and measured, **the engine wrong, a stand-in**: it does not, and it is a
  wall all the same. The push's downward share is taken whole by a mover on a building's floor and
  lifted back by its ground (`Control.dll:0x1000c990`, `0x1000ca0d`–`0x1000cb62`), so only the outward
  share moves it, (r − D) h ÷ D; a sphere that clears the pod room's ceiling reaches at most 0.52 m
  over the ring's edge and meets a few centimetres a frame, 0.003 to 0.33 m at 60 frames a second for
  the 27 medium models over a 5.48 m ring, far under a driving step, and all 31 large stand 6.32 m and
  more, over every pod room's ceiling but the hangar's. C02 M04's `24mtrk1`, driven at the plateau
  tower's pod at 18.1 m/s, meets a push of 0.026 out and 0.141 down and slides under to the pod
  (`c02_m04s_medium_tracked_warbot_driven_at_a_light_towers_pod_slides_under_its_waiting_canopy`).
  The engine let every mover through those faces; it now holds them as read, the step's first stop
  asking the struck face's side (`0x1001dd42`–`0x1001dd78`). 19 of 21 pods rest with the canopy down
  and wait with it up, not 15: the Small Mine's channel is flagged 2, the three factories' canopy is
  the pod's second entry, and the main teleport's waits under its pad. The red in Part 4 is the
  hero's own cockpit shell, lit; what lights it is queued
  ([24-motion](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

- **Q:** [M8] What a walker routed through a building waits for at a door whose node is gone

  **A:** closed 2026-12-20, read, **the engine wrong**: nothing. `MHallWay` slot 15 hands a door's link to
  the door's test (`ArealMap.dll:0x10009b40`) through the building's `IItemManager`, which reads the
  item, not the building's count or the leaf; the first thing it weighs is the node's life fraction,
  property `0x52` (`Control.dll:0x1002e68c`, `0x1002bc3c`), and where that reads 0 it takes the item as
  still and open (`0x10009bab`–`0x10009bc2`), so all 44 door links pass at once and slot 16 never asks
  the door to open, which stays as it stood. All 56 doors stand on nodes of 3,500 to 100,000 hit
  points of their own, flagged `0xd1`, and 48 go at their hull's damaged block, half its life; 0 of the
  install's 1066 components are an elevator, against the 56 class-12 doors, *the control*. The engine
  stepped a door whatever its node's life; a door's item now asks its node and a gate passes it
  (`a_warbot_taking_mission_02s_factory_goes_straight_through_the_west_door_whose_node_is_gone`, 2.4 s
  against 4.5 at a whole door)
  ([24-motion](evidence/driving.md#a-leg-inside-a-building-and-its-doors)).
  *Coordinator re-read*: the zero test and the progress of 1 at `0x10009bab`–`0x10009bc2`.

- **Q:** **What stands a target dummy on the ground**

  **A:** closed 2026-12-23, read, measured and seen, **the
  engine wrong and fixed**: the ground contact, as any robot's. The two controllers, `r_h_01` and
  `r_h_03`, hold one state with bit `0x4` and one contact that bears the body, 2.80 m under the small one's
  origin and 13.87 under the big one's, so *Line of Fire*'s small ones drop 3.20 m from where the file has
  them and its big ones are lifted 5.37, their poles ending 0.37 and 1.26 m in the ground. The engine built
  a body only for a unit with a turret, and these are the two of the 374 without one. Drawn from the hero's
  place at 147.7 s and at 126 s, all of them stand as the recording's do; *the control*, the same views from
  the engine before, has the small ones hanging over the ridge and the big ones sunk in it to the board
  (`mission_01s_dummies_stand_with_their_poles_in_the_ground`). A dummy is still not pushed by what walks
  into it, which is read and has its row in [the README](../../engine/STAND-INS.md#read-since-the-stand-in-was-written)
  ([24-motion](evidence/ground.md#holding-the-body-on-the-ground)).

- **Q:** What frees a flyer beside a pod room's wall.

  **A:** closed 2026-12-24, raised the same day from the
  monster's line: **nothing of its own does, and the game's can stand there too** (*read*). A place is
  taken from a point whose time is up, reached or not; a search from a vertex to itself answers that vertex
  (`Behavior.dll:0x10020934`), and its leg tests neither link nor door (`0x1003fedc`), so the way is one
  straight line into the wall. *"RESET PATH !!!"* wants two points off with no plan between, and each plan
  clears the count and yields one. The walk out wants a place on no building (`0x1003de51`), and a capture has no
  limit of time (`0x1003036b`). The control is the reset where it is reached: with the last walk's points left in
  its hands the helicopter at the same place is put on vertex 8 in 0.6 s. No recording has been seen to show
  one. The engine keeps it there, as read. One step of the reset it had wrong: with no vertex to go to, the unit
  takes back the place it held before the points it dropped (`0x1003c9a3`–`0x1003c9ec`)
  ([24-motion](evidence/driving.md#a-flyer-shut-out-of-a-pod-room)).

- **Q:** What else in the game goes by the uptime kept in a single.

  **A:** closed 2026-12-28, raised 2026-12-27 from the briefing's
  flame: **every machine, with its guns, its devices and its rounds, and it is not a hop but a wrong speed.** The control system puts the
  queue's milliseconds in a single (`Control.dll:0x1000787a`), and a state's step ends at a sum in singles (`0x100058b4`), rounded by
  the same amount each time, while the turn, the pull and the move take the step's length as it is (`+0xf0`, `0x100058ae`). So a step of 10 ms is one of 8 on a
  computer on for a day, and a laser flies 1.25 times as fast; the two rounds of 250 m/s do too, the hero runs 1.06, and the 14 chassis of 250 ms stay within
  1%. *Heard*: the running hero's cycle, 405.4 ms by his strides, is 384.9 ± 0.4 ms in "Part 7", 383.3 in "Part 8", 400.1 in "Part 6" and 408.1 in "Part 4",
  where clocks of 8, 8, 2 and 4 ms make it 384, 384, 400 and 408. *Seen*: the ground under the same L-2f hops by 1.45 on 13 frames of 162 in Part 7 and by
  1.24 on 62 of 400 in Part 3. **The controls**: the effects had put Part 6 at 2 ms and Part 7 at 8 by another road; and the sweep, 1395 `fild` in 14 modules,
  returns both known sites. The behaviours, the Wizard's curve, the clans, the sky, the water, the snow and the briefing's camera take the difference in whole
  numbers and lose nothing. Past 3.1 days a 10 ms step ends where it began and nothing ends the tick's loop (`0x1000c717`): the game would hang at the first
  laser shot, which is *derived* and in no recording. The engine had only the effects on that clock; `--uptime` has the machines, guns and rounds on it now, and
  the default, a computer just switched on, plays as before. *Left out of the queue*, as no recording's computer is known to have been on so long: what a guided missile
  does on a tick that has not moved, which asks it for a turn that is no number (`0x1000cd83`).
  *Coordinator re-read*: the sum, the length beside it, the tick's dt and both loops; worked the steps out again from the rule; and found the hero's cycle by
  the beat of the sound alone, with none of the game's own samples: 383.5 ms in Parts 7 and 8, 400.0 in Part 6
  ([24-motion](evidence/states.md#the-state-clock-is-a-single)).

- **Q:** Which speeds and times the docs read off a recording carry its computer's clock.

  **A:** closed 2026-12-28, raised the same day: **49 of them go by it, two
  are skewed by it, and it misled no constant.** The hero's figure on his own panel is drawn in the pose he stands in, so its legs go round once a run cycle, and
  they tell the clock of a recording whose steps cannot be heard. With his feet and with a held gun's shots all nineteen are known: 1 ms or less in Parts 9 and
  10; 2 in Parts 5 and 6, the four training missions and *The Arrival*; 4 in Parts 1 to 4.5; 8 in Parts 7 and 8 and *Outflanking Maneuver*; 8 or 16 in Part 6.5;
  8 or more in *Unstable Equilibrium*. **The controls** are Parts 6 and 7, known before from sparks and a plume, which come out at 400.0 and 384.0 ms, and Part 9's L-7f over its 454 m.
  Of the 49, 31 are within 1% (two perhaps within 2.3), 9 are the hero on foot, 1.4% fast or 0.6 slow, 6 are guns, which are late by their frames and not by the clock, and one is his cycle, the control. **Two are 5.6%
  fast**: his 14.8 m/s round the Light Tower is the 14.0 he can do, and his 10.4 across the Transformer's line is 9.8, which puts its bar at 158 m and not 157. Neither changes what was concluded.
  The engine's 98 comments that name a recording and a time, and its stand-ins, hold no constant fitted to one that is skewed.
  **A held gun loses what its frames leave over** (*read* and *heard*): a step with no length ends where it began and the next begins at the tick (`Control.dll:0x1002d2ad`–`0x1002d2d3`), so the hero's
  cannon, 250 ms by its figures, fires every 266.88 ± 0.03 (Part 10, 660 shots), and every 280 on a clock of 8. The engine fired so already, but for `--uptime`, which set the
  rounded ends against a time that was not; the default is unchanged.
  *Left out of the queue*: 8 ms from 16 in Part 6.5, and from more in *Unstable Equilibrium*, on which no measurement turns.
  *Coordinator checked*: the driver's instructions; and the cannon's shots by its own sound with no period assumed, 266.7 to 267.0 ms in Parts 10 and 6 and 278.9 to 280.5 in 7 and 8
  ([24-motion](evidence/states.md#a-held-gun-loses-what-its-frames-leave-over)).

### AI, scripts, packages and economy

- **Q:** What else holds the monster of C04 M02 back on its raids.

  **A:** closed 2026-12-27, both halves, raised 2026-12-23 and narrowed
  twice, and **the engine was wrong on two counts**. *The lean steers a machine the AI drives*: the Wizard writes the velocity in the frame the
  object is posed by, lean and all (`Wizard.dll:0x10001dc0`, `0x10003750`; the matrix `Control.dll:0x10015cab`–`0x10015d42` makes and
  `0x10005a85` hands on), and the step turns it back by the hull without it (`0x10014726`). So part of a climb or a dive comes out as speed
  ahead, which takes the monster over its fast anchor's 30 m/s and keeps it in the slow ones for 15.4 s of the first raid's way, not 10.1. *And a flyer's
  points stand over a scaled stone at its model's own size*: the height query scales a node's sphere and not its triangles
  (`AniMesh.dll:0x10015b60`, `0x10015ca0`), so `s_stone_12`, placed at 0.7, holds them up some 50 m past the edge one sees, where the engine's flyer dived.
  The bunker falls at 154.8 s at the median of 16 frame rates, 145.4 to 166.7, and the recording's at 155.8 ("Part 9", its flag on the map at 230.30 s of the video and gone
  in the next frame); the second raid's first leg takes 25.8 s at the median of 200 draws and the recording's 24.0. Neither will do alone: of 200 draws none
  comes within 1 s rms of the recording's marks without them, 1 with the points, none with the lean, 51 with both. **The controls**: the push-out's and the
  segment's visitors of the same mesh do scale (`0x1000e20b`, `0x10010e69`); Mission 03's transport keeps its round, 90.9 s against 90.7; the open 454 m keep their 16.3; and Part 3's L-2f is *seen* to
  bank, to 23° and back at 45° a second, the engine's to 22 and 47.5. The first raid's soundtrack was tried and tells nothing: 0.07 to 0.17 of a match, where a door
  has 0.97. *Left as it is*: 40 of 156 draws of the monster's open leg creep on past its first metres, where 8 did, and one flight does not tell how common that is; and the stone shoves the engine's
  flyer 3.9 m aside at the median, the recording's 11 to 12.
  *Coordinator re-read*: the two visitors and the push-out's, the posed matrix with its lean, the step's without, and the Wizard's two sites
  ([24-motion](evidence/speed.md#the-lean-steers-a-driven-machine)).

### Mission 02, *The Constructor*

- **Q:** The Large Factory's front door: its hall way does not lead to the pod, so the engine's way in is the west side door, which the recording's hero takes.

  **A:** closed 2026-09-21, and **stale in part**: the west door is the game's own way in for a walker, not a workaround. What joins a hall way's groups was already read — each exit is linked at cost 1 to the walkable areal under it (`ArealMap.dll:0x1002363f`), and all nine of the Large Factory's exits stand over walkable areals on Tut_2. Counting all 85 links, gated ones included, the hall way is still three groups and three lone vertices (18, 19, 20), and the front group never reaches the pod. The four gated links — 69–60, 60–46, 68–64, 64–41 — are all flyer-only and all inside the interior group, so a walker reaches the pod from exit 67 alone, through `i21`. **The engine was wrong** in a way the old premise hid: its route search ignored the gates, so a walker from the east could be routed in over 69's flyer-only links; walkers now drop flyer-only links and everyone drops shut ones ([24-motion](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** [M14] When `AniMesh.dll` works an agent's sphere and its node sphere out again (`0x10009510`), at which pose, and who sends a part's removal in play

  **A:** closed 2026-09-22, a **negative with its control**: **no unit in play loses a part from its list**. The removal `0x10003c40` has one caller, the agent's `IGameObject` slot 13 (`0x10001370`) on message 6 with sub-code 20. A stack-aware read of all 376 calls through `+0x34` in the 18 shipped binaries finds five that pass 6/20, all `iron3d.dll`'s designer taking a part off its own project model (`0x10053bab`, `0x10053c2e`, `0x10053c94`, `0x100540ff`, `0x100543ba`); the same sweep finds the 7 part loads (6/`0x80000020`) — the designer's five, `Behavior.dll:0x1001ce5b` and `ArealMap.dll:0x10014cab` — and 21 sends of 6/7. Each forwarder was followed and passes other codes. A destroyed part is knocked off and hidden, and the agent keeps it. **The engine was right**, its spheres worked out once at rest; the M14 row is gone ([24-motion](evidence/ground.md#finding-the-ground)).

- **Q:** The Wizard's heading curve (`Wizard.dll:0x10003d80`), which sets the heading a new bot ends its escape with, and the height a flyer's walk points are given.

  **A:** closed 2026-09-22. **The heights**: the trajectory builder (`Behavior.dll:0x1003a480`) cuts a flyer's leg into ⌊d⌋/20 points across the ground (`0x1003a5ea`; a walker's divisor is 7777, so never), and `0x10040f20` stands each 15 over the ground routine's answer (the float at `0x10059974`) — an animal's 30 and up to 50 more. The ground routine (`0x100146b0`) looks down for buildings, trees and stones first and answers their top face **plus 100** (`0x100148a5`), then the landscape. The walk to a point (`0x10001960`, 28 call sites, migrate's and the escape's among them) and the global path's waypoints ask for it (place word `+0x14` = 0). **The curve** is a second Hermite cubic from the machine to the point, leaving along the hull's forward axis and arriving along the point's heading, which the walker writes as the point's velocity (`0x1003a7f9`); the Wizard faces its tangent at t + dt, or a straight blend with flag bit 0 (`0x1000335d`). **The engine was wrong**: `FLY_NEAR_LAND` and the M8 height row are gone, the Wizard samples the read curve, and Mission 02's escape now climbs 115 m over the Large Factory's roof instead of being pushed onto it; a new install test fails on the old stand-in (18 m over the roof). One small stand-in stays: the sample is held at a segment's end ([24-motion](evidence/driving.md#the-heading-curve), [A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

- **Q:** [M11] What `CBuilding` does to a door's or a pod's switch word as it files the item, and the capsule a door is measured against (`Terrain.dll:0x1005a27f`).

  **A:** closed 2026-09-21. **Every door and a building's first computer are switched to 2**, shut, through `IItemManager` slot 6 (`Terrain.dll:0x10058532`, `0x100585a1` → `Control.dll:0x1002ed30`, property `0x600`); a **second** computer is never switched (index 0 only, `0x1005858e`, `0x100577ad`), so on the 18 of `fortif.rlb`'s 30 controllers that carry one it keeps the constructor's 5 and wraps for ever. The capsule is `IJointMesh` slot 5 (`AniMesh.dll:0x1000fd60`): the node's level-0 box stood on its longest world axis, from one end face's centre to the other's, as wide as half an end face's diagonal — narrower than the node's sphere on **56 of 56** door parts, 7.73 against 13.48 on the Large Factory's front door. The engine had the doors right and the capsule wrong, and dropped the second computers; both are fixed. Left as a stand-in: that `CBuilding` works a door's holds out as each child moves (event 1, `0x10059f40`), where the engine does it every tick ([24-motion](evidence/buildings.md#walking-into-a-building)).

- **Q:** [M11] Where a gathered face's batch word comes from (the engine lets movers **and rounds** through the `DEFAULT` and `PORTAL` materials' faces).

  **A:** closed 2026-09-21, the ray walker's half **stale** (`1f75a53`, the third round): it is the stream-13 batch record's first dword, handed back by `IMesh2` slot 3 (`AniMesh.dll:0x100134d0`). *Measured*, re-counted by the coordinator: 8 is on **633 of the 15153** batches of the ten mesh archives, every one a `fortif.rlb` `DEFAULT` (567), `PORTAL_001` (36) or `PORTAL_004` (30) batch, and `0x200` on **none**. So the engine's material names picked the right faces for the wrong reason; movers and rounds now pass faces by the word, and a hider whose word carries 2 hides both ways. Narrowed beside it: whether the draw's word at `Terrain.dll:0x1004552a` is the same dword, which would file 2953 batches see-through ([24-motion](evidence/buildings.md#the-ground-inside-a-building)).

- **Q:** [M11] Whether the slope brake reads a building's stair faces, and who sets a collision object's flags, so which movers keep the floors in their push-out.

  **A:** closed 2026-09-21 by read. The collision object's slot 5 (`Control.dll:0x1001f670`) sets its flags, called only by the control dispatchers at the end of message 4 (`0x10007bd0`, `0x100319c5`) with the current state's word: flag 8 unless the word carries bit 4, flag 4 from `0x4000000`. None of the 206 controllers with states mixes bit 4 — 99 carry it in every state, the hero's `r_h_02` in 105 of 105, and 107 in none, all 9 flying chassis among them — so **walkers lack 8 and flyers keep the floors**. The slope brake reads a building's floors too, driven by the lift's averaged ground normal (body `+0x194`, `98dcfbb`). **Neither read is in the engine**, and the new line below says why ([24-motion](evidence/buildings.md#the-ground-inside-a-building)).

- **Q:** [M14] Who calls `CBuilding::PortalDrawNotify` (`Terrain.dll:0x1005a5d0`) with a portal's face, and so which cells a building draws.

  **A:** closed 2026-09-22. **CShade's portal fade, `0x1002c4d0`**: `CBuilding` answers `IMesh2`'s interface `0x18` with its `+0x10` interface, whose slot 4 is the notify (`AniMesh`'s own is a bare `ret 4`, `0x10007e80`); CShade's mesh draw (`0x10044ea0`) sends every batch whose record's first dword carries 8 to the fade (`0x1004501e`–`0x1004502d`, re-read by the coordinator), which sets the primitive's alpha from the camera's distance to its first vertex and the field of view, and calls slot 4 or not (`0x1002c65e`). By the batch word: `0x10`, 66 green signs, fade in from √d = 2.6/f to 7.8/f, the room always drawn; `0x40`, 170 open quads, alpha 0, the room always drawn; neither, 397 doorways, fading to black between 1.3·`PortalNearDist`/f and 1.3·`PortalFarDist`/f (75 and 95 at 1.3 rad), the room not drawn beyond far. **A premise of docs/24 overturned**: `PortalNearDist` and `PortalFarDist` are not read by nothing — they are settings entries copied to CShade `+0x1660`/`+0x1664` (`0x10046d77`, `0x10046d8e`) and read by the fade. **The engine was wrong** and dropped every portal quad; it now draws signs and doorways translucent by the read fade, which shows the recording's green arrow signs in the corridor to the pod (98–99 s) ([24-motion](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** [M8] What holds a machine the AI drives on a slope, when the game never brakes one, the engine braking them since without it an AI unit walks up 40° faces and a small warbot's refit never reaches Mission 03's bunker dock.

  **A:** closed 2026-10-31 by measurement, **and the two symptoms were not real walks: the areals hold it.** Of level-0 land faces off water 85 of 21700 on walkable areals lie past the 0.6 rad cone against 75804 of 150291 on the others, the control; of legs between neighbouring areals' centres, sampled every 4 m, 11803 walkable legs over 1006 km have 0.35% of their length past it and 75388 non-walkable ones 48.6%. On the base with the brake alone taken off, the forced-velocity test does walk 61 m up in 6 s, but that is a velocity a test wrote, and an AI warbot ordered across a rise on Tut_1 spends 0 of 1364 ticks on a face past the cone and the refit reaches its dock. The driven brake is gone ([24-motion](evidence/ground.md#ground-and-slope)).

- **Q:** [M11] Which way a flyer takes to a pod under a floor

  **A:** narrowed 2026-12-15, read and measured:
  **the hall way's, as a walker's.** `TrajectoryInBuilding` (`Behavior.dll:0x1003fde0`) handles a walker
  and a flyer alike and takes each point at its hall-way vertex's own height (`0x1003fe6a`), so a flyer
  goes through the doorways and down the stairs and ramps, and no floor stands across its way. On Mission
  04 the engine's helicopter hovers over exit 67's approach at 67 s and takes the walker's vertices, 67,
  66, 65, 58 past the side door at 78.4 s, 59, 37, 36, 6, 7, 25, 35, 28 and the pod 31 at 88.9 s, taking
  the factory at 92.5 s, the same vertices at the same times with the floors kept or not; the
  recording's goes in by exit 67 at 152 s, is 9.5 m from vertex 58 at 156 s and takes the factory at
  175.5 s, 23.5 s against the engine's 25.2. The old stop over the hall floor, 14 m from the pod, is gone,
  and the Mission 04 test now holds the vertices from exit 67 to the pod. **The floors are still not
  kept**: with a flyer keeping them, C04 Mission 02's bunker command view is left 3 s after its flyer takes
  the research centre and the hero put on foot, which is queued
  ([24-motion](evidence/buildings.md#the-ground-inside-a-building)). *Corrected 2026-12-15 by the
  twentieth round*: the queue's line had the bunker still standing, and it was not. The mission's monster
  raid had bombed it flat, and the view went with it; the floors moved only the bombs' time.

- **Q:** [M14] What the engine still draws that the portal fade would leave out: every cell, the field of
  view taken as 1.3 rad, and 57 non-portal `DEFAULT` batches

  **A:** closed 2026-12-15, read, **the engine
  wrong for two of the three**. **The field is the one the frame is drawn with**: `CShade::StartOfFrame`
  (`Terrain.dll:0x10045ef0`) copies it to `+0xbb4` (`0x100465d8`), where the doorway fade reads it
  (`0x1002c44c`, both re-read by the coordinator), 1.3 on the cockpit's and the outer cameras and what a
  zoom makes it, so zoomed to 0.2 a doorway's far is 618; the engine already took the eye's own. **The
  cells are culled, and now in the engine**: the eye is inside only when the camera's parent is a unit
  (`0x10058ff6`) and it stands within the agent sphere; from outside, node 0's walk is drawn
  (`AniMesh.dll:0x100101d0`), which over `fortif.rlb`'s 30 meshes and 516 nodes reaches 243 nodes where
  the rooms' walks reach 273, none in both and none in neither; from inside, the first room must hold the
  eye in its box and its mesh and the later ones only in their box grown by 1.0 (`0x1009a168`), and the
  portal queue drains to any depth. On the Large Factory from the HQ, 24 of 38 nodes are drawn, the hall
  and the pod room not. **The 57 batches** carry `0x100` alone and hold 1 or 2 triangles each: 26 at level
  0 of whole models (13 on `s_tree_0_80`, `_86` and `_92`, 12 on four internal systems, 1 on the hero's
  turret `o_tur_ha_02`), 8 on buildings' damage variants and 23 at lower levels of detail. Only C01 M01
  places those trees, no recording looked at shows one, and nothing read skips them, so they are drawn
  black. What is left of the cameras and the `0x20` mark is queued
  ([24-motion](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

- **Q:** [M11] Why a flyer keeping the floors loses C04 Mission 02's bunker command view

  **A:** closed
  2026-12-15, read and measured, **the engine wrong, and a premise of the nineteenth round corrected**:
  **the game leaves the view there too, because the bunker is destroyed**, which the queue had as
  standing. `c4m2e1`'s `Problems0` sends the monster `42_mons` (logical id 15) when its 60 s `dTime0`
  runs out, by (1467, 1309) and (1528, 855) onto `CLASS_BUILDING|1`, the player's bunker, with
  `C04M02_I01` warning of it. Its `bp_b_02` bombs, 120,000 over 45 m, take 76,839 off the bunker's node 0
  of 60,000. The frame's end rolls a bunker's view back once its building is destroyed
  (`iron3d.dll:0x1005ece0`–`0x1005ed37`). The floors move only the timing:
  - the bombs land at 138.3 s with them and 141.2 s without;
  - the flyer takes the research centre at 131.8 and 131.2 s;
  - the winnable test, polling every 5 s and pressing Esc 3 s after it saw the centre taken, pressed it
    at 138.9 s, after the bombs in one run and before them in the other.

  So a flyer keeps the floors as its flags are read to, and a mover's segment test and the wall test keep
  them too (`Control.dll:0x1001dbad`). The test now presses Esc as the centre is taken, a new one has the
  view lost at 139.4 s, and the stand-in's row is gone
  ([24-motion](evidence/buildings.md#the-ground-inside-a-building)).

- **Q:** [M14] Which cells a building draws: whether the command view's and the briefing's cameras count
  as in a building, and which portal batches the face source marks `0x20`

  **A:** closed 2026-12-15, read and
  measured, **the engine wrong in both**.
  - **The cameras.** The camera constructor (`iron3d.dll:0x100364a0`) takes its parent from its fifth
    argument. The command view's two cameras and the briefing's pass the level's `+0xae0` (`0x10036db1`,
    `0x10031527`; the coordinator read the first call): that is the landscape (`0x100a2327`), class 1
    (`Terrain.dll:0x1001f140`), and nothing attaches them elsewhere. A building's own camera, a tower's
    or a bunker's guns', is made under the building, class 3 (`Control.dll:0x100238c3`). So only the
    cockpit's camera and an outer camera on a unit stand in a building.
  - **The `0x20` mark is a door's.** The mesh load ties doorways to doors (`AniMesh.dll:0x1000af10`),
    casting a 1-unit segment from each portal triangle's centroid along its normal against nodes flagged
    `0x80`. A channel on a struck node takes `0x100` (`Control.dll:0x10009a88`) and sets the node's
    `0x20` while its value is 0 (`0x10021c9a`–`0x10021cd0`). The face source marks a batch whose every
    tied node carries `0x20` and is intact and shown.
  - **Measured.** 102 of the install's 625 level-0 portal batches are tied, all `DEFAULT` doorways, one
    on each side of every door: 112 ties to all 56 door nodes, the only nodes flagged `0x80`. No sign
    and no open portal is tied (`check_portal_doors`).

  The engine took every camera within the agent sphere as inside, and every doorway as queueing its
  room. Now `Play::camera_on_a_unit` and `parkan_sim::cells::doorways` do as read, and the stand-in's row
  is gone. It still draws a shut doorway's quad by its fade, which its door covers, 0.001 to 0.93 m in
  front ([24-motion](evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

### Mission 03, *The Field Base*

- **Q:** [M12] An areal's first flag word (`+0x20`), which decides where a walker may be sent

  **A:** read in M14: it marks a walkable areal, the only kind the areal map links, and the engine's walker now keeps to them ([24-motion](evidence/routes.md#the-global-path)).

- **Q:** Which of the generator's exits the recording's hero used (the south one is inferred), and whether a shot door opens sooner than an approach.

  **A:** closed 2026-09-29. **The south way**, *measured*: the generator's grey mark and the warehouse's blue mark fix the hero, agreeing with the target panel, crossing the south exits' row (model y −64.24) at about x −8, between exit 54 (−13.07) and 51. **A shot beats an approach whenever it is fired from outside the reach**: the hit's opener has no range, where proximity needs a child within its radius and the capsule's. In the recording **the hero shot both doors open before reaching them**: the generator's beam at 110.7 s with the hero about 10 m short of its leaves' reach, the corridor showing by 111.4 s; the bunker's at 166.93 s with the hero about 21 m up the ramp, the door lowering at 167.23 s with the hero still about 16 m back, where proximity would have started it at about 168.1–168.3 s (the target panel's transport distance read every 0.2 s). The generator's south doorway is two class-12 leaves, components 4 (`i32`, node 13) and 5 (`i31`, node 14); their faces' flags exclude them from no round's query, so a shot opens one leaf and not the other, now pinned. docs/24 had the hero at the bunker ramp's top at 164.0 s; it was at the exit then, and at the top about 166.1 s. The engine was right ([24-motion](evidence/buildings.md#a-shot-opens-a-door)).

### Mission 04, *Teleport*

- **Q:** Mission 02's leaving places moved with the joined sphere

  **A:** closed in M14: the ground contact holds a machine about its node sphere's centre with the joined sphere's radius (read), so a landed L-2f stands 9.67 over flat ground (9.30 since the node sphere was read anew, 2026-12-13) and the whole island lets the hero out. The recording's 11 on landing and the hero's 3 on the same ground fit it ([24-motion](evidence/ground.md#finding-the-ground), [39-boarding](../39-boarding/evidence.md#against-the-recording)). Open still: see [Mission 02](README.md).

- **Q:** [M3] The ground contact runs once a frame (message `0x1c`, read), but the engine runs it at
  state steps, and moving it waits on walking from the held ground face.

  **A:** closed 2026-12-13, read
  and in the engine. The body and each contact point keep a held face of their own (the contact's live
  record `+0x40`, its last ground point `+0x28`) and walk from it through `CWorld::FindWorldFace`
  (`Control.dll:0x1001a627`, `0x1001ad1a`), at most 24 faces and cos 80°, before either searches. A
  walk ends where a node does: all 674206 neighbours of the 435 meshes lie in the naming face's own
  slot. Only the constructor, the attach and the contact write a held face, 9 of 30 copies of a face
  record standing outside the contact and 5 of those on the stack. The symptom was made a test first:
  held on W at the Small Bunker's sinking door the hero's origin fell to −0.03 m over the floor, and
  now stays at 1.25 or more in all 208 frames. Both stand-in rows are gone and two came in, queued
  under *Motion* ([24-motion](evidence/ground.md#finding-the-ground),
  [24-motion](evidence/collision.md)).

- **Q:** [M13] How a walker's path joins the hall way (`MGraph`), so which exit a capturer takes; whether a flyer touches down or hovers at its landing corner; and a flyer against a building's walls outside the hall way.

  **A:** closed 2026-10-31, read and measured, what is left queued: **there is no join.** A place on a building is a node of kind 6 ending the same A\* (`Behavior.dll:0x100422d0`, `0x10043220`), so the exit is whichever the search's early stop and random factor reach first, and a step from an areal to an exit queues an approach point, the exit + 3 × the unit vector from its first-linked vertex (`0x10038381`–`0x10038490`). Over 1000 plans from Mission 04's corner vertex 9 to the factory's pod, exit 67, the recording's, takes 971, the one beside it 21, the one at (823, 959) 8. It hovers, by the read alone: the corner place's word `+0x14` is 0, so it stands 15 over the ground, the recording showing the map rather than the helicopter from 118 to 150 s. A flyer outside the hall way is a walker, its points the search's, raised (`0x1003bfcc`). `Graph::route_into` is now the one search, which the engine lacked ([24-motion](evidence/driving.md#how-a-walk-joins-a-hall-way)).

- **Q:** [M14] What links Mission 04's Large Factory exit 67 to the ground.

  **A:** closed 2026-12-13, read:
  **the factory does.** A building's behaviour hands its own id to `OnAddStatic`, slot 44 of the system
  areal map (`ArealMap.dll:0x10022580`), as it attaches (`Behavior.dll:0x10006078`) and at each phase
  of its construction sphere that writes its contour (`0x10006243`). The footprint is its variable
  `0x203`, the `.bas` outer ring, and the areals under its own exits are relinked with it. **So
  buildings cut the areals**, which docs/24 had they do not. Of 1075 exits placed 28 stand off walkable
  ground, 11 inside a ring and 1036 are linked; calls through slots 44 and 45 were searched in every
  shipped DLL. The engine cuts every building's ring and searches every hall way
  ([24-motion](evidence/routes.md#a-building-is-a-static-too)).

- **Q:** [M13] What the hall-way join left: the trajectory `Behavior.dll:0x1003fde0`, an exit on an upper
  storey, and the booking of hall-way places.

  **A:** closed 2026-12-13, read, the engine wrong in all
  three. Corners are rounded 3.5 either side, a link with a door is planned only once it is open and
  the points have run out, and the vertex held is dropped within 1; in the open a walker's leg is one
  point and a flyer's is cut every 20 m (`0x1003a480`). **Nothing weighs an exit's height**: the
  flyer-only links keep walkers off. A booked vertex stops only a unit whose head task is the escape
  (`0x10041086`) ([24-motion](evidence/driving.md#a-leg-inside-a-building-and-its-doors),
  [24-motion](evidence/driving.md#a-legs-points-and-their-times)).

- **Q:** [M13] What a node reaching its last damage stage takes out of the load (the engine: its own weight and armour).

  **A:** closed 2026-10-31, read and measured, **the engine wrong**: `Control.dll:0x10011920` moves the node record's `+0x20` as one sum, density × volume, armour over area and the mass of every device on the node (`0x1000fb5a`, `0x1000fbb4`, `0x1000fc31`), so the mass falls by all of it, the spare payload rises by all of it less a root node's own body, and area and volume leave too. Over 382 assemblies 3175 of 6752 devices have a mass, and 1332 of those sit off node 0, 1,337,275 of 3,772,662 kg. Only a hidden node counts; a part in the air keeps its weight. Reading this found that **no building's own nodes had a life in the engine since M4**, 74 of 76 files rooting on a `FORT` record whose `.ndp` is on the record it names, and `battle.rs` now follows that; what that does is queued ([24-motion](evidence/speed.md#what-a-nodes-last-stage-takes-out-of-the-load), [26-damage](../26-damage/)).

- **Q:** [M14] What cuts a destroyed building's hole out of the areals again

  **A:** closed 2026-12-15, read, a
  **negative with its control**, **the engine right**: **nothing does**, until an areal it lies on is cut
  again. `OnAddStatic` takes a static's id off every areal before it asks for its contour
  (`ArealMap.dll:0x100225ee`–`0x100226d5`), and a rebuilt areal asks every static still filed on it for its
  contour afresh (`0x10011994`–`0x100119ec`). A building's contour is its behaviour's `+0x968`
  (`Behavior.dll:0x1000a611`), written only by the constructor and the construction sphere's phases;
  death leaves the shell in the game's queue (`Control.dll:0x100110ab`), and the killed branch's slot-45
  call goes to the behaviour's own order list, not the areal map. The control: the sweep for slots 44
  and 45 over every module finds the four known calls on the areal map and no others. The stand-in is
  dropped, and an install test kills the Large Factory and cuts its areals again
  ([24-motion](evidence/routes.md#a-building-is-a-static-too),
  [08-arealmap](../08-arealmap.md)).

## Readings since corrected

- **Was:** a building's death empties its walker and its order list, as a unit's does, and its contour's
  word stays 1.

  **Now:** 2026-12-31: a building's takt returns before that clear, so its tasks stand where they were and
  the word is what its sphere's phase had left
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)). Had the clear run, the
  sphere's task would have put the word back to 1 as it was destroyed.

- **Was:** every footprint cut out of an areal joins its holes, and so is an obstacle of the local path;
  and the tracer of a sub-areal panics on meeting a crossing twice.

  **Now:** 2026-12-31: a hole is a contour that lies wholly inside one sub-areal, and one that crosses an
  edge is in the outline alone; and that message is logged, the walk going on
  ([How a footprint is cut out of an areal](evidence/routes.md#how-a-footprint-is-cut-out-of-an-areal)).

- **Was:** the medium walker in C02 M03's Small Warehouse (`22mwlk1`) is pressed into its floor by the
  low ceiling: 2.85 m, as the pair would push its agent sphere, and then 0.28 m, from a node sphere of
  4.26 worked out from the nodes' boxes.

  **Now:** 2026-10-01 and 2026-12-13: nothing presses it. The pair pushes the node sphere out, which is
  3.92 and tops out 6.34 over the floor, 0.08 into the ceiling's lowest face
  ([A low ceiling](evidence/buildings.md#a-low-ceiling-and-a-walker-on-the-floor-under-it)).

- **Was:** on all 148 unit models the missions place, the sphere the pair pushes out is no larger than
  the height the ground contact holds its centre at, so a level floor never presses a flyer.

  **Now:** 2026-12-13, with the node sphere: on 140 of the 148. Six towers on `R_B_06` and the dummy
  `l_targ` do not fly, and the eighth is the medusa, 6.50 on a contact of 6.25
  ([A flyer over a building's floors](evidence/buildings.md#a-flyer-over-a-buildings-floors)).

- **Was:** with a flyer pushed by the floors, the engine's helicopter stopped over the Large Factory's
  hall floor, 14 m from the pod, and with none it sank through the floor.

  **Now:** 2026-12-15: neither happens, since a flyer's way down is the hall way's
  ([A flyer over a building's floors](evidence/buildings.md#a-flyer-over-a-buildings-floors)).

- **Was:** when C04 Mission 02's bunker is destroyed under its command view, the hero is on foot on the pod.

  **Now:** 2026-12-20: a hero left on the pod is killed in that tick, with the pod room's
  floor, and the mission fails; one who walks off the bunker first lives
  ([A bunker destroyed under its command view](evidence/buildings.md#a-bunker-destroyed-under-its-command-view)).

- **Was:** the recording's hero walks out of the Large Factory a second slower than he walked in, and what
  that second is was not read.

  **Now:** 2026-12-28: the side door. He waits before the leaf while it sinks, where coming in he had
  shot it ([Slopes and steps inside](evidence/buildings.md#slopes-and-steps-inside)).

- **Was:** 2026-10-10, on the engine: the hero's pair sphere stood 2.18 over the ground and topped out at
  3.77, passing under a waiting canopy, and a small wheeled warrior's, 2.59 about a centre 3.25 up,
  topped out at 5.84 and did not. Sent to take C02 M04's plateau tower, played as read, it got to 6.2 m
  from the pod, 7.6 m over its floor, was turned back by the canopy's side and went round again for good.

  **Now:** 2026-12-18, standing level on the engine: the warrior, `24swele1.dat`, tops out at 3.56 and C01
  M03's hero at 2.98, both under every waiting canopy
  ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

- **Was:** the red that closes round the view on the Light Tower's pad ("Let's Play - Parkan: Iron
  Strategy, Part 4", 21:45.1–21:47.4) was looked at as the pod's canopy coming down, and did not fit it.
  - 2026-12-15, at 10 frames a second from 21:44.5 to 21:47.4: it enters at the foot of the view at
    21:46.3, rises to about a quarter of it by 21:46.5, and its top edge stays below the eye to 21:47.4,
    the walls and stairs above it untinted. A wall 5.6 m tall come down round the hero would cross the
    view from above and stand over the eye.
  - 2026-12-18, at 10 frames a second from 21:45.8 to 21:47.6, the topmost red row of each column: the
    edge reaches its place by 21:46.6 to 21:46.9 and holds it, row for row, until 21:47.5. It stands 55 to
    60 rows of the view's 540 under its middle, about 7° under the line of sight at the cockpit's 1.3 rad
    across, and slants lower toward the sides. The canopy could not look so at either end of its channel:
    hung 5.6 m over the pad it is not in view at the foot at all, and stood on the pad it is a ring 5.5 m
    and more tall, over the eye on every side.
  - 2026-12-20, two frames a second from 21:47.4 to 21:53.4 and four a second from 21:44.5: it does not end
    at 21:47.5. The hero has turned to another wall by 21:49.9 and the red is still across the foot of the
    view, its top edge level and lower than before; as he walks off the pad, 21:50.4 to 21:52.4, it lowers
    and goes, and the next room shows none.

  **Now:** 2026-12-20 and 2026-12-23: it is the hero's own cockpit shell, lit red by the room of the
  tower's dock, which is not its pod
  ([The red on a dock is not the canopy](evidence/buildings.md#the-red-on-a-dock-is-not-the-canopy)).

- **Q:** Whether any recording shows a Small Mine at its pod, when its canopy was read as ringing the pad
  while it waits.

  **A:** closed 2026-12-18, *seen*, as a sweep: none looked at does. Three campaign missions place
  `smine01.dat`: *The Lost Key* (C02 M03), the enemy's, which is not in the let's play; *The Dead City*
  (C04 M02), the player's own from the start, so the player has none to take; and *The Convoy* (C03 M02),
  the neutral clan's, at (1085, 1351), 105 m from the vacant LWW-2 Warrior the hero boards. The target
  panel's name box was read off both of *The Convoy*'s recordings every 6 s with OCR, 702 frames of
  "Part 6" and 410 of "Part 6.5", which read the buildings the player targets as legibly as its units
  (*Small Bunker*, *Small Generator*, *Small Factory*). *Small Mine* is up only in Part 6.5 from 3:54 to
  4:06, the player in the LWW-2 Warrior with the mine 150 m off and going away, to 230 m; *Medium Mine*
  only in Part 6 at 65:24–65:30. Moot since 2026-12-20: the Small Mine waits with its canopy up like the
  rest ([A pod's canopy](evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

- **Was:** the collision pass posts its pushes into the list the world's takt delivers after
  message `0x1c`, so a push would land after the frame's ground contact.

  **Now:** 2026-10-31: the queue's slot 8 sends them there and then, so the push lands before the
  contact ([evidence](evidence/collision.md#where-it-falls-in-a-frame)). openparkan has run the four
  in this order since 2026-12-13, and has drawn a walker along node 0's animation since 2026-12-15.

- **Was:** a mesh's fifth slot holds collision hulls.

  **Now:** it is the geometry the first-person view draws, and no collision reads it
  ([evidence](evidence/collision.md#what-it-comes-to-in-play)).

- **Was:** the global path is `Behavior.dll:0x1003fbf0`.

  **Now:** 2026-09-17: nothing calls that routine. The path is `0x10036730`, a search over the walker's
  own graph ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).

- **Was:** (2026-09-22) the engine gave an escape's first point 15 m over the floor of the Large
  Factory's hall, and Mission 02's built L-2f was pushed up over the shut front door onto the roof.

  **Now:** 2026-09-22: a flyer's point over a building stands 115 m over its top, and the L-2f leaves by
  the door and climbs clear ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

- **Was:** every flyer's walk has its points 15 m over the ground, whatever the task.

  **Now:** 2026-09-29: follow keeps its leader's height + 5, and get on board a height its routine never
  writes; the engine's followers did as the rest until then
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

- **Was:** a building cuts no areal, so the search's way may run straight across one; the engine took a
  walker round the building's ground contour, a way round of its own that no read step did (2026-10-31).

  **Now:** 2026-12-13: a building's ring is a hole of the areals, the search goes round it, and the
  engine's own way round is gone
  ([What a wall does to a walk](evidence/driving.md#what-a-wall-does-to-a-walk)). It was a shade worse for
  C02 M04's walker 10, which stood 90 s with it and 30 without.

- **Was:** the stop the walker sends is the last point's position plus half its velocity.

  **Now:** 2026-12-13: it is the machine's own position plus half its velocity
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).

- **Was:** on 2026-12-05, before a walk's points were timed as read, the engine's SWW-10 stood for good
  from about 570–600 s on the southern half of C02 M03's west bridge, at (232, 1006).

  **Now:** 2026-12-15: nothing stops on that bridge in 30 minutes at each level. What stopped SWW-10 then
  is not established ([A leg's points and their times](evidence/driving.md#a-legs-points-and-their-times)).

- **Was:** an animal's points keep the walk's own height, at least 15 m over the ground under them, and an
  animal does not plan its walk again: a stand-in, on the player's account of medusas that stay where they
  hover until provoked, never flying. Its level legs ramp past the moving boxes before the hover's anchor
  comes round, so it held the medusas under 15 m.

  **Now:** 2026-12-15: a flying animal has the walker's heights, 45 to 95 m, and every animal plans again as
  any unit does. The recording of Mission 02 shows the medusas high before the hero's first shot
  ([What lets a medusa climb](evidence/driving.md#what-lets-a-medusa-climb)).

- **Was:** the engine held the Wizard's two samples to a segment's end, and summed its clock from its
  frames unrounded: 999.9999999999991 ms where a stop was due at 1000, a segment of 10⁻¹² s, and Mission
  03's two idle `r_l_02`, whose stops face as their hulls do but for a float's last bits, turned to −3π/4
  and π/2 with their engines' sound started for a moment.

  **Now:** the samples run past the end as read since 2026-12-15, and the clock is in whole milliseconds
  since 2026-12-16 ([The heading curve](evidence/driving.md#the-heading-curve)).

- **Was:** the engine handed its Wizard the frame for dt and turned the hull by the angle, held to the
  rate × the step. Mission 03's transport stood on its mine's exit vertex.

  **Now:** 2026-12-18: dt is the state step the machine last began. The transport comes to rest about 3 m
  short of that vertex and takes it at speed
  ([The heading curve](evidence/driving.md#the-heading-curve)).

- **Was:** a walking animal's points took every other walker's 15 m (a stand-in). It was kept from
  2026-12-15 for what raising them did: *Brute Force*'s hard fight was won neither by the neutral warbot,
  whose rockets and shells ran dry with the S-7f still alive, nor by the hero on foot after it; and two of
  the program's three quick-load tests on C03 M02 drew a picture after the load that differed from the one
  saved.

  **Now:** 2026-12-18: they are raised as read. Neither thing comes back with the Wizard timed by the state
  step; what made them go so before that is not followed
  ([A walking animal's points](evidence/driving.md#a-walking-animals-points)).

- **Was:** the engine stepped a door whatever its node's life, and asked a gate only whether the building
  counted the door open. A warbot sent through a door shot dead waited for the hidden leaf to sink: 4.4 s,
  as at a whole door.

  **Now:** 2026-12-20: a gate whose door's node is gone passes at once, 2.4 s
  ([A leg inside a building](evidence/driving.md#a-leg-inside-a-building-and-its-doors)).

- **Was:** the engine spent one of a takt's six tries on every place, whatever it was, and lost the rest
  of a place it dropped.

  **Now:** 2026-12-23: two tries a place and one for a place passed over, the rest handed on. On Mission
  03's transport it changes nothing that can be measured
  ([A leg's points and their times](evidence/driving.md#a-legs-points-and-their-times)).

- **Was:** (2026-12-15) the step holds the velocity the planner tests to the live top speed, so no climb is
  out of a medusa's box.

  **Now:** 2026-12-24: the planner tests what the Wizard asks for, and the step holds it afterwards
  ([A driven machine's step](evidence/driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)).
  With the planner of before, Mission 02's two medusas stood 25 and 40 m over the ground after 60 s, 31 and
  48 after 120 s, and 44 and 85 after 200 s; Mission 03's transport took 88.4 s from one unloading's start to
  the next and 68.4 from the end of one to the next's start; and from the recording's own start Mission 04's
  factory was taken in 85.4 s and the Research Center 78.1 s after it.

- **Was:** (2026-12-18) the engine's planner, a device's selector and an effect's time read a turn's rate, a
  stand-in. With the fraction the Wizard writes, C02 M03's capturer was stranded for good in the neutral
  mine's hall way, 55 m short of its pod, its body against something at (275.7, 288.4) with 8 to 12 m/s
  written, where with the rate it took the pod 71 s in; why was not followed.

  **Now:** 2026-12-24: with the Wizard's takt run before each step and the planner reading what it writes, the
  capturer takes its pod with the fraction. The stand-in is left for a commanded machine alone
  ([How the AI drives a machine](evidence/driving.md#how-the-ai-drives-a-machine)).

- **Was:** the engine's ground routine asked for a face that faces up.

  **Now:** 2026-12-24: it takes a face whichever way it is wound
  ([A flyer's walk points](evidence/driving.md#a-flyers-walk-points)).

- **Was:** (2026-12-24) on the wrong side of the seam in the Small Generator's roof, Mission 04's helicopter
  loses 70 s. Moved 12 cm over the seam as the time ran out, each engine did as the other did, the escape over
  at 43 and 52 s on node 20 and at 113 to 124 on 17; the two buildings were taken 261 s after the order at the
  median (263.0 in a later count) where they had been taken in 211. Which side the game's is on was not known.

  **Now:** the same day: the seam was taken to be the game's too, until 2026-12-28, when a flyer was read to hang
  on the last node it was over inside the building's sphere, 17 here. The 70 s were the engine's, which left the walk empty
  for a frame as the time ran out and so walked the helicopter out of the generator's hole at 7 m/s
  ([Mission 04's helicopter](evidence/driving.md#mission-04s-helicopter)).

- **Was:** (2026-12-24) no draw of the 200 passes the far edge of C04 M02's second stone as the recording
  does, and no one height over a stone will do: at 40 over its top in place of 100 the leg takes 21.9 s, and
  at none 17.4.

  **Now:** 2026-12-27: it was the stone's outline that was wrong and not the height over it. The points stand
  over a scaled stone at its model's own size
  ([The second raid](evidence/driving.md#the-second-raid-of-c04-m02s-monster)).

- **Was:** (2026-12-24) what the monster's first raid lacks is not in its set-offs, for with each held to
  4.0 s at the least the 81.4 s would be 83.4.

  **Now:** 2026-12-27: it is in the slow anchors, which hold a leaning flyer for longer than those 4 s
  ([Its first raid](evidence/driving.md#its-first-raid)).

- **Was:** the life update, which spends the ground's damage, ran every 250 ms give or take 125: the quarter
  it draws had been read as a whole.

  **Now:** 2026-12-05: every 218.75 to 281.25 ms, 31.25 either side of 250
  ([Water and lava beds kill](evidence/ground.md#water-and-lava-beds-kill)).

- **Was:** the ground contact took both its radius and its centre from the agent's sphere, from the slot 9
  ask alone. That put the L-2f's centre 2.75 below its origin and left the flat ground of Mission 02's
  island a "Risk area!".

  **Now:** 2026-09-15: the radius is the agent's sphere's and the centre the node sphere's
  ([Step 1](evidence/ground.md#step-1-the-body-sphere)).

- **Was:** a node's sphere, as the node sphere joins them, was half the diagonal of its slot's box
  (`AniMesh.dll:0x1000f694`), and node 0 added nothing. The request record's zeros in the file had been
  taken for its value.

  **Now:** 2026-12-13: a static initialiser writes the record as the module loads, so it is the level-0
  slot's own sphere, and node 0 counts like any other. Over the 148 unit models r₂ is the smaller on 113
  and the larger on nine as the contact holds them, and a landed L-2f's origin stands 9.30 over flat ground
  ([Step 1](evidence/ground.md#step-1-the-body-sphere)).

- **Was:** the default request the ground contact asks with was all zeros, as its bytes are in the file.

  **Now:** 2026-10-01: it is `{0xfff, 0, 1, 2}`, written as the module loads. Both asks get the node sphere
  either way ([Step 1](evidence/ground.md#step-1-the-body-sphere)).

- **Was:** openparkan walked the landscape whole under a building's footing, and took the footing's surface
  where the walk ended.

  **Now:** 2026-12-15: it walks face by face over the pieces the insertion lays, as the game does
  ([A building's faces](evidence/ground.md#a-buildings-faces-are-walked-as-the-landscapes-are)).

- **Was:** interface `0x18` slot 7 had slot 2's limit on the slope, 0.173648, and openparkan asked slot 2's
  question for a lightning strike and for a knocked-off part in the air.

  **Now:** 2026-12-28: slot 7 has no limit but a face that stands along the axis, so both meet a building's
  leaning walls and its ceilings
  ([How an object's faces answer](evidence/ground.md#how-an-objects-faces-answer)).

- **Was:** the vector the contact loop builds beside r₂, from control `+0x2ec`, `+0x2fc` and `+0x30c`, was
  the translation of a matrix at `+0x2e0`.

  **Now:** 2026-12-13: it is the hull's up, the third column of the body's matrix at `+0x2e4`
  ([A contact's up pass](evidence/ground.md#a-contacts-up-pass-reaches-the-node-spheres-radius)).

- **Was:** openparkan placed a contact point in the frame of the node it dies with. A bot whose wheels'
  points sit on the body rode 2.23 clear of the ground, and hovered.

  **Now:** 2026-09-18: a point is placed on the node it sits on
  ([A contact point sits on one node](evidence/ground.md#a-contact-point-sits-on-one-node-and-dies-with-another)).

- **Was:** which feet lie along the ground was worked out as each state is taken.

  **Now:** 2026-12-13: once, for every state, as the machine is attached
  ([A walker's feet](evidence/ground.md#a-walkers-feet-lie-flat-where-the-animation-lays-them)).

- **Was:** openparkan braked a machine the AI drives on a slope as it does the player's, a stand-in: its
  local path had not kept an AI unit off a slope past the cone.

  **Now:** 2026-10-31: it brakes no written velocity, as read. What keeps the AI off a slope is where it is
  sent, and the unit seen on a 40° face of Tut_1 had its velocity written by a test
  ([Ground and slope](evidence/ground.md#ground-and-slope)).

- **Was:** the red a dock's room lights the hero with is a fifth green and blue, the share of
  (3, 0.6, 0.6).

  **Now:** 2026-12-23: it is pure red. The green and blue were the frame's own, still coming up while
  the red was already held at the top
  ([Set against Part 4](evidence/rooms.md#set-against-part-4)).

- **Was:** (2026-12-21) nothing outside the effects makes a light that could reach a docked unit. The
  search went by who asks for a light manager, interface `0xe`, and the mesh was on its list; what it
  makes there had been read, but not whom its draw asks for the colours.

  **Now:** 2026-12-23: it makes six lights of the unit's own, and its draw asks the building the unit
  stands on ([A building's rooms light whoever stands in them](evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).

- **Was:** the engine drew every cell of a building, the rooms beyond far hidden behind the doorways'
  black; then every doorway queued its room by the file's word, and every camera counted as inside
  within the building's sphere.

  **Now:** 2026-12-15: it draws the cells the portals reach, names no room through a shut door's
  doorway, and only the cockpit's camera and the outer camera on a unit count as inside
  ([What a building draws, in all](evidence/rooms.md#what-a-building-draws-in-all)).

- **Was:** (2026-12-15) the engine drew the quad of a doorway tied to a shut door by its fade all the
  same, the quad facing its door from no more than 0.93 m off and the shut door thought to cover it. Past
  95 m that was a black hole for each shut door.

  **Now:** 2026-12-23: it passes the quad over, as the game does
  ([A doorway is tied to the door in it](evidence/rooms.md#a-doorway-is-tied-to-the-door-in-it-and-passed-over-while-the-door-is-shut)).

- **Was:** buildings do not cut areals: only a tree or a stone, object kind 10, cuts the areals it
  stands on.

  **Now:** 2026-12-13: a building cuts them with its ground ring, which its own behaviour files
  ([A building is a static too](evidence/routes.md#a-building-is-a-static-too)).

- **Was:** a building's exits are linked to the ground when a tree or a stone is added or taken away and
  at no other time, not as the map loads and not as a building is made. On Tut_4 the read and the
  recording then disagreed: the map's one tree relinks the areal under the Large Factory's exit 70 and
  no other's, the engine's search, given links in only there, found no way to the pod in 200 of 200
  plans, and the recording's helicopter goes in by exit 67.

  **Now:** 2026-12-13: a building links its own as it attaches, exit 67 among them
  ([Who relinks a hall way](evidence/routes.md#who-relinks-a-hall-way)).

- **Was:** a step from one areal into the next queues its waypoint, on the edge between them, with the
  step's first areal, and the engine did so. From a sub-areal a second point was pushed into the next
  node, 0.2 at a time up to 2.

  **Now:** 2026-12-20: the waypoint is not queued. A point either side of it is, and from a sub-areal the
  second is tried up to 4 ([The waypoints](evidence/routes.md#the-waypoints)).

- **Was:** the engine measured a broken areal from its record's centre while it was one piece and from
  its triangles' centre of area once it fell apart; then (2026-12-18) from its outline's corners, drawing
  from 1 at each cutting of the map. Mission 03's transport walked 401.7 and 403.1 m on a round of 87.6 s
  before 2026-12-18, and 397.8 and 397.1 m on one of 86.5 s after it.

  **Now:** 2026-12-20: a whole areal's centre is the one the map's load leaves, each cutting draws on from
  there, and with the local path run as read the walks are 401.3 and 400.2 m and the round 87.8 s
  ([Which points a sub-areal keeps](evidence/routes.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).

- **Q:** Which of a step's two areals a waypoint and an exit's approach are queued with.

  **A:** closed 2026-12-18: the first, the areal the walk is in on its way there
  ([Which place it passes over](evidence/routes.md#which-place-it-passes-over)).

- **Was:** a goal in a sub-areal has a point queued before it.

  **Now:** 2026-12-20: what comes before it is the walk round the sub-areal's corners, where the way to
  the goal meets a building's contour
  ([The walk round a sub-areal](evidence/routes.md#the-walk-round-a-sub-areal)).

- **Was:** the engine's walkers passed over a walk's last place within 3 m whatever its areal, and any
  flyer passed over a place so near.

  **Now:** 2026-12-18 and 2026-12-20: the goal carries the areal under it, and only a walk given straight,
  with no search, passes over any place so near
  ([Which place it passes over](evidence/routes.md#which-place-it-passes-over)).

- **Was:** (2026-12-18) the local path's sum of angles round its outline has two terms, the edges' and the
  angle from the last corner to the second point.

  **Now:** 2026-12-20: it has a third, from the second point to the first corner
  ([The local path](evidence/routes.md#the-local-path)).

- **Was:** a corner pushed out of the outline or into an obstacle is logged and not moved.

  **Now:** 2026-12-20: the log clears a flag, and the generator walks the contour instead
  ([The local path](evidence/routes.md#the-local-path)).

- **Was:** (2026-12-20, the first pass) three things stood in for the game's local path in the engine: a
  crossing at a line's own ends was not counted; a start on the edge of the place's areal ran the
  generator too; and the pieces of a broken areal were its triangles. A flyer whose walk was searched
  walked no local path, and footprints that meet were two obstacles.

  **Now:** 2026-12-20, the second pass: only the pieces stand in
  ([In the engine](evidence/routes.md#in-the-engine)).

- **Was:** the engine took a hall-way vertex as held by any trail with it ahead, and a walker waited for an
  escaping clan mate alone. Put in as read on that account, the rule held C02 M01's two wingmen off the
  bridge, each for the other.

  **Now:** 2026-12-20: a unit holds the vertices it has booked, every walker but an escaping one waits for a
  clan mate's, and the two cross in turn
  ([A place a clan mate holds](evidence/routes.md#a-place-a-clan-mate-holds)).

- **Was:** triple 6 of the parameter block is the turn limit on each axis (a *guess*).

  **Now:** 2026-09-13: it is the most the hull leans on each axis
  ([The hull leans](evidence/speed.md#the-hull-leans-and-rights-itself)).

- **Was:** the `o_cNN` parts with a mass are guns.

  **Now:** 2026-09-13: they are ammunition clips ([Load](evidence/speed.md#load),
  [29-weapons](../29-weapons/)).

- **Was:** that the wheeled and tracked chassis follow the slope and the rest stand upright was *derived*,
  from a guess at what the vector at control `+0x348` is.

  **Now:** 2026-09-18: it is *read*, the vector being the averaged ground normal
  ([How it rights itself](evidence/speed.md#how-it-rights-itself)).

- **Was:** only the drawn body takes the lean.

  **Now:** 2026-12-27: all that asks the object where it stands has it too, the Wizard among them, so it
  steers a machine the AI drives. openparkan leans every machine so from that day
  ([The lean steers a driven machine](evidence/speed.md#the-lean-steers-a-driven-machine)).

- **Was:** the table after section 1's states held `int32` values
  ([13-control](../13-control/)).

  **Now:** 2026-09-13: it holds floats, the costs of going from one state to another
  ([Section 1](evidence/states.md#section-1-is-the-animation-state-graph)).

- **Was:** of the recordings' clocks, Part 4.5's is 1 or 4 ms, Parts 1, 2, 5 and 6.5 hold no train of
  steps long enough to tell, and 6.5's stretches by no more than 2%, by its bunker's gun.

  **Now:** 2026-12-28: all nineteen are known, from the hero's legs as well as his feet. Part 4.5's is
  4 ms, and Part 6.5's is 8 or 16, which has the hero cover 5.6% more. The 2% of the bunker's gun are its
  frames' and not its clock's
  ([Which clock each recording ran on](evidence/states.md#which-clock-each-recording-ran-on)).

- **Was:** with `--uptime`, openparkan's guns ran on the rounded clock but read the tick's time unrounded, so
  the hero's cannon fired every 266.9 ms at 24 hours and his laser every 450 at 12.

  **Now:** 2026-12-28: a gun reads the tick's time off that clock too, and they are 279.6 and 456
  ([A held gun](evidence/states.md#a-held-gun-loses-what-its-frames-leave-over)).

- **Was:** openparkan's transport went its round quicker than *The Field Base*'s recording has it.

  **Now:** 2026-12-24: it does not ([23-economy](../23-economy/evidence/mission-03.md#a-transports-round)). The
  recording's clock had no part in it: at 2 ms it keeps a step of 250 ms whole.

- **Was:** a new machine begins in the constructor's blank record, whose use count of 0 keeps it from applying,
  so its first plan runs from index 0 to the cheapest anchor that applies, and the first state it plays is that
  anchor.

  **Now:** 2026-12-30: it begins in its file's state 0. The attach copies that state's record over the blank
  one and queues its index, which the count of the field's writers had missed, a copy being no store. On all 24
  chassis state 0 is an anchor that applies at rest, and it is the first state played
  ([The state a machine starts in](evidence/states.md#the-state-a-machine-starts-in)).

- **Was:** while the local path generator waits for a booked vertex it answers 0.

  **Now:** 2026-12-30: it answers 1, and 0 only with nothing left in the global queue
  ([From a route to timed points](evidence/driving.md#from-a-route-to-timed-points)).

- **Was:** how far ramps would push the hero, if floors pushed him, was worked out for a sphere of 2.18 about a
  centre 1.37 up, his agent's: 0.28 on the gentlest to 0.99 on the stairs.

  **Now:** 2026-12-30: for his node sphere, 1.59 about a centre 1.39 up, which is what a pair pushes out: 0.07 to 0.38
  ([How a machine takes the push of a floor](evidence/buildings.md#how-a-machine-takes-the-push-of-a-floor)).

- **Was:** Mission 02's hero, coming in by the Large Factory's side door, never broke his run, and his walk out
  ended at 166.5 s.

  **Now:** 2026-12-30: the door held him from 95.0 to 96.5 s, his panel reading 50 all the while, and at
  166.5 s he still stood before its leaf; he was out at about 167.5
  ([Slopes and steps inside](evidence/buildings.md#slopes-and-steps-inside)).

- **Was:** of the chassis, the wheeled and tracked ones alone follow the slope.

  **Now:** 2026-12-30: the Large Walking Chs does in 91 of its 92 states, the Tiny Spider in 13 of 27, two of the
  five animals in all, and the Transformer in one of 131
  ([How it rights itself](evidence/speed.md#how-it-rights-itself)).

- **Was:** openparkan's engine without the lean takes Mission 04's two buildings 198.9 s after the order at the
  median of 150 draws.

  **Now:** 2026-12-30: that was the engine of 2026-12-24, and the second capture came 78.4 s after the first on it
  at the median. The engine of 2026-12-27 without the lean takes 209.2 s at the median of 60 draws, which is the
  figure to set beside the 211.3 with it
  ([Mission 04's helicopter](evidence/driving.md#mission-04s-helicopter)).

- **Was:** two things carry a mover over the join of the energy bridge's halves, either enough: it is paired
  with its own half alone, and the sphere the pair pushes out rides over the cap, the hero's 1.59 about a centre
  2.18 up and a small wheeled warrior's 2.59 about 3.25.

  **Now:** 2026-12-30: the pairing alone. The 2.18 and 3.25 are the agents' spheres' radii, which hold up
  flyers only; a machine with contact points stands on those, and the hero's centre is 1.39 up and the
  warrior's, of 2.46, 1.09. Both spheres reach under the deck, by 0.20 and 1.38, into the cap
  ([The cap where two halves meet](evidence/ground.md#the-cap-where-two-halves-meet)).

- **Was:** a flyer is thrown by a building's faces as a runner is by a sliding door's leaves: on 1 walk seed of 26
  C04 M02's monster went from (742, 1445, 156) to (778, 1408, 87) in an eighth of a second over the Large Factory.

  **Now:** 2026-12-31: no push moved it. Its escape off the building had lasted 20 s, and the game puts such a unit on
  the building's hall way (`Behavior.dll:0x1002c41f`, *"LEAVE IS TOO !!!"*), in one tick, from any height it still
  counts as the building's.
