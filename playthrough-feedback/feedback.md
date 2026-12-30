# Campaign 00

## Terrain

- [x] Terrain cutout for buildings is jagged now, make it into a nice contour
  - Fixed 2026-12-30: the drawing hid the ground by a mask of half-metre squares, and its edge went by their steps. The mask tells the distance to the building's contour now and is blended, so the edge runs straight along it (docs/03, "What openparkan does")

## Mission 01

- [x] z-layering of leaves (seems reverse - leaves in front are hidden behind further leaves)
  - see 1-layering.png
- [x] left-right strafing should be reversed when moving backwards. Left should go 225 deg, right 135 deg.
- [x] Running on left/right bottom panel is jerky - can you smoothen the movement?
- [x] Laser beam duration is too short - it should fire between 500-800ms with a red beam
  - see 1-laser-beam.png
- [x] Explosion sounds should dampen with distance
- [x] Add Zoom mode (with z key), that zooms in. Images in directory
- [x] Add camera toggle mode (with c) - 5 positions total, right near, right far, left far, left near, back. All with small movement of camera in about 200ms. Images in directory
- [x] Light behaves very strangely on the surfaces, seems to be hidden behind them
- [x] Selecting a guided weapon should show additional homing indicator coming to the crosshair for the duration of the homing, and two sounds should play "homing" and "locked in"
- [x] Tilda should show a stylized menu and not show bots ids. See 1-orders.png
  - [x] The menu should be centerer to the window size
- [x] Bots should play a sound "selected" when captured from neutral clan
- [ ] There is additional unnecessary sound being played on repeat when hero is selected
  - 2026-12-13: most likely gone since 2026-09-15 (`1a302b5`), which silenced the hero's breath: a loop of `H_breath.wav` 0.6 m from the ear, there with the hero in hand and not aboard a bot. What still repeats in the hero's cockpit is the radar's ping every 1.5 s, which the recording has too, and is there aboard a bot as well. Not listened to since: standing still on Mission 01, is there anything but the ping, the music and an ambient sound every 10 to 19 s?
  - 2026-12-18: the breath sounds again, as the game plays it: one loop 3 m under the mouth, 3.2 m from the ear, at a third of whole (−10 dB), where the silenced one had been whole at 0.6 m. Chosen over the silence; worth a listen on Mission 01.
- [x] There is still no background music being played in the background
- Warbot movement
  - [x] When turret rotates, the yaw axis should slowly turn towards the turret direction
  - [x] Turret pitch should not affect altitude - only altitude up and down buttons (R/F)
  - [x] Speed of the warbot seems too high - 112, when in the video it's only 40
  - [x] There's no sound of the engine when inside the flying warbot

## Mission 02

- Mechanics
  - [x] Charging station does not work inside Factory, when I step on it
  - [ ] Capturing a Factory jumps me to the middle of the control panel, at this moment the building menu should show up. Today it's too long. It should take about 3s.
  - [x] Warbot escaped from factory passing through the wall. Make it respect collisions and door opening
- Visuals
  - [x] Factory chimney animation is too fast and yellow instead of black smoke
    - 2026-09-30: its streams also run at half pace now, and each puff takes its own far end and size, as C03 M01's volcano was measured against Part 5 of the let's play (see Campaign 03)
    - 2026-10-03: the half pace is taken back, here and on every load group's streams (see Campaign 03): measured again, the recording's volcano runs at the pace its block gives, and nothing read slows a building's stream. Not looked at again in play: whether the chimney still reads as too fast
  - [x] Interior icons - computer, charging station - should be glowing green, are grey now
  - [x] Lights in Factory do not lie on normals of the building, see (factory-lights.png)
  - [x] The interiors of Factory lie beneath a black color. Until you step in you don't see the next segment
  - [x] A door is not visible from the outside
  - [x] Shooting a door should open the door
  - [x] Door opening sound is barely present on a Factory (works well on Alien Power Plant).
  - [x] Charging station has its own effect and sound
- Bot Designer Screen
  - [x] Quality of life - on each tab (weapons, ammo, systems), selecting an item by choosing an item should cycle the list on the left to the next item. So I pick 1st weapon, left list changes to slot 2

## Mission 03

- Visuals
  - [x] The Large Factory's chimney smoke shows dark and crisp through the lode's plume in front of it (seen in play, 2026-09-30)
    - The engine drew every additive effect sprite first and every see-through one after, whatever their distance, and effect sprites write no depth
    - Fixed 2026-09-30: every effect sprite is drawn far to near, as the game's type-3 layer 6 files them (docs/11, "Effect sprites are drawn far to near"), so the nearer plume lies over the smoke

# Campaign 01

Missions 01 to 03 checked on 2026-12-24 against "Let's Play - Parkan: Iron Strategy, Part 1 "The Arrival,
Outflanking Maneuver"" (9_rcJkRzgZQ), which plays all three to their ends, with no quick load. The
recording is on medium and its machine has *EMBM* off; the engine was run the same way.

What already matches:

- Mission 01's briefing at 47 moments: the camera, the cuts, the fades, the subtitles, the farm, the lamps,
  the geysers, the fires, the ship, the hospital room and the armoured men; the portal's light and field,
  which pulse once a second and drop out for a frame each time; the red flash every 10 s
- Mission 02's briefing at 18 moments, with the wreck's blinking windows and the spark on the pipe, and
  Mission 03's at 21, with the bunker, the factory and the generator. The fades and phases are within 0.5 s
- both objectives screens; the view under them, 24.4° up; the first cockpits' weapons, counters, radar and
  wingman; the names of all the units the recording targets
- Mission 02: the two patrols met along the recording's way at its times (TSW-2 at 230 m, 12 s in; SWW-3 at
  1:56), *"Vacant vehicle detected..."* inside 250 m, the first objective when the last enemy dies, and the
  win a second or two after the vacant SWW-1 is taken
- Mission 03: the bunker's capture opening command mode with *"Excellent, captain..."* after it, the
  factory's opening its screen on the *TFW-X Warrior*, and each capture's objective within 2 s

Not compared: the sounds, the fights blow by blow, the dock's service (14:20), the orders given to the two
bots taken at 15:25, the enemy taking the factory back (17:54) and the animals' objective, which the
recording leaves undone.

Mission 04 checked on 2026-12-24 against "Let's Play - Parkan: Iron Strategy, Part 2 "Unstable Equilibrium""
(LjjOqRyCV7o), which plays it twice: from the campaign menu on the normal level, with three quick loads,
given up at 16:33, and again on easy from 16:52 to its win at 25:59. The briefing's lead-in, camera, cuts,
fades and subtitles at 29 moments; the objectives screen, the view behind it and walking while it is up;
the first cockpit's weapons, counters, wingmen, target, radar and map; the own bunker's pod, its green mist
and the 3 s or so it takes; the figures on the Battle units and Factory pages; the grass's colour through
the day; *"Building is captured"*, and the assistant's words on the factory a second later and only once;
the captured factory's screen and its inside; the enemy's names from MTW-1 to SSW-9; and the end's panel
already match the recording. So does what the clans do. The Medium Factory makes a small unit in 35 s and the
Small Factory in 60. On normal the enemy takes its factory back (25 to 152 s after its loss on four walks
of the engine, 86 s in the recording); on easy it does not. The two SWW Warriors sent to the Outpost at the
start on easy take it 45 to 54 s after the order on four walks of the engine, 68 s in the recording.

Two known choices of the engine show here and are not listed below: its words grow with the window, where the
game's stay the font's own size, and the wingman menu is centred, 9 of the layout's 640 to the right of the
game's x 220.

Not compared: the cockpits of the small warbots taken over (SFW-3, SWW-1, SFW-12), their speeds and their
fights, the repair in the factory's red room (20:10–20:25), the captured enemy bunker's command view (24:04), the
Teleport's field, the sky at dusk, and the time from the last objective to *MISSION COMPLETE*.

## Mission 01 - The Prologue

- Visuals
  - [x] Hills stand behind the portal in the briefing where the recording has open sky (briefing time 28-44 s, 2:33-2:49)
    - The game draws nothing of the world past 700 m; the engine draws all of it, the far part in the fog's colour. It is so in every mission, wherever the ground is seen from further off
    - Read already (docs/10, "Nothing of the world past 700 is drawn"). An older recording of the same briefing, GOg6Dy_K-F8, shows the same sky. Fixed 2026-12-24: the world is drawn from 0.5 to 700 m, as each of the game's passes draws it

## Mission 02 - The Arrival

- Visuals
  - [x] The first subtitle has a hole for the first letter of *"Askold"*, twice (5:33-5:44)
    - The shipped line has `À` there (`U+00C0`), left over from the translation. Its byte is the Cyrillic А of the game's font, so the game shows an A. The engine found no such letter and left a blank (docs/12 has the byte). Fixed 2026-12-24

## Mission 03 - Outflanking Maneuver

- Mechanics
  - [x] The AI counts cannons and lasers as almost nothing when it weighs a unit
    - In the recording TSW-6 is still about 100 m from the bunker 1:57 into play (13:07). In the engine all six free warbots leave their posts in the first seconds to guard the factory, TSW-6 and TSW-7 among them
    - Cause: a gun's damage is read as its round's hit points plus its explosion's damage (docs/14, "Ids 5 and 6 are damage a second"; docs/15, "What a strength is"). The engine takes the explosion alone, which is 1 for every bullet (`Robot::fit`, `round_damage`). A 37 mm shell counts 1 in place of 100, and a spider is worth 0.12 in place of 8.3. The hits themselves are right
    - The factory's guard asks for a strength of 25, so it takes every warbot there is. In a trial with the read figure it takes four, in two steps, and TSW-6 and TSW-7 stay until about 0:45, when the generator's guard calls them. What keeps TSW-6 there longer in the recording is queued in OPEN-QUESTIONS
    - Closed 2026-12-24: it is the bunker's own guard. The game counts only units as holding a place and the engine counted buildings too, so its bunker never asked for one (docs/15, "What a place is held by"). TSW-6 is by the bunker at 1:52 in 27 of 30 runs now, and was in none
    - It weighs on every mission whose AI sizes a group or picks a target by strength. Fixed 2026-12-24
