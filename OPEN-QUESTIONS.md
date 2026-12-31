# Open questions

What is being looked for in the game now. Six questions are open.

- A question stays here until it is answered. It then moves, with its answer, to the
  `history.md` of its subject ([where they are](COMPLETED-QUESTIONS.md)), and what the
  answer leaves over comes back here as a question of its own.
- Small gaps that nobody is working on are at the end of each subject's page, under *What
  isn't known*, and [06](docs/06-open-questions.md) says where to find them.
- **[M1]** to **[M5]** in front of a question means the engine is guessing at the answer, and
  gives the milestone the guess came in with. Those come first. There are none now.
- Not listed here: what is known and only waits for the engine
  ([Read since the stand-in was written](engine/STAND-INS.md#read-since-the-stand-in-was-written)),
  what nothing in the game's files can answer ([Settled](engine/STAND-INS.md#settled)), and work
  on the engine itself.

## Turrets, weapons and camera

### Why does a winged missile of Part 6's raid strike half a second early?

*Raised 2026-12-28, from the recordings' clocks.*

A pair of winged SSMs leaves a raider about 405 m off and strikes **9.7 s** later. By the code
it should take **10.2 s**: it leaves at the raider's velocity and thrusts at 10 m/s² up to 45, with
the raider closing at 12.7 ([evidence](docs/29-weapons/evidence/firing.md#the-rounds-start)).

- The computer's clock is not the cause. It went by 2 ms, which holds the missile's step of 50
  whole.
- Not weighed yet: how well the 405 m and the two instants are known, against half a second.
- Not done yet: the missile's own way set against the picture, frame by frame.

### Does an AI unit under orders wait out its guns' timers?

*Raised 2026-12-30, from the two places that write a gun's wait.*

By the code it does not ([evidence](docs/29-weapons/evidence/ai-fire.md#the-wait-between-shots)). While a
unit goes somewhere, attacks, leaves a building or stops, its task clears every gun's timer each 0.45 to
0.9 s, so a wait of up to 3.3 s should never be seen out. openparkan has them wait it out, so its units
with a magazine fire more slowly.

- **What to look for**: two shots of one gun less than its least wait apart, by a unit on an attack. The
  longest waits are those of the smallest magazines: 1.67 to 3.33 s for a clip of 18 rockets, as the SWW-2
  of C01 M03 carries.
- **It would make fights harder**, so the missions want playing again once it is changed.

### Does a recording show the two rules of an unguided gun's range?

*Raised 2026-12-28, from the turret's line of fire.*

By the code ([evidence](docs/29-weapons/evidence/ai-fire.md#a-guns-range-and-its-units-first-target)):

1. a unit's taser or flamer holds its fire on its first target while that is past its range;
2. a gun that no follower takes has no range at all, as a medusa's is seen to have none. A
   builder's battle-slot `e_gun_lc_03` is one of the 19.

C02 M01's `21mwlk1`, with two flamers of 170 m, is the first to look for.

## Movement and buildings

### Does a generator's sliding door throw a runner?

*Raised 2026-12-31, from a mission plan that ended on a generator's roof.*

By the code it may, and in openparkan it does. A hero who runs in between the two leaves as they slide apart is
thrown up to 6.4 m aside in one tick, in 74 walks of 96, and in 3 of them lands on the roof. One who waits
until they are open walks through ([evidence](docs/24-motion/evidence/buildings.md#a-runner-between-two-sliding-leaves)).
It has been so all along, and no recording was asked.

**To try it in the original**: play *The Field Base* (`CAMPAIGN.00`, mission 3), and run at the Small Generator's
closed door with W held and **without firing**, as a shot opens it from afar. Five or six runs are enough.

**What to look for**: whether the hero is held at the leaves and then goes through, or jumps aside. If he is held, the
engine's sum of pushes is wrong somewhere, and every doorway with two leaves will feel better once it is found.

## AI, scripts, packages and economy

### Can two builders be sent to sites that overlap?

*Narrowed 2026-12-29, from what becomes of a unit on a building that is taken away.*

By the code they can. The site's test asks only about buildings that stand, and the menu takes
away only the Type the first builder was sent for. The later builder is then refused, its ore is
spent, and nothing is said ([evidence](docs/32-builder/evidence.md#one-building-at-a-time)).

The player remembers the game taking no builder's input until a construction is done, and is to
try it in the original:

1. Play *The third party* (`Single.02`). It has one builder, and the Mine, Warehouse, Factory and
   Res. Center open from the start.
2. Build the Mine and the Factory, and make a second builder there.
3. Send one for the Warehouse, and the other at once for the Res. Center beside it, the two sites
   overlapping.

**What to look for**: whether the second builder's menu still offers its row, whether the second
site is green, and what the later builder does, its ore before and after. If the row or the click
is refused, the read has missed a rule, and the engine lacks it.

## Not looked at at all

### How does the network game talk?

The network protocol has not been looked at.
