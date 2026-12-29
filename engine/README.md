# engine

A Rust engine for *Parkan: Iron Strategy* that reads the game's own install.
Its first target, Phase One — load Mission 01, *Line of Fire*, put the hero at
its start, and walk, look and shoot in first person — is in. It now plays the
training campaign and *Tricky Tellus*, in the cockpit and from the
commander's map.

## Campaign missions

The game ships twenty campaign missions over six campaigns. The first two, the
training campaign and *Tricky Tellus*, are *Playable*, and they are what the
alphas are for. A mission *In testing* loads, briefs and runs in the engine
as those do, but is not promised: it may not be possible to win. The figure
beside both is how much of what that mission asks for is in. *Untested by a
person* means nobody has played it through here. A test brings each of those six
to its win with the hero kept alive, so nothing on the way there is missing from
the engine, and how hard they are is not known
([34-progression](../docs/34-progression.md)).

| campaign | mission | done | status |
|---|---|---|---|
| **C00** *Tara. The Home Base* | M01 *Line of Fire* | 90% | Playable |
| | M02 *The Constructor* | 80% | Playable |
| | M03 *The Field Base* | 70% | Playable |
| | M04 *Teleport* | 60% | Playable |
| **C01** *Tricky Tellus* | M01 *The Prologue* | 30% | Playable |
| | M02 *The Arrival* | 30% | Playable |
| | M03 *Outflanking Maneuver* | 30% | Playable |
| | M04 *Unstable Equilibrium* | 30% | Playable |
| **C02** *The Alari Gorge* | M01 *The Iron Monster* | 30% | In testing |
| | M02 *Ballen's Crossing* | 30% | In testing |
| | M03 *The Lost Key* | 30% | In testing |
| | M04 *The Last Bastion* | 30% | In testing |
| **C03** *The Flame of Logy* | M01 *The Silver Eye* | 30% | In testing |
| | M02 *The Convoy* | 30% | In testing |
| | M03 *Interception* | — | Untested by a person; a test wins it, and loses it as its script has it |
| | M04 *Foggy Island* | — | Untested by a person; a test wins it |
| **C04** *The Labyrinths of Timango* | M01 *Brute Force* | — | Untested by a person; a test wins it at each level |
| | M02 *The Dead City* | — | Untested by a person; a test wins it |
| **C05** *The Black Tower of Laks* | M01 *The Last Gate* | — | Untested by a person; a test wins it, and loses it as its script has it |
| | M02 *The Epilogue* | — | Untested by a person; its briefing, which is all of it, plays to its end |

Campaign and mission titles are the game's own, out of each campaign's
`descr` and each mission's `data.tma`; `uv run openparkan missions` lists
them from the install.

## Milestones

Milestones **M0** to **M20** are in, each with the stand-ins listed below.
**M0** to **M2**:

- the workspace;
- the NRes, mission, `Texm`, `Material.lib`, wear, `Land.msh`, object mesh,
  `objects.rlb`, `.dat`, controller (`.ctl`), input table (`.tbl`), control
  point (`.cpt`), damage table (`.ndp`), explosion (`.exp`), effect (`FXID`),
  atmosphere (`sky.ske`), RsLi archive and game font (`gamefont.rlb`), behaviour
  script (`.scr`), formula (`.fml`) and variable table (`varset.var`) readers;
- the golden cross-check;
- a window over Mission 01.

The ground is drawn as the game's cell draw has it (docs/03): each face's
material, its texture one turn in 170 to 256 world units, under the
microtexture `Land2.wea` names for it, one turn in 20 and doubled; a face's
second material over the first on the vertices' alpha; and the file's own mip
levels. Every placed object is drawn from its assembly:

- each part is mounted on its host's socket;
- each node sits at its rest pose;
- level 0 is drawn; a node's fifth slot, its cockpit, only in the hero's own view;
- materials draw in the blend mode their flags byte names, two-sided, each
  batch's UVs over 1024 into its entry's cell of the texture, and a material
  whose track has more than one key plays it: the cell and texture step with
  the keys and the masked colours glide.

**M3.** The window opens in the hero's cockpit on Mission 01:

- `parkan-sim` plays the chassis controller's states on their own clock. The
  live limits and the velocity and pending-turn integrators run once a state
  step. The body moves by its velocity, held inside the state's box, or by the
  animation's root stride. Only an anchor plans, and a state applies only to
  its request code.
- The planner scales the file's transition costs as the loader does, so the
  run cycle keeps running forward.
