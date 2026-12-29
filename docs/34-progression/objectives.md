# Triggers, objectives and the end of a mission

A mission moves on by a script. Every two seconds the script of the player's side
asks where the hero is and how many robots each clan has left, and answers with a
message or by completing an objective. When every main objective is complete the
mission is won. Then nothing stops: the world plays on behind a panel until the
player presses Esc.

The proof behind this page is in [evidence/objectives.md](evidence/objectives.md),
under the same headings.

## When a script looks at the mission

Every clan in a mission has a script, and the game runs it in parts
([15-behaviour](../15-behaviour/scripts.md#the-handlers)):

| part | when it runs |
|---|---|
| the mission itself: messages and objectives | every 2 seconds, for the player's clan only |
| the clan's own affairs: what to attack, build or defend | once in the clan's **turn**, every 7 to 8 seconds, for every clan |
| what to do about an event, such as a lost building or a hero at a [Teleport](../27-ownership/) | at once |

A script has a memory of its own. That is how it knows that a message has been
played or an objective is done, and a saved game keeps it.

**Nothing runs during a briefing or while the game is paused.** But both clocks are the
computer's own, so what fell due meanwhile runs as soon as play goes on. A building's
screen and the designer do not pause anything.

When a clan gets a new unit or building, its next turn comes 1.4 seconds sooner.

## Trigger areas

The mission's file holds a list of *routes*. They are not paths. Each is an outline
drawn on the ground, and scripts use them to ask one question: is this unit inside?
Height does not count.

There are 34 of them in the 29 missions, and the scripts ask 36 times. In 32 of those
the unit is the hero. The other four are:

- the player's second unit in Mission 04;
- a neutral transformer in *The Convoy*;
- two enemy walkers in *Interception*.

**The game does not look at where a unit is at that moment.** It keeps a list for
each area, and a unit reports its own place:

- the first time as soon as it is in the game;
- after that every 2 to 5 seconds, but only if it has moved more than 5 m or
  crossed into another [areal](../glossary.md#the-land-and-the-sky), a patch of the map the AI
  finds its way by.

So a message can come some seconds after the hero has crossed the line. It makes no
difference who drives: the hero reports as every other unit does.

**A dead unit still counts as standing in its area** until its wreck is removed. For
most machines that is 2 seconds after it dies, and for some up to 11. It takes longer
while a part that was knocked off is still in the air. A destroyed building stays on
the list for good.

## Counting robots and buildings

Many objectives come down to a count: how many robots, or how many buildings, does
this clan have? Each clan keeps one list of both.

- **A new unit is on the list at once**, and so is a captured one on its new owner's.
- **A lost one stays until its old clan's next turn**, 8 seconds at most. Until then a
  destroyed robot still counts, and a captured one counts for both sides.

So *destroy all the enemies* may complete some seconds after the last of them falls.

A recording of *The Convoy* shows counts rising and falling. The objective to hold
three generators completes with the third. Then the enemy takes one back, and the
objective opens again without a word. When the player recaptures it, *"Objective is
completed"* appears a second time, within a second or two.

**Four campaign missions have a bonus objective to leave the enemy without a
building**, whether by destroying or by capturing: *Unstable Equilibrium*, *The Lost
Key*, *The Silver Eye* and *The Dead City*. The two single missions want the enemy's
robots gone as well.

**To take a neutral warbot**, which some objectives ask for:

1. Be on foot, as the hero.
2. Make the warbot the target, with the right mouse button or with Tab.
3. Come within 20 m of it and press Enter.

It counts as the player's at once. If it is one that can be boarded, the hero gets
straight in ([39-boarding](../39-boarding/)).

## Messages

A message is a text and a voice, listed in `messages.cfg`. A script asks for one by its
number.

- **The first time**, the voice is played, and the text appears in the message box and
  is kept in the message history. The box says who is speaking: *from: Training
  assistant* or *from: Information assistant*.
- **Any later time**, nothing is spoken. The box says *"Recieved message is already in
  history"*, spelled that way, and under it *"Press F1 to see it."*

Voices never speak over each other. If a script asks for two messages at once, the
second voice waits for the first to end.

The box itself is described in [35-hud](../35-hud/cockpit.md#the-message-box).

## Objectives and the end of a mission

`mission.cfg` lists a mission's **primary** objectives, and after them the **bonus**
ones. A script can do three things to an objective:

| what the script does | what the player sees and hears |
|---|---|
| completes it, if it is open | *"Objective is completed"*, with a voice |
| fails it | *"Objective has failed"*, with no voice |
| opens it again, because a count has fallen back | nothing |

A failed objective cannot be completed unless the script opens it again.

**A mission is won in one of three ways:**

- **Every primary objective is complete.** The game checks after each completion.
  Bonus objectives never hold a mission back.
- **The script says so.** The missions that end at a Teleport are won like this, as the
  hero reaches the way out.
- **It is only a briefing.** *The Prologue* and *The Epilogue* have nothing to play.
  They are won when the [briefing](../21-briefing/) ends or is skipped.

**It is lost in one of two:**

- **The hero is lost**, whether or not the player is driving him at the time. The view
  turns to him and the mission fails.
- **The script says so.**

Losing a warbot that the hero is riding in does not lose the mission. He is put out
beside it ([39-boarding](../39-boarding/)).

A network game is also won when another side loses its hero and at most one hero is
left. That is inferred.

## The last six missions, and what wins each

These are worked out from the missions' scripts. Each was then played to its win in
openparkan with nothing but the hero's own keys and orders, though he and what he drove
were kept from dying.

| mission | won when | lost, besides by losing the hero |
|---|---|---|
| C03 M03 *Interception* | both enemy transports are destroyed before either gets through, and the neutral one is captured | an enemy transport reaches the area it is making for; the mission fails 25 s later |
| C03 M04 *Foggy Island* | the hero leaves by the Teleport | the Teleport is destroyed |
| C04 M01 *Brute Force* | all three monsters are destroyed | nothing else |
| C04 M02 *The Dead City* | the hero leaves by the Teleport | nothing else |
| C05 M01 *The Last Gate* | the hero leaves by the Teleport while he holds the generator | the generator is destroyed |
| C05 M02 *The Epilogue* | its briefing ends | nothing else |

What is good to know about them:

- ***Interception* can become impossible to win without being lost.** If the neutral
  transport is destroyed, its objective fails and nothing else happens. The mission
  just goes on.
- ***Foggy Island* is two islands**, and nothing on foot can cross the water between
  them. On the hero's side stands a neutral flyer he can board. The Teleport takes
  nobody who does not hold the generator, and above the easy level the enemy sends one
  of its small warbots to take the generator back.
- ***Brute Force* keeps its monsters asleep.** Each wakes when the hero walks into its
  area. Once all three are awake they are ordered against each other first, and against
  the hero last. In openparkan two of the three die of that at every difficulty. The
  neutral warbot near the landing is the way to finish the third.
- ***The Dead City* has no Teleport at first.** It is put down when the hero is in the
  ruins. It is the player's from the start, but three enemy warbots come with it. The
  research centre stands on a plateau that only a flyer can reach, and winning does not need it.
- ***The Last Gate* punishes waiting.** The enemy sends three small flyers for the
  generator it has lost, one after another. When the last is gone, its monster moves
  up. Some two minutes later the player is given three transformers, and after two and a
  half the monster is ordered onto the generator. It is little threat if it has been
  shot to pieces by then. The Teleport's way out is on the undamaged floor of the ruin:
  take the ring at ground level, then go down one of its four ramps.

## After the outcome

The panel takes the place of the instruments. Behind it the units, the scripts and the
voices carry on, and no timer ends the mission.

| | title | what it offers |
|---|---|---|
| won | *MISSION COMPLETE !*, in green | Esc |
| lost | *MISSION FAILED...*, in red | Esc, R to restart, L to load a game |
| the network session broke off | *Multiplayer session lost*, in green | Esc |
| leaving | *Exiting...*, in green | – |

- **Esc** goes back to the menus. If the game is paused, the first press only lifts the
  pause.
- **R** starts the same mission again at once.
- **L** opens the menus' load screen, where any save can be picked. It is not a quick
  load.
- **F8**, the quick load, works here too, though the panel does not say so. It goes
  straight back into the game. There is none in the training campaign or in a network
  game.
- **F7**, the quick save, does nothing here.

In a network game R and L are not offered, and the player whose computer runs the
session is warned that leaving ends it for everyone.

**A win can still be lost.** Because play goes on, a hero who dies behind the green
panel should turn it into a failure. This is worked out from the code.
openparkan does otherwise: after a win it takes the controls away, all but Esc and the
quick load. Its `--play-on` switch brings the game's way back.

## Back to the menus

**A win is written down when the player leaves**, in `MISSIONS/dispatcher.ini`. The
menus then open on the campaign or the single mission that was just played.

**Nothing starts the next mission by itself.** The menus come back on the row just
played, and the player picks the next one. openparkan puts the cursor on the next row
instead, unless it is started with `--same-row`.

The game has no list of its missions. It looks at the folders each time a list is opened:
campaigns counted from 00, missions from 01, until a number is missing. The name shown is
the first line of the folder's `descr` file.

- **A mission opens when the one before it is won**, and a campaign when every mission of
  the one before it is.
- **Both single missions are always open.**
- **`ALL_AVAILABLE=1`** under `[COMMON]` in `dispatcher.ini` opens everything.

The menus themselves are in [43-shell](../43-shell.md), and what a save holds is in
[17-saves](../17-saves/).
