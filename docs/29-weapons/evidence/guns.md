# Evidence: guns

What [guns.md](../guns.md) rests on, under the same headings. Addresses
with no module are `Control.dll`'s.

## Three records make a weapon

Status: *measured*.

| record | `objects.rlb` | its controller | what the controller holds |
|---|---|---|---|
| the gun, `e_gun_<size><letter>_<NN>` (`EXTO`) | → `guns.rlb/o_gun_<size>a_<NN>` | one class-2 component: the gun | energy, rate, barrels, the round it fires, and a **slot** label `i_cNN_<size>` when it takes clips |
| the clip, `i_c<NN>_<size>_<mark>` (`INTO`) | → `guns.rlb/o_c<NN>_<size>_<mark>` | one class-2 component with a mass | the same energy, rate and round as its gun, and its own round count |
| the round, e.g. `bb_l_01` (`BULL`) | → `weapon.rlb` `.ctl`, `.ndp`, `.exp` | a projectile controller | speed, range, hit points, and the explosion that is its damage ([26-damage](../../26-damage/)) |

So the `o_cNN` controllers are **ammunition clips**, not guns: the guns are the
`o_gun_*` controllers. The gun's letter splits by what it fires — `c` guns,
flamers, lasers and tasers; `l` rocket and missile launchers; `s` the mobile
builders (type 30, [32-builder](../../32-builder/)); `f` the huge guns.

`openparkan.weapons.Armoury` reads all three: `gun(part)`, `clip(part)` and
`round(member)`.

## A gun is a capacitor, a magazine and a clock

Status: *read*.

The gun class (`Control.dll:0x100294c0`, 0x184 bytes, vtable `0x1003cbd8`)
reads four of its sixteen values; values 4–15 are zero on every shipped gun
and clip (*measured*).

| value | what it is | read at |
|---|---|---|
| 0 | the **magazine**: rounds the gun holds, an int; **−1 is unlimited** | parse `0x10029650` → `+0x124`; property 0x800 `0x1002bd14` |
| 1 | the **capacitor**: the charge the gun keeps ready; its draw tops it up ([23-economy](../../23-economy/)) | parse → `+0x120` full; draw `0x10029a40` |
| 2 | the **energy a shot**, taken out of the capacitor | `0x1002a05e`; the stat panel's "wattage", MWt (property 0x1300) |
| 3 | the **interval**, ms between shots | `0x1002a085`; the panel's rate of fire is `1000 ÷ value 3` a second (`0x1002be7c`) |