- The ground contact holds the body: a state without bit `0x4` is only lifted
  onto the ground; one with it falls under gravity 10 until a foot lands. It runs once a
  frame, after the collision pass and its push, and the body and each contact point walk
  from the face they held to the point under them before either searches (docs/24, "Finding
  the ground"). The
  map edge clamps the body inside the world box and pushes it back from the
  last 80 m.
- `hero.tbl` drives it through the game's mouse filter. A strafe key sets the
  angle as it goes down; the hull takes the turn and the turret's yaw channel
  takes it back. A held ramp row eases the keypad cruise toward full.
- The turret's pitch channel tilts the sight. The eye stands at
  `CameraCenter`, looks along `TargetDirect` with a horizontal field of view
  of 1.3 rad, takes `CameraCenter`'s own vector as up, and shakes with the
  body's jolts. The hero's own view draws its cockpit.

On Tut_1 the hero holding W runs at 14 m/s. Not drawn yet: the hero itself
and its animation, when seen from outside.

**M4.** The hero fights.

- Its turret's four guns keep the game's clock: a four-step barrel stroke,
  then the interval.
- The fire and number keys reach the selected guns. The cannon and the laser
  start selected, and their arms unfold from folded. Each mount blends from
  its rest toward the pitch by its arm's progress, and a gun fires only once
  its arm is out.
- A round leaves its muzzle aimed at what the sight meets (a sight that passes
  no triangle), and flies with the shooter's velocity. Its side speed bleeds
  off, and its range runs out.
- Each frame a round's segment is tested against the ground, the map box and
  every live object's level-0 triangles.
- A hit does the round's `.exp` damage to the node struck, or blasts every
  node in reach, less armour — but no node of the unit that fired the round,
  whose shield still pays for its own blast, and nothing at all once the unit
  that fired it has been deleted (docs/26, "Whose hit it is, and whom it
  spares"). A blast also takes the rounds flying through it, and one whose life
  it ends goes off; a node whose own `.exp` is a blast deals it as a round's
  would (docs/26, "What a blast reaches"). A dead node takes its children with it, and
  node 0 takes the object; a building stays, a shell that can still be shot
  apart.
- On Mission 01 the laser kills a target in two hits of 250.
- Effects play from `effects.rlb`: each emitter inside its window of effect
  time. The turret's flashes hang on the barrel points, timed by the barrel
  channels; rounds carry their tracers, bolts and streams. A strike plays its
  `.exp` by the surface it met, or on a unit by the struck batch's material, a
  round a bubble stopped or a blast took in the air its slot 11, the white stars,
  and a destroyed node plays its own. Sprites, bolts, streams and bursts fade
  as their emitters say, in their materials' blend modes; a bit-8 emitter
  draws over the scene while its effect's tested point is in view.

Not yet: lights, animated textures, and what a dead unit leaves
behind.

**M5.** The sky is the mission's `sky.ske`, interpolated on its clock, which
starts at the file's closing time and plays its sections in turn:

- the **nebula** goes on the dome first, the sheet its `sky.wea` slot 0 names,
  on texture coordinates that are the cap seen from straight above;
- the dome around the camera takes its apex, rings and horizon colours **and
  their alpha**, which is what lets the nebula through: clear overhead at
  night, solid by day, solid at the rim throughout;
- the **clouds**, slot 2, go last of the layers, on the same cap dropped 5000
  below the camera and tiled three times — so they pass in front of a body.
  They are lit, their material wearing slot 18 as its diffuse colour, and
  fogged on a range of their own, 5000 to 11380.7, so the layer shows overhead
  and is the horizon's colour from the cap's third ring out;
- the **stars**, slot 1, are not drawn, because the game does not draw them
  either: it loads the material, lays out their texture coordinates, and never
  names either again;
- the fog runs from the eye to 700 × slot 6, linear in the **squared**
  distance as the game's shade writes it, in the horizon colour of the
  heading, additive materials fogging to black;
- the sun and the moon are up from their start keyframe to their stop, and
  while one is up the sun object's two lights shine: slot 19, lifted by the
  flare gates, and slot 21;
- the **lens flare** is twelve sprites strung from the body's place on screen
  through the centre of it, added over the finished frame, on the tables'
  places, sizes and colours with only their alpha scaled by the gates — the
  first on the 15° cone about the camera the frame is drawn with, the second on
  how high the body stands;
- the **infrared** (N) greens the world as the game's does (docs/10, "What the
  infrared does to a frame"): every lit material and the scene colour, the fog
  and the dome, and each sprite's colour go to seven times their mean as green
  alone, the lens flare is left out, and the HUD stays as it is
  (`--tap 60:SCAN_N`);
- a vertex's lit colour is the game's own shade's (docs/10, "The lit colour
  is the game's own"): the lights on the material's diffuse plus its ambient
  (its self-light), **held up to the scene colour** rather than added to it,
  kneed past 1 with the excess whitening through the specular, and a light's
  highlight on a material that has a specular power — the sun's first light's
  and every effect's light's, and not the counter light's, which the game
  flags against one — the two colours rounded to bytes. Every colour is the
  files' own value and the frame holds stored values, as the game's device
  blends them; the texture's alpha is scaled by the ambient alpha;
- the **weather** runs from its start keyframe to its stop. Snow and rain are a
  thousand points at full intensity, kept in the camera's box from 2 to 50 ahead
  and wrapped round it as it moves, drawn as quads over the finished scene with
  the depth test off, in slot 19's colour held at 80 or above: a snowflake a
  square or a diamond that shrinks with depth, falling at 4, a raindrop a streak
  from where it was a frame ago, falling at 60, its sound as loud as the rain is
  hard. On `CAMPAIGN.03` the snow is the red dust, in the briefing as in the
  cockpit (`--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02
  --skip-briefing --ticks 3600`), and gone while the camera stands in a room
  of a building, as the game leaves it out there. The fifth slots draw after it, so
  a cockpit's own frame hides the dust;
- **lightning** strikes a point anywhere on the map every 6 s and up to 60 more
  by its intensity, standing on the face nearest the map box's floor there, a
  lake's bed and not its sheet: `env_lightning`'s bolt, a streak 600 tall by its block's
  mode, seen through the fog, and its thunder (`--ticks 6 --look 335,689,60,902,788,300` on the same mission
  looks at the first bolt, `--ticks 8` is inside its flash). The flash is the
  effect's own light, (7, 7, 10) over a range of 4000, one of the frame's point
  lights: it lights the ground and the objects by the square of what is left of
  its range, and past their textures' own colours toward white, through the
  lit colour's knee.

Sound plays each effect's sound emitters from `sounds.lib`, WAV and MS ADPCM
through kira, as their effect time passes their trigger. A HUD showed a
crosshair and the guns, until M9 drew the game's own.

The landscape is drawn square by square at the game's level for each: level 1 from three
squares off the eye's, level 0 nearer, through a field under 0.5 and on a square a building's
patch reached ([11](../docs/11-effects.md#bolts-streams-and-fades--read-and-measured)). Not yet:
lightmaps (no Mission 01 mesh has one).

**M6.** The mission moves on, and the hero picks its targets.

- The player clan's `.scr` runs: `Init` once, `Mission` every 2 s, answering
  its route tests, robot counts and message and objective calls. Routes are
  trigger areas that units report into on their takt. Messages voice once
  through a queue from `voices.lib` and show their text; objectives complete
  with the game's own string and voice, and the last primary one wins the
  mission. The mission's theme loops.
- The hero's target list keeps its fitted radar's contacts, drops a dead or
  distant target and picks the nearest hostile, friend or listed object. Tab,
  E, T and the right button pick as `ui_other.man` binds them, and a neutral
  unit makes itself the target once in sensor range.
- A new target reaches the guided guns only. The plasma rifle and the
  missiles hold their fire without a target, out of range or off the barrel,
  count their lock down, and their rounds' seekers steer onto it. Enter
  captures a neutral unit within 20.

On Mission 01 the hero is greeted in route 0, destroying the five targets
completes the first objective and capturing both neutral warbots the second.
Not yet: boarding a captured bot, and the ambient variations.

**M7.** The hero sounds, and meets the world.

- A gun's arm sounds as it is put away, and an effect's loop plays while
  inside its window. Each foot that lands runs its contact's group over the
  ground's condition bytes, which restarts its step effect and sound.
- A building's faces are ground, so the hero walks over a bridge on its deck.
  Every other placed object pushes the hero's swept body sphere off its faces;
  a big tree's leaves let it by.

**M8.** Other units, and what they are told.

- Every other unit is a robot: its machine and turret tick, it is drawn node by
  node, and it is struck where it stands.
- The tilde opens the wingman menu on the friendly warbots on the radar
  (Shift+tilde to pick them by number), a digit gives its row's order, and the
  last one chosen acknowledges.
- A wingman carries its order out. The task the order builds tells its walker
  where to go, the walker cuts that into timed points, and the Wizard follows
  them, writing the machine's velocity and turning its hull; a flyer's points
  keep every axis. Standby holds. Follow me keeps within 20 + 20 of the hero.
  Seek and destroy hunts the nearest hostile warrior, builder or transport and
  roams when there is none; Search and capture and Capture building take a
  building from its pod (M13); Refit walks to a charging station (M14).
  Between orders a unit engages the nearest hostile within 500, and an attack
  circles 50–100 short of its target.
- A wingman's fire control points its turret at the nearest hostile within 500,
  or at what its attack is on, picking every 2 to 3 s. Its turret follows that target
  itself after the unit has lost it, and looks ahead once it is dead, gone or taken back
  (docs/29, "When a turret lets its target go"). Guns fitted as parts of their own are armed, and
  each fires one shot when its AI timer runs out and its score clears the bar,
  or freely while the unit goes, searches or attacks on a building it stands
  on. On Mission 01 both wingmen, sent to seek and destroy, fly to `tut1_e1`
  and destroy it.
- A unit or building takes damage node by node, as read. A node at or below
  half its life (on a part with a damaged model) draws that damaged block, with
  its explosion; at nothing a part is knocked off and falls, drawn, until it
  meets the ground or three seconds pass, then explodes and goes, and its
  children go with it. When the base
  dies every part still standing goes with its explosion, and the unit is
  deleted its controller's `+92` ms later. A hidden node is not drawn, struck,
  collided with or stood on.
- A lake's bed kills. The ground contact reads the rate of what it touches,
  or of a bed whose water lies less than r below the body sphere's centre, and
  every 250 ms or so a unit's nodes each lose the same share of their life.
  On Mission 01's lake the hero dies 0.6 s in; it stops where it died, and the
  mission fails.
- Once a mission is won or lost, play goes on under the outcome panel in the
  HUD's place: a 60% black box with "MISSION COMPLETE !" in the interface's
  menu font, green, over "Press 'Esc' to continue" in its game font, laid out
  on 640 × 480 as read and as a recording of Mission 01's win shows it; a loss
  is red, and adds R to restart and L to load. Esc then leaves, R restarts the
  mission, and L opens the menus' *Load game*.

**M9.** The cockpit's HUD, as `iron3d.dll` draws it on its 640 × 480 layout from
the interface's pages and `ui/compaund.cfg` and `ui/hq.cfg`'s pieces.

- The weapons list at the top right: a row a gun, its key, a lamp by its state
  (black unselected; green, yellow or red by what it reports), its rounds or
  INF, and its name over a bar its charge fills, red, olive or green. A guided
  gun with no target, out of range or off the barrel reads OUT OF RANGE.
- The message box at the top: the newest line, headed by whom it is from, six
  lines at most with "Press F1 to see more", for 20 s; F2 hides it.
- The radar: the target list's contacts in their clan's colours (a flyer a
  cross, a building a bigger square, the target outlined), turning with the
  camera, the view's wedge, north and south, the sweep ring and its ping, the
  range; the altitude over the map's water and the speed in km/h beside it; and
  under it the indicators: repair (G), infrared (N), camouflage (H) and the
  auto-driver's level (Y).
- The target panel at the bottom left and the hero's at the bottom right: the
  unit seen through its panel's camera, each node green whole and red
  destroyed, lit by the unit's own view lights -- two pairs of them, one for each
  time the game attached it -- and held up to the scene colour of the hour; six
  shield sectors for a unit or a building with a fight shield and a deflector;
  its life arc and its battery arc; its name ("TFW-2 Warrior", "Human") and,
  for a wingman, its order; the target's distance, and a square about it in
  the world, easing in from the screen's middle.
- The reticle at the middle.
- The HUD's art, text and outcome panel blend in display space, as the game's
  16-bit surfaces did: a weapon bar reads the recording's (74, 146, 92).

**M10.** The mission opens as the game's does, and the rest of its screens.

- A campaign mission's briefing plays first: the camera flies `briefing.cfg`'s
  waypoints (linear, the cubic Hermite spline with its read tangents, jump
  cuts at black and level orbits), 1.04 rad across and never rolling, while
  each stop's voice plays at once. Over the fade, two black bars leave 75 to
  405 of the 640 × 480 screen, with the mission's title from `descr` and the
  wrapped subtitle. Every object but the hero is paused and the clan scripts
  wait; the sky's clock runs. When the path ends, or Esc skips it, the theme
  starts and the cockpit takes over. On Mission 01 its subtitles change within
  0.35 s of a recording's, and its shots frame what the recording's frame.
- The objectives screen opens as the cockpit first shows and closes 7 s after:
  "Primary objectives" and each objective with its state, centred in the menu
  font over a 60% dim, in place of the HUD. F12 opens and closes it, Esc closes
  it, and the wingman menu waits while it is up.
- M opens the satellite map at the top right in the weapons list's place: the
  mission's minimap tinted `#37ff37` at `MAP_ALPHA`, its frame, the compass and
  the hero's mark; ] and [ make it more or less opaque by 12, with its label for
  a second. The message box's frame now places its pieces as read.
- The parts that move by themselves: each generic device and radar steps its
  channels as `Control.dll`'s item does, so the T-2's rotors turn 7.3 times a
  second, every robot turret's dish once in two seconds, and the M-2f's wings
  and engines swing out above half its top speed.
- Water reflects, the `REFLECTION_SHIFTED` way the install's `Iron_3D.ini`
  picks: each frame after one whose view met a liquid's face, the sky's nebula,
  gradient and clouds, the ground and the objects above the water, then the
  liquid's own faces at a tenth of themselves, are drawn from the eye mirrored
  in the water plane into a 256 texture covering the water's box, clipped half
  a unit below the water. A
  water face shows that texture through the drifting environment bump map,
  times its lit colour; a lake's bed is not drawn from above. With reflections
  off a liquid is its material with its twin's microtexture doubled over it
  (docs/03, "A liquid's microtexture"). The lake is **opaque**, and so is every other
  layer: the ground surface takes a fixed blend mode rather than the layer
  material's flags byte, and the water's surface writes mode 0 outright
  (docs/03, "The ground draws opaque"). The 2624 lava faces whose material
  does ask to be blended draw opaque for the same reason.

With *EMBM* off in the video options it reflects the other way, `REFLECTION`: the
world above the water drawn upside down into the frame, at the screen's own size,
under a tenth of the liquid and its microtexture doubled over that. That is what
the recordings' machines ran, and what makes their lava bright (docs/03, "Both
modes drawn beside the recordings"). The install's own ini has it on.

Not yet: the view from under the water, which draws only the beds.

**M11.** Mission 02, *The Constructor*: buildings taken and entered, a factory
that builds what the warbot designer draws, and a warbot the hero boards.

- The mission's script is answered: function 52 gives a building's owner, so
  its captures complete only when made. Its briefing's subtitles change within
  0.35 s of a recording's.
- A building's controller gives its doors and its control pod. A unit standing
  on the building is its child: a door opens for a child near it, is open when
  its item stops, lets units through its faces, and closes 5 s after opening
  once free. A building's faces push the units on it too. The pod opens for a
  child in its zone and, when it has opened with the child still there, fires:
  a building of another clan changes owner with "Building is captured" and its
  voice, and for the player's hero a plant opens the factory screen.
- The landscape is cut away inside a building's inner ground-plan ring, from the
  ground queries and the draw; its black doorway and portal quads let a mover
  through, its floors (triangle flag 2) do not push a walker, a push down on a
  unit standing on it is taken whole, and the slope brake is left out on its
  faces, so the hero walks in by the Large Factory's west side door and down its
  ramps and stairs to the pod. Lightmaps light a
  building's lit batches, and each building runs its load group: the Large
  Factory's lamps, screens and chimney smoke, Mission 01's bridge lights. So does
  each tree and stone, and a felled one takes its effects with it: C03 M01's
  burning plant and smoking volcanoes, the prologue's farm lights, the route pointers.
- An effect's point light falls on the landscape as the shade draws it: `system.rlb`'s
  `shade.wea` template, `LIGHT1`, a square about the light's foot clipped to each face in
  range, added in the light's colour over its length before the effects' sprites, its corners
  drawn toward the eye. An explosion's light grows with the explosion; the buildings' lamps
  draw no such disc, as their flag says.
- Every effect's point light lights the vertices in its range, objects' and the landscape's,
  as the shade's own lighter does: its colour times the cosine at the vertex times its three
  terms on the share of its range left, added to the sun's two before the material's diffuse.
  A lamp lights the building it hangs on and nothing else; `mineglow` stands C03 M02's mine
  violet about its drill. A light with a jitter flickers ten times a second.
- The factory screen, laid out as docs/36 reads it, replaces the HUD in view
  mode 5: the Ore and Energy rows, the header and exit, the project box with its
  icons, free minds and turning preview, and the production row. Build and
  batch start `M_Task_Construct`'s budgets (a free bot costs no ore, 1 power and
  its size-table time), and the finished bot appears at the hall way's creation
  vertex, numbered by its clan (LFW-2), escapes, joins its clan's list and
  announces itself.
- The warbot designer, as docs/37 and docs/38 read it: the source and destination
  panels with their tabs, rows, turning previews and part boxes; the project
  view with its prompt, callout and unit box (mass and spare payload, top speed,
  defence, offence, sensor range, red when over); fitting by double click with
  every slot filled from its `_df` part; accept hands the design to the factory.
  The catalogue is the player clan's research tree.
- Enter boards a large bot of the player's clan within 20: the hero leaves the
  world, the bot's own table drives it (R and F climb and sink a flyer), its
  cockpit and camera make the view, and the HUD is the bot's. Esc gets out at
  the first place about it over land, low enough for a flyer, or says "Risk
  area! Landing impossible."

On Mission 02 the factory's pod captures it, the design is built in 60 s, the
hero flies the warbot to the island, gets out and takes the Outpost from its
pod, and the mission is won. A walker goes in by the west side door, the one way the hall
way gives it, as the recording's hero does. Not yet: the chimney smoke is orange
where the recording's is black; the designer's save and load;
the own panel's unit while aboard.

**M12.** Mission 03, *The Field Base*: a base commanded from a bunker.

- A pod's zone is measured as read: a child's bounding-sphere centre within 0.8 of
  the pod node's sphere across the ground, and between the heights of the pod
  node's parent's level-0 box. Every pod of Mission 03 fires for a hero on its
  floor, the Small Generator's too.
- A hit naming a building's node opens the last door filed on that node, whoever
  fired; an area hit carries the node to every building it reaches. Nothing holds
  the door, so it shuts 5 s after opening unless a unit stands near it. A laser
  round on the Small Bunker's door opens it in 3.6 s.
- `mission.cfg`'s `prebuild` designs, from `units\units\prebld\`, go into every
  factory's recent projects at the start, rated, named and priced from the player
  clan's research tree, the last named first: Mission 03's Large Factory offers
  *SWW-X Warrior* and *SSW-X Warrior*.
- Every clan that is not neutral thinks, the enemy's too: an idle unit engages the best
  hostile within 500 and chases it no further than 1,000 from where it stood; a shut-down
  unit neither moves nor fires; a patrol walks a loop of points about its place, building or
  unit, fights inside its radius and drops an attack that strays past its limit. A building
  with guns aims and fires at units, never moving, once its clan is not neutral. The clans'
  scripts run their `Init`, function 15 orders any clan's unit by its logical id and function
  34 counts a clan's units and buildings of one type, so Mission 03's enemy waits shut down
  until the player's fourth warbot, then patrols to the base.
- Taking a bunker from its pod opens command mode (mode 4): the hero is let go where
  it stands, the bunker selected, and the camera placed over the bunker facing north,
  32.7° down, with a field of 1.04 rad. The arrows move it at up to 125 m/s after a
  half-second ramp, PageUp and PageDown climb and sink at half that, and the cursor
  within 6 of a screen edge turns or tilts it at 1.5 rad/s; it coasts to a stop, its
  height is held 36 to 236 over what is below, and each of x and y within 200 of the
  bunker. Z zooms. The world goes on meanwhile. Esc's key-down puts away, one press
  each, the objectives screen, a placement, a message box on screen, an open map and a
  page other than 0, and then leaves: the hero is taken back in the pod.
- The commander panel draws in the cockpit HUD's place, as docs/41 reads it: the Ore
  and Energy rows, the icon column with its lock, its buttons enabled by what the clan
  holds, and the page a button opens. A unit page (battle units, transports, builders)
  shows the selected unit's box (icons, name and status, its rated lines, the drive and
  Explode! buttons), a row a unit with its life, and the order menu the selection is
  offered; a row click selects that unit alone. Standby, Search and capture, Seek and
  destroy, Refit, Transport minerals and Search minerals give their orders at once. The factory page
  draws the selected factory's panel over its rows, and the other building pages a row
  a building, Strategic control moving command mode to a bunker. On Mission 03 the
  builder is offered Build Mine alone of the Build rows. The commander's satellite map
  stands under its title bar and marks the camera in yellow; the message box moves to
  the bottom right.
- A build order walks its builder to the site at full speed. One for anything but a mine, given
  to a builder with under 100 ore, goes by its clan's nearest mine or storage with more than 150
  first, and loads the building's cost there at 100 a second; so on *The third party* the builder
  is back at the mine for every building, and never has two going up. An order given while it
  gets out of the last one's sphere waits until it is out. A building going up counts
  as owned, so its Build row is off the menu from the start. On arrival the scheme's first
  building appears for the builder's clan, on its clan's list at once (function 34
  counts it), the builder pays its ore, going below 0, and is left with no order; the
  building runs its 41 s construction sphere: the sign up for 35 s, sending everyone out
  after the first 5, then the ray and the dome rising, standing up in the sphere, with a
  kill inside every 250 ms, and the ray stopped and the dome played back out a second
  before it is done. A site is tested as `IsPlacementValid` reads it: a way for
  the builder to the site by the walker's own search, inside the map, clear of the other
  buildings' spheres, every hall-way exit on a walkable areal, no basement face steeper
  than acos 0.88 with a builder, and a mine on a found lode within 20. On Mission 03 `tut3_b` puts the
  Small Mine on the lode for 540, left owing 340, and objective 3 completes. A Route's go
  task walks to its place and is over within 30.
- Ore and power move as docs/23 reads them. Every building has its profile's figures, its
  class-26 efficiency and its batteries: its efficiency draws 0.01 and its task's usage a
  second from them every 250 ms or so, and KPD is the efficiency times the share they
  serve. Every 192–255 ms each clan's generators (the bunkers too) top every other
  building's batteries up by the same share of what they lack, and its mines and storages
  give ore, each `min(held, dt × KPD × 1)`, to every building that asks, by the same share
  of what it asks. A mine digs 50 × KPD a second into a total of at most 500 written over
  what it holds, drawing 1 a second; a factory's build takes of its request what arrived,
  asks again, and draws `Use_Power` until its power is in, its ore cost divided by its KPD.
  The Ore row reads the clan's mines and storages over 4,500, the Energy row its power out
  less its batteries' lack over every clan's. On Mission 03, with the generator and the
  bunker taken, the Large Factory waits on ore and builds an *SSW-X* 25 s after the mine
  starts digging, the rows reading 11% and about 90%.
- Transport minerals sends a transport between its clan's nearest mine with a free loading
  place and its nearest storage: it loads 100 a second at the mine's loading place until
  its 2,000 are aboard (a full mine is full again each takt), walks to the storage's
  unloading place, unloads 100 a second while there is room, turned away by a full storage
  steps aside at a quarter of its speed to a point by its mine's first exit and waits there
  until there is more than 0.5, and goes round again; with no mine or storage the task
  ends. It passes over a building still hidden by its construction, and stands while the
  one it heads for runs its sphere (docs/32, "Transporting ore"). Its round moves on its
  unit's 448 to 896 ms takt alone, the ore from the takt after the one that finds its walker
  done (docs/23, "A transport's round"). On Mission 03 it carries
  2,000 from the new mine to the Small Warehouse, and the Ore row reads 56%.
- The cursor picks as docs/42 reads it, in the world through the command camera and on the
  open satellite map: a click selects one of the player's units or buildings (turning an
  open page to its kind), sends the selection to open ground (a Go), attacks another clan's
  unit, captures or guards a building, and a click on the one selected unit opens its page. A
  drag held 0.35 s draws a band that selects the player's units inside it. The software
  cursor shows the pick: `PICK`, `PLACE`, `TARGET`, `GUARD`, `CAPTURE`, `WRONG_PLACE`. Route
  collects places on the map until the right button gives them as a chain of Go orders; Guard
  takes the next click. The right button undoes the most specific thing open.
- A Build row raises the building's full-size ghost under the cursor, drawn flat over the scene
  colour, green on a good site and red on a bad one (a mine needs a found lode within 20), turned 0.05 rad a
  press by `,` and `.`; a click on a good site orders the builder, and the right button or
  Esc puts it away with *"Building was cancelled by user"*.
- The selected units and the unit under the cursor are bracketed in the world in the marking
  rule's colour, the player's named in green, with their class icon and bars. Each lode's
  plume, `env_mineral`, a column of light 350 m tall, stands over it once it is found (the game shows it before
  that too), until a building stands within 80.
- Telepresence: a unit page's three drive buttons take the selected unit over (mode 2) with
  its own cockpit and table while the hero stays in the bunker; Esc goes back to the command
  view with the camera where it was left. At auto-driver level 1 the unit's AI walks it on
  its orders and the player has its turret and guns; at level 2 the AI has it whole.
- The hero walks into Mission 03's buildings by their hall ways (docs/24, "The ways into
  Mission 03's Small Generator and Small Bunker"): from the Small Generator's south exit down
  its ramp and through its sliding door to the pod, which captures it 8.2 s after it steps on,
  and down the Small Bunker's sunk ramp, through its door, to the pod, which opens command
  mode 14.6 s after the ramp's top, as the recording takes 8.5 and 14.2 s.
- The game menu, mode 7: F3, Esc on foot or the column's *Game menu* button open it, and F3,
  Esc or *Resume game* close it. The world is paused under it and drawn from the view it
  opened over, the screen dimmed to 40%, and only the menu is drawn: *Game Menu* over four
  buttons, *Save game* and *Load game* grey in the training campaign. Alt+W, C, B, R and P turn
  the commander's page. A widget carrying a tooltip under a cursor that has rested 250 ms
  shows it in `TOOL_FONT` on pale yellow: the column's buttons, the unit box's, the rows'
  *Strategic control* and *Manual*, the map's *Close*, the factory panel's and the designer's.
  A hit on a bot driven at level 0 is gated as it lands. Once the hero is lost the world is
  seen from a still camera 16 over where it fell.

On Mission 03 the hero takes the Small Generator and the Small Bunker from their pods, the
builder puts the Small Mine on the lode from command mode, the transport carries its ore, the
Large Factory builds four *SSW-X* in batch, and they beat the patrol: the mission is won.

**M13.** Mission 04, *Teleport*: a mobile command centre, research, a small warbot's captures, and the Main Teleport.

- Enter on a neutral unit within 20 m captures it and, where the hero can board it (size
  class 4, its turret alive), boards it at once. Mission 04's *LWC-1 Comm. Center* is taken
  and driven with one Enter from its landing point, and its capture completes the first
  objective through `tut4_pl2` with T04_I02 and T04_H01.
- Enter aboard an HQ unit (its turret's flag `0x8000000`), or in telepresence aboard one,
  opens the HQ's command view (mode 3); Enter aboard any other bot does nothing. The HQ is
  let go to its AI with no order, the take having emptied its list, and stays selected, the hero stays aboard, and the view is
  command mode's: the panel, the map, the picks, the orders, the HQ ordered from its own page.
  The camera is placed on the HQ facing north and rides with it: a metre a frame it pulls back
  along its look to 8 × its record's bound, the radius of its joined box's cylinder (53 m on
  this HQ), each axis snapping onto that
  point within 3 m across and 2 m up and otherwise driven toward it at 125 m/s along the
  world's axes, at least 2.5 over what is below and within the 36–236 band. The arrows and
  PageUp/PageDown do nothing; the cursor at an edge swings the camera round the HQ; Z zooms.
- Esc closes the map, then turns the page back, then returns to the HQ's cockpit with the HQ
  taken at auto-driver level 0; Esc again puts the hero down beside it. Telepresence from
  mode 3 comes back to it with the camera placed on the HQ and pulled out again. A unit box of
  the HQ type shows Strategic control, which opens that HQ's view from a bunker's or another
  HQ's. The hero button rolls the stack back a mode at a time to the hero on foot. Enter in
  telepresence aboard an HQ puts its view on top, and Esc comes back to the telepresence. A
  unit lost, or its turret's body shot off, rolls back the mode that stands on it, 1, 2 or 3,
  and so does a bunker or a tower destroyed, without its turret, taken or building itself, 4
  or 6.
- Research as docs/16 reads it. Every clan's tree is its `.trf` as state: an item's three
  bits and its stored progress. A research centre runs its queue of order 14s one at a
  time; a task takes a free technology while the centre has one (costing nothing), else
  the item's research energy and ore, with the centre's `FreeResearchTime` as its time.
  Each of the building's takts, every 64 to 127 ms, adds `min(KPD × Use_Ore × dt, ore held)`
  ore, writing 0 over the rest, `KPD × Use_Power × dt` power and dt time, and the item's
  progress grows by the smallest of the three fractions. At 1 − 0.001 the item is
  researched, what it unlocks opens, and every newly open free item is researched at once.
  A captured centre researches from its new clan's tree. The designer's part lists, the
  build rows and a building's price read the tree as it stands. An AI clan's function 41
  marks its store afresh and gives its centre order 16 for the cheapest design it can
  research: on C04 M02 and the two single missions a clan comes to build what it researches.
- The research panel, command mode's page 4 and the screen a player's research centre's
  pod opens (mode 5), as docs/41 reads it: the box with the selected item's name, its
  descendants and its part turning, or *No item selected*; the batch button, which
  cancels everything queued and orders every row; the scroll row; and a row per item open
  to research and priced, `name (code)`, its start or stop button and a bar of its
  progress, red, olive or green. An order goes to the end of the queue of the player's
  standing centre that is not building itself and holds the fewest; a cancel keeps the
  progress. Each pass, a queued item now researched is dropped from its queue and
  reported: *"Research complete... (name)"* from System and `VOICE_RSRCH_COMPLETE`.
- On Mission 04 the Enhanced Research Center's pod captures it and opens its screen with
  the one row, *Large Battle Turret (4L1)*; ordered, it is researched free in 5 s, and
  the Large Flying chassis's turret socket then offers `e_tur_bb_01`.
- A small warbot captures buildings (docs/31, "The capture, tick by tick"). A click on
  another clan's building with only size-1 or size-2 units selected searches that one
  building; Search and capture searches by type over `0x8017365e`, taking the nearest
  foreign, finished building across the ground, a generator at half its distance, never a
  bridge or a main teleport. A flyer lands first at the nearest corner of the building's
  contour (its `.bas` outer ring, or an octagon about its construction sphere) and then walks
  in; a walker walks straight in, to the pod by the exit its search over the areals and the hall
  ways draws, waiting at each door until it is open or its node is gone, and holds on the pod
  until it fires. A search on one building ends there; a search by type walks on from the pod straight into
  the next building, a flyer too, and roams once none is left. A script's `ORDER_ROBOT_CAPTURE` takes the
  one-building path.
- A unit with no order standing on a live building that is not a ruin is given the escape, and
  one that walked into a building along its hall way walks out along it.
- A change of owner says what `0x100a48a0` says: string 5039 and a voice by the old clan when
  the player's clan gains a building (the neutral's for a neutral clan or a word of 1, the
  enemy's for 0, else the plain one), and the plain voice alone when it loses one.
- Both satellite maps mark buildings with their `icons` cell, 20 × 20 about their place, in the
  marking rule's colour, white for the player's own selected building; another clan's
  buildings and units show only while one of the player's machines, its bunkers and towers among
  them, has them on its radar, whose answer holds 750 ms. A selected unit's mark is outlined in
  white with a heading line, its route drawn from it. A lode that has been found is a dark yellow square
  2 × 2 under the marks.

On Mission 04 the helicopter ordered Search and capture from the recording's place takes the
Large Factory 89 to 93 s after the order. It lands at its ring's vertex 9, comes to rest just
inside the ring, walks out of it and in by exit 67, as the recording's does. It takes the
Research Center 72 to 82 s after that, and the icons turn from grey to light blue. The
recording's took 89.5 s and 80.5 s.

- A repeated `mission.cfg` key is kept in the objective list, as the game's loader walks the
  lines by index: Mission 04 lists six objectives, `objective4` twice, and the sixth, which
  nothing completes, holds the win back from the Teleport's capture.
- A repeated `MISSION_COMPLETE` or `MISSION_FAILED` does nothing again; either replaces the
  other.
- A main teleport's in and out places are ticked every 64–128 ms as upright cylinders about
  their vertices, 5 across, 3 up and 2.1 down (3 at an out place). A hero on foot in an in
  place, of the teleport's clan while that clan holds every generator on the map, is put on
  the hall way's `0x10000` vertex in the chamber buried under it, turned as it was; a hero in
  the out place runs the teleport's clan's `Hero_Teleported`, the handler three after
  `Mech_GeneratorFound`, and Mission 04's wins.
- The Main Teleport's pod takes it like any building's, selecting it, and opens no screen. The
  hero climbs its stair from the third exit to the pod, which fires 2 s after.
- The push-out gathers every face in the sphere, a floor too, drops a face another hides from
  the centre, and only then lets a floor or a see-through face by: the pod computer's wall
  standing under the Teleport's pod room floor no longer stops the hero on the stair. A face
  is touched past its first edge alone, a→b, b→c, c→a in turn, at that edge's foot, start or
  end; the hidden faces go from the farthest, each out at once, behind a hider crossed from
  its front, inside it on the plane of its normal's largest axis, an edge within 1e-5 letting
  it in.
- `--at X,Y,YAW,Z` stands the hero on the highest floor at or below Z, as in the chamber, and
  `--pod` stands the hero on a pod room floor that stands higher over its node than 4.

- A driven bot's hull comes round under its turret, and a unit's live limits come from its
  fitted engine, its load and its body's life (docs/30, "The hull follows the turret";
  docs/24, "What sets the live limits"); its ground contact holds it by its parts' sphere's
  radius (M14: about its node sphere's centre).
- A unit the hero's Enter took holds no mind, so Mission 04's factory has the recording's one
  free mind once the hero, the helicopter and the HQ are the player's.

On Mission 04 the hero walks up the Teleport's stair and takes it, under its arc drops into
the chamber, and walks up it to the field: the mission is won. Played as the briefing means
it, one Enter takes the HQ and another opens its command view; the helicopter, sent to search
and capture, takes the Large Factory and the Research Center; the Large Battle Turret is
researched free in 5 s; the Large Factory builds an L-2f with it in 60 s; routed to the HQ, the
flyer is boarded and flown up onto the Teleport's plateau; and the hero takes the Teleport and
goes through, 318 s in.

**M14.** Feedback on Mission 01.

- Backing up mirrors the strafe angle, as `World3D.dll`'s handlers read (docs/24, "From input
  to motion"): a strafe key going down while walking turns the hull ½ × π/2 with the sign of
  the way it walks, so S with A goes back and to the left, 225° clockwise from the heading, and
  S with D back and to the right, 135°, whichever went down first. A walk key under a strafe
  key works the angle out again, W or S let go under one leaves the strafe going at full speed,
  and a walk key let go while the other is held walks the other way. A key row without a ramp
  runs once as its key goes down or comes up, as read (docs/14, "A row that stays down").
- A selected guided gun draws its lock (docs/35, "The guided lock"). While its report is
  locking or locked, its round is one of the 20 with a seeker (frame `+116` of 16), it has
  rounds and its share is not 0, four 9 × 9 corners of `page9` close from the HUD's (30, 30)
  and (630, 450) onto 20 about the projection of the target's origin, each lock after the first
  4 further out. The share is 1 − the lock left ÷ value 9, kept every tick and held once
  locked; the corners' green runs from 205 to 255 with it. `TARGET_ZOOM` beeps past 0.35 s
  since the last beep while locking, and `TARGET_READY` past 0.2 s once locked. The locks draw
  while the satellite map is open too. On Mission 01 the missiles, 60 m off a dummy, lock in
  4 s.
- The wingman panel as the game draws it (docs/31, "The wingman menu from first person"),
  in place of lines of text. Whenever the driven unit has a wingman, with the selector off
  too, a line per wingman stands at (0, 19 i) out of the compound-control pieces: its number
  in a box, a lamp, the unit's two icons in 19-square pieces, and its name, not its path, over
  its life in a 135 bar. A chosen line's lamp is green and its emitter lit; while picking, an
  unchosen line's lamp is yellow; otherwise it is black with its icons' tint halved; unchosen
  names are grey. While ordering, the menu's rows stand 19 apart from (220, 50), each its key
  in a box and its order in a 150 bar, grey when disabled, with no *Orders* strip. On Mission
  01, with both warbots captured, the tilde draws the two lines and the seven rows where the
  recording's stand at 208 s and 228.7 s. The commander's unit rows' icon pieces are 19 wide,
  as read.
- A beam outlives its round (docs/29, "A beam outlives its round"). A round whose flight is
  over, by a hit, the map's edge or its range, stays where it stopped for its controller's `+92`
  ms, and its effects with it; its hit, edge or range group starts, switches or deletes them by
  id. Every laser, taser and builder round restarts its bolt in time mode 1 as it stops, so the
  hero's laser beam stands from the muzzle to the dummy it struck for 0.75 s, fading straight
  from whole to nothing, as the recording's is gone 0.78 s after its round left. The bolt starts
  at the muzzle the gun handed the round's effects, carried with the shooter's node 0, so the
  beam's near end rides with the hero.
- An effect sprite is coloured by its material: the scene colour plus the material's ambient,
  the self-light nearly every effect material carries, times the texture. The laser's grey
  `LASER.0` draws red under `NE_Laser_R`'s ambient and a yellow-white core under `NE_Laser_Y`'s,
  and a bolt's texture runs along the beam, its bright line down the middle.
- The effects draw after the scene into the frame read without sRGB decoding, so they blend in
  display space as the game's device adds to what its surface holds: over Mission 01's lavender
  sky the laser saturates to the recording's pink band and white core. Not yet: near the camera
  the recording's beam looks broader still.
- `--press N` and `--release N` put the `--hold` keys down and let them up after N of the
  `--ticks`: `--skip-briefing --face l_targ.dat,60 --hold SCAN_LMOUSE --press 3900 --release 3904
  --ticks 3920 --screenshot beam.png` draws one shot's beam under the sky of 65 s in.
- The bottom panels' views stand off the unit as it is drawn this frame, its placement between
  its state step's two poses, not where the step will end (docs/35, "The unit in the middle"):
  the hero running holds still in its own panel, its legs moving, where the camera had jumped
  up to 0.26 m a tick with each stride, and the target panel looks along the line between the
  two as they are drawn.
- Z zooms the driven unit's own view (docs/30, "The zoom"): each update its field steps 0.1
  toward 0.2, eleven updates from the hero's 1.3, and back when Z is pressed again, which it
  takes only at an end; every unit of the player's clan keeps its own zoom, and while the view is
  zoomed the mouse filter's multiplier is 0.5 in place of `MOUSE_SENS` × 0.01.
- C turns the outer camera on the driven unit, on foot, aboard a bot or in telepresence (docs/30,
  "The outer camera"). Each press takes it to the next of four places: right near (0.4 rad off
  straight behind, 2.5 r back), right far (0.2, 4.5 r), left far and left near, then back into
  the eye and off. It stands behind the unit's own eye along its heading turned by the angle,
  0.15 r below the eye (0.45 r above on a flyer), looks where the eye looks with a field of 1.3,
  and eases there: each update takes 1.25 × the seconds since the press of the way left, done
  at 0.4 s (0.24 s back into the eye); a press while it moves does nothing. A camera the
  line from the eye meets something on is brought in front of it. The unit is drawn whole from
  it, a boarded bot too, with the HUD over; Z does nothing, and any change of mode turns it off.
  On Mission 01 the hero stands in the four views where the recording's put it.
- A blended batch draws as the game's draw item does (docs/07, "What a blended batch writes"):
  every blend mode but 0 drops the fragments whose 8-bit alpha is 0, as `ALPHAREF` 1 with
  `GREATEREQUAL` does, and writes depth; a batch whose ambient alpha is below 1, or whose
  word carries 8 or `0x100`, is see-through, drawn after the rest without writing depth.
- The see-through batches draw far to near (docs/11, "Effect sprites are drawn far to near"):
  the queue's layer 5 is sorted, each batch by its first vertex's distance from the eye. A
  palm's crown is some two hundred batches, all flagged `0x100`: its nearer leaves
  lie over the ones behind by their order, where they hid them by depth, and their soft edges
  blend with what is behind them. An effect's sprites are filed by their first corner the same
  way, each piece of a dome by its own, and of two at one distance the later filed goes under.
- A beacon light, an effect with header flag 0x400 (docs/11, "A beacon light's glow"), draws
  nothing while its tested point is hidden and, while it is in view, draws every sprite over
  the scene as bit 8 does, so the glow on the bridge's pylons is no longer cut by the faces
  it hangs on.
- The hero's breath is not heard (docs/11, "How a sound is heard"): Mission 01's recording
  has no `H_breath.wav`, so the hero's own turret effects flagged `0x800` play no sound,
  while they update as ever.
- Explosions, shots and steps fade with distance as Direct3D Sound fades them, which the game's
  sound server hands every emitter's sound to (docs/11, "How a sound is heard"): whole within
  the emitter's near distance, then near ÷ distance, 6 dB a doubling where the old straight
  line from near to far lost barely 1 dB by twice the near distance, and nothing past its far
  distance. A one-shot farther than its far distance is not played, and stops once it gets
  there; a loop is stopped where it stands and plays on from there once it is back inside.
  Every update hands a playing sound its emitter's place again, so its gain and pan follow the
  emitter and the eye: the pan is its bearing in the listener's level plane, hard over at 90°
  to either side and blind to height, as the buffers' plain stereo panning is documented.
- A neutral unit Enter captures and the hero does not board answers as an ordered one does
  (docs/27, "A neutral unit is taken by the hero"): its size class picks `_S`, `_B` or the
  plain set of acknowledgements, never the voice given last, queued behind the voices before
  it. On Mission 01 `tut1_mf1` answers plainly and `helic` in the `_S` voice, as the
  recording's pair does; Mission 04's HQ, boarded at once, says nothing.
- The music plays (docs/34, "Music: the CD's tracks"): the CD's tracks, which the install ships
  as `MUSIC/Track02.ogg` to `Track10.ogg`, streamed through kira's Ogg Vorbis decoder. As
  `iron3d.dll`'s CD player drives them, a mission starts a random track, or with a briefing
  stops the CD and plays its `cd_track` looping and starts a random track on the first frame
  after it; 2 s after a track ends another follows, never the one just played and never the
  data track, `rand()` seeded from the clock. `PLAY_CD_MUSIC=0` keeps it silent.
- A machine's ground contact holds its body by the agent's sphere's radius, the parts' header
  spheres joined and held to 7.5 under 20, about the **node sphere's** centre (docs/24,
  "Finding the ground"): every exterior node's level-0 slot's own sphere,
  joined the same way. Getting out of a bot tries its places both node spheres' radii out
  (docs/39, "Leaving"). A landed L-2f's origin stands 9.30 over flat ground, not 10.25, so on
  Mission 02's island it reads altitude 11 by the Outpost, as the recording's does, and lets
  the hero out anywhere on the island's flat ground, where M13's model said "Risk area!"; the
  places stand 13.43 m out, and Mission 04's helicopter rests 3.04 over the ground.
- **A dock charges, repairs and rearms who stands in it** (docs/27, "What a dock gives"): the
  hall-way vertices with a bit of `0x620`, the charging stations. They tick with a main
  teleport's places, as upright cylinders about their vertices — 5 across, 3 up and 2.1 down
  indoors, 10 and 12 and 8.4 at a ground-level one — and hold only an occupant moving at most
  2 m/s, so a dock charges nobody driving through it. Each unit standing in one that belongs to
  the building's clan or an ally gains, a second, a tenth of its full life, its destroyed parts
  restored with the rest, and a tenth of each gun's magazine, rounded down but never less than
  a round, and of its capacitor: full in ten seconds, whatever it is. The 16 dock vertices the
  building models carry stand where the models put them — one indoors in each bunker, tower and
  the large ruin, one indoors and one outside on each factory, one outside on the Outpost and
  three on a generator — and a building put up in play gets its own.
- **A building's deflector turns and sparks** (docs/28, "Every component is stepped", docs/13,
  "A building's load group"). The parts bolted to a building run their own controllers: each of
  the 63 external deflectors goes round once in two seconds on its class-21 component, with the
  blue streaks, the hum and the blue light its load group hangs on it, so the Main Teleport's
  mast turns its vanes and stands blue-violet, as C02 M04's briefing shows it.
