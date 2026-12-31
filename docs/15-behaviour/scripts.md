# The mission scripts

What a clan does in a mission is written down in a script. An enemy's script
decides what to capture, what to defend and which warbots to ask for. The
player's ticks off the objectives and says when the mission has failed. The
scripts are small programs, and all of them can be read in full.

The proof behind this page is in [evidence/scripts.md](evidence/scripts.md),
under the same headings.

## The file

The scripts are the 58 `.scr` files in `MISSIONS/SCRIPTS/`. They are not text:
somebody wrote them in another form, and what ships is the compiled result.
`openparkan behaviour` lists them, and `openparkan behaviour c1m2e` prints one in
readable form.

A script is a list of **handlers**. A handler is a named piece of the program
that the game runs on some occasion, and it is a list of numbered **lines**. A
script has from 9 to 37 handlers, and the longest has 585 lines in all.

Other files stand beside the scripts:

| file | what it holds |
|---|---|
| `varset.var` | the [variables](#the-variables), one list for every script |
| `.fml`, one to a script | the script's [formulas](#formulas) |
| `.trf` | not part of the scripts: a [research tree](../16-research/) |

A script gets things done by calling the game's own **functions**. There are 73,
known only by number, and [functions.md](functions.md) says what each does. Every
script begins with that count. If it is another number, the game writes *Scripts
are not up to date* as an error, and carries on.

## The handlers

**Nine are in every script**, because the game itself runs them:

| handler | when it runs |
|---|---|
| `Init` | once, to set the mission up |
| `Mission` | at most every 2 seconds, and only for the player's clan |
| `Problems0` | every 7 to 8 seconds, to see to the clan's problems |
| `Fort_Task_Complete` | on an event about one of the clan's buildings |
| `Fort_Captured` | when the clan has just lost a building |
| `Mech_GeneratorFound`, `Mech_Mineral_Found`, `Mech_Task_Complete` | on events about its units |
| `Hero_Teleported` | when a hero reaches the way out at a main teleport |

A script can swap `Problems0` for another handler named `Problems` and a number.

**Most of the rest are the clan's problems.** A problem is something the clan
wants dealt with, and it always comes as two handlers. The one ending in `_Start`
says what to do about it first, and the one ending in `_Continue` what to do while
it lasts. If either is missing, the problem cannot be raised.
[planner.md](planner.md) tells how a clan chooses between its problems.

There are fourteen kinds, and a script has any number of them from none to 13:

| problem | scripts | problem | scripts |
|---|---:|---|---:|
| `PBM_BUILDING_INF_CAPTURE` | 14 | `PBM_BUILDING_ATTACK` | 4 |
| `PBM_ROBOT_NEEDED` | 9 | `PBM_N_OPTIMAL_TRANSPORT` | 4 |
| `PBM_BASE_DEFENCE` | 8 | `PBM_BUILDING_NEEDED` | 2 |
| `PBM_BUILDING_PROTECT` | 7 | `PBM_MAKE_RESEARCH` | 2 |
| `PBM_PLACE_PROTECT` | 7 | `PBM_MINE_NEEDED` | 1 |
| `PBM_ATTACK_UNIT` | 6 | `PBM_N_E_ENERGY` | 1 |
| `PBM_BUILDING_CAPTURE` | 6 | `PBM_UPGRADE_NEEDED` | 1 |

**Five are neither.** `All_Defence`, `BUILD_MINE`, `Easy`, `Normal` and `Hard` are
shared pieces that another handler hands over to. The game never runs them
itself.

## The variables

All scripts use one list of 231 variables, in the text file `varset.var`: 200
whole numbers and 31 numbers with a fraction. Each line gives a name and the value
it starts with.

**Twenty-three of them no script may set.** `f0` to `f9` and `d0` to `d9` are
simply the numbers 0 to 9. The game sets the other three: which problem is being
worked on, who sent the event, and the
[difficulty](functions.md#the-difficulty-level), `fDifficulty`, which is 0 on easy,
0.5 on medium and 1 on hard.

**Four more the game keeps up to date, and no script reads them**: `dTechnologyFactor` is
1000 for each research centre the clan has, `dBaseFactor` the strength of its buildings, and
`dUnitBattleFactor` and `dArealFactor` are always 0. They look like the remains of a plan that
was dropped. openparkan leaves them at 0.

For anyone editing the file:

- **The order matters.** A script knows a variable by its place in the list, so a
  line added in the middle shifts every one after it.
- **A leading zero changes the number.** After `0x` a whole number is read in base
  16, and after any other leading zero in base 8. So `010` is 8, and `08` is 0.
- **Text that does not begin with a number counts as 0**, and whatever follows the
  number is ignored.

## The kinds of line

There are eight:

| line | what it does |
|---|---|
| a call or an assignment | calls a function, or sets a variable to another variable or to a formula's result |
| `if` | compares two values, and opens a block |
| `end` | closes the block |
| a constant | sets a variable to a plain number |
| `label` | nothing: it is a place to jump to |
| `goto` | jumps to a label in the same handler |
| `switch` | goes over to another handler of the script, at its first line |
| `return` | stops the handler |

An `if` can test for less, equal, greater, less or equal, greater or equal, and not
equal.

**`ERROR` is the largest whole number there is.** Functions answer it when they
find nothing, so a test such as "greater than 5" is true of it. Scripts test for
it by name.

## Blocks and jumps

What stands between an `if` and its `end` is a block, and is carried out only if
the comparison is true. Blocks can stand inside each other. The shipped scripts go
five deep, and the game has room for 32.

A `goto`, a `switch` or a `return` closes every open block. Scripts use them to
leave early, nearly always as the last line of a block.

**One kind of line ignores its block.** A constant is set even where the
comparison was false. This happens on 63 lines of the shipped scripts, and none of
them does harm: every time, the variable is set again before anything reads it, or
is never read at all.

## Formulas

A formula is one line of text in the script's `.fml` file, such as
`20 + 55*fDifficulty`. The game's formula language has thirteen operators. The
shipped missions use only the first three, 1,379 formulas among them.

| written | result |
|---|---|
| `a + b`, `a - b`, `a * b` | as usual |
| `a / b` | as usual, but 0 when `b` is 0 |
| `a ^ b` | `a` to the power of `b` |
| `a & b` | 1 if neither is 0, else 0 |
| `a \| b` | 1 if either is not 0, else 0 |
| `-a` | the sign changed |
| `!a` | 1 if `a` is 0, else 0 |
| `N(a)` | stretches −1…1 over 0…1, and holds anything outside to 0 or 1 |
| `S(a)` | `a` if it is above 0, else 0 |
| `B(a)` | 1 if `a` is above 0, else 0 |
| `A(a)` | `a` without its sign |

Some of it does not work as one would expect:

- **`&`, `|` and `!` drop the fraction first.** To them 0.5 is 0.
- **Equal operators go from left to right**, powers too: `2 ^ 3 ^ 2` is
  `(2 ^ 3) ^ 2`.
- **A minus sign or `!` straight after another operator breaks the formula.** In
  `2 * -3` the `*` is left with one number to work on.
- **`N`, `S`, `B` and `A` must be followed by a bracket**, and no variable can have
  one of those letters as its whole name.
- **A number cannot begin with a point**: `0.5` is read, `.5` is not.
- **`x^2` without spaces is taken for a name.**

## Buildings and dead objects

Two numbers in the scripts have a special meaning.

**Every building's number carries a mark** that no unit's has, so the game can tell
from the number alone that a building is meant. `openparkan behaviour` prints such
a number as `CLASS_BUILDING|3`. Trees and stones that a mission places carry the
mark too.

**The owner of a destroyed object is 65534.** A player's script asks who owns a
building or a unit, and the answer decides the objective:

| answer | meaning |
|---|---|
| 0 | the player's clan: the objective is done |
| 1 | clan 1: the objective is marked in progress |
| 65534 | destroyed, which can fail the objective and the mission |
| `ERROR` | there is no such object |

A destroyed building stays on the map as a shell and answers 65534 for good. A
dead unit answers it only until the game removes the wreck, and from then on it is
`ERROR`. *The Iron Monster* uses this: its third objective, the enemy's heavy
warbot, is ticked off once no such object is left.

**One mission seems to have a slip here.** The player's script of C01 M03 compares
with 4094 instead of 65534. No owner is ever 4094, so its three "building
destroyed" failures can never happen. This follows from the script. It has not
been tried in the game, and that 4094 is a mistake is a guess.

## Reading a script

Here is part of the enemy's script of C01 M02, as
`openparkan behaviour c1m2e PBM_BUILDING_INF_CAPTURE_Start` prints it. It says what
the clan does first about a building it wants to capture. `fn` and a number is a
call to a function.

```
   0  dX = fn29(d0)
   1  dT = fn14(UNIT_ANY_NEAREST_CAPTURER, TARGET_BY_LOGIC_ID, dX)
   2  if dT == ERROR
   3    fTemp = fn12()
   4    fTemp = fTemp + 0.00001
   5    dTemp1 = 25
   6    dTemp2 = 24
   7    fn2(PBM_ROBOT_NEEDED, fTemp, dTemp1, dTemp2, ROBOT_BATTLEUNIT, NONE, SELECT_FASTEST)
   8    return
   9  end
  10  fn15(dT, ORDER_ROBOT_CAPTURE, INSERT_ORDER_REPLACE, NONE, f0, f0, f0, f0, TARGET_BY_LOGIC_ID, dX)
  11  fn6(dT, UNIT_NORMAL)
```

1. **Line 0** asks which building the problem is about.
2. **Line 1** picks the unit that can capture and would get there first.
3. **Lines 2 to 9** are for when there is none. The clan raises a new problem, a
   warbot needed, with a hair more weight than this one. Then it stops.
4. **Line 10** orders the unit to capture the building.
5. **Line 11** attaches the unit to this problem.

The rest of the handler, 23 more lines, sees to an escort. If the problem asks for
one, it gathers units until they are strong enough together, and sends them to
patrol round the capturer. If they come up short, it asks for more warbots. At the
end it notes that the problem is over once the building is destroyed or captured,
and marks it as being worked on.

In this mission the clan [asks for warbots in
vain](planner.md#wants-that-come-to-nothing). Its script has no handlers for a warbot
needed, so that problem cannot be raised.
