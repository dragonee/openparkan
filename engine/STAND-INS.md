# Stand-ins and departures

Where the engine does not do exactly what the game does, it is listed here. There are two reasons for it.

A **stand-in** is something the engine had to choose because the game's behaviour was not known when the
code was written. It is marked in the code as `// STAND-IN: docs/NN#section`. This is the only list of the
engine's guesses.

A **departure** is a choice of another kind: the game's behaviour is known, and the engine does something
else on purpose, for comfort. It is marked as `// DEPARTURE: docs/NN#section`.

| table | what is in it | what becomes of a row |
|---|---|---|
| [Stand-ins](#stand-ins) | what is still unknown | it is a question to research; empty now |
| [Read since the stand-in was written](#read-since-the-stand-in-was-written) | the game's behaviour has been read, and the code still has the stand-in | it goes when the engine is changed to match |
| [Settled](#settled) | nothing in the game's files can answer it | the stand-in stays |
| [Departures](#departures) | what the engine does otherwise on purpose | it stays, with the switch, if any, that brings the game's way back |

The tables are grouped by subject. *Milestone* is the one the stand-in came in with
([MILESTONES.md](MILESTONES.md)), and *see* links the section of the docs that has the evidence.

## Stand-ins

Each stand-in is marked in the code as `// STAND-IN: docs/NN#section` and has
a row in one of the three tables below, by what is left of it. This first one
is **what is still unknown**, and each of its rows has a line in
[OPEN-QUESTIONS.md](../OPEN-QUESTIONS.md). Research that closes a row moves it
to one of the other two, or takes it out if the engine already does as read.

**Nothing is in it since 2026-12-23.** The thirtieth round closed its last five rows on 2026-12-20:
how the game rounds at a square's edge, which legs of a walk the local path runs on, what a walker
waits for at a door whose node is gone, the fields of a save left unnamed, and whether a pod's canopy
keeps out a tall unit ([COMPLETED-QUESTIONS](../docs/rounds.md)). One came after,
a dock's light, and it was read three days on: the light is the building's rooms' own
([24](../docs/24-motion/evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).
A new unknown starts the table again, with the columns milestone, what is unknown, stand-in and see.

## Read since the stand-in was written

Research has closed these, and the code still carries the stand-in. The next
engine pass replaces each with what was read and removes its row.

- [How machines move and find their way](#how-machines-move-and-find-their-way)
- [Guns, hits and damage](#guns-hits-and-damage)
- [Shields, batteries and docks](#shields-batteries-and-docks)
- [What units do on orders and by themselves](#what-units-do-on-orders-and-by-themselves)
- [Scripts, messages and voices](#scripts-messages-and-voices)
- [Building and saving](#building-and-saving)
- [The HUD and the screens](#the-hud-and-the-screens)
- [Effects, lights and sound](#effects-lights-and-sound)
- [How the ground, the water and models are drawn](#how-the-ground-the-water-and-models-are-drawn)

### How machines move and find their way

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M8 | a broken areal's pieces are its triangles that hang together: a piece links to every piece its triangles touch across the areal's edges, but for a whole areal's across an edge of a broken one that holds other than one run outside its footprints, and a step's waypoint lies on a triangle's edge; a piece's corners take the areal's own heights; a whole areal's centre is the one the map's load draws from `rand()` at 1, and each cutting draws on from where the load left it | the game divides the areal's polygon (`MBrokenAreal::Divide`, `ArealMap.dll:0x10010b10`): a sub-areal links only by its own edges that lie on the areal's, to a broken neighbour's sub-areal only where the two edges' ends match within 2.0 (`0x10023aa0`), and a whole areal links to a broken neighbour only across an edge that holds one sub-areal (`0x10023316`), which no shipped edge fails; a step's waypoint lies on the sub-areal's traced edges; its corners' heights are the landscape's (`0x10011b70`); the module's `rand()` runs on unseeded through the whole run, stepped by its timers, its migration areals and every link pass | [24](../docs/24-motion/evidence/routes.md#the-local-path) |
| M3 | a state's contacts are parsed, but their `0x100`/`0x200` conditions are taken as met (node life is not modelled) | `0x100` makes a state need its contact point's node intact and `0x200` destroyed, a walker's limping states; and a foot lands only while its node is intact, where here every contact is | [24](../docs/24-motion/evidence/states.md#section-1-is-the-animation-state-graph), [13](../docs/13-control/evidence.md#section-1s-conditions-are-contacts) |
| M3 | D is the largest span of the velocity box's switched-on axes | the largest difference between an axis's absolute max and absolute min, over all three velocity axes; D = 0 leaves the weight at 1 (no shipped state's weight changes) | [24](../docs/24-motion/evidence/states.md#playing-a-state) |
| M3 | the invert constants (−1, +1) with an integrator that does not negate, and free look's yaw negated to undo the mirrored X; a turret's X row takes +1 | the game's mouse X invert is +1 and its integrator negates; on screen the two agree: mouse right turns right, mouse down lowers the sight, and Shift free look's vertical runs opposite | [14](../docs/14-controls/evidence.md#from-a-row-to-a-command) |
| M3 | nothing pushes a target dummy: it rests on the ground, but the collision pass is not run for it | a unit has a contact record, and shares each push by the squares of the two masses, 8,025 kg on the small dummy and 74,538 on the big one | [24](../docs/24-motion/evidence/collision.md) |
| M3 | no mover is stopped by a small face | a face flagged 8 whose shortest edge is short enough stops a machine of size class 3 or 4 (`Control.dll:0x1001deb7`, `0x1001deea`); the hero, class 2, is never stopped so | [24](../docs/24-motion/evidence/collision.md) |
| M3 | a commanded machine's planner, a device's selector and an effect's time read the state step's turn over its length, a rate; a machine the Wizard drives has them read the spin written, as read | `+0x1d4`, which all three read, is the spin written, a fraction of the live turn rate that never passes 1, whoever drives: `IControl` slot 4 and the turret-led spin alone write it (`Control.dll:0x10004479`, `0x10014aef`, read at `0x100051e9`) | [24](../docs/24-motion/evidence/driving.md#how-the-ai-drives-a-machine) |
| M7 | a laid foot takes its current turn whole | the pose walk blends the turn before with the current one by the state's weight, and a contact whose node is dead goes back to level; on the twelve belts it makes no difference | [28](../docs/28-chassis/evidence.md#the-belt-lies-along-the-ground) |
| M11 | the holds are worked out from every child each tick; the capsule each is measured against is read (`IJointMesh` slot 5, `AniMesh.dll:0x1000fd60`) | `CBuilding` works them out as each child moves (event 1, `Terrain.dll:0x10059f40`) | [24](../docs/24-motion/evidence/buildings.md#walking-into-a-building) |

### Guns, hits and damage

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M4 | every unit is struck in its rest pose: its animation is not played in the hit test | the nodes stand where the state's frames have them: every way in to a face runs the pose walk first and takes the node through its matrix | [24](../docs/24-motion/evidence/states.md#playing-a-state) |
| M4 | each at that pace on a clock of its own, the life updates jittered by a register of their own seeded with a constant, the wait drawn once at each update; both run at every tick for the unit the player looks out of, and for 100 ticks after | a control system's life update and its power tick run one after the other on one tick, every 218.75 to 281.25 ms, jittered by one shift register seeded from the processor's clock (`Control.dll:0x1000c7f5`, `0x1000c7fd`, `0x10043228`) and stepped by every control system at every tick, the wait a fresh draw at each (`0x1000c74a`–`0x1000c7b5`); at every tick while `+0xd4` counts down | [13](../docs/13-control/evidence.md#critical-damage-block-entries-6-and-7) |
| M8 | ready from the start, its barrels' recoil not played; a lobbed round's lift is applied at the shot | the gun's own follower joins the turret's list (`Control.dll:0x10009120`), so all but 19 of the 1034 shipped guns are mounted, lifted and ready only once their arm is out; a stroke sends the barrel's channel to 0.5, to 1.0 and back to 0 (`0x1002a190`) | [29](../docs/29-weapons/evidence/firing.md#a-gun-is-ready-once-its-arm-is-out) |
| M8 | a life per part: a dead unit destroys its other parts' roots, and a part's root, having no parent, is never knocked off | a unit's life system holds all its models' nodes under one root | [26](../docs/26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw) |
| M8 | a turret traces the point where its target stands | a trace takes the place where a target moving at its velocity, less the turret's own unit's, meets a round at the turret's lead speed (`Control.dll:0x10028933`), its fastest gun's round speed; a beam's 10,000 m/s leads by nothing | [29](../docs/29-weapons/evidence/ai-fire.md#the-lead-is-the-turrets-fastest-gun), [30](../docs/30-turrets/evidence.md#what-a-trace-does-with-the-point) |
| M14 | a part whose socket is destroyed, or steps up a stage, has its node 0 destroyed where it stands, so its nodes explode and go there rather than in the air | a unit's parts share one life system, so a part hanging on a knocked-off socket flies with it | [26](../docs/26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw) |
| M8 | a gun waits out its timer, 30 ÷ its magazine s and up to as much again | each request to the fire control writes the wait again and puts its deadline to 0 (`Behavior.dll:0x10023faa`, `0x1004c4ef`), and the go, the attack, the leave and the stop make one every takt, 0.45 to 0.9 s; not looked for in a recording yet | [29](../docs/29-weapons/evidence/ai-fire.md#the-wait-between-shots) |

### Shields, batteries and docks

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M14 | every part a unit has in the air is taken out of it as its dock starts to serve it | each goes as its own node is restored: the dock's gain runs the node update with its restore flag set (`Control.dll:0x1000e9c2`, `0x10010ba0`), and the stage walk then drops the flight of a node no longer destroyed (`0x10011220`) | [26](../docs/26-damage/evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off), [27](../docs/27-ownership/evidence.md#what-a-dock-gives) |
| M14 | a building's shield takes the level its batteries serve its efficiency at, and its shield's and deflector's draws come out of no battery | a building's fight shield and deflector draw on its batteries with everything else on their channels | [23](../docs/23-economy/evidence/power.md#bots-spend-power-through-the-same-code-priced-by-part), [26](../docs/26-damage/evidence/shields.md#power) |
| M14 | a building's KPD is its efficiency times the share its batteries serve, its efficiency part always intact | KPD is asked as `0x300`, so the value getter multiplies it by the life left in the part's node too (`Control.dll:0x10021d00`), and a damaged centre, factory or mine works the slower, and a destroyed part's at 0; Part 6's research at 0.40 needs none of it | [23](../docs/23-economy/evidence/power.md#efficiency-is-a-buildings-size) |
| M14 | the battery pays for the shield on the unit's power tick and the shield recharges every frame at the level that tick served | the recharge too is on the power tick | [26](../docs/26-damage/evidence/shields.md#power) |
| M14 | it keeps its direction and follows the bubble's centre | a shield flash rides on node 0, and turns with the unit | [26](../docs/26-damage/evidence/shields.md#what-a-shield-hit-draws) |

### What units do on orders and by themselves

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M12 | eight points on the building's sphere, pushed out by 30 | one point for each vertex of the building's contour, its `.bas` outer ring, pushed out from the ring's centroid by 30; eight about the construction sphere while it runs (`Behavior.dll:0x1000a611`, `0x1002e105`). The play has held the ring since 2026-12-13, to cut the areals with | [31](../docs/31-packages/evidence/tasks.md#the-patrol-tick-by-tick) |
| M12 | the areal under the point, a flyer's none, as the follower's spot; the pasture pick and its timer on a 32-bit xorshift of the play's | the walk is `MWalker::SetTarget`'s (`Behavior.dll:0x10001960`, `0x1003bad0`), which takes a point once the search finds the way to it (`0x1003bfdf`); the pick and the timer are `ArealMap.dll`'s `rand()` | [31](../docs/31-packages/evidence/reactions.md#migrate-an-animals-pasture) |
| M14 | the attitude a hit lowers is modelled, on the read figures, and so is the call for help; the clan takt's 0–999 ms jitter uses a 32-bit xorshift a clan | the jitter is `ai.dll`'s own `rand`, never seeded, one stream that every clan's takt, function 70 and the design pick's draw all step, the first jitter 41 ms ([34](../docs/34-progression/evidence/objectives.md#when-the-mission-handler-runs)) | [25](../docs/25-sensors/evidence.md#clan-relations-the-files-words-straight-through) |
| M14 | the machine's own radar scan stands in for the module, read afresh each takt; the fire control and the engagement pick from it alone, so a unit with no radar picks no target of its own, while a search still looks over the clan's areal map, which the engine keeps whole | the behaviour's radar module re-reads its machine's contacts every 0.45 to 1.9 s into a hostile and a friendly list, and reports its place to the clan's areal map every 2.0 to 4.9 s (`Behavior.dll:0x10023240`, `0x1002355f`) | [25](../docs/25-sensors/evidence.md#what-the-ai-does-with-it) |
| M14 | the first of the 77 spots on a walkable areal (any, for a flyer); one the search then finds no way to is refused by the walker, and the unit holds | `SetTarget` takes a spot for Follow me only once the path search finds the way to it | [31](../docs/31-packages/evidence/orders.md#what-each-package-does) |
| M12 | a small unit that guards another clan's building goes round it as any guard does | it is given a search on that building, which captures it, then an escape and the patrol again (`Behavior.dll:0x1002da05`–`0x1002dae0`). The menu's Guard takes no building, and whether a shipped script sends a small unit so is not counted | [31](../docs/31-packages/evidence/tasks.md#the-patrol-tick-by-tick) |

### Scripts, messages and voices

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M6 | only a move of more than 5 sends a report: the progression is not handed the areals the play keeps | a unit also reports when its navigation areal changes | [34](../docs/34-progression/evidence/objectives.md#who-stands-in-a-route) |
| M6 | game time | the `Mission` handler is timed by `timeGetTime`, real time | [34](../docs/34-progression/evidence/objectives.md#when-the-mission-handler-runs) |
| M6 | the ambient variations' picker's two words start at 0xace1 and 0x1234 | they are the halves of one `ngiGetClocks`, the processor's clock as the game object is made (`iron3d.dll:0x10061ea0`), so the order differs from run to run | [34](../docs/34-progression/evidence/sound.md#ambient-sound) |
| M6 | a script's other calls do nothing and answer 0; Missions 01 to 03's scripts call none. Left: 16 and 17, a clan's resource totals; 65; and the others no shipped script calls | what each of them computes. Answering 0 is what the corpus sees of two: none of 69's 7 call sites names a destination, and none of the 16 designs `scream.trf` can reach has the guns 65 asks for ([16](../docs/16-research/evidence.md#what-function-41-does-for-a-clan)) | [15](../docs/15-behaviour/evidence/functions.md#what-the-functions-do) |
| M8 | a 16-bit xorshift by 7, 9 and 8 from 0xACE1, never repeating the last voice | the picker is the ambient variations' own (`iron3d.dll:0x1008e690`, called at `0x1008e859`, `0x1008e869` and `0x1008e879`): two 16-bit words, s0 ← (s0 << 1) ⊕ s1, s1 ← (s1 >> 1) ⊕ s0, the index s1 mod *n* drawn again while it equals the last. Both words start from the processor's clock (`0x10061ea0`), so only the shifts are to be had | [31](../docs/31-packages/evidence/orders.md#the-wingman-menu-from-first-person) |
| M10 | subtitles show when the key is absent (the install sets 1) | **an absent key hides them**: the ini reader hands `GetPrivateProfileStringA` the default `error` (`iron3d.dll:0x10005513`, the string at `0x10102a70`), which reads as 0 | [21](../docs/21-briefing/evidence.md#when-it-runs) |
| M12 | function 15 answers 1 for a build whose start the factory refuses for the design it draws, and refuses a unit without its leave to be ordered as its contact last read the live top; the order reaches the unit's tasks after the progression's tick, its head held by the progression from the call | a start that fails -- a scheme that will not open, a chassis too big, a part not researched -- answers 0, all inside the call; the leave is the flag `0x800` the unit takt keeps (`Behavior.dll:0x10004b1f`-`0x10004b48`), refused since 2026-12-20 | [34](../docs/34-progression/evidence/missions.md#function-15-and-when-its-order-lands), [34](../docs/34-progression/evidence/missions.md#the-convoys-two-raids) |
| M12 | `VOICE_NO_CPU` is never played | it is played once while a command view has the factory page open, the clan has no free mind and no factory of the player's has been at work for over 1 s (`iron3d.dll:0x1005ee43`, `0x100878b0`) | [36](../docs/36-factory/evidence.md), [23](../docs/23-economy/evidence/ore.md) |

### Building and saving

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M12 | a unit on a building that an upgrade takes away goes back to the landscape (`Walker::hang`) | it is deleted with the building, as every child of a deleted object is (`AniMesh.dll:0x100174a0`); the dome has killed whoever stood there by then, so no unit of a mission reaches it | [32](../docs/32-builder/evidence.md#upgrading-a-building) |
| M12 | a load refiles each clan's SuperAI list in the order it stood, less what is gone, and what stands of the clan's and was not on it after | the game files them as the saved world comes back, its tree walked parent before child (`World3D.dll:0x10009bc0`), the landscape first, which the engine's own saves do not keep; function 58 counts in that order | [15](../docs/15-behaviour/evidence/functions.md#what-else-a-superai-built-anew-starts-from) |
| M12 | the engine's saves are files of its own format in the player's folder, which the game cannot load, and it loads none of the game's | every word of the game's `.sav` is named: a behaviour's order record is a word nothing writes and the 316-byte packet, which a load gives back through `AddOrder` to the end, a build, a sphere and an upgrade passed over (`Behavior.dll:0x10004f94`); its resource record the ore property, its most and what it holds; its logic data the copy's kind, the logical id, the Type and the clan; a control chunk's tail the batteries' fill and the request code; a component's head its state word and its level, its index its controller's record or its external part's | [17](../docs/17-saves/evidence.md#every-word-of-the-behaviours-chunks) |
| M12 | a live builder can build | the Build rows want the builder's beam intact, its type-30 component's value `0x52` above 0 (`iron3d.dll:0x10076da0`) | [32](../docs/32-builder/evidence.md#building-a-building), [31](../docs/31-packages/evidence/orders.md#the-wingman-menu-from-first-person) |

### The HUD and the screens

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M9 | the running task names the order: none *no order*, standby *standing*, follow *following*, search *searching* (*capturing* for a capture), refit *refitting*, attack *attacking* | the order at the head of the unit's order list picks the line (`iron3d.dll:0x10076f90`); the engine keeps the task an order built and no queue | [31](../docs/31-packages/evidence/orders.md#the-orders) |
| M9 | the figure is always lit and the warning always grey | the figure is lit while the interface's mode is 0 or 1, and the warning is red for 3 s after *"Risk area! Landing impossible."* (`iron3d.dll:0x10063500`, `0x10062950`) | [35](../docs/35-hud/evidence/cockpit.md#the-indicators) |
| M9 | the command view marks units alone: a building selected or under the cursor has no marker | the building selected and the one under the cursor are marked too (`iron3d.dll:0x10034900`), none of nobody's, unseen by the clan or with a construction sphere up: a unit's brackets, frame, bars and name, with one icon, its Type's from the map, in place of the signs and the class icon | [25](../docs/25-sensors/evidence.md#how-the-game-colours-what-it-marks) |
| M11 | one colour, the light grey `0xffc8c8c8` the recording reads; a load row and the idle name field the gradient's middle | the game hands the font a gradient down the glyph: `0xffc8c8c8`, white, `0xffc8c8c8` on a selected row and `0xff323296`, white, `0xff9696fa` on the rest; a load row's and the idle name field's are gradients too | [37](../docs/37-designer/evidence.md#the-rows) |
| M12 | the software cursor's four phases from `new_ui1` are drawn whatever the setting, and the system's hidden | with `Iron_3D.ini`'s `FORCE_SOFTWARE_CURSOR` at 0, on a device that renders in a window, the display's slot 12 picks the system's cursor, each state's `HARDWARE_CURSOR` `.ani` (the install's file sets 1) | [40](../docs/40-command-mode/evidence.md#the-displays-slot-12-the-system-cursor), [40](../docs/40-command-mode/evidence.md#what-command-mode-draws) |
| M13 | every list holds its 750 ms out | an AI-run unit's list on the maps is made again before its radar's 750 ms: the AI's own ask under another class mask throws the answer away, every 0.45 to 1.9 s by the game's random stream | [35](../docs/35-hud/evidence/screens.md#what-the-map-marks) |
| M20 | a set on the help screen's *Controls* page holds the engine's own *Customize controls* commands, each with every key it has and a chord named whole | every binding of the set's `.man` file in its order, one pair each, the command in `Command.dsc`'s words and the binding's key alone, its modifier not named (`iron3d.dll:0x1006903d`–`0x10069094`, `0x1003b0d0`) | [35](../docs/35-hud/evidence/screens.md#the-help-screen) |
| M9 | the target panel cuts its distance down to a whole number, and hides the box at 0 | the distance is rounded to the nearest (`iron3d.dll:0x1004258d`), and the box is drawn whatever it is (`0x10042569`) | [35](../docs/35-hud/evidence/target-panel.md#distance) |

### Effects, lights and sound

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M4 | a burst's streak drawn twice at one time, by the water's mirror and then the scene, keeps the way it went since the frame before | its second draw finds the place its first has just left (`Effect.dll:0x100098f7`), so it lies along what rounding leaves of the way between them, or is not drawn (`0x10009608`): *derived*, and not looked for in a recording | [11](../docs/11-effects/evidence/particles.md#how-a-bursts-particle-is-turned) |
| M4 | a lump takes the lights that light everything by their reach at each corner, and a round's lumps none of the round's own owner-only lights | the game lights a lump once, at its first draw, with the list its owner's draw gathered (`Effect.dll:0x1000be08`, `Terrain.dll:0x100290a0`): every light whose sphere meets the owner's, the owner's own owner-only lights, and the sun's two unless the owner stands on an interior node (`AniMesh.dll:0x10007300`); a round's explosion is made on the round's own manager | [11](../docs/11-effects/evidence/particles.md#type-10-is-a-lump-of-geometry) |
| M3 | the effects of the unit the camera rides are filed with the world's, depth-tested and cut at the world's near plane, 0.5 | the sprites in that unit's own manager go to layer 7, near 0.2 and the depth test off, after every sprite of the world and before the cockpit ([11](../docs/11-effects/evidence/sprites.md#which-draw-reaches-a-units-own-manager)). The fifth slots themselves have their pass, near 0.05 and far 10, over the scene. `CShade` slot 15 (`0x100437a0`) writes `CShade+0xca8`, which clears bit 0 of the draw item's flags | [07](../docs/07-objects/evidence/meshes.md#a-layer-is-a-pass-and-the-cockpits-two-are-a-frustum-of-their-own) |
| M4 | every effect instance updates on every tick, seen or not, but for its jitters -- a light's five draws and header flag 1's on *t* -- which ask the instance's gate; the draw opens the gate with the pass or a level under 8, not for the eye inside the effect's sounds' sphere | an effect that is being drawn updates on every pass, as here; one that is not, once 100 ms have passed since its last update, behind a manager that waits for more than 100 unless its owner is drawn; the draw opens the gate for the eye inside its sounds' sphere too (`Effect.dll:0x10007dd0`) | [11](../docs/11-effects/evidence/running.md#who-hands-a-manager-its-time) |
| M4 | an owner-only light on a unit's gun lights the whole unit, and one on a round nothing | a unit's parts are agents with a light manager each, and a round is one: such a light is for its own agent alone | [11](../docs/11-effects/evidence/lights.md#which-lights-reach-what) |
| M4 | a bolt's sprites each span their cell once | the texture repeats every +32 along the beam, 5 on the hero's laser (`Effect.dll:0x10002e79`) | [11](../docs/11-effects/evidence/beams.md#bolts) |
| M5 | no Doppler shift | the game hands Direct3D Sound the listener's velocity and each sound's, at a Doppler factor of 1 | [11](../docs/11-effects/evidence/sounds.md#how-a-sound-is-heard) |
| M4 | a point light's disc is laid over the shipped faces whole or not at all, by where a face's centre falls against a building's contour, and over the footings' bands | every face the cell draw reaches lets the disc on, field 0's `0x200` copied by the landscape's face query at each ask: the shipped faces, a footing's `0x300`, and the pieces of a cut face outside the contour, which keep its flags | [11](../docs/11-effects/evidence/lights.md#what-switches-the-disc-on) |
| M10 | the mission's theme waits for the briefing's end | it plays from the load on, under the briefing, whose end stops every plain sound and starts it again (`iron3d.dll:0x1005e2e1`, `0x10030fca`); *heard* in two recordings | [34](../docs/34-progression/evidence/sound.md) |

### How the ground, the water and models are drawn

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M8 | the world clock's 0 for every model's track; a hash of the clock for mode 3 | a mesh material's track runs from its object's load: the wear loader stamps every entry with the game clock as it reads it (`World3D.dll:0x10003dca`), a manager per object (`AniMesh.dll:0x1000329a`), and nothing calls the stamp's setter, slot 4 (`0x10003ae0`), so a placed object is behind by its share of the load and one made in play is out of step with the rest; mode 3 jumps by `World3D.dll`'s own `rand()` from seed 1 (`0x1001749f`), and no shipped material is drawn in it | [07](../docs/07-objects/evidence/materials.md#the-start-stamp-is-the-objects-load) |
| M10 | every generic device's and radar's channels are played on every tick, seen or not | on every tick while the object has been drawn in the last 100 ticks, through `IControl` slot 8, `SetControlCalculationMode`, which its own render calls each frame it is in view (`Terrain.dll:0x10058e3f`, `0x10058e91`, `AniMesh.dll:0x1001505a`); otherwise only as each step starts, at the step's end value | [28](../docs/28-chassis/evidence.md#when-the-picture-moves-between-steps) |
| M10 | no sprite in the water's mirror under `REFLECTION_SHIFTED` | a sprite carrying bit 8 goes without the depth test while its effect's tested point is in view (`Effect.dll:0x10009930`), and the mirror's eye, under the ground and the water, has it in view wherever its line meets the water plane off the water: the landscape strikes a face from behind only where its flags word carries `0x8`, the water sheet alone (`Terrain.dll:0x1001dd56`). Such a sprite is drawn whole over the liquid and shows on the lake where it reaches past the shore. The answer is the instance's for the tick, taken by the first camera to draw it, the mirror's (`Effect.dll:0x10007f92`). The one such sprite the install's mirror holds is a tree's fall, the flash and fire of `exp_tree`, `exp_tree_30` and `exp_leaf`: none of the 1978 effects the placed buildings, trees and stones of the 11 liquid missions start carries bit 8. The scene keeps the mirror's answer within the tick for every instance the mirror asks (`Terrain.dll:0x1008445c`, `World3D.dll:0x10013d90`, `Effect.dll:0x10004d50`; nothing between asks again, the clock moved by the takt alone, `World3D.dll:0x10006ce1`), which the engine does, and which the Let's Play's *The Arrival* shows: a bridge's green sign light dark for 2.4 s with its pylon in view, as the mirrored eye's line to it is cut | [03](../docs/03-terrain/evidence/water.md#a-sprite-that-goes-without-the-depth-test) |
| M11 | a footing corner shares its record with every footing face of its tile at its place | the match compares the corner's second UV pair too, which the basement builder never writes: the stack leaves a first corner the piece builder's last y, a second its own site's address and an apex its edge's (`Terrain.dll:0x10002df7`, `0x10002ef6`), so within a tile first corners share with first, second with second, and an apex with none. Which is which is the order of the game's quad-edge list | [03](../docs/03-terrain/evidence/building-sites.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner) |
| M14 | a look is see-through when any of its phases has an ambient alpha below 1, decided once | the mesh draw asks the phase it draws that frame (`Terrain.dll:0x1004555e`): `FIRESTORM`, the one material of 905 whose alpha moves, is see-through only while it is below 1 | [07](../docs/07-objects/evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference) |
| M14 | the landscape's drawing is cut to the outer contour by a mask of the distance to it, straight along its sides and rounded at its corners, not re-triangulated, under every building the mission places or the play makes, and a buried apron 2 units past the contour, sunk 0.5, covers the mask's edge (the ground's queries are cut as read); every placed building stands at its mission height, and one the console's `bcreate` makes is set down on the mean of its contour over the faces uncut | the insertion re-triangulates each face the outer contour cuts and keeps its triangles outside it (`Terrain.dll:0x100133d4`), and a building is set down on the mean of its contour over the landscape the buildings before it have cut, which puts all 154 placed without the start flag on it | [03](../docs/03-terrain/evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour) |
| M2 | a robot's shadow takes the sun's main light alone | every point light switched on, not owner-only, of range 10 or more that reaches the robot's sphere adds the way from it to the sphere's centre, its z set to −0.3, scaled by its strength there and its range over 2 r held to 2, and offers its strength × 1.5 as the weight, the largest of which is taken (`Terrain.dll:0x1005111c`–`0x1005155e`): a lamp near a robot pushes its shadow away | [07](../docs/07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it) |
| M8 | a part is mounted and drawn by its class number in the unit's file: a chassis, a turret or a gun | by its record's tag in `objects.rlb`, `EXTO` and not `INTO` (`AniMesh.dll:0x100038db`). The two part on 49 parts of seven unit files, `AUTO/monster`, `AUTO/tower_s`, `lwing1` and `lwing2` twice over and `AI/mwing1`: 23 clips are drawn and 26 guns are not. No mission places one of the seven | [07](../docs/07-objects/evidence/files.md#the-game-goes-by-the-tag-and-not-by-the-class-number) |

## Settled

Nothing is left to read of these, and no engine pass will close them: a random
stream every caller in a module shares, a clock, a mixer or a driver that is
not the game's, or memory the game never fills. The stand-in stays.

- [The sky, the water and what is drawn](#the-sky-the-water-and-what-is-drawn)
- [Effects, sound and music](#effects-sound-and-music)
- [Scripts and the AI](#scripts-and-the-ai)

### The sky, the water and what is drawn

| milestone | what the game has | stand-in | see |
|---|---|---|---|
| M1 | Whose light list the cloud layer is lit with: the item takes the list the shade last gathered, the last drawn object's or cell's, point lights and all | the sun's two lights alone, which is what any list comes to: no point light's range reaches the cap but the lightning's, 4000 ± 200, and that only from a strike 5341 away on ground more than 80 above the eye, for under a hundredth of its colour | [10](../docs/10-sky/evidence/dome.md#the-clouds-are-lit-and-fogged-on-a-range-of-their-own) |
| M1 | Where the sky's layers stand in their slide: the time since the sky's `+8`, which nothing writes (`Terrain.dll:0x10078180`, `0x10079720`), so it holds what `HeapAlloc` left there (`0x1008ea30`), taken from `World3D.dll`'s game time, `timeGetTime` less the pauses (`0x10006c11`–`0x10006c44`): the machine's uptime | the slide starts at the sky's clock's 0, the briefing's camera's first frame | [10](../docs/10-sky/evidence/dome.md#the-layers-drift) |
| M2 | Which twenty robots take a frame's shadows: the first twenty the landscape's draw reaches, in a set it fills every frame keyed by each object's interface `0x18`, so in the order of their addresses in memory (`Terrain.dll:0x1001c593`, `0x10024660`, `0x1001c7d2`), which the allocator sets | the twenty nearest the eye | [07](../docs/07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it) |
| M5 | The weather's random draws: where a particle spawns and when and where a bolt strikes come off `Terrain.dll`'s one C-runtime `rand` state, seeded 1 and shared with every other caller in the module, and the snow's flutter off a generator seeded from the clock | the weather keeps states of its own of the same two generators | [10](../docs/10-sky/evidence/weather.md#the-weather) |
| M10 | What a signed byte of the water's `V8U8` bump map stands for on the device; the matrix is read, 0.01 on its diagonal | 1 at 127, so the largest offset is 0.01 × 64 ÷ 127 of the box | [03](../docs/03-terrain/README.md#what-isnt-known) |
| M14 | How often the game frame runs, which paces a unit's zoom by 0.1 an update and the outer camera's ease: as fast as the machine draws it, which no file sets -- full-screen, the display's refresh, its frame flipped with `DDFLIP_WAIT` alone, and windowed, nothing waited for ([11](../docs/11-effects/README.md#what-isnt-known)) | once a 60 Hz tick, the rate Mission 01's recording's zoom fits | [30](../docs/30-turrets/README.md#what-isnt-known) |

### Effects, sound and music

| milestone | what the game has | stand-in | see |
|---|---|---|---|
| M4 | How long the machine had been on, which the effects' clock and every machine's count from: `timeGetTime` less the pauses, kept as a single, so it goes by 1 ms up to 4.7 hours, by 8 after a day and by 32 after four (`Effect.dll:0x10003d68`, `Control.dll:0x1000787a`), and with it an effect and a unit hop, a still effect's particles stand up, and the end of a state's step is rounded, so that a unit or a round goes faster or slower than its speed; seventeen of the nineteen recordings' machines had been on for over 4.7 hours, five of them for over 18.6 | 0, a machine just switched on, or what `--uptime HOURS` says; a stream's stamps go by it, and the steps of every machine, the strokes and waits of its guns, which wake by the tick's time as that clock has it, and the flight of every round; what is drawn goes on the play's own clock, and the devices' steps and a construction's states keep their lengths | [11](../docs/11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single), [24](../docs/24-motion/evidence/states.md#the-state-clock-is-a-single) |
| M4 | Which streams a light's jitter draws from: the game takes the alpha, blue, green and range from the light emitters' module-wide state and the red from the bursts' | all five from a state the instance keeps for its lights, in the game's order: the game's two are stepped by every light and every burst in the process, which no one instance can follow. The pace is the game's: every tick while the effect is drawn, every 100 ms while it is not | [11](../docs/11-effects/evidence/lights.md#a-lights-jitter-is-five-draws-an-update), [11](../docs/11-effects/evidence/particles.md#the-generator) |
| M4 | Which draws the game's generator makes, now that the generator itself is read: its thirteen states are module-wide and a burst's spawn draws are not reproducible from an instance | the game's own shift register, but seeded per burst so a redrawn frame gives the same particles | [11](../docs/11-effects/evidence/particles.md#the-generator) |
| M5 | The curve Direct3D Sound's own mixer pans on between the middle and either side, which is in no file of the game's: every buffer asks for plain stereo panning (`DS3DALG_NO_VIRTUALIZATION`), which Microsoft documents as one speaker alone at 90° and blind to height | the sine of the bearing in the listener's level plane, the camera's front and top | [11](../docs/11-effects/evidence/sounds.md#how-a-sound-is-heard) |
| M14 | How many tracks the install's `winmm.dll` reports for its `MUSIC` files | the highest `TrackNN.ogg` present; a track with no file is not audio | [34](../docs/34-progression/evidence/sound.md#music-the-cds-tracks) |
| M14 | How `CD_VOLUME` and `SFX_VOLUME`, each a share of a mixer control, become loudness | a volume is the share of the wave's height that is heard, half of it 6 dB down, the music's and the sounds' alike | [34](../docs/34-progression/evidence/sound.md#music-the-cds-tracks) |

### Scripts and the AI

| milestone | what the game has | stand-in | see |
|---|---|---|---|
| M6 | A `BOOL` default that is neither `TRUE` nor `FALSE`: the loader reports it and leaves the value's four bytes as the allocator gave them (`ai.dll:0x10013938`) | 0; no shipped declaration is a `BOOL` | [15](../docs/15-behaviour/evidence/scripts.md#how-a-default-becomes-a-value) |
| M6 | A formula the parse refuses, or whose postfix leaves the evaluator short of an operand or with more than one value: an arm short of an operand takes what its locals last held, and a run that does not end on one value leaves the statement's destination the local its caller never had written (`ai.dll:0x10015d1e`, `0x10016025`, `0x1001235f`) | the formula is refused as its script loads, and the script with it; every shipped formula parses and ends on one value | [15](../docs/15-behaviour/evidence/scripts.md#the-parser-a-shunting-yard-and-four-functions) |
| M6 | Function 18's ring of recent sites is stamped with `timeGetTime`, real time, and each lets go 60,000 ms after (`ai.dll:0x1000fb60`); the clan areal map's snapshot it keeps its sites off buildings by is at most 5.9 s old | game time; the buildings as they stand | [15](../docs/15-behaviour/evidence/functions.md#function-18-puts-a-building-site-on-a-spiral-about-the-base) |
| M6 | What a node naming a variable, operand, formula or handler that does not exist reads | the node does nothing; a switch to no handler ends the run; a run stops after a million nodes | [15](../docs/15-behaviour/evidence/functions.md#how-a-handler-runs) |
| M8 | The behaviour's two random sources: `Behavior.dll`'s own `rand()`, never seeded and stepped from 66 places (`0x1004ce3c`), and a pair of 16-bit words started from the processor's clock (`0x10066bfc`, `0x10014524`) | a 32-bit xorshift | [31](../docs/31-packages/evidence/orders.md#what-each-package-does) |
| M14 | How long a mission's load goes on once the clans' `Init` has started their distributors' clocks (`ai.dll:0x10001af9`): all of it, and the briefing after it, is the first distribution step's `dt` | 1 s, and the briefing | [23](../docs/23-economy/evidence/power.md#how-often-and-where-it-settles) |
| M14 | The walker's random source, `Behavior.dll`'s `rand()`, which scales each link's cost and places a corner of a walk round a sub-areal that finds no depth inside it (`0x10041e85`) | a 32-bit xorshift the play keeps | [24](../docs/24-motion/evidence/routes.md#the-global-path) |
| M14 | What the AI's design pick draws on: `ai.dll`'s `rand()` plus the millisecond clock | one stream a clan; the distribution is the game's, one index in spread + 1 each | [15](../docs/15-behaviour/evidence/designs.md#function-69-sets-how-sloppy-the-ais-design-pick-is) |
| M18 | The one float `SELECT_BEST_RANGE` scores, the design record's `+0x11c`, which the store's own fill never writes; the other five arms are read | it scores every design 0, so the ranking keeps the store's order. No shipped raise passes `SELECT_BEST_RANGE`: the corpus's 108 are 65 `SELECT_BEST_COMBAT`, 42 `SELECT_FASTEST` and one `SELECT_SMALLEST` | [15](../docs/15-behaviour/evidence/designs.md#what-each-select_-scores) |

## Departures

A departure is where the engine does something the game is read *not* to do,
for comfort. Each is marked in the code as `// DEPARTURE: docs/NN#section`,
has a row here, and a switch that restores the game's behaviour.

- [Units and buildings](#units-and-buildings)
- [The HUD, the views and the keys](#the-hud-the-views-and-the-keys)
- [Winning, and the menus](#winning-and-the-menus)
- [Saves and saved designs](#saves-and-saved-designs)

### Units and buildings

| what the game does | what the engine does | switch | see |
|---|---|---|---|
| A building's guns fire on whatever its fire control traces, however far below its turret the target stands, so a bunker's lobbed flames reach a unit at its door or inside it | a building's guns hold their fire on a target lower than its turret's pitch channel lets its sight look — −15° on the Small Bunker's, about 40 m out from it — while its turret keeps tracing it | `--fire-below` | [29](../docs/29-weapons/evidence/ai-fire.md#how-the-ai-fires) |
| A capture changes only the unit's clan, SuperAI and areal map, and gives it no order, so a captured bot engages a hostile within 500 on its own | a captured bot is given Standby, and holds until the player orders it or drives it, the take emptying that order as it empties any | `--capture-idle` | [27](../docs/27-ownership/evidence.md#a-neutral-unit-is-taken-by-the-hero) |
| A lode nobody has found shows its plume from the moment the mission loads | it shows once it is found | none | [32](../docs/32-builder/evidence.md#a-mine-must-stand-on-a-lode) |
| A building being placed is drawn through the ground, its footings and the buried rooms its portals name with it | what of it lies under its ground plan's ring, where the ground will meet it, is not drawn | none | [32](../docs/32-builder/evidence.md#the-model-under-the-cursor) |
| On a computer on for over 3.1 days a state step of 10 ms, a laser's among them, ends where it began, and the tick that plays it never ends | with `--uptime` of so long, such a step takes the least its clock can move by | none: the game's is a hang | [24](../docs/24-motion/evidence/states.md#the-state-clock-is-a-single) |

### The HUD, the views and the keys

| what the game does | what the engine does | switch | see |
|---|---|---|---|
| Losing an HQ whose command view stands on the player's own telepresence in it leaves the stack's front naming a record already freed, no unit driven and the dead HQ's camera drawn until Esc; and a right click that drops the selection in a command view drops the unit or building the frame's tests ask, so a view whose HQ or bunker has only lost its turret stays | both places of a lost HQ are rolled back, to the view below, and a view is asked whether anything is selected or not | none: there is nothing left to drive or to see | [39](../docs/39-boarding/evidence.md#what-the-frame-rolls-back) |
| The HUD's 640 × 480 layout and the outcome panel scale by the screen's width over 640 across and its height over 480 down, so on a wide screen they stretch | the layout scales by the height alone and each element keeps its pin to the screen's edges: the panels in the bottom corners, the weapons at the top right, the radar at the bottom middle, the reticle and the wingman menu's rows in the middle; the warbot designer keeps its shape centred, over a black ground across the window | `--stretch-hud` | [35](../docs/35-hud/evidence/cockpit.md#how-the-radar-draws) |
| By default the arrows walk, Page Up and Page Down climb and sink, and F, A and R are the friend, the auto-driver and the repair; the cruise speed and the turret lock are on the keypad alone, and the quick save and load on F7 and F8, which are the music's on a Mac | W, A, S, D, R and F walk, climb and sink as well as those, with T, Y and G for what they were; and each of the last has a second key that the game binds to nothing: `=`, `-`, Backspace and `/`, X, and K and O. Keys somebody has changed in the game stay as they are | `--game-keys` | [14](../docs/14-controls/evidence.md#the-keys-the-engine-has) |
| *Customize controls* writes the install's `.man` files and tables, with one key for a walk on foot and another aboard, and lets two commands have the same key, in red | the player's keys are `keys.man` in their own data folder; a command has the same key on foot and aboard, and a key is one command's, what had it before being red if it has no other | `--game-keys` leaves the file out | [43](../docs/43-shell.md#customize-controls) |
| F1 opens the help screen on the page it was last on, the mission's at first, with a message in the box saying to press it to see more | with a message in the box it opens the message history, at its end | none | [35](../docs/35-hud/evidence/screens.md#the-help-screen) |
| Esc is taken for a wingman menu left open into a command view or a building's screen, where it does nothing, and so does not lead out | the menu is passed over there | none | [31](../docs/31-packages/evidence/orders.md#the-wingman-menu-from-first-person) |
| Switched away from, a mission goes on unseen, about ten passes a second | it stands still, its briefing and its sounds with it, and goes on from there once the window has the keyboard back | `--run-on` | [14](../docs/14-controls/evidence.md#leaving-the-window-lets-every-key-up) |

### Winning, and the menus

| what the game does | what the engine does | switch | see |
|---|---|---|---|
| A won mission stays in the player's hands under its panel until Esc, and a failure after the win replaces it | what the player holds comes up, no key or mouse is taken but Esc and the quick load, and the win stands | `--play-on` | [34](../docs/34-progression/evidence/objectives.md#after-the-outcome) |
| The menus come back on the row of the mission just played, whatever came of it | after a campaign's mission is won they come back on the next one's row, and after its last on the next campaign's | `--same-row` | [34](../docs/34-progression/evidence/objectives.md#the-two-branches-and-what-leads-to-the-next-mission) |
| The *Video options* have eight rows and none for a window, which the ini alone asks for | a ninth under them switches fullscreen, and the page's icons stand a row lower | none: the eight stand where they did | [43](../docs/43-shell.md#the-video-options) |
| A win is written to the install's `MISSIONS/dispatcher.ini`, and the menus open by it | both are done with a file of that name in the player's own data folder, and the install's is not read | `--save-to-game` | [43](../docs/43-shell.md#which-missions-are-open) |

### Saves and saved designs

| what the game does | what the engine does | switch | see |
|---|---|---|---|
| A save slot never used is named *empty*, which a name typed into it starts with | it opens blank, and a save given no name takes its mission's | none | [39](../docs/39-boarding/evidence.md#the-game-menu) |
| The menus' *Load game* lists each save by its name alone | its mission's name comes after it | none | [43](../docs/43-shell.md#load-game) |
| A load clears every behaviour's task stack and gives the unit's orders again from the start, and a builder's build, its construction sphere and an upgrade not at all | every unit goes on with its tasks as they stood when it was saved, those three half done among them | none: the engine's saves are not the game's | [17](../docs/17-saves/evidence.md#the-engines-own-saves) |
| Save writes a design into the game's own `units/<name>.dat` | save writes `<name>.dat` to `openparkan/units` in the player's own data folder, as an install need not be writable; load lists that folder as well as `units/` | `--save-to-game` | [37](../docs/37-designer/evidence.md#the-buttons) |