- **Every unit runs its own controllers' load groups** (docs/13, "A unit's load groups"): the
  lamps on its hull, its turret's radar light, a flyer's jets, its engine's and its steps'
  sounds, its dust and its damage smoke, which comes on as it turns critical. The dust goes by
  the ground, up on sand and grass and down on stone, and by the unit's speed; a foot that
  lands runs its contact's group, and an animal's shot its spit. Mission 04's HQ stands in its briefing
  with a white lamp under each tube, as the recording shows it.
- **The lamps burn by night** (docs/11, "A lamp burns by night"): as the sun's light passes 1.1
  every lamp on what stands, unit and building, goes out, and as it falls back they burn again.
  The training missions' go out 47.6 s in and C02 M04's 14.3 s in, in their briefings, as both
  recordings show. What is raised by day keeps its own lit until the sun next turns.
- **An effect goes out with its node** (docs/13, the same): a lamp, a spark, a screen or a jet on
  a node that is gone, flying or in any but its first damage stage is not drawn, heard or lit,
  unless its header keeps it there.
- **The buildings go on under a briefing** (docs/21, "The world meanwhile"): the game pauses the
  units alone, so a building's places, doors, guns and takts run while the camera flies, and an
  enemy's powered teleport has its arch's field on. No clan takt runs, and with it no
  distribution of power and ore, and no transport.
- **A place at work glows, and sounds** (docs/13, "A building's load group"): the `f_recharge_*`
  its load group placed over the field stands at time 0 and shows nothing, until the class-25
  item on the place's own node runs its record's action 10, in mode 2, on the word the place's
  byte sends it, and its action 11 lets it fall back. A dock serving someone runs it, a mine's
  or a storage's place with a transport or a builder in it runs its blue one, and a main
  teleport whose clan holds every generator runs its three `f_teleport_on`. It hangs on the
  field's own `Rech_*` control points, whose direction vectors size it — 15 up and 11 across
  over the Outpost's ground-level dock, 20 over a generator's, 5.7 and 5.2 over an indoor one —
  so the red field it draws covers the charging station it stands on, and `f_recharge.wav`
  sounds as its time crosses 0.1 rising, once every 3 s sweep.
- A building's portal quads are not drawn (docs/24, "The doorways are portal quads"). The
  `DEFAULT`, `PORTAL_001` and `PORTAL_004` faces are the openings between its cells, which
  `CBuilding` draws one at a time and reaches the next through, so a drawn one blacks out the
  room the portal exists to show. Dropping them shows the Large Factory's doors from outside,
  the lit rooms through its windows and the next segment from inside, where before every one
  stood behind a black rectangle.
- A round passes them too, as a mover does, so a shot at a door reaches the door: with the
  quad solid a shot at the Large Factory's entrance struck node 1, `o01`, a metre in front of
  the door, and no door with a doorway in front of it could ever be shot open.
- An action-3 effect stands at the centre of its node's level-0 bounding sphere rather than
  at the node's origin (docs/13, "Where an action-3 effect stands"). 68 of the 112 door
  sounds in `fortif.rlb` hang on a node whose origin is more than 10 m from the door, 30.8 m
  on the three factories' side doors, where a door sound carries 5 to 60 m.
