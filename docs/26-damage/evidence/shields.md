# Evidence: shields

What [shields.md](../shields.md) rests on, under the same headings. Addresses with no module are
`Control.dll`'s.

## Two parts and a bubble

### Shields: a generator, a deflector, six sectors

Status: *read*, and *measured*.

A shield is **two parts**: the fight shield (class 9, `i_fsh`) holds six
sectors, and a **deflector** (class 21, `i_def`) decides how much of each stops
damage. The bubble exists only while **both are present, switched on and not
destroyed** (`0x1002c500`).

**The bubble is a unit's agent sphere and a building's construction sphere** —
*read*, and *measured*. `0x1002c500`, the device manager's slot 12, answers
twice in one call: in `al` whether the bubble is up, as above
(`0x1002c546`–`0x1002c581`), and through the pointer it is handed a **sphere**,
in the space it is asked for. It asks the control system's owner for interface
`0x17`, `IBuilding`: a building's slot 15 gives its construction sphere
(`0x1002c532`, `Terrain.dll:0x1005c540`), and anything else falls to interface
`0x18` slot 9, the agent's sphere (`0x1002c537`). The sphere is written whether
or not there is a shield. Four callers take it, each with 2, the world:

- the **collision object**, which keeps it as a building's second sphere and
  ignores `al` (`0x1001ffb3`); it is that sphere a round is swept against for
  its bubble contact, where a unit's is its first
  ([below](#a-round-meets-a-bubble));
- a **blast's shield step**, for the sphere it must cross from outside
  (`0x1000ff6a`), which also ignores `al`;
- the **sector pick**, which gives up when `al` is 0 and otherwise takes the
  hit's direction from the sphere's centre and stands the flash there, sized by
  its radius (`0x1002c5cf`,
  [What a shield hit draws](#what-a-shield-hit-draws));
- a building's **action-5 effects**, which stand in the sphere's frame
  (`0x10002e6f`, [32-builder](../../32-builder/evidence.md#the-construction-sphere)).

A building's construction sphere is the box round its ground plan's outer ring
and the farthest corner + 5
([24-motion](../../24-motion/evidence/collision.md)): wider than the
mesh's own sphere on 23 of the 30 `fortif.rlb` plans, by 10.8 to 31.8, and
centred on the ground. The Large Factory's is 118.8, so a shot at its front
door from 40 m out starts outside the bubble, 36.5 from the door, and one from
30 m starts inside it and meets no shield (*measured* on Mission 02's).

## Six sectors

Status: *read*, and *measured*.

**Which sector.** A hit on the object that names no node of its own carries
its sector with it — what a round striking the bubble looks like; any other
hit is given one if its sphere crosses the bubble's
from outside: `r < d < r + R` (`0x1000ff00`). A blast that goes off
inside the bubble meets no shield. The sector is the hit's
dominant axis after the object's matrix is applied (`0x1002c590`):

| sector | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| axis | +y | −y | −x | +x | +z | −z |
| side | **front** | back | left | right | top | bottom |

**Sector 0 is the front** — *read*, and *measured*. The test first turns the
hit's offset from the bubble's centre into the object's own frame — the
transpose of its matrix, `Ngi32.dll`'s `g_FastProc` slot `0x8c`
(`Control.dll:0x1002c666`) — and ties go to the lower sector. In that frame a
machine moves along +y ([24-motion](../../24-motion/evidence/states.md#the-pieces)),
and the models agree: every running-gear node whose name puts `F` beside its
side letter (`LFdd`, `WFRa`, `TMFL` …) rests at y > 0 and every one with `B`
(`LBdd`, `TBR`, `WMLB` …) at y < 0 — 18 and 16 of them — while the left gear
sits at x < 0 ([07-objects](../../07-objects/)). `openparkan.control.shield_sector`
gives the sector for a direction.

## How much a sector stops

Status: *read*.

**How much it stops.** A sector's effective strength is

    deflector value i × condition × power level  ×  shield value 0 × the sector's fill

(`0x1002ca30`). A hit takes `min(damage, effective strength)` out of the
sector and **the sector loses that divided by the deflector's coefficient**
(`0x1002ca80`) — so a 0.5 deflector spends two points of shield per point it
stops. What is left of a **blast** goes on to the nodes; what is left of a
**round that struck the bubble** is spent (`0x1000ebc0`). An unpowered or
destroyed deflector stops nothing.

**A spent sector still meets a round.** The contact is made, but a strength of
0 is below any live round's life, so the round passes and loses nothing
(`0x1000d1b4`).

## Recharge and power

Status: *read*.

**Recharge** (`0x100257b0`, on the power tick): the charge left after the
shield's idle draw buys `charge / value 2` points, at most `value 1 ×
condition` a second and never more than the six sectors lack; the points go
to each sector **in proportion to what it lacks** (`0x10025a90`). There is no
delay after a hit — no timer in any of the class's methods. **Short of power
the shield drains**: below the idle draw the charge is negative and the six
sectors lose in proportion to what they hold, at up to `power / value 2` a
second.

### Power

Status: *read*.

The bubble's existence asks for no power (`0x1002c500`): both devices on
(state `+0x50` not 0) and their nodes' conditions not 0. **Neither can be switched
off**: no row of `hero.tbl`, `m1.tbl` or `m2.tbl` gives class 9 a state, `CICLS`
names no class 21, and both are built on (class 9 at `0x20`, the generic device
at 5) with no record overriding it (*measured*, 61 and 79 records).

The **level** in a sector's strength is the deflector's `+0x4c`: the share of what
its power channel wants that the channel is served, `min(1, supply ÷ want)`,
written on the power tick (`0x1002dca0`). Classes 9, 10, 21 and 27 share channel
5, served with channel 2 after the engines and channel 0 and before the weapons. A
battery supplies its output × fill × condition a second (`0x100229a0`). The
deflector draws its power × dt while on and whole (`0x10021860`); the generator
draws power × dt + value 2 × min(value 1 × condition × dt, value 0 × (6 − Σ
fills)) (`0x10025700`), and its charge is level × draw − power × dt, a point for
every value 2 of it (`0x100257b0`).

A battery's store pays for what it gives at its condition: slot 6 takes level ×
given ÷ (capacity × condition) off its charge (`0x10022ab0`–`0x10022acf`), and one
whose capacity is below 0 neither caps what it gives nor drains
([23-economy](../../23-economy/evidence/power.md#a-battery-no-capacity-holds)).
In the engine a building's own batteries serve its efficiency, its repair and
its guns on the power tick; its shield and deflector take the level they are served
at and draw on no battery, a stand-in ([STAND-INS](../../../engine/STAND-INS.md)).

## Where a shot meets the bubble

### A round meets a bubble

Status: *read*.

- **Which objects.** The pair resolve (`Control.dll:0x1001d630`) sweeps the
  round against a kind-4 object's **first** sphere, the agent's as it moved this
  frame, and against a kind-3 object's **second**, a building's construction
  sphere (`0x1001d6c4`–`0x1001d6da`,
  [above](#shields-a-generator-a-deflector-six-sectors)); any
  other kind has no bubble. The unit that fired the round gives no contact at
  all, bubble or face (`0x1001d6a9`–`0x1001d6c1`); a building that fired it is
  not taken out there, and its round starts inside its own sphere. The sweep
  asks nothing about a shield: every unit and building the round's sphere
  touches gives a contact, and it is the round's answer that finds a sector or
  none.
- **Not under a building's ground** (*read* 2026-11-10). A round meets a
  building in the building's own collision pass, and there the resolve drops a
  bubble contact whose point lies under the building's lowest contour corner
  (`0x1001d846`–`0x1001d85b`): the height the landscape's insertion keeps beside
  the mean it sets the building down on and hands its `IBasement`
  (`Terrain.dll:0x10010f55`–`0x10010f79`, `0x10014654`), 100,000 until it runs.
  So the construction sphere's lower part, under the ground round the building,
  stops nothing, and a building not yet in the landscape has no bubble at all.
  Over the 167 placed buildings the height is a median 1.11 m under the base,
  and the sphere's centre stands at it or over it on every one
  ([24-motion](../../24-motion/evidence/collision.md)).
- **The touch** (`0x1001e9f0`), with *S* the bubble's radius plus the round's: a
  round whose start lies within *S* of the object's start makes **no contact**, so
  a shot from inside a bubble meets no shield; otherwise the first *t* ≤ 1 at which
  the two spheres touch, moving toward each other, marks contact flag 4.
- **The point** kept, sorted by distance from the round's start: the round's centre
  at *t* moved toward the object's by *r* ÷ (*R* + *r*), on the bubble's surface,
  then carried with the object's rest of the frame. No normal is kept; the sector
  pick works the direction from the centre again.
- **What the round does** (`0x1000d0c0`): a round with `+0x104` bit `0x2000000`
  skips bubbles; where that bit is set is not established. With more life than the sector's strength it passes, the object is
  told who fired ([31-packages](../../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)), the
  sector is emptied (slot 15 with 0: raw strength becomes *E* ÷ (coefficient ×
  condition × level)) and the round's life drops by the strength. Otherwise it moves
  to the point, runs its hit group and dies, its hit carrying the sector.

## What a hit looks like

### What a shield hit draws

Status: *read*, and *measured*.

**The effect is the generator's own resource** (`.ctl` record `+0x6c`/`+0x8c`), not
an action group's. Slot 1 (`0x100254e0`) loads it three times, the same names each
time, as instances `0x20000001`–`3` on the object's node 0.

- **When.** The sector pick (`0x1002c590`, called for every round contact at
  `0x1000d19b` and every blast crossing the bubble at `0x1000ffc1`) plays it when
  the sector's deflected strength is above 0 (`0x1002c83e`): never for a spent
  sector, an unpowered deflector or a unit with no bubble, and also for a round
  that passes through. A round the bubble stops does not flash again: its hit
  carries the sector.
- **Where** (`0x1002c844`–`0x1002c9ed`): a matrix whose first axis is *n*, the unit
  vector from the bubble's centre to the hit, its second (−*n*.y, *n*.x, 0) and its
  third their cross product, standing at the bubble's centre, placed in mode 2 and
  kept on node 0, **scaled by the bubble's radius** on all three axes (`0x10025ca0`,
  manager slots `0x28`, `0x20`), started in time mode 1 (`0x2c`). The instances are
  taken in turn, (index + 1) mod 3, so a fourth hit restarts the first.
- **Its colour** is the generator's (*measured*, the 61 class-9 records): `_df`
  parts name `r_shield_r`, `_01` `_g`, `_02` `_b`, `_03` `_y`; the chassis slots
  `_b` on `r_b_*` and `r_l_07`, `_r` on the other `r_l_*`, `r_h_02` and `r_t_*`,
  `_g` on `r_m_*`; `o_fsh_f_df` and the `fortif.rlb` slots `f_shield_r`. **It does
  not follow the sector's fill** (*read*): nothing edits the names, the instance is
  picked by the counter alone, no value is passed, and each shield material is one
  colour throughout. The HUD's sectors are what run from red to green
  ([35-hud](../../35-hud/evidence/target-panel.md#shields-six-sectors)).
- **What `r_shield_<c>` draws** (0.5 s, flags 0): two type-9 emitters,
  `NE_shield_<c>` (fade 1) and the white `NE_shield_w` (fade 0.5), placed in the
  effect's frame (sprite mode 2, the block's `+4`: square to its direction) moving from 0.9 to 1.0 along *n* and sized
  (0.07, 0.4, 0.4) → (0.077, 0.44, 0.44): a **hemisphere** (`+200` = 0: 8 around by 3
  rings; 1: 16 × 6; 2: 24 × 9, `Terrain.dll:0x100273b0`) flat along the hit and 0.4
  of the bubble across, on its surface; a type-3 `ENV_wave_<C>` quad facing the
  camera at the centre, 2.4 → 2.5 of the radius, fading 0.5 → 0.1, the translucent
  sphere a recording shows (orange for `_R`, (255, 60, 0)); and `hit_shld.wav`,
  heard 10 to 100. `f_shield_*` draws the same at half the dome's size and a wave of
  2.15 → 2.3. Nothing draws while a shield is not hit.

**Seen**, against C03 M02's Light Tower (`mtow02`, its fitted `o_fsh_f_01` playing
`r_shield_g`), in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw), the
player's MWW-24 firing on it from 262 m on the target panel (48:30–49:20):

- **The translucent dome is the wave quad.** `ENV_wave_G` is `WAVE.0`, 128 square,
  additive at an ambient of (83, 255, 83), whose alpha is a ring: 0 at the middle,
  25 of 255 half way out, 118 at 0.9 of the half width and nothing past it
  (*measured*). So the edge the eye takes for the sphere's is 0.93 of the quad,
  104 to 109 m across on the tower's 46.71. The recording's disc is about 360 px
  across on its 1280 at the camera's 1.3 rad, which is 112 m at 262 m; the engine's,
  from 257 m, 350 px. Each disc holds 0.4 to 0.6 s at 10 frames a second
  (48:38.7–39.2, 48:39.8–40.2, 48:41.0–41.3), the effect's 0.5 s; it adds green
  to what lies behind it, (+0, +24, +2) at its top edge over the sky
  (48:46, 48:47.5, 48:40).
- **The bright ball is the two hemispheres**, a green 90 to 110 px across where the
  shot met the bubble (48:38.8, 48:39.0), about 100 px in the engine's frame.
- **openparkan's flash, set beside it** (*measured* on openparkan's engine). The hero stood 262 m south of
  the tower with its sight brought down, since the game takes the hero with its sight 24.4° up and its fire
  would go over the tower. Its battle laser meets the bubble's front at 45.5 m from the centre, 55
  flashes in 10 s, and empties sector 0 to 0.0004 of its fill. Every shield's effect is loaded with the play and
  with each object made in it, and the tower's flash is drawn from its first hit
  (`c03_m02s_light_tower_flashes_its_green_shield_from_the_first_hit`).

## The shields there are

Status: *measured*, and *read* where it says so.

**The numbers** (*measured*): every fight shield is three values and zeros —
a sector maximum, a recharge a second and the charge a point costs — and every
deflector is six equal coefficients. The letter is the size: `t` tiny, `l` small, `m` medium,
`b` large, `f` a fortification's.

| | sector max | recharge /s | charge /point | deflector |
|---|---|---|---|---|
| chassis (`bases.rlb`, 22) | 100–1,000 | 10–100 | 2 | only `r_l_06`, 0.5 |
| `o_fsh_t` / `o_def_t` | 350–1,200 | 4–10 | 0.03 | 0.7–1.0 |
| `o_fsh_l` / `o_def_l` | 1,500–1,950 | 11–17 | 0.04 | 0.7–1.0 |
| `o_fsh_m` / `o_def_m` | 2,500–3,000 | 30–36 | 0.05 | 0.85–1.0 |
| `o_fsh_b` / `o_def_b` | 3,350–3,800 | 50–80 | 0.06 | 0.8–1.0 |
| `o_fsh_f` | 10,000–14,000 | 80–200 | 0.0003–0.0006 | — |
| buildings (`fortif.rlb`, 19) | 8,000 | 80 | 0.00015 | none |
| turrets (`turrets.rlb`, 55) | — | — | — | 0.5 |
| building defences (`u_*_def`, 7) | — | — | — | 0.36 |

The chassis rows are the slots' defaults: a fitted shield generator, deflector
and armour replace them on every shipped robot but the Small Tower, which has no
armour fitted ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
No building controller carries a deflector: a building's shield absorbs only
once one is fitted (the `u_*_def` parts).

**Who carries one** (*measured*): 61 of the 76 building assemblies carry a fight
shield in their `fortif.rlb` controller and a deflector in a `u_*_def` part of
their own (coefficient 0.36, power 0). The bridges, generators, the mast, the ruins
and `mtp_s_n1` have neither; `teleport` and `mtp_m_n1` a deflector alone.

| (*measured*) | sector max | recharge /s | charge /point | deflector | effect |
|---|---|---|---|---|---|
| `11tin1`, `11tin2` (C01 Mission 02) | 350 | 4 | 0.03 | 0.7 | `r_shield_r` |
| `11smal1` | 1,500 | 11 | 0.04 | 0.7 | `r_shield_r` |
| `hero11` | 1,850 | 15 | 0.04 | 0.9 | `r_shield_b` |
| `12tower` (C01 Mission 03) | 3,800 | 80 | 0.06 | 1.0 | `r_shield_y` |
| `l_bunk1` | 11,000 (`o_fsh_f_01`) | 120 | 0.0005 | 0.36 (`u_bun_def_l_01`) | `r_shield_g` |

**Where the figures sit** (*read*, the component record's values at `+0x2c`): a
fight shield's value 0 is the sector maximum (times `+0x11c`, the level ratio),
value 1 the recharge a second (times its node's condition), value 2 the charge a
point, its power figure the idle draw a second, its resource the hit effect and its
node the node whose life is its condition. A deflector's values 0–5 are the six
sectors' coefficients, read as `values[i] ×` condition × level (id `0x300 + i`,
`0x10021d00`), and its power figure its draw. A fitted generator re-parses its slot
through slot 9 (`0x10025600`), taking the part's figures and effect names and
keeping the slot's node ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
