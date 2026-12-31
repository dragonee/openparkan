# Builders and transports

Two kinds of robot work instead of fighting. A **builder** puts up buildings and
upgrades them. A **transport** carries ore from a mine to a warehouse. The player
picks a builder's site with a full-size model of the building. About 40 seconds
after the builder gets there the building stands, under a blue dome that kills
whoever stayed too close.

The proof behind this page is in [evidence.md](evidence.md), under the same
headings.

## The machines

Both are ordinary robots with a turret of their own.

| | builder | transport |
|---|---|---|
| turret | Mobile builder | Cargobot |
| sizes in the game | small and medium | small, medium and one large |
| carries at most | 2,000 ore | 2,000 ore |
| starts with | 200 or 2,000 ore | nothing |
| guns | on four of the medium ones | a red laser on some |

**Size makes no difference to the work.** A small builder builds whatever a medium
one does, and every size carries the same 2,000 ore.

**A builder has a construction beam, and never fires it.** Neither the AI nor the
player can. What lights up over a building site comes from the building. The beam
still has to be whole: a builder that has lost it can neither build nor upgrade.

## Placing a building

This is done in [command mode](../40-command-mode/), from the builder's
[menu](../41-commander/). The menu has a row for seven kinds of building: Mine,
Warehouse, Factory, Outpost, Research Center, Light Tower and Heavy Tower.

1. **Choose a Build row.** With several builders selected, only the first one
   builds.
2. **Move the model.** It is the bare building at its full size, without its
   batteries, shields and guns. It is one flat colour: green where the building
   may stand, red where it may not. Nothing hides it, whatever stands in front.
3. **Turn it** with the comma key, anticlockwise as seen from above, or the period
   key, clockwise. Each press turns it by about 3°, and holding the key goes on
   turning.
4. **Click on a green site** to give the order. It replaces whatever the builder
   was doing. A click on a red site does nothing.
5. **Right-click or press Escape** to give up. The game says *"Building was
   cancelled by user"*.

The model stands on whatever is under the cursor: the land, the surface of a lake
or the outside of a building. Units, trees and stones are looked through. Where the
cursor is off the map the model stays where it was, and a voice line plays the first
time.

In the game, the parts of the building that lie underground show through the land.
openparkan leaves them out.

## What makes a site good

The site is tested again as the model moves. It is red if any of these fails:

| what is asked | the rule |
|---|---|
| Can the builder get there? | There must be a route from where it stands now. A flying builder is excused. |
| Is it on the map? | A circle round the building, 10 m past its farthest corner, must lie on the map. |
| Is it clear of other buildings? | That circle must not cut another building's, which reaches 5 m past its farthest corner. |
| Can its doors be used? | Every way in must open on ground that units can walk on. |
| Is the ground level enough? | The [footing](../03-terrain/building-sites.md) round the building may be nowhere steeper than about 28°. |
| Is there ore, for a mine? | A lode that has been found must lie within 20 m. |

**The doors make some buildings hard to place.** The three of a Small Research
Center stand 156 m from one another. On Mission 04 only a tenth of the map can be
walked on, and openparkan's copy of the test finds just two small patches where such
a building may stand.

**Only the player's model is tested.** The AI sends its builders without asking. A
building of theirs is refused only if it would run into another one when the builder
gets there.

### The plume over a lode

A lode is marked by a column of light and smoke 350 m tall, white at its foot and
red about it. It goes out while any building stands within 80 m.

In the game a lode burns even if nobody has found it. That matters in one
single-player mission, *The third party*. openparkan shows a plume only over a lode
that has been found.

### In a network game

A new building must also stay 400 m from every other clan's base point, a spot the
mission sets for each clan. A clan is passed over once a player has joined the game to
play it. So on the computer that hosts the game, the rule guards only the clans the
computer plays. On the others it guards the host's clan as well, and those of the
players who joined earlier.

## Building a building