**A shot** (`0x10029ca0`): no rounds left → no shot; the capacitor holding
less than value 2 → no shot, unless value 1 is 0 (the animals' guns fire
free); otherwise the gun fires, takes value 2 from the capacitor, sets its
level to `capacitor ÷ value 1`, and waits value 3 ms. Each round fired takes
one from the magazine unless the magazine is −1 (`0x1002a5e3`). The wait
starts only once the barrel has finished its stroke, so **value 3 is not the
whole time between shots**
([The gun's takt](firing.md#the-guns-takt-a-stroke-then-the-interval)).

**Barrels.** A component's entries name the section-2 channels its barrels
are. One shot fires the next barrel in turn (`0x1002a0d2`) — so a 9-tube
launcher looses one rocket every stroke and interval — **or every barrel at
once when record +8 carries bit `0x2000000`** (`0x10029fcc`). Seven
multi-beam lasers and the three builders set it (*measured*). Either way a
barrel whose channel takes the previous channel's value (flag `0x40`,
[30-turrets](../../30-turrets/evidence.md#the-channel-record)) is
passed over (`0x10029ff5`).

**Firing** (*read*). The input tables send `MCMD_STATE` with
`CIS_CONTINUEFIGHT` (0x100) to `CICLS_MULTIGUN` while the fire button is held
and `CIS_SWITCHOFF` when it is released, after `MCMD_SELECT` picked a weapon
([14-controls](../../14-controls/)). The gun keeps the state word
(`0x1002a100`); `CIS_SINGLEFIGHT` (0x200) fires once and clears itself
(`0x1002a09f`). [Firing](firing.md) follows a shot from the button to the round.
The AI does not choose among its weapons: it scores each one
([How the AI fires](ai-fire.md#how-the-ai-fires)).

## What refills the capacitor

Status: *read*, and *measured*.

**Nothing but the power tick.** The gun is priced like every other part: its
class slot 5 (`0x10029a40`) answers what it wants of its channel over `dt`
seconds — **its `power` figure times `dt`, plus whatever its capacitor lacks of
value 1** — and its slot 6 (`0x10029a90`) takes the tick's level `r` and puts
`r × want − power × dt` into `+0x120`, then sets the component's level `+0x4c`
to `charge ÷ value 1`. There is no other writer of `+0x120` than the parse
(full, `0x1002967f`), a shot (`0x1002a06a`) and a dock's rearm.

- **Whose batteries.** Its carrier's, through the control system every agent
  but a projectile shares — a bot's own fitted battery, a building's own
  batteries, which its clan's generators refill, or a bunker's −1, which needs
  none ([23-economy](../../23-economy/evidence/power.md#a-battery-no-capacity-holds)).
  Weapons are served on the last channel, after the engines, the repair, the
  devices and the shield, so they get what is left.
- **Against which clock.** The power tick, **250 ± 31 ms**
  (`Control.dll:0x1000c756`), about four times a second, not the gun's own
  takt and nothing in a data file.
- **At what rate.** **Every one of the 158 shipped gun and builder components
  has a `power` of 0** (*measured*), so the ask is exactly the lack and the
  grant exactly `r ×` it: at full power a capacitor is **whole again on the
  next tick**, and short of power it closes the fraction `r` of its gap each
  tick. The game adds the difference unguarded and clamps nothing, which with
  a power of 0 and `r ≤ 1` can neither overshoot value 1 nor go backwards.
- **The numbers** (*measured*, 158 components on 133 records — 93 `EXTO` guns,
  58 `INTO` clips and 7 on `BTLU` units): capacitors run **0.1 to 6400**, and
  **every gun's capacitor holds at least two shots** — the tightest is 2.00
  (`e_gun_bl_17`, `e_gun_ml_18` and their clips) and the loosest 6666.67, 1000 at 0.15 a shot
  (the two `bp_b_02` guns of the C04 M02 monster's turret, alike in its two mountings, `e_tur_bb_11`
  and `e_tur_bt_11`). So no gun is ever stopped by charge on a single shot; what
  costs is sustained fire, 0.04 to 31.22 units a second at full rate against a
  bot battery's 5 to 34.5.
- **A gun with no capacity keeps the level it is made with, 1.** All three writers of `+0x4c`
  stand behind a `value 1 > 0` gate — the tick (`0x10029ae2`), the load setter
  (`0x10029b25`) and **the shot** (`0x1002a03d`) — so on the five animals'
  guns, the only ones with value 1 at 0 (`a_l_01`…`a_l_05`, *measured*), the
  level stays the 1 the base component's constructor leaves (`0x100218ee`,
  called first by the gun's own, `0x100294c3`), and the bar of a boarded
  animal's gun is full. A shot does not set it: it skips the whole capacitor
  block.

## Energy or clips

Status: *measured*.

- **Lasers and tasers need no ammunition.** All eight laser and four taser
  guns in the catalogue (the `_`-coded and huge ones aside) have magazine −1, no slot label, and no clip in any
  assembly. **The pumping laser is the exception**: it takes "Pumping shell"
  clips of 30–50.
- **Cannons, howitzers, the rail gun, flamers, rockets and missiles take
  clips**: 27 guns label their slot, and in the shipped assemblies 588 fitted
  guns hang exactly one clip while 318 hang none — each on the side its label
  says.
- **Every gun still pays energy a shot.** A cannon's is small (0.1–1), a
  laser's large (3.2–35), the rail gun's 12.5 — so at full rate lasers ask
  4.6–11.2 a second of their machine's power, cannons under 1 (*derived*).
- **The enemy variants have no magazine.** The eleven `_`-coded guns, `e_gun_b?_25` to `_35`, are the
  player's guns twenty numbers lower with magazine −1 and no slot label. Capacitor, energy, interval, stroke and barrels
  are the same on all eleven, and so is the round on ten. **The pumping laser's is another**: `_PumL` (`e_gun_bc_29`)
  fires `bl_b_06`, 200, and `LPumL` (`e_gun_bc_09`) `bl_b_04`, 1,300. And the nine huge `fc`/`fl` guns fire
  every 2 s for 0.01 a shot (the huge missile launcher every 250 ms).
- **A launcher's magazine is its tubes**: 4, 9, 16 or 36, on 13 of 16. The
  winged SSMs hold 1 or 2 in three tubes.

### Clips

Status: *measured*, and *read*.

A clip carries its gun's values 1–3 and its gun's round — on all 58 clips in
`objects.dlb`, against 2 paired at random — and its own round count and mass,
both rising with the mark: 75 mm 300/400/500, 37 mm 300/600, medium cannon
60/100, rocket packs 9/18 or 16/32, winged packs 1/2 or 2/4.

**A fitted clip becomes the gun's magazine** — *read*, and *measured*. A clip is an
internal part: the loader re-parses the gun's class-2 component from the clip's record
([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
The gun class's parser (`Control.dll:0x10029650`) sets the capacitor full from value 1
and the **rounds left** (`+0x124`) from value 0 — the clip's round count. The base
parser appends barrels only from a record's entries (`0x10021dc4`), and all 58 clips
declare none, so the gun keeps its own barrels (*measured*).

*Seen* in "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw) at
4:17.8: C04 M01's *LWW-1 Warrior* shows 18 rockets a launcher and 60 shells a cannon, its
clips' counts, where the guns' own records say 9 and 200. On 221 of the 238 assemblies with a
clip its count is not the gun's own; and as an AI gun waits 30 ÷ the magazine s and up to as much
again before a shot (`Behavior.dll:0x1001b5ec`), the clip sets how fast it fires too.

**The clip takes the shot group as well** (*read*, and *measured*). The base parser puts the
clip's record in the device's record pointer (`+0x48`, `0x10021d61`), and a shot runs the group
that record names at `+0xc` (`0x1002a23c`–`0x1002a245`), where −1 runs none (`0x100221e5`). All
58 clips name −1. So a gun fed by a clip never runs the shot group its own controller holds:
122 of the 379 fitted guns whose record names one, 113 of them cannons and howitzers whose group
makes `smoke_gunf_b_gun` or `smoke_gunf_m_gun`. *Seen*, in the same recording: as the flash of
the *LWW-1*'s cannons is cut its barrels stand clear (4:54.5), and through the zoom the view is
clean from one frame to the next (11:44.2). The 32 fitted guns of four kinds that name such a
group and take no clip, the *LSW-1 Warrior*'s among them, should smoke at each shot; that is not
seen, for its fight at 7:10 is all explosions.

**There is no reload.** Every write of the rounds left was searched: the constructor
(`0x100295c4`), the parser (`0x100296d5`), a restore from a stream (`0x10029ba6`), each
shot taking one unless the magazine is −1 (`0x1002a5e3`), and `IControl`'s set
(`0x1002c374`), which is what the dock uses, and [a building on itself](#a-building-fills-its-own-guns).
A gun fires its clip round by round, every interval, until it is empty, and then only a dock refills it.

A docked unit's guns gain 10% of the magazine a second, at least one round,
reading property 0x800 (magazine) and writing 0x700 (rounds left)
(`Behavior.dll:0x100181e0`, [27-ownership](../../27-ownership/)).

### A building fills its own guns

Status: *read*, and *measured*. Here and in the next section an address with no module is `Behavior.dll`'s.

**Every takt of a building asks one question first**: whether more than 80% of its guns are under 20% of
their magazine (`Behavior.dll:0x100054b5` → `0x1001ca40`, the same test that
[sends a bot to a dock](../../27-ownership/evidence.md#what-sends-a-bot-to-a-dock)). When they are, every gun gets a
full magazine at once (`0x100054c4` → `0x1001c3e0`). The question stands before the takt's timer
(`0x100054d4`), so it is asked at every pass and not every 64 to 127 ms. A neutral clan's building has no takt
(`0x10005070`).

**What the filling does** (`0x1001c3e0`). It goes over the guns that stand on no turret and then over each turret's.
Of each it sets the rounds left, query `0x700`, to the magazine the gun's record was made with (`+0x28`), and
reads back the rounds, the round's damage and whether the gun's node is dead (`0x1001b6d0`). The setter passes over a
gun whose magazine is not above 0 (`Control.dll:0x1002c353`–`0x1002c363`), so an unlimited gun keeps its −1.

**It never has a gun to fill** (*measured*): 27 of the 76 building files carry guns, 57 in all, and the magazine
of every one is −1. *The control* is the same count over the units: 257 of 382 carry a gun that can run out.
So openparkan leaves it out.

**Who else is filled so.**
- **Every object with a behaviour, at each takt**, while `Behavior.ini`'s `DeterminMode` is set, or while a demo is
  recorded or played (`0x10004df7`–`0x10004e35`). Its life and its battery are made full beside it. As shipped the
  setting is 0.
- **An object whose behaviour is handed property `0x8000002`**, which nothing does
  ([below](#four-properties-of-a-behaviour)).

### Four properties of a behaviour

Status: *read*, and *measured*.

A behaviour's properties are what it holds of a resource: its ore is `0x2000100`. Four ids are not kept in the table
with the others. The get (slot 19, `Behavior.dll:0x100093e0`) works the three of them it knows out as it is asked, and
the set (slot 18, `0x100092c0`) fills what the id names, whatever value it is given:

| id | what a get answers | out of | what a set does |
|---|---|---|---|
| `0x2000001` | the charge in the batteries: their fill × their capacity | the capacity | the batteries full (`0x1001c6b0`) |
| `0x2000002` | *(the table)* | | the same |
| `0x8000001` | the hit points and the shield it has, `ILifeSystem` property `0x26` | the same at full, `0x36` | its life full (`0x1001c660`) |
| `0x8000002` | the damage a second of its guns whose node lives, device figure 5 | that of all of them, figure 6 | the guns full (`0x1001c3e0`) |

The figures come from two routines, what the machine has at full (`0x1001bc70`) and what it has now (`0x1001bd30`),
which write them into the fight module's `+0x30` to `+0x4c`. `varset.var` names the first two ids for the
scripts, `RESOURCE_ENERGY` and `RESOURCE_FUEL`.

**No shipped mission asks for any of the four, and nothing sets them.**
- In the 16 modules the four ids are written nowhere but in these two switches. *The control* is ore's
  `0x2000100`, pushed at 68 places in `Behavior.dll` alone.
- Three calls hand on an id they were given (`0x10015574`, `0x100155dd`, `0x10015681`), and each is given ore's
  (`0x1002a5e9`, `0x1001959b`, `0x10019759`).
- A script names a resource only in functions 16 and 17, and of the shipped ones `scream.scr` alone calls them, once
  each, with ore.

**The figures decide nothing.** The self-order to a dock works both sets out before it asks
(`0x10017d70`, `0x10017d8f`) and reads none of them: its tests each ask the machine afresh. Nothing but the get
reads them.

## What the stat panel shows

Status: *read*.

`iron3d.dll:0x1006f300` fills a weapon's panel from its first device:

| row | source |
|---|---|
| Wattage, MWt | value 2, the energy a shot |
| Rate of fire, 1/s | `1000 ÷ max(1, value 3)` |
| Damage, HP | the round: the sum over its nodes of hit points plus level ratio × `.exp` damage (`Control.dll:0x10013620`) |
| Blast, m | the round's blast reach (`0x100136c0`): node 0's explosion radius, raised to each other node's distance from node 0 plus its radius, whatever the explosion's kind — a direct hit's 1 m shows as 1.0 ([38-designs](../../38-designs/evidence.md#a-parts-box)) |
| Range, m | the round controller's **+108** (`iron3d.dll:0x1006f4a0`), which is also the path a round may fly: `Control.dll:0x1000cfd0` cuts its last move to what is left of it ([How a round ends](rounds.md#how-a-round-ends)) |

The gun computes damage and blast from a sample round it spawns in its
slot-1 method (`0x100296f0`).

Seven lasers print a number instead of `damage` in `objects.dlb`. Each is
exactly **the beams it fires at once × one round** — 1350 = 3 × 450 on the
Large Red Laser, 840 = 2 × 420 on the Medium Dbl R.Las — counting the barrels
whose section-2 record names a control point (*measured*).

## The weapons, one by one

### The weapons the player builds

Status: *measured*, with *derived* rates.

Damage a round is the panel's; damage a second is `damage × shots a second`,
× the beams on a salvo gun. It ignores armour, shields and the level ratio
([26-damage](../../26-damage/)). *Shots a second* is the stat panel's `1000 ÷ max(1,
value 3)`; a gun also waits out its barrel's stroke first, so it fires more slowly than
this ([The gun's takt](firing.md#the-guns-takt-a-stroke-then-the-interval)).

| weapon | code | kind | ammunition | energy a shot | ms between shots | shots a second | barrels | damage a round | blast m | round m/s | range m | damage a second | energy a second |
|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|
| Tiny 37mm Cannon | `T37Can` | GUN | clip 300/600 | 0.1 | 200 | 5.00 | 1 | 100 | — | 350 | 300 | 500 | 0.5 |
| Tiny Laser | `LTR` | LAS | energy | 3.2 | 700 | 1.43 | 1 | 150 | — | 10000 | 1000 | 214 | 4.6 |
| Tiny Missile Lr | `TML2T` | MIS | clip 2/4 | 0.2 | 1250 | 0.80 | 2 | 280 | 4 | 70 | 300 | 224 | 0.2 |
| Tiny Taser | `TTas` | TAS | energy | 1.8 | 800 | 1.25 | 2 | 160 | — | 10000 | 90 | 200 | 2.2 |
| Small Flame Thrower | `SFT` | FLM | clip 60/80/100 | 0.1 | 500 | 2.00 | 1 | 105 | 2 | 50 | 140 | 210 | 0.2 |
| Small Autocannon | `S75Can` | GUN | clip 300/400/500 | 0.15 | 250 | 4.00 | 1 | 150 | — | 350 | 350 | 600 | 0.6 |
| Small Red Laser | `SRLs` | LAS | energy | 5 | 700 | 1.43 | 1 | 235 | — | 10000 | 1000 | 336 | 7.1 |
| Small Missile Lr | `SML4S` | MIS | clip 4/8 | 0.25 | 1250 | 0.80 | 4 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Small Rocket Lr | `SRL9S` | ROC | clip 9/18 | 0.24 | 750 | 1.33 | 9 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Small Taser | `STasMK1` | TAS | energy | 2.5 | 1000 | 1.00 | 2 | 290 | — | 10000 | 110 | 290 | 2.5 |
| Medium Flame Thrower | `MFT` | FLM | clip 25/35/45 | 0.45 | 750 | 1.33 | 1 | 420 | 2.5 | 50 | 170 | 560 | 0.6 |
| Medium Cannon | `M125Can` | GUN | clip 60/100 | 0.55 | 900 | 1.11 | 1 | 500 | — | 300 | 400 | 556 | 0.6 |
| Medium Howitzer | `M125How` | GUN | clip 60/100 | 0.4 | 1200 | 0.83 | 1 | 400 | 2.5 | 100 | 350 | 333 | 0.3 |
| Medium Red Laser | `MRLas` | LAS | energy | 16 | 2250 | 0.44 | 1 | 750 | — | 10000 | 1000 | 333 | 7.1 |
| Medium Dbl R.Las | `MDRLas` | LAS | energy | 18 | 1600 | 0.62 | 3 (salvo 2) | 420 | — | 10000 | 1000 | 525 | 11.2 |
| Medium Dbl G.Las | `MDGLas` | LAS | energy | 20 | 1850 | 0.54 | 3 (salvo 2) | 500 | — | 10000 | 1000 | 541 | 10.8 |
| Medium Missile Lr | `MML4M` | MIS | clip 4/8 | 0.75 | 2000 | 0.50 | 4 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Medium winged SSM | `MWML1M` | MIS | clip 1/2 | 0.5 | 13000 | 0.08 | 3 | 60000 | 45 | 45 | 700 | 4615 | 0.0 |
| Medium Missile Lr | `MML9S` | MIS | clip 9/18 | 0.25 | 1250 | 0.80 | 9 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Medium Rocket Lr | `MRL9M` | ROC | clip 9/18 | 0.7 | 1500 | 0.67 | 9 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Medium Rocket Lr | `MRL16S` | ROC | clip 16/32 | 0.24 | 750 | 1.33 | 16 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Medium Taser | `MTas` | TAS | energy | 8 | 1750 | 0.57 | 2 | 900 | — | 10000 | 130 | 514 | 4.6 |
| Large Flame Thrower | `LFT` | FLM | clip 30/40/50 | 0.85 | 1500 | 0.67 | 1 | 790 | 3.5 | 40 | 200 | 527 | 0.6 |
| Large Rail Gun | `L80mmRG` | GUN | clip 75/100 | 12.5 | 1200 | 0.83 | 1 | 1200 | — | 500 | 600 | 1000 | 10.4 |
| Large Cannon | `L152mmC` | GUN | clip 40/60 | 1 | 2000 | 0.50 | 1 | 900 | — | 250 | 500 | 450 | 0.5 |
| Large Howitzer | `L152mmH` | GUN | clip 60/80 | 0.75 | 3000 | 0.33 | 1 | 700 | 4 | 85 | 400 | 233 | 0.2 |
| Lrg Pumping Laser | `LPumL` | LAS | clip 30/40/50 | 1.4 | 2500 | 0.40 | 1 | 1300 | — | 10000 | 1000 | 520 | 0.6 |
| Large Red Laser | `LTRedL` | LAS | energy | 28 | 3100 | 0.32 | 4 (salvo 3) | 450 | — | 10000 | 1000 | 435 | 9.0 |
| Large Green Laser | `LTGrnL` | LAS | energy | 32 | 3350 | 0.30 | 4 (salvo 3) | 500 | — | 10000 | 1000 | 448 | 9.6 |
| Large Blue Laser | `BTBluL` | LAS | energy | 35 | 3600 | 0.28 | 4 (salvo 3) | 550 | — | 10000 | 1000 | 458 | 9.7 |
| Large Missile Lr | `LML4L` | MIS | clip 4/8 | 2.2 | 4000 | 0.25 | 4 | 2100 | 12 | 55 | 450 | 525 | 0.6 |
| Large Missile Lr | `LML9M` | MIS | clip 9/18 | 0.75 | 2000 | 0.50 | 9 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Large Winged SSM | `LWML1L` | MIS | clip 1/2 | 0.7 | 16000 | 0.06 | 3 | 100000 | 60 | 35 | 700 | 6250 | 0.0 |
| Large Missile Lr | `LML16S` | MIS | clip 16/32 | 0.25 | 1250 | 0.80 | 16 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Large Winged SSM | `LWML2M` | MIS | clip 2/4 | 0.5 | 13000 | 0.08 | 3 | 60000 | 45 | 45 | 700 | 4615 | 0.0 |
| Large Rocket Lr | `LRL9L` | ROC | clip 9/18 | 2 | 1500 | 0.67 | 9 | 1900 | 4 | 80 | 450 | 1267 | 1.3 |
| Large Rocket Lr | `LRL16M` | ROC | clip 16/32 | 0.7 | 1500 | 0.67 | 16 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Large Rocket Lr | `LRL36S` | ROC | clip 36 | 0.24 | 750 | 1.33 | 36 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Large Taser | `LTas` | TAS | energy | 14 | 2750 | 0.36 | 2 | 850 | — | 10000 | 90 | 309 | 5.1 |

### The enemy variants and the huge guns

Status: *measured*, with *derived* rates, in the same columns.

| weapon | code | kind | ammunition | energy a shot | ms between shots | shots a second | barrels | damage a round | blast m | round m/s | range m | damage a second | energy a second |
|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|
| Large Rail Gun | `_RG` | GUN | unlimited | 12.5 | 1200 | 0.83 | 1 | 1200 | — | 500 | 600 | 1000 | 10.4 |
| Large Flame Thrower | `_FT` | FLM | unlimited | 0.85 | 1500 | 0.67 | 1 | 790 | 3.5 | 40 | 200 | 527 | 0.6 |
| Large Cannon | `_152C` | GUN | unlimited | 1 | 2000 | 0.50 | 1 | 900 | — | 250 | 500 | 450 | 0.5 |
| Large Howitzer | `_152H` | GUN | unlimited | 0.75 | 3000 | 0.33 | 1 | 700 | 4 | 85 | 400 | 233 | 0.2 |
| Lrg Pumping Laser | `_PumL` | LAS | unlimited | 1.4 | 2500 | 0.40 | 1 | 200 | — | 10000 | 1000 | 80 | 0.6 |
| Large Rocket Lr | `_RL9L` | ROC | unlimited | 2 | 1500 | 0.67 | 9 | 1900 | 4 | 80 | 450 | 1267 | 1.3 |
| Large Missile Lr | `_ML4L` | MIS | unlimited | 2.2 | 4000 | 0.25 | 4 | 2100 | 12 | 55 | 450 | 525 | 0.6 |
| Large Missile Lr | `_ML9M` | MIS | unlimited | 0.75 | 2000 | 0.50 | 9 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Large Rocket Lr | `_RL16M` | ROC | unlimited | 0.7 | 1500 | 0.67 | 16 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Large Missile Lr | `_ML16S` | MIS | unlimited | 0.25 | 1250 | 0.80 | 16 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Large Rocket Lr | `_RL36S` | ROC | unlimited | 0.24 | 750 | 1.33 | 36 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Huge Cannon | `L152mmMC` | GUN | unlimited | 0.01 | 2000 | 0.50 | 1 | 640 | 2.5 | 200 | 500 | 320 | 0.0 |
| Huge Red Laser | `HRLM` | LAS | unlimited | 0.01 | 2000 | 0.50 | 1 | 800 | — | 10000 | 1000 | 400 | 0.0 |
| Huge Cannon | `H152mmBC` | GUN | unlimited | 0.01 | 2000 | 0.50 | 1 | 640 | 2.5 | 200 | 500 | 320 | 0.0 |
| Huge Pumping Laser | `HRLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 1 | 1700 | — | 10000 | 1000 | 850 | 0.0 |
| Huge DG Laser | `HDGLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 2 (salvo 2) | 550 | — | 10000 | 1000 | 550 | 0.0 |
| Huge TB Laser | `HTBLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 4 (salvo 3) | 470 | — | 10000 | 1000 | 705 | 0.0 |
| Huge Flame Thrower | `HFTB` | FLM | unlimited | 0.01 | 2000 | 0.50 | 1 | 790 | 6 | 45 | 250 | 395 | 0.0 |
| Huge Rocket Lr | `HMRL9B` | ROC | unlimited | 0.01 | 2000 | 0.50 | 9 | 1350 | 5 | 75 | 400 | 675 | 0.0 |
| Huge Missile Lr | `HBML9B` | MIS | unlimited | 0.01 | 250 | 4.00 | 9 | 3000 | 15 | 75 | 700 | 12000 | 0.0 |

### The two guns nothing carries

Status: *measured*.

`objects.rlb` holds 71 `e_gun_*` records and **61 are fitted** on at least one
of the 458 `UNITS/**/*.dat`. `e_gun_bl_03` and `e_gun_tl_02` are fitted on
**none**, and nothing else in the install names them either:

- They are two of the four `e_gun_*` absent both from the 395-entry part list
  every `.trf` carries — the same 395 entries in all 29 trees — and from
  `objects.dlb`. The other two are `e_gun_ll_11` and `e_gun_ml_16`, whose
  controllers are empty outright. **The catalogue cannot offer what the
  research tree does not list** ([38-designs](../../38-designs/evidence.md#the-catalogue)).
- Their controllers (`guns.rlb/o_gun_ba_03.ctl`, `o_gun_ta_02.ctl`) hold one
  channel each — node 1, flags `0x8`, rate 1.5, frames 1 → 3, control point −1 —
  and **no components at all**.
- Their `.cpt` is 4 bytes, one empty stream and no control point. Only those
  four guns and the five `e_gun_fs_*` fortification builder modules, which have
  no gun to point, have one that small. **A gun with no muzzle point could not
  fire even if it had a gun component**
  ([Where the round leaves](firing.md#where-the-round-leaves-and-which-way)).

**So the unpaired follower is never reached.** Summed over the merged control
system of each of the 458 assemblies, **1,015 followers and not one without a
gun**; no assembly has more followers than guns. They are art left in the
archive after the gun was taken out.

*Control*: the same sweep finds `e_gun_bl_15` fitted 20 times, `e_gun_bc_06`
28 and `e_gun_tl_04` exactly **once** — a single fitting is visible, so a zero
means zero. And the part list all 29 trees share names `e_gun_bs_01`, which is
assembled nowhere, so "in the tree" and "assembled" are detected apart.
