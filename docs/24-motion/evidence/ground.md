# Evidence: ground

What [ground.md](../ground.md) rests on, under the same headings. An address with no
module is `Control.dll`'s, or the module's named just before it.

## Slopes and surfaces

### Ground and slope

Status: *read*.

- **The ground is the material under the unit.** Each tick the ground contact
  (`0x1001a450`) finds the world face under the machine
  ([below](#finding-the-ground)) and asks that face's owner, through its
  interface 0xd, for **material manager slot 9 on the face's material id**
  (`0x1001aaf5`; the id is world face `+0x74`). What comes back is the loaded
  material's `+0x154` block: the `MAT0` class byte, the **surface id**; the
  float, **G**, into `+0x1a8`; and the dword, **a damage rate**, into
  `+0x1a4`. G scales top speed. An owner with no manager gives surface 10
  (`0x1001aace`). When the surface id changes, block group `+0x504[id]` runs
  (`0x1001ab3e`; an id above 10, such as `0xFF`, runs nothing).
- **G comes from the file and nowhere else** — *read*, as a search of every
  write.
  - In `Control.dll`, only two instructions write `+0x1a8`: the constructor's
    1.0 (`0x10006ec9`) and the ground contact's copy (`0x1001aafd`). The
    contact keeps the last value while the machine touches no face.
  - In `World3D.dll`, only the material loader writes the float the
    contact copies, material `+0x15c`. It sets 1.0 first (`0x1000451a`), then
    the header's float when the record's version is 3 or more
    (`0x1000458b`).
  - No other module holds the manager's record array.
  - So G could differ from 1 only through a `MAT0` record, and none shipped
    has it ([below](#what-the-shipped-surfaces-carry)).
- **Mode 2 brakes on slopes.** Only when file +104 is 2 does the velocity
  integrator compare the ground's tilt with the cone at +112 (`0x100157ac`):
  with `c` the cosine of the tilt — the ground normal dotted with world up,
  which is the global (0, 0, 1) at `0x10043b40` (`0x10016730`) — a factor
  `min(1, 2 (c − cos cone) ÷ (1 − cos cone))`, 0 past the cone, pulls the
  velocity toward that fraction of itself at 1.5 × the acceleration.
- **It acts going uphill** (*read*). Before the cone test the integrator builds
  two horizontal cross products and takes their dot
  (`0x100156ae`–`0x10015799`): **C** = up × N, with N the averaged ground
  normal at body `+0x194`, and **D** = W × up, with W the velocity turned into
  the world by the body's matrix `+0xb0`. A negative D · C skips the brake. In
  components that dot is −(W·N) over x and y alone, and (Nx, Ny) points
  **downhill**, so the brake is skipped exactly when the machine is moving
  downhill and acts when it is moving uphill — or exactly along the contour,
  where the dot is 0 and the test passes. The sign does not depend on which way
  the global up points: flipping it flips both cross products and leaves their
  dot alone.
- **Two bytes of the body gate it** (*read*, `0x1001566b`–`0x10015698`). The
  brake is passed over while body `+0x1a8` is set, and acts only while body
  `+0x1aa` is. The body sits at control `+0x1b4`, so these are control `+0x35c`
  and `+0x35e`, and a scan of `Control.dll` for either displacement finds every
  writer:
  - **`+0x1a8`: a written velocity stands.** `SetTangSpeed` (`IControl` slot 5)
    sets it whenever it changes the velocity (`0x100044f1`); the command's setter,
    called with a new command or with any while the byte is set, writes the
    command and clears it (`0x10004407`–`0x1000442b`).
    The Wizard writes the velocity and never the command
    ([How the AI drives a machine](driving.md#how-the-ai-drives-a-machine)),
    so **a machine the AI drives is never braked**; a player's, whose keys write
    the command, is. The same byte, with the machine's `+0x618`, lets the step
    pass over the clamp to the live top speed (`0x10014624`).
  - **`+0x1aa`: the face held is not a walk-through floor.** The body's
    constructor sets it (`0x100143c6`), and the ground contact sets it from each
    world face it holds (`0x1001a9b4`–`0x1001a9be`): clear when bit 2 of the
    face's class is set, set otherwise. The class is what `CWorld::GetWorldFace`
    (`IWorld` slot 6, `Terrain.dll:0x10024d70`) hands back at the face's `+0x14`,
    the first word of its owner's face record (`0x10024fb5`). A building's is its
    triangle word, the stream-7 flags, whose 2 marks a walk-through floor
    ([The ground inside a building](buildings.md#the-ground-inside-a-building)).
    The landscape's is a class its face source builds from the face's mask
    (`Terrain.dll:0x100202a0`): 1 from `0x100`, **2 from `0x8000`**, 4 from
    `0x10000`, 8 from `0x40000`, `0x10` from `0x80000`, `0x20` from `0x80`.
- **So the brake acts on the landscape and on a building's other faces, and
  never on its floors** (*measured*). No `Land.msh` face carries the flags word's
  `0x8000` — 0 of 275882 across the 33 maps, where the same scan finds `0x2000`
  on the 6102 liquid beds and `0x4` on 32450. Across `fortif.rlb`'s 30 meshes at
  level 0, 15562 faces are walkable (normal z above cos 80°) and 4534 of them
  carry triangle flag 2. Of those steep enough for the brake to bite, tilted past
  24.1° where (1 + cos 0.6) ÷ 2 takes its factor under 1, 479 carry the flag and
  8378 do not.
- **What holds a machine the AI drives is where it is sent** (*measured*). Nothing
  brakes it, so nothing stands between it and a face past the cone but the walker's
  places, and the walkable areals are flat. Of the level-0 land faces off water whose
  centre lies on an areal, across all 33 maps:

  | areal's first word | faces | past the 0.6 rad cone | past 24.1°, where the factor bites | flat area past the cone |
  |---|---:|---:|---:|---:|
  | 1, walkable | 21700 | 85 (0.39%) | 368 | 0.03% of 42.1 million m² |
  | 0, the control | 150291 | 75804 (50.4%) | 104497 | 37.8% of 136.6 million m² |

  A leg between neighbouring areals' centres says the same, sampled every 4 m: 11803
  walkable-to-walkable legs, 1006 km, of which 3.5 km (0.35%) lie past the cone and 192
  legs touch it at all; 75388 legs between non-walkable areals, the control, 6470 km,
  of which 48.6% do. The walker refuses a goal on word 0, links none of those areals
  and walks out of one when it finds itself on one
  ([Walking out](driving.md#walking-out)), and a point it has passed more than 10 m off
  plans the walk again
  ([Dropping the points](driving.md#dropping-the-points-a-unit-has-passed)), so a machine
  held up on a rise does not stand pushing at it.
  **openparkan brakes no written velocity either, as read**, and neither case that seemed
  to want the brake comes through the AI's own control path. A velocity a test writes into
  the body does carry it up the 40° face of Tut_1 at (125, 1050), 61 m in 6 s, but that
  face lies on an areal of word 0 and no walk is sent there.
  A warbot ordered between two walkable places on Tut_1 291 m apart with a
  rise past the cone on the straight line between them gets there in 23.8 s, on a face
  past the cone for 0 of 1429 ticks. With only the brake taken off and the
  walker without those rules (the control), 22.7 s and 0 of 1364, and a small
  warbot's refit reaches Mission 03's bunker dock all the same.

*Measured:* all 509 mode-0 controllers keep the default cone of 1.57079; all
16 mode-2 controllers carry 0.6 rad (34°); the six mode-3 controllers carry
0.6 or 1.52 and take a different branch, the one that adds gravity
([below](#gravity)).
Among the chassis, mode 2 is every wheeled and tracked chassis, the small and
medium walkers, the Transformer, the Small Tower and the hero; the Large
Walking Chs, the Tiny Spider and every flyer are mode 0 and ignore slope.

### What the shipped surfaces carry

Status: *measured*.

| `MAT0` field | read into | on the 905 materials |
|---|---|---|
| +4 class byte | surface id `+0x1b0` | 0–10, or `0xFF` on 376 |
| +6 float | G `+0x1a8` | **1.0 on every one** |
| +10 dword, holding a float | rate `+0x1a4` | 10000 on `WATER_BOT` and `ENV_LAVA_BOT`, 1000 on `B_S0_DAM` and `B_DD1DK_DAM`, 0 on the rest |

- **The ground never changes a machine's speed on shipped data**: G is 1
  everywhere.
- **Lake and lava beds kill.** An agent of kind 4 loses `dt × rate` hit points
  through the node update on each of its life updates (`0x10012a66`). Kind 4
  is every `BTLU` record in `objects.rlb` — the units, the hero among them — because an
  agent's kind comes from its object tag: `BTLU` 4, `BULL` 9, `WPNS` 2, `STAT`
  10 (`AniMesh.dll:0x1000317f`). So a unit touching a bed loses 10000 hit
  points a second. Every one of the 6102 bed faces is surface 1 with that rate.
  [Water and lava beds, in detail](#water-and-lava-beds-kill)
  gives the cadence and how the loss is shared.
- **The terrain uses five surface ids.** Counting the faces of both levels of
  detail, surface 1 covers 208406 (`L02`, `L33`, `L35` and most others), 2
  covers 54220 (`L00`, `L19`, `L20`, `L28`, `L32`), 0 covers 9626 (`L08`), 7
  the 1006 `WATER` faces, and `0xFF` the 2624 `ENV_NLAVA` lava surfaces.
- **Tut_1** has 5250 faces of `L02` (1), 2208 of `L00` (2), 478 of
  `WATER_BOT` (a bed, 1, at 10000) and 354 of `WATER` (7).

### The eleven surface groups switch the dust

Status: *measured*.

The 84-byte block after section 4 holds **21 section-5 group indices**. The
loader rebases them and copies them to `+0x4dc` (`0x100093ee`), so `+0x504` is
entries 10–20; entry 0 runs once at load (`0x10009408`). On all 531
controllers every entry is -1 or a valid group, and read two bytes early none
of the 273 blocks with an entry set still indexes groups.

Nine chassis set the surface entries: the six wheeled and tracked ones, `r_l_03`, `r_l_04`,
`r_m_03`, `r_m_04`, `r_b_03` and `r_b_04`, and three walkers, the Small Walking Chs (`r_l_01`), the
Medium Walking Chs (`r_m_01`) and the Transformer (`r_b_05`). On all nine, surfaces 0
and 2 share one group and 1 and 3–10 share another. The first group is all
action 11 and the second all action 10, and every effect id they name is one
of the chassis's `dust_*` emitters. **The dust shows on surfaces 0 and 2
only** — `L08`, `L09` and `L00`, `L01`, `L19`, `L20`, `L28`, `L32`, `L40` —
*read* and *measured*:

- action 10 starts each dust effect in the record's time mode, which is **0** on
  all nine: effect time held at a set value that is 0 unless something sets it
  (`Effect.dll:0x100074a7`);
- every dust effect's own mode is 15, the unit's speed over its top speed, and
  every dust emitter's window starts at 0.2 (all five `dust_*` effects), so at
  time 0 none emits;
- action 11 (`0x10002fb5`, `Effect.dll:0x10004b40`) restarts the effect in its
  own mode once it has finished — dust has no duration, so at once — which
  gives it back to the unit's speed.

So on the commonest ground, stone class 1, none of the nine raises
dust, and on sand and grass each raises it above a fifth of its top speed
([11-effects](../../11-effects/evidence/running.md#how-an-effect-runs)). The footstep effects
(`step_*`) are not in these groups: a contact runs its own group when it lands,
and that group picks the step by surface
([13-control](../../13-control/evidence.md#a-records-condition-and-runs)).

## Water and lava

### Water and lava beds kill

Status: *read*, and *measured*.

**When the rate is read** (*read*). The ground contact copies a face's
material record — the surface id, G and the rate at `+0x1a4` — only when the
body sphere touches the face, `|ground point − centre|² ≤ 2r²`
(`0x1001a9f9`). A liquid bed (world face flag `0x400`) is read instead when
the liquid surface above it lies less than r below the sphere's centre
(`0x1001aa99`), and the record's dword is loaded as a float (`0x1001ab06`). A
machine touching no face keeps the last rate it read, as it keeps G.

**When it is spent** (*read*). The machine's tick runs a **life update** once
218.75 to 281.25 ms have passed since the last: the wait is 250 (written to
`0x10042480` at `0x10006364`) less an eighth of it, plus a 16-bit draw of the
shift register times a quarter of it over 65536 (`0x1000c756`–`0x1000c7b5`; the
quarter is `0x1003b378`'s 0.25, the 1/65536 `0x1003b374`'s and the half
`0x1003b190`'s), so 31.25 either side of 250
([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7)).
The update's dt is the elapsed milliseconds ×
0.001 (`0x1000c7e6`), and it hands that to the node update and to the power
tick (`0x1000c7f5`, `0x1000c7fd`). The node update (`0x10012a40`):

- does nothing to an **invulnerable** object (`+0x5b0`, `0x10012a47`);
- when the rate is above 0 and the agent's kind is 4 (`+0x50`, `0x10012a66`),
  calls `0x10010ba0` with **−rate × dt** and both of its flags clear
  (`0x10012a7e`).

The update also runs on every tick while the counter `+0xd4` is above 0
(`0x1000c7ce`); the tick counts it down (`0x1000c843`). The unit's own render sets it
to 100 each frame it draws the unit through the unit's own first-person view — `IControl`
slot 8, `SetControlCalculationMode`, with 0 (`AniMesh.dll:0x1001505a`) — so the unit the
player looks out of takes its ground damage every frame, and every other object every
218.75 to 281.25 ms. The loss is the rate times the seconds since the last update either
way ([28-chassis](../../28-chassis/evidence.md#when-the-picture-moves-between-steps)).

**How the loss is shared** (*read*, `0x10010ba0`). An object with `+0x618` set
takes nothing (`0x10010bb1`). A loss is held to the object's current total life
(`+0x590`, `0x10010c6f`). Then:

- **First flag clear**, as the node update passes it: every node loses **the
  same share of its own current life**. The share is the held loss over the
  total (`0x10010e22`), and each node is handed −share × its life through
  `0x10010f30` (`0x10010eb7`–`0x10010ede`). The stage update follows
  (`0x10010ef7`).
- **First flag set**: the loss is taken whole from the last node down to node 0
  (`0x10010d87`–`0x10010e07`).

So on ground damage no node reaches 0 until the loss reaches the total, and
then every node does in the same update. Node 0 goes with the rest, and the
object dies as any whose node 0 is destroyed
([26-damage](../../26-damage/evidence/life.md#hit-points)). No shield and no
armour is asked.

**On Mission 01** (*measured*, then *derived*). The hero's two models carry
7355 hit points — `r_h_02` 2881 over 10 nodes, `e_tur_ht_02` 4474 over 36 —
and its seven fitted parts 1 each, 7362 in all. Whether the fitted parts count
in the unit's total is not traced, and the answer below holds either way. The
player's own hero is never given the difficulty ratio
([26-damage](../../26-damage/evidence/life.md#the-difficulty-ratio)).

- **Time to die** (*derived*). A loss of 10000 × dt means the hero dies on the
  first life update that brings the time charged to 0.74 s. dt counts from the
  previous update, and that one may have been on dry ground, so up to one
  interval before the hero reached the bed is charged too. An even 250 ms
  cadence kills on the **third** update in the lake, 2500 each: 0.5–0.75 s after
  the feet are wet. With the read's 218.75–281.25 ms the third update kills when
  its three intervals reach 0.74 s and the fourth otherwise, so the span is about
  0.45–1.0 s. That is the hero through the outer camera, and any unit nobody looks
  out of. **The hero the player looks out of** updates at every tick, each charging the
  tick since the one before, so it dies on the tick that brings its time on the bed to
  0.74 s; at 60 frames a second, the 45th. *Measured* in the engine, which runs it so
  (2026-12-18): in Tut_1's lake the hero on foot loses life on at least 23 of the 24 ticks
  after its first loss, and through the outer camera on one or two.
- **Wading** (*derived*). A bed reads wet once the water surface is less than
  r = 2.18 below the sphere's centre. Where the engine puts the hero's sphere,
  that is feet within about 0.9 of the water line. Walking onto a lake's bed is
  death within a second.
- **A flyer** (*derived*) whose sphere keeps more than r above the water never
  reads the bed. It does run the ground contact — the pass's only gate is an
  agent of kind 4 (`0x1000cb90`) — but state bit `0x4` keeps it from falling.
- **The water does not slow a unit on its way in**: G is 1 on `WATER_BOT`, as
  on every material.
- **Leaving keeps the rate** (*derived* from the first paragraph). A unit that
  jumps off a bed and touches nothing still carries 10000 until it lands on a
  face whose rate is 0.

### Lakes in the areal map

Status: *measured*.

An areal whose third flag word has all of `0xF0` set (240 or 242 on the
shipped maps) covers **only water and bed faces**: 1845 beds and 1272 water
faces across the maps, counting the level-0 faces whose centre falls in
exactly one areal. Every other areal is ground apart from 12 shore faces.
Tut_1 has 5 lake areals among its 378. See
[08-arealmap.md](../../08-arealmap.md).

## Finding the ground

Status: *read*.

The ground contact goes through seven steps for each unit, each frame. Other pages
cite them by number.

### Step 1: the body sphere

Two spheres of the agent give the contact its figures
(*read*). The control keeps its agent's interface `0x18` at `+0x24` and
interface `0x20` at `+0x28` (`0x10007922`–`0x1000793d`).
- **The radius r** is interface `0x18` slot 9's, asked with 2 into a
  four-float answer (`0x1001a487`): the **agent's sphere**, the chassis's
  and every hung part's header spheres joined (`AniMesh.dll:0x10014580`
  reads it from the object's `+0x114`/`+0x120`, which `0x10009510` works
  out; [26-damage](../../26-damage/)). A radius under 20 is held to at most
  7.5 (`0x1001a48e`); one of 20 or more is kept.
- **The centre** goes into `+0x98` from the other ask: interface `0x20`
  slot 3 (`0x1001a518`, `AniMesh.dll:0x1000f3b0`), with 2 and the default
  request record (`0x10046328`). Its answer's centre is copied to
  `+0x98` (`0x1001a591`–`0x1001a5c3`), and its radius is r₂, held to 7.5
  only when it is under 20 **and** the unit is a robot
  (`0x1001a51b`–`0x1001a58a`); r₂ bounds the first search pass below.
- **The hold asks the unit's Type** (*read* 2026-10-01). The word tested for
  `0x1000000` is what the control's interface `0x10`, the `MBehaviour`,
  answers from its slot 14 (`0x1001a540`–`0x1001a55a`;
  `Behavior.dll:0x10008c50`, `+0xafc`): the Type, whose `0x1000000` is
  `CLASS_ROBOT`
  ([30-turrets](../../30-turrets/evidence.md#the-turret-decides-what-the-unit-is)).
  Every robot carries it, whatever its turret — battle, transport, builder,
  HQ and hero alike — and an animal (`0x20000000`) and a building do not. The
  pair's push-out asks the same word of its mover
  ([How the push is worked out](collision.md#how-the-push-is-worked-out)).
- **r₂ is the node sphere's radius, and it is not r** (*measured*
  2026-12-13). r comes
  from the parts' header spheres and r₂ from the nodes' own, and over the
  **148** unit models the missions place the two radii differ on all 148:
  the node sphere's is the smaller on 136. As the contact holds them they
  still differ on **122**: r₂ is the smaller on 113, r₂ ÷ r running down to
  0.56, and the larger on nine, by 0.2 on the seven bodies `R_B_06` and the
  medusa, by 0.9 on the dummy `l_targ`, and 29.92 against 27.90 on
  `42_mons`, both kept for clearing 20. On the other **26**, the big robots
  whose two spheres are both over 7.5 and under 20 — the L-2f at 11.65 and
  12.26, the Transformer at 13.66 and 16.27, `M_targ` at 16.74 and 15.45 —
  both are held to 7.5. So reading r₂ as r changes the up pass on nearly every
  small and medium unit in the game.
- **What slot 3 answers.** A request equal to the default one with no node
  gets the object's **node sphere**, `+0x124` and `+0x130`, through the
  object's matrix (`0x1000f5c8`); any other gets the agent's sphere
  (`0x1000f62e`); and one whose fourth word is 1 a single node's slot sphere
  (`0x1000f3c5`). **The default is `{0xfff, 0, 1, 2}`, not zeros**
  (*read* 2026-10-01). The record at `AniMesh.dll:0x10026ad0` lies in
  the module's uninitialised data, so its bytes in the file are zero, and a
  static initialiser writes it as the module loads (`0x10011fe0`): the OR of
  the twelve bit constants at `0x10020990`, then 0, 1 and 2. `Control.dll`
  carries the same header's record twice, once for the ground contact
  (`0x10046328`, written at `0x1001bcf0`) and once for the collision object
  (`0x10046e40`, at `0x10020550`), each from its own copy of the twelve
  constants (`0x1003bfa0`, `0x1003c320`). The three are equal, which is why
  both asks get the node sphere.
- **The node sphere** (`0x10009e0a`–`0x1000a147`) joins, as the parts'
  spheres are joined, a sphere for every node of the merged model whose
  flags pass two masks set once to 0 and 1 (`0x1000c7f0`): every exterior
  node. **A node's sphere is its level-0 slot's own** (*read*
  2026-12-13; the current variant, `0x100124d0`): the centre at slot `+0x20`
  through the node's matrix and the radius at `+0x2c`. The join asks slot 3
  for each with the record at `0x10026688` (`0x10009eef`), whose bytes are zero
  in the file and whose initialiser writes `{0xfff, 0, 0, 1}` (`0x1000c7c0`),
  and a fourth word of 1 is the one-node path (`0x1000f3c5`), taken before the
  slot looks at which node it is. A node with no level-0 slot is a point at its
  origin, and node 0 counts like any other; a hung part's own node 0 is left
  out as the parts are merged (`0x1000a79d`). The box branch (`0x1000f694`), half the
  diagonal of the slot's box, is not the one the join takes.

So **the contact holds a body with no contact points, a flyer's, by the agent's sphere's
radius about the node sphere's centre** (*read*); one that has them stands on them
([Holding the body](#holding-the-body-on-the-ground)).
- **Mission 04's helicopter:** r 2.45, about a node centre 0.52 below the
  origin; resting, its origin stands 2.97 over flat ground (*measured*).
- **The L-2f:** the agent's sphere 12.26, held to 7.5, about a node centre
  1.80 below; resting, its origin stands **9.30** over flat ground. Its node
  sphere's radius is 11.65 (*measured*, the parts' and nodes'
  spheres as the two routines join them).
- **The recording agrees** (*seen*). Mission 02's warbot, resting on the
  island's flat ground by the Outpost at 151.67, reads altitude 11 over
  Tut_2's water at z 150 (160.97), and the hero it lets out reads 3
  ([39-boarding](../../39-boarding/evidence.md#against-the-recording)). The
  agent's sphere alone would read 12 there (161.92) and refuse every place;
  the chassis's own sphere would read 9.

#### When the two spheres are worked out

Status: *read*.

Both sums are the one routine
`0x10009510`, which has three call sites and no pointer to it in
`AniMesh.dll`, all in the agent mesh's message handler (`0x10006fc0`,
slot 2 of the vtable at `0x1002057c`):
- message 4 with a non-zero argument, the attach's second pass
  (`0x100070bd`). The argument is the game clock's word
  (`World3D.dll:0x10032a38`), and an object is given such a pass twice,
  by `CreateObject` (`0x10007e6e`) and by `AddObjectToGame`
  (`0x100080a9`)
  ([35-hud](../../35-hud/evidence/target-panel.md#what-mode-2-does-with-the-colour));
- the `0x80000020` part load, after the merge `0x1000a460`, when the load
  record's `+0x40` is set (`0x10007254`–`0x10007261`), as the unit's
  parts are assembled
  ([28-chassis](../../28-chassis/evidence.md#the-order-parts-load-in-and-what-a-slot-keeps));
- message 20 (`0x10007285`, after `0x1000aa70`), which the agent's part
  removal (`0x10003c40`) sends with the part's id once it has dropped the
  part from its list (76-byte records at `+0x6e4`, the id at `+0x48`). The
  removal has one caller, the agent's `IGameObject` slot 13
  (`0x10001370`, at `0x10020208` in the vtable at `0x100201d4`), on
  message 6 with sub-code 20 (`0x100013ae` → `0x1000155d`); nothing else
  branches there. **Only the designer sends it**, below.

It first runs the pose walk (`0x10008b30`), so the nodes' boxes are taken
at the frames the mesh holds then. The same routine joins every part's
header box at the mesh's `+0x54` and stands the cylinder at `+0x134` in
it, whose radius a unit's record keeps
([40-command-mode](../../40-command-mode/evidence.md#r-the-unit-records-0x98)). The mesh's constructor (`0x100068a0`)
leaves both frames and the blend between them at 0 (`+0x1e4`, `+0x1e8`,
`+0x1f4`) and sets the two bytes the walk tests (`+0x1fc`, `+0x1fd`), so
at the attach and through the assembly the nodes stand at **frame 0**,
the rest pose. No frame's own step calls it.

#### Who takes a part out of an agent

Status: *read*.

Every call through
`IGameObject` slot 13 (`+0x34`) in the 18 shipped binaries was read for
its message and sub-code, the pushed arguments recovered past the calls
nested among them: 376 calls. **Five** pass message 6 with 20, and all
five are `iron3d.dll`'s designer taking a part off its own project, the
model at its `+0xbc90`'s `+0x74`: the removal `0x10053a50` (`0x10053bab`,
`0x10053c2e`, `0x10053c94`), a turret off `0x10053df0` (`0x100540ff`) and
a gun off `0x10054210` (`0x100543ba`)
([38-designs](../../38-designs/evidence.md#fitting)). The control
is the part load beside it: the same sweep finds the **seven** sends of
message 6 with `0x80000020` — the designer's five, the unit build in play
(`Behavior.dll:0x1001ce5b`,
[28-chassis](../../28-chassis/evidence.md#the-order-parts-load-in-and-what-a-slot-keeps))
and `ArealMap.dll:0x10014cab`, beside its "SubItem has … child items" log —
and 21 of message 6 with 7, the mode setter
([31-packages](../../31-packages/evidence/tasks.md#the-escape)).
- **The calls that forward a message or sub-code they were handed** were
  each followed. `Terrain.dll:0x1007d7e0` hands every object of two kinds
  its caller's sub-code, which is 23 or 24 (`0x1007e796`). `World3D.dll`'s
  queue takt sends 1 and `0x1c` (`0x10006c6f`, `0x10006ce1`), and its
  consumer (slot 8, `0x10006460`) hands a record of any type but 9 on as
  message, sub-code and argument (`0x10006a80`). A record reaches that
  consumer by the queue's post (slot 7, `0x10006090`), its two sends
  (slot 15 to an object, slot 18 to the host), a direct delivery or the
  network. The same sweep over those four slots, in every binary, finds
  no call that names type 6: the deliveries `World3D.dll` makes itself
  carry 9 (13 of them) or pass on a record as it came, and nothing calls
  the post with a type it names. The network packet builder is called with 9 or with the
  type of a record it relays (`World3D.dll:0x10007690`, from
  `0x100062ef`, `0x10006f6b`, `0x10006af6`).
- **So no unit in play has a part taken out of its list.** A part shot to
  nothing is knocked off and hidden where it hangs, and the agent keeps
  its record
  ([26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)).
  The two spheres are worked out as the unit is attached and as each part
  loads, both at frame 0, and never again in play: the L-2f whose turret
  body `e_tur_bb_01` is shot off keeps the spheres it was built with. Only
  the designer's project has them worked out again, at whatever pose its
  model then holds.

### Step 2: keep the face

If a face from the last tick is still held (`+0xa4`),
the engine walks the mesh from the last ground point (`+0x8c`) to the new
centre (`Terrain.dll` `CWorld::FindWorldFace`, slot 9, called at
`0x1001a627`) with the limit 0.173648, cos 80°. Any failure clears the
face and falls through to the search. The walk, in the plane
(`Terrain.dll:0x10026340`):
- the start point must lie in the held face, else it fails (code `0x10`);
- a face whose normal z is not above the limit ends it (code 1);
- a face holding the centre is the answer;
- otherwise it crosses edge *e* — vertex *e* to vertex *e* + 1 — where
  vertex *e* lies right of the line start→centre and vertex *e* + 1 left of
  it (`0x100225e0`, twice the signed area), to the neighbour across that
  edge;
- no such edge, no neighbour, or a 25th face fails (code 4).

A face's inside is left of all three edges, so the walk assumes faces wind
counter-clockwise from above and that adjacency slot *e* is the edge from
vertex *e* to *e* + 1. *Measured:* both hold on every map — 817150 of 817150
neighbours share those two vertex positions, and 272580 of 272580 walkable
faces wind counter-clockwise — and on Tut_1 the rule walks from a face to
the face under a point 7.6 or 10.3 away on 97 of 97 samples.

**Each contact point keeps a face of its own** (*read* 2026-12-13). A
contact's live record, `0x5c` bytes in the list at `+0xc4`, holds the face it
stood on at `+0x40` and the point it dropped to at `+0x28`, and the contact
loop walks from the one to the point's new place, through the same slot with
the same limit, before it searches (`0x1001ace6`–`0x1001ad2a`). So a foot on a
floor is not asked about the storey within reach over it, nor about a door's
leaf beside it, until its own floor gives out.

**Only the attach and the contact write a held face** (*read*, as a search).
Every call in `Control.dll` to the three routines that copy a face record
(`0x1001bbd0`, `0x10012610`, `0x10012630`) and every other use of the empty
record at `0x10046338` was listed: 30 calls, of which the ones outside the
contact are five on records of the stack (`0x1001140b`, `0x10011479`,
`0x10018a1f`, `0x10018cf7`, the collision's `0x1001c0bb`), the constructor
(`0x10006c98`), and the pass over every state's contacts that clears `+0xa4` and
makes the live records anew (`0x10019df0`). That pass runs as message 4
attaches the machine (`0x10007b99`, `0x10007bb7`; `0x10031982`, `0x100319a0`)
and not as a state is taken. So a held face outlives the state that found it,
and a teleport: the walk from the old place then fails, and the search runs.

#### A building's faces are walked as the landscape's are

Status: *read*, and *measured*.

The walk reads a face through `CWorld::GetWorldFace`
(`Terrain.dll:0x10024d70`), which asks the face's object, interface `0x18` slot
5: the landscape (`0x100202a0`), whose three neighbours are the face record's;
or an object's mesh (`AniMesh.dll:0x10013680`, a building's through
`0x10056c40`), whose neighbours are the stream-7 record's
([07-objects](../../07-objects/evidence/meshes.md#stream-7-is-the-per-face-record)), found among
the faces of the naming face's own slot (`0x1000b2c0`).
- **So a walk ends where a node does.** All **674206** neighbours the install's
  435 meshes name lie in the naming face's slot, each across the edge from
  corner *e* to *e* + 1. A room's floor, a door's leaf and the next room are
  separate nodes, and crossing from one to the next is a search.
- **Nothing is filtered on the way.** No batch word, triangle flag or node flag
  is read: only the 80° limit ends a walk, so a doorway's batch, which the
  search passes over, would be walked on from a floor linked to it.
- **A walk goes into a lake along its bed.** Over the 33 maps' level-0 faces
  827 edges link dry ground and a liquid's bed, and the sheet's 4492 links are
  all to the sheet.
- **Under a building it ends at the inner contour.** The insertion links the
  cut landscape to the basement band and the band to nothing inside it
  ([03-terrain](../../03-terrain/evidence/building-sites.md#placing-a-building-cuts-the-landscape)),
  so a walker comes onto a building's floor by a search.
- **Onto a footing it goes face by face** (*read* 2026-12-15). The pieces the
  insertion lays of a face its outer contour runs through, the faces round
  them and the footing are linked edge to edge within 0.01
  ([03-terrain](../../03-terrain/evidence/building-sites.md#how-the-laid-faces-are-linked)),
  so the walk crosses them as any faces: each piece counts towards the 24, and a
  footing face steeper than 80° ends it as any other does. A face held from
  before a building went in is gone from its slot, and the walk from it fails.
  openparkan walks them so (`parkan_sim::insertion`). Walking the landscape whole
  and taking the footing's surface where the walk ends is not the same: a walk that
  would reach its end as the 24th face, where a piece of the face the contour cut
  and a footing face make it the 25th, tells the two apart
  (`a_walk_onto_a_footing_goes_face_to_face_over_the_faces_the_insertion_laid`).
  The water's sheet is left whole: it is not ground, and whether the insertion
  cuts it is not read.

### Step 3: otherwise search

`IWorld` slot 10 (`Terrain.dll:0x10026b20`) is a
**walk-face query**: its register argument is an axis in the low two bits
(2, z) and a direction, `4` for faces at or above the point and `8` for
faces at or below it (`CLandscape::GetWalkFace`, `0x10021b84`,
`0x10021ff6`, `0x1002201b`). So 6 looks up and 10 looks down. The ground
contact runs (`0x1001a6cc`, `0x1001a77d`):
1. up: a face is taken if its normal z is above 0.173648 (`0x1001a6fd`) and
   it is less than r₂ above the centre — the sphere has sunk into it;
2. down: a face is taken if its normal z is above 0.173648;
3. neither: the up query's face is held, whatever it was (`0x1001a7e1`).

**What is held and what is stood on can differ** (*read* 2026-12-13). The
ground point and the normal are worked out from the last face the pass read
(`0x1001a7ef`, `0x1001a82b`), and where the down query found one too steep to
take, that is the one. So a sphere over a face past 80° stands on its plane and
takes its normal, while nothing is held, or the face above is: the next frame
searches again, or walks from the face above. Nothing held is nothing to read a
surface from (`0x1001a960`–`0x1001a996`) and no parent. A contact point does the
same (`0x1001aef2`–`0x1001af6d`).

The query walks the scene from its root, recursing into children, and asks
every node whose type is 1 or 3 (the filter's `0xa` against `1 << type`,
`0x10026bc9`) — the landscape among them, since it is found — keeping the
smallest gap. An object answers through
interface `0x25` slot 2, with the 0.5, if it has one, else interface
`0x18` slot 7 (`0x10026bdc`, `0x10026c83`). The landscape tests the faces
of the grid cell under the point, in cell order, and returns the first
whose triangle holds the point and whose plane lies the right way. An
`AniMesh` object answers `0x25` at object `+0xc` (its interface request,
`AniMesh.dll:0x10006e50`), and both its slot 2 (`0x1000ccb0`) and its slot 7
(`0x10013fe0`) visit **level 0 of the current variant** (`0x10007edb`); a
`CBuilding` hands slot 7 to its mesh (`Terrain.dll:0x10056c70`).

**A face steeper than 80° is never held for more than a tick** — 323 of the
173827 level-0 terrain faces across the maps are so steep (*measured*): only
fallback 3 holds one, from below, and the next tick's walk gives it up at its
first step. From above it is stood on for as long as the sphere is over it, and
never held.

#### What the filter excludes

Status: *read*, and *measured*.

The ground search
builds its query with a required mask of nothing and an excluded one of
**world face flags `0x208` and class bit 8** (`0x1001a687`; the contact
points' searches use the same, `0x1001ad7f`). The record is eight dwords —
the node-type mask, then a required and an excluded pair of a world flags
word and a class word (`0x1001bd50`) — and the landscape turns each pair
into one mask of its own (`Terrain.dll:0x10022da0`), which it tests as
*all of the required bits present, none of the excluded*
(`0x10021d33`–`0x10021d4f`). World flag `0x8` becomes landscape `0x20`,
world `0x200` becomes `0x20000`, world `0x400` becomes `0x2000`, and class
bit 8 becomes `0x40000`.
- **The landscape's mask is the file's face record.** `CLandscape` keeps
  `Land.msh` stream 21 as it reads it — the pointer at `+0x6c` and the
  element count beside it (`0x100176e6`), 28 bytes a face, adjacency read at
  `+0xe` (`0x1001e951`), the texture bytes at `+4` and `+5` — and reads the
  record's first **dword** as the flags (`0x10060530`). So the landscape's
  32-bit mask is the file's **flags word** in its low half and its
  **surface word** in its high half. Two identities already
  established confirm it: landscape `0x2000`, the liquid bed, is the flags word's
  `0x2000`, set on exactly the 6102 bed faces, and landscape `0x20000`, the
  liquid surface, is the surface word's `0x02`, set on exactly the 3630
  water faces ([03-terrain](../../03-terrain/evidence/file.md#the-face-records-last-unread-fields)).
- So the two unnamed bits are the **flags word's `0x20`** and the **surface
  word's `0x04`**, and **no shipped face carries either**: 0 of 275882
  across all 33 maps, at both levels of detail. The control is the same scan
  over the same two fields for the other two bits the same filter names —
  3630 and 6102, as above. `LandMesh.is_ground` is the filter, and on the
  install it comes to "not water".
- **What would set either is not established.** Enumerating every masked
  access to the face array in `Terrain.dll` — each `imul r, r, 0x1c`
  followed by a mask — returns thirteen sites and all of them are reads;
  the building insertion's own range was scanned for `or` and masked writes
  to no effect ([03-terrain](../../03-terrain/evidence/building-sites.md#placing-a-building-cuts-the-landscape)).
  A plain immediate scan for `0x20` does not discriminate: `Terrain.dll`
  carries the world-to-landscape mask converter inlined at a dozen sites and
  the constant is in every one of them.
- The other readers are the **draw-order rebuild**: the builder that lays
  out a cell's batches skips a face carrying `0x20` (`0x10060530`, beside
  `0x800`), and a later builder gathers the faces that do carry it and gives
  each one a batch of its own (`0x100644dc`). So a face with the bit would
  still be drawn, one batch apiece, and not walked on.

#### Buildings are ground; scenery and units are not

Status: *read*.

The type the
filter tests is `IGameObject` slot 11. The collision pass reads the same
number as the landscape's collision kind 1 (`Control.dll:0x1001c185`).
`CBuilding` answers 3 (`Terrain.dll:0x10057da0`), and so does a building's
own agent, which takes its parent's kind. The agent build reads a parent's
kind through this same slot (`AniMesh.dll:0x10003174`). An agent's kind
comes from its tag: 4 for a unit, 10 for a `STAT` tree or stone
(`0x1000317f`). That its own slot 11 hands out that kind is *derived*. So the
walk-face query asks the landscape and every building, the bridges among
them, and never a tree, a stone or another unit (*derived*).

#### How an object's faces answer

Status: *read*.

- **Interface `0x25` slot 2** (`AniMesh.dll:0x1000ccb0`) visits a node when
  the query point, in x and y, lies within its level-0 slot sphere's radius
  (times the largest scale) plus the 0.5 (`0x1000ce90`). For each of that
  slot's triangles, in the world (`0x1000cfa0`), it rejects a face whose
  normal z is below 0.173648, cos 80° (`0x1000d0ef`, `0x1002096c`). The
  point is then tested against the triangle in x and y (`0x1000d220`).
  Inside, the height is the plane's at the point. Outside, it is measured
  against the first edge it lies beyond: the nearer end's height past an end,
  otherwise the height along the edge, with the squared distance to it. A
  face farther than 0.5 is rejected (`0x1000d145`). Direction bit 8 rejects a
  face above the point, bit 4 one below (`0x1000d161`–`0x1000d18f`). The
  nearest remaining face by squared height gap wins.
- **Interface `0x18` slot 7** (`0x10013fe0`) does the same with no margin, and with
  no limit on the slope (*read* 2026-12-28: only `0x1000d0ef`, slot 2's, reads the
  0.173648). The one face it passes over for its slope is one that stands
  along the axis, its normal level (`0x10015d77`), and it takes one looking down like one
  looking up. `IWorld` slot 8 asks objects this and nothing else (`Terrain.dll:0x10025c03`), so a
  lightning strike and a knocked-off part in the air meet a building's leaning walls and
  its ceilings, in openparkan too.
  The point must lie inside the triangle, projected along the query's axis
  (`0x10015ca0`). It returns its last answer again when asked the same
  question twice.
- **Neither scales a face** (*read* 2026-12-27). Both scale a node's sphere, its centre and its
  radius (`0x10015b7b`–`0x10015bed`, `0x1000ceab`–`0x1000cf1d`), and then put a triangle's
  corners in the world by the node's matrix as the file has them (`0x10015ca0`–`0x10015d2e`,
  `0x1000cfa0`–`0x1000d02b`). That matrix carries a scaled translation and no scale. The
  control is the two visitors of the same mesh that do scale: the push-out's (`0x1000e20b`) and
  the segment's, which divides its ends by the scale (`0x10010e69`–`0x10010eaa`). So **a scaled
  tree or stone answers with its model's own size**, inside its scaled spheres. One placed at
  0.7 reaches past what one sees of it; one at 20 answers with a twentieth of what one
  sees. Only a tree or a stone is scaled, 216 of the 401 placed
  ([04-missions.md](../../04-missions.md#the-scale)), and interface `0x25` is asked of neither, so it
  shows where slot 7 is: under a flyer's walk points
  ([A flyer's walk points](driving.md#a-flyers-walk-points)) and a lightning strike.

### Step 4: the ground point

The centre dropped **vertically** onto the face plane
goes into `+0x70` — x and y kept, z solved from the plane through the
face's first vertex (`0x1001bfc0`) — and the face normal into `+0x7c`;
`+0x8c` keeps the point (`0x1001a848`). With no face, the ground point is
the centre.

### Step 5: touching

**Touching** means `|ground point − centre|² ≤ 2r²` (`0x1001a9f9`), and the
surface record is read only then. The exception is a face with world flag
`0x400` — the liquid bed, the terrain's `0x2000`: its record is read when
`IWorld` slot 8, the same vertical query in both directions for faces
with bit `0x200`, the liquid surface (`Terrain.dll:0x10025ba0`), finds one
with **centre z − surface z < r** (`0x1001aa99`). A sphere is wet from r
above the water down.

### Step 6: the contact points

The same walk and search run for each of the current
state's `counts[1]` contact points (`0x1001abcc`) — the feet, wheels or
tracks, placed on their nodes — each from the face it held itself ([step 2](#step-2-keep-the-face)). Each
16-byte record in the state is one contact: `+0` a node, `+4` flags, `+8` a
group. Flag 1 lets it lift the body and join the averaged normal (below); **flag
2 lays the node the point carries along the ground it has just found**
(`0x1001affd`,
[28-chassis](../../28-chassis/evidence.md#the-belt-lies-along-the-ground))
— the tracked chassis's belts, twelve contacts in the game. The live record's
byte `+0x59` is set when the contact's node lacks flag `0x10` in its 44-byte life
record (`+0x55c`, `0x1001ac39`) — whether the node still stands: status `0x10` is
a node at 0 life (`0x1001106c`, *read* in
[13-control](../../13-control/evidence.md#section-1s-conditions-are-contacts))
— and it is that byte a state's `0x100` and `0x200` conditions test
(`0x10001107`). A contact whose node lacks it searches from the next node that
has it when flag 4 is set, and is skipped otherwise (`0x1001ac3e`).

### Step 7: placement

Unless state bit `0x8000000` is set, the object is placed on
its held face through `IWorld` slot 11, `PlaceObjectOnWorldFace`
(`0x1001b4c3`).
- **It becomes a child of what it stands on** (*read*,
  `Terrain.dll:0x10025fc0`). The face record names an object and a part. If
  the machine already hangs on that object and part, nothing happens, nor where its agent's sphere does not lie
  wholly inside the object's (`0x100261a0`–`0x100262ae`, *read* 2026-12-28;
  [26-damage](../../26-damage/evidence/life.md#hit-points), "What hangs on a node").
  Otherwise the machine's world matrix is kept (`0x100262c8`), its parent
  removes it (slot 5, `0x100262ee`), the face's object adds it at the face's
  part (slot 4, `0x10026314`), and the world matrix is put back
  (`0x1002632c`). On a bridge's deck the hero is the bridge's child; back on
  the landscape, the landscape's.
- **Its collision object moves with it** (*read*). A collision
  object takes message 21 (`Control.dll:0x1001f548`, table
  `0x1001f638`). With sub-code 6 it leaves its manager and joins the first
  ancestor that answers `0x203` (`0x1001f585`, `0x1001fe40`); with 7 it only
  leaves. The parent's `AttachChild` sends it to the child
  (`AniMesh.dll:0x10017670`,
  [A unit on a building](buildings.md#a-unit-on-a-building-is-the-buildings-child)).
- **It is deleted with what it hangs on** (*read* 2026-12-29). `DeleteGameObject`
  (`World3D.dll:0x100087e0`) has the object's parent let it go and calls its slot 1. A
  building's (`Terrain.dll:0x10057490` → `0x10056da0`) calls slot 1 of the agent it was made
  with (`+0x34`, set at `0x10056064`), whose destructor (`AniMesh.dll:0x100011b0`) begins with
  its children: `0x100174a0` walks the list `AttachChild` fills (`+0x10`, its count at `+0x14`)
  from the last and calls `DeleteGameObject` on each, at once and whatever it is. So a unit on
  a deleted building goes without dying: no kill, no explosion. Dying is another matter, as a
  destroyed building stays in the world
  ([26-damage](../../26-damage/evidence/life.md#hit-points)). When a building is deleted, and
  who can still be on it, is in
  [32-builder](../../32-builder/evidence.md#upgrading-a-building).

## Holding the body on the ground

Status: *read*, and *measured*.

After the search the ground contact moves the body, through
`0x10015d60` (`0x1001b446`), by a lift **straight up**:

- **State bit `0x4` clear** — flyers, and any state without contact points:
  the lift is (ground z − centre z) + r when the ground point lies less than r
  below the centre, and 0 otherwise (`0x1001b3c3`). The sphere is pushed out
  of the ground and never pulled down: **such a machine does not fall**.
- **State bit `0x4` set, with contact points:** the lift is the largest
  (ground z − contact z) over the contacts with flag 1 (`0x1001b000`), and the
  body **falls**. Each tick it tries a fall of (v − g dt ÷ 2) dt, with g the
  world's gravity (`IWorld` slot 4, 10.0) and v a fall speed at body `+0xac`
  that loses g dt (`0x10015d91`). If the fall stays above the lift it is
  taken; otherwise the body rises or sinks by the lift.
- Whenever the lift is taken, in either case, v returns to 0 and the averaged
  normal — the sphere's and each flag-1 contact's, over **their count plus
  one** (`0x1001b0ea`) — becomes the body's ground normal `+0x194`
  (`0x10015e47`), which the slope brake reads and the righting stands the hull
  toward ([The hull leans](speed.md#the-hull-leans-and-rights-itself)).
- **With more than two contact points it is not the average** (*read*
  2026-12-13, `0x1001b11a`–`0x1001b3b3`). The contact works out two polygons'
  normals edge by edge, of the contact points in their order and of their ground
  points, makes each a unit vector on the average's side, and leaves **the hull's
  own up + the ground's normal − the contacts'**, made unit. The hull's up is the
  third column of the body's matrix (control `+0x2ec`, `+0x2fc`, `+0x30c`). So a
  four-wheeled chassis rights itself by the angle between the plane of its wheels
  and the plane of the ground under them, and the faces' own normals choose only a
  side; a hero, on two feet, keeps the average. The files bear it out
  (*measured*): the eight chassis of `bases.rlb` with more than two contact points
  list them in a ring round the hull, one order in all 127 of their states that
  have any, so the polygon has an area; left then right, axle by axle, would have
  none.
- **Whether the fall is tried at all** is a fifth argument the pass works out:
  the number of flag-1 contacts it walked, above 0 (`0x1001b401`). With bit
  `0x4` set but no flag-1 contact the lift vector the loop fills is left at
  (0, 0, 0) (`0x1001ab5d`) and nothing moves.
- The move shifts the body's three matrices (`+0xb0`, `+0xf0`, `+0x130`) and
  notifies the object (`0x10015f0f`). The velocity is not touched.
- **The whole move is skipped** while the machine's byte `+0x618` is set
  (`0x1001b3f7`), which is control message 7's
  ([13-control](../../13-control/README.md#what-isnt-known)).

**A sphere with no face under it is lifted by its whole radius** (*read*). The
search's failure path does not leave the ground point empty: it copies the
**centre** into `+0x70` and the constant (0, 0, 1) at `0x10046428`
(`0x1001bfa0`) into the normal (`0x1001a862`–`0x1001a8a4`). So with bit `0x4`
clear the gap (ground z − centre z) is 0, which is above −r, and the lift is
**r**, every frame, for as long as the search finds nothing. A contact point
with no face under it is handled the same way (`0x1001af72`) and so lifts by 0,
and its default normal joins the average like any other.

**When it runs, and with what dt** (*read*). The pass is message `0x1c`, slot
24 of the control system (`0x10007d03`), and its only caller is
`0x1000cb80` → `0x1001a450` at `0x1000cb98`, for an agent of kind 4. So it runs
**once a frame**, after the machine tick, the collision pass and the push that
ends it ([Where it falls in a frame](collision.md#where-it-falls-in-a-frame)). Its dt
is the frame's: the machine tick keeps the milliseconds since its
last at `+0xe8` (`0x1000bcfd`–`0x1000bd03`), and the fall reads that × 0.001
(`0x1001b41b`, the float at `0x1003c018`). It is not the state step's length,
and a frame in which no state step falls due still runs the contact.

**Which pose the contact points are read at** (*read*). The run-time pass does
**not** pose the object: no slot-25 call is made anywhere in it (every virtual
call in `0x1001a450` enumerated). It asks each point's position and axis
through the node the point sits on, at whatever pose the mesh currently holds
(`0x1001b4f0` mode 2 → interface `0x20` slot 4, the node's matrix). And the
machine tick has just set that pose: after its state-step loop it plays the
mesh at the frame's own time, for an agent of kind 4 (`0x1000c728`–`0x1000c737`,
`0x100059a0` with `+0xe4`). **So the contacts are placed at the frame's
interpolated pose, phase s of the step being played** — not at the step's last
frames. Only the once-per-state pass poses at the state's **end**, and it does
so to work `CONTACT_PLACE` out
([A walker's feet](#a-walkers-feet-lie-flat-where-the-animation-lays-them)),
not to place anything.

*Measured:* bit `0x4` is set on exactly the 961 states of the controllers
that declare contact points — the walkers, wheeled and tracked chassis, the
hero, three animals, the trees and stones — and on no other. So everything
with legs, wheels or tracks falls under gravity 10, and every flyer holds its
height. A mode-0 or mode-2 machine falls exactly when its state has contact
points.

### A contact's up pass reaches the node sphere's radius

Status: *read*, and *measured*.

**The bound is r₂** (*read*). The contact loop (`Control.dll:0x1001abcc` on)
runs each contact's up query (axis and direction 6) first and takes its face
when the normal's z is above 0.173648 and **the face's z less the contact's z
is below the word at the frame's `+0xc8`** (`0x1001ae08`–`0x1001ae1e`); only
then the down query (10). That word is r₂: `0x1001acac` reads the node
sphere's radius out of interface `0x20` slot 3's answer at the frame's `+0xa4`
— the same answer, held to 7.5 under 20 on a robot, that the body
sphere's search bounds its up pass by (`0x1001a51b`–`0x1001a58a`) — and
`0x1001acb8` writes it into `+0xc8`. The two registers the function saves at
`0x1001a5a5` and restores at `0x1001b3bc` stand between the frame and every
offset after them, so `+0xc8` is the word after the vector `0x1001aba7`
builds at `+0xbc` from control `+0x2ec`, `+0x2fc` and `+0x30c`, the hull's up
(*read* 2026-12-13: the third column of the body's matrix at control
`+0x2e4`). The compare reads that word
alone.

**Why it matters** (*measured*).

The lift is the largest rise over the flag-1 contacts, **whatever its height**,
and a contact's own search takes the face above it before the one below when
that face is within its bound. Give that bound the agent sphere's r and a
machine nosing over the lip of a ramp is hoisted back up it: its leading
contacts find the ramp below, its trailing ones still stand under the floor
they have just left, and the **max** takes the floor.

*Measured* on C02 Mission 03, an SWW-X Warrior (chassis `R_L_03`, r 3.215,
r₂ 2.592) the player drives into the Large Factory, one metre past its door:

| contact z | its ground | rise |
|---:|---:|---:|
| 46.43 | 49.34 | **+2.91** |
| 46.43 | 49.11 | +2.68 |
| 46.43 | 43.63 | −2.80 |
| 46.43 | 43.63 | −2.80 |

The body sphere's own search finds the ramp at 42.93, 4.5 below it. The lift
takes +2.91, the ground contact carries the machine back up into the structure
over the ramp, and the collision pass — whose segment test puts a move that
runs against a face back at its start — undoes the whole move. The next tick
does the same. At its full 17.9 m/s the machine does not move a millimetre
again.

At r₂ the two rises of +2.91 and +2.68 both exceed the bound, those contacts
fall through to the face below, and the machine drives down to the pod. r₂ is
the **smaller** on 113 of the 148 unit models the campaign places.

**The bound is the search's alone** (*read* 2026-12-13). A contact that holds a
face walks from it and asks nothing above or below
([step 2](#step-2-keep-the-face)), so the up pass decides
only where the walk has given out: on a floor's last edge, at a node's border, on
the first frame.

*Measured*, the cost: over 18 captures on that mission, every small chassis
against every enemy building, **15** are taken with the bound at r and **14**
with it at r₂ — the Large Factory 5 s faster for a wheeled bot and 15 s faster
for a walker, and the Small Bunker lost for a walker, which stalls 34 m short
of its pod with no lift over 0.5 and no segment stop anywhere near it, so by
something other than this.

**What kept it out is the sphere the pair pushes out** (*measured* 2026-10-01, on
openparkan's engine, each walker sent from 60 m north of C02 M03's Small Bunker
`l_bunk1` with its guns off). Pushed out as their agent spheres, 3.45, the
placed designs `21swlk1` and `22swlk1` never take the bunker — the first ends
37.8 m from the pod and the second 94.6 — and the SSW-X walker takes it in
24 s. Pushed out as their node spheres, 2.22
([Who takes part](collision.md#who-takes-part)), all three
take it: `21swlk1` in 61 s, `22swlk1` in 14 and the SSW-X in 15.

### Gravity

Status: *read*, and *measured*.

`CWorld` sets gravity to **10.0** at `+0xc` when it is built
(`Terrain.dll:0x10024c1a`); slot 4 returns it and slot 5 sets it. Only a
mode-3 controller uses it: the velocity integrator adds −g along world z,
turned into the machine's frame (`0x10015879`). The six mode-3 controllers are
the four `bf_*_01` rounds in `weapon.rlb` and the two hero targets `r_h_01`
and `r_h_03`. **Modes 0 and 2 — every other machine, the hero `r_h_02`
included — have no gravity term in the integrator.** Gravity reaches them
through the ground contact instead: a state with contact points falls at the
same 10.0 until a contact lands
([Holding the body on the ground](#holding-the-body-on-the-ground)).

**Nothing changes the 10.0** — *read*, as a search.

- **Who holds a world.** Terrain.dll's `GetWorld` is imported by
  `Control.dll`, `World3D.dll`, `iron3d.dll`, `AniMesh.dll`, `ai.dll`,
  `Effect.dll`, `ArealMap.dll` and `Behavior.dll`. `Behavior.dll` never
  calls its import.
- **The calls on it.** Where a module keeps the result, the calls through it
  were followed: `World3D.dll` only releases it, `ai.dll` calls slot 8, and
  `Control.dll`'s calls through a field at `+0x44` reach slots 3, 4 and 6 to
  11, never 5.
- **Slot 5.** It takes the world and a pointer to one float, and pops 8
  (`Terrain.dll:0x10026b00`). Every indirect call at `+0x14` with exactly two
  pushes was listed across all 16 modules: 117 sites. None is on a world
  pointer. The same scan at `+0x10` returns the one known gravity read,
  `Control.dll:0x10015887`, which is the control.

### Jumping

Status: *read*.

There is none. `CanJump` is bound from `chas_wlk.var` into `MBehaviour`
`+0x7d0` (`Behavior.dll:0x100176bf`) and never read: of the 27 calls to the
profile getter (`0x10014670`), the fields read after them are `CanFly` (+0xc)
and `WalkChassis` (+0x18), never +0x10, and nothing else addresses the
profile. No `MCMD_` command jumps, and iron3d's only `jump` is a camera-path
edge type.

## Feet and wheels

### A contact point sits on one node and dies with another

Status: *measured*.

The contact names a control point, and the point's first triple carries **two**
node numbers ([07-objects](../../07-objects/evidence/files.md#ctpt--control-points)): the second
slot is the node the point **sits on**, the third the node it **dies with**,
which is what the state's `0x100` and `0x200` conditions test and what
[13-control](../../13-control/evidence.md#section-1s-conditions-are-contacts)
means by "the node is its third slot". The third slot is a damage reference,
not a frame. Placing the point in it is wrong wherever the two differ.

*Measured* over the campaign's 15 chassis, they differ on 8:

- **The walkers** — `A_L_04`, `A_L_05`, `R_L_01`, `R_M_01`, `R_B_01`, `A_L_01`,
  `R_B_05` — name the same node twice, so the foot rides its own leg either
  way.
- **`R_T_01` and `R_M_03`** name a node and one below it: `leg_fl` sits on 14
  and dies with 16, `weel_fr` sits on 3 and dies with 5.
- **Every other wheeled chassis** — `R_B_03`, `R_B_04`, `R_L_03`, `R_L_04`,
  `R_B_06` — authors its `weel_*` points on **node 0, the body**, and names the
  wheel in the third slot. That is docs/07's "a wheel's contact point rides on
  the body and dies with the wheel", read exactly.

So a wheel's contact is authored in the model's own frame, at the tyre's
contact patch. `R_B_03`'s `weel_fr` is at (3.02, 3.22, −2.80): its x and y are
the front-right wheel node's own translation, (3.02, 3.19), and its z sits
0.04 above the model's lowest vertex, −2.84. Taken that way every wheeled
chassis's lowest contact lands within 0.03 of its tyres, and the bot sits on
the ground.

Posed in the wheel's frame instead, the same point lands at (6.24, 0.17,
−5.05) — outside a hull 8.02 wide, and 2.23 under the tyres. Since the lift
plants the contacts, the bot then rides 2.23 clear of the ground, about three
quarters of its own 3.10 wheel, and visibly hovers. The mistake is easy to make and hard to see, because it is
invisible on the walkers and on anything with four small wheels.

**What is left is terrain.** The lift is the **largest** rise over the flag-1
contacts, so a unit is held at the highest ground under any one wheel and the
rest of it hangs. That is a real gap and the game has it: measured across the
campaign, `R_B_03` rides up to 0.67 clear where the ground under its six
wheels is broken, and `R_B_01` up to 0.98.

### A walker's feet lie flat where the animation lays them

Status: *read*, and *measured*.

A contact's flag `0x2`, `CONTACT_PLACE`, lays the node the contact carries
along the ground under it. Twelve contacts in the game are authored with it,
the tracked chassis's belts
([28-chassis](../../28-chassis/evidence.md#the-belt-lies-along-the-ground)).
**Flag `0x20` asks for the same flag to be worked out from the state's own
pose**, and 2410 of the install's 2634 contacts carry it.

**When it is worked out** (*read* 2026-12-13). **Once, as the machine
is attached**, for every state at a time, and not as each state is taken. The
attach, message 4, copies the first state's section-1 record into the current-state
slot `+0x100` and then runs one pass (`0x10019df0`, from `0x10007b99` and
`0x10031982`), whose outer loop goes over the machine's states (the count `+0x388`,
the records at `+0x39c`, `0x1001a0b7`–`0x1001a0ed`) — the pass that also measures
each state's stride. For each it poses the
object at the state's end, `IAnimation` slot 25 with 1.0 and 1.0
(`0x1001a1fd`), and for each contact asks slot 4 for the point's position and
its **own vector**, both through the node the point sits on
(`0x1001b4f0`). Then, per contact (`0x1001a311`–`0x1001a370`):

- `0x1000`, `CONTACT_PLANTED`, is set where the point's height there is within
  0.1 of the height the live record holds (`0x1003c03c`, `0x1001a328`);
- `0x10` sets `0x1` to match that and clears it otherwise (`0x1001a314`);
- **`0x20` sets `0x2` where the vector's z is above 0 and 1 − z is below 0.05
  (`0x1003c038`, `0x1001a364`), and clears it otherwise** (`0x1001a36d`).

The vector is the posed axis in the model's frame, so the test is *this
contact's own up, within about 18° of the model's up*. It is unnormalised, and
every shipped control point's vector is unit length (2410 of 2410, *measured*),
so the comparison against 1 is a cosine.

**Who asks, and what the answer is** (*measured*, over every `.ctl` in the
install):

| controller | contacts with `0x20` | of them, placed |
|---|---:|---:|
| `a_a_l4`, `a_a_l5` (animals) | 484 each | 484 each |
| `r_b_01` | 364 | 364 |
| `a_a_l1` (an animal) | 218 | 114 |
| `r_h_02` (the hero) | 210 | 190 |
| `r_l_01` | 210 | 173 |
| `r_b_05` | 180 | 180 |
| `r_t_01` (the Tiny Spider) | 162 | 148 |
| `r_m_01` | 96 | 78 |
| `r_h_01`, `r_h_03` | 1 each | 1 each |
| **total** | **2410** | **2217** |

- **Every one of them is a foot** — `LeftFoot`, `RightFoot`, `foot_fl`,
  `leg_fl` — on the eight walking chassis that declare contacts and the three
  animals. Their flags are `0x21`, `0x25` and `0x125`: support, `0x20`, and the
  fallback and intact conditions. **No wheeled or tracked contact carries it**,
  and none of the 2410 is authored with `0x2`.
- **No shipped contact carries `0x10`**: 0 of 2634. A walker's support flag is
  authored, not derived.
- So **2229 contacts in the game lay their node along the ground** — the twelve
  belts, authored so, and 2217 feet, worked out.

**What it looks like.** A walker's foot node is turned onto the patch of ground
under it and put back where it stood, so the foot conforms to the slope and the
leg above it does not move. The states it is withheld from are the ones whose
last frame has the foot on its side: 20 of the hero's 210, 37 of `r_l_01`'s
210. The Large Walking Chs and `r_b_05` keep their feet flat throughout and
place in every state.

The engine does it in `place_by_pose`, once per state as the controller loads,
since the answer depends on nothing but the state; `Feet::stands_up` is the
test and `Walker::lay_belts` the turn, the same path the belts take.

## A flyer's height

Status: *read*, and *measured*.

**Only the command's z climbs or sinks a flyer** (*read*).

- **The key.** R and F set the command's z to 1 and −1, and letting go sets
  0 ([39-boarding](../../39-boarding/evidence.md#driving)).
- **The speed.** The velocity integrator moves the vertical velocity toward
  command z × the live top z by at most the live acceleration z × dt, as it
  does on every axis
  ([Speed is a target](speed.md#speed-is-a-target-approached-at-a-fixed-acceleration)).
- **The frame.** `0x10014610` holds the velocity to the live top speed. It
  then turns the velocity by the matrix at body `+0xf0` (`0x10014726`, through
  `g_FastProc` `+0x1c`): the hull's own attitude, which the spin integrator
  builds from its quaternion (`+0x58`, `0x10014dfb`–`0x10014e43`).
- **What the frame leaves out.**
  - *The turret's pitch.* The turret is a component, and its target goes to
    its own channels. Of the triple, the component setter passes only the
    change in x to the body (`0x1002ec23`,
    [30-turrets](../../30-turrets/evidence.md#the-hull-follows-the-turret)).
  - *The lean.* It is a rotation of its own (`+0x90`), which the body as it is posed takes and this
    frame does not ([The hull leans](speed.md#the-hull-leans-and-rights-itself)). It tells on a
    flyer the AI drives, whose velocity is written in the posed frame
    ([The lean steers](speed.md#the-lean-steers-a-driven-machine)).
- **The hull stays level.** Every flyer state sets the righting bits `0xC0`
  (*measured*,
  [The hull leans](speed.md#the-hull-leans-and-rights-itself)), which zero the spin about x and y (`0x10014af9`) and
  right the hull toward world up. So a flyer's velocity frame turns only about
  z (*derived*): W flies level along the hull, and the height changes only
  with R and F.

**Nothing holds a height above the ground** (*read*). A flyer's states have no
contact points, so the ground contact only lifts it out of the ground and
never pulls it down
([Holding the body on the ground](#holding-the-body-on-the-ground)). Flying into
rising ground raises it, and it stays up when the ground falls away again
(*derived*, and *seen* below). **The ceiling** is the world's box: a flyer more
than 20 above its top is pushed back ([The map edge](#the-map-edge)). A
flyer the AI drives holds the heights its walk points are given, 15 m over the
ground and 115 over a building, a tree or a stone, except that a follower flies
at its leader's height + 5 ([A flyer's walk
points](driving.md#a-flyers-walk-points)).

**What a player sees, then** (*measured* on openparkan's engine, which follows
these reads). Turret pitch reaches nothing that moves the body, and the eye
does not ride the pitch.

- **The pitch.** Over a full sweep of the pitch channel, the body's height
  and the eye's height stay within 0.01 m on the L-2f (hung `e_tur_bb_01`),
  on Mission 04's helicopter (hung `e_tur_tb_01`) and on its HQ (upright
  `e_tur_bt_04`).
- **No other path.** The only mouse-Y row in `m2.tbl` is the turret's
  `ANGLE_Y` (*measured*).
- **The ground does move a low flyer.** Mission 04's helicopter, boarded
  where it stands, holds 3 m over the valley floor. Held on W for 12 s
  toward the west slope, it rides 57 m up at its sphere's bottom, its eye
  0.9 m or more over the ground (0.4 m under it on the chassis's own sphere).
  It keeps that height where the ground falls away. The run is the same with
  the sight pitched down or up.
- **So** a player skimming the ground sees the altitude figure climb as the
  terrain rises, and never fall back without F (*derived*, and *seen* in the
  game, below).

**The recordings show all of it** (*seen* 2026-12-13, the panel's altitude and
speed figures read twice a second). Two players fly an L-2f:

| | keys | altitude | speed |
|---|---|---|---:|
| *The Constructor*, 251.0–254.5 s | W | 17 | 48 |
| 255.5–275.0 | W, R | 21 to 150, 6.62 m a second | 54 |
| 275.5–304.5 | W | **154 throughout** | 48 |
| 305.0–318.5 | W, F | 153 to 64 | 54 |
| 319.0–321.0 | W | **63 throughout** | 48 |
| 328.5 | F | 16, and 3.3 less each half second | 24 |
| Part 3 of the let's play, 17:30.0–17:34.5 | W | 148, then 168, 172, 175, 178, 180, **182** | 77 |
| 17:34.5–17:36.0 | W | 182 | 77 |
| 17:36.5–17:37.0 | W, R | 183, 188 | 78, 85 |
| 19:08.0–19:11.0 | W, R | 62, 67, 72, **83, 93, 100**, 105 | 85 |
| 19:21.5–19:22.5 | none | 76, **78**, 78 | 77, 39, 0 |

- **The sight's pitch moves neither figure.** At 154 the first player looks down
  the ridge, up and down again and fires for 29 s; at 63 the sight goes from the
  horizon at 319.0 s to the Outpost's foot at 320.0. As the bot is taken, its
  sight swings from 35° down to level, 249.5–251.0 s, at 17.
- **The speed figure says who climbs.** It is the length of the velocity, so a
  climb on R shows in it, 54 for 48 and 85 for 77. At 17:32.0–17:34.5 the bot
  crosses a ridge and goes up 14 m at 77: nothing of its own lifts it, and the
  ground does. On R over a steep slope it goes up 11 m in half a second at
  19:09.0, twice its own 5.3.
- **And it stays up**: 182 holds as the ridge falls away under it.

*Measured* against them on openparkan's engine: the design the first player
accepted (59 / 6 t, 48 kph in the designer's box) reads 48 level, 54 climbing at
6.61 m a second and 24 sinking on F alone at the same; and Mission 04's
helicopter, flown up the valley's side three times by one input but for the mouse's
Y, has one height in every frame of the three, rises only in frames whose ground
holds its sphere up, and never comes down. A window shows a steady altitude figure
through any sweep of the sight, and one that climbs at the level speed figure only
where the ground comes up under the bot.

**The nine flying chassis' climb**, authored (*measured*, `bases.rlb`).
Acceleration is live, twice the file's; the live top speed can only be lower
than authored:

| chassis | top vertical m/s | vertical accel m/s² | to full climb |
|---|---:|---:|---:|
| Tiny Helicopter T-2 `r_t_02` | 35 | 30 | 1.17 s |
| Small Flying `r_l_02`, `r_l_06` | 20 | 30 | 0.67 s |
| Small Flying `r_l_05` | 35 | 50 | 0.70 s |
| Small Flying `r_l_07` | 15 | 30 | 0.50 s |
| Medium Flying M-2f `r_m_02` | 20 | 30 | 0.67 s |
| Large Flying L-2f `r_b_02` | 15 | 20 | 0.75 s |
| Large Flying `r_b_07` | 15 | 30 | 0.50 s |
| Large Flying `r_b_08` | 6 | 4 | 1.50 s |

## Standing on a bridge

Status: *read*, and *measured*.

A bridge is a building (`Type` `0x80001000`), so its level-0 faces answer
the ground search as the landscape's do
([Finding the ground](#finding-the-ground)). A machine walks onto the
deck when the deck face is the nearest walkable face under its sphere, or a
walkable face above the centre by less than r₂. From then on the hero is the
bridge's child, until a landscape face is nearer again.

*Measured* on Mission 01. Its two `m_bridge.dat` halves (objects 23 and 24,
mesh `fr_m_brige`) are placed turned π apart. Each has 230 level-0 faces, 130
of them with a world normal z above 0.173648:

| along a half, from its land end | deck z | ground |
|---|---:|---|
| the end, 36 m out from the half's origin | 0.32 | dry bank at 0.00 |
| the half's origin | 9.39 | dry bank at 0.00 |
| 24 m past the origin, and on to where the halves meet | 11.52 | falls away to a dry bed 28.7 below the bank, under water at −1.73 |

- **The deck meets the bank.** It starts 0.32 above the dry ground and climbs
  11.2 over 56 m, a slope near 11°, well inside the 80° limit.
- **The halves meet level.** Object 23's deck and object 24's both stand at
  11.52 where they meet, near y 683.
- **Without the deck there is no crossing.** The only ground between the banks
  is the water at −1.73 over a bed that falls to −28.7.

### The cap where two halves meet

Status: *measured*, and *read*.

Every bridge is placed this way. Across all 29 missions there are **9 bridge
pairs**, and on all nine the second half stands π from the first, straight on
along the span, and exactly **twice the deck's length** away — so the two decks
**abut**, to within a unit (`placement: a bridge's two halves meet`).

That means each half's far end stands square in the way of anything crossing.
All four `fortif.rlb` bridge meshes carry a cap there: **six** level-0 faces at
the deck's own far end, every one of them facing the model's +y. Three of the
four flag those six faces **4**, the bit a round passes and the collision's own
segment query passes too. The fourth, `fr_e_brige` — C02 Mission 04's *Enh
Bridge BS-52/30* — flags them **`0x20`**, which is the bit its additive
`B_A_BRIGE` material carries throughout the mesh: its deck is flagged `34`,
floor and energy at once. A round passes both, the round query's triangle mask
being `0x24` ([07-objects](../../07-objects/evidence/meshes.md#stream-7-is-the-per-face-record)).

**Nothing drops the face, and nothing has to.** A mover's pair with a building
takes a triangle mask of 4 (`0x1001dbad` for the segment, `0x1001dbce` for the
push-out, [How the push is worked out](collision.md#how-the-push-is-worked-out)), and a cap flagged `0x20`
is a wall to it. But a mover is never paired with the half whose cap faces it, and
that alone carries it over: the cap does not lie under what the pair pushes out.

- **A machine on the ground reaches down past the cap's top** (*measured* 2026-12-30). On
  `fr_e_brige` the six faces reach from z 7.54 up to the deck's own 8.14, and stand over it only as
  the two kerbs, 0.18 from 7.92 out from the middle and 0.90 from 11.88 out. The pair
  pushes out a unit's **node sphere** ([Who takes part](collision.md#who-takes-part)). Its centre is held an
  agent sphere's radius over the ground only while the state's bit `0x4` is clear, a flyer's
  (`0x1001b3bd`, `0x1001b3c3`). A machine with contact points stands on those: its lift is their largest gap
  to the ground, and no radius enters it (`0x1001b000`,
  [Holding the body](#holding-the-body-on-the-ground)). From the files, the machines C02 Mission 04
  places, each in its first state, level:

  | | the pair's radius | its centre over the lowest contact | against the deck |
  |---|---:|---:|---|
  | the hero, `hero24.dat` | 1.59 | 1.39 | 0.20 under it |
  | the small wheeled warrior, `24swele1.dat` | 2.46 | 1.09 | 1.38 under it, past the cap's foot |
  | its ten other machines on the ground | 2.20 to 4.38 | 1.38 to 2.49 | 0.66 to 2.91 under it |
  | the small flyer, `24sflye1.dat` | 2.35 | 2.58, its agent sphere's radius, at the lowest | 0.23 clear of it |

  Paired with the half ahead, then, the hero would meet its cap's top edge from 0.77 m short of the join
  and the warrior from 2.21. By the rules of the push as read, it would send the hero back by 0.15 m a pass
  at most, so that at his full 14 m/s he would get over below some 90 frames a second and not above,
  and the warrior by up to 1.34, which holds it at any rate over some 15 (*derived*). Neither
  one's centre is low enough for the segment to meet the cap.
- **On a half, a mover is that half's alone.** The face under its centre makes it
  the half's child ([step 7](#step-7-placement)),
  and its collision object leaves the world's manager for the half's own
  ([Walking into a building](buildings.md#walking-into-a-building)). The
  world's pass pairs its own members, and it is such a pair that lists a mover
  as a building's visitor; a pair of the two halves has no contact record on
  either side and is dropped (`0x1001c1e9`–`0x1001c1f5`). So the far half's pass
  never holds a mover that stands on the near one
  ([Who takes part](collision.md#who-takes-part)).
- **Its own half's cap faces away.** The cap looks down the span, +y, and the
  mover comes at it from behind. The segment stop wants a move against the
  normal (`0x1001dd42`) and the push-out passes over a face whose plane lies
  behind the centre (`AniMesh.dll:0x1000e900`).
- **By the time it is the far half's, that cap is behind it.** The held face is
  the one under the centre, so the mover changes hands as its centre crosses
  the join, where the far half's cap stands, facing back the way it came. For the rest of the frame in
  which it crosses it is still the near half's, and in front of that half's cap, which can only push it on
  its way (*derived*: the ground contact, which hands it over, comes after the pass).
- **Neither word could have hidden it** (*measured*). The cap's batch word is
  `0x100`, with no 8 for the batch mask to take (`0x1001db25`), and all three of
  the pair's filters carry 0 in both node words (`0x1001db53`–`0x1001db5d`,
  `0x1001db84`–`0x1001db98`, `0x1001dbea`–`0x1001dbf3`), so the node's own
  `0x0010` is not asked.

**What would make it a wall** (*measured* 2026-10-10 on openparkan's engine of that day, the hero walked
up C02 Mission 04's bridge with the cap a wall to it). That engine stood him on his agent sphere,
with the centre of either sphere 2.18 up:

| the sphere the pair pushes out | the hero is paired with | |
|---|---|---|
| the agent's, 2.18, which rests on the deck | every building its sphere meets | stops 183.8 m along, 1.7 short of the join |
| the agent's | the half it stands on | crosses |
| the node sphere, 1.59, as read | every building its sphere meets | crosses |
| the node sphere | the half it stands on | crosses |

So the table shows what the pairing does for a sphere that rests on the deck, and that a sphere held
clear of the deck passes the cap. It does **not** show what the node sphere does where it really
stands, 1.39 up, paired with every building: the third row is not the game's, and it has not been
measured again. The fourth is the read whole, and holds on the engine of 2026-12-30, which stands him on his
feet: he is over the join 13.7 s in and goes on to the far bank
(`c02_m04s_energy_bridge_halves_meet_and_the_hero_walks_over_the_join`). All four bridges cross as read, by the
pairing, and the three that flag their cap 4 need the flag for nothing a mover does.

## Trees, stones, dummies and buoys

### A tree or a stone is set down once

Status: *read*, *measured* and *seen*.

The control tick sends a tree or a stone, agent kind 10, past its states (`0x1000c294`), so the
[ground contact](#holding-the-body-on-the-ground) never holds one. **Its attach sets it down instead**: at the end of message 4
with a non-zero argument, after the load group has run (`Control.dll:0x10031997`), kind 10 alone goes
to `0x10018800` (`0x100319a5`–`0x100319ad`), the routine that also places an object with no parent
([39-boarding](../../39-boarding/)).

1. **Each contact point of its first state looks for the ground** as a machine's does (`0x100195a0`:
   the face over it less than the node sphere's radius up, else the face below).
2. **The righting bits choose the rest.** With `0xC0` it moves along the world's up by the mean
   height of the ground over its contacts (`0x100189d6`–`0x10018b1e`). With `0x30` it measures those
   heights along its own up, moves by their mean (`0x10018edf`–`0x10018f3a`), and **turns about the
   contacts' middle until it stands along the ground**: on one contact until its up is the normal of
   the face under it (`0x100190ae`, `0x100191ac`–`0x10019270`), on three or more by the mean of the
   turns that would each bring one contact to its ground (`0x10018f52`–`0x10019058`).
3. A turn under 0.01 rad is left out (`0x100192f4`). The rest is made a matrix by `g_FastProc`'s
   `+0x38`, the transpose of the right-handed one (`Ngi32.dll:0x10017e60`), so the axis *normal × up*
   takes the up to the normal. A normalise of the zero vector that one contact gives is 0 in every
   build of that slot, so one contact's lean is never lost.
4. The object is handed the result (`IGameObject` slot 7, `0x100194e7`), and its effects, whose frames
   are kept in the node's space, go with it.

The parent files it first, as the file places it (`World3D.dll:0x10008473`), so **the areals are cut
from the file's place** ([A tree or a stone cuts the areals](routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on))
and what is drawn, struck and lit is the one set down.

*Measured*, over the 401 trees and stones of the 29 missions: 250 aim at up and 151 at the ground.
**The files already hold them set down**: from the 25th percentile to the 95th their origins move up
or down by under 1 mm, a stone of *The Last Gate*'s the most, 3.98 m. What is worked out at the load is the
lean, which no file carries, every one of them being turned about z alone: **123 lean past half a
degree** and 19 past 10°, a stone on *The Iron Monster*'s cliff the most, 65.7°. 78 of the 80 controllers have one contact, one has three and
one four. No tree or stone has two, for which the routine has a third rule (`0x100190cb`).

*Seen*, on *Ballen's Crossing*'s briefing ("Let's Play - Parkan: Iron Strategy, Part 3", UfyUzq8k2kY,
598.5 to 601.5 s): the great stone at the left of the first shot, `s_stone_07` at (1142, 358), leans
over to the right, its lit top edge falling to the ground at the right. Set along its slope, 27.7°,
openparkan draws it so; *the control*, upright as the file has it, shows a wall with a level foot.
And the direction, on the burning crater behind the ridge of *Interception*'s briefing, 12.5°: its
flame shows over the crest by 4.5 px as read, by 2 upright and by 1 leaning the other way, against the
recording's 10 ([11-effects](../../11-effects/README.md#what-isnt-known) has what is left of that).

The `0xC0` branch makes its axis of *hull's up × world's up*, the other way about from the ground
branch's, and puts it through the same matrix, so on a hull that already leans it would turn it further
over (*derived*). No tree or stone does when it is set down. What it makes of an object with no parent
that leans is not followed.

### A target dummy stands on the foot of its pole

**The target dummies drop, or rise, onto the one contact of their pole** (*read*, *measured* and
*seen* 2026-12-23). `l_targ` and `M_targ` are robots by their Type and the only two of the 374 with no
turret ([33-units.md](../../33-units.md#how-a-unit-is-put-together)). Their controllers `r_h_01` and `r_h_03` hold
one state, flags `0x7`, with bit `0x4`, and one contact, `LeftFoot`, flags `0x125`, which bears the body.
It lies 2.80 m under the small one's origin and 13.87 m under the big one's. *Line of Fire* places the
three small ones 6.0 m over the ground and the two big ones 8.5 m, so the small ones drop 3.20 m and the
big ones are lifted 5.37 m, inside the 7.5 m a contact's up pass reaches. Each pole then ends a little way
into the ground, 0.37 m and 1.26 m.

- *Seen* in training mission 1 ("training mission 1  line of fire", 9wNogdbFvec), against openparkan drawn
  from the hero's place. At 147.7 s, from (925, 491.9), the small one on the skyline stands on the ridge
  line, and the one shot at stands with its head against the hill. At 126 s, from about (614, 484), found
  by the columns of three dummies to 0.4 px, both big ones stand clear of the ridge, the left one's pole in
  view beneath its board. Left where the file puts them, the small ones hang over the ridge by the length
  of their pole and the big ones are sunk in it to the board: the control.
- openparkan gives them a body and the ground contact like any other robot, though they have no turret, and
  what shots, blasts, locks and radars find goes with them.

### What a buoy does to a walker

Status: *read*, *measured*, and not established.

The five buoys on Mission 01 — objects 25, 26, 27, 29 and 30 — are `s_tree_29`,
kind 2 at scale 1 (*measured*). Its model `s_tree_0_29` has 178 level-0
triangles at two dozen slopes. 36 are vertical, and 12 face out and up at
normal z 0.49, a horizontal part h of about 0.87. That the 0.49 faces are the
ones a walker meets head-on is *derived* from the creep measured below, which
matches that h.

**What the read steps do at it** (*read*):

- **No handler of its own.** The collision object's constructor
  (`0x1001f290`) zeroes the handler at `+0x40` (`0x1001f2c6`), and the attach
  fills it only for an object that is a collision manager itself, which is a
  building's agent alone ([Who takes part](collision.md#who-takes-part)). So the
  pair takes the default path, `0x1001d630` → `0x1001daf0`.
- **The face stop is a point's segment.** Step 1's query goes through A's
  `+0x38` slot 6, `AniMesh.dll:0x10013ef0`, with two points and no radius
  (`0x1001dd24`). It stops B only when B's **centre** would cross a face.
- **The small-face stop needs class 3 or 4.** `0x1000cee0` gives a unit its
  class from the third letter of a name (`Behavior.dll:0x1000cfb1`), its root
  component's member name. `tut1_p` gives `t`, 1, and `r_h_02` gives `h`,
  2, so the hero is 2 at most.
- **The push-out is flattened.** Step 3 pushes B's sphere out along each face
  from the face's closest point. The machine then drops the push's z and scales
  x and y back up to its length, at most ×4 (`0x1000ca44`), and keeps its
  velocity.

**So a sloped face gives way** (*derived*). A walker moves a step s straight
into a face whose normal has horizontal part h. The sphere sinks s × h into the
face's plane, and the push out has that length. Flattened, all of that length
points back along the face's horizontal normal. The walker is left s × (1 − h)
inside the face. A vertical face (h = 1) stops it dead. The buoy's cone
(h ≈ 0.87) lets it creep 13% of every step, and any glancing contact adds a
sideways part that slides it round. The centre meets a face, and step 1 stops
it, only after about 1.59 ÷ 0.06 ≈ 27 such steps, 1.59 being the hero's node
sphere, which is what the pair pushes out.

**On openparkan's engine**, which follows the steps above (*measured*): the hero
walked head-on into buoy 26 moves in 0.06 for each 0.46 step. A sideways push
of about 0.05 a step grows until it slides past. Walked at each of the five,
it comes within 2.7 to 2.9 of the buoy's axis, the cone reaching 1.94.

**Not established.** No read step stops a class-2 walker at a small sloped
object. Whether the original game lets the hero through a buoy has not been
seen here. What could stop it, unconfirmed: a stop that tests the swept sphere
rather than the centre's segment.

## The map edge

Status: *read*.

A moving object that is not a round is kept inside the world's box
(`0x1001e650`, from `IWorld` slot 10's box query at `0x1001e664`):

- **hard:** past the box's x and y sides inset by the sphere's radius, or
  more than 20 above its top, it is pushed back to the boundary; nothing
  pushes it up from below;
- **soft:** within 80 of an inset side it is pushed back by
  3 × 0.0125 × min(depth, 80), and above the top by 3 × 0.05 × min(depth, 20)
  (`0x1001e7ba`).

Both add to the contact record's push with flag `0x10`, which the machine
takes like any other push. A round meets the same box with its top doubled
and is removed ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)).
