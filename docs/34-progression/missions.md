# The training missions and *The Convoy*

The four training missions teach the game a piece at a time: shooting, building a
warbot, running a base, and leaving a map by its Teleport. A short script runs each of
them. Every two seconds it looks at where the hero stands, who owns which building and
how many robots each side has, and from that it plays messages and ticks off objectives.
*The Convoy* is here too, as the first campaign mission where an enemy acts by the clock
and not in answer to the player.

The proof behind this page is in [evidence/missions.md](evidence/missions.md), under the
same headings. How areas, messages and objectives work in every mission is in
[objectives.md](objectives.md).

## Mission 01, *Line of Fire*, end to end

The hero starts on an island with targets to shoot, two neutral warbots, and one enemy
warbot. There are three objectives, and they may be done in any order:

1. **Destroy all the targets on the island.**
2. **Capture the neutral warbots.** This is done when no neutral robot is left and the
   player has at least one captured warbot besides the hero.
3. **Destroy the enemy warbot.**

The mission is won the moment the last of the three is complete.

The lessons are messages, set off by where the hero walks or by what he has done:

| when | the message is about |
|---|---|
| at the start | a welcome, how to move, the message history |
| the hero walks into the next area | zoom, infravision and the map |
| the area after that | choosing guns 1 to 4 and firing |
| the area where the neutral warbots stand | capturing a neutral warbot |
| the area in the north | ordering an attack |
| fewer than five targets are left | guided missiles |
| no targets are left | find some troops |
| the neutral warbots are taken | go north; the troops menu |

**An area's message plays only when the hero comes in from outside every area.** If he
walks straight from one area into another that touches it, nothing is said. If he comes
into two at once, both messages play. The other training missions work the same way.

## Mission 02, *The Constructor*, end to end

The hero captures a factory, builds a warbot in it, flies the warbot to an island and
captures the Outpost there. The factory and the Outpost are neutral. The player owns one
generator, and may have **one robot besides the hero**. Two medusas, hostile animals, hang
over the land to the north-east.

1. **Capture the Large Factory**, "the building with three pipes". Near it a message
   explains how: go inside and stand on the green platform. Once it is his, others say that
   the factory runs itself and point out the constructor button.
2. **Build a warbot.** When it is ready the player is told to get out, because it leaves
   through the factory's gates. In the recording it took 63 s from the design's
   acceptance.
3. **Capture the Outpost on the island.**

