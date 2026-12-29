# How the AI picks a warbot to build

The game ships with a store of finished warbot designs for the computer's clans.
When an enemy wants a new warbot, it ranks the designs it may build and takes one
of the best at random. The difficulty usually decides how far down the ranking it
may go, so on an easy game the enemy builds worse machines.

Nine of the 58 [mission scripts](scripts.md) build this way. The proof behind this
page is in [evidence/designs.md](evidence/designs.md), under the same headings.

## The store of designs

The designs are the 77 `.dat` files in `UNITS\UNITS\AI\`: 59 warriors, 4 builders,
4 transports, 3 headquarters and 7 buildings. When a mission starts, the game
builds each one in memory, notes a few figures and removes it again:

- what kind of unit it is, and its size, from tiny to large;
- its hit points when whole;
- the damage of its guns, added up;
- its top speed.

Guns and hit points together give its [strength](planner.md#what-a-strength-is),
the figure the AI uses to compare units. The figures are the same for every clan.
By strength the warriors fall into groups:

| warriors | designs | strength |
|---|---:|---|
| carriers of winged missiles | 5 | 35,828 to 306,867 |
| large | 9 | 2,573 to 14,878 |
| medium | 6 | 250.5 to 458.7 |
| small, armed | 27 | 13.1 to 147.5 |
| tiny | 7 | 7.6 to 11.3 |
| small, unarmed | 5 | 0.065 |

The game also writes these figures to a file, `preload.lda`, meaning to save itself
the work next time. But it writes the file to one folder and looks for it in
another, so it starts afresh every time.

## What research allows

**A clan may build a design only if it has researched every part of it.** Each clan
has a [research tree](../16-research/) of its own, which comes with the mission.
A design that has once been allowed stays allowed.

In seven of the nine scripts the clan never researches anything, so its choice is
fixed for the whole mission. In the other two it researches the cheapest design it
cannot build yet:

| clan | designs at the start | at the end |
|---|---:|---:|
| Enemy 2 in C04 M02 | 43 | 50 |
| the enemies in the two single missions | 9 | 16 |

If a clan has no design of the kind it wants, no order is given.

**The size of the factory is not looked at.** The game works out the clan's largest
factory and then does not use the answer. A design too big for the factory is turned
down later, when the [factory](../36-factory/) should start on it.

## How the designs are ranked

A script says what it wants the best of:

| the script asks for | the game ranks by |
|---|---|
| `SELECT_BEST_COMBAT` | strength |
| `SELECT_FASTEST` | top speed |
| `SELECT_SMALLEST` | strength, and takes the strongest design on a small or tiny chassis |
| `SELECT_BEST_WEAPON` | the guns alone |
| `SELECT_BEST_ARMOR` | the hit points alone |
| `SELECT_BEST_RANGE` | a figure that the game never fills in |

Only the first three are used. Of the 108 places where a script asks for a new
robot, 65 want the best in combat, 42 the fastest, and one the smallest. Eight of
the 42 are after a transport or a builder and not a warrior.

By strength, a bigger chassis beats a smaller one almost always.

## The draw

The game does not simply take the first of the ranking. The script sets a
**spread**, and the game draws one design at random from the first and as many
after it as the spread says. With a spread of 6 it is one of the best seven, each
as likely as the others. With 0 it is always the best.

Six scripts set a spread, and five of them make it depend on the difficulty:

| script | easy | medium | hard |
|---|---:|---:|---:|
| C02 M01 | 2 | 1 | 1 |
| C02 M03 | 6 | 4 | 2 |
| C03 M01 | 3 | 2 | 1 |
| C03 M02, Enemy 1 | 6 | 3 | 0 |
| C03 M02, Enemy 2 | 2 | 2 | 2 |
| C04 M02, Enemy 2 | 7 | 4 | 1 |

The other three, in C01 M03, C01 M04 and the single missions, always build the best
they can. `SELECT_SMALLEST` never draws.

**On a computer that has been on for more than 24.8 days the draw goes wrong.** The
clock it uses has then grown too large, and every draw but the first of the ranking
points to a place before the start of the list. What would be built is not known, and nobody has seen it happen.

## What each clan builds

These are the clans that build from the store, and what they may draw on an easy
game when they want the best in combat:

| mission | clan | warriors it may build | the draw on easy |
|---|---|---:|---|
| C01 M03 | the enemy | 7 | a tiny walker |
| C01 M04 | the enemy | 27 | a small walker |
| C02 M01 | the enemy | 28 | a small walker, two small flyers |
| C02 M03 | the enemy | 11 | two medium wheeled, a small wheeled, a small walker, three small flyers |
| C03 M01 | the enemy | 27 | two medium wheeled, a small wheeled, a small walker |
| C03 M02 | Enemy 1 | 44 | four large tracked, two large wheeled, a medium tracked |
| C03 M02 | Enemy 2 | 44 | three large tracked |
| C04 M02 | Enemy 2 | 43 | two large walkers, a large tracked, two large wheeled, two medium tracked, a medium wheeled |
| the single missions | three clans | 7 each | a tiny walker |

So research is what makes these enemies stronger as the campaign goes on. At first a
clan has only the seven tiny designs, and by C03 M02 it has large ones. Without the rule about
research, every one of these clans would put a carrier of winged missiles first.

**The fastest design is not a fighter.** For seven of the eleven clans it is a small
flyer with no guns, at 24.9 to 27.6 m/s. The four that have only tiny designs get a
tiny helicopter at 13.9 m/s.

## What the recordings show

Two recordings play C03 M02, *The Convoy*, on easy, and the target panel names what
the two enemies build. A name such as *SWW-5* says small, wheeled, warrior, and the
clan's fifth.

**Enemy 2 agrees with this page.** It builds some two dozen *SWW*, one after
another. Its script asks for the smallest, and the strongest small design it has is
a small wheeled one.

**Enemy 1 does not.** Thirteen of its builds can be read:

| kind | expected of 13 | recorded | expected without the `AI_*` files |
|---|---:|---:|---:|
| *LTW*, large tracked | 7.4 | 1 | 1.9 |
| *LWW*, large wheeled | 3.7 | 3 | 1.9 |
| *MTW*, medium tracked | 1.9 | 5 | 5.6 |
| *MWW*, medium wheeled | 0 | 4 | 3.7 |

A medium wheeled warbot should not be possible at all: it is eighth in the ranking,
and the draw stops at seven. But ten files in the store have names that begin with
`AI_`, and four of the seven best are among them. Take those away, and the draw
gives just the kinds that were recorded, in about the right shares.

So the recorded game probably did not have those files. That cannot be checked. Two
of the `AI_*` designs are exact copies of others in the store, so nothing about the
designs themselves could keep one out and let the other in. And the game shows a
unit's kind and number, never the name of its file.

**No small flyers were seen, and none could be built.** Once the player captures one
of Enemy 1's buildings, the clan asks for its fastest design, to take the building
back. By then it has lost either the ore or the factory it would need
([planner.md](planner.md#when-a-clan-loses-a-building)).
