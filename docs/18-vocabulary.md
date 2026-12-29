# Object names: how to read `e_gun_bc_05`

Every part, unit and building in the game's files has a short name of letters and
numbers. The names are systematic. Once you can read them, `e_gun_bc_05` is plainly
a large gun of weapon type 5, and `i_c05_b_*` the ammunition for it.

This page is the key to those names. The names players see, *Large Cannon* and the
rest, are in [the parts database](19-descriptions.md). Two sections near the end say
what a saved game holds beside the names.

**Every claim below is tagged.** *Measured* means `openparkan verify`
re-derives it. *Read* means it comes from the disassembly at the address given.
*Guess* means it fits the data and is not established.

## The naming scheme

A name in `objects.rlb` is `<family>_<size>_<index>`: what kind of thing it is, how
big, and which one of its kind.

| name | family | size | index | the game calls it |
|---|---|---|---|---|
| `R_L_04` | `R`, a chassis | `l`, small | 04 | *Small Track Chs* |
| `R_B_04` | `R`, a chassis | `b`, large | 04 | *Large Track Chs* |
| `e_tur_bt_01` | `e_tur`, a turret | `b`, large; `t`, standing on the ground | 01 | *Large Battle Turret* |

### The size letter

Status: *measured*.

| letter | size |
|---|---|
| `b` | large |
| `m` | medium |
| `l` | small |
| `t` | tiny |
| `f` | huge |

Note that `l` is *small*, not large.

Checked against the display name each assembly gives its parts:
**140 of 142 agree**. The two that do not are `A_L_05`, whose label
`L Large Lobster` is a creature's and does not follow the scheme, and
`R_B_06`, labelled `Small Tower (L-22w)` where the letter says large.

*Guess*: `b`/`m`/`l`/`t` read as big, medium, little, tiny. `f` for huge fits
no such pattern and is unexplained.

### A second letter after the size

Some names have two letters there (`bc`, `bt`, `mt`, `lt`, `fc`). The first is the
size: every `f*` part is huge, every `m*` medium. The second depends on the family:

- **on a turret**, `t` is a ground mounting and `b` the same turret hung under
  a flyer ([30-turrets](30-turrets/));
- **on a gun** it is the kind: `c` a gun, `l` a launcher, `s` a module, the mobile
  builders and the bunker and tower radars ([29-weapons](29-weapons/)).

### The tail

Status: *guess*.

Mostly `01`–`07`, a running index. **59 members end in `df`**, and every one
sits where a unit would carry its cheapest fitting, so `df` is almost
certainly *default*. Some tails are words instead: `brige`, `inst`, `ruin`,
`store`, `plant`, `mine`, `bunker`, `angar`.

## The component families

These are the families a save actually holds. Across the six saves there are **361
distinct members**, 347 from `objects.rlb` and 14 from `effects.rlb`.