**The island can only be reached by air.** A lake surrounds it, and [a lake's bottom kills
whatever walks on it](../24-motion/ground.md#water-and-lava). The shortest way across is
49 m of it.

The mission is won when all three are done. Destroying both medusas is a bonus. They may be
left alive.

Three smaller things:

- **While the hero rides a warbot, he counts as being where it is.** The last area's
  message plays as he flies over the lake.
- **The message about flying comes from the game, not from the script.** In a training
  mission it plays when the player takes over a flyer.
- **Only the hero's death fails the mission.** The script would also fail it if one of the
  buildings were no longer there. That never happens, because a destroyed building still
  counts as being there. The same goes for Missions 03 and 04.

In the recording the factory is taken 30 s after the cockpit appears, the warbot is ready
after 2:22, and the mission is won after 4:25.

## The medusas

A medusa ("L Brainless Tentacle") is a flying animal with one gun.

| | |
|---|---|
| top speed | 13 m/s forward, 2 m/s sideways and up |
| hit points | 2,500 in its main piece, 500 in each of eleven others, 1 in the last |
| gun | one spit every 0.83 s, and it never runs dry |
| a spit | 90 m/s, reaches 200 m, 400 damage within 5 m of where it lands |

**It keeps to a pasture.** The medusas of Mission 02 have two, and move from one to the
other at random every one to three minutes. A grazing medusa shoots at nothing. It
attacks:

- a hostile unit that comes within 20 m of the pasture's middle;
- anything that hurts it, from however far. It goes for whoever fired for 20 s, but
  strays no more than 60 or 70 m from the middle of its pasture.

**It hangs high.** Each place it flies to is 45 to 95 m above the ground. In the recording
one is at least 42 m up before anything has provoked it.

**It does not always set off.** A hovering medusa can start to move only at certain
moments, 3.8 s apart, and only if it is not already meant to be going fast. A steep climb
starts slowly enough. A level flight often misses its moment, and the medusa then drifts
where it is until that flight's time is over.

**Away from its pasture, it flies there on its own.** On *The Arrival*, where a pasture may
be 500 m off, that takes about a minute in openparkan. No recording shows the game doing it.

**It aims by flying.** Nothing turns an animal towards its target but its own movement.
The gun tilts up or down to the target's height, and the shot goes wherever the body
faces. So a medusa:

- shoots only while it is moving, and only when it faces within about 32° of its target;
- flies more or less towards a distant target, and spits in that direction;
- mostly passes beside or behind a target closer than about 100 m, and holds its fire
  while it faces away.

The bird and the tushkan aim the same way. What an animal does in a fight is in
[31-packages](../31-packages/reactions.md).

## Mission 03, *The Field Base*, end to end

The player has a small base to get going: a Small Warehouse, a Large Factory, a builder and
a transport. A neutral generator and a neutral bunker stand nearby, with one lode of ore
85 m from the builder. Three enemy flyers wait on a plateau more than 1.3 km from the base.

1. **Capture the Small Generator**, north-north-east of the start. The base has energy.
2. **Capture the Small Bunker.** This opens [command mode](../40-command-mode/), and the
   player is told to order the builder to put up a mine.
3. **Build the mine.** It counts from the moment the builder begins it. In the recording
   that is 40 s before it stands finished.
4. **Build four warbots.** Four is also the most there can be. Every robot needs one of
   its side's *minds*; the player has seven, and the hero, the builder and the transport
   use three. The factory lists two ready designs from the start: a walker with two
   autocannons and a wheeled one with two guided missile launchers.
5. **Destroy the enemy patrol.**

The mission is won when all five are done.

**The enemy waits for the fourth warbot.** Until then its three flyers are shut down: they
shoot at nothing and answer nothing. As the fourth warbot completes objective 4, the player's
own script sends them to the base. Two make for a place 140 m west of the bunker, and one
for a place 74 m from the generator. In the recording the fighting starts 84 s later.

**A lesson can be missed.** In the recording neither the builder's message nor the
transport's ever plays. Each plays when the hero comes near that machine, and he walked
straight from the lode to the bunker, 8 m outside one area and 21 m outside the other.

The message about placing a building comes from the game. It plays when the building's
model appears under the cursor.

In the recording the generator is taken 26 s after the cockpit appears and the bunker
after 1:28. The fourth warbot is ready after 4:04 and the mission is won after 5:39.

## How a script's order is answered

A script may give orders to any side's units, which is how the player's own script sends the
enemy patrol in Mission 03. The order reaches the unit at once, and the script gets one of
three answers:

| answer | what it means |
|---|---|
| taken | the unit has started on it, or has put it behind the orders it already has |
| refused | the unit is there and will not do it |
| no such unit | it is gone |

These refuse an order:

- **A unit that can hardly move**, its drive so damaged that it could not reach 0.5 m/s.
- **A Tiny Tower**, always. It carries a kind of battery the order's check does not
  accept. In four missions a script's orders to a whole group can reach one, and it stays
  where it is.
- **A factory that cannot start the build**: no free mind, a chassis too big for it, or a
  part not yet researched. If it is busy, it takes the order, and the build fails when its
  turn comes.
- **A builder in the middle of an upgrade**, until it has finished.

Scripts seldom look at the answer. Of the 236 places where they give a single unit an order,
21 do. *The Convoy* has four of those, and [there it can be heard](#the-convoys-two-raids).

## Mission 04, *Teleport*, end to end

The last training mission is about leaving the map. The hero has a tiny helicopter, and
the map's only generator is already his. A mobile headquarters (HQ) on wheels stands
66 m away. That, the Large Factory, the Research Center and the Main Teleport are neutral.

1. **Capture the mobile HQ**, "a Bunker on wheels". Pressing Enter inside it opens command
   mode.
2. **Find and capture the big Factory on the plateau.** The helicopter can be sent to
   search for it and take it.
3. **Find and capture the Research Center.** The factory lacks parts, and the Center
   develops them. A suitable turret is the last thing missing.
4. **Develop and build a large flying warbot.** The script only counts robots, so any
   fourth robot would do.
5. **Find and capture the Teleport.**
6. **Get to the Teleport and leave the training grounds.**

**Nothing ever ticks off the sixth.** Finishing the list therefore cannot win this mission.
It is won when the hero goes through the Teleport, whatever else has or has not been done.
The Teleport has to be his first, and it works as soon as he takes it, because
[it needs power](../27-ownership/) and the only generator is his.

**There is room for just one more robot.** The player has three minds. The hero and the
helicopter use one each, and a captured HQ uses none.

In the recording the hero walks from the Research Center to the Teleport, and never boards the
flyer, which took 62 s to build. Counting from the first sight of the cockpit, with the hero
already beside the HQ, the factory is taken after 1:39, the Research Center after 2:59 and the
Teleport after 5:34. The mission is won 11 s later.

## Large flyers in the recordings

Mission 04's briefing sends the large flyer to the HQ under its own control, and then has
the player fly it up to the Teleport's plateau. No recording shows that flight. Others show
most of its parts, on other maps, and openparkan was compared with those:

- **A large flyer under its own control.** On *Ballen's Crossing* one covers the 312 m to
  the first point of its route in 17.1 s. In openparkan it takes 17.7 s.
- **A large flyer in the player's hands.** With the same large turret as Mission 04's, that
  one does 77 km/h level and 85 km/h climbing. Another, on *Foggy Island*, does 42 and
  47. openparkan matches both. Mission 04's own flyer should do 68 km/h by the designer's
  figures once its player has tuned it, and 58 before that, but is never flown.
- **Landing.** The game refuses it over rough ground: "Risk area! Landing impossible." The
  two landings seen are on Mission 02's island and on low ground on *Foggy Island*. None is
  on raised ground like the Teleport's plateau.

**A flyer sent somewhere does not stop to fight.** A unit told to *go* passes enemies by.
One that is standing or on patrol turns on them. So if *Ballen's Crossing*'s enemies are
left in place, openparkan's flyer is shot down before it reaches the first point: a patrol
wears away its shields and a tower's missile finishes it. By the same rules the game's would
be too, but no recording shows one try. In the one above, those enemies had already been
fought.

## The Convoy's two raids

The player of *The Convoy* holds a Small Bunker, a generator and a factory. There are two
enemies, and the second comes for these buildings. It does so by its own clock, whatever
the player is doing:

| what the second enemy does | easy level | difficulty 0.5 |
|---|---:|---:|
| first raid | 10:22 | 7:52 |
| sets out to capture a building | 15:00 | 11:40 |
| second raid | 18:40 | 15:20 |

The clock runs slightly slow. It adds 7 s every 7 to 8 s, so at difficulty 0.5 the raids
come about 8 and 15 minutes into play. The 0.5 is the value the game's own file gives.

**Each raid is a single warbot**, and they are the two heaviest of the mission:

| | carries | sent against |
|---|---|---|
| first raid: a medium wheeled warbot | two *Medium winged SSM*s (guided missiles, 60,000 damage a round, 700 m) and a taser | the Small Bunker, or a factory if there is no bunker |
| second raid: a large wheeled warbot | four *Large Winged SSM*s | the Small Bunker, then the factory |

A message warns of each raid, and each comes only once. **If the raider is already dead, the
two scripts differ.** Nothing is sent either way, but the first raid still gives its
warning, because the script takes "no such unit" for an order given. The second says nothing.

Two more things in this mission are scripted:

- **The large spider** is kept still until the hero walks into a certain area, and is then
  ordered to attack him. On the easy level it is told to patrol near one spot instead.
- **Taking an enemy's generator**, which the mission asks for, makes that enemy want it back.
  The second enemy has units that can capture, and goes after it. The first has none, and by
  then cannot build any.

## Why one recording has no second raid

Two recordings show *The Convoy* on the easy level. In one, the second warning comes at
22:32. In the other it never comes in the whole 41 minutes, though the first did and the
bunker was still standing.

**The second raider was already dead.** With no order, it had left its post and gone 680 m
up the road to the northern bridge. It was destroyed there at 19:29 of the recording, about
three minutes before its time. What drew it away is not seen.

Two other explanations were ruled out:

- **A loaded game.** The player had loaded a save between the raids. So had the player of the
  other recording, and that raid came.
- **A raider too damaged to take the order.** Such a machine would have been within a few
  hits of death at just that moment.

openparkan shows a third way for the raid to stay silent. If the player does nothing at all,
the first raider destroys the bunker and the enemy captures the factory. The second raider
then has nothing left to be sent against.
