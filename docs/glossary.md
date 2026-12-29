# Glossary

Words these pages use in a sense of their own. The number after an entry is the page that explains it.
Where the evidence, the ledger or the game uses another word for the same thing, that word follows in
*italics*.

## The land and the sky

- **Areal** — a patch of land in the map the AI finds its way by. The whole ground is divided into
  them ([08](08-arealmap.md)).
- **Sub-areal** — what is left of an areal once a tree, a stone or a building is cut out of it.
- **Hole** — the outline of a building, a tree or a stone, cut out of the ground a route may use.
- **Lode** — a deposit of ore that a mine can dig ([23](23-economy/)).
- **Plume** — the tall column of light and smoke over a lode ([32](32-builder/)).
- **Ground plan** (`.bas`) — the outlines of a building on the land ([03](03-terrain/building-sites.md)).
- **Footing** (*basement*) — the band of grey stone between a building and the land round it.
- **Start flag** — a mission's mark on a building that keeps it at the height its file gives.
- **Microtexture** — the fine second texture laid over the ground.
- **Scene colour** — the colour a mission's sky sets as the darkest a lit surface can be ([10](10-sky/)).
- **Keyframe** — one moment in a sky's timetable.
- **Nebula** — the picture behind the coloured dome of the sky, seen where the dome is transparent.

## Buildings

- **Hall way** — the network of points and links inside a building that the AI's units follow
  ([24](24-motion/routes.md)).
