# Units — a whole robot on one sheet

Which parts a robot is built of, and what they add up to, on one page: its speed, its
armour and shields, what its guns do in a second, and which orders it takes. The
toolkit prints such a sheet for any unit the game ships:

```bash
uv run openparkan unit battle/w_b_trk1   # one unit, whole
uv run openparkan unit                   # every assembly: role, chassis, turret, firepower
```

A robot is a chassis with a turret on it. The internal parts — engine, battery, shield
generator and so on — go into the chassis, the radar and the deflector into the turret,
and the guns onto the turret. Every figure on the sheet is a part's own; the few totals
are marked *derived*.

## An example

`openparkan unit battle/w_b_trk1`:

```
Large Track Chs (L-42t)  (w_b_trk1.dat)
  role      warrior, Type 0x1008000, profile prof_war.var
  chassis   Large Track Chs L-42t (R_B_04), tracked, size b
            90 km/h, 26 m/s2, payload 80 t, brakes past 34 deg
            body 20,000 kg, 4,500 HP; build 20 E / 120 O
            runs on: battery 31,000 at 34.5/s, engine drive 1 drawing 11.2/s at full speed
            slots engine b, battery b, shield generator b, detection shield b, repair unit b, armour b
  turret    Large Battle Turret 4L1 (e_tur_bt_01), upright
            4 sockets, 4 filled, 3,000 HP; takes i_rdr_b, i_def_b
  armour            ARMOUR LA.Mk3 on the chassis: keeps 39% of a small hit; stops nothing from 2,644
  engine            Large engine on the chassis: drive 1; draw 11.2/s at full speed
  battery           Large Battery on the chassis: holds 31000; gives 34.5/s
  shield generator  Lrg Shld generator on the chassis: per sector 3350 x 6; recharge 50/s; costs 0.06 a point
  detection shield  Large detect.shld on the chassis: hides mass/electronics/drive 0.98/0.982/0.05; camouflage none
  repair unit       Lrg repair unit on the chassis: regenerates 50 HP/s; costs 0.06 a point
  radar             Large sensor module on the turret: range 400 m; sensitivity 0.05/0.7/25
  deflector         Large deflector on the turret: stops 85% of a sector
  weapon    Large Rocket Lr LRL9L at Base_LU_02: Rocket pack II, 18 rounds; 0.67/s, 1900 a round, 4 m blast, 450 m; 1267 dmg/s, 1.33 E/s
  weapon    Large Rocket Lr LRL9L at Base_RU_02: Rocket pack II, 18 rounds; 0.67/s, 1900 a round, 4 m blast, 450 m; 1267 dmg/s, 1.33 E/s
  weapon    Large Cannon L152mmC at Base_RU_01: Lrg Cannon AP clip, 60 rounds; 0.50/s, 900 a round, 500 m; 450 dmg/s, 0.50 E/s
  weapon    Large Cannon L152mmC at Base_LU_01: Lrg Cannon AP clip, 60 rounds; 0.50/s, 900 a round, 500 m; 450 dmg/s, 0.50 E/s
  firepower 3433 a second (derived), weapons ask 3.67 E/s of a battery giving 34.5/s, reach 500 m
  orders    Standby, Route, Seek and destroy, Guard, Refit; too big to capture
  wingman   Standby, Seek and destroy, Attack, Refit, Follow me
```

A large tracked warrior: four guns in four sockets — two nine-tube rocket
launchers and two 152 mm cannons, every one with a clip — the chassis's six
slots filled at size `b`, and a turret that takes a large radar and deflector.
Being size 4, it is offered neither capture package.

## What the sheet shows

