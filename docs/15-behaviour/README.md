# How the computer's clans think

The computer plays its clans by script. Each mission comes with small programs
that say what a clan wants, and the game carries them out: it finds the units,
gives the orders and has the warbots built. The player's clan has a script too,
which watches the objectives.

Every 7 to 8 seconds a clan takes stock:

1. **It drops the problems that are over.** A problem is something the clan wants
   dealt with, such as a building to capture or a base to defend. Each one has a
   weight.
2. **It carries on with those it is already working on.**
3. **It looks for new ones.**
4. **It starts on the waiting problems, the heaviest first**, and goes on until one
   cannot be started.

The script says what to do about each kind of problem. It does so by calling the
game's functions: pick a unit, give it an order, ask how strongly a place is held.
If no unit is free for the job, the script can ask for a new warbot. The game then
chooses a design for it, and the clan's factory gets the order.

## Where to read what

| page | it answers |
|---|---|
| [scripts.md](scripts.md) | What a script is made of, and how to read one. When its parts run. What its formulas can do. |
| [functions.md](functions.md) | What each of the 73 functions a script can call does. What the difficulty setting changes. |
| [planner.md](planner.md) | How strength is counted. How a clan ranks its problems, and what ends one. |
| [designs.md](designs.md) | Which warbots a clan builds and why. How an easy game makes them worse. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **Strength is one figure.** It is a unit's guns and hit points multiplied
  together. The AI uses it to compare warbots, and to measure how well a place is
  held.
- **Difficulty reaches the scripts as one number**: 0 on easy, 0.5 on medium, 1 on
  hard. What it changes is up to each script.
- **An enemy builds only what it has researched**, which is why the first enemies
  build only tiny machines.
- **Other parts of the AI live elsewhere.** The order a script gives is carried out
  by the unit itself ([31-packages](../31-packages/)), and objectives and messages
  are in [34-progression](../34-progression/).

`openparkan behaviour` prints any script in readable form.

## What isn't known

About the enemies of *The Convoy* (C03 M02), as the recordings show them:

- why Enemy 1 is seen building medium warbots. The kinds fit a game that lacked ten of the
  design files, and neither the installed game nor the recordings can show whether that one
  did ([designs.md](designs.md#what-the-recordings-show));
- which of the two enemies built *LTW-34* and *LTW-35*;
- whether Enemy 1's last named warbot was made before the player took the generator, and what
  its factory held in the 8 minutes between losing the mine and falling;
- whether Enemy 2 takes its generator back because it lost it, or because a timer says so.

About the scripts and the planner:

- whether the number 4094 in a script of *Outflanking Maneuver* is a slip for 65534. If it is
  not, three of that mission's "building destroyed" failures can never happen;
- where on its patrol the guard of that mission's bunker is, in the recording. It stands west
  of the bunker, and openparkan's does so in 1 run of 30;
- what a clan builds on a computer that has been on for more than 24.8 days, when the draw
  can point before the start of its list. No recording shows it;
- what `SELECT_BEST_RANGE` was meant to rank designs by. The game never fills that figure in,
  and no script asks for it;
- that the AI's table of clans holds the mission's alliances, which is a guess;
- what some functions do more than one call down. The steps that raise a problem, look one up,
  add up a clan's strength and test an upgrade have been read to the end; others only as far as
  their first call;
- the order in which a loaded clan's list is filed again, which openparkan cannot reproduce.
