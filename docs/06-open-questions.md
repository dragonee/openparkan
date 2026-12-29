# What isn't known

Much of how *Parkan: Iron Strategy* works is known by now, and each page of these
docs says where its subject's knowledge stops. This page says what sort of thing is
still missing, why, and where the lists are.

| to find | read |
|---|---|
| what is being looked for now | [the open questions](../OPEN-QUESTIONS.md) |
| where two passages of the evidence disagree | [the disagreements](disagreements.md) |
| the small gaps nobody is working on | the end of each subject's page, [listed below](#where-each-subjects-gaps-are) |
| what was once unknown, and its answer | [the histories](../COMPLETED-QUESTIONS.md), one to a subject |
| where openparkan's engine does something other than the game | [its stand-ins and departures](../engine/STAND-INS.md) |

What is left is mostly small, and none of it holds the engine up: its list of guesses
at things still unknown is empty.

## What sort of thing is missing

**Things the program says, and nobody has seen.** The code tells what should happen,
but no recording looked at so far shows it. The hero should be able to walk
[through a buoy](24-motion/README.md#what-isnt-known), as nothing found stops
him. No recording at hand is of
[a mission with rain](10-sky/README.md#what-isnt-known).

**Things seen, and not explained.** A recording shows them, and the reason could not
be made out: [who shoots down the flyers](31-packages/README.md#what-isnt-known) in
Mission 03's last battle, or why an enemy of *The Convoy* builds
[medium warbots](15-behaviour/README.md#what-isnt-known). A recording shows what the
player saw and not what the computer worked out, so some of these will stay open.

**Parts of the program nobody followed.** It was read to answer questions as they came
up, and not from end to end. Most of what the
[behaviour scripts' functions](15-behaviour/README.md#what-isnt-known) do beyond their
first step, for one, has not been read.

**Searches that found nothing.** Nothing was found that makes
[a flat battery slow a machine down](24-motion/README.md#what-isnt-known). That is not
a proof that nothing does.

**What something was meant for.** The files hold numbers that the game never reads.
Every explosion carries [two of them](26-damage/README.md#what-isnt-known), 1.0 in all
144, and every mission has
[a word after its map's name](04-missions.md#what-isnt-known). Nothing in the game says
what these were for.

**What depends on the computer.** Some things are in none of the game's files: how
Windows moves [a sound between the speakers](11-effects/README.md#what-isnt-known), or
which robots get [a shadow](07-objects/README.md#what-isnt-known) when more than twenty
are in view, which goes by where they lie in memory.

**The network game.** How two computers talk to each other
[has not been looked at](../OPEN-QUESTIONS.md#how-does-the-network-game-talk). Several
smaller gaps wait on it, about
[captures](27-ownership/README.md#what-isnt-known),
[builders](32-builder/README.md#what-isnt-known) and
[the statistics screen](35-hud/README.md#what-isnt-known) among others.

## On no other page

Two small things about how models are drawn. A model is drawn in groups of triangles
that share a [material](07-objects/materials.md), 15,153 groups in all the game's models.

- 112 of the groups are marked to show their material at a given moment of its
  animation, where the others go by the clock. What gives the moment is not known.
- The game has four ways to draw a surface that wears one texture. All of them multiply
  the texture by the colour of the light on it, and they differ in what becomes of the
  texture's transparency. Which of the four an ordinary group gets is not known.

## Where each subject's gaps are

| subject | what isn't known about |
|---|---|
| Playing the game | [controls](14-controls/README.md#what-isnt-known), [the cockpit](35-hud/README.md#what-isnt-known), [boarding](39-boarding/README.md#what-isnt-known), [command mode](40-command-mode/README.md#what-isnt-known), [the commander's panel](41-commander/README.md#what-isnt-known), [selecting and ordering](42-selection/README.md#what-isnt-known), [the factory screen](36-factory/README.md#what-isnt-known), [the warbot designer](37-designer/README.md#what-isnt-known), [designs](38-designs/README.md#what-isnt-known), [briefings](21-briefing/README.md#what-isnt-known), [menus](43-shell.md#what-isnt-known) |
| Units | [motion](24-motion/README.md#what-isnt-known), [chassis](28-chassis/README.md#what-isnt-known), [turrets](30-turrets/README.md#what-isnt-known), [weapons](29-weapons/README.md#what-isnt-known), [damage](26-damage/README.md#what-isnt-known), [sensors](25-sensors/README.md#what-isnt-known) |
| Bases and economy | [economy](23-economy/README.md#what-isnt-known), [builders and transports](32-builder/README.md#what-isnt-known), [ownership](27-ownership/README.md#what-isnt-known), [research](16-research/README.md#what-isnt-known) |
| The AI and the missions | [behaviour scripts](15-behaviour/README.md#what-isnt-known), [orders and tasks](31-packages/README.md#what-isnt-known), [mission progress](34-progression/README.md#what-isnt-known), [mission files](04-missions.md#what-isnt-known) |
| The world and how it is drawn | [terrain](03-terrain/README.md#what-isnt-known), [the areal map](08-arealmap.md#what-isnt-known), [objects](07-objects/README.md#what-isnt-known), [the sky](10-sky/README.md#what-isnt-known), [effects](11-effects/README.md#what-isnt-known) |
| Files | [NRes](01-nres.md#what-isnt-known), [RsLi](12-rsli/README.md#what-isnt-known), [textures](02-texm.md#what-isnt-known), [controllers](13-control/README.md#what-isnt-known), [saves](17-saves/README.md#what-isnt-known), [the parts database](19-descriptions.md#what-isnt-known), [object names](18-vocabulary.md#what-isnt-known), [resources](20-resources.md#what-isnt-known), [settings](22-settings.md#what-isnt-known) |

A question that is taken up moves to [the open questions](../OPEN-QUESTIONS.md), and
once it is answered, to its subject's history.

What is left to do on the pictures of the 3D viewer is in [the to-do list](../TODO.md).