| line | what | from |
|---|---|---|
| role | Type, role and behaviour profile | the `.dat` class word; `Behavior.dll:0x10008a80` |
| chassis | name and code, locomotion, size; top speed, acceleration, payload and slope limit; body weight and node-0 hit points; build cost; the battery and engine it runs on; the slots | `objects.dlb`, the chassis profile's `ChassisType`, the controller frame, `.ndp` density × slot volume |
| turret | name and code, mounting, HQ mark; sockets and how many are filled, built-in guns, hit points, the radar and deflector sizes it takes | the turret mesh's `Base_*` nodes, its controller and `.ndp` |
| each part | family, name, where it is fitted, and the numbers that say what it does: an engine's drive and draw, a battery's capacity and output, a shield's sector strength, recharge and price, a detection shield's cuts and camouflage, a repair unit's regeneration, armour's share kept and the hit that goes through whole, a radar's range, a deflector's share | the part's class values |
| each weapon | name, code, socket; energy, unlimited, or the fitted clip and its rounds; shots a second, damage a round, blast, guidance, range; damage and energy a second | `openparkan.weapons` |
| firepower | the damage a second of all its guns, the energy a second they ask, the longest reach — *derived*, before armour, shields and the level ratio | |
| cargo | 2,000 ore, loaded and unloaded at 100 a second, on builders and transports | `profiles.TRANSPORT_*` |
| orders, wingman | the packages each menu offers the unit, and whether it is too big to capture | `openparkan.packages.packages_for` |

**A fitted part replaces its slot**
([28-chassis](28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)), so the
sheet's parts are what the unit runs on: its radar is the fitted radar, its repair
unit the fitted one, a gun's magazine its clip's rounds, and its battery and engine
the fitted ones. The chassis's own figures stand only where no part fills the
slot.

**One figure is left out**: what the whole unit could still carry, its spare payload. The game
shows it for a design, and how it is worked out is in
[38-designs](38-designs/README.md#the-unit-box).

Each part has a page of its own: the chassis in [28-chassis](28-chassis/), the turret in
[30-turrets](30-turrets/), the internal parts in [25-sensors](25-sensors/),
[26-damage](26-damage/) and [23-economy](23-economy/), the weapons and their clips in
[29-weapons](29-weapons/), what moves the unit in [24-motion](24-motion/), its orders in
[31-packages](31-packages/), and what builders and transports carry in
[32-builder](32-builder/).

In the toolkit, `openparkan.units` builds the sheet (`Workshop.describe`) and prints it
(`render`). `openparkan verify` describes all 458 assemblies and checks that the
pieces fit (`check_units`).

## How a unit is put together

Status: *measured*.

A unit is a `.dat` file, and a `.dat` is a tree
([07-objects](07-objects/evidence/files.md#unitsdat--unit-and-building-assemblies)):

- **the chassis** at the root, a `r_<size>_<nn>` record whose controller
  declares six labelled slots — engine, battery, shield generator, detection
  shield, repair unit, armour — each taking one size of part;
- **the internal parts** under it, one per slot, `i_eng`, `i_pws`, `i_fsh`,
  `i_dsh`, `i_rps`, `i_arm`;
- **the turret**, `e_tur_<size><t|b>_<nn>`, the chassis's own size, `t` standing
  and `b` hung under a flyer. Its Type — the `.dat` class word — is the unit's
  role: warrior, transport, builder, HQ or hero;
- under the turret **a radar and a deflector** part, of the sizes its controller
  names, and **the guns** in its `Base_*` sockets, a builder's module on the
  socket labelled `universal_<size>s` — `Base_LU_01` on the small and medium
  builders, `Base_LU_02` on the Large one
  ([30-turrets](30-turrets/evidence.md#gun-sockets-are-the-meshs-base_-nodes-and-their-kind-is-the-label));
- under each gun that takes clips, **one clip** of the family its slot names.

*Measured* over the shipped assemblies: 374 stand on a robot chassis and 372 of
them carry a turret (the two target dummies do not); all 865 fitted guns sit in
one of their turret's sockets and resolve to a round; all 588 clips belong to
their gun's slot; and all 2,956 internal parts read as their class.

A design made in the robot constructor is the same tree, written in slot then
socket order, and the constructor's unit box rates it with the running unit's own
properties ([38-designs](38-designs/)).
