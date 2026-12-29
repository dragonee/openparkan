# Ore and power

A clan lives on two things. **Ore** is dug by mines, kept in warehouses, and spent on
warbots, research and new buildings. **Power** is made by generators and used up by
buildings as they work. Both are shared by the whole clan: no building has a mine or a
generator of its own.

It goes round like this:

1. **Generators** make power, and **mines** dig ore up to a small store of their own.
2. **Transports** carry ore from a mine to a **warehouse**, which holds eight times as
   much.
3. **Four to five times a second** the game shares out what the clan has. Ore goes from
   the mines and warehouses straight to the factories and research centres. Power goes
   into each building's batteries.
4. **Factories and research centres** turn both into warbots and technologies. How fast
   depends on their size, on the batteries, and on what they were given.
5. **The two bars at the top right** of command mode show how the clan is doing.

## Where to read what

| page | it answers |
|---|---|
| [ore.md](ore.md) | How much a mine and a warehouse give. What a warbot and a technology cost. Who gets less when there is too little. Why a factory stops at a certain number of bots. What the Ore and Energy bars mean. |
| [power.md](power.md) | Why a larger building works faster. What a shortage of power does, and when it begins to be felt. What a bot spends its battery on. |
| [mission-03.md](mission-03.md) | How a whole base runs, second by second: a mine, a transport's round, and five warbots, set against a recording. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **Efficiency is a building's size.** It is 1 for a small mine, factory or research
  centre, 3 for a medium one, 5 for a large one, and 7 for the enhanced research centre.
  It multiplies how fast the building works. Damage and an empty battery lower it.
- **The computer's clans play by the same rules**, with their own ore, power and number
  of robots.
- **The army has a limit however much ore there is.** Each robot takes one of the clan's
  CPUs, the hero too, and a mission gives a clan between 2 and 17.
- **A robot has a battery of its own**, which the clan's power does not refill. A dock
  does.

Nearby subjects have folders of their own: the
[factory screen](../36-factory/), [research](../16-research/),
[builders and transports](../32-builder/), and [what a design costs](../38-designs/).

## What isn't known

- Why the transport in the recording stands about 1.5 s at the corner short of the
  warehouse, about twice as long as openparkan's does. The player said to leave it there.
- What speed a clan short of power settles at in play. It is worked out from the rules, and
  has not been measured in a recording.

Searches that found nothing, which is not a proof:

- whether anything reads the mission's setting for how long a free construction takes;
- whether anything ever changes a building's priority for ore and power;
- whether anything adds CPUs to a clan during a mission.