- **Exit** — a point of a hall way that joins it to the ground outside.
- **Portal** — a flat panel across a doorway, or a sign, that names the room beyond it
  ([24](24-motion/rooms.md#what-a-doorway-shows)).
- **Place** — a point of a hall way where something happens to whoever stands there ([27](27-ownership/)).
- **Control pod** — the pad inside a building that captures it for whoever stands on it until it has
  opened ([24](24-motion/buildings.md#the-pod-and-its-canopy)).
- **Canopy** — the ring of green glass that comes down round a unit on a pod.
- **Dock** — a place that charges, repairs and reloads its clan's and its allies' units.
- **Construction dome** (*construction sphere*) — the sphere round a building that is going up or being
  upgraded. It is cleared first, and then kills what is inside ([32](32-builder/)).
- **Scheme** — the list of a building's sizes, from the first one put up to the largest.
- **Shell** — the pieces of a dead building that stay standing ([26](26-damage/)).
- **Efficiency** — a building's number, 1 to 7, that multiplies how fast it digs, builds and researches.

## Machines

- **Chassis, turret, gun** — the three layers a robot is built from. Each is an object of its own,
  hung on the one before ([28](28-chassis/), [30](30-turrets/), [29](29-weapons/)).
- **Slot** — a place on a chassis or a turret where a part can be fitted. In the evidence it also
  means a numbered function of an interface.
- **Socket** (*hanger* on the game's stat panel) — the place where a turret or a gun is hung. Its label
  says which parts it takes.
- **Basic part** (*`_df`*) — the version of a part the warbot constructor fits by itself.
- **Design** — the plan of a warbot, made in the constructor or shipped with the game
  ([38](38-designs/)). A **project** is one of the last five, kept at hand.
- **Role** (*Type*) — warbot, transport, builder, command center or hero. The turret sets it.
- **Size class** — 1 tiny, 2 small, 3 medium, 4 large. It decides, among other things, which doors and
  passages let a unit through.
- **Payload** — the weight a chassis can carry besides its own body.
- **Running gear** — the legs, wheels or tracks of a machine.
- **Detection shield** — the part that makes a machine harder to find. **Camouflage** is one of its
  modes ([25](25-sensors/)).
- **Trace** — a turret following a target by itself, always pointing at one piece of it.
- **Turret lock** — the setting that brings a driven machine's hull round under its turned turret.

## Models and their files

- **Node** — one rigid piece of a model, with its own hit points ([07](07-objects/meshes.md)).
- **Root** — the piece all the others hang from. Losing it kills a unit.
- **Level of detail** — a version of a model or an effect made to be seen from one distance. **Level 0**
  is the most detailed; shots and collisions use it whatever is drawn.
- **Batch** — a group of a model's triangles that wear one material. (On the factory screen it means
  making the same design again and again.)
- **Material** — the record that says how a surface takes light: colours, glow and textures.
- **Track** (of a material) — a list of looks with times, played as a film, or one still look picked by
  whoever draws it.
- **Sign** — a clan's emblem, painted on its robots and buildings.
- **Surface id** — the number in a material that says what kind of ground it is, and what dust it raises.
- **Control point** — a named spot on a model where something is attached: a gun, a wheel, an effect.
- **Controller** (`.ctl`) — the file that says how an object moves and what its parts do
  ([13](13-control/)).
- **Channel** — a piece of a model that a controller moves by itself, with the frames it plays.
- **Action list** (*section-5 group*) — the actions a controller runs in order on some occasion. The
  **load group** is the one run as the thing appears.
- **Catalogue** (`objects.rlb`) — the list that says which files each part or object is made of.
- **Emitter** — one part of an effect, which throws out one kind of thing ([11](11-effects/)).

## Moving

- **State** — a short piece of a machine's animation, with the speeds, turns and parts it fits
  ([24](24-motion/states.md)). An **anchor** is a state a machine can choose to go to; the others only
  lead between anchors.
- **Step** — the stretch by which a machine's own clock advances. Its speed, turning and movement are
  worked out once in each.
- **Engine factor** — the number a state gives that multiplies what the engine draws.
- **Righting** — turning the hull back toward upright, or toward the slope of the ground.
- **Agent's sphere** — the sphere round a whole machine and every part hung on it. Its radius is what
  the machine is held off the ground by.
- **Node sphere** — the tighter sphere round a unit's outer pieces. It is what collisions push.
- **Contact point** — a point of a foot, a wheel or a track that finds its own ground.
- **Held face** — the piece of ground a machine stood on in the last frame, where the search for the
  next begins.
- **Movement point** — a place on a machine's way, with the time the machine should be there
  ([24](24-motion/driving.md)).
- **Booking** — a unit's hold on a point of a bridge or a building, which keeps others of its clan
  waiting until it has passed.

## Fighting

- **Round** (*in weapons*) — whatever a gun sends out: a bullet, a rocket, plasma, a beam.
- **Stroke** — one movement of a gun's barrel; the round leaves halfway through. The **interval** is the
  wait after it.
- **Capacitor** — the energy a gun keeps ready.
- **Clip** — a fitted part that holds ammunition. A **magazine** is what the gun itself holds.
- **Seeker** — the part of a guided round that sees the target. The **lock** is the time a target must
  stay in range and in front before a guided gun fires.
- **Direct hit, blast** — damage to the one piece struck, and damage to every piece within a radius
  ([26](26-damage/hits.md)).
- **Sector** — one of a shield's six sides, each with a charge of its own.
- **Bubble** — the sphere a shield stands on, where shots stop.
- **Burning** (*critical*) — what an object does under a fifth of its hit points: it loses more every
  second.
- **Score, bar** — the number the AI gives a shot, and the one it must be over before the AI fires.
  **Free fire** is firing on a timer, whatever the aim ([29](29-weapons/ai-fire.md)).
- **Contact** — a unit or a building that a radar has found.

## Clans and orders

- **Clan** — a side in a mission. Units, buildings and research belong to one.
- **CPU** (*mind*) — what every robot of a clan takes one of. A mission gives a clan 2 to 17, and with
  none free no robot is made ([23](23-economy/)).
- **Holder** — a mine or a warehouse, the buildings that give ore to the rest.
- **Base radius** — how far a clan's base reaches. It only grows.
- **Order** (*package*) — what a unit is asked to do. A **task** is what it then does about it, step by
  step ([31](31-packages/)).
- **Wingman** — a unit of the player's clan on the radar of the machine the player is driving.
- **Refit** — going to a dock and waiting there until full.
- **Escape** — the task that takes a unit off a building into the open.
- **Vacant unit** — a neutral clan's unit, which the hero can take.
- **Problem** — something a clan's AI wants dealt with. Its **weight** is how pressing it is
  ([15](15-behaviour/)).
- **Handler** — a named piece of a script that the game runs on some occasion.
- **Set aside** (*reserved*) — of a unit: no problem may take it until the script frees it.
- **Route** — an order to go through places in turn. In a script it is also an outline on the map that
  tells whether a unit is inside ([34](34-progression/objectives.md)).
- **Relation** — what one clan is to another: hostile, neutral or allied. The **attitude** is the number
  behind it.

## The player's view

- **Mode** — a way of playing: on foot, in a warbot, over a base, in a building's screen. The game keeps
  them in a pile, and Esc takes the top one off ([39](39-boarding/)).
- **Command view** — the camera over a bunker or a mobile command center, with the commander's panel
  ([40](40-command-mode/)).
- **Auto-driver** — the setting that shares a boarded robot between the player and the AI, in three
  steps: Manual, Gunner, Automatic.
- **Outer camera** — the view from behind the machine ([30](30-turrets/)).
- **Free look** — turning the view alone, while the machine keeps its heading.
- **Pick mode** — what the game is waiting for the player to point at.
- **Band** — the rectangle drawn with the left button held ([42](42-selection/)).
- **Stop** (*waypoint*) — one place of the camera in a briefing. A **way** (*edge*) leads to the next
  ([21](21-briefing/)).
- **Theme, variation** — the looping background sound of a mission, and the short sounds played over it.

## The program

- **Takt** — one run of something the game does over and over. The world has a takt a frame; a clan's
  AI, a turret and a gun have takts of their own, at their own pace.
- **Message** — what the game's objects send each other. Message 1 is *a frame has begun*.
- **Interface** — a numbered set of functions an object can be asked for.
- **Component** — one entry in a controller's list of parts, such as a gun, a radar or a wheel.
- **Wizard** — the module, `Wizard.dll`, that steers a machine the AI drives.
- **Uptime** — how long the computer has been on. Several of the game's clocks are kept in it, and
  grow coarser with it ([24](24-motion/states.md#speed-and-the-computers-uptime)).

## This project

- **The install** — a copy of the game as shipped. Claims are checked against all of its files.
- **Stand-in** — a place where the engine had to choose, because the game's behaviour was not known
  ([STAND-INS.md](../engine/STAND-INS.md)).
- **Departure** — a place where the engine does something else than the game on purpose.
- **Round** — a batch of open questions researched together ([rounds.md](rounds.md)).
- **Control** — in the evidence, a search repeated where the thing is known to be, to show that the
  search works.
- ***Read*, *measured*, *seen*, *derived*, *guess*** — how a claim in the evidence is known
  ([WRITING.md](WRITING.md#evidence)).
