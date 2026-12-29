# What is known about the game

How *Parkan: Iron Strategy* works and how its files are laid out, worked out from
the shipped game. [The engine](../engine/README.md) is built from these pages.

**New here?** Read [how this was done](09-method.md) for where the facts come from,
then pick a subject below. Words like *areal*, *takt* and *stand-in* are in the
[glossary](glossary.md).

## Playing the game

| | |
|---|---|
| [14 Controls](14-controls/) | keys, the mouse, and how a key becomes a command |
| [35 The cockpit](35-hud/) | weapons list, messages, radar, target panel, map |
| [39 Boarding](39-boarding/) | getting into a warbot, driving it, getting out; the game menu |
| [40 Command mode](40-command-mode/) | a bunker's pod and the camera over the base |
| [41 The commander's panel](41-commander/) | its icons, unit and building pages, order rows |
| [42 Selecting and ordering](42-selection/) | clicks, the selection band, cursors |
| [36 The factory screen](36-factory/) | ordering a warbot, from project to the unit outside |
| [37 The warbot designer](37-designer/) | the designer as a screen |
| [38 Designs](38-designs/) | which parts fit, and how a design is rated |
| [21 Briefings](21-briefing/) | the flight over the map before a mission |
| [43 Menus](43-shell.md) | the menus, options and loading screen |

## Units

| | |
|---|---|
| [24 Motion](24-motion/) | how machines move, stay on the ground, collide and find their way |
| [28 Chassis](28-chassis/) | chassis families, their slots, weight and cost |
| [30 Turrets](30-turrets/) | mountings, gun sockets, and the role a turret gives a unit |
| [29 Weapons](29-weapons/) | guns, ammunition, rounds, and how the AI shoots |
| [26 Damage](26-damage/) | hits, explosions, shields, armour and repair |
| [25 Sensors](25-sensors/) | radar, detection shields and camouflage |
| [33 A unit on one sheet](33-units.md) | printing everything about one robot |

## Bases and economy

| | |
|---|---|
| [23 Economy](23-economy/) | ore and power: who makes, carries and spends them |
| [32 Builders and transports](32-builder/) | building, upgrading, carrying ore |
| [27 Ownership](27-ownership/) | docks, control pods and capture |
| [16 Research](16-research/) | the research tree |

## The AI and the missions

| | |
|---|---|
| [15 Behaviour scripts](15-behaviour/) | the scripts a clan plans by |
| [31 Orders and tasks](31-packages/) | what a unit does with an order, and between orders |
| [34 Mission progress](34-progression/) | triggers, messages, objectives, and how each mission is won |
| [04 Mission files](04-missions.md) | what the `MISSIONS` directory holds |

## The world and how it is drawn

| | |
|---|---|
| [03 Terrain](03-terrain/) | the land, building sites and water |
| [08 The areal map](08-arealmap.md) | the map the AI finds its way by |
| [07 Objects](07-objects/) | models, materials, animation, camouflage, shadows |
| [10 The sky](10-sky/) | day and night, the sky dome, fog, weather |
| [11 Effects](11-effects/) | explosions, beams, lights and sounds |

## Files

| | |
|---|---|
| [01 NRes](01-nres.md), [12 RsLi](12-rsli/) | the two kinds of archive |
| [02 Texm](02-texm.md) | textures |
| [13 Controllers](13-control/) | `.ctl`: what drives a machine, a gun or a door |
| [17 Saves](17-saves/) | `.sav` |
| [19 The parts database](19-descriptions.md), [18 Object names](18-vocabulary.md) | what parts are called, and why |
| [20 Resources](20-resources.md), [22 Settings](22-settings.md) | `.cfg` and `.ini` files, and the game's strings |

## About this work

| | |
|---|---|
| [09 Method](09-method.md) | how this was done, and the clean-room line |
| [00 Feasibility](00-feasibility.md) | whether the engine could be rebuilt at all |
| [05 The shipped engine](05-engine.md) | the game's DLLs and what each does |
| [06 What isn't known](06-open-questions.md) | and [the queue](../OPEN-QUESTIONS.md) being worked on |
| [Disagreements](disagreements.md) | where two passages of the evidence say different things |
| [The rounds](rounds.md), [history](history.md) | what was found when, and what turned out wrong |
| [Writing these pages](WRITING.md) | how they are laid out |
| [The toolkit](toolkit.md) | the Python readers, and checking a claim against your own copy |

## How a subject is laid out

A small subject is one page. A large one is a folder:

- **`README.md`**, and pages beside it, say how the thing works. No code
  addresses. Start here.
- **`evidence.md`**, or a page of the same name under `evidence/`, says how we
  know, under the same headings.
- **`references.toml`** lists each address in the game's code that is cited.
- **`history.md`** has the questions that were closed and the readings that turned
  out wrong.

## What is owed to others

The format reference of [valentineus/fparkan](https://github.com/valentineus/fparkan) has supplied
facts this project failed to find on its own, twice. `msh.md` gave the 140-byte stream-2 header with 68-byte geometry
slots and a node's fifteen trailing words as `slot_index[lod * 5 + group]`;
`rsli.md` gave the `NL` archives their name and their shape — an encrypted
entry table, and members packed one at a time by any of seven methods, which
is why reading them as a single stream could never have worked. The cipher
itself is not in their reference; that came out of `Ngi32.dll`. Everything
borrowed is checked against the shipped data before it is used: the slot
layout accounts for stream 2 exactly on all 434 meshes, and every one of the
26 RsLi members unpacks to the size its decrypted entry declares.
