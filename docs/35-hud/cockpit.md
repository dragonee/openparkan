# The cockpit

While you drive a machine, the cockpit is drawn over the world. The guns are listed at the top right and
messages appear at the top. The radar is in the middle at the bottom, with a row of small lamps under it,
and a green reticle stands in the centre. This page goes through them one by one.

The panels that show your target and your own machine are in [target-panel.md](target-panel.md). The
objectives, the help screen and the map are in [screens.md](screens.md). The proof behind this page is in
[evidence/cockpit.md](evidence/cockpit.md), under the same headings.

## Everything is drawn on a 640 × 480 screen

The cockpit is laid out for a screen of 640 × 480 and stretched to fit any other, across and down
separately. So on a wide screen everything in it is wider than it was drawn.

All sizes and places on this page are on that 640 × 480 screen, counted from its top left corner:

| part | across | down |
|---|---|---|
| the weapons list | 438 to 640 | from 0, 19 for each gun |
| the message box | 230 to 412 | from 0 |
| the reticle | about 320 | about 240 |
| the radar | 221 to 421 | 327 to 480 |
| the lamps under it | 222 to 420 | 459 to 484 |

In the top left corner is the list of the player's wingmen, one line for each
([31-packages](../31-packages/)).

The pictures are cut out of a few pages of art. Some are grey there, and get their colour only as they
are drawn. They are smoothed when they are enlarged. The letters are not: those are drawn pixel for pixel.

## The weapons list

There is one row for each gun of the machine. From right to left, a row has:

1. **a number**, the key that selects the gun;
2. **a lamp**, which tells what the gun is doing;
3. **the rounds it has left**, or *INF* when they never run out;
4. **a bar with the gun's name**, filled as far as the gun is charged.