| family | meaning | how that is known |
|---|---|---|
| `i_arm` | armour | labels are `ARMOUR SA.Mk4` etc. — **measured** |
| `i_eng` | engine | labels are `Large engine` — **measured** |
| `i_pws` | battery / power store | labels are `Large Battery` — **measured** |
| `i_fsh` | shield generator | labels are `Lrg Shld generator` — **measured** |
| `i_dsh` | detector shield | labels are `Large detect.shld` — **measured** |
| `i_rdr` | radar / sensor | label `sensor module`; matches `CICLS_RADAR` |
| `i_rps` | repair system | matches `CICLS_REPAIRSYS` |
| `i_def` | deflector | labels say `deflector` |
| `i_cNN` | ammunition | **measured**, [below](#i_cnn-is-ammunition-and-nn-names-the-weapon) |
| `e_gun` | gun | drawn externally, class 4 in the assemblies |
| `e_tur` | turret | class 1, and guns bolt onto it |
| `e_tow`, `e_bnt` | a tower's turret, a bunker's turret | parts of buildings, not of robots ([30-turrets](30-turrets/)) |
| `R_*` | chassis | labels are `Large Track Chs (L-42t)` — **measured** |
| `u_*` | what a building is fitted with | `u_*_def_*` a deflector, a bunker's `u_bun_def_l_01` among them, `u_min_upg_*` a mine's upgrade ([19-descriptions](19-descriptions.md#the-a-and-n-size-letters)) |
| `r_shield_b/g/r` | the flash of a shield that is hit, in its generator's colour | *read* and *measured* ([26-damage](26-damage/evidence/shields.md)) |
| `b*` | rounds, one family per second letter | **measured**, [next](#bkind-is-a-round-and-the-second-letter-is-the-weapon-family) |

The first five rows rest on the `.dat` assemblies, which pair each member with the
display name the game's UI shows. [07-objects](07-objects/) uses the same names.

## `b<kind>` is a round, and the second letter is the weapon family

`b` is the letter of `BULL`, the tag every round's record has. **The second letter says what kind of
weapon fires it**:

| | is | fired by | trail | flight |
|---|---|---|---|---|
| `bb` | bullet, shell | `WPN:GUN`, 8 of 9; `bb_h_01` the hero's gun 1 | `b_bull_r/g/b`, `b_howizer_r/y`, `hero_cannon_bullet` | 85–350 m/s |
| `bl` | laser | `WPN:LAS`, 14 of 16; `bl_h_01` hero gun 3; `bl_b_05` unfired | `las_<size>_tail_<colour>`, `hero_laser_bullet` | 10,000 m/s and 1,000 m, all 16 |
| `bm` | missile | `WPN:MIS`, 6 of 8; `bm_h_01` hero gun 4; `bm_b_02` unfired | `engine_mis_*`, `smoke_*_ms_*`, `gunf_missile_*` | **guided, 7 of 7 readable** |
| `br` | rocket | `WPN:ROC`, 3 of 5; `br_b_02/03` the Monstr turrets | `engine_mis_*`, `smoke_rk_01/02/03` | **unguided, 5 of 5** |
| `bf` | flamer | `WPN:FLM`, 4 of 4 | `flamer_l/m/b_01` | the only rounds in controller mode 3 — they fall |
| `bt` | taser | `WPN:TAS`, 4 of 4 | `tas_t/l/m/b_tail` | 10,000 m/s, 90–130 m |
| `bp` | plasma rifle | hero gun 2; `bp_b_01`–`04` the three Monstr turrets; `bp_l_06` the unused flyer `r_l_06` | `hero_prifle_bulletA/B`, `Monster_L07/B07/B08_bullet*` | guided, cone 0.25–1.57 |
| `ba` | animal | the five `a_l_0N` creatures; **no gun in the install fires one** | `bul_anl`, `bul_anl_03`, `bul_anl_05` | 10–110 m/s |

- **A missile is guided and a rocket is not**, and the data keeps the two apart: all
  seven readable `bm` carry a class-17 seeker and all five `br` carry none. So
  `WPN:MIS` is the guided launcher and `WPN:ROC` the unguided one.
- **`bl` and `bt` are both a beam**, exactly 10,000 m/s on every one of the
  twenty. They differ only in reach, 1,000 m against 90–130 m.
- **What is left over in four of the families is the hero's own round**: `bb_h_01`, `bl_h_01`,
  `bm_h_01`, `bp_h_01`, the four guns of `e_tur_ht_02`.
- **Two are fired by nothing at all**: `bl_b_05`, and `bm_b_02`, which has no `.ndp`
  or `.ctl` in `weapon.rlb` to read in the first place.

**How the letters were read** (*measured*), three ways over: by what fires each round
(every firing component of every controller in `objects.rlb`, joined to the sub-kind
`objects.dlb` gives the firing part), by the trail the round's own controller plays
(action 4), and by how it flies. The two families the firing side cannot name are named by
the engine's own effect strings: `bp` by `hero_prifle_bullet`, *p-rifle*, and
[29-weapons](29-weapons/) calls the hero's gun 2 a plasma rifle; and `ba` by `bul_anl`,
bullet-animal.

**They are rounds and not buildings** (*measured*). Sixty-one members take the shape
`b<kind>_<size>_<index>` — `ba` 9, `bb` 9, `bf` 4, `bl` 16, `bm` 8, `bp` 6, `br` 5, `bt`
4 — and **all 61 are `BULL` records**, the projectile tag, none `FORT` and none `BTLU`.
Every one names five slots, a `.msh`, `.wea`, `.cpt`, `.ndp` and `.ctl`, all five in
`weapon.rlb` — only `bm_b_02` names two that are not there — and **not one is placed in
any of the 29 missions**. The control for that absence: `s_tree*` scenery, which *is*
placed by record name, is named by 59 distinct records over the 864 placements, so a
placement does reach `objects.rlb` by name and the rounds simply are not among the
things placed.

## `i_cNN` is ammunition, and `NN` names the weapon

Status: *measured*.

A gun and the clips that feed it share a number:

```
e_gun_<size><kind>_<NN>      the gun
i_c<NN>_<size>_<index>       its ammunition
```

So `NN` is a **weapon-type id**, and it takes the size as well to identify a weapon:
`i_c05_b_*` is 80mm ammunition for `e_gun_bc_05` while `i_c05_l_*` is a missile pack
for `e_gun_ll_05`.

Sixty-four members are named so, `i_c01` … `i_c18`. Every one is an *ammunition
clip*, class 5 in the `.dat` taxonomy, with labels like `Clip 75mm ammo` and `Winged
pack I`. A `.dat` is written depth first, so a clip's parent is the gun it belongs to.
**All 588 clips in the shipped assemblies hang off a gun, and all 588 match that gun
on both the number and the size letter.** No exceptions.

The number is not the engine's `CICLS_` component class id, though the two ranges
overlap: `i_c08` is a howitzer clip, not a `CICLS_RADAR`.

**The gun's second letter is its kind**, and it splits cleanly — **measured**:

| letter | feeds | count |
|---|---|---:|
| `c` | shells and ammunition clips | 299 |
| `l` | rockets, missiles and winged packs | 289 |

*Guess*: `c` for cannon, `l` for launcher. The gun records bear it out and add
two letters: `c` covers every gun, flamer, laser and taser — lasers and
tasers take no clip at all — `l` the rocket and missile launchers, `s` the
mobile builders, and `f` the huge guns ([29-weapons](29-weapons/)).

**Fourteen clips are in `objects.rlb` but in no assembly** — **measured**:

- **Eight are in every research tree's part list**, so they are buildable and simply
  never pre-fitted.
- **Six appear nowhere else in the installation at all**: `i_c06_l_01/02/df` and
  `i_c07_l_01/02/df` are not in a tree, not in a save, not in `objects.dlb`. Every one of
  the 50 clips that *is* fitted is also in the part list, so those six are the only ones
  outside the game's own catalogue. *Guess*: cut content.

## `fr_` and `bu_`: a building and its body

Status: *measured* and *read*.

A building has two records. `fr_` is the fortification, and `bu_` is its body, the same
kind of record a creature or a robot has. Both supply **the same 34 suffixes**: `bunker`,
`brige`, `inst`, `mine`, `plant`, `ruin`, `store`, `towH`, `towL`, `angar` and the rest,
each in its sizes. There is one set of building models, and no faction in the names.

- **Every `fr_` building** is a `FORT` record of two slots. The first names the `bu_` of
  the same suffix in `objects.rlb`; the second is the building's `.bas` ground plan.
- **Every `bu_`** is a `BTLU` record naming five `fr_` resources in `fortif.rlb`: the
  `.msh`, `.wea`, `.cpt`, `.ndp` and `.ctl` of the model the building's `.bas` names.

*Measured*: 34 of 34 `FORT` records point at their own `bu_`, all 34 `bu_`
records are pointed at, and all 34 draw on their building's model — 28 of the
same suffix, and the six towers (`towH`, `towL` in three size letters) sharing
`fr_b_tower` and `fr_m_tower`. There are 34 `bu_` members and 35 `fr_`; the 35th,
`fr_l_01`, is a `BULL` round.

The code does the same (*read*): `LoadBuilding`, the `CID_CLASSIC_FORT` loader
([22-settings.md](22-settings.md)), constructs a `CBuilding` that reads the
`FORT` record's four strings and hands its first slot to `AniMesh.dll`'s
`LoadAgent` (`Terrain.dll:0x10055e95`) — so a building is a fortification
wrapped around an ordinary agent, and the `bu_` record is that agent.

## The component classes the resolver leaves unnamed

Status: *read* and *measured*.

A machine's controller is made of components, each with a class number.
`World3D.dll`'s name resolver knows 13 `CICLS_` classes and leaves 6, 7, 14
and 16–18 without a name ([14-controls](14-controls/)). What the rest of the
install says about the six:

- **17 is the round's seeker.** 20 components carry it, all on rounds in
  `weapon.rlb`, and `Control.dll`'s factory builds it its own 0xa0-byte
  class (`0x10024760`; [29-weapons](29-weapons/)).
- **6, 7, 14, 16 and 18 are in no shipped controller**: 1066 components over
  20 classes, none of these five.
- **The factory gives them nothing of their own.** `Control.dll:0x1002d4b0`
  switches through a 30-byte index table and sends 3, 6, 7, 11–14, 16, 18,
  20, 22–25, 28 and 29 to one default: the generic 0xa4-byte device
  (`0x1002d6ec`, constructor `0x10020800`).
- **No module asks for them by class.** The `IControl` query that walks a
  controller's components of one class (interface 0x202, slot 9) is called
  with a constant class in `Behavior.dll` (1, 10, 15, 25, 26, 29, 30),
  `iron3d.dll` (1–4, 30), `World3D.dll` (2, 24) and `Effect.dll` (2) — the
  building binder's 26, 25, 29, 10 and 15 are the positive control — and never
  with 6, 7, 14, 16 or 18.
- What the engine does hold for them is a power channel each
  (`Control.dll:0x1003ccc8`): 14 on the batteries' channel, 16 on the engines',
  and 6, 7 and 18 on channel 0.

So the five are ids the engine reserves and nothing ships. *Guess*: cut
component kinds, like the six clips outside the catalogue.

## The member record in a save

The engine writes "a thing from an archive" as two 32-byte string fields
followed by three `int32`. **The 1158 narrow records a scan of the six saves finds are
three populations**: 906 entries of a model's part list, 201 records inside the control
system's chunk, and 51 components of saved unit designs in `.dat` layout
([17-saves](17-saves/)). The part list's three numbers are *read*
(`AniMesh.dll:0x10003760`) and *measured*:

| offset | part list, *read* | *measured* |
|---|---|---|
| `+64` | the **id of the part this one hangs off**, 0 for the object itself | 906 of 906 name 0 or another part in the same list; every ammunition part hangs off its gun |
| `+68` | the **node of the parent's mesh** for an `EXTO` part, the **slot of its controller** for an `INTO` one — the `.dat` attachment field, relative to the parent | 0 on all 69 ammunition parts: slot 0 of the gun |
| `+72` | the part's **own id**, the lowest not in use when it was attached | unique within all 94 lists |

- `+64` is no quantity, even on ammunition: it is the gun's id.
- `+72` runs down as often as up, because ids are handed out lowest-free as parts
  come and go.
- A `−1` among the three numbers (91 of them), or a value that looks uninitialised,
  belongs to one of the other two populations. A design component's `+64` is its flags word, 1.

## A negative result worth recording

A save is a raw memory dump, so any vtable pointer in it would name a C++ class and its
method table, and hand us the engine's class layout. **It does not.** Of every word in the
image's address range, only four recur across all six saves, and the two that appear exactly
once per save sit at fixed header offsets — leftovers in a dumped struct, not an object's
vtable. The world header ends in ten words of stack, two of which are `iron3d.dll` addresses
in every save: `0x10106b98`, and `0x100a16fb`, the save writer's own return address after an
`fwrite`. Objects are named by ids, not class pointers, so a save is no route into the
binaries' class layout.

## What isn't known

- What the letter `f` stands for on a huge part.
- Whether `df` stands for *default*.
- Whether the six clips in no catalogue, and the five component classes nothing ships,
  were cut from the game.
- What some of the numbers a save keeps for a device mean
  ([17-saves](17-saves/README.md#what-isnt-known)).