- **Every unit is in the collision pass, not the hero alone** (docs/24, "Collision between
  objects"): after its move and ground contact each robot's swept body sphere is run against
  every placed object whose sphere it meets, its own excepted, and it takes the push as the
  machine does. A warbot is held by a building's walls and by its shut doors, and pushed off
  trees, stones and other units, where before it walked through them.
- **A bot built in a factory leaves by its doors** (docs/31, "The escape"). It is made at the
  factory's creation vertex, inside the building, and its walker's place holds that vertex from
  birth (variable `0x801`), so its escape runs out along the hall way. On Mission 02 the Large Factory's bot
  walks north from the creation vertex, waits at the front door until it is open, 2.25 s, and is
  out on the landscape within six seconds of that, going round the factory to open ground; before, the escape's straight line took it
  through the wall and the ground contact put it on the roof.
- **The areals keep an AI unit off a slope** (docs/24, "Ground and slope"). The mode-2 brake
  passes over a velocity the Wizard writes, as read, so a chassis that gets nowhere up a 40
  degree face under the player's keys walks up it under a written velocity; and a warbot
  ordered from below that face of Tut_1 to above it never meets it, since the walkable areals
  hold 85 faces past the cone of 21700 where the others hold 75804 of 150291. Mode 0 — the Large
  Walking Chs, the Tiny Spider and every flyer — ignores slope, as read.
- **An AI unit fires on what its own radar holds** (docs/25, "What the AI does with it"). The
  fire control and the engagement walk the unit's hostile radar list, not the whole map: each
  unit's radar is scanned every 750 ms over its range, and the behaviour may pick only from
  what it returns. Before, a warbot engaged anything hostile within 500 wherever it stood. On
  Mission 01 `tut1_mf1` reaches 350 and `helic` 250 against a `tut1_e1` 474 and 457 away, so
  neither takes it up until it comes nearer. A unit with no radar senses 1 m and picks no
  target of its own, as read. A target an order names is still taken whatever the radar holds,
  and a search still looks over the clan's areal map, which lists without any detection test.
- **A chimney's smoke is black, and the size the recording shows** (docs/07, "How a material
  reaches the device"). An effect sprite took its material's first entry and never played its
  track, so every puff of the Large Factory's plumes drew `fire_smoke`'s first cell, orange.
  A sprite now takes the entry its track is on, from its own start — a stream's particle from
  when it left — so a puff leaves the chimney orange and is on the track's later, black cells a
  quarter of a second on, as the recording's plumes are. A stream's particle walks and grows in
  metres, the frame only turning it: the plume stands 50 m over the chimney and grows from 10
  to 30 m across, against about 29 and 31 measured off the recording, where the control points'
  2.6-long axes had made it 130 and 78. Each particle draws its own far end and size as it
  leaves, within the block's jitter (docs/11, "Bolts, streams and fades"), so a plume billows
  in separate puffs, 50 ± 15 m up a chimney, rather than climbing one smooth cone.
- **A building's ambience hums on** (docs/11, "Type 2 is a sound"). A loop stops when effect
  time leaves its window, and a looping mode's time comes round to 0 at the end of each period,
  below a window that starts at 0.001. The game's effect manager updates on wall time and lands
  in that millisecond about once in a thousand updates; this one steps an exact 1/60 s from 0
  and landed there at every wrap, so Mission 03's four bunkers, three computers, store and
  generator restarted their hum once a second, over and over. The wrap is no longer taken as
  leaving the window.
- **The wingman menu opens across the middle of the window** (docs/35, "How the radar draws").
  Its rows stand at 220 of the game's 640-wide layout, all but centred on the screens the game
  ran on; pinned to the top left with the lines above them they slid off to one side of a wider
  window. They are pinned to the top now, as the message box over them is.
- **A fit in the warbot designer steps to the next slot** (docs/37, "Fitting"). Fitting a gun,
  armour, a system or a clip left the destination panel on the slot just filled, so every part
  after the first took a click on its slot first. The panels step down the tab's own rows
  instead, and the source panel offers what the next slot takes.
- **A building stands on a band of stone** (docs/03, "What a basement face wears"). The
  landscape was cut away under a building's inner `.bas` ring and nothing put in its place,
  so the ground stopped short of the building and the sky showed through the gap. The cut is
  the **outer** ring now, and the band between the two rings is stitched in as the insertion's
  basement faces: layer-1 slot 0 with no second layer, which is every map's foundation
  material — `B_S0`, texture `B_FOUND`, a grey slab, and no shipped face on any of the 33
  maps names that slot. Its UV is laid over the world at 0.066 a unit, tiling every 3.8, and
  its outer edge drops onto the landscape, flush with it on the contour, while its inner edge
  holds the building's own base. The band is ground: a machine walks it, and a round stops on
  it.

Feedback on the first chapter's *The Arrival* and *Outflanking Maneuver*.

- **The hero is struck** (docs/26, "The hit test"). The hero on foot was no target in the
  battle: no round could meet it and no AI unit's fire control could take it, so an enemy that
  had it on its radar aimed at nothing. The battle now keeps the hero as a target numbered after
  the placed objects, as the radar numbers it, posed where the hero stands each tick and alive
  while it is in the world; its lives stay the hero's, lent to the battle for its frame. A round
  it fires never meets it. A node it loses plays its explosion, and losing it fails the mission.
  On *The Arrival* the first patrol takes the hero up in its ground and its rounds reach it.
- **A clan no relation record names stays hostile** (docs/25, "Clan relations"). The loader
  starts every word at 0 and files each record under the clan its name matches, ignoring case;
  a neutral clan's row and every word towards one become 1, and a clan's word towards itself 2.
  The engine had read a missing name as no relation, and *Outflanking Maneuver*'s records name
  every clan but `player`, so its enemy, towers and bunker took the player for no foe. Every
  relation now comes from the loader's words, the behaviour's own test with it: a neutral
  clan's unit takes nothing as hostile and a nature clan's everything, and neither a nature nor
  a neutral clan's unit is a hostile contact.
- **Shields** (docs/26, "Shields"). Every unit and building with a fight shield and a deflector
  carries six sectors, loaded from its controllers with a fitted generator or deflector taking
  its slot's figures, and the sector maximum at the level ratio: `hero11` 1,850 at 0.9,
  `11tin2` 350 at 0.7, *Outflanking Maneuver*'s Small Bunker 11,000 at 0.36. The bubble is a
  unit's agent sphere and a building's construction sphere — the sphere round its ground plan,
  46.7 on a Small Tower where its agent's is 37.8 (docs/26, "A round meets a bubble") — up
  while both devices' nodes live. A round meeting it from outside takes the
  sector its hit's dominant axis names in the unit's frame; a round with more life than the
  sector's strength passes, emptying the sector and losing that much life, and any other stops
  on the bubble, its hit stopped by what the sector holds, the sector paying for it over the
  deflector. A blast crossing the bubble from outside is stopped first and the rest reaches the
  nodes; one inside it, and a shot from inside, meet no shield. Kind 4 hits shields alone. Each
  tick the generator recharges its sectors by what each lacks, at most value 1 a second, and a
  building's shield takes its batteries' level: an unpowered one drains and stops nothing. The
  HUD's six sectors read each sector's fill × the deflector's level and condition, red to green.
- **A shield hit flashes** (docs/26, "What a shield hit draws"). A hit on a sector with strength
  plays the generator's effect — `r_shield_r` on a small warbot, `r_shield_b` on the hero — at
  the bubble's centre, turned toward the hit and sized by its radius, on the next of three
  instances: the camera-facing wave, 2.4 radii across, is the translucent sphere, and two
  type-9 emitters draw hemispheres at the point of impact. A type-9 emitter's `+200` now draws
  its dome, 8 × 3, 16 × 6 or 24 × 9 quads, rather than a quad. The flash is the generator's
  colour whatever the sector holds, as read. Every shield's effect is loaded with the play and with each
  object made in it, so its looks resolve with the rest and the first hit's flash is drawn.
- **A hit pulls a unit in** (docs/31, "A hit pulls a unit in"). Every hit tells its victim who
  fired — a direct hit, every object a blast reaches, a round stopped by or passing a bubble —
  and at its next takt the unit asks for an attack on the firer, through the interrupt gate: an
  animal only while it grazes, never a building or a neutral clan's unit, a task answering more
  than 0.3, a pause of 2 s plus up to 3 between interrupts that the engagement shares, a firer
  that is not of its own clan, and a weapon. No radar or relation is asked. A stopped unit's
  attack keeps within 1,000 of where it stood, a patrol's within its guarded ground's limit, a
  follower's within 2 × radius + 20 of its leader, and an attack an interrupt made switches to a
  nearer firer; a migrating animal's runs 10, 20, 25 or 35 s within its pasture's outer radius
  plus 20, 80 or 100, by where it and the firer stand, and it fires on the firer once a pick of its
  attack finds it within 200.
- **And its neighbours** (docs/31, "The call for help"). At every hit the victim, the hero too,
  calls each warrior of its clan within 400: through the same gate, each goes for the hostile
  warrior, builder or transport nearest where the victim was hit, within 3,000 and whatever its
  own radar holds, and never for a hero. A stopped unit goes with no limit, a patrol and a
  follower within their own circles, a unit that is attacking, sent somewhere or unable to move
  not at all; one with nothing to go for keeps its task, and its gate pauses all the same.
- **An AI unit aims at a part, and its guns wait on one line** (docs/29, "The part the AI
  aims at", "The line every gun waits on"). The fight module picks the heaviest live device of
  its target by class — a deflector 30, a turret 20, a gun 15 — each weighing up to twice as
  much as it is damaged; its turret traces that node's own sphere, its gates measure to it and
  its rounds' seekers steer at it. Its guns fire only while the unit has a clear line from its
  first turret's sphere to that part's, stopped the part's radius short: over the landscape,
  buildings and scenery, past no unit but its own side's, the target and itself left out. A
  gun whose line is blocked spends its wait and looks again a wait later. On C03 M02 the
  raider aims at the Small Bunker's deflector on the roof, where the line clears 423 m off,
  and lands its winged SSM from there; a line to the bunker's box had kept it to 106 m. The
  score's distance is between the two origins, and √3 times the target's speed across that line
  comes off it over the round's own speed, so a gun of slow rounds holds off a target that runs
  round it; its radius is the target's agent sphere's reach from its origin.
- **A lobbed round flies as read** (docs/29, "How the AI fires"). The distance score skips the
  distance for a round whose frame flags carry bit `0x10` (1.1) or 8 (1.0), and has no ramp on
  an animal; *Outflanking Maneuver*'s Small Bunker, whose `bf_f_01` carries 8, had scored
  nothing past 33 m at its speed of 45 and never fired, and now fires on the hero 150 m off. A
  mode-3 round falls at 10 and turns along its flight, leaves along its barrel rather than
  converging on the sight, and a follower mount lifts its gun for the point its turret traces,
  a manual turret's taking no lift. The bunker's guns hang on its turret as parts, with no
  mount to lift them; their shells leave on the lower arc to the point the turret traces, and
  the guns hold their fire past the arc's reach, about 200 m on level ground. A building's guns
  also hold their fire on a target below the lowest its turret's sight looks (a departure,
  below), so the Small Bunker leaves alone a unit within about 40 m of it or on its pod.
- **Animals are units** (docs/34, "The medusas"). A medusa is one part whose controller holds its
  turret and gun, and it had never loaded; it does now, its own controller its turret. Shot by
  the hero from off its pasture on *The Arrival*, a medusa turns on the hero and its acid lands
  about it.

More feedback on the first chapter: armour, docks, turrets, batteries and repair.

- **Armour cuts every hit** (docs/26, "Armour"). Each unit's and building's last class-27
  component, a fitted armour part in its chassis's slot, now covers every node of every part:
  a hit becomes `min(d, linear × d + square × d²)`. It was parsed and never attached. The hero
  and *Outflanking Maneuver*'s `12wel2` wear `i_arm_l_02` (0.624, 0.00014), so the hero's 250
  laser bolt takes 165 off a hull of 224 and the warbot stands after one where it fell before;
  its helicopters' `i_arm_t_df` keeps 85%, and its tower's `i_arm_b_05` 22–30%.
- **A dock tops up the shield** (docs/27, "What a dock gives"). The device manager's value 7 the
  dock adds a tenth a second of is the fight shield's mean sector fill: raised, held to 1 and
  written back, which spreads the rise over the sectors by what each lacks, so a spent sector
  fills fastest. A dock also gives a tenth of a full battery a second.
- **A turret shot off takes its guns and radar** (docs/28, "The order parts load in"; docs/26,
  "Children go with their parent"). A gun part's node 0 is the turret's socket in the game's one
  model, so a socket destroyed, or stepping up a stage, now destroys the node 0 of every part
  hanging on it, and that part's walk takes its other nodes: they explode and go. A gun whose
  node has no life starts no stroke and reports 5, a stroke under way finishing, and a radar
  whose node has no life answers no scan. *Outflanking Maneuver*'s first `12tower`, firing on
  the hero, falls silent the moment its turret goes; a `12wel2` shot through one gun keeps
  firing the other two.
- **A unit spends its battery** (docs/23, "Bots spend power through the same code, priced by
  part"). Every unit with a battery runs its power tick every 250 ± 31 ms: the battery gives
  `min(output × charge × condition × dt, capacity × charge × condition)`, and the draws are
  served in the game's order — the engines (power × speed ÷ top speed × the state's factor),
  then channel 0 (the repair system), then the radar, camera, shields, deflector, detection
  shield and armour at one level, then the turret and guns (what each capacitor lacks) — and the
  battery drains by what they used. The shield recharges at the level its group was served, and
  a gun's capacitor fills only from what is left, where both were served whole before. The hero
  idles at 2.39 a second of its 4,080 and camouflage adds 0.3; walking costs nothing, every
  state of its chassis carrying an engine factor of 0, as read (docs/24). The panels' battery
  arcs show the charge, and the own panel says `VOICE_BATT_LOW` under a fifth.
- **G repairs** (docs/26, "Repair"). The repair system, switched by `CICLS_REPAIRSYS`'s rows,
  asks for its idle 0.1 and 0.04 a point for up to 15 × its node's condition points a second,
  never more than the unit's live nodes lack; what its level leaves past the idle draw buys
  points, handed to the nodes in index order, each filled before the next and a destroyed one
  passed over. The cockpit says `VOICE_REPAIR_SYS_ON` and `_OFF` as the player switches it. On
  Mission 01 the hero at half life heals 92 points in ten seconds, faster as its own node mends.
- **A unit hides, the AI's by itself** (docs/25, "When the AI wears it"). H turns the
  detection shield's camouflage, and the AI turns its own on every 0.96 to 1.9 s its check
  comes round: on while its radar lists a hostile, none within 150 m, and none of its guns
  has fired for 10 s; off otherwise, and as any task starts. On, the shield draws its extra
  power, the three signatures take its cut -- nothing on a MK1, which 178 of the 225 placed
  machines that have one carry -- and the machine is drawn in the material of the ground under
  it, hull, guns and cockpit. A shield its power no longer covers drops it. A unit taken or let
  go keeps its shield as it stands.
- **A driven unit's guns take the player's target** (docs/29, "Guided rounds differ in how
  hard they steer"). The target list is the driven unit's, and its target goes to that unit's
  guided guns, and their gate measures to it; before, the hero's own guns took it, so a bot the
  player drove, *Ballen's Crossing*'s HQ among them, reported every target out of range. A
  gun's gate and a seeker find a target at the own sphere of the node they are handed with it
  (docs/29, "The part the AI aims at") — node 0's for the player's target, the part its fight
  module picked for an AI unit's — and the HQ's winged missiles, 380 m off a tower on the hill,
  clear the crest and bring it down.
- **A deleted unit leaves the scripts' view** (docs/15, "65534 is a destroyed object's
  owner"). Function 52 answers 65534 for a dead unit until it is deleted, its controller's
  `+92` ms later, and `ERROR` after, as no object answers its id; a building's shell answers
  65534 for good. So *The Iron Monster*'s heavy warbot objective, which waits for `ERROR` on
  logical id 22, completes once the warbot is destroyed.
- **The walker's global path** (docs/24, "The global path"). The engine reads each map's
  `Land.map` and links its areals as the game does: only a walkable areal, one whose first flag
  word is set, links to a walkable neighbour, at the distance between their centres + 1, and every
  live building's hall-way exits join the areals under them, a bridge's halves joining each other
  at their flag-4 vertices. A non-flyer's walk is an A\* search over those links, each link's cost
  scaled by 1 + a random share up to 0.7, given up after 2048 nodes. Each step puts a waypoint
  where the line to the goal crosses the shared edge, or 3 in from the nearer end. A goal on no
  walkable areal is refused and the unit holds. A unit on one no link leaves makes for the first
  of 50 random points about it that is walkable, in squares growing from 30 by 3 to 500.
  Roaming, a patrol's points (a flyer's excepted), the escape's rings, a capture's landing
  corners and command mode's valid places all keep to walkable areals too. On *The Iron Monster*
  (C02 M01) the warbots that walked straight into the canyon under the bridge now cross over
  its deck, and a goal on the canyon floor is refused. Follow me takes the first of 77 spots
  about the leader on walkable ground, as read, so wingmen follow the hero over the bridge
  rather than stop at its end, measuring every 5 to 6 s and picking no oftener than every 7 to 9.
- **A walk's points are timed as the game times them** (docs/24, "A leg's points and their times"
  and "A leg inside a building, and its doors"). A leg lasts twice its length over the speeds at
  its two ends, a flyer's cut every 20 m with the turn on the spot before it, and a walker's is one
  point; a unit comes to rest at an exit's approach and at the exit, and stands at a shut door. A
  point passed more than 10 m off plans the walk again, and two running put a unit on a building
  back on its hall way. So Mission 04's helicopter takes the factory 81 to 83 s after its order,
  where the recording's takes 89.5 and the engine's took 54.
