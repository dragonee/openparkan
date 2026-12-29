# The sky dome

Over every mission stands a dome: a wide, shallow cap that moves with the camera, so
nobody ever gets nearer to it. Several layers make up the sky on it: a nebula with
stars, a coloured dome that is clear by night and solid by day, and drifting clouds.
Low down, all of them give way to the colour of the fog.

The proof behind this page is in [evidence/dome.md](evidence/dome.md), under the same
headings.

## The dome

The top is 10,000 m above the camera and the rim 24,142 m away, level with the eye.
It is built of five rings and 16 segments; the setting `AtmSkyDetail` changes the
number of segments.

It is coloured by its rings, and the colours run smoothly from one to the next:

- **the top** has one colour;
- **the three rings below it** each have four, one for each quarter of the compass, so
  the sky can differ from one side to another;
- **the rim** has the colour of the fog.

## The layers, from the back to the front

1. **A plain sheet in the colour of the fog**, over the whole screen
   ([below](#behind-everything-the-colour-of-the-fog)).
2. **The nebula, with the stars on it.** The nebula is one picture stretched over the
   dome, and it never repeats. There are four, and each mission names one.
3. **The coloured dome**, which lets the nebula through where its colours are
   transparent.
4. **The clouds**, on a dome of their own.

**The nebula comes out after dark.** The coloured dome is clear overhead at night, solid
by day, and nearly always solid at the horizon. On Mission 01, the first of Campaign 0, it
is this solid, out of 255:

| time | at the top | upper ring | lower ring | at the horizon |
|---|---:|---:|---:|---:|
| 00:00 | 0 | 0 | 120 | 255 |
| 01:30 | 45 | 0 | 140 | 255 |
| 03:40 to 11:00 | 255 | 255 | 255 | 255 |
| 13:15 | 45 | 70 | 230 | 255 |
| 15:00 | 0 | 0 | 120 | 255 |

On the first mission of Campaign 1 the top is clear at every hour, so its nebula is up the
whole time.

**The stars are painted into the nebula**, as a second picture laid over the first. They are
small and sparse. The same coloured dome that hides the nebula by day hides them. They are
drawn only on a graphics card that can lay the two pictures at once. The setting
`AtmStarsOn` has no effect: the game never looks at it.

No recording looks high enough into a night sky to show a star, so this is read from the
game and not seen.

## How the colours change through the day

A [keyframe](day.md#what-the-file-holds) gives the sky at one moment. At any other
moment the game blends the two keyframes around it, each colour and each number in a
straight line from one to the next.

This is what a keyframe gives the sky:

| what | how many colours |
|---|---:|
| the horizon, and with it the fog | 4, one for each quarter |
| the ring above it | 4 |
| the ring above that | 4 |
| the top | 1 |
| the clouds | 1 |
| the [scene colour](colour-and-fog.md#the-scene-colour), the darkest a lit surface can be | 1 |
| where the fog starts and ends | two distances |

The file has two more colours that nothing uses.

## The clouds

The clouds are one picture on a second dome, hung 5,000 m lower than the first. It
repeats three times from the middle to the edge. There are three such pictures, and one
mission names a blank one instead and has no clouds. The setting `AtmCloudsOn` turns the
layer off.

**They are lit by the sun like anything else.** While the sun or the moon is above the
horizon its [main light](day.md#the-light-they-give) falls on them, and while it is
below, the counter light does. The keyframe gives them their own colour, and they are never
darker than the scene colour.

**Only the clouds overhead can be seen.** They have a fog of their own, and lower down it
swallows them:

| looking up at | how much of the cloud is left |
|---|---:|
| straight up | all |
| 40.6° | 77% |
| 17.5° | 7% |
| 4.7° and lower | none |

What is left in their place is the colour of the fog. On missions with a nearly solid
cloud picture this covers the coloured dome too, and the low sky is one smooth colour.
Two briefings in the recordings show just that.

## The layers drift

The pictures slide across the dome all the time.

| layer | moves | a whole picture passes in |
|---|---|---:|
| the nebula | along the diagonal | 5 minutes |
| the stars | along the same diagonal | 100 s |
| the clouds | along one side | 50 s |

**Where the slide starts depends on the computer, not on the mission.** It is counted from
a clock that has been running since the computer was switched on, less any time spent
paused, and from a number the game never sets. So the same moment of the same mission shows the nebula in another place each time
it is played. No file holds it.

openparkan cannot copy that, so it starts the slide with the mission. In the one recording
that was measured, the game's stood 3.5 to 4 seconds further on.

## Behind everything, the colour of the fog

The first thing drawn in every frame is a flat sheet over the whole screen, in the colour
of the fog: the horizon's colour in the direction the camera looks.

**It is the only thing that wipes the last frame away.** The game never clears the screen
in any other way, so where nothing else is drawn, this is what shows.

It shows most below the rim of the dome. The rim is level with the eye, so when the camera
looks down from a height, there is a band between the rim and the far edge of the ground.
That band is the colour of the fog, and so are the rim above it and the fogged ground below.
The recordings show one even colour through all three.

## The sky is drawn behind the world

**The world ends 700 m from the camera.** Nothing farther along the view is drawn: not the
ground, not a building. The sky is far beyond that, so it is drawn by a rule of its own.
It counts as farther than anything else, and fills only what the world leaves open.

| drawn | nearest | farthest |
|---|---:|---:|
| the player's own cockpit | 0.05 m | 10 m |
| the world | 0.5 m | 700 m |
| the sky | 700 m | 50,000 m |

**Past 700 m there is sky, not fog.** The fog ends at 700 m or nearer on every mission, so
ground at that distance would be plain fog colour. But it is not there at all. In the first
briefing of Campaign 1 the nebula shows where there is ground some 800 m away.

**What is nearer than half a metre is not drawn either.** On the
[factory's screen](../36-factory/) the hero is drawn whole from their own eye, and the glass
of their visor is too near to appear.

## Which views have a sky

| view | the sky | the sun or moon | its flare | the weather | robots and shots |
|---|---|---|---|---|---|
| any ordinary camera | yes | yes | yes | yes | yes |
| the reflection in water | yes | no | no | no | no |
| the simpler reflection, which the shipped settings do not use | yes, without the sheet of fog colour | yes | no | no | yes |

- **The simpler reflection is drawn into a finished frame.** The sheet of fog colour would
  wipe that frame out, so it is skipped.
- **The [warbot designer](../37-designer/) turns the sky off**, and the world with it. While
  its black screen is up, neither is drawn, in the view or in the water. openparkan draws
  both and covers them, which looks the same.

What the water shows is in [03-terrain](../03-terrain/).

## What the viewer draws

openparkan's 3D viewer (`uv run openparkan viewer`) shows a mission's sky in a browser, in a
simpler form. The main differences from the game:

- the dome has one colour at the top and one at the horizon, with no compass quarters;
- the stars are added on top of the nebula, and fade in as the daylight drops;
- the clouds repeat four times and not three;
- the sun and the moon stand still, at the top of their paths, while they are up;
- rain falls, but snow and lightning are not shown;
- the [flare](day.md#the-lens-flare) has no 15° limit, and grows as the sun nears the
  middle of the screen.

A slider steps through the keyframes of the mission's first day, and starts at the hour
the mission does.