- Visuals
  - [x] The factory's screen lies under a white veil, which the recording does not have (17:20-17:23, 18:09)
    - It is the glass of the hero's own visor. The screen draws the hero whole, seen from their own eye, and the engine cuts what is nearer than 0.1 m, the eye's own figure, where the game's passes cut at 0.5 m (docs/10, the table of passes). In a trial with 0.5 the veil is gone and the picture is the recording's
    - All four factories tried have it: this one, Campaign 00's Mission 02, Mission 04 here and Campaign 02's Mission 01. The briefing, command mode and the fallen hero's view were given the 0.5 on 2026-12-23; this screen uses the hero's eye and was missed. Fixed 2026-12-24 for every view; the cockpit has a pass of its own now, from 0.05 to 10 m, over the scene, as the game gives it

## Mission 04 - Unstable Equilibrium

- Mechanics
  - Nothing found that differs
- Visuals
  - [x] The target panel shows no shield sectors for a building. In the recording the Small Bunker has all six, green, from the first cockpit on (1:22), and so have the Medium Factory and the Small Outpost, turning red where they are shot down (the factory's top and right at 5:21, its top at 19:20); the Small Generator (2:20, 10:16) and the Teleport (21:09) have none
    - Read already: a target with a fight shield and a deflector shows them (docs/35, "Shields: six sectors"), which 61 of the 76 building assemblies have, and no generator or teleport (docs/26). The game's test has nothing about buildings in it
    - The engine asked only units what they carry (`play.rs`, where a building's `designation` is left at its default)
    - Fixed 2026-12-24: the panel draws the sectors of the target's own shield, which is there exactly when it has both devices, so a building raised in play shows them too
  - [x] The Energy row's figure is white, should be the label's green (1:27, 1:40, 2:06, 5:06, 5:46, 24:05)
    - Read already: `#80ff80`, and `#ff3232` at 0 (docs/36, "The resource rows"). The engine's comment had white as *seen*; at this recording's 4K the figure is green every time
    - Fixed 2026-12-24
  - [x] The words of the Ore and Energy rows, and of the wingman menu, lie over the satellite map. In the recording the map covers them: on a captured factory's screen the two rows show dimmed through its green (3:15, 7:45), and so do the ends of the wingman menu's rows in a cockpit (4:00, 19:11, 19:41)
    - Read already: the map is drawn after the panel (docs/36, "What is drawn"). The engine put the rows' pieces under the map but drew all of the HUD's words after all of its pieces
    - Fixed 2026-12-24: the map, and what the game draws after it, goes over the words laid before it. So does the message box over the wingman menu's
  - [x] The two arrows beside *Orders* on the Battle units page are white with their lamps lit. In the recording they are grey and unlit every time the page is up (1:40, 1:50, 2:06, 4:55, 12:20, 16:10, 17:15)
    - Read: both are drawn with variant 0, off and `#808080` (`iron3d.dll:0x1007b1e0`, the calls at `0x1007b2dd` and `0x1007b317`), and they do nothing when clicked (docs/41). The engine drew variant 1 (`commander.rs`)
    - Fixed 2026-12-24
  - [x] The *Orders* strip's two ends, and the left end of each order row under it, are the bright rimmed `ending_text`. In the recording they are the plain dark `ending_stub` (1:50; found while fixing the arrows)
    - Read already: `0x1007b276`, `0x1007b32d` and `0x1009c8b2` (docs/41)
    - Fixed 2026-12-24

# Campaign 02

Checked against "Let's Play - Parkan: Iron Strategy, Part 3" (UfyUzq8k2kY). Both briefings,
the objectives, the captures, the route triggers, the HQ's command mode and the flyer's
take-over already match the recording.

Missions 03 and 04 checked against "Let's Play - Parkan: Iron Strategy, Part 4" (Qqs8_i9IeUU)
and its bonus "Part 4.5" (C9kZR__WpIQ), which plays Mission 04 again. Both briefings' black
lead-in, camera, cuts and subtitles, both objectives screens, the first cockpits' wingmen and
weapons, the captures and their messages (C02M03's *"Well done!"*, C02M04's road and Outpost
lines), function 57's three flyers, the vacant MTW-1 Warrior announcing itself at 397-399 m,
C02M04's objective completing on the second generator, the plateau tower killing the hero on
foot from 120-137 m, and both wins (the warehouse warbot taken at 5 m, the teleport's field)
already match the recording.

## Mission 01 - The Iron Monster

- Mechanics
  - [x] Factory screen always shows the design being produced - clicking another design's button does not switch to it
    - Capturing a Factory should stop its production (the enemy's SSW-X Warrior keeps building after the capture)
    - The factory should by default show the design produced, and select it on the design button
    - Clicking between designs should show them even while a production is going on
    - Switching to a different command panel and back should go back to the design actually produced
    - In the recording (9:36) the captured Factory shows the prebuild SWW-X Warrior with no production
- Visuals
  - [x] Outpost (shang03) facade is orange with an arrow emblem, should be bright yellow with a diamond emblem (briefing, 1:22)
    - The emblem matches since 2026-10-01: the Outpost is Enemy 1's and wears its clan's sign, cell 6 of `PG27`, in the emblem's own diamond-shaped quad, as the recording's does; the engine drew the arrow, clan 0's, on every building
    - ~~Still differs: the facade is bright yellow-green in the recording and a dim olive with an orange block in the engine~~ Matches, set against the recording again 2026-12-18 at briefing time 52.5 s (1:22): the yellow facade (220, 220, 59) in the recording and (232, 235, 66) in the engine, the yellow-green panel by the emblem (158, 220, 70) against (167, 232, 75). It was put right with 2026-10-01's lit colour, fog and ground fixes, and not looked at since (docs/10, "The lit colour is the game's own")
  - [x] Generator (gener01) has a large yellow-green glow at its core, should be a small green light (briefing, 1:27)
    - Fixed 2026-10-01 on C03 M02 (the same `gener01` and `f_gener_ball`): a type-4 glow sizes itself by the eye's distance. Set against this recording again at briefing time 57.5 and 59 s: a small yellow-green light between the horns in both
  - [x] Birds are rust-red, should be dark green-grey with glowing spots (4:26)
    - Matches, set against 4:23–4:28 again 2026-12-30: both birds are dark green-grey. The glowing spots are not on the birds: they are their shots leaving the mouth and the hits they take, and the engine's birds show the same as they fight
  - [x] Clouds have bright yellow streaks and the ground is washed out compared to the recording (both briefings)
    - Read 2026-10-01 (docs/10, "The frame holds what the files hold", "The lit colour is the game's own", "Fog", "The clouds are lit, and fogged on a range of their own"; docs/03, "The UV unit is 1024", "A face's second material"). Four things made the ground pale: the engine added the scene colour to every lit vertex where the game only holds a vertex up to it (`Ngi32.dll:0x1001d980`); it fogged on the distance where the game fogs each vertex on the squared distance; it blended in linear light where the game blends the stored values; and it drew the ground's textures four times too fine with the second material's mix reversed, without `Land2.wea`'s microtexture. The clouds are the one lit sky item and carry a fog of their own that takes them to nothing from the third ring out; the engine drew them unlit and unfogged
    - Fixed 2026-10-01. Sampled over the same areas, recording against engine: C02 M04 at briefing time 43.5 s, the hill behind (35, 57, 11) against (37, 61, 13), where it was (91, 136, 27), and the sky (105, 169, 22) against (107, 171, 24); C02 M01 at 57.5 s, the near ground (27, 50, 11) against (29, 53, 12), where it was (56, 93, 19); C03 M02 at 29 s, the sky (158, 8, 21) against (161, 9, 22), where it was (102, 20, 20)

## Mission 02 - Ballen's Crossing

- Mechanics
  - [x] The three heavy warbots never arrive after the HQ is captured
    - The script calls function 57, which runs `mission.cfg`'s `script1`..`script3` - `create(918, 683, 10, 4, 22lwhl1.dat, 0)` and two more - and the engine leaves it unanswered
    - The bonus objective "Destroy enemy patrols" completes without them, since it counts Enm2's robots
    - The same function places the Teleport on C04M02, and is called on C02M03 and C05M01
    - Researched and fixed 2026-09-30: the console's `create`, `bcreate` and `death` are read (docs/15, "What the console's `create`, `bcreate` and `death` do"); the three arrive for Enm2 on the ground at (917-919, 683-684), on its list before the bonus objective asks
- Visuals
  - [x] The last buoy (s_tree_28) is olive and orange, should be lilac with a pink cap and a blue beam (briefing, 10:16)
    - Matches, set against the recording again 2026-12-30 at briefing time 26 and 30 s: a lilac foot, a blue-violet shaft and a pink cap

## Mission 03 - The Lost Key

- Mechanics
  - [x] The warbot hidden in the Warehouse (22mwlk1, id 28) sits sunk in the Warehouse's floor
    - The recording shows it upright on its legs, taller than the hero, in the briefing (1:43, briefing time 71 s) and as the hero walks up to it (15:13-15:15)
    - The engine holds its body 0.16 m over the floor face it stands on (z 36.6), so only the top of its hull shows over the ledge; the same unit put on open ground stands 3.02 m over it, as C02M04's 24mwlke1 does (3.04)
    - So a walker standing on a building's floor loses its legs' height, where on the landscape it keeps it
    - Fixed 2026-09-30 as a stand-in: the Warehouse's ceiling presses its 5.87 m agent sphere down 2.85 m a tick, and the read push lands after the ground contact; the body is now drawn where the contact holds it, and the simulation keeps the push (queued: what keeps it upright in the game)
- Visuals
  - [x] The target panel's name box stays empty for every building
    - The recording names them: "Small Bunker" at the first cockpit (1:50), "Small Generator" (2:45), "Small Warehouse" (15:08), "Light Tower" on C02M04 (16:27)
    - The engine fills the panel's names for units only; docs/35's building names (strings 6031-6098 by Type and size) are used by command mode alone
    - Fixed 2026-09-30: a building is named by its Type and size class on the target panel, with no status under it, a building put up in play too
  - [x] The Small Factory (splant01) is dim and its pad unlit (briefing time 32 s, 1:04)
    - The recording shows the pad's octagonal border solid lime-green and the factory's roof wing lit yellow-green, crisp through the haze
    - The engine draws the border dark with four yellow lights at its corners and green ones at the door, and the roof orange-brown under heavy haze
    - Matches, set against 1:04 again 2026-12-30: the pad's border solid lime-green, the roof's wing yellow-green, the chimney's flame and smoke, and the haze
  - [x] As on Mission 01, the clouds carry bright yellow streaks and a sun glare, and the ground is washed out, in every briefing pair
    - Fixed 2026-10-01 with Mission 01's

## Mission 04 - The Last Bastion

- Mechanics
  - [x] Capturing a Light Tower does not put the player at its gun
    - In the recording, a second after *"Building is captured"* the view is the tower's gun, the own panel reads "Light Tower", and the player shoots tanks with it until Esc: the valley's tower (mtow01) at 26:04-26:15, the plateau's (mtow02) at 37:23-37:42
    - docs/27 ("Capture", "What the modes show") reads it: standing on the pod of one's own tower switches the view to state 6, the tower's manual control, unless its turret is gone
    - The engine captures the tower and leaves the hero on foot in the pod room: it has no mode 6
    - Fixed 2026-09-30: the pod opens mode 6; the tower is driven from its turret's camera and cockpit with `M1.TBL`, its guns fire at the button, and Esc hands them back; a tower whose turret is gone opens nothing
  - [x] The valley's Light Tower keeps its gun mast up after its turret is shot off
    - In the recording the target panel's silhouette shows the mast up through the 40 s of the hero's attack from 20:42, the turret red from 21:27, and the mast sunk to a stub by 21:36
    - The engine raises every tower's mast once and keeps it up (a stand-in; queued)
    - Read 2026-10-10, and the note above corrected: the mast does not sink. The silhouette turns with the hero, who by 21:36 has run round to the entrance, and the tower's own drum stands in front of the mast there and hides its lower two thirds; its top is at the same height at 21:32 and at 21:37 (60–61 px and 64–65 px over the base line on a plate 240–256 px wide), where a stowed mast shows nothing over the hull. The game does what the engine did: the tower's behaviour sends the mast's item open-and-stop within its first eighth of a second, and nothing sends it down (docs/28, "What stops a tower's mast at the top")
  - [ ] Unexplained: the hero dies in the valley Light Tower's pod room (21:53.5)
    - At full life, walking up to the pod of the tower whose turret it has shot off, it is lost in one white flash and the mission fails; on the reload it captures the same tower (26:04)
    - The engine: nothing harms a hero standing there. What killed it is not read (queued)
- Visuals
  - [x] The target panel's name box stays empty for buildings (see Mission 03): the first cockpit's target reads "Light Tower", 358 m, in the recording (16:27) and nothing in the engine
  - [x] The Main Teleport's tower and arch look different (briefing time 49.5 s, 16:18.5)
    - The recording shows the tower's mast closed, a blue-violet shaft capped by a blue cylinder, and the arch's opening a pale blue-white face
    - The engine spreads three red vanes on a grey shaft and puts an orange glow at the arch's foot
    - Fixed 2026-12-13 (docs/13, "A building's load group"; docs/21, "The world meanwhile"; docs/11, "A lamp burns by night"): the mast's head is a deflector that turns at half a turn a second under two blue sparks, the arch's field is on because a briefing pauses no building, and the red balls on its tips are out because it is day by then
  - [x] As on Mission 01: the Outpost's facade carries a teal diamond in the recording and an orange light in the engine (briefing time 11-16.3 s, 15:40-15:45); the Generator's core is a small green light in the recording and a large yellow-green glow in the engine (43.5 s, 16:12.5); and the clouds and washed-out ground
    - The Generator's core matches since 2026-10-01 (briefing time 43.5 and 46 s: a small light between the horns in both); the Outpost's shot here is too distant to judge its emblem; the clouds and the ground are fixed with Mission 01's
    - Settled 2026-12-30: the orange light is a lamp on the teleport's arch, which burns by night and goes out by day (docs/11, "A lamp burns by night"). The recording's burns from 15:37.5 and is out by 15:43.0; the engine's goes out 0.3 to 0.6 s later

# Campaign 03

Mission 01 checked against "Let's Play - Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM), which plays
it from the campaign menu to its win. The briefing's 4.4 s black lead-in, its camera, both jump
cuts through black (within 0.25 s) and its subtitles; the objectives screen; the first cockpit's
weapons, counters and radar; both *"Vacant vehicle detected..."* (the SWB-1 Builder and the MTW-2
Warrior) and route 1's information line; route 0 waking the Transformer (LSW-1 Warrior); the Small
Factory's capture opening its empty screen and the Small Bunker's opening command mode on the
same framing; the builder's upgrade of the Small Factory to a Medium one; the builder's and the
warbots' captures at pods; the names on the target panel and the pages (Small Factory, Medium
Mine, Medium Res. Center, Tiny Tower, the SWC, MTW, MWW and LSW units); Z's frameless zoom with
its narrowed radar cone; and the win on the Research Center's capture already match the recording.

A colour quoted here from a frame grabbed before 2026-10-01 is off: the tool wrote its JPEGs in
the video's own BT.709 values, which a JPEG's reader takes as BT.601, so greens read about a
tenth too bright, a sky of (107, 172, 25) as (111, 189, 28). Shapes and times are not touched.
The colours of 2026-10-01's haze, ground and cloud items were sampled after the fix.

Mission 02 checked against "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw), played on
the easy level, and its bonus "Part 6.5" (9SBZOCWv_vE), which plays it again from the campaign
menu. The briefing's 4.5 s black lead-in and 4 s fade-in, its camera, both jump cuts through black
and its subtitles; the objectives screen; the first cockpit's weapons, counters and radar;
`c3m2e2`'s two raids on the easy level's clock (the first warning at 12:44, the clock past 622 s,
and the second at 22:32, past 1120 s, at 7.3–7.5 s a takt); the Small Bunker's guns taken from command mode; Enemy 2 taking back the generator
the player captured within about a minute, the player's generator count falling as it does, and
the bonus objective completing once the enemies' robots are destroyed (33:32 in Part 6.5);
*"Vacant vehicle detected..."* by the LSW-1 Warrior, Enter capturing and boarding it, objective 2
with the information assistant's *"Excellent, captain!"* over the *"Objective is completed"* it
replaces, route 0 completing objective 3, and the win once all three primaries are in; and the
*MISSION FAILED* panel's three lines over the fallen hero's camera already match the recording.
Set against it again on 2026-10-01 with the engine run on the easy level (`--level easy`), and
matching: both raids' clocks (623 and 1127 on the clan's clock; the first warning 660 s into
play against the recording's 651.5, the hero in the pod room lost to the first missile 72 s
after it against 70); the sky's day, red to magenta 495 s into play and back to red at 852 s
once the briefing's 66.8 s are counted on its clock (magenta by 10:25, red by 17:00–17:10);
the speed figure, 50 walking, whose 2 at 1:52.5 and 2:02 is the hero starting and stopping;
one Enter taking and boarding the vacant LWW-2 (3:37 in Part 6.5); the Small Bunker's dock
bringing a hurt hero back to whole in about six seconds (28:24–28:30); the satellite map
showing an enemy building only while one of the player's units has it in range (no icon at
1:52 or 48:05, Enemy 1's factory at 8:00 in Part 6.5 beside the LWW-2); the bonus
objective completing with the last enemy warbot; and Enemy 2 taking its Large Factory back, an
SWW of its own at the pod 17 s after the player's taker has left it (Part 6.5 has it retaken
six times, 23:45–31:45; while the taker stands on the pod the pod serves no one else). Campaign 02's generator core, set against
Parts 3 and 4 again, is the small light of the recording.

Missions 03 and 04 checked on 2026-12-23 against "Let's Play - Parkan: Iron Strategy, Part 7
"Interception, Foggy Island"" (SClHxo5ydjQ), which plays both from the campaign menu to their wins,
the hero killed twice on Mission 03. The level it is played on is not established. Both briefings'
lead-ins, cameras, cuts and fades (within 0.1 s) and subtitles; both objectives screens; the first
cockpits' weapons, counters and radar; the information assistant's convoy line, 16.1 s into play
against 17.0 on the video with 5.1 s of menus inside it; the convoy's pace, by the satellite map;
the names MTW-2 with its red *"Dangerous!"*, MTW-3, -4, -6 and -10, LWW-5, LST-1, LFW-2, Light Tower,
Tiny Tower and Small Generator; the captures of the hangar, the tower and both generators, and the
tower's pod opening its guns; Mission 04's first objective with its line; its vacant flyer taken and
boarded by one Enter, and the hero on foot and alive when it is shot down under him; the Teleport's
pod; the pod rooms' look; and the camouflaged hero's flat figure indoors already match the recording.
The Light Tower's fire is no difference that can be shown: the recording's hero crosses it for about
5 s, through two white flashes, and falls at the third (9:29.6-9:34.7), and 36 engine heroes walking
across it at the same range fell after anything from 1.7 to 14 s or not at all in 15.

Not compared: the names of Mission 04's three warbots (SWW-4, SSW-5, SWW-6 in the recording), the
repair in the hangar, and the wins played from start to end.

## Mission 01 - The Silver Eye

- Mechanics
  - [x] F7's quick save says nothing and saves nothing
    - At 3:09 the message box reads *"from: System / Game saved..."* (string 6246, beside 6245 *"Quick Save"*) and play goes on
    - `ui_other.man` and `addition.man` bind `CMD_QUICK_SAVE` to F7 and `CMD_QUICK_LOAD` to F8; the engine bound neither
    - Read 2026-10-01 (docs/14, "Quick save and quick load"): F7 writes the save index's seventh slot, which the save page does not list, and F8 runs the game again from that file, over the outcome's panel too; the training campaign takes neither
    - Fixed 2026-10-01 as a stand-in: F7 keeps the play in memory and says *"Game saved..."*, F8 puts it back with the hero on foot. Most of a save's chunks are unread, so no file is written and the save goes with the window
  - [x] The Energy row holds still at 50% where the recording's wanders about it
    - With the player holding one of the map's two generators, the recording reads above half at 4:46 (52%), 6:25 (51%), 7:15 (54%) and 7:25 (53%), and 47–48% between; the engine never passes 50.0%, the player's 10.07 of the map's 20.14
    - docs/23 reads the row off each clan's distributor totals, and the step totals `Transfer_Power_Out × dt` over its own 192–255 ms, so the player's share should run 43–57% as the two clans' steps fall (*derived*); the engine divides each clan's totals by its dt first, which pins the share
    - Fixed 2026-09-30: each clan's totals are its last step's as they stand; the row runs 43–57% about 50% with the bunker held
  - [x] The enemy plans to capture the player's generator from its first takt
    - `c3m1e`'s `Problems0` compares function 3 with `fPlentyEnergyLevel` 0.5 and, at or below it, raises `PBM_BUILDING_CAPTURE` (0.8) on the generator function 71 finds, the player's at (1271, 494)
    - docs/15 reads function 3 as the clan's power available minus demanded, which the enemy's own generator keeps above 0.5; the engine leaves 3 unanswered (`progress.rs`'s STAND-IN) and answers 0
    - Found checking the scripts; the recording does not show the enemy going for that generator
    - Fixed 2026-09-30: function 3 answers the clan's power available less demanded at its last step; the raise the first takt makes, before any step has given, is not reloaded and runs out
- Visuals
  - [x] The burning plant and the smoking volcanoes are drawn cold
    - The recording shows the dish-shaped plant by the bridge (`s_tree_31` at (634, 914)) under an orange flame and a column of smoke (briefing time 34–38 s, 1:21–1:25), and the volcanoes' craters (`s_tree_33`, on the peaks at z 105–160) glowing under black smoke (4:10–4:25, 7:35, 19:20–20:10)
    - The engine starts no effect for a placed tree or stone. docs/13 reads the loader running block entry 0's group whatever the owner: `s_tree_a_31.ctl`'s makes `tree_flame_30`, its sound and `tree_smoke_31`, and `s_tree_a_33.ctl`'s `tree_light_33a` and `_33b`
    - Fixed 2026-09-30: trees and stones run their load groups as buildings do (222 in 18 missions), and a felled one takes its effects with it
  - [x] The volcano's smoke rises and flickers about twice as fast as the recording's (seen in play, 2026-09-30)
    - Measured frame by frame at 60 fps (4:19.4–4:24.4): the recording's smoke rises at about 0.63 of the engine's speed against its own puffs' width, and its flame beats at 5.3 Hz where the engine's 0.08 s interval beat at 12.5 Hz
    - The engine plays a stream's clock, emission and ageing as `Effect.dll` reads; what slows the game's is not read (queued)
    - Fixed 2026-09-30 as a stand-in: the streams of every load group's effects and of a lode's plume run at half pace; the construction sphere's and every gun's and round's keep theirs
    - **Taken back 2026-10-03.** Every effect manager is handed the one game clock on every pass (`World3D.dll:0x10006ce1`, `AniMesh.dll:0x100015ba`), and the recording measured again does not show the half pace: with the whole plume in view (19:25.1–19:26.7) the smoke is seen to 390 px over the crater and its billows rise 260–300 px/s, 1.40 s to cross it, where the engine measured the same way crosses its own in 1.41 s at the read pace and 3.06 s at half. The 0.63 above was taken in the near view, where the flame's slower puffs share the strip. The half pace is removed. Not measured again: the flame's 5.3 Hz
  - [x] The plume climbs one smooth cone where the recording's billows in separate puffs (4:19–4:24)
    - The spawn gives each particle its own far end and size, a uniform in ±half of the block's jitter (`Effect.dll:0x10011e81`–`0x10011f7f`), which the engine left out, so every puff took one line
    - Fixed 2026-09-30: each stream particle draws its own far ends as it leaves; the volcano's smoke ends 100 ± 30 m up and ± 10 m aside
  - [x] ~~The crater's flame is about twice as large in the recording, and its brightness varies a third as much as the engine's (4:19–4:24; queued with the stream's pace)~~
    - Searched 2026-12-20 from 17 places on bearings 250°–275°, 350–475 m out, the sight levelled as the recording's is at 4:19 (the mission starts it pitched up): the engine's pointed apex shows 2 to 32 yellow pixels of glow where the recording's broader top shows 209 to 296 over 4:19.0–4:19.4, so no place on that arc gives the recording's glow (docs/11, "Searched on that arc, and not found there")
    - Corrected 2026-12-20 ([docs/11, "Bolts, streams and fades"](../docs/11-effects/evidence/beams.md#the-recording-looks-at-the-other-volcano), "The recording looks at the other volcano"): the crater in view is the mission's second volcano, (745.86, 580.96), not the first, which the arc was searched about. The recording's own satellite map and radar put the hero at (1110.5, 366.8) at 4:19.0, the camera heading 137.8° from east, and from there the engine's glow is 0.82 to 1.46 of the recording's yellow over seven frames, 183 against 186 at 4:08.0; drawn as the read has it, not as a streak, it is 14 to 20.5 px across against the recording's 15 to 18. Its flicker was not set against the engine's
  - [x] No weather: the recording's red dust falls the whole mission (the sky's snow spell 00:00–23:59 with `DUST_ADD` in its slot, e.g. 0:55–1:35 and every cockpit frame after), and lightning strikes at 1:55; the engine draws neither (queued: how the weather is drawn)
    - Read 2026-10-01 (docs/10, "The weather"): rain and snow are up to 1000 points kept in the camera's box, 2 to 50 ahead, drawn after the world with the depth test off; snow falls at (0.5, 0, −4) a second with a flutter, rain at (0.5, 0, −60). Lightning plays `env_lightning`, a 600-high bolt with a light and its thunder, at a point drawn over the map every six to nine seconds, and does no damage
    - Fixed 2026-10-01: the engine draws all three. Its dust matches the recording's in count, size, shape and colour (about 40 specks against about 35 in a 500 × 320 patch of sky), and the bolt is the recording's jagged streak with a fainter branch. The flash on the ground is real but stops at the texture's own colour, where the recording's goes to a pale lilac-white: the engine holds a lit colour at 1
  - [x] The engine draws a grey-brown cloud layer with hard, stepped edges over the upper sky, in every briefing shot from briefing time 15 s and in play; the recording's sky is a smooth red, magenta later, with faint wisps at most (0:57–1:25, 2:40, 12:20)
    - Fixed 2026-10-01 with Campaign 02's clouds: the layer is lit and fogged out from its third ring, a smooth sky
  - [x] The orb the two standing figures hold is a small orange ball in the recording and a large rayed orange glow in the engine (briefing time 10–19 s, 0:57–1:06), as Campaign 02's generator core
    - Fixed 2026-10-01 with C03 M02's generator ball: the glow is a type-4 sprite, which sizes itself by the eye's distance in its frame. At briefing time 14 s the engine shows a small orange ball between the figures, as the recording does at 1:00
  - [x] The lava glows bright red in the recording (briefing time 38 s, 1:25; 14:15) and is a dim pink-red in the engine
    - Narrowed 2026-10-01: the ground and the haze about it now match, and the lava does not, (208, 7, 4) in the recording against (137, 20, 22). The recording shows the lava's own bright texture and the mirrored plant together, which neither of the two reflection modes as read draws; lava faces carry water's flags exactly, all 2624. What draws it is not read (docs/03, "Not established")
    - Fixed 2026-12-23 with *EMBM* off in *Video options*, as on Mission 04 below
  - [x] As on Campaign 02, the engine's haze is far heavier and its ground paler: command mode's first view over the Small Bunker's roof (4:46) is dark, crisp ground in the recording and a pink wash in the engine, and so are the Research Center (briefing time 43–46.5 s) and the far hills of the first cockpit (1:42)
    - Fixed 2026-10-01 with Campaign 02's: at briefing time 38 s the ground by the bridge is (96, 9, 15) in the recording and (100, 12, 19) in the engine, where it was (143, 8, 19)

## Mission 02 - The Convoy

- Mechanics
  - [x] The raid's winged SSM never reaches the bunker from range
    - In the recording the MWW-4 Warrior, raid 1's unit 15, stands 345 to 292 m off the Small Bunker (13:49.5–13:53.5), and its missile's trail runs from it to the bunker, which it strikes at 13:54.2
    - In the engine the same unit fires from 159 m and its missile meets the ground 13 m ahead; with the player at the bunker's guns it drives in to about 20 m first and strikes the bunker. Either way its own 45 m blast kills it in that tick (585 s and 584 s, on the medium level)
    - docs/29 reads a winged SSM (`bm_m_04`, 45 m/s, turning 0.5 rad/s) flying straight at its target's node-sphere centre; what carries the recording's over 300 m of ground is not read (queued)
    - Fixed 2026-10-01 from two reads the engine had short. An attack never nears a building (`Behavior.dll:0x1002777d` clears the nearing flag), so the fire control holds the bunker from the first pick on, where the engine waited until it was within 200 of its point. And a round of more than 10,000 is held for a building, so the raider no longer spends its missiles on the hero it passes. The first missile now leaves 363 m off and lands with the raider 289 m off
    - Read again 2026-10-01 (docs/29, "The part the AI aims at", "The line every gun waits on"), after a fix to the collision's sphere moved other units a few metres and the first missile left from 106 m: that 363 m shot was one lucky moment on a wrong line. An AI unit aims at a part of its target, a whole bunker's deflector on its roof 14.5 m over its origin, and all its guns wait on one line, from its first turret's sphere to that part's, asked of the landscape, buildings and scenery with the unit and its target left out. The engine asked each gun for its muzzle to the middle of the target's box, which for the bunker lies under the plateau it is sunk in
    - Fixed 2026-10-01: the first missile leaves 414 m off and one lands 1.2 m from the deflector with the raider 314 m off; the recording's launch works out to 365–390 m. On the easy level the bunker is struck 68 s after the warning, against the recording's 70
  - [x] The hero at a building's guns cannot be hurt
    - In the recording the player is at the Small Bunker's guns (its own panel reads "Small Bunker") when that missile strikes the bunker: one white flash, and *MISSION FAILED* over the fallen hero's camera (13:54.2–13:54.6). The player loads the quick save (14:00)
    - docs/27 reads mode 6 as clearing only the driven unit, with the hero left standing in the pod room. The engine sets `driving` for mode 6, so `hero_away()` holds and the hero's target leaves the world: the missile's blast, 17 m from it in the engine's run, leaves it whole
    - Whether a blast reaches a hero in the room under a building is C02 M04's queued question; this is its second sighting
    - Fixed 2026-10-01: only boarding a bot takes the hero out of the world; at a building's guns or driving a unit from a command view it stands in its room, struck as anything there is, and the raider's missile on the bunker's roof kills it
  - [x] Objective 1 does not reopen when a generator is lost
    - In the recording *"Objective is completed"* shows at 53:57, as the third generator becomes the player's. Enemy 2 takes its generator back by 59:05, and when the player's Comm. Center retakes it, *"Objective is completed"* shows again (59:15–59:17). Part 6.5 does the same: 24:34–24:35, then 32:20–32:21
    - `c3m2p` calls `OBJECTIVE_PROGRESS 0` when `fn34(BUILDING_GENERATOR)` falls from 3, and completes the objective again when it comes back; docs/34 reads `OBJECTIVE_COMPLETE` as acting only on an open objective, so the call reopened it. Nothing shows in either message box as it does (54:30–59:15)
    - The engine leaves `OBJECTIVE_PROGRESS` unanswered (`progression.rs`'s STAND-IN): the objective stays complete through the loss, says nothing when retaken, and the mission can be won with a generator in Enemy 2's hands
    - Fixed 2026-10-01 from the read: `OBJECTIVE_PROGRESS` puts a complete or failed objective back to open without a word (`iron3d.dll:0x10060e44`), `OBJECTIVE_COMPLETE` completes only an open one, and `OBJECTIVE_FAILED` now fails it (state −1) besides showing its string
  - [x] The enemy clans build flyers and walkers
    - The recordings' target panel names only wheeled and tracked enemy warbots. Part 6.5: MTW-3 (9:08), SWW-5 (19:56), LWW-8, LWW-9, MTW-10, SWW-10, SWW-19, MWW-21. Part 6: MTW-3, -4, -5, LTW-6, some two dozen SWW from SWW-5 on, LWW-8, MWW-21 to -23, LTW-34, -35. Enemy 2's script asks `SELECT_SMALLEST` and gets a small wheeled warbot every time
    - The engine on the easy level built SFW-5 to SFW-8 for Enemy 2, small flyers, and LSW-3, SSW-4, SSW-5, LSW-6 for Enemy 1, walkers
    - Fixed 2026-10-01 from the read (docs/15, "The byte at `+0x104` is the clan's research"): a clan may build only the designs whose every part its own tree has researched, `SELECT_SMALLEST` is the best of size class 2 or less, and the two figures the ranking uses are the game's own, checked against the `preload.lda` it writes. The engine now builds SWW-5, SWW-6 and LTW-3, LTW-4, LWW-5, LWW-6
    - Not explained: Enemy 1's first three builds are medium tracked in Part 6 and its first in Part 6.5, where the read's spread of seven holds one such design; and the MWW and LTW-34, -35 (queued)
  - [x] Enemy 1's first large walker never leaves its factory
    - Found in the engine's run, not in the recording: the LSW-3 stood at the Large Factory's west door all mission, its Leave ending and given again every 10 to 20 s. The pair pushed out its 13.72 m agent sphere, and the door is 22.1 m wide and 15.4 high
    - Fixed 2026-10-01 from the read (docs/24, "Collision between objects"): a pair pushes out a unit's node sphere, held to 7.5 on a robot (`Control.dll:0x1001df7a`). The walker is on the landscape 3.5 s after it is made. The same fix takes C02 M03's two small walkers into the Small Bunker's pod
  - [x] A blast kills the unit that fired it
    - Found in the engine's run: once the raider closes on the bunker, a winged SSM fired from about 25 m lands within its own 45 m blast and kills it
    - Fixed 2026-10-01 from the read (docs/26, "Whose hit it is, and whom it spares"): a hit ends on the object whose id is its firer's (`Control.dll:0x1000ed4e`), every node of it, after its shield has paid; and a round whose firer is deleted goes off for nothing. No clan is asked: friendly fire is on
  - [x] The enemy that comes to the bunker before the first warning (Part 6.5, 9:10–11:15)
    - MTW-3 stands 312 m from the Small Bunker at 9:11 and MTW-1 143 m at 10:22, the player at the bunker's guns, four minutes before the first raid's warning at 13:19
    - It is a chase, not a raid. At 8:00 the player's LWW-2 Warrior is *[moving]* among four enemy units beside Enemy 1's factory; at 8:25 it is *[refitting]*, at 21 of its 50 kph, on its way back. `c3m2e` raises `PBM_BUILDING_ATTACK` only once the player's factory is of size class 3 and 1200 s more have passed. A unit at Stop that is hit attacks within 1000 m of where it stood and calls its clan's warriors within 400 (docs/31, "A hit pulls a unit in"), and the bunker is 718 and 900 m from Enemy 1's two placed warbots
    - Reproduced in kind 2026-10-01, once the day's reads were in: the engine's LWW-2, sent at Enemy 1's MTW-2, is lost 119 s in to the two large tracked warbots the engine's draw gave Enemy 1 (the recording's comes away damaged), and LTW-3 then attacks on toward the bunker, 153 m from it 100 s after the fight and 104 m at its nearest before it turns back to refit; the recording's MTW-3 is 312 m off 70 s after its fight
  - [x] As on Mission 01, F7's quick save does nothing: the recording saves at 8:38, 12:57, 13:18 and on, and after the failure loads the save (13:55.8–13:57.1)
    - Corrected 2026-10-01: the key is F8, not the panel's L. The failed panel gives way to ten frames of *"Exiting..."* and the loading screen with no shell screen between, which is exit code 4's path; L opens the shell's load-game screen. The reloads with no failure before them, at 26:14.5 here and at 7:22.9, 7:50.1 and 13:39.0 in Part 6.5, are quick loads too
    - Fixed 2026-10-01 with Mission 01's
  - [x] Part 6.5 never says the second raid's warning, I02, where Part 6 says it at 22:32
    - Heard 2026-12-20: `C03M02_I02.wav` correlated with the whole of each recording's sound is at 22:32.39 here (0.429) and nowhere in Part 6.5 (best 0.061), whose I01 (13:18.93, 0.185) and I03 (36:11.22, 0.267) are each heard once
    - Not the load between the raids (docs/34, "The Convoy's two raids"; docs/15, "What else a SuperAI built anew starts from"): a behaviour built by a load starts with its leave to be ordered and takes its saved orders back at its first takt, and this recording does the same thing, a save after I01 loaded at 13:57.1, and still says I02
    - ~~So unit 14 was lost by the timer, or alive with its body under 4.5% of its life; its wheels shot away would have set it burning to death. Part 6.5's satellite map, from the builder 117 to 172 m off at 22:13–22:27, shows nothing at its post, and the three units about it are unit 8 on its patrol (*LTW-1*, the last enemy robot, lost at 33:24) and two faster than unit 14 drives; *LWW-3* is on no target panel of Part 6.5. Which enemy loss, if any, was unit 14 is not seen: "Enemy unit destroyed" sounds for every one, eleven times before the timer~~
    - Seen 2026-12-20 (docs/34, "The Convoy's two raids"): unit 14 was lost at 19:29, three minutes before the timer. The line under the commander's map names the mark under the cursor *LWW-3 Warrior [no order]*, in red, at 19:10.0–19:10.5 and 19:15.5–19:16.5, as the player sends its *MWW-6* at it at the northern bridge (731, 791); the mark crosses the bridge at 6.5 to 8.4 m/s, under the 11.14 unit 14 can drive, stops on it, goes at 19:28.5, and "Enemy unit destroyed" follows at 19:29.26. The unit that came up the road behind it goes on at 14.8 m/s. So function 15 found no object for its id, answered 5, and the raid's `== 1` said nothing
    - Fixed 2026-12-20 in the engine's half: its function 15 answered 1 for a unit without its leave to be ordered, and now refuses one, so the engine stays silent for a crippled raider as for a lost one
- Visuals
  - [x] The target panel never says *"Dangerous!"*
    - The recording's raider reads *"MWW-4 Warrior"* over a red *"Dangerous!"* at 13:44 and 13:49.5–13:53.5, and the LWW-3 at 30:45
    - docs/35 reads it for any unit not the player's that carries a gun whose node has life left and whose round does at least 10,000. The engine left it unwritten, a stand-in, and wrongly counted among this mission's matches until 2026-10-01
    - Fixed 2026-10-01: a gun keeps its round's damage, and the panel says *"Dangerous!"* under a unit carrying one of 10,000 or more
  - [x] Every building wears the arrow emblem
    - The recording's emblem follows the owner. Enemy 1's Medium Mine wears cell 6 of the insignia sheet `PG27`, a filled triangle over a bar (briefing time 11 s; 37.4 s in Part 6.5, 0:55 in Part 6). The player's Small Bunker wears cell 0, the arrow (2:15 in Part 6.5)
    - `B_LBL_01`'s eight tracks name cells 0, 6, 5, 4, 3, 2, 1, 7, so Enemy 1, clan 1, wears track 1 and the player, clan 0, track 0. The engine draws track 0 on every building (queued: who sets the track). Campaign 02's Outpost emblem may be the same thing
    - Fixed 2026-10-01 as a stand-in: a building draws its insignia on its owner clan's track, so the mine wears cell 6
    - Read 2026-10-01 (docs/07, "Who picks an object mesh's material track"): the building's and the unit's records write their clan's sign every game frame (`iron3d.dll:0x10033072`, `0x10075727`), so a unit wears it too and a capture changes it. *Seen*: the vacant LWW-2 wears cell 4, the neutral clan's (3:37 in Part 6.5), and the arrow once captured (7:30 in Part 6). The engine now does both; a captured building's emblem was found in no frame
  - [x] The Medium Mine's platform underside is lit purple in the recording and not in the engine (briefing time 8.5–11 s)
    - It is `mineglow`'s blue light over the red scene. An earlier note here had it "not the effect lights": that held for the emulated disc on the landscape, which passes over a light with `0x20000000`, and was wrong for objects. Every draw item carries the shade's gathered lights and the shade's own lighter lights its vertices by them (`Terrain.dll:0x1004df70`; docs/11, "What a light does to a surface")
    - Fixed 2026-10-01: an effect's light lights the vertices in its range, objects' and the landscape's alike, and a lamp its owner only. At briefing time 12 s the mine's two pillars, the underside of its upper platform and the tower's face toward the drill are violet
  - [x] The Light Tower's shield shows no flash under fire in the engine, where the recording's tower wears a translucent green dome at every hit (48:30–49:20)
    - Two tries had the hero 90 m east of the tower, 17 m from Enemy 2's unit 9, which killed it in 3.3 s, its sight still 24.4° up as the game takes it: no shot reached the tower. With the sight level and the hero 262 m south, where the recording's player stood, the hero's laser meets the bubble 55 times in 10 s, and still nothing was drawn
    - The engine loaded a shield's effect at its first hit, after the frame's materials were resolved, and passed over its sprites, which had no look: every shield flash drew nothing until something else resolved the looks again
    - Fixed 2026-12-18 (docs/26, "What a shield hit draws"): every shield's effect is loaded with the play and with each object made in it. The tower's flash is the recording's: the `ENV_wave_G` ring 350 px across against 360 at the same 1.3 rad from about 260 m, a green ball of 90 to 110 px on the hit, 0.5 s a hit in both
  - [x] Enemy 2's Large Factory's masts are lavender on one side and yellow-orange on the other in the recording (briefing time 61–62 s, 1:44.5); the engine shows a yellow lamp tint on one mast. What lights them lavender is not established
    - The effect lights the read does draw, on the landscape about explosions and gun flashes ~~(*seen* at 11:14: an orange pool about a hit warbot)~~, are drawn since 2026-10-01
    - Corrected 2026-12-20 ([docs/11, "What a light does to a surface"](../docs/11-effects/evidence/lights.md#a-lasers-bolt-and-a-guns-flash-light-no-pool), "What the recordings show of it"): 11:14 shows no light's pool. The player flies *SFC-2 Comm. Center* at *MTW-3* 34 m off, and the orange is its own red laser's bolt, a straight band red over yellow that widens toward the cockpit, laid over the warbot's orange-and-green livery; the ground about the band's far end carries none of it
    - Not a difference, corrected 2026-10-01: the dense dark plume over the mine is Enemy 1's Large Factory's chimney smoke behind it (0:56–0:59 in Part 6), which the engine draws, against its dark cloud band. The green rayed glow over the drill at 11 s was the oversized type-4 glow, fixed below
    - Matches, set against 1:44.5 again 2026-12-30 at briefing time 61.5 s: all three masts lavender on their left and yellow-orange on their right
  - [x] The generator's core, the light between the horned arch's two horns, is a small yellow light in the recording and a large rayed orange glow in the engine (briefing time 8.5, 11, 41.5, 46.5, 54 s). It is Mission 01's "orb" and Campaign 02's generator core
    - Fixed 2026-10-01 from the read: a type-4 sprite, the `glow_*` of every building light, sizes itself by the eye's distance in its frame over its +200, 500 (`Effect.dll:0x100109b0`), where the engine drew it as a type 3 at its full size. On the generator's 8.98-long `Sign_Type1` that was 60.6 m; from 80 m it is now 2.4 m. The small lights' 4.5 m halos shrink the same way. Campaign 02's generator and Mission 01's orb are to be checked again
  - [x] The generator's ball is a gold half-dome in the engine where the recording shows a round gold ball (64:50; briefing time 8.5 s). It is two type-9 `laser_y_hit` hemispheres, which the engine drew both the same way up
    - Narrowed 2026-10-01: the ball drew as a faint dot because a frame of one control point named three times kept that direction on all three axes, so each dome collapsed to a line. The read builds an orientation from the unit direction, scaled alike by its length (`Control.dll:0x10002c42`, `0x10003ef0`, `0x10003ea0`); the engine now does, with the direction on the first axis (which row it takes is not read)
    - Fixed 2026-10-01 from the read (docs/11, "Type 9 is a half sphere"): a type-9 block is a half sphere of radius 1 with its pole on the block's own direction, drawn from both sides, and the ball's two blocks differ only in the sign of that direction. The ball is whole: 5.4 m across and 4.0 high by its sizes, its sides at the horn tips as in the recording
  - [x] The construction sphere's dome is a faint shell in the engine where the recording's is an opaque blue surface of animated cells (33:32, 33:50; a teal one at 32:00; over the command panels at 9:05 and 12:35 in Part 6.5)
    - `B_Sphere_Main` is two pairs of half spheres on opposite directions, a whole sphere half under the ground, over a 16-key track of `2FIELD` textures, every facet taking the whole texture. The engine wrapped one copy round a dome and stood both halves on one axis
    - Fixed 2026-10-01 with the generator's ball
    - The upgrade itself set beside the recording 2026-12-18 (docs/32, "Upgrading a building"): the old Small Factory's dome is opaque from 33:30.5 to 33:50.4, the new building shows through it turned violet and see-through at 33:50.5–50.9, and it is gone at 33:51. The forward dome holds whole after its 6 s, its instance not deleted and its time held at 1, until the upgrade removes the building at 50 s. The engine, run with `--upgrade splant01.dat` on the same mission, plays the same: whole from 40 s to 57 s, (40, 150, 218) against (33, 147, 224), the Medium Factory under a violet dome at 57.5 s
  - [x] As on Mission 01: no falling red dust
    - Fixed 2026-10-01 with Mission 01's. Two things the first pass took for something else are the weather: the *"black field with stars"* a doorway shows (21:20, 28:15, 29:10, 34:05) is the dust drawn over the portal's fade, since nothing but the camera's mode gates it and it falls indoors too; and the single frames in which the whole scene goes white (9:47.0 and 9:55.0 in Part 6.5, 16:55 here) are lightning, its light on the ground, 6.1 to 8.1 s apart
  - [x] The HUD's unit figures are plain green where the recording's take the hour's colour
    - In the recording the two panels' figures are tan and cream early in the day (1:52.5: an unlit patch of the hero's own figure reads (151, 127, 57)) and mint under the night's sky (48:05), with lighter and darker facets. The engine drew the node's colour lifted toward white, the same in every mission and at every hour
    - Read 2026-10-01 (docs/35, "What mode 2 does with the colour"): the camera's colour becomes every batch's self-light and the texture is taken away; the shade then holds each vertex **up to** the scene colour, the larger of the two channel by channel (`Ngi32.dll:0x1001d980`), and the view is lit by the unit's own two lights alone. Docs/35's old measurement on C00 M01, an intact dummy at (39, 162, 41), is the node's (0, 128, 0) over that mission's scene colour (40, 40, 40)
    - Fixed 2026-10-01: the same patch reads (154, 127, 58) in the engine, and the dummy (40, 163, 40). A unit of more than one part is about twice as bright in the recordings as one pair of lights gives; the engine takes two pairs for it, a stand-in
  - [x] The building placement ghost is shaded in the engine and one flat colour in the recording
    - The first pass had these down as *"flat solid-red vehicle silhouettes"* (6:20, 7:35, 8:15, 12:20–13:05, 14:25). They are the ghost of a building being placed: red where it may not stand, (253, 23, 42) at every pixel at 8:13.0 in Part 6.5, and green where it may, (129, 253, 42) at 8:15.5 — the ghost's colour held up to the scene colour, (129, 23, 42) at 11:23 on the day's clock, with no light on it
    - Fixed 2026-10-01 with the figures: the engine's ghost was (255, 26–49, 26–49), lit by the sun; it is flat, its colour over the scene's
  - [x] As on Mission 01: the hard-edged cloud layer, and the heavier haze and paler ground, in every briefing pair
    - Fixed 2026-10-01 with Campaign 02's: at briefing time 29 s the left hill is (112, 25, 36) in the recording and (113, 27, 37) in the engine, where it was (164, 42, 54); at 54 s the cracked ground (59, 7, 10) against (57, 11, 14), where it was (89, 8, 15)
  - [x] One face of the Outpost at briefing time 54 s is plain red in the recording, (136, 14, 24), and lavender in the engine, (188, 42, 71), lit there by the second light; the ground and the sky of the same frame agree (queued in docs/10)
    - Matches, set against 1:37 again 2026-12-30 at briefing time 54 s: the face over the door is plain red in both

## Mission 03 - Interception

- Mechanics
  - [x] The wingmen's rows never change places
    - In the recording they do, all three units alive throughout: MWW-4, LTC-2, MWW-3 at 0:59.6; LTC-2, MWW-3, MWW-4 at 1:06; LTC-2, MWW-4, MWW-3 at 1:44-1:56; MWW-4 first again at 2:30, MWW-3 first at 2:36 and LTC-2 first at 2:44
    - The engine lists LTC-2, MWW-3, MWW-4 always: `Radar`'s takt (`parkan-sim/src/targeting.rs`) takes the contacts in the order the mission places its objects
    - It is more than looks. A digit picks a wingman by its row, and Tab and E step through the same list. What order the game's scan gives is not read (queued)
    - Fixed 2026-12-23: the scan goes over the landscape's cells, and a unit that moves goes to the end of its cell's list (docs/25, "The order a scan finds things in"). The rows open MWW-4, LTC-2, MWW-3 now, and the MWW-4 goes last as it comes into the others' cell
- Visuals
  - [x] Most of the map's lights are left out of a frame
    - In the recording the small cup plants (`s_tree_30`) glow orange wherever they stand, in the briefing (0:44-0:49) and in play. In the engine they are dark until the camera is near
    - Cause, confirmed: the engine keeps the 64 lights nearest the eye (`MAX_POINT_LIGHTS`, a marked stand-in) and this map has 114 to 117. In a throwaway build that keeps 256 the plants glow. The game gathers its lights for each object and each landscape cell, with no such limit (docs/11, "What a light does to a surface"), so this is read and only the engine lags
    - It is general. Counted in a frame: C01 M03 98, C02 M03 206, C02 M04 160, C03 M01 183, C03 M02 215, C03 M04 65, C04 M02 175
    - Fixed 2026-12-23: a frame takes every light but one whose whole reach lies past the fog's end. The cups glow at briefing time 30.5, 33 and 34.5 s as in the recording
  - [x] The Light Tower's figure on the target panel has two blocks hanging under its disc
    - The recording's figure is flat underneath (9:25, 10:38.5, 10:45). The engine's shows the tower's entrance and shaft, which are under the ground
    - Cause: the panel draws each node's level-0 shape where the game draws its level-1 shape (docs/35, "The unit in the middle"; a marked stand-in). The tower's body `o01` reaches down to -9.4 at level 0 and stops at 2.7 at level 1
    - Fixed 2026-12-23: the panels draw level 1
  - [x] The flame behind the ridge stays a thin line (briefing time 21.5-25.3 s, 0:35.5-0:39.3)
    - In the recording it leaps and sinks over the crest from one half-second to the next, yellow at its foot and orange above. In the engine it lies low along the crest, and close to, it leans over the ground instead of rising
    - Probably the plant `s_tree_34` at (1239.8, 1870.8) and its `tree_light_34`, a type-8 stream. Neither the plant nor the cause is confirmed; keeping 256 lights does not change it
    - Half fixed 2026-12-23: it is that plant, and the game stands it along its hillside, 12.5 degrees over, where the engine had it upright. Its flame is now as wide as the recording's (29.5 px against 28) but still lower, 4.5 px over the crest against 10. What stands it higher is not known (queued)
    - Narrowed 2026-12-24: in play the same plant burns flat in the recording, as in the engine (5:31-5:37), and so does a flame of its kind in Campaign 04's Mission 01 briefing. Only this one shot differs (still queued)
    - Fixed 2026-12-24: a flame that never moves throws a particle straight up now and then, and on this plant a fifth to a third of them do from 20 to 28 s after it is made, which is this shot (docs/11, "A still effect's particles turn about"). It leaps in the engine now
  - [x] Trees and stones on a slope stand upright, found while looking for the flame's cause
    - The game sets every tree and stone down as it joins the mission, 151 of the 401 along the ground's slope (docs/24, "A tree or a stone is set down once"). 123 lean past half a degree and 19 past 10. Part 3 shows it plainly on C02 M02: the great stone at the left of the briefing's first shot leans to the right (9:58.5-10:01.5), and the engine had it upright
    - Fixed 2026-12-23

## Mission 04 - Foggy Island

- Visuals
  - [x] As on Mission 01: the lava is dim, (129, 2, 23) in the engine against (189, 2, 16) in the recording at briefing time 9 s. Here it is the whole sea
    - Fixed 2026-12-23, **with *EMBM* off in *Video options***: the recording's machine reflects by the game's other way, `REFLECTION`, and the engine draws it now, (184, 2, 20) against (181, 0, 18) (docs/03, "Both modes drawn beside the recordings"). The install's own `Iron_3D.ini` has `EMBM=1`, which is the dimmer way in the game too, and the engine still starts from that

# Campaign 04

Mission 01 checked on 2026-12-23 against "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force""
(Q5lESz4E-dw), which plays it from the campaign menu to its win, with the hero lost twice and three quick loads.
The level it is played on is not established. The briefing's lead-in (within 0.3 s), its camera, cuts and
subtitles; the objectives screen; the first cockpit's weapons, counters, range and radar, and the
satellite map; the names LSW-1, SFW-1 and LWW-1; *"Vacant vehicle detected..."* and Enter taking
and boarding the LWW-1; its cockpit and its speed (47 against 48); the hero put on foot, alive, when
the warbot he drives is destroyed; a quick load of a save made aboard coming back aboard
(4:17.3–4:17.7); the sleeping lobster shot dead from outside its route without waking (about 13 s of
fire in both) and its green cloud; the sleeping LSW-1 wearing the rock's texture (6:48–6:54);
its folded stance; and the cannons' muzzle flash, zoomed and not, already match the recording. In
the engine each of the three routes also fires as the hero enters it.

Not compared: the time from the last kill to *MISSION COMPLETE* (5 s in the recording), the LWW-1's
self-repair, the wingman menu, how long the LSW-1 stands under fire, and a pale cloud mass high in
the engine's sky from the landing site, which may only be the clouds' drift.

Mission 02 checked on 2026-12-23 against "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City""
(jCwaTHDE8RM), which plays it from the campaign menu to its win on the easy level: the second warning
comes at 903.9 s on the clans' clock, 905.6 in the engine on easy, 689.4 on medium and 636.8 on hard.
The briefing's lead-in, camera, cuts, fades and subtitles at 24 moments; the objectives screen and the
view behind it; the first cockpit's weapons, counters, target and wingmen's rows; the names MFW-1, SFW-2
and LTC-5 and the Battle units page; the ground's colour through the day; the first warning (59.9 s
against 59.0); and the monster bringing the Small Bunker down already match the recording. In the engine
the ruins complete the third objective and put down the Teleport and the three HQs, as at 28:25-28:35.

The tree by the Research Center is orange in the engine and deep red in the recording (0:52-0:56). That
is `s_tree_42` wearing tree 41's materials, found on Mission 01 against Part 8 and fixed there, not yet
in the engine checked here.

Not compared: the capture of the Research Center by SFW-2, the times upgrades and research take, the
figures on the LTC-5's and MFW-1's pages, the player's Energy row, the construction sphere and the
bunker's explosion close to, and the ride through the Teleport.

## Mission 01 - Brute Force

- Mechanics
  - [x] A warbot's guns ignore their fitted clips, so it starts with the wrong ammunition
    - The recording's LWW-1 shows LRL9L **18** and 18 and L152mmC **60** and 60 (4:17.8–4:21). The engine's shows **9** and 9 and **200** and 200, on the easy level and the hard alike
    - The unit file, `41_l_whl.dat`, fits a "Rocket pack II" of 18 and a "Lrg Cannon AP clip" of 60 under those guns, and docs/28 and docs/29 read a fitted clip as the gun's magazine. So this is read, and only the engine lags
    - Cause: `Robot::arm` (`parkan-world/src/robot.rs`) takes each magazine from the gun's own controller and never asks `Assembly::fitted`, as the shields and the economy do
    - It is general. Of the 238 assemblies under `UNITS` with a clip fitted, 221 have a gun whose own number is not its clip's. Cannons and howitzers get too much (200 for 60 to 100), most launchers half (9 for 18, 4 for 8), the small autocannon 200 for 300 to 500
    - Fixed 2026-12-23: a gun is read from the record it ends up with, its clip's. It changes how long every such warbot can fight, the enemy's included, and how fast: an AI gun waits 30 ÷ its magazine s and up to as much again before a shot, so an L152mmC that waited 0.15–0.3 s now waits 0.5–1 s, and a small autocannon with a clip of 300 to 500 less than it did
- Visuals
  - [x] A cannon's shot leaves a white cloud over the barrels in the engine
    - In the recording the L152mmC's red and yellow flash is cut at the end of the stroke and the barrels stand clear at once (4:54.3–4:54.5). Zoomed, the view goes from red-orange to clean in one step (11:44.1–11:44.2)
    - In the engine the flash is the same, and then a near-white cloud covers the barrels and the ground ahead for about half a second and thins out over as long again. Zoomed, it whitens the whole view
    - It is the shot group's `smoke_gunf_b_gun`. Fixed 2026-12-23 with the ammunition: the clip's record replaces the gun's, and it names no shot group (docs/29, "The clip takes the shot group as well"). The guns that take no clip still smoke
  - [x] The smoking tree by the landing site is orange and sunlit in the engine, dark purple in the recording (1:12, 2:08, 2:56, 5:45, 10:56)
    - `s_tree_43` names tree 41's mesh with a material list of its own, `s_tree_0_43.wea` (`TOK43DARK`). `Assembly::mesh` loads the list named after the mesh and so gives it tree 41's `TOK43`
    - Of the 554 records only `s_tree_42` and `s_tree_43` differ this way: C01 M01, C04 M01, C04 M02 and C05 M02
    - Fixed 2026-12-23: a part wears the list its own record names
  - [x] The briefing's camera cuts the hero open as it closes in
    - In the recording the hero is whole until he slides out of the frame (1:00.2–1:01.8, briefing time 25.6–27.2 s). The engine slices him from 26.0 s and has lost him by 26.6 s
    - The engine's near plane there is 3 (`parkan-sim/src/briefing.rs`; the command view's too). docs/10 reads that each pass puts its own near plane, 0.5 for the world, over the camera's, so this is read as well
    - Fixed 2026-12-23: the briefing's, command mode's and the fallen hero's views are drawn with 0.5
  - [x] Two pale pink sheets hang over the hilltop beside its geyser, seen from the landing site (1:12; briefing time 32–33 s). The recording has a thin violet strip on the ground
    - It was the geyser's light. `Play::light_discs` lays it on the landscape's full-detail faces, but the hill stands three squares off and is drawn at level 1, which lacks those shoulders, so the lit faces float over it. docs/11 reads the game laying the disc from the draw of the cell itself, on the faces it draws
    - Fixed 2026-12-23: the disc lies on each square's faces at the level it is drawn at, and the sheets are gone

## Mission 02 - The Dead City

- Mechanics
  - [x] The enemy builds seven small flyers in the first minute instead of its real army
    - The recording's map shows only ground units at the enemy's base: two new ones by 3:14 (about 120 s on the clans' clock), three by 3:35, all seven by 6:27. The names read at full size are *LWW-7* (12:13, 16:55, 18:01) and *LWW-5* (19:55-20:25)
    - The engine builds SFW-2 to SFW-8, on every level: at 20.1, 28.7, 34.1, 42.7, 51.3, 57.3 and 64.1 s on easy. They fill the clan's limit, so nothing better follows
    - Cause, confirmed: at the clan's first takt function 3, its spare power, answers 0. `c4m2e2`'s `Problems0` takes 0.2 or less for a shortage, wants the player's generator, has nobody to capture it, and asks for the fastest robot it can make at 0.55001, over the best fighter it would ask for otherwise
    - In a throwaway build that answers 1.0 there, the engine builds LWW-2 at 60.1 s, LWW-3 at 102.0, MTW-4, LSW-5, MWW-6, LWW-7 at 229.4 and MTW-8 at 256.5: ground units alone, at about the recording's pace
    - What the game's function 3 answers on that first takt is not read (queued)
    - Fixed 2026-12-23: read, the clan's first distribution step is over the whole briefing, so it opens with power to spare (docs/23, "How often, and where it settles"). On easy the engine now builds LWW-2 at 60.1 s, LWW-3 at 101.9, MTW-4, LSW-5, MWW-6, LWW-7 at 237.3 and MTW-8 at 263.8
  - [ ] The monster's first raid comes about 15 s early
    - Its order comes at the same moment in both, with the first warning. In the recording it is at (1431, 807) at 3:44, 149.5 s on the clans' clock, and the Small Bunker falls at 3:50, about 156 s. In the engine the bunker falls between 138.6 and 142.5 s
    - It is not in its waking, nor its speed at the end of either raid. On the second raid the first leg agrees within about 2 s and the next three take 62 s in the recording against 51.5, where its map does not show the monster. Still open (queued)
    - Half fixed 2026-12-24: a big flyer may creep at 4 to 5 m/s as it sets off on a leg, which the recording shows twice (4.0 s over the first 20 m) and the engine never did (docs/24, "A driven machine's step"). The bunker falls at 143 to 153 s now, by the frame rate, against about 156. The rest is still open (queued)
- Visuals
  - [x] A shut door turns into a black opening from afar
    - In the recording the hatch shows shut on the Research Center from about 220 m (0:54; briefing time 26.5-30 s), on the Large Factory (0:59-1:01; briefing time 33.5-35 s) and in play at 28:38. The engine draws a black hole there, and past 95 m in play; near by it draws the hatch
    - Cause, confirmed: the engine always draws the black quad that stands in a doorway from afar. The game skips the quad whole while the door tied to it is shut (docs/24, "A doorway is tied to the door in it, and passed over while the door is shut"), so this is read and only the engine lags. In a throwaway build without the quads the hatch shows as recorded
    - Only the quads tied to a shut door go: the Research Center's window is black in the recording too
    - Fixed 2026-12-23
  - [x] The Transformer by the enemy's Large Factory is folded the wrong way (briefing time 43.5-47 s, 1:09-1:12.5)
    - In the recording its two launcher boxes stand on top of the hull with the radar low between them. In the engine they hang at the hull's sides, and the radar stands above them on its own
    - The sleeping one of Mission 01 shows the same against Part 8 (6:49-6:53). What folds it is not read (queued)
    - Fixed 2026-12-23: read, a turret's nodes play the body's frames (docs/07, "How the engine plays it"). The hero's torso does too, which holds his view still against his stride as the recordings have it, so `--sway` is gone
  - [x] Yellow smoke rises from the bottom edge of the picture (briefing time 16-20 s, 0:41.5-0:45.5)
    - The recording has none. It is the plume, `tree_smoke_43`, of the tree `s_tree_43` at (1021, 320), which stands just under the frame
    - An object is drawn, with its effects, only from a cell the landscape's draw walks (docs/11), so the engine probably counts that cell as walked where the game does not. Not so, see below
    - Fixed 2026-12-23. The cause was another: the plume draws only while its tree is in the camera's view, and a briefing's view is the strip between 75 pixels from the top and 75 from the bottom (docs/21, "The screen"), which the tree stands under

# Campaign 05

Missions 01 and 02 checked on 2026-12-24 against "Let's Play - Parkan: Iron Strategy, Part 10 "The Last
Gate" (Final)" (hR6FlNr1H38), which plays both to their ends and then wins Mission 01 a second time. The
recording's machine has *EMBM* off, and the engine was run the same way. The level is easy: the second
message comes 120.4 s after the first (10:31.5 and 12:31.9, one unbroken clock), 120.1 in the engine on
easy, 134.6 on medium and 142.6 on hard.

Mission 01, what already matches:

- the briefing's lead-in, camera, cuts, fades, subtitles, sky, ruins and sparks at 24 moments; the
  objectives screen; the first cockpit's weapons, counters and radar; the names LSW-2 to LSW-4 of the
  wingmen, LSW-5, LSW-8 and LFW-7 of the enemy; the wingman menu with its greyed rows
- the ruin's ramps, dock and field; the dock's service, 50 rounds a second for the autocannon; the red it
  casts on the cockpit, once the hero stands where the recording's does
- the generator's inside, its pod and *"Building is captured"*, with *"Objective is completed"* about a
  second later; the capturers sent one after another; each message's 20 s
- the monster: 45.5 s after the first message it stands left of the ruin's torches, at the same bearing
  and size; one hit takes the hero from full life to none, as it seems to at 13:08.6 and 20:24.1; ordered
  onto the generator with its body down to about a third it crawls at 1 to 1.5 m/s, as over 15:41-17:32,
  where a whole one is there in 20 s
- *MISSION FAILED* with the view from over the fallen hero, and *MISSION COMPLETE* at the field

Mission 02 is its briefing alone: the camera, the fades, the buildings, the wreck, the beams and the lava
match at 30 moments.

The hero is missing or cut open in Mission 01's briefing from 0:30 to about 0:38 in the engine. That is the
camera's near plane at 3, found on Campaign 04's Mission 01 against Part 8 and fixed there, not yet in the
engine checked here. The hero's chest also leaned back from the recording's until the turret's own frames
were played (fixed 2026-12-23 with the Transformer's fold); it stands as recorded now.

Not a difference to mend: after a quick load the second message comes 5 s early or more in the recording
(13:25.6, 14:09.3, 14:40.2). The engine's own saves carry every clock on, which is a departure kept on
purpose.

Not compared: the walkers' fight from 4:20 to 6:30, the big flyers, the sounds, the campaign menu after the
win, and the clouds' drift in Mission 02.

## Mission 01 - The Last Gate

- Visuals
  - [x] A puff of white smoke comes and goes before the hero's chest in the briefing (briefing time 14-19 s, 0:40-0:45)
    - The recording has none in 36 frames from 0:29.6 to 0:47.6, nor has Part 8 in Mission 01 of Campaign 04
    - It is the smoke of the hero's own breath, `hero_breath`. It is drawn over everything only while its point, at the mouth, is in view, and in the game the hero's own body hides that point. The engine's test looked through the hero. Fixed 2026-12-24

## Mission 02 - The Epilogue

- Visuals
  - [x] The last subtitle goes 8.8 s early
    - In the recording *"Our forces have landed on Laks..."* comes up at 19:29.7 and stays to 19:46.4 (briefing time 60.9 to 77.6 s). The engine takes it down at 68.8 s
    - Cause, seen: the two stops after it name `ISFINAL_04` and `ISFINAL_05`, for which the game ships no string. The recording leaves the old line up through both and clears it at the next stop, whose id is empty. The engine showed nothing for an id it cannot find. Now read in the game's code, and fixed 2026-12-24
  - [x] A long thin wedge of ground stays dark while the lamp lights the rest (briefing time 10-15.5 s and 35 s, 18:39-18:44 and 19:03.8)
    - In the recording it runs from the left edge of the picture past the saucer's near leg, with straight edges, and keeps the ground's unlit colour while everything around it turns white. In the engine the ground was lit evenly
    - It is one face of the landscape, and the game draws the light on it 7 mm under the ground, which hides it nearer than 16 m to the camera. The game's arithmetic is a little off by design of the processor, and differs between AMD's and Intel's: this is what an AMD machine draws. Fixed 2026-12-24

## The menus

- Mechanics
  - [x] *Credits* cannot be opened
    - In the recording it opens from the main menu at 21:28.2: the names climb the middle of the screen over a backdrop of their own, under a yellow title, headings in white and names in green
    - The engine had the row greyed out. The text ships in the install, `DATA/credits.txt`. It scrolls now, and goes back to the menu by itself after its last line, as the game's code does; the player leaves after 2 s, so the recording does not show that. Fixed 2026-12-24