### What it costs

A building costs what its parts cost, and the builder pays from the ore it carries.
A mission can change the prices. These are the usual ones. A builder always puts up
the first building of a kind, and the last column says how many times that can be
[upgraded](#upgrading-a-building).

| building | ore | upgrades |
|---|---:|---:|
| Generator * | 110 | 1 |
| Main Teleport * | 395 | – |
| Mine | 540 | 2 |
| Research Center | 560 | 3 |
| Warehouse | 670 | 2 |
| Small Bunker * | 695 | 2 |
| Outpost | 720 | – |
| Factory | 770 | 2 |
| Medium Bunker * | 1,080 | 2 |
| Light Tower | 1,100 | 2 |
| Heavy Tower | 1,595 | 2 |
| Large Bunker * | 1,646 | 2 |

\* has no row in the player's menu.

### What the builder does

1. **It looks at its ore.** With 100 or more it sets off at once, whatever the
   building costs. For a mine it sets off with any amount. Otherwise it first goes
   to the nearest mine or warehouse of its clan that holds more than 150, and loads
   100 a second until it has the full price.
2. **It drives to the middle of the site** at its full speed.
3. **The building is made as it arrives.** The price is taken, and the builder's
   order is over. The rest goes on [without it](#the-construction-sphere).

**A builder can go into debt**, since 100 ore is enough to set off. On Mission 03 it
has 200 and puts up a mine for 540, so it is left owing 340. The next time it loads,
it makes good the debt as well.

**The player is not told when it goes wrong.** If no mine or warehouse has enough
ore, the order is taken and comes to nothing. If another building is in the way by
the time the builder arrives, nothing is built, and the price is taken all the same.

**A building counts from the moment it is made.** A mission script that counts the
clan's buildings sees it 40 seconds before it stands.

### One building at a time

No rule says a clan may put up only one building at a time. With a single builder it
comes to that, for two reasons:

- **An order waits while the builder is leaving a site.** The click is taken, but the
  builder sets off only when the last building is about done.
- **It runs out of ore.** After the first building, each one but a mine usually takes
  a trip for its whole price.

Two builders can have two buildings going up at once. What the menu does refuse is a
second building of the same kind. Its row is gone once the clan has one, or has a
builder on the way to build one.

## The construction sphere

Every building has a sphere round it that reaches 5 m past its farthest corner, or
20 m for a mine. A factory's is 119 m in radius. While a building goes up, the sphere
is cleared, and then everything left inside it is killed.

| seconds after the builder arrives | what happens |
|---:|---|
| 0 | The building is there but hidden. A cyan glow marks the site. |
| 5 | Every unit in the sphere, or within 20 m of it, is ordered out. That includes the builder. |
| 30 | The site becomes an obstacle, and the AI's routes go round it. |
| 35 | The glow ends. A column of lightning stands on the site, a blue dome rises, and the killing begins. |
| 40 | The building is let into the land and shown. The dome starts to play backward. |
| 41 | The building is finished. The last of the dome is gone soon after. |

**The dome kills units, trees and stones**, whatever hit points they have left. It
does so four times a second, for about five seconds. Touching the sphere is enough. Other
buildings are spared, and so is anything invulnerable.

**A hidden building is not in the way.** Until it is shown, shots pass through it and
nothing can stand on it. While the sphere is an obstacle, nobody can go inside the
building either.

**A recording of Mission 03 shows the same steps.** The lode's plume goes out as the
mine is made. The builder starts to leave about 5 seconds later. The lightning is
first seen after about 37 seconds, and the mine after about 42.

## Upgrading a building

A builder can also take a building of its own clan one size up: a Small Mine to a
Medium one, and that to a Large one. **An upgrade costs no ore.** The new building
keeps the ore the old one held. Which upgrades the menu offers is in
[41-commander](../41-commander/).

**The builder works from outside.** It drives to a spot 30 to 65 m beyond the
building's sphere, in a direction picked at random. If it already stands 20 to 70 m
beyond it, it stays there. On its way it can still be sent elsewhere. Once it has
arrived, it takes no order until the upgrade is done, and nothing can hurt it.

| seconds after the builder arrives | what happens |
|---:|---|
| 0 | Every other unit in the sphere, or within 15 m of it, is ordered out. |
| 26 to 31 | The dome rises over the old building, and the killing begins. |
| 50 | The old building is taken away and the new one stands in its place. The dome fades, but goes on killing for about three seconds more. |
| 54 | The upgrade is finished, and the builder is free. |

**So a unit has about 25 seconds to get clear.** In openparkan, a hero standing 90 m
from the middle of a Small Factory was killed 30 seconds after the builder arrived.

**A unit on the old building** would vanish with it at 50 seconds. None is left there
to do so, because the dome has killed them all by then.

An upgrade can also go wrong:

- **There is nowhere to stand.** The builder tries up to 100 spots. If it can reach
  none of them, the order ends.
- **The building changes hands** before the builder gets there. The builder gives up.
- **The builder is lost during the 50 seconds.** The new building comes at once.

## Transporting ore

*Transport minerals* needs no target. The transport picks its own route:

1. **It goes to the nearest mine** of its clan whose loading place is free.
2. **It loads 100 ore a second** until it has 2,000, which takes 20 seconds. A mine
   that has once dug its 500 [stays full](../23-economy/mission-03.md) whatever is
   taken. Only a newer mine can run dry, and then the transport leaves with less.
3. **It unloads at the nearest warehouse**, also at 100 a second.
4. **It goes back to the mine**, for as long as the order stands.

It never delivers to a factory or a research center. Those draw ore from the clan's
mines and warehouses [by themselves](../23-economy/ore.md).

**If the warehouse is full, the transport waits by its mine.** It picks a spot within
about 30 m of one of the mine's exits and goes there at a quarter of its top speed. At
a Medium or Large Mine that exit is on the far side, 100 m or more from the loading
place. Once the warehouse has any room it sets off again, and tops up at the mine
first.

**If the mine or the warehouse is being built or upgraded**, the transport waits for
its sphere to finish.

**A transport whose turret is shot to pieces stops working.** With less than a fifth of the turret's hit points left it
neither loads nor unloads, and goes on once the turret has more again. By then it has usually sent itself
[to a dock](../27-ownership/#sending-a-bot-to-a-dock), if its clan has one.

**With no mine or no warehouse it waits, and keeps its order.** It sets off by itself once
there is one, or once another transport leaves the mine it needs. The order ends if the mine
or the warehouse it is on its way to is captured, or if either is destroyed while it waits for
room. If either is captured while it waits for room, it goes on waiting.

## What isn't known

- Whether a second builder can be sent to a site that overlaps the one another builder is
  still on its way to. By the code it can, and the later of the two is refused and pays all
  the same. It has not been seen
  ([open question](../../OPEN-QUESTIONS.md#can-two-builders-be-sent-to-sites-that-overlap)).
- What a transport does when the mine it is waiting for is replaced by its upgrade.
- Whether anything besides an upgrade can take a standing building away during play. Four
  places in the code that remove objects have not been followed.
- What becomes of the sphere round a building that is killed or captured while it runs. The
  building's own part of it stops, by the code. What its lights and its last blast then do was not
  followed, and openparkan runs it to its end.
- What one mark on the last stage of a construction is for. Nothing was found that reads it.
- Whether the game itself finds as few sites for a Small Research Center on Mission 04. The
  mission gives the player no builder to try it with.
- Why a network game stops guarding a clan's base once a player has joined to play it. It
  looks as if the rule is meant for the computer's clans, but that is a guess.
- Whether a computer that joins a network game is told about the players already in it. That
  it is not was inferred, and the network rule above rests on it.