- **Trees and stones are cut out of the walkable ground** (docs/24, "A tree or a stone cuts
  the areals it stands on"), and so is the ground under every building, inside its `.bas` outer
  ring. Each tree's and stone's footprint, the lower face of its mesh's
  box turned and scaled as it is placed, is taken out of the walkable areals it covers. An
  areal it cuts in two becomes two nodes of the search, one it lies wholly inside keeps it as
  a hole, and a walk goes round both. A goal inside one is refused, and a unit left idle in one,
  a flyer too, walks out of it. On *Ballen's Crossing* (C02 M02) the laser walker's patrol had run straight at
  `s_stone_07`, and it spent most of a minute climbing the stone and sliding back; it now
  walks round it.
- **Refit walks a bot to a charging station, and a hurt one goes by itself** (docs/27, "What
  sends a bot to a dock"). A refit — the wingman menu's row and the commander's, and
  `ORDER_ROBOT_RELOAD` or `_REPARE` from a script — picks the nearest dock of a live, finished
  building of the unit's own clan or an ally, walks there along that building's hall way, holds
  still in the place while the dock charges, repairs and rearms it, and ends once life, charge
  and ammunition are all at 98%. It failed at its start before, on every map. Which docks a unit
  may use goes by its size class, as `MakeInsideDest` does ("TypedSizes missmached"): a tiny or
  small bot fits through a door and takes whichever dock is nearest, indoors or out; a medium or
  large one only a ground-level dock — a generator's two, an Outpost's or a factory's — and with
  none of those on the map its clan holds, its refit fails at its start as every refit did. A unit that needs service sends itself there with no
  order at all: under half its life or its charge, or more than 80% of its guns under 20% of
  their magazine, the trip goes on top of its task, which standby, shutdown, the escape and a
  capture (above 0.2 life and 0.3 charge) refuse. On Mission 02, *The Constructor*, a large
  warbot of the player's clan told to refit flies to the Outpost's ground-level dock, is full
  three seconds later and walks itself back off the building; hurt below half again, it goes
  back with no order. On Mission 03, *The Field Base*, a small warbot's refit walks it down the
  Small Bunker's ramp to the dock inside, while a large one on the same map passes that dock by
  and takes the Large Factory's ground-level one.
- **A walk into a building goes round it to a door** (docs/24, "A building is a static too"). The
  ground inside a building's ring is cut out of the areals, as the game cuts it, so the walker's one
  search, over the areals and every building's hall way, goes round the building to one of its
  exits, which stand outside the ring. An upper storey's exit joins nothing a walker can cross, so it
  is never taken. The engine used to leave the ring out and go round the walls by a detour of its
  own. A builder sent to take *The Lost Key*'s mine from the pod's own side walks round it, in by
  its western door and down the corridor onto the pod.
- **Q walks straight** (docs/14, "From a row to a command"). No shipped table holds a row for
  Q, so the pilot answers the key itself: it turns the walk forward on and off, and while it is
  on the command is held forward through every input update with no key down. W walks under it
  as it always did and letting W go leaves the walk running; a strafe, a walk back or Q again
  ends it, and so does leaving the window, which lets every key up. It drives a bot the player
  has boarded the same way, its own table's full walk forward being the value held.
- **A builder upgrades a building** (docs/32, "Upgrading a building"). The commander's seven
  Upgrade rows were never offered; they are now, and they work end to end. A row is offered
  when the first selected unit can build and the clan holds a live building of that Type whose
  scheme has another entry above it — a scheme's `.dat` list is its upgrade ladder — and that
  entry's parts are researched whole. Clicking it gives every selected builder
  `ORDER_ROBOT_UPGRADE` (24) on that building by logic id. The builder walks to a point beside
  it, and on arrival the building's own construction sphere starts (order 18, parameter 1:
  `0x309` for 25 s, a second bare, then 8 for 90). Fifty seconds in the old building is taken
  out of the world — its target, solid, doors, pod, places, factory, effects and ore all go —
  and the scheme's next `.dat` is made where it stood, the same clan's, carrying the old one's
  ore and running the sphere an upgrade's new building gets (parameter 2, 4 s); the builder is
  let go when that stops. From its arrival until then it takes no order and nothing hurts it,
  so an upgrade begun is always finished; and the new building answers to the old one's logic
  id. Nothing charges ore for it, as read. On C03 M01
  a builder sent at the captured Small Factory has it standing as a Medium Factory — the one
  building that mission's tree researches — 50 s later, and the row then goes, the Large
  Factory above it being unresearched.
- **A warbot repairs itself while it is scratched** (docs/26, "What the AI does with the
  switch"). Every unit the player does not drive now runs the AI's repair decision on its takt,
  unless that takt sent it to a dock or into an attack: it switches its own repair system on
  while it needs service or its life is under `Decision_RepairOn`, provided its charge is over
  30%, and off once it needs none and its life is over `Decision_RepairOff`, or its charge falls
  under 10%. Starting any task turns it off again. Its power tick then pays for the points, as
  the player's G does. Bots left their repair systems off before, however hurt.

**M15.** The enemy keeps its own clock.

- **Every clan's AI keeps its own clock, and an enemy can attack on a timer** (docs/34,
  "The Convoy's two raids"). The game frame runs SuperAI slot 3 for every clan, not just the
  player's: each takt steps that clan's seconds clock 7 s on and runs its `Problems0`. The
  engine ran `Init` for the other clans and nothing after it, so an enemy that works out of
  its problem handler did nothing at all for the whole mission. It now runs, with the three
  functions those handlers turn on answered — 59 sets a time against the clan's clock, 60 says
  when it has passed, and 71 finds the enemy object of exactly a type with the least strength
  held against it. On C03 M02, *The Convoy*, `c3m2e2`'s timers fire about eight and fifteen
  minutes in and send two warbots with winged SSMs at the player's Small Bunker, one after the
  other, each announcing itself in the player's message box; the second goes on to the
  player's factory. What those raids are worth in a fight is the same engine as any other
  attack order. What the score behind 71 is worth is not: an object's own strength
  (`0x1000fc70`) is read as a formula but not as numbers, so a candidate is scored by how many
  enemy objects stand within the radius, which orders them but does not weigh them.

**M16.** *The Last Bastion*'s energy bridge, crossed and lit as the recording has it; and a
warbot the player drives gets down a factory's ramps.

- **A sprite is as wide as its frame's width axis, not as long as its depth** (docs/11, "A
  control-point frame's axes are depth, width and height"). An action-4 effect hangs on three
  control points and takes their directions as its frame's axes, lengths and all; 47 triples
  in the install name those lengths `_d`, `_w` and `_h`, and 43 of the 51 records built on one
  list them in that order. A type-3, 4 or 9 sprite spans the **second and third** of them —
  the first is the axis its position channel travels — so it can be a rectangle rather than a
  square. It had been sized by the first. On C02 M04, *The Last Bastion*, the two `e_bridge`
  halves hang five `f_brige_ray` each on `RayD/RayW/RayH` triples of 150 × 1.93 × 0.41 m: ten
  sprites 1.9 m across the deck, which had been ten of 150 m, columns of white over half the
  sky from anywhere in the gorge. **M17 supersedes this**: all three axes go into the quad.
- **A contact point's up pass reaches r₂, not r** (docs/24, "A contact's up pass must not
  reach as far as r"). The ground contact's lift is the largest rise over a machine's flag-1
  contacts, whatever its height, and each contact takes the face above it before the one below
  when that face is inside its bound. With the bound at the agent sphere's r, a machine nosing
  over the lip of a ramp was hoisted back up it: on C02 M03, *The Lost Key*, an SWW-X Warrior a
  metre past the Large Factory's door had its two leading wheels on the ramp 2.8 m below and its
  two trailing ones still under the floor they had just left, 2.9 m above, and the max took the
  floor — into the structure over the ramp, where the collision's segment test put the whole
  move back at its start, every tick, at a standing 17.9 m/s. It now drives down to the pod in
  14 s. r₂ is the smaller on 122 of the 148 unit models the campaign places; over 18 captures on
  that mission the AI takes 14 buildings where it took 15, the factory 5 and 15 seconds faster,
  and the Small Bunker is lost for a walker — which stalls there by something else, with no lift
  and no segment stop near it. What a contact's bound really is stays unread.
- **A face flagged `0x20` lets a mover through, as one flagged 4 does** (docs/24, "The cap
  where two halves meet"). All nine bridge pairs the campaign places stand π apart with their
  decks abutting, so each half's far end — six faces facing the span — is in the way of
  anything crossing. Three of the four bridge meshes flag that cap 4; `fr_e_brige` flags it
  `0x20`, the bit its additive `B_A_BRIGE` material carries throughout, and a round passes
  both. The hero had walked 183.8 m of the 185.5 to the join and stopped there, half way over
  the gorge; it now crosses to the far bank. What the game passes it with is not established —
  the collision's own triangle mask is 4 — so this is a stand-in.

**M17.** The bridge's rays sweep its span as the recording has them, and a tower's gun comes
out of the ground.

- **Every component is stepped, not only a device** (docs/28, "Every component is stepped,
  not only a device"). The component factory files each class it builds in the controller's
  timed list, whatever the class is, and the driver serves the list whole, so a class its
  owner never files still turns the channels it names. *Measured*: twelve classes name
  channels and two of them are steered by nothing else — class 26 on nine records and class
  29 on two. They are the three mines' rotors, the Main Teleport's twenty-eight rings,
  `fr_e_brige`'s hub and the Small and Large Towers' gun masts, and none of them moved. A
  building now runs them, and an emplacement runs them as chassis devices so its turret,
  guns, radar and deflector ride the mast they stand on: on C02 M04 the Small Tower's cannon
  rises 10.4 m out of its dome over five seconds instead of sitting buried in it, and *The
  Last Bastion*'s bridge turns its hub a whole revolution every ten seconds, carrying three
  spokes 120° apart at 20 m from the deck's axis.
- **A building whose items play its nodes is drawn node by node.** The scene drew a target
  that way only where it takes damage, each node at its own pose and its own stage, and
  anything else as one model built whole at its placement, so the energy bridge's three arms
  stood still on screen while the rays hung on their own control points swept round without
  them.
- **A sprite is drawn through its frame** (docs/11, "A sprite is drawn through its frame").
  Action 4 builds a *matrix* — the three points' directions as its rows, their centroid as
  the fourth — and the draw scales its columns by the size channel and combines it with the
  basis mode 0 builds from the eye, which reaches it in that frame's own space. So a sprite
  faces the camera inside the frame and comes back out stretched by it. A frame whose axes
  are one length, which is every light and screen in the game, draws the square its size
  channel asks for; the bridge's ray, on a frame 150 m along the span and 1.93 across, is a
  150 m streak from the bank and a 1.93 m flicker down the deck. It had been the flicker from
  everywhere.
- **A sprite's mode turns it, and a type-9 block is a half sphere** (docs/11, "A sprite's
  mode", "Type 9 is a half sphere"; docs/13, "A frame about one direction"). A type-3, 4 or 9
  block's `+4` is the mode its draw switches on: 0 faces the eye in the frame's space, 1 lies
  along the block's direction channel and turns about it, its texture running along its
  length, and 2 is square to that direction whatever the eye — and the size is laid along
  the frame's axes whichever way the sprite is turned. A type-9 block draws the shade's unit
  half sphere through the same matrix, its pole on the sprite's z, from both sides, its
  texture laid on down the pole or whole on every facet by its `+204`. A frame about one
  direction — a control point named three times, an explosion's — is the direction, its
  level perpendicular or the x or y axis where it has no x or no y, and their cross. So the
  generator's ball is a ball, its two halves hung and standing; a building's lamp is a dome
  on a flat face; the construction sphere is tiled, and its sign's and ray's rings lie level;
  a cannon's flash is a flame along the barrel; `mineglow`'s caps no longer stand over the
  mine's platform. The engine had guessed a streak from unequal sizes, faced everything else
  to the camera, and stood every dome on its frame's first axis. **A burst's particle** (docs/11,
  "How a burst's particle is turned") is the same sprite where its block's `+4` is not 1, and a
  streak along the way it went since its last draw where it is: a hit's sparks fly apart, each
  along its own way, where they had all lain along the effect's first axis.

**M18.** The enemy plans: it builds warbots and sends them to take the buildings you hold.

- **A clan's SuperAI keeps a problem list, and its takt walks it four times** (docs/15, "The
  planner: when a `_Start` runs, and when a `_Continue`"). The engine ran each clan's
  `Problems0` and answered ten of the 73 function slots; `fn2`, the raise, answered 0, so no
  `PBM_*` handler had ever run and the whole of the AI's planning was dead — across 13 scripts,
  every capture, every base defence, every build. `parkan-sim/src/planner.rs` is that list
  now: a problem's weight, its life counter and drain, its three parameters, the units
  attached to it and the groups opened inside it, and the four passes one takt makes — the
  drain, the `_Continue` pass over every `ST_SOLVING` problem, `Problems<n>`, and the `_Start`
  pass from the heaviest weight down. Thirty-six more function slots answer it, the picks and
  the groups among them: `fn14`'s nearest capturer ranks by distance over each unit's live top
  speed, and `TAKE_BY_HITS` gathers battle units nearest the target, free ones before those on
  lighter problems. On C02 M03, *The Lost Key*, `c2m3e`'s first takt raises `PBM_ROBOT_NEEDED`,
  `PBM_N_OPTIMAL_TRANSPORT` and its three `PBM_PLACE_PROTECT`s, and its warbots go on patrol
  about the places the script names instead of standing where the mission put them.
- **A build order reaches a factory of any clan** (docs/36, "Production"). `PBM_ROBOT_NEEDED_Start`
  finds the clan's `BUILDING_PLANT` and hands it `ORDER_BUILDING_CONSTRUCT` with the robot type
  it wants as the parameter and a `SELECT_*` as its `TARGET_BY_NAME` target. Only the player's
  factory screen could start a build; the order now starts one for whichever clan owns the
  plant, out of that clan's own design store — `UNITS\UNITS\AI\`'s 77 designs, priced and
  rated against its research tree, ranked by the `SELECT_*` and drawn over the spread function
  69 sets from `fDifficulty`. On C02 M03 the enemy's Large Factory turns out its first *LSW-X
  Warrior* 60 s in, the free bot's minute, two more by 80 s, and then stands idle with its
  clan's four minds all held — which is the game's own rule, not a stall.
- **A clan answers for the building it has just lost** (docs/27, "Teleport out", for the event
  dispatcher's two tables). A building's own SuperAI runs the handler one past
  `Fort_Task_Complete` — `Fort_Captured` in all 58 scripts — with the building's logical id in
  `dCurrentSender`. On C02 M03 the hero takes the enemy's Generator at 1.3 s; the enemy raises
  `PBM_BUILDING_INF_CAPTURE` at 0.7 plus the 0.04 function 66 says a generator is worth, sends
  its nearest capturer at 7.5 s, and has the Generator back at 58 s.
- **Every object is priced** (docs/15, "What a strength is"). Nothing called `set_strength`, so
  a place counted its defenders one apiece. Each object now carries the two strengths the game
  caches apart — `(guns + 0.8) × hit points × 1e-5` over the life its nodes have left, which is
  what a place is held against you by, and over the life they could have, which is what a group
  it joins is worth — with its size class and its live top speed beside them, which is what
  `fn14` and the capture's size limit read.
- **The AI's bots are paid for, and it picks by guns rather than by armour.** Two things
  made the enemy's force unkillable, and both were the engine's. The design store priced every
  **large** design at **0 ore and 0 power**, because the price summed only the parts a clan
  had researched. A part's two build figures are its own, so they are summed whatever the clan
  has researched (`Behavior.dll:0x1002a136`), and a *AI_LS_21* now costs 639 ore and 344 power
  instead of nothing. And `SELECT_BEST_COMBAT` was read wrong: the six arms of the jump table
  at `0x10010bbc` are read one at a time now (docs/15, "What each `SELECT_*` scores"), and
  mode 5 calls **the strength formula** on the design's hit points and guns, while it is mode
  2, `SELECT_BEST_ARMOR`, that ranks by hit points. The candidate list matches the order's
  Type **exactly** rather than by mask. What this note went on to say — that the store is
  gated by no research at all, that the formula makes a clan build small, heavily armed
  walkers, and that `SELECT_SMALLEST` is the weakest design — was wrong three times over, and
  the next note but two is what replaced it.
- **The difficulty setting reaches the AI** (docs/15, "`fDifficulty` is the game level").
  `varset.var` declares `fDifficulty` 0.5 and says the engine writes it; the engine never did,
  so every clan planned at medium whatever the player had chosen. `ai.dll:0x10005d00` is the
  only code that names the variable: it takes the game level, keeps it at the SuperAI's
  `+0x384` and writes a six-float table — **0 → 0.0, 1 → 0.5, 2 → 1.0** — which is
  `Iron_3D.ini`'s `[CS] GAME_LEVEL`. It is the game's own balance knob, and on C02 M03 it
  moves three things at once. The design draw's spread is `6 − 4 × fDifficulty`: an easy game
  draws from the top **seven** of the ranking, a medium one from the top five and a hard one
  from the top three. The whole `PBM_BASE_DEFENCE` block sits behind `if fDifficulty > f0`, so
  an easy game raises **none at all**. And `dPlaceProtectHits` runs 100, 80, 60 and the timer
  on the enemy's first capture plan 420, 340 and 260 s.
- **The factory-size gate on the design pick is dead code** (*read*). `0x10006820` walks the
  clan's list for every `BUILDING_PLANT`, asks each property `0x201` and keeps the largest —
  and `or eax, 0xffffffff` at `0x10010af5` then overwrites the answer before the comparison
  that would have used it, so the test reads a size class against `0xffffffff` and always
  passes. The pick applies no size limit and neither does the engine; a design too big for the
  factory is refused when the build starts, as the game refuses it.
- **An AI clan builds what its own tree has researched, ranked by the game's own figures**
  (docs/15, "What the store holds" and "What each clan may build"). On C03 M02's easy level
  the engine's `Enm2` turned out small *flyers* and its `Enm1` small and large *walkers*; two
  recordings name some thirty of those clans' builds and every one is wheeled or tracked.
  Three things were wrong, and all three are read now.
  - **The candidates.** The byte at a store record's `+0x104` is set when every part of the
    design is researched in the clan's own tree (`ai.dll:0x10010f90`), and the pick passes
    over the rest. `Store::refresh` marks them as the store loads, and it leaves a marked
    design marked. That is 44 of the 59 warriors for C03 M02's enemies and 11 for C02 M03's.
  - **The two floats.** The engine's hit points were the nodes' `.ndp` sums and its guns a
    rate, rounds over the interval. Property 54 is the nodes' life **over the share of a hit
    the armour keeps, plus the full shield** (`Control.dll:0x100138b0`), and the gun total is
    **one round's damage from each gun** — its damage ÷ its magazine × its rounds left
    (`Behavior.dll:0x1001ccb0`). The game writes its own store out as `preload.lda` every
    time one loads, and on an install it has been run on the engine's 70 robot records agree
    with it: the Type, the size class and the gun total exactly, the hit points and the top
    speed to 1 part in a million, in the same order. `23_swlk1` is worth 50.7, not 228.6.
  - **`SELECT_SMALLEST`.** Not the last of the ranking: the best-ranked design of a small or
    tiny chassis (`ai.dll:0x10010b73`).

  So `Enm2` builds `23_swhl1`, a Small Wheel, every time, and `Enm1` draws among four large
  tracked designs, two large wheeled and the Medium Track `m_stopper`. On C02 M03 the enemy's
  three are of `23_m2`, `23_m1`, `23_swhl1`, `23_swlk1` and `23_sfl1`, the first free at 40 s
  when it is a medium chassis.
- **A live strength is the same two figures** (docs/15, "What a strength is"). What the clan
  map caches for an object is now the life its nodes have left over what its armour keeps, plus
  its shield as it stands — and at full, plus the shield full — times its guns' rounds' damage
  as far as its magazines are full, where it was the bare life times a rate. A building is
  priced too: the refresh skipped every id with the top bit, which is every building, and they
  counted 1 apiece.
- **A factory asks a paid bot its technology** (docs/36, "What the start refuses").
  `M_Task_Construct`'s start refuses a bot that is not free when a part of it is not researched
  in the factory's clan's tree, and a chassis of no size letter it knows; it refuses nothing
  for ore or power. The engine refused only the mind and the size.
- **What is still in the way on C02 M03**: the timed `PBM_BUILDING_CAPTURE` fires at 340 s —
  `420 − 160 × fDifficulty` seconds off the clan's clock — and function 35 picks the player's
  Large Factory, the least defended of the highest rank it can see. The capturer takes the
  order and never arrives, and the crossing is not why: from where the mission places it there
  is a 31-leg route over the Alari gorge's bridge, the crossing the walker already takes
  warbots over on C02 M01. It is the patrol that loses it. `Problems0` raises `PBM_PLACE_PROTECT` about three
  places, and one of them, (265, 1540), is **not on walkable ground at all** — 0 of 400 points
  sampled within its 150 m radius are usable, its centre included — so the patrol's 350 tries
  all fail and it takes the last point tried, as the game's patrol does (`Behavior.dll:0x1002df74`,
  read 2026-12-05, docs/31, "Where a search looks"); on today's engine no unit patrols that place.
  By the time the capture is raised its nearest capturer is already standing off the areal map
  at (1341, 997); from there the route is one escape leg, walked straight into the gorge wall,
  and the machine stands at 0 m/s for the rest of the mission. Reaching the player's base on
  this mission waits on that, not on the planner.
- **A problem ends where the game ends it** (docs/15, "What ends a problem" and "The
  planner"). Three stand-ins held the planner up, and each is read now. The drain's step
  (`ai.dll:0x10004ee0`) is where a problem ends without its handler's word: its life, an
  action function 27 filed come true, or its units — a solving problem holding none, an
  unstarted one holding some, every unit gone, a critical one lost. The engine tested the
  actions alone, counted a unit that had gone as having *nothing doing* where the game wants
  the object there, and did not excuse orders 1, 18 and 19. `fn8` retires a problem for
  `ST_UNSOLVED` as for `ST_SOLVED`; the engine kept an unsolved one. The `_Start` pass goes on
  to the next weight only while every handler it ran started or solved its problem and stops
  at the first that did not; the engine ran every weight every takt, each problem once. A
  raise that meets a standing problem at no less a weight takes it over, weight and third
  parameter, and a lighter one does nothing; the engine reloaded the life whatever the weight
  and never touched the rest. And an AI clan's problem lets its units go with order 9,
  `ORDER_ROBOT_REPARE`, replacing, so a warbot whose attack has ended goes to refit.

**M19.** A tower's guns in the player's hands, a walker drawn on its legs under a low ceiling,
and buildings named on the target panel, as Part 4 of the Iron Strategy let's play has them on
C02 M03 and M04.

- **A tower's pod opens its manual control** (docs/27, "Capture" and "What the modes show").
  The opening a pod runs for the player's own unit switches the view by the building's Type,
  and a medium or large tower goes to mode 6 unless its turret has no life left. Its handler
  hands the tower's turret and guns to the player as a take hands a bot's at level 0, so the
  engine drives it through the boarded bot's machinery: the turret's camera and its cockpit,
  the mouse on its turret, Z on its camera's zoom, the number keys and the button on its guns,
  from `M1.TBL`, the table the reader falls back to, since no building's chassis names one. Z
  zooms in view state 6 as in 1, and the building records' update steps a building's zoom as
  the unit records' does a unit's (docs/30, "The zoom"). The building moves nothing
  and its turret's takt runs with its own; its fire control steps aside while the player holds
  it. The hero stays in the world, standing on the pod, as it does while the player drives a
  unit from a command view: only boarding a bot takes it out (docs/39, "Boarding"). So a blast
  on the building reaches it there, as the winged SSM that lands on C03 M02's Small Bunker in
  Part 6 of the let's play does. Esc rolls back to the hero standing on the pod, the guns back
  to the AI. A tower whose
  turret is shot off is captured and opens nothing, until its own repair gives the turret its
  first points back, which takes it a second. The commander panel's *Manual* button on a
  bunker's or a tower's row opens the same control from command mode or on foot, grey and inert
  while the turret reads dead (docs/41, "The building pages, 5 to 8"); Esc then goes back to the command
  view it was pressed in. *The Last Bastion*'s plateau tower,
  taken at its pod, turns under the mouse and fires both its `L152mmMC` at the button.
- **A fitted gun flashes and reports on each stroke** (docs/29, "What a shot plays"). The load
  group of a gun fitted as a part of its own (35 of the 117 fitted guns' controllers) creates its
  effects on its control points, each in time mode 4 on the node its first point hangs on, which
  its barrel channel plays: `gun_can152_fx`, `gunf_laser_b` and their like run their flash and
  their sound through the stroke, 0 to 0.5 to 1. The shot group the gun component names runs
  as each barrel starts its stroke: `smoke_gunf_m_gun` from a Huge Cannon, a laser's restart.
  The lasers', tasers' and flame throwers' sounds (23 controllers) hang on a node of the gun.
  So a tower's cannons, and every bot's fitted guns, sound, whoever holds them.
- **A building repairs itself, part by part** (docs/26, "Repair"). Every building's own
  repair system, class 15 (the root's, or the `i_rps_f` part in its slot), now runs as a unit's
  does. The building's takt, every 64 to 127 ms, runs the AI's repair decision, and a building
  needs service under 90% of its life, so it switches on once it is hurt that far and its
  batteries are over 30%. Its power tick serves the efficiency first and the repair after it.
  The points go to its nodes in index order, each whole before the next, and a building's
  repair gives a destroyed node life again: it is put back on its parent and shown once its
  stage falls from the last. *The Last Bastion*'s plateau tower, its turret shot off, has the
  turret whole in 32 s at 110 a second, then one cannon at 86 s and the other at 141 s, as the
  player remembers it; the guns fire again as each comes back.
- **A hull rights itself along the ground** (docs/24, "The hull leans and rights itself"). Each
  state step turns the hull by triple 5's share of the angle to its target: the world's up for a
  state with bits `0xC0`, the averaged ground normal the lift last took for `0x30`, every state of
  the six wheeled and tracked chassis and most of the Large Walking chassis's. Its pitch and roll
  turn the contact points, the collision sphere, the drawn model, its turret and its camera. A
  small wheeled bot noses down a building's ramp now rather than catch its front wheels under the
  floor over it: C02 M03's Small Bunker and *The Last Bastion*'s plateau tower, which no wheeled
  bot could take, fall to one in 17 to 41 s.
- **A machine leans** (docs/24, "The lean steers a driven machine"). A state's three selectors take the
  hull toward a share of triple 6 at the live turn rate: a flyer noses down as it dives and banks into its
  turn, the T-2 as it flies ahead and slides, a wheeled or tracked chassis squats as its driver pulls away
  and leans out of its turn. The body as it is posed takes it, and its turret, sight, muzzles and collision
  sphere with it. The Wizard writes a velocity in that frame and the step turns it back by the hull's
  own, so part of a flyer's climb is flown as speed ahead.
- **A flyer's points stand over a scaled tree or stone at its model's own size** (docs/24, "Finding the
  ground"), as the game's height query has it; what is drawn, struck and pushed off is scaled.
- **A machine is drawn where the ground contact holds it** (docs/24, "Collision between
  objects"). A machine standing on a building takes a down push whole, and the game's frame
  runs the push before the ground contact and draws after both, so the push is lifted back
  before it can show. The engine runs the four in that order: the medium walker in *The Lost
  Key*'s Small Warehouse, 6.3–7.5 m high inside, stands on its legs in every frame, as the
  recording has it, and a hero pressed against the Small Bunker's sinking door no longer
  sinks with it.
- **A building is named on the target panel** (docs/35, "Name and status"). Its record hands
  its behaviour the string its Type and size class pick, and the panel prints it as a unit's,
  with no status under it; the engine had named units alone, so every building's name box
  stood empty. *The Lost Key*'s Small Bunker, Small Generator, Medium Mine, Large Factory and
  Small Warehouse and *The Last Bastion*'s Light Tower, Small Outpost and Teleport read as the
  recording has them, a building put up in play too, and a tower's own panel in its manual
  control reads "Light Tower".

**M20.** The game's menus, from the main one to a mission and back (docs/43).

- **The menus open when no mission is named.** `parkan-world/src/shell/` lays each page out on
  the game's own figures and gives events back: *Start* leads to the campaigns, their missions
  and the single ones, and to the level; *Options* to the two volumes and the
  CD's switch, kept in the player's folder. What the engine has nothing behind is greyed out.
  The rows stand within a pixel and a half of the recording's and are built from its parts, and
  a page drawn at the recording's size is off it by 4 in 255 a channel.
- **The screen wipes to black to `i_go.wav`**, from the side or the corner across from the one
  it opened at, on the game's eight by eight cells and at the recording's pace, and opens again
  the same way as a mission is left.
- **The loading screen is the engine's own load**, a line and a share of the bar for each of
  fourteen steps as it is done (`shell/loading.rs`), under the game's words where it has them.
- **A mission comes back to where it was started from** (`parkan/src/program.rs`): to its list
  when that was the menus, out of the program when that was the command line. *The Prologue* and
  the last mission, which are their briefings alone, come back as those end, won.
- **The campaigns open one by one** (`shell/missions.rs`), by the game's own rules: a win is kept
  in the player's `MISSIONS/dispatcher.ini`, and what is not open yet is greyed out. A mission won
  comes back to the next one's row, and the last of a campaign to the next campaign's, so Enter
  goes on; under its panel the player's hands are off.

This directory also holds what the rest will follow:

- **`docs/`** is the source of truth. Every behaviour the engine implements is
  in a doc there, labelled *read* or *measured*, and re-derived by
  `uv run openparkan verify`.
- **`design/`** keeps the eight Phase R research notes, R1 to R8. They turn
  the docs into implementable steps. Where a note and `docs/` disagree,
  `docs/` wins, and each note says at its top what has been superseded.
- **The table below** lists the places where the game's behaviour is not
  established and the engine has to choose one. It is the only list of
  guesses.

The plan is Rust + wgpu (winit, glam; kira for sound). It covers one
workspace of `parkan-formats`, `parkan-sim`, `parkan-world`, `parkan-render`
and `parkan`, in milestones M0 to M5.

## Running it

```
cd engine
cargo run --release -p parkan                                  # the main menu, and the missions from there
cargo run --release -p parkan -- --all-missions                # the same with every campaign and mission open
cargo run --release -p parkan -- --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01   # one mission, in the hero's cockpit
cargo run --release -p parkan -- --fly                         # a debug camera instead
cargo run --release -p parkan -- --headless --ticks 180 --hold SCAN_W   # play 3 s holding W, no window
cargo run --release -p parkan -- --screenshot run.png --ticks 120 --hold SCAN_W --mouse 6,-8
cargo run --release -p parkan -- --hold SCAN_W,SCAN_LMOUSE --mouse 4,1 --trace   # the window, hands off
cargo run --release -p parkan -- --screenshot m1.png           # one frame to a PNG, no window
cargo run --release -p parkan -- --screenshot map.png --top-down --size 768x768
cargo run --release -p parkan -- --screenshot tank.png --look 705,885,24,734,906,10   # from X,Y,Z at TX,TY,TZ
cargo run --release -p parkan -- --screenshot menu.png --menu missions=1 --cursor 265,85   # a page of the menus
cargo run --release -p parkan -- --headless --log --level easy --ticks 36000   # what happens in ten minutes, on easy
cargo run --release -p parkan -- --version                     # what this build is called
```

The install is the first of these: `--game DIR`, and then no other; `PARKAN_DIR`; the folder the
player chose before, kept in `game-folder.txt` in their own folder (below); one beside the
program or this repository; and any in the libraries of Steam, on every disk its
`libraryfolders.vdf` names, or in GOG's folders. With none, the menus ask for it in the system's
own dialogs, and take a folder above the install or inside it as well; a run with no menus, or
one worked by `--keys`, stops with an error instead. `--choose-game` asks again.

With no mission named, and no flag that places its hero, the menus open
([43-shell.md](../docs/43-shell.md)); a mission started from them comes back to them, and one
named on the command line closes the window when it is left. The level, the volumes and the
CD's switch set there are kept in the player's own `Iron_3D.ini` (below), and the volumes hold
for a mission from the command line too. The missions won are kept beside it, in
`MISSIONS/dispatcher.ini`, as each is won, and open the next ones; `--all-missions` opens them all, and
`--outcome won` has a mission won from its start, to try what comes after. `--menu SCREEN` opens them on one page
(with `--screenshot`, `--menu credits --ticks N` shows the credits N frames on), and
`--keys MS:KEY,…` works them without hands: `--trace --menu missions=0 --keys
2000:down,2100:enter,6000:escape,7000:escape` starts *Line of Fire*, skips its briefing and
comes back.

Alt+Enter goes between a window and fullscreen anywhere, and so do F11 on Windows and Linux
and Ctrl+Cmd+F on a Mac. Which it was is kept in the player's own `Iron_3D.ini`, under the
game's `WINDOW_MODE`; `--fullscreen` and `--windowed` open it so for one run, and
`--keys MS:fullscreen` switches it without hands. The window's size is kept beside it, and the
first time it is as large as leaves its monitor some room. In fullscreen the mouse is taken
without a click and its cursor cannot leave the screen; Cmd or the Windows key lets it go. The
*Video options* set the same, the window's size, the water's reflections and the briefings'
subtitles ([43-shell.md](../docs/43-shell.md#the-video-options)).

`--level easy|medium|hard` (or 0 to 2) plays at that game level in place of `Iron_3D.ini`'s
`[CS] GAME_LEVEL`: the clans' scripts take their `fDifficulty` from it and the other clans'
units their hit points. With `--headless`, `--log` prints a line as each thing happens in
place of the line a second — a unit made, lost or captured, a building changing hands or
losing a quarter of its life, a robot taking up another task, an objective changing state,
the hero hurt or lost, the mission's end: `--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02
--skip-briefing --headless --log --level easy --pod sbunk02.dat --ticks 48000` plays the
Convoy's first raid out with the hero in its bunker.

F7, or K, saves the game where it stands and the message box says *"Game saved..."*; F8, or O,
loads that save, from any mission and over the *MISSION FAILED* panel too, and comes back on foot, or
aboard the bot the save was made aboard.
The game menu's *Save game* has six slots more: click one to select it, again to type its name, and
then *Save* or Enter. The menus' *Load game* lists all seven, and the game menu's *Load game* and L
after a loss lead there. The training campaign is not saved, as the game's is not. The saves are
the engine's own ([17](../docs/17-saves.md#the-engines-own-saves)), `SAVE/slot1.sav` to
`slot7.sav` in the player's own folder (below), and one made by another version of it is not
loaded. `--load SLOT` starts with the save in that slot, 1 to 7, in the window or with
`--headless`, `--screenshot` or `--frames`; with the first two F7 and F8 keep to the run's
memory. `--keys MS:SCAN_F7` presses a mission's key in the window, by its scan name.

Without a window `--hold`'s keys run the game's chords as the window's do — Enter's take and
board, the weapon keys, the target picks — and `--tap TICK:SCAN,…` presses a key at a tick of
`--ticks` and lets it go two ticks on: `--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02
--skip-briefing --headless --log --face 32_l_pl.dat,12 --tap 60:SCAN_W_ENTER --hold SCAN_W
--press 120 --ticks 600` takes the vacant warbot, boards it and drives it off. The scan names
are `ui_other.man`'s and `addition.man`'s, Enter's being `SCAN_W_ENTER`.

The engine never writes into the install, which need not be writable. What the game
writes there — saved designs, saved games and settings — goes to the
player's own folder, `openparkan` in `~/Library/Application Support` on macOS, in
`%APPDATA%` on Windows and in `$XDG_DATA_HOME` or `~/.local/share` elsewhere, or wherever
`PARKAN_USER_DIR` names. Inside it a file keeps the path the game gives it in the install,
so a design is `units/<name>.dat` in both. Code that writes a file asks
`parkan_formats::userdir::resolve` for its place with the install path it would read the
game's own at.

[CONTROLS.md](../CONTROLS.md) has every key for a player; the tests hold it to the install's
files and to `parkan_world::keys`, the commands the engine answers. The player's own keys
are `keys.man` in their own folder, which the menus' *Customize controls* writes, over the install's; `--game-keys` leaves both it and the
engine's second keys out. In the cockpit the hero's own
`hero.tbl` drives it. W and S walk, A and D
strafe, Q walks straight on and off without a key held (the engine's own key;
any strafe or a walk back ends it), the mouse turns the hull and tilts the
turret, and Shift with the mouse looks around while the guns hold their aim. Letting Shift go, or leaving
the window, which lets every key up as the game does, centres the view again. A mission left for
another window stands still until it is come back to; `--run-on` lets it run on, and one worked
by `--hold`, `--mouse`, `--keys` or `--trace` always does. `--silent` opens no sound device.
Cmd frees the cursor and lets every key up too, so a macOS shortcut such as
Cmd-Shift-4, which takes the keyboard without the window losing focus, leaves
nothing held.
1 to 4 select guns and the left button fires; a selected plasma rifle or missile launcher
closes its lock's corners on the target and beeps as it locks (`--face l_targ.dat,60 --hold
SCAN_W_4 --ticks 150` draws the missiles half locked). The game's
own chords from `ui_other.man` pick targets: Tab the next listed, E the next
or nearest enemy, T a friend, the right button what the view points at; Enter
captures a neutral unit within 20 m, and the tilde opens the wingman menu over the lines the
wingmen show at the top left (`--wingmen --ticks 90 --tilde` takes both of Mission 01's warbots
and draws the menu). A click grabs the mouse; on foot Escape opens the game
menu, which lets it go. `--ticks N`, `--hold` (scan names) and `--mouse DX,DY` (counts a
tick) play the hero at 60 ticks a second before a screenshot, or with
`--headless` print where it got to. In the window `--hold` keeps its keys down,
`--mouse` adds its counts every tick and `--trace` prints where the hero is
every second. A captured bot stands by until it is
ordered; `--capture-idle` leaves it with no order, as the game's capture does. F2
hides the message box or shows it again, and F1 opens the help screen over the paused world: the
mission's tips, the keys and every message so far (`--help-screen mission|controls|history` draws
it); G and H switch the repair system and
camouflage, N the infrared the world is drawn through, and Y steps the auto-driver. The HUD keeps its layout's
shape on a wide window, its panels on the window's corners; `--stretch-hud`
stretches it as the game's does. `--face NAME,DISTANCE` stands the hero that far
from the mission object whose path ends in NAME, facing it, before `--ticks`
play. With `--fly`, W/A/S/D and Q/E fly, holding
the right mouse button turns and Shift flies faster.

A campaign mission opens on its briefing, and Esc skips it; `--skip-briefing`
starts in the cockpit, and `--screenshot b.png --briefing-at 36.8` draws the
briefing that many seconds in. `--uptime 24` has the machine on for a day as the
mission starts, which the effects' clock goes by
([11](../docs/11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)) and
every machine, gun and round adds up its steps on: the hero runs 5.6% faster
([24](../docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)). The objectives screen then shows for 7 s; F12
opens and closes it. M opens the satellite map, and ] and [ change its
opacity. A screenshot draws the cockpit without either, unless `--objectives`
or `--map` is given.

On a factory's screen the warbot constructor button opens the warbot designer:
a double click on a source row (or its preview) fits the part, one on a
destination row takes a chassis, turret or gun out, the tabs page through the
slots, accept hands the design to the factory, and exit or Esc closes it. A
chassis turns the panels to Turrets and a turret to Weapons; on the tabs they
stay on, a fit steps the destination to the next slot, so the guns, the armour,
the systems and the clips fill one after the other.
Save opens the name field: type a name and press Enter, or click the field, and
the design is written to `units/<name>.dat` in the player's own folder (above), never into
the install; `--save-to-game` writes it to the game's `units/`, as the game does. Esc drops the field.
Load lists the saved designs the factory can build, from the game's `units/` and the
player's folder, four rows at a time, and a click on one fits its parts again. Once the mission is won or lost the designer
takes neither the mouse nor Esc.
`--designer` draws a screenshot with the designer open on the first factory,
and `--design PART,…` fits those parts to it in turn; `accept`, `save` and
`load` among them click those buttons, and `type=TEXT` types into the name
field, `\r` for Enter; a screenshot's saves stay in memory.

Taking a bunker's pod opens command mode: the arrows and PageUp/PageDown move the camera,
the cursor at a screen edge turns it, Z zooms; the icon column opens the unit and building
pages, a click selects and orders in the world or on the map (M), a drag bands units, the right
button undoes, and Esc peels back the map and the page before leaving. `--page N`,
`--camera-yaw RAD` and `--ghost X,Y` draw command mode's screenshots after `--pod sbunk01.dat
--ticks 400` on Mission 03 (`--ghost X,Y,ROW` places another building than the mine, by its Build
row, 1 the warehouse's to 6 the heavy tower's), and `--build X,Y` orders the first builder to build a mine there
before `--ticks` play. `--upgrade NAME` orders the player's first builder, or one made beside the
hero, to upgrade the player's building whose path ends in NAME, and `--sight-level` brings
the hero's sight down to level as it is placed. `--capture` gives every unit of the player's clan that may capture
Search and capture before `--ticks` play: `--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04
--skip-briefing --capture --ticks 3000 --map` draws Mission 04's map with both buildings taken.

On Mission 04 Enter by the HQ takes and boards it, and Enter aboard opens its command view,
whose camera rides with the HQ: the cursor at an edge swings it round, Z zooms, and the arrows
do nothing. Esc steps back to the HQ's cockpit, and again to the hero on foot. `--hq` takes
and boards the mission's first HQ and opens its view before `--ticks` play (`--mission
MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing --hq --ticks 120 --page 1`), and
`--take NAME` then takes over the player's unit whose path ends in NAME (`--take tut4_f1.dat
--hold SCAN_W --ticks 360` flies the helicopter up the valley's west slope).

A research centre's pod opens its research screen once the centre is the player's, as
command mode's page 4 shows it too: a row's button orders or cancels its research, the
batch button orders every row, the arrows scroll, and exit or Esc closes the screen.
`--pod einst01.dat --ticks 400` on Mission 04 draws the screen. A tower's pod puts the player
at its guns (`--mission MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.04 --skip-briefing --pod
mtow02.dat --ticks 600`), and Esc gives them back.

Standing on a building's control pod captures it; `--pod NAME` starts the hero
on the pod of the building whose path ends in NAME (`--pod lplant01.dat` on
Mission 02), and `--at X,Y,YAW` anywhere on the ground. Enter boards a large bot
of the player's clan the hero has targeted within 20 m, and Esc gets out;
`--drive PATH` makes a unit of that design beside the hero and boards it
(`--drive 'UNITS\bld_unit_-2147483647.dat'`). Aboard a bot, or taking one over
from command mode, the mouse turns its turret and the hull comes round under it at
up to 0.7 of its yaw rate; keypad 5 or X switches the turret lock off and on, and with it
off `,` and `.` spin the hull. R and F climb and sink a flyer, and nothing else does.
Every machine's top speed and turn rate come from its fitted engine, its load and the life
left in its body, recomputed each tick: Mission 03's transport runs at 24 m/s, and a unit shot
to half its body's hit points runs at half speed.

On Mission 04, once the hero has taken the Main Teleport at its pod (`--pod mtp_m_n1.dat`),
walking under its arc drops the hero into the chamber below, and walking up the chamber to its
field wins. `--at X,Y,YAW,Z` stands the hero on the highest floor at or below Z: `--mission
MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing --at 1172.2,1245.6,-2.434,80
--outcome won --screenshot won.png` draws the field under the won panel.

Z zooms the view of the unit the player drives to a field of 0.2 in eleven updates and slows
the mouse to half; Z again widens it back. `--zoom` presses Z after `--ticks` play and a quarter
of a second more, for a screenshot: `--skip-briefing --face m_targ.dat,150 --ticks 30 --zoom`.
C steps the outer camera round the unit and back into the cockpit; `--outer N` presses C N times
half a second apart after `--ticks` play (`--skip-briefing --ticks 60 --outer 2` draws Mission
01's hero from the right far place).

### When something goes wrong

A run with a window leaves `openparkan.log` in the player's own folder (above), and the run
before's beside it as `openparkan.previous.log`. At its head are the build, the system, the
command line, where the game was found, the graphics card with its driver and what it is reached
through, and the window's size and whether it is fullscreen; then each mission as it starts and how it stood when it was left,
and every fault, with the seconds since the start. The player's home folder is written as `~`,
for the log is there to be shown to others. A fault that comes again and again is one line and a
count, and a log of a mebibyte takes no more. One that cannot be written is gone without. A run
with `--headless`, `--screenshot` or `--frames` has its terminal, and leaves the log alone.

A panic writes its message, its place and a backtrace there, and then a dialog tells the player
what happened and where the log is, and offers to show it. One on the main thread ends the program
first, so that the window is gone from under the dialog; after one on another thread, the sound's
for instance, the dialog is the main thread's to open and the game goes on, out of fullscreen
while it is up. The dialog is for a player alone: a run in a terminal has printed it, and one that
flags work (`--keys`, `--hold`, `--ticks`, `--trace` and their like) has nobody to read it.
`--panic WHERE` panics on purpose to try this: `start` before there is a window, `frame` as one is drawn, `thread` on another thread, and
`frame-callback` or `thread-callback` where Rust stops the program on the spot, as in the calls the
system makes on macOS.

What goes wrong and leaves the game to be played is said in the menus, in a box under the rows of
whatever page is open, until the next mission is started: a mission or a save that will not load,
no sound, a player's folder that takes no files, no graphics card but the processor, and an archive or a
key table that the game's folder lacks or has cut short (`gamedir::damage`), many of which a
mission starts without and says nothing (`engine/crates/parkan/src/notice.rs`). A mission with no script, no messages or no HUD does not
start, since it could not be played to an end, and a panic while one loads comes back to the menus
as an error does. Menus with no art or no font end the program, with a dialog that names the file
and says that Steam and GOG Galaxy can check and repair the game's.

The graphics have their own way of failing. What wgpu would panic over is logged and the frame is
the poorer; a card that is lost or out of memory, or a window that gives no frame for ten seconds
while it is in sight and has the keyboard, ends the program with words, and `--panic device` takes the card away to try it.
With no card that will do, or no screen, the dialog says what the program needs.

The packages keep the names of the program's functions for that backtrace, which is worthless
without them: in the program on macOS and Linux, 0.7 MB of the download, and in `parkan.pdb`
beside it on Windows, with line numbers, since some names are missing there without them.
The lines are left out elsewhere, where they would double the download: the panic's own place has
one, and the log has the build.

Code that reports a fault uses `parkan_formats::fault!` in `eprintln!`'s place, which prints the
line and logs it; `parkan_formats::note!` logs alone. What the libraries under the program warn
of through the `log` crate is logged too, wgpu's reasons for passing over a graphics driver
among it.

## Checks

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                 # synthetic bytes only
cargo test --workspace -- --ignored    # against the install
cargo test --release -p parkan-world --test install saves:: -- --ignored   # the saves, played on for whole minutes
cargo test --release -p parkan-world --test install smoke:: -- --ignored   # every mission played by a hand that never rests, in a minute or two
cargo build --release -p parkan-world && uv run openparkan golden
```

With a game the same tests come in tiers by what they cost, from `suite.py`:

```
python3 engine/suite.py quick       # unit tests and every install test under 5 s: ~20 s
python3 engine/suite.py changed     # quick, over the crates a change since main reaches
python3 engine/suite.py slow        # the other install tests over 5 s: ~2.5 min
python3 engine/suite.py winnable    # the missions played to their end: ~8 min
python3 engine/suite.py full        # all of it, as `-- --include-ignored`
python3 engine/suite.py time        # every test's own time, which the tiers are cut by
```

The cost is lopsided. Measured on 2026-12-17 the install tests' own times sum to 2431 s, and
73 of the 434 hold 2215 s of it: the ones that play whole missions, `saves::`, `smoke::` and
`winnable::`, and a few in `base::` and `campaign::` that wait out a research or a build. The
other 361 sum to 215 s, and with the unit tests `quick` runs in 17 s on 18 threads, 40 s on four.
One test bounds the whole suite: `winnable::c04_m02_is_won_by_the_flyers_…` plays 6558 s of the
mission, 1 h 49 min, in 460 s (540 s until a unit's `.dat` was read once), while everything
else is done in two minutes. So `winnable::` is a tier of its own, which `quick`, `changed`
and `slow` skip whatever their filter: its 13 tests ran in 476 s on 2026-12-18 and peaked at
4.9 GB, and the other 63 slow tests beside them in 149 s and 2.3 GB. A round's agents never
run it; its coordinator runs it once, after every branch has landed
(`.claude/commands/round.md`). `changed`
reads the crates' dependencies as cargo does, so a change to `parkan-render` or the program
tests those two and leaves `parkan-world`'s install tests alone; a change elsewhere, docs and
this file among them, tests nothing. `time` writes the times to `.cache/test-times.tsv`,
which git ignores, as they are this machine's; until it has run, `saves::`, `smoke::` and
`winnable::` stand in for the slow list.

`.github/workflows/tests.yml` runs the first three on every push to `main` and every pull request,
and the Python toolkit's `uv run pytest` and `uv run ruff check openparkan/` with them; a newer push
stops the runs of the one before. It has no game, so the last three are for whoever has one. The
tests run on Windows, macOS and Linux, with the Rust the packages are built with. The lints read
the code as each of the three compiles it, with the oldest Rust that will do, the `rust-version` of
`Cargo.toml`: a newer clippy may find what this one does not.

`openparkan golden` dumps every file the engine reads through both the Python
readers and `parkan-dump`, and compares the two within 1e-5. At M0 that is
every archive in the install, Mission 01's `data.tma`, `Material.lib`, Tut_1's
`Land.msh`, the textures its ground names, Mission 01's assembly (every
object's parts and their poses) and the 19 meshes they use. From M3 it adds
every controller and control point list, archive by archive, and the three
input tables, and from M6 the key bindings; from M4 every damage table, explosion and effect; from M5 every
mission's atmosphere, both RsLi archives and the game font; from M6 every
`.cfg`, the text and interface string tables, each mission's objectives,
messages and ambient sound resolved, and every behaviour script, its formulas
and `varset.var`: 448 dumps. From M14 it adds every map's `Land.map`.

## How fast it runs

```
cargo run --release -p parkan -- --frames 5 --skip-briefing --mouse 6,0 --size 1920x1080 \
    --mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03
```

`--frames SECONDS` plays a mission for so long with no window and no sound, draws each frame as
the window would into a picture of `--size`, and prints the median, what 99 frames in 100 are
within, and the worst: of a whole frame, of the processor's part of it, and of the graphics
card's after that. The first second is left out, as it makes the pipelines. `--mouse 6,0` turns
the hero round, so every side of the place is drawn. In the window `--trace` prints the same
every second: how far apart its frames were, and how long each was at work, less its wait for
the screen.

On an Apple M5 Pro with 20 graphics cores, through Metal on macOS 27, on 13 December 2026, the
hero turning where the mission starts. Each line is the best of three runs, with a sixth to a
third of the processor taken by other work; slowest and fastest are by a second of each of the
twenty:

| mission | picture | a frame, median | 99 in 100 within | worst | the processor, then the card |
|---|---|---:|---:|---:|---|
| C01 M03, the slowest | 1280 × 720 | 12.7 ms | 18.5 ms | 20.7 ms | 7.1 + 5.5 ms |
| | 1920 × 1080 | 12.2 ms | 18.0 ms | 19.9 ms | 6.7 + 5.5 ms |
| | 2560 × 1440 | 10.9 ms | 12.8 ms | 14.2 ms | 5.8 + 5.3 ms |
| C00 M01 | 1280 × 720 | 9.5 ms | 14.9 ms | 16.4 ms | 5.1 + 4.3 ms |
| | 1920 × 1080 | 9.4 ms | 14.1 ms | 15.9 ms | 4.9 + 4.4 ms |
| | 2560 × 1440 | 8.8 ms | 12.8 ms | 14.5 ms | 4.4 + 4.4 ms |
| C05 M02, the fastest | 1280 × 720 | 2.1 ms | 3.7 ms | 6.0 ms | 1.2 + 0.9 ms |
| | 2560 × 1440 | 2.6 ms | 5.7 ms | 7.5 ms | 1.2 + 1.3 ms |

A window has the processor on one frame while the card is on the one before, so there a frame
takes nearer the longer of the two than their sum: C00 M01 fullscreen, 2560 × 1440 on a monitor
of 120 Hz, drew 120 a second by `--trace`. The picture's size hardly counts: what is slow is the
number of things drawn, and not the pixels. With the machine busy building the same frames took
twice as long and more. No other card has been measured.

About half of the processor's part is `queue.write_buffer`, by a profile of C03 M02: each shown
instance's place and each played material is written by a call of its own, and every call makes a
buffer to copy from and frees it. One write for all of them would be the first thing to try.

## Releases

A release is made by a tag and by nothing else; a push is only tested.

```
git tag v0.1.0-alpha.2 && git push origin v0.1.0-alpha.2
```

`.github/workflows/release.yml` then runs the same checks as a push does ([Checks](#checks)) and
stops if one fails. If none does it builds the three packages and leaves them as a draft on the
releases page, under `packaging/release-notes.md`, for somebody to read over and publish. The
download links in the project's [README.md](../README.md) name the version: change it there before
the tag, and they work from the moment the draft is published. A tag
with a dash in it makes a pre-release. Each package has its script, which runs outside the
workflow too and writes to `dist/`. The version it is given, the tag's, is what the program says it
is with `--version` and in the corner of its main menu; built without one it says that it is *from
source*, and at which commit where git can tell:

| | |
|---|---|
| `packaging/windows.sh` | a zip of the program, its C runtime built in, and of `parkan.pdb`, which names its functions in a crash's backtrace |
| `packaging/macos.sh` | a zip of `openparkan.app` for Apple silicon and Intel both. It is not signed with an Apple developer account, so a player has to let it through once |
| `packaging/linux.sh` | an AppImage: one file, with nothing to install, which unlike a Flatpak can read a Steam library wherever it is. Run in Ubuntu 22.04, the oldest system it then opens on |

## Stand-ins

Each stand-in is marked in the code as `// STAND-IN: docs/NN#section` and has
a row in one of the three tables below, by what is left of it. This first one
is **what is still unknown**, and each of its rows has a line in
[OPEN-QUESTIONS.md](../OPEN-QUESTIONS.md). Research that closes a row moves it
to one of the other two, or takes it out if the engine already does as read.

**Nothing is in it since 2026-12-23.** The thirtieth round closed its last five rows on 2026-12-20:
how the game rounds at a square's edge, which legs of a walk the local path runs on, what a walker
waits for at a door whose node is gone, the fields of a save left unnamed, and whether a pod's canopy
keeps out a tall unit ([COMPLETED-QUESTIONS](../COMPLETED-QUESTIONS.md#the-rounds)). One came after,
a dock's light, and it was read three days on: the light is the building's rooms' own
([24](../docs/24-motion.md#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
A new unknown starts the table again, with the columns milestone, what is unknown, stand-in and see.

### Read since the stand-in was written

Research has closed these, and the code still carries the stand-in. The next
engine pass replaces each with what was read and removes its row.

| milestone | the code's stand-in | what is read | see |
|---|---|---|---|
| M12 | a unit on a building that an upgrade takes away goes back to the landscape (`Walker::hang`) | it is deleted with the building, as every child of a deleted object is (`AniMesh.dll:0x100174a0`); the dome has killed whoever stood there by then, so no unit of a mission reaches it | [32](../docs/32-builder.md#upgrading-a-building--read) |
| M8 | a broken areal's pieces are its triangles that hang together: a piece links to every piece its triangles touch across the areal's edges, but for a whole areal's across an edge of a broken one that holds other than one run outside its footprints, and a step's waypoint lies on a triangle's edge; a piece's corners take the areal's own heights; a whole areal's centre is the one the map's load draws from `rand()` at 1, and each cutting draws on from where the load left it | the game divides the areal's polygon (`MBrokenAreal::Divide`, `ArealMap.dll:0x10010b10`): a sub-areal links only by its own edges that lie on the areal's, to a broken neighbour's sub-areal only where the two edges' ends match within 2.0 (`0x10023aa0`), and a whole areal links to a broken neighbour only across an edge that holds one sub-areal (`0x10023316`), which no shipped edge fails; a step's waypoint lies on the sub-areal's traced edges; its corners' heights are the landscape's (`0x10011b70`); the module's `rand()` runs on unseeded through the whole run, stepped by its timers, its migration areals and every link pass | [24](../docs/24-motion.md#the-local-path--read) |
| M4 | a burst's streak drawn twice at one time, by the water's mirror and then the scene, keeps the way it went since the frame before | its second draw finds the place its first has just left (`Effect.dll:0x100098f7`), so it lies along what rounding leaves of the way between them, or is not drawn (`0x10009608`): *derived*, and not looked for in a recording | [11](../docs/11-effects.md#how-a-bursts-particle-is-turned--read-measured-and-seen) |
| M4 | a lump takes the lights that light everything by their reach at each corner, and a round's lumps none of the round's own owner-only lights | the game lights a lump once, at its first draw, with the list its owner's draw gathered (`Effect.dll:0x1000be08`, `Terrain.dll:0x100290a0`): every light whose sphere meets the owner's, the owner's own owner-only lights, and the sun's two unless the owner stands on an interior node (`AniMesh.dll:0x10007300`); a round's explosion is made on the round's own manager | [11](../docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen) |
| M12 | a load refiles each clan's SuperAI list in the order it stood, less what is gone, and what stands of the clan's and was not on it after | the game files them as the saved world comes back, its tree walked parent before child (`World3D.dll:0x10009bc0`), the landscape first, which the engine's own saves do not keep; function 58 counts in that order | [15](../docs/15-behaviour.md#what-else-a-superai-built-anew-starts-from--read-and-measured) |
| M12 | the engine's saves are files of its own format in the player's folder, which the game cannot load, and it loads none of the game's | every word of the game's `.sav` is named: a behaviour's order record is a word nothing writes and the 316-byte packet, which a load gives back through `AddOrder` to the end, a build, a sphere and an upgrade passed over (`Behavior.dll:0x10004f94`); its resource record the ore property, its most and what it holds; its logic data the copy's kind, the logical id, the Type and the clan; a control chunk's tail the batteries' fill and the request code; a component's head its state word and its level, its index its controller's record or its external part's | [17](../docs/17-saves.md#every-word-of-the-behaviours-chunks--read-and-measured) |
| M3 | the effects of the unit the camera rides are filed with the world's, depth-tested and cut at the world's near plane, 0.5 | the sprites in that unit's own manager go to layer 7, near 0.2 and the depth test off, after every sprite of the world and before the cockpit ([11](../docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)). The fifth slots themselves have their pass, near 0.05 and far 10, over the scene. `CShade` slot 15 (`0x100437a0`) writes `CShade+0xca8`, which clears bit 0 of the draw item's flags | [07](../docs/07-objects.md#a-layer-is-a-pass-and-the-cockpits-two-are-a-frustum-of-their-own--read) |
| M3 | a state's contacts are parsed, but their `0x100`/`0x200` conditions are taken as met (node life is not modelled) | `0x100` makes a state need its contact point's node intact and `0x200` destroyed, a walker's limping states; and a foot lands only while its node is intact, where here every contact is | [24](../docs/24-motion.md#section-1-is-the-animation-state-graph--read-and-measured), [13](../docs/13-control.md#section-1s-conditions-are-contacts--read-and-measured) |
| M3 | D is the largest span of the velocity box's switched-on axes | the largest difference between an axis's absolute max and absolute min, over all three velocity axes; D = 0 leaves the weight at 1 (no shipped state's weight changes) | [24](../docs/24-motion.md#playing-a-state--read-and-measured) |
| M3 | the invert constants (−1, +1) with an integrator that does not negate, and free look's yaw negated to undo the mirrored X; a turret's X row takes +1 | the game's mouse X invert is +1 and its integrator negates; on screen the two agree: mouse right turns right, mouse down lowers the sight, and Shift free look's vertical runs opposite | [14](../docs/14-controls.md#from-a-row-to-a-command--read-and-measured) |
| M3 | nothing pushes a target dummy: it rests on the ground, but the collision pass is not run for it | a unit has a contact record, and shares each push by the squares of the two masses, 8,025 kg on the small dummy and 74,538 on the big one | [24](../docs/24-motion.md#collision-between-objects--read) |
| M3 | no mover is stopped by a small face | a face flagged 8 whose shortest edge is short enough stops a machine of size class 3 or 4 (`Control.dll:0x1001deb7`, `0x1001deea`); the hero, class 2, is never stopped so | [24](../docs/24-motion.md#collision-between-objects--read) |
| M3 | a commanded machine's planner, a device's selector and an effect's time read the state step's turn over its length, a rate; a machine the Wizard drives has them read the spin written, as read | `+0x1d4`, which all three read, is the spin written, a fraction of the live turn rate that never passes 1, whoever drives: `IControl` slot 4 and the turret-led spin alone write it (`Control.dll:0x10004479`, `0x10014aef`, read at `0x100051e9`) | [24](../docs/24-motion.md#how-the-ai-drives-a-machine--read-and-measured) |
| M4 | every effect instance updates on every tick, seen or not, but for its jitters -- a light's five draws and header flag 1's on *t* -- which ask the instance's gate; the draw opens the gate with the pass or a level under 8, not for the eye inside the effect's sounds' sphere | an effect that is being drawn updates on every pass, as here; one that is not, once 100 ms have passed since its last update, behind a manager that waits for more than 100 unless its owner is drawn; the draw opens the gate for the eye inside its sounds' sphere too (`Effect.dll:0x10007dd0`) | [11](../docs/11-effects.md#who-hands-a-manager-its-time--read-and-seen) |
| M4 | every unit is struck in its rest pose: its animation is not played in the hit test | the nodes stand where the state's frames have them: every way in to a face runs the pose walk first and takes the node through its matrix | [24](../docs/24-motion.md#playing-a-state--read-and-measured) |
| M4 | each at that pace on a clock of its own, the life updates jittered by a register of their own seeded with a constant, the wait drawn once at each update; both run at every tick for the unit the player looks out of, and for 100 ticks after | a control system's life update and its power tick run one after the other on one tick, every 218.75 to 281.25 ms, jittered by one shift register seeded from the processor's clock (`Control.dll:0x1000c7f5`, `0x1000c7fd`, `0x10043228`) and stepped by every control system at every tick, the wait a fresh draw at each (`0x1000c74a`–`0x1000c7b5`); at every tick while `+0xd4` counts down | [13](../docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured) |
| M4 | an owner-only light on a unit's gun lights the whole unit, and one on a round nothing | a unit's parts are agents with a light manager each, and a round is one: such a light is for its own agent alone | [11](../docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured) |
| M4 | a bolt's sprites each span their cell once | the texture repeats every +32 along the beam, 5 on the hero's laser (`Effect.dll:0x10002e79`) | [11](../docs/11-effects.md#bolts-streams-and-fades--read-and-measured) |
| M5 | no Doppler shift | the game hands Direct3D Sound the listener's velocity and each sound's, at a Doppler factor of 1 | [11](../docs/11-effects.md#how-a-sound-is-heard--read-and-measured) |
| M6 | only a move of more than 5 sends a report: the progression is not handed the areals the play keeps | a unit also reports when its navigation areal changes | [34](../docs/34-progression.md#who-stands-in-a-route--read) |
| M6 | game time | the `Mission` handler is timed by `timeGetTime`, real time | [34](../docs/34-progression.md#when-the-mission-handler-runs--read) |
| M6 | the ambient variations' picker's two words start at 0xace1 and 0x1234 | they are the halves of one `ngiGetClocks`, the processor's clock as the game object is made (`iron3d.dll:0x10061ea0`), so the order differs from run to run | [34](../docs/34-progression.md#ambient-sound--read-and-measured) |
| M6 | a script's other calls do nothing and answer 0; Missions 01 to 03's scripts call none. Left: 16 and 17, a clan's resource totals; 65; and the others no shipped script calls | what each of them computes. Answering 0 is what the corpus sees of two: none of 69's 7 call sites names a destination, and none of the 16 designs `scream.trf` can reach has the guns 65 asks for ([16](../docs/16-research.md#what-function-41-does-for-a-clan--read-and-measured)) | [15](../docs/15-behaviour.md#what-the-functions-do) |
| M7 | a laid foot takes its current turn whole | the pose walk blends the turn before with the current one by the state's weight, and a contact whose node is dead goes back to level; on the twelve belts it makes no difference | [28](../docs/28-chassis.md#the-belt-lies-along-the-ground--read-and-measured) |
| M8 | a 16-bit xorshift by 7, 9 and 8 from 0xACE1, never repeating the last voice | the picker is the ambient variations' own (`iron3d.dll:0x1008e690`, called at `0x1008e859`, `0x1008e869` and `0x1008e879`): two 16-bit words, s0 ← (s0 << 1) ⊕ s1, s1 ← (s1 >> 1) ⊕ s0, the index s1 mod *n* drawn again while it equals the last. Both words start from the processor's clock (`0x10061ea0`), so only the shifts are to be had | [31](../docs/31-packages.md#the-wingman-menu-from-first-person--read-and-measured) |
| M8 | ready from the start, its barrels' recoil not played; a lobbed round's lift is applied at the shot | the gun's own follower joins the turret's list (`Control.dll:0x10009120`), so all but 19 of the 1034 shipped guns are mounted, lifted and ready only once their arm is out; a stroke sends the barrel's channel to 0.5, to 1.0 and back to 0 (`0x1002a190`) | [29](../docs/29-weapons.md#a-gun-is-ready-once-its-arm-is-out--read-and-measured) |
| M8 | a life per part: a dead unit destroys its other parts' roots, and a part's root, having no parent, is never knocked off | a unit's life system holds all its models' nodes under one root | [26](../docs/26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured) |
| M8 | the world clock's 0 for every model's track; a hash of the clock for mode 3 | a mesh material's track runs from its object's load: the wear loader stamps every entry with the game clock as it reads it (`World3D.dll:0x10003dca`), a manager per object (`AniMesh.dll:0x1000329a`), and nothing calls the stamp's setter, slot 4 (`0x10003ae0`), so a placed object is behind by its share of the load and one made in play is out of step with the rest; mode 3 jumps by `World3D.dll`'s own `rand()` from seed 1 (`0x1001749f`), and no shipped material is drawn in it | [07](../docs/07-objects.md#the-start-stamp-is-the-objects-load--read-and-measured) |
| M8 | a turret traces the point where its target stands | a trace takes the place where a target moving at its velocity, less the turret's own unit's, meets a round at the turret's lead speed (`Control.dll:0x10028933`), its fastest gun's round speed; a beam's 10,000 m/s leads by nothing | [29](../docs/29-weapons.md#the-lead-is-the-turrets-fastest-gun--read-and-measured), [30](../docs/30-turrets.md#aiming-and-the-camera--read-and-measured) |
| M9 | its bar shows full | a gun with no capacity has no level, ever: all three writers stand behind a capacity above 0, so the level keeps its 0. The five animals' guns are the only ones (`Control.dll:0x10029ae2`, `0x10029b25`, `0x1002a03d`) | [29](../docs/29-weapons.md#a-gun-is-a-capacitor-a-magazine-and-a-clock--read) |
| M9 | the running task names the order: none *no order*, standby *standing*, follow *following*, search *searching* (*capturing* for a capture), refit *refitting*, attack *attacking* | the order at the head of the unit's order list picks the line (`iron3d.dll:0x10076f90`); the engine keeps the task an order built and no queue | [31](../docs/31-packages.md#the-orders--measured) |
| M9 | the figure is always lit and the warning always grey | the figure is lit while the interface's mode is 0 or 1, and the warning is red for 3 s after *"Risk area! Landing impossible."* (`iron3d.dll:0x10063500`, `0x10062950`) | [35](../docs/35-hud.md#the-indicators--read-and-seen) |
| M9 | the command view marks units alone: a building selected or under the cursor has no marker | the building selected and the one under the cursor are marked too (`iron3d.dll:0x10034900`), none of nobody's, unseen by the clan or with a construction sphere up: a unit's brackets, frame, bars and name, with one icon, its Type's from the map, in place of the signs and the class icon | [25](../docs/25-sensors.md#how-the-game-colours-what-it-marks--read-and-measured) |
| M10 | subtitles show when the key is absent (the install sets 1) | **an absent key hides them**: the ini reader hands `GetPrivateProfileStringA` the default `error` (`iron3d.dll:0x10005513`, the string at `0x10102a70`), which reads as 0 | [21](../docs/21-briefing.md#when-it-runs--read) |
| M10 | every generic device's and radar's channels are played on every tick, seen or not | on every tick while the object has been drawn in the last 100 ticks, through `IControl` slot 8, `SetControlCalculationMode`, which its own render calls each frame it is in view (`Terrain.dll:0x10058e3f`, `0x10058e91`, `AniMesh.dll:0x1001505a`); otherwise only as each step starts, at the step's end value | [28](../docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen) |
| M10 | no sprite in the water's mirror under `REFLECTION_SHIFTED` | a sprite carrying bit 8 goes without the depth test while its effect's tested point is in view (`Effect.dll:0x10009930`), and the mirror's eye, under the ground and the water, has it in view wherever its line meets the water plane off the water: the landscape strikes a face from behind only where its flags word carries `0x8`, the water sheet alone (`Terrain.dll:0x1001dd56`). Such a sprite is drawn whole over the liquid and shows on the lake where it reaches past the shore. The answer is the instance's for the tick, taken by the first camera to draw it, the mirror's (`Effect.dll:0x10007f92`). The one such sprite the install's mirror holds is a tree's fall, the flash and fire of `exp_tree`, `exp_tree_30` and `exp_leaf`: none of the 1978 effects the placed buildings, trees and stones of the 11 liquid missions start carries bit 8. The scene keeps the mirror's answer within the tick for every instance the mirror asks (`Terrain.dll:0x1008445c`, `World3D.dll:0x10013d90`, `Effect.dll:0x10004d50`; nothing between asks again, the clock moved by the takt alone, `World3D.dll:0x10006ce1`), which the engine does, and which the Let's Play's *The Arrival* shows: a bridge's green sign light dark for 2.4 s with its pylon in view, as the mirrored eye's line to it is cut | [03](../docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured) |
| M11 | the holds are worked out from every child each tick; the capsule each is measured against is read (`IJointMesh` slot 5, `AniMesh.dll:0x1000fd60`) | `CBuilding` works them out as each child moves (event 1, `Terrain.dll:0x10059f40`) | [24](../docs/24-motion.md#walking-into-a-building--read-and-measured) |
| M11 | a footing corner shares its record with every footing face of its tile at its place | the match compares the corner's second UV pair too, which the basement builder never writes: the stack leaves a first corner the piece builder's last y, a second its own site's address and an apex its edge's (`Terrain.dll:0x10002df7`, `0x10002ef6`), so within a tile first corners share with first, second with second, and an apex with none. Which is which is the order of the game's quad-edge list | [03](../docs/03-terrain.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured) |
| M11 | one colour, the light grey `0xffc8c8c8` the recording reads; a load row and the idle name field the gradient's middle | the game hands the font a gradient down the glyph: `0xffc8c8c8`, white, `0xffc8c8c8` on a selected row and `0xff323296`, white, `0xff9696fa` on the rest; a load row's and the idle name field's are gradients too | [37](../docs/37-designer.md#the-rows--read-and-seen) |
| M12 | a live builder can build | the Build rows want the builder's beam intact, its type-30 component's value `0x52` above 0 (`iron3d.dll:0x10076da0`) | [32](../docs/32-builder.md#building-a-building--read), [31](../docs/31-packages.md#the-wingman-menu-from-first-person--read-and-measured) |
| M12 | function 15 answers 1 for a build whose start the factory refuses for the design it draws, and refuses a unit without its leave to be ordered as its contact last read the live top; the order reaches the unit's tasks after the progression's tick, its head held by the progression from the call | a start that fails -- a scheme that will not open, a chassis too big, a part not researched -- answers 0, all inside the call; the leave is the flag `0x800` the unit takt keeps (`Behavior.dll:0x10004b1f`-`0x10004b48`), refused since 2026-12-20 | [34](../docs/34-progression.md#what-the-scripts-ask--read-and-measured-1), [34](../docs/34-progression.md#the-convoys-two-raids--read-and-measured) |
| M12 | the software cursor's four phases from `new_ui1` are drawn whatever the setting, and the system's hidden | with `Iron_3D.ini`'s `FORCE_SOFTWARE_CURSOR` at 0, on a device that renders in a window, the display's slot 12 picks the system's cursor, each state's `HARDWARE_CURSOR` `.ani` (the install's file sets 1) | [40](../docs/40-command-mode.md#the-displays-slot-12-the-system-cursor--read-and-measured), [40](../docs/40-command-mode.md#what-command-mode-draws--read) |
| M12 | eight points on the building's sphere, pushed out by 30 | one point for each vertex of the building's contour, its `.bas` outer ring, pushed out from the ring's centroid by 30; eight about the construction sphere while it runs (`Behavior.dll:0x1000a611`, `0x1002e105`). The play has held the ring since 2026-12-13, to cut the areals with | [31](../docs/31-packages.md#the-patrol-tick-by-tick--read) |
| M12 | the areal under the point, a flyer's none, as the follower's spot; the pasture pick and its timer on a 32-bit xorshift of the play's | the walk is `MWalker::SetTarget`'s (`Behavior.dll:0x10001960`, `0x1003bad0`), which takes a point once the search finds the way to it (`0x1003bfdf`); the pick and the timer are `ArealMap.dll`'s `rand()` | [31](../docs/31-packages.md#migrate-an-animals-pasture--read-and-measured) |
| M13 | every list holds its 750 ms out | an AI-run unit's list on the maps is made again before its radar's 750 ms: the AI's own ask under another class mask throws the answer away, every 0.45 to 1.9 s by the game's random stream | [35](../docs/35-hud.md#the-panel-in-the-cockpit--read-and-seen) |
| M14 | a look is see-through when any of its phases has an ambient alpha below 1, decided once | the mesh draw asks the phase it draws that frame (`Terrain.dll:0x1004555e`): `FIRESTORM`, the one material of 905 whose alpha moves, is see-through only while it is below 1 | [07](../docs/07-objects.md#what-a-blended-batch-writes-and-the-alpha-tests-reference--read) |
| M14 | every part a unit has in the air is taken out of it as its dock starts to serve it | each goes as its own node is restored: the dock's gain runs the node update with its restore flag set (`Control.dll:0x1000e9c2`, `0x10010ba0`), and the stage walk then drops the flight of a node no longer destroyed (`0x10011220`) | [26](../docs/26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured), [27](../docs/27-ownership.md#what-a-dock-gives--read) |
| M14 | a building's shield takes the level its batteries serve its efficiency at, and its shield's and deflector's draws come out of no battery | a building's fight shield and deflector draw on its batteries with everything else on their channels | [23](../docs/23-economy.md#bots-spend-power-through-the-same-code-priced-by-part--read-and-measured), [26](../docs/26-damage.md#power--read) |
| M14 | a building's KPD is its efficiency times the share its batteries serve, its efficiency part always intact | KPD is asked as `0x300`, so the value getter multiplies it by the life left in the part's node too (`Control.dll:0x10021d00`), and a damaged centre, factory or mine works the slower, and a destroyed part's at 0; Part 6's research at 0.40 needs none of it | [23](../docs/23-economy.md#efficiency-is-a-buildings-size) |
| M14 | the battery pays for the shield on the unit's power tick and the shield recharges every frame at the level that tick served | the recharge too is on the power tick | [26](../docs/26-damage.md#power--read) |
| M14 | a part whose socket is destroyed, or steps up a stage, has its node 0 destroyed where it stands, so its nodes explode and go there rather than in the air | a unit's parts share one life system, so a part hanging on a knocked-off socket flies with it | [26](../docs/26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured) |
| M14 | it keeps its direction and follows the bubble's centre | a shield flash rides on node 0, and turns with the unit | [26](../docs/26-damage.md#what-a-shield-hit-draws--read-and-measured) |
| M14 | the attitude a hit lowers is modelled, on the read figures, and so is the call for help; the clan takt's 0–999 ms jitter uses a 32-bit xorshift a clan | the jitter is `ai.dll`'s own `rand`, never seeded, one stream that every clan's takt, function 70 and the design pick's draw all step, the first jitter 41 ms ([34](../docs/34-progression.md#when-the-mission-handler-runs--read)) | [25](../docs/25-sensors.md#clan-relations-the-files-words-straight-through--read-and-measured) |
| M14 | the machine's own radar scan stands in for the module, read afresh each takt; the fire control and the engagement pick from it alone, so a unit with no radar picks no target of its own, while a search still looks over the clan's areal map, which the engine keeps whole | the behaviour's radar module re-reads its machine's contacts every 0.45 to 1.9 s into a hostile and a friendly list, and reports its place to the clan's areal map every 2.0 to 4.9 s (`Behavior.dll:0x10023240`, `0x1002355f`) | [25](../docs/25-sensors.md#what-the-ai-does-with-it--read) |
| M14 | the first of the 77 spots on a walkable areal (any, for a flyer); one the search then finds no way to is refused by the walker, and the unit holds | `SetTarget` takes a spot for Follow me only once the path search finds the way to it | [31](../docs/31-packages.md#what-each-package-does--read) |
| M14 | every task that moves or fights takes the base's, which lets one through while a dock is reachable; standby, shutdown, the escape and a refit already running answer 0 | all twenty tasks' answers to a refit, each the class's slot 12. The engine is right but for one: an upgrade takes the base's only in its first two states, and answers 0 after (`Behavior.dll:0x10033200`) | [31](../docs/31-packages.md#between-orders--read) |
| M14 | the landscape's drawing is cut to the outer contour by a mask, a texel at a time, not re-triangulated, under every building the mission places or the play makes, and a buried apron 2 units past the contour, sunk 0.5, covers the mask's edge (the ground's queries are cut as read); every placed building stands at its mission height, and one the console's `bcreate` makes is set down on the mean of its contour over the faces uncut | the insertion re-triangulates each face the outer contour cuts and keeps its triangles outside it (`Terrain.dll:0x100133d4`), and a building is set down on the mean of its contour over the landscape the buildings before it have cut, which puts all 154 placed without the start flag on it | [03](../docs/03-terrain.md#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured) |
| M2 | a robot's shadow takes the sun's main light alone | every point light switched on, not owner-only, of range 10 or more that reaches the robot's sphere adds the way from it to the sphere's centre, its z set to −0.3, scaled by its strength there and its range over 2 r held to 2, and offers its strength × 1.5 as the weight, the largest of which is taken (`Terrain.dll:0x1005111c`–`0x1005155e`): a lamp near a robot pushes its shadow away | [07](../docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured) |
| M4 | a point light's disc is laid over the shipped faces whole or not at all, by where a face's centre falls against a building's contour, and over the footings' bands | every face the cell draw reaches lets the disc on, field 0's `0x200` copied by the landscape's face query at each ask: the shipped faces, a footing's `0x300`, and the pieces of a cut face outside the contour, which keep its flags | [11](../docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured) |
| M20 | a set on the help screen's *Controls* page holds the engine's own *Customize controls* commands, each with every key it has and a chord named whole | every binding of the set's `.man` file in its order, one pair each, the command in `Command.dsc`'s words and the binding's key alone, its modifier not named (`iron3d.dll:0x1006903d`–`0x10069094`, `0x1003b0d0`) | [35](../docs/35-hud.md#the-help-screen--read) |

### Settled

Nothing is left to read of these, and no engine pass will close them: a random
stream every caller in a module shares, a clock, a mixer or a driver that is
not the game's, or memory the game never fills. The stand-in stays.

| milestone | what the game has | stand-in | see |
|---|---|---|---|
| M6 | A `BOOL` default that is neither `TRUE` nor `FALSE`: the loader reports it and leaves the value's four bytes as the allocator gave them (`ai.dll:0x10013938`) | 0; no shipped declaration is a `BOOL` | [15](../docs/15-behaviour.md#how-a-default-becomes-a-value--read) |
| M6 | A formula the parse refuses, or whose postfix leaves the evaluator short of an operand or with more than one value: an arm short of an operand takes what its locals last held, and a run that does not end on one value leaves the statement's destination the local its caller never had written (`ai.dll:0x10015d1e`, `0x10016025`, `0x1001235f`) | the formula is refused as its script loads, and the script with it; every shipped formula parses and ends on one value | [15](../docs/15-behaviour.md#the-parser-a-shunting-yard-and-four-functions--read) |
| M6 | Function 18's ring of recent sites is stamped with `timeGetTime`, real time, and each lets go 60,000 ms after (`ai.dll:0x1000fb60`); the clan areal map's snapshot it keeps its sites off buildings by is at most 5.9 s old | game time; the buildings as they stand | [15](../docs/15-behaviour.md#function-18-puts-a-building-site-on-a-spiral-about-the-base--read) |
| M1 | Whose light list the cloud layer is lit with: the item takes the list the shade last gathered, the last drawn object's or cell's, point lights and all | the sun's two lights alone, which is what any list comes to: no point light's range reaches the cap but the lightning's, 4000 ± 200, and that only from a strike 5341 away on ground more than 80 above the eye, for under a hundredth of its colour | [10](../docs/10-sky.md#the-clouds-are-lit-and-fogged-on-a-range-of-their-own--read-and-measured) |
| M1 | Where the sky's layers stand in their slide: the time since the sky's `+8`, which nothing writes (`Terrain.dll:0x10078180`, `0x10079720`), so it holds what `HeapAlloc` left there (`0x1008ea30`), taken from `World3D.dll`'s game time, `timeGetTime` less the pauses (`0x10006c11`–`0x10006c44`): the machine's uptime | the slide starts at the sky's clock's 0, the briefing's camera's first frame | [10](../docs/10-sky.md#the-layers-drift--read-and-measured) |
| M2 | Which twenty robots take a frame's shadows: the first twenty the landscape's draw reaches, in a set it fills every frame keyed by each object's interface `0x18`, so in the order of their addresses in memory (`Terrain.dll:0x1001c593`, `0x10024660`, `0x1001c7d2`), which the allocator sets | the twenty nearest the eye | [07](../docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured) |
| M4 | How long the machine had been on, which the effects' clock and every machine's count from: `timeGetTime` less the pauses, kept as a single, so it goes by 1 ms up to 4.7 hours, by 8 after a day and by 32 after four (`Effect.dll:0x10003d68`, `Control.dll:0x1000787a`), and with it an effect and a unit hop, a still effect's particles stand up, and the end of a state's step is rounded, so that a unit or a round goes faster or slower than its speed; seventeen of the nineteen recordings' machines had been on for over 4.7 hours, five of them for over 18.6 | 0, a machine just switched on, or what `--uptime HOURS` says; a stream's stamps go by it, and the steps of every machine, the strokes and waits of its guns, which wake by the tick's time as that clock has it, and the flight of every round; what is drawn goes on the play's own clock, and the devices' steps and a construction's states keep their lengths | [11](../docs/11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen), [24](../docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard) |
| M4 | Which streams a light's jitter draws from: the game takes the alpha, blue, green and range from the light emitters' module-wide state and the red from the bursts' | all five from a state the instance keeps for its lights, in the game's order: the game's two are stepped by every light and every burst in the process, which no one instance can follow. The pace is the game's: every tick while the effect is drawn, every 100 ms while it is not | [11](../docs/11-effects.md#a-lights-jitter-is-five-draws-an-update--read-and-measured), [11](../docs/11-effects.md#the-generator--read-and-measured) |
| M4 | Which draws the game's generator makes, now that the generator itself is read: its thirteen states are module-wide and a burst's spawn draws are not reproducible from an instance | the game's own shift register, but seeded per burst so a redrawn frame gives the same particles | [11](../docs/11-effects.md#the-generator--read-and-measured) |
| M5 | The weather's random draws: where a particle spawns and when and where a bolt strikes come off `Terrain.dll`'s one C-runtime `rand` state, seeded 1 and shared with every other caller in the module, and the snow's flutter off a generator seeded from the clock | the weather keeps states of its own of the same two generators | [10](../docs/10-sky.md#the-weather--read-and-seen) |
| M5 | The curve Direct3D Sound's own mixer pans on between the middle and either side, which is in no file of the game's: every buffer asks for plain stereo panning (`DS3DALG_NO_VIRTUALIZATION`), which Microsoft documents as one speaker alone at 90° and blind to height | the sine of the bearing in the listener's level plane, the camera's front and top | [11](../docs/11-effects.md#how-a-sound-is-heard--read-and-measured) |
| M6 | What a node naming a variable, operand, formula or handler that does not exist reads | the node does nothing; a switch to no handler ends the run; a run stops after a million nodes | [15](../docs/15-behaviour.md#how-a-handler-runs) |
| M8 | The behaviour's two random sources: `Behavior.dll`'s own `rand()`, never seeded and stepped from 66 places (`0x1004ce3c`), and a pair of 16-bit words started from the processor's clock (`0x10066bfc`, `0x10014524`) | a 32-bit xorshift | [31](../docs/31-packages.md#what-each-package-does--read) |
| M10 | What a signed byte of the water's `V8U8` bump map stands for on the device; the matrix is read, 0.01 on its diagonal | 1 at 127, so the largest offset is 0.01 × 64 ÷ 127 of the box | [03](../docs/03-terrain.md#not-established) |
| M14 | How often the game frame runs, which paces a unit's zoom by 0.1 an update and the outer camera's ease: as fast as the machine draws it, which no file sets -- full-screen, the display's refresh, its frame flipped with `DDFLIP_WAIT` alone, and windowed, nothing waited for ([11](../docs/11-effects.md#not-resolved)) | once a 60 Hz tick, the rate Mission 01's recording's zoom fits | [30](../docs/30-turrets.md#not-established) |
| M14 | How long a mission's load goes on once the clans' `Init` has started their distributors' clocks (`ai.dll:0x10001af9`): all of it, and the briefing after it, is the first distribution step's `dt` | 1 s, and the briefing | [23](../docs/23-economy.md#how-often-and-where-it-settles--read-with-a-derived-settle-point) |
| M14 | How many tracks the install's `winmm.dll` reports for its `MUSIC` files | the highest `TrackNN.ogg` present; a track with no file is not audio | [34](../docs/34-progression.md#music-the-cds-tracks--read-and-measured) |
| M14 | How `CD_VOLUME` and `SFX_VOLUME`, each a share of a mixer control, become loudness | a volume is the share of the wave's height that is heard, half of it 6 dB down, the music's and the sounds' alike | [34](../docs/34-progression.md#music-the-cds-tracks--read-and-measured) |
| M14 | The walker's random source, `Behavior.dll`'s `rand()`, which scales each link's cost and places a corner of a walk round a sub-areal that finds no depth inside it (`0x10041e85`) | a 32-bit xorshift the play keeps | [24](../docs/24-motion.md#the-global-path--read-and-measured) |
| M14 | What the AI's design pick draws on: `ai.dll`'s `rand()` plus the millisecond clock | one stream a clan; the distribution is the game's, one index in spread + 1 each | [15](../docs/15-behaviour.md#function-69-sets-how-sloppy-the-ais-design-pick-is--read-and-measured) |
| M18 | The one float `SELECT_BEST_RANGE` scores, the design record's `+0x11c`, which the store's own fill never writes; the other five arms are read | it scores every design 0, so the ranking keeps the store's order. No shipped raise passes `SELECT_BEST_RANGE`: the corpus's 108 are 65 `SELECT_BEST_COMBAT`, 42 `SELECT_FASTEST` and one `SELECT_SMALLEST` | [15](../docs/15-behaviour.md#what-each-select_-scores--read) |

## Departures

A departure is where the engine does something the game is read *not* to do,
for comfort. Each is marked in the code as `// DEPARTURE: docs/NN#section`,
has a row here, and a switch that restores the game's behaviour.

| what the game does | what the engine does | switch | see |
|---|---|---|---|
| A building's guns fire on whatever its fire control traces, however far below its turret the target stands, so a bunker's lobbed flames reach a unit at its door or inside it | a building's guns hold their fire on a target lower than its turret's pitch channel lets its sight look — −15° on the Small Bunker's, about 40 m out from it — while its turret keeps tracing it | `--fire-below` | [29](../docs/29-weapons.md#how-the-ai-fires--read) |
| A capture changes only the unit's clan, SuperAI and areal map, and gives it no order, so a captured bot engages a hostile within 500 on its own | a captured bot is given Standby, and holds until the player orders it or drives it, the take emptying that order as it empties any | `--capture-idle` | [27](../docs/27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured) |
| Losing an HQ whose command view stands on the player's own telepresence in it leaves the stack's front naming a record already freed, no unit driven and the dead HQ's camera drawn until Esc; and a right click that drops the selection in a command view drops the unit or building the frame's tests ask, so a view whose HQ or bunker has only lost its turret stays | both places of a lost HQ are rolled back, to the view below, and a view is asked whether anything is selected or not | none: there is nothing left to drive or to see | [39](../docs/39-boarding.md#what-the-frame-rolls-back--read) |
| The HUD's 640 × 480 layout and the outcome panel scale by the screen's width over 640 across and its height over 480 down, so on a wide screen they stretch | the layout scales by the height alone and each element keeps its pin to the screen's edges: the panels in the bottom corners, the weapons at the top right, the radar at the bottom middle, the reticle and the wingman menu's rows in the middle; the warbot designer keeps its shape centred, over a black ground across the window | `--stretch-hud` | [35](../docs/35-hud.md#how-the-radar-draws--read) |
| A won mission stays in the player's hands under its panel until Esc, and a failure after the win replaces it | what the player holds comes up, no key or mouse is taken but Esc and the quick load, and the win stands | `--play-on` | [34](../docs/34-progression.md#after-the-outcome--read-and-measured) |
| The menus come back on the row of the mission just played, whatever came of it | after a campaign's mission is won they come back on the next one's row, and after its last on the next campaign's | `--same-row` | [34](../docs/34-progression.md#the-two-branches-and-what-leads-to-the-next-mission--read) |
| By default the arrows walk, Page Up and Page Down climb and sink, and F, A and R are the friend, the auto-driver and the repair; the cruise speed and the turret lock are on the keypad alone, and the quick save and load on F7 and F8, which are the music's on a Mac | W, A, S, D, R and F walk, climb and sink as well as those, with T, Y and G for what they were; and each of the last has a second key that the game binds to nothing: `=`, `-`, Backspace and `/`, X, and K and O. Keys somebody has changed in the game stay as they are | `--game-keys` | [14](../docs/14-controls.md#the-keys-the-engine-has) |
| *Customize controls* writes the install's `.man` files and tables, with one key for a walk on foot and another aboard, and lets two commands have the same key, in red | the player's keys are `keys.man` in their own data folder; a command has the same key on foot and aboard, and a key is one command's, what had it before being red if it has no other | `--game-keys` leaves the file out | [43](../docs/43-shell.md#customize-controls--read) |
| F1 opens the help screen on the page it was last on, the mission's at first, with a message in the box saying to press it to see more | with a message in the box it opens the message history, at its end | none | [35](../docs/35-hud.md#the-help-screen--read) |
| Esc is taken for a wingman menu left open into a command view or a building's screen, where it does nothing, and so does not lead out | the menu is passed over there | none | [31](../docs/31-packages.md#the-wingman-menu-from-first-person--read-and-measured) |
| The *Video options* have eight rows and none for a window, which the ini alone asks for | a ninth under them switches fullscreen, and the page's icons stand a row lower | none: the eight stand where they did | [43](../docs/43-shell.md#the-video-options) |
| A lode nobody has found shows its plume from the moment the mission loads | it shows once it is found | none | [32](../docs/32-builder.md#a-mine-must-stand-on-a-lode) |
| Switched away from, a mission goes on unseen, about ten passes a second | it stands still, its briefing and its sounds with it, and goes on from there once the window has the keyboard back | `--run-on` | [14](../docs/14-controls.md#leaving-the-window-lets-every-key-up--read) |
| A win is written to the install's `MISSIONS/dispatcher.ini`, and the menus open by it | both are done with a file of that name in the player's own data folder, and the install's is not read | `--save-to-game` | [43](../docs/43-shell.md#which-missions-are-open--read) |
| A save slot never used is named *empty*, which a name typed into it starts with | it opens blank, and a save given no name takes its mission's | none | [39](../docs/39-boarding.md#the-game-menu--read) |
| The menus' *Load game* lists each save by its name alone | its mission's name comes after it | none | [43](../docs/43-shell.md#load-game--read) |
| A load clears every behaviour's task stack and gives the unit's orders again from the start, and a builder's build, its construction sphere and an upgrade not at all | every unit goes on with its tasks as they stood when it was saved, those three half done among them | none: the engine's saves are not the game's | [17](../docs/17-saves.md#the-engines-own-saves) |
| A building being placed is drawn through the ground, its footings and the buried rooms its portals name with it | what of it lies under its ground plan's ring, where the ground will meet it, is not drawn | none | [32](../docs/32-builder.md#the-model-under-the-cursor) |
| On a computer on for over 3.1 days a state step of 10 ms, a laser's among them, ends where it began, and the tick that plays it never ends | with `--uptime` of so long, such a step takes the least its clock can move by | none: the game's is a hang | [24](../docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard) |
| Save writes a design into the game's own `units/<name>.dat` | save writes `<name>.dat` to `openparkan/units` in the player's own data folder, as an install need not be writable; load lists that folder as well as `units/` | `--save-to-game` | [37](../docs/37-designer.md#the-buttons--read-and-seen) |