**The bar shows energy, not ammunition.** It is full when the gun's
[capacitor](../29-weapons/guns.md#a-gun-is-a-capacitor-a-magazine-and-a-clock) is. The fill shrinks towards
the right. It is green from 80% up, olive from 20% to 80%, and red below 20%.

**The lamp** has five states, two of them yellow:

| lamp | the gun |
|---|---|
| dark | is not selected |
| green | is ready |
| yellow, the first kind | waits between two shots, or has too little energy for one |
| yellow, the second kind | is locking on, or firing, or cannot reach the target |
| red | is destroyed, or has no rounds |

When a gun cannot reach the target, the row says *OUT OF RANGE* in place of its name. The words cover four
cases: the gun needs a target and has none, the target is too far, it is too far to the side of the
barrel, or the gun's arm is still folded.

The lamp shows the last thing the [gun reported](../29-weapons/firing.md#from-one-shot-to-the-next). So
after the very last round it stays yellow until the wait is over, and only then turns red.

**The names.** The hero's guns are *AUTOCANNON 25mm*, *PLASMA RIFLE LS*, *BATTLE LASER ER* and *AWB
MISSILE*. On any other machine a gun goes by the short code it has in the player's own
[research tree](../16-research/), such as *LRL36S*. A gun built into a turret or an animal goes by the code
of that turret or animal. A gun the tree does not list is *NONAME*.

**When the list changes:**

- While the satellite map is open, the list is not drawn.
- While you choose wingmen, all of it is grey and every lamp is dark.
- When you take over a tower, the rounds of every gun read *INF*.

**A voice speaks** when a gun of the machine you drive is destroyed, when it fires its last round, and when
its charge drops below 1%. Each is said once.

## The guided lock

Some guns fire guided rounds, and must [lock on](../29-weapons/rounds.md#waiting-for-a-lock) before each
shot. While one does, four green corners start near the edges of the screen and close in on the target.
When the lock is done they stand round it, on a square 40 across. They grow a little brighter on the way.

The corners are drawn for a gun that:

- fires guided rounds: of the hero's guns, the plasma rifle and the missiles;
- is selected, and has rounds left;
- has a target, in range and in front of it.

If two guns are locking, the second one's corners stand 4 outside the first one's. They are drawn while the
satellite map is open, too.

**The lock is also heard.** It beeps about three times a second while the gun is locking, and five times a
second, with another sound, once it is locked.

The corners close on the point the target's model is built around, which need not be its middle. On the
target dummies of Mission 01 the middle is about 2.2 m higher.

The lock has not been seen in the recordings of Mission 01 and Mission 03: their player never fires the
plasma rifle or the missiles.

## The message box

Messages appear in a see-through green box at the top. There is only one box, so a new message replaces the
one before it. A message stays for 20 seconds.

- **F2** hides the box, and shows it again as long as the message lasts.
- **F1** opens the help screen, whose third page keeps the messages that have come.

Its first line says who sent it:

| the box says | the message is |
|---|---|
| *from: System* | the game's own, such as *Vacant vehicle detected...* |
| *from: Training assistant* | one the mission's script sends |
| *from: Information assistant* | one the script sends and marks as information |
| *from:* and a name | one the game has a sender's name for |

**A long message is cut.** The box holds six lines. A message that needs more ends in *...*, and a last line
tells you to press F1 to see the rest.

The box makes no sound. A voice that comes with a message belongs to the message.

In [command mode](../40-command-mode/) and on the screens of the [factory](../36-factory/) and the research
centre, the box moves to the lower right, to (374, 352), and is wider: 266 where it is 182 in the cockpit.

## The radar

The radar is a disc with your machine at its centre. **Up is where the camera looks**, so the disc turns as
you look around. A blue arrow at its rim marks north, and a red one south. A pale wedge pointing up shows
how much of the way round the camera sees: about 75°.

**What the marks mean:**

| mark | what it is |
|---|---|
| a cross | a flyer |
| a small square | any other machine |
| a larger square | a building |
| a frame round a mark | your current target |
| a magenta triangle | a machine you have picked while choosing wingmen |

The colour says [whose it is](../25-sensors/). On Mission 01 the enemy's machine is red, a flyer nobody has
taken yet is grey, the flyers the player has captured are light blue, and the target dummies are magenta.

**Only what the machine's radar has found is there.** The rim of the disc is as far as the radar reaches,
and the green figure at the bottom gives that range in metres. It is 300 for the hero of Mission 01 and 250
for the hero of Mission 03. At the start of Mission 01 no target dummy shows, because the nearest is 613 m
away. The first one comes on at the rim when it is 286 m off.

**A faint green ring** runs out from the centre to the rim, over and over, with a ping at the end of each
run. One run takes twice the radar's own period, which makes 1.5 seconds on the hero. The ping is heard in the
recording of Mission 01. The ring is too faint to be made out there.

**The gauge on the left is the altitude**, in metres above the water of the map. All the water on a map is
at one height. On a map without any, the count starts 1 m below zero height. The bar is half full at the
water line, full at 100 m above it and empty at 100 m below.

**The gauge on the right is the speed**, in kilometres an hour. Its bar is full at the *Max speed* of the
machine's stat panel. The running hero reads 50.

## The indicators

Under the radar is a row of eight lamps. Each is dark with a grey icon when it is off, and lit with a white
icon when it is on. The fifth is a warning, and lights up red.

| | icon | lit while | key |
|---:|---|---|---|
| 1 | a wrench | the repair system is on | R |
| 2 | | [infrared](../10-sky/colour-and-fog.md#infrared) is on | N |
| 3 | | camouflage is on | H |
| 4 | a figure | you are on foot, or have boarded a robot | |
| 5 | | for 3 seconds after *"Risk area! Landing impossible."* | |
| 6 | a palm | you drive and shoot yourself | A |
| 7 | | the AI does the driving | A |
| 8 | | the AI does the driving and the shooting, and sees to the shields | A |

The last three are the steps of the **auto-driver**, and exactly one of them is lit. Its key goes from one
to the next and back to the first.

The keys are the game's defaults. openparkan has the repair system on G and the auto-driver on Y.

## The reticle

A circle, four arcs round it and a ruler on either side make up the reticle. All of it is green, and none of
it moves.

What moves is **a small green dot**. It stands about 24 from the centre, and it shows which way the camera
looks as seen from the machine's body. Straight above the centre means that you look the way the body
points. When the body turns under the turret, the dot goes round the centre.

On foot the hero's body turns towards where he walks, while the turret keeps his view. So the dot shows how
he is stepping:

| he goes | the dot is |
|---|---|
| straight ahead | above the centre |
| to the left | to the left |
| to the right | to the right |
| forward and to the left | above and to the left |
| forward and to the right | above and to the right |
| back and to the left | above and to the *right* |
| back and to the right | above and to the *left* |

A recording of a whole session bears this out. The dot was found in 132 pictures of the cockpit, always 23
to 25 from the centre and never in the middle. It stands straight above in 82 of them, and up to the left in
37. Which side goes with which step is worked out from the code, because the recording does not show the
keys.
