# The parts database — `objects.dlb`

A list of every part in the game, in plain text: what it is called, how good it is, what
it costs to research and to build, and which figures its stat panel shows. The developers
wrote their own field names into it, which makes it the authority on what a part is. The
game itself hardly uses it: it only asks whether a part is listed.

It is an NRes archive in the installation root, with **395 `DSCR` members**, one per part
id. They are the same 395 ids in the same order as the research tree's
[`TRF6`](16-research/). This is the member for a large cannon:

```
//G3:L14
//B:WPN:GUN:MK2:A3
#1L152mmC
#2Large Cannon
#6UpgradeLevel=2
#7ResearchEnergyCost=18
#8ResearchOreCost=50
#9BuildEnergyCost=18
#ABuildOreCost=50
@G@Weight       @B,weight,G,t,5,1@
@G@Rate of fire @B,Frate,G,1/s,5,@
@G@Damage       @B,damage,G,HP,5,@
```

It is armament of tech level 14; a large gun, mark 2; called *L152mmC* for short and
*Large Cannon* in full; 18 energy and 50 ore to research, and as much again to build; and
its panel shows weight, rate of fire and damage.

## The lines

| line | what it is |
|---|---|
| `//G<n>:L<n>` | the catalogue group, and a tech level ([below](#the-group-and-the-level)) |
| `//<size>:<kind>:<sub>:<mark>:<a>` | the classification ([below](#the-rest-of-the-classification-line)) |
| `#1` | short code — `L152mmC`. On 356 of 395 |
| `#2` | display name — the string the UI shows. On all 395 |
| `#3`, `#4` | free text, and a member may carry several |
| `#5` | for ammunition, the weapon it feeds |
| `#6`…`#A` | five `key=value` numbers, on all 395 |
| `@G@…@B,…@` | one row of the part's stat panel ([below](#the-rows-of-the-stat-panel)) |

**`#5` ties a clip to its gun**, independently of the assembly tree that
[18-vocabulary.md](18-vocabulary.md) uses: **all 58 ammunition members name the weapon they
feed**, 45 of them ending in a short code that is itself a member and the rest naming it in
words (`9-slt Rocket Launcher`).

### The rows of the stat panel

A row is `@G@<label> @B,<field>,G,<unit>,<width>,<decimals>@`: the label
the panel prints, the field behind it, and its unit. Twenty-seven distinct
rows exist across the library — `weight` in `t`, `damage` in `HP`, `range` in
`m`, `maxspeed` in `kmph`, `Frate` in `1/s`. The same templates are copied
into the research tree's `TRFA` stream.

**The values are not in this file.** They are computed at run time from the part's
controller: a weapon's in
[29-weapons](29-weapons/evidence/guns.md#what-the-stat-panel-shows), a chassis's in
[24-motion](24-motion/).

**A quoted field is a literal the row prints instead of reading anything**
(*measured*): 118 of the library's 1,092 rows carry one. Ninety-nine of them
are the hanger rows a turret declares its gun sockets with — `Cannon hanger
"2"`, `Rocket hanger`, `Universal hanger`, `Builder hanger` — and those carry
no unit, so the `G` column is empty too; the other 19 are a laser's printed
damage and a detect shield's suppression, which do. What the hangers say about
a turret's sockets is [30-turrets](30-turrets/evidence.md#gun-sockets-are-the-meshs-base_-nodes-and-their-kind-is-the-label)'s.

## What the game takes from this file

Status: *read*.

**Nothing but its member names.** `objects.dlb` is named once in the whole
installation, in `iron3d.dll`, and the one function that opens it
(`0x10048220`, `0x100487a4`) builds a list of up to 64 parts: for each it asks
the library whether a member of that part id exists, and if so labels the
entry *"name (code)"* from the research tree's `TRF8` and `TRF7`. It never
reads a member's text.

What the game needs of a part's line it has from the research tree instead:
`TRF0`'s bytes `+0x23`..`+0x26` are the kind, the sub-kinds and the size as
numbers, and `TRFA` holds the stat rows ([16-research](16-research/)).
The tree has no field for the group, the level, the mark or the grade, so nothing
in the game turns on any of those four.

## The four costs

Two resources, energy and ore, are each charged once to research a thing and once to
build it. **297 of the 395 parts cost nothing to research** — both research fields zero —
which is the stock you begin with; the other 98 have to be paid for.

**The four float32 in a research-tree record are these four costs.** Joined on
the short code, **304 of 329 items match all four exactly** — the rest are
codes the library reuses, so the join picks the wrong entry rather than the
values disagreeing.

```
values[0]  ResearchEnergyCost
values[1]  ResearchOreCost
values[2]  BuildEnergyCost
values[3]  BuildOreCost
```

None of them is a time. A research's time budget is the research centre's
`FreeResearchTime`, a mission property
([23-economy](23-economy/evidence/ore.md#research)), not anything in this file.

## The group and the level

**The group is the catalogue's top-level tab** — *measured*. Each of the four
holds one kind, or the two kinds that belong together:

| group | | kinds | parts |
|---:|---|---|---:|
| `G1` | buildings | `BLD` | 58 |
| `G2` | chassis | `SHS`, `ANM` | 82 |
| `G3` | armament | `WPN`, `AMM` | 117 |
| `G4` | devices | `DVC` | 134 |

**391 of 395** sit in the group their kind belongs to; the four that do not
are named in the check. Armament being one tab for both the guns and the
clips they take is the same pairing `#5` states line by line.

**The level is a tech level, and it rises with `UpgradeLevel`** — *measured*.
The bands rise and touch only at their edges:

| `UpgradeLevel` | tech levels |
|---:|---|
| 0 | 0–1 |
| 1 | 2–8 |
| 2 | 9–16 |
| 3 | 14–21 |

**393 of 395** sit in their band, counting level 0 as the free stock; the two
that do not are `e_gun_fc_07` and `i_pws_b_02`. The level also tracks depth in
the [research tree](16-research/) — a part with no prerequisites is level 0,
and the deepest reach 16–21 — but loosely enough that it is a designer's
grading rather than a computed depth.

**The game does not read it** ([above](#what-the-game-takes-from-this-file)): nothing at
run time gates a part on its level.

## The rest of the classification line

The line is **variable length**: `//B:BLD:BUN:TUR:MK1:A3` has six slots where
`//B:WPN:GUN:MK2:A3` has five, because a sub-kind can be a chain. The mark is
whichever token matches `MK<n>`; everything between the kind and it is the
chain, and one `A<n>` token follows.

- **The first slot is the size**, the **same letter as in a part id**
  ([18-vocabulary.md](18-vocabulary.md)): `B` large (144), `M` medium (96),
  `L` small (92), `T` tiny (26), `H` huge (2), plus three no part id uses — `A`
  (27), `N` (5) and `E` (the three enhanced buildings, `fr_e_*`). The research
  tree files `H`, `A` and `N` as size 4 and `E` as 5
  ([16-research](16-research/)). `E` for *enhanced* fits the display names; `A` and `N`
  have [a section of their own](#the-a-and-n-size-letters).
- **The kind** is one of six values: `DVC` device (134), `SHS` chassis (78),
  `WPN` weapon (62), `BLD` building (58), `AMM` ammunition (58), `ANM`
  creature (5).
- **The sub-kind** is a three-letter mnemonic — `TUR`, `GUN`, `ARM`,
  `LAS`, `ROC`, `MIS`, `FSH`, `DSH`, `BAT`, `REP`, `DEF`, `FLM`, `BUN`.
- **The mark** runs `MK1` to `MK20`.
- **The `A<n>`** is a size grade, [below](#the-closing-an-is-a-size-grade-and-on-a-weapon-it-is-the-rounds).

### The `A` and `N` size letters

`N` marks an animal and `A` the fittings of a fortification. What words the letters stand
for cannot be recovered.

**`N` is an animal** — *measured*. Exactly five parts carry it, `A_L_01`
through `A_L_05`, and they are also the only five of kind `ANM`. The research
tree says the same thing independently of this file: **the same five and no
others** carry role byte `+0x22` = 7, the byte
[30-turrets](30-turrets/) reads as *an animal*, and the agreement
holds both ways round on all 29 trees. Their line is `//N:ANM:SHS:MK<n>:A1` —
grade `A1`, the small grade, which is what their models are — while the tree
files them as size 4 beside `H` and `A`.

**`A` is a fortification's fittings** — *measured*. Twenty-seven parts carry
it, all at tech level 0, all `UpgradeLevel=0`, all graded `A5`:

- six brain modules, `i_brn_a_01`…`06`;
- four fortification shields, `i_fsh_f_01/02/03/df`;
- four fortification batteries, `i_pws_f_*`;
- four fortification repairs, `i_rps_f_*`;
- six building deflectors, `u_{ang,ins,min,mtp,pln,str}_def_a_01`;
- three mine upgrades, `u_min_upg_a_01/02/03`.

Over all 458 `UNITS/**/*.dat`, **21 of the 27 appear in an assembly, and all 31 of the
distinct assembly roots that take one are an `fr_*` building** — a bunker, a
mine, a plant, a store, a tower, a bridge; never a robot.

The file names the referent itself for twelve of them. **Every line in
`objects.dlb` that mentions a fortification belongs to an `A` part**, 12 of
12: `#4Fortification shield` on the four `i_fsh_f`, `#4Fortifications PS` on
the four `i_pws_f`, `#4Fortifications unit M1`–`M4` on the four `i_rps_f`.
Nothing else in the file uses the word. That same free-text slot is what names
`H` too — `e_tur_ht_02` carries `#4HERO`.

The six brain modules are the stranger part of the `A` set: they have **no
`objects.rlb` record at all** (26 of the 32 `A` and `N` parts do), sit in no
assembly and no save, and yet **all 29 research trees list them**, kind 11
`DVC`, sub-kind 69 `BRN`, size 4.

**The words themselves are not recoverable, and there is a control for
that** — *measured*. The token `objects.dlb` is present in `iron3d.dll`, so a
byte search over every shipped `.dll` and the executable does find a string
that is there; the tokens `DSCR`, `ANM`, `DVC` and `ResearchEnergyCost` are in
**no** shipped binary. The classification line's vocabulary never reaches the code, so
there is no resolver chain to pull the spelling out of, and no shipped text writes `A` or
`N` out in words.

### The closing `A<n>` is a size grade, and on a weapon it is the round's

**The `A<n>` token is a size grade** — *measured*. It follows the part's own
size letter on **358 of 395**:

| size letter | `T` | `L`, `N` | `M` | `B` | `E` | `A`, `H` |
|---|---|---|---|---|---|---|
| grade | `A0` | `A1` | `A2` | `A3` | `A4` | `A5` |

All **275** parts that are neither `WPN` nor `AMM` carry the grade their letter implies, 275
of 275. The 37 that differ are all armament, and a second rule accounts for 25 of them:

> **The `A<n>` on a weapon is the size of the round it fires, not the size of
> the weapon.**

All 120 `WPN` and `AMM` parts name a round through their controller's firing
component ([29-weapons](29-weapons/)). **100 of the 120 carry the grade
of that round's size letter**, and 83 the grade of their own:

| the grade fits | parts |
|---|---:|
| both the round's letter and the part's own | 75 |
| the round's only | 25 |
| the part's own only | 8 |
| neither | 12 |
| in all | 120 |

- **The 25 that carry the round's grade** are all 17 ammunition packs, and eight
  weapons — `e_gun_bl_12`, `bl_13`, `bl_14`, `bl_15`, `bl_18`, `e_gun_fl_03`,
  `e_gun_ml_10` and `e_gun_ml_11`. These are large or medium launchers loaded
  with medium or small missiles. `e_gun_bl_14` is a large launcher firing
  `bm_l_01`, a small missile, and is graded `A1`; `i_c14_b_df`, the large pack
  that feeds it, is graded `A1` too.
- **The 8 are exceptions to nothing**, and all eight keep their own `A3`. Seven of
  them, `e_gun_fc_01/02/04/05/06/07/08`, fire a round whose size letter is
  `f` — `bb_f_01`, `bl_f_01/02/03/04`, `bb_f_02`, `bf_f_01`; `f` is not one of
  `t/l/m/b`, so a round of that size grades nothing. The eighth is
  `e_gun_bs_01`, a mobile builder, whose beam `bld_l_01` would say `A1` and
  does not get a hearing.
- **The 12 that fit neither** are the built-in, ammunition-free versions of guns that
  already exist, and nothing the install holds grades them. They are the next section.

### The twelve guns that nothing grades

They are `e_gun_bc_25`–`29`, `e_gun_bl_30`–`35` and `e_gun_fl_09`. All twelve are
**clip-less** — the magazine reads `UNLIMITED` and the class-2 slot is unlabelled (only 1 of
the 25 round-graded ones is). They carry `A4` or `A5` (`bl_35` `A2`, `fl_09` `A1`) where both
readings say `A1`–`A3`.

Ten of the eleven at tech level 0 fire **exactly the round the clip-fed twin twenty marks
earlier fires** — `bc_25`↔`bc_05`, `bc_26`↔`bc_06`, `bc_27`↔`bc_07`, `bc_28`↔`bc_08`,
`bl_30`↔`bl_10`, `bl_31`↔`bl_11`, `bl_32`↔`bl_12`, `bl_33`↔`bl_13`, `bl_34`↔`bl_14`,
`bl_35`↔`bl_15` — and only `bc_29` differs.

**The twelve are graded by nothing in the data** — *measured*, a negative with
its control:

- **Each of the eleven twins is its clip-less gun in every file but one**: the same
  `guns.rlb` mesh, textures and control points (`o_gun_ba_05` for `bc_25` and `bc_05`, and
  so on), every firing value of the controller but the magazine, which is −1 on all twelve,
  the same round on 10 of 11, and the same kind, sub-kind and size in all 29 research trees.
  And **all 11 carry another grade**, by +1 on seven, +2, +3 and +4 on `bl_33`, `bl_32` and
  `bl_34`.
- **The six launchers `bl_30`–`35` have one damage table between them**, 2000 on each of two
  nodes, under three grades, `A4`, `A5` and `A2`.
- **No field grades the set.** Put as a test, a field grades a set when no two parts that
  agree on it differ in grade; over the twelve, **none of the size letter, the round's
  letter, the sub-kind, the mark, the barrel count or the tech level does** — the round's
  `m` takes both `A4` and `A5`, `MIS` three grades, nine barrels three.
- **No firing value rises or falls with the grade**, nor the interval, the capacitor, the
  shot's energy, or the round's damage, speed or range.

The control is the same test on the rules already found: the round's letter grades the
**40** other guns that fire a `t`, `l`, `m` or `b` round (the builders' beams aside), and the
own letter the **275** parts that are not armament, with no pair against either. `openparkan
verify` re-derives the six fields' side and the control.

### The controls on the size letters and the rounds

- **That the letters mean a size in this data at all** is `verify.py`'s *a name's size letter
  is the model's size*, which re-derives chassis `R_T_/R_L_/R_M_/R_B_` → `T-/S-/M-/L-` and
  buildings `fr_l/m/b/e_` → `-17/-30/-47/-67`.
- **That the join of weapon to round is right**: run over all 67 `BULL` records rather than
  the 61 in question, it reproduces three families the docs name elsewhere — `rg_b_01` under
  `e_gun_bc_05`, the Large Rail Gun; the `bld_*` beams under the mobile builders; and
  `e_tur_ht_02`'s four guns as `bb_h_01`, `bp_h_01`, `bl_h_01` and `bm_h_01`, in the gun
  order [29-weapons](29-weapons/) gives.

## What isn't known

- What the tech level graded for the designers. The game never reads it.
- What words the size letters `A` and `N` stand for. Nothing shipped spells them out.
- Why the twelve built-in guns carry the grades they do. Nothing in the files explains them.
