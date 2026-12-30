# Evidence: camouflage

What [camouflage.md](../camouflage.md) rests on, under the same headings. An address with no
module is in the one its sentence is about; [references.toml](../references.toml) files each
under its own.

## Clan signs

### Who picks an object mesh's material track

Status: *read*.

An object mesh does not fetch its materials itself; `CShade` does, and the
mesh tells it which track. At the start of a draw (`AniMesh.dll:0x10014b30`,
interface `0x18` slot 11) the mesh calls `CShade::StartMeshRender`
(`Terrain.dll:0x100437c0`, at `AniMesh.dll:0x10014e0a`) with a material
manager and a track; `CShade` keeps them at `+0xcb8` and `+0xcbc` and passes
the track to the manager's slot 5 (`Terrain.dll:0x100454e6`) or slot 3
(`0x10045521`) for every batch.

**The track is the clan's sign** — *read*.

- **Where the draw gets it.** The mesh asks its object's `ILifeSystem` slot 15
  (`AniMesh.dll:0x10014dee`; the interface is at the mesh's `+0x30`, taken by
  `QueryInterface` 0x16 at `0x10007048`). Slot 15 answers the control system's
  `+0x554` (`Control.dll:0x10008800`). Nothing else is read at draw time: a
  mesh wearing another surface draws track 0 instead
  ([below](#the-call-that-dresses-it)).
- **Who writes it.** The constructor sets it to 0 (`0x100070d1`), and `ILifeSystem` slot 16
  (`0x10008810`) is its only other writer: the setter's address is held in three tables,
  slot 16 of the system's three `ILifeSystem` vtables (`0x1003b59c`, `0x1003b888`,
  `0x1003d254`), and nowhere else. Slot 16 has three callers, all in `iron3d.dll`, each on
  the `ILifeSystem` a unit or building record keeps at its `+0x48`.
  - **A building record's step** (`0x10033020`, at `0x10033072`) writes it
    first thing, before its first-run gate: the clan record's `+0x14` of the
    clan the record holds at `+0x24`. The game frame runs the step for every
    building record (`0x1005eaa0` → `0x1007db30`). In a network game it runs
    only the player's own clan's (`0x1007db57`; [below](#in-a-network-game-and-after-a-load)).
  - **A unit record's takt** (`0x10075680`, at `0x10075727`) writes the same
    word each game frame (`0x1007d6e0`), once past its dead check.
  - **A unit record's bind** (`0x10074d30`, slot 3 of the record's vtable
    `0x100e64d0`) writes the record's clan **index** as both the owner word
    (slot 10, `0x10074d99`) and the track (`0x10074da0`). The takt replaces it
    with the sign on the next frame.
- **The value.** The clan record's `+0x14` is the clan's sign, the index of its emblem on
  the HUD ([25-sensors](../../25-sensors/evidence.md#the-unit-markers-layout)). A
  single-player game gives clan *i* sign *i* as a mission **starts** (`0x100a2420`); a
  network game takes each from the session's table (`0x100a23e1`). So in the campaign the
  track is the clan's index, and the track and the owner word are the same number — until a
  save is loaded ([below](#in-a-network-game-and-after-a-load)).
- **A track a material has not got is track 0.** Both of the manager's fetches
  compare the track with the material's count and take 0 at or past it, or
  below 0 (`World3D.dll:0x1000322f`, `0x10003709`). So a sign changes only a
  batch whose material has that many tracks, and every one-track skin draws
  the same for every clan.
- **A capture changes it**, on the next frame ([below](#a-capture-hands-on-the-takers-sign)).
- **A unit is one mesh**, its parts merged into it
  ([How parts attach](files.md#how-parts-attach)), so a turret's sign is the unit's.
- **Scenery keeps 0** (*inferred*): the three writers are a building record's
  and a unit record's, and a placed tree or rock has neither. How the records
  are made was not read here.

The landscape draws through the same call with its own manager and track 0
(`Terrain.dll:0x1001b95e`).

### How the sign's writers were found

Slot 16 is reached only through a pointer an object answered `QueryInterface` with, which a
search that starts from a stored global cannot follow. `analysis/slotcalls.py` lists every
`call [reg + 0x40]` in the install, 116 of them, and keeps those whose receiver was loaded
from a field a `QueryInterface` for 0x16 fills, or that sit in a function that asks for
0x16: 10 sites. Read one by one, three are the writers above, and the other seven are calls
on another object in a function that also asks for the interface. The control is slot 10,
the owner word's setter: the same search over the 223 calls at `+0x28` finds
`MBehaviour::Capture`'s three (`Behavior.dll:0x10008f7b`, `0x10009058`, `0x100090c3`) and
the bind's (`iron3d.dll:0x10074d99`). No `jmp [reg + 0x40]` or register call reaches the
slot either (one `jmp` at that offset, on a `this` in `ecx`).

### What wears a sign

*Measured*, `openparkan verify`'s `check_insignia`:

| material | tracks | batches | meshes |
|---|---:|---:|---|
| `R_LBL_01` | 8 | 108 | 42: 23 turrets (`turrets.rlb`), 12 chassis (`bases.rlb`: `R_B_01`–`04`, `R_L_02`–`05`, `R_M_01`–`04`), 7 scenery (`s_tree_60`–`65`, `68`) |
| `B_LBL_01` | 8 | 37 | 19 buildings (`fortif.rlb`) |
| `L00`, `L18`, `L23` | 2 | 4 each | one scenery mesh, `s_tree_80` |

- Those 157 are all of the 15153 batches, in 435 object meshes, that draw a
  material with more than one track. The other 40 two-track materials are in
  no object batch.
- **329 of the 361 robot assemblies** carry `R_LBL_01` in a chassis or a
  turret, **48 of the 76 buildings** `B_LBL_01`, and **0 of the 21 heroes**
  either.
- The 29 missions place 133 such buildings of 167, owned by clans 0 to 4 as
  44, 57, 25, 6 and 1, and 209 such robots of 254, as 43, 125, 29, 10 and 2.
  None of the 42 placed heroes wears one.
- A mission has at most 6 clans, against the sheet's 8 cells.
- Ten placed scenery objects wear `R_LBL_01` (`s_tree_60` three times, `61`,
  `62` and `65` twice, `68` once): track 0, the arrow, by the rule above.
  `s_tree_63`, `64` and `80` are placed nowhere.

### Signs seen in the recordings

**Seen**, each emblem in the diamond its quad is cut to:

- **A building wears its owner's.** In "Let's Play - Parkan: Iron Strategy,
  Part 6.5" (9SBZOCWv_vE) on C03 M02, Enemy 1's Medium Mine wears cell 6, a
  wedge over two leaves, which reads as a filled triangle over a bar from
  afar: track 1 (37.4 s). The player's Small Bunker wears cell 0, the arrow
  (2:15). Campaign 02's Outpost, the enemy's on C02 M01, wears cell 6 too
  ("Part 3", UfyUzq8k2kY, 1:22).
- **A unit wears its clan's.** The vacant LWW-2 Warrior of C03 M02 (`32_l_pl`,
  the neutral clan 3) wears cell 4 on its turret, a disc low in the ring,
  track 3 (Part 6.5, 3:37, from 25 m).

## When a sign changes

### A capture hands on the taker's sign

*Read*. Both of the sign's
[writers](#who-picks-an-object-meshs-material-track) take the sign from the clan
the record holds, every frame, and a capture rewrites that clan: a building's
at `0x10033012`, in the owner change `0x10032fd0`
([27-ownership](../../27-ownership/evidence.md#capture)); a unit's through the
record's slot 2 (`0x100355a0`, called by Enter at `0x10072035`). The next
frame draws the new clan's sign.

*Seen*, on a unit and on buildings:

- **A unit.** On C03 M02, in the first run of the mission, the vacant LWW-2 Warrior that
  [wears cell 4](#signs-seen-in-the-recordings) wears the arrow, cell 0, once the hero has
  taken it with Enter and stepped out again ("Part 6", -yNnsqudMzw, 7:30, from 16 m, its
  panel reading *[searching]*). Before the capture that run shows it only from the front,
  where the turret's sides do not show (7:04–7:09).
- **A captured building wears its taker's.**
  - "training mission 4 teleport" (xoPlGMdKVSY), C00 M04: the neutral clan 1's
    Large Factory (`lplant01`, `fr_b_plant`) wears cell 6 in the briefing
    (0:36, the sign on its roof slope face on). The player's flyer takes it at
    2:55.5, and from the ground at 59 m it wears the arrow, cell 0 (5:22.3,
    5:23.3). The recording has no load between: no black interval from 1:09 to
    7:05.
  - "Tricky Tellus mission 3 Unstable equilibrium" (CxlS0fqCI5M), C01 M04:
    the enemy's Small Outpost (`shang03`) wears cell 6 in the briefing
    (0:29–0:31), is taken at 13:25, and wears the arrow at 14:29–14:30.5 from
    120 m. No load comes between ([below](#in-a-network-game-and-after-a-load)).
  - The two cells cannot be mistaken for each other from the wrong side: cell
    6's middle is dark and cell 0's pale. Both were set against each cell
    laid on the building's own `B_LBL_01` quad through its texture
    coordinates.

### In a network game, and after a load

Status: *read*, and *seen*.

**In a network game a building of another clan is never signed** — *read*.
The frame's walk over the building records (`iron3d.dll:0x1007db30`) reads the
game's `+0xe4`, and with it set steps a record only when the clan at its
`+0x24` is the player's, the mission's `+0xad0` (`0x1007db57`–`0x1007db64`).
The step is the one caller of slot 16 a building has
([above](#who-picks-an-object-meshs-material-track)), so nothing else
signs it: not a message from its owner, not the host, not the object's own
takt.

- On each machine the control system of a building that is not the player's
  keeps the constructor's **0**, and draws track 0 — or keeps the sign of the
  last frame the player held it (*derived*).
- A capture there travels as `GMSG_CHANGE_OBJECT_OWNER`, whose handler calls
  `Capture` ([27-ownership](../../27-ownership/evidence.md#capture)), and `Capture`
  sets the owner word, slot 10, not the sign.
- **Units are signed everywhere.** The walk over the unit records
  (`0x1007d6e0`) has no such test: it calls the takt for every record whose
  owner word is not `0xfffe` (`0x1007d7c8`), and the takt writes the sign
  (`0x10075727`).
- The signs themselves come from the session: its table as the game is set up, a joining
  player's record after, and the player's own from the parameter block
  ([below](#in-a-network-game-and-after-a-load), every store).

**After a load every clan's sign is 0** — *read*, and *seen*. The loop that
gives clan *i* sign *i* is in the mission's set-up, `0x100a1f90`, and the level
calls that only on a **fresh start**: with the parameter block's `+0x154` set
(`0x100a1e24`–`0x100a1e81`). With it clear the level calls the save's loader
instead (`0x100a2bd0`, [17-saves](../../17-saves/evidence.md#loading)).

- **The record is made with 0.** The mission's constructor builds nine clan
  records of `0x68` bytes at its `+0x724` (`0x100a120b`–`0x100a1219`, the
  vector constructor handed `0x10038c40`), and that constructor zeroes `+4` to
  `+0x20`, the sign at `+0x14` among them (`0x10038c70`).
- **The loader leaves it.** It fills each record from the mission's clan
  through `0x10038ea0` (at `0x100a2f23`), which the fresh start calls too
  (`0x100a2095`) and which stores `+4`, `+8`, `+0xc`, `+0x20` and the name at
  `+0x24`; and it stores the save's one word of the record at `+0x10`
  (`0x100a3101`). Of its 16 stores through a register that is the only one
  into a clan record's own words, and a save holds no sign.
- **Every store into the field** is then the constructor's and eight more:
  - the fresh start's (`0x100a2420`), the one a single-player game reaches;
  - seven behind the network game's flag or its session: the session table's
    (`0x100a23f2`, `0x100a25e2`; and `0x100a3bbd`, `0x100a3c05` in `0x100a36a0`,
    the set-up a fresh start runs in place of `0x100a1f90` when the block's
    `+0x156` is 1), a joining player's (`0x10060029`, `0x10060057`), and the
    player's own from the block's `+0x104` (`0x1005e6d8`).
- **How they were found.** The sign is at the mission's `+0x738 + 0x68 i`, and `iron3d.dll`
  has 13 operands with the displacement `0x738`: five stores, the two writers' reads
  (`0x10033059`, `0x10075712`), two more reads (`0x10073a83`, `0x10073d08`) and four on
  another class's member at that offset. But a record is also reached by its own address,
  `+0x724 + 0x68 i`, and then the sign is `[reg + 0x14]`: of the 112 operands with the
  displacement `0x724`, 59 are a `lea`, and three of those are followed within thirteen
  instructions by a store at `+0x14` through the register. Of the 21 routines beside the
  record's constructor (`0x10038c40`–`0x100396ff`) only the constructor stores at `+0x14`. A
  record's address parked in a local and stored through later would still be missed
  ([09-method.md](../../09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them),
  "the wrong coordinates").
- **Seen.** In "Let's Play - Parkan: Iron Strategy, Part 2" (LjjOqRyCV7o) on
  C01 M04 the enemy's Medium Factory (`mplant01`) wears cell 6 at 2:55 and
  5:19, before any load. The player loads at 6:32.5, and at 7:21 the factory,
  the enemy's by its red gear on the map, wears the **arrow**, track 0; again
  at 11:27, after what a contact sheet shows as a second load at about 9:03.
- The emblem on the HUD reads the same field, so after a load every clan's is
  emblem 0 (*derived*; not looked for).
- **Every sighting here of a clan's own cell is on a fresh start**, and so is the captured
  warbot's (Part 6, the mission's first run). Part 6 starts the
  mission from the campaign's list (*THE FLAME OF LOGY*, *The Convoy* chosen at 0:34), and
  between its loading screen and 7:50 no load comes: the game area's mean brightness, every
  frame at 60 a second, falls to a loading screen's (under 22 of 255) only on the mission's
  own load (0:40–0:48) and at three black cuts of the briefing (1:26.7, 1:40.5, 1:47.8), all
  before play begins at 1:52. The same measure finds Part 2's quick load at 6:32.4–6:33.0
  (its least 16.2), the control. So the arrow at 7:30 is the taker's own sign on a fresh
  start: the hero's clan 0, whose sign the fresh start makes 0 (`0x100a2420`), handed to the
  warbot with the clan by the capture (`0x100355a0`), as it is to a building. The engine
  does the same: a captured unit's `insignia` is its new clan's index.
- **The other sightings, by the same measure** (*seen* 2026-12-30), each recording read on every
  frame from its start to its last sighting:
  - Parts 3 and 6.5 choose their mission from the campaign's list and show one loading screen
    each (28.5 s and 24.7 s, least 17.2 and 16.9 of 255). After it come only the briefing's black
    cuts, to the Outpost at 1:22 and, in Part 6.5, to 3:45, past the Warrior at 3:37.
  - "Tricky Tellus mission 3" opens on the mission's own briefing. From the start of play at 55.4 s
    to 15:21 no frame falls below 0.6 of the picture a second to each side of it, and its
    eleven hard cuts are the objectives list's, the designer's, the command mode's and the
    telepresence's own.
  - "training mission 4 teleport" and Part 2 are above: no black from 1:09 to 7:05, and two
    sightings before the first load.
- **The engine** keeps a clan's index as its sign across its own load
  (`parkan_world::Play::insignia`), which the game does not.

## What a camouflaged machine wears

Status: *read*.

### The call that dresses it

**The manager** is the mesh's own (`+0x24`, `QueryInterface` 0xd, taken at
`AniMesh.dll:0x10007022`) — unless IAnimation slot 27 (`AniMesh.dll:0x10005970`) has given
it another. Slot 27 takes a face reference, asks the object that owns the face
for *its* manager (`0x100059e3`, into mesh `+0x204`) and keeps the face's
material handle at `+0x208`. From then on the mesh draws every batch in that
one material (interface `0x18` slot 3, `0x10013595`) with the owner's manager
and track 0 (`0x10014ddf`: a handle other than −1 skips slot 15). A reference
with no face puts the mesh's own manager back and the handle to −1
(`0x10005993`).

**The ground contact calls slot 27**, and it is what camouflage looks like.

- `Control.dll`'s ground contact (`0x1001a450`, the control system's slot 24,
  run for an agent of kind 4,
  [24-motion](../../24-motion/evidence/ground.md)) calls it at `0x1001a95d` on the system's
  `+0x20`, its interface `0xb` (taken at `0x10007912`).
- It has one other caller, the mesh itself: its set-up hands its own slot 27
  an empty reference (`AniMesh.dll:0x100070ae`, the zeroed `0x10026008`),
  which is what first puts the handle to −1.
- These two are all `analysis/slotcalls.py` finds. The address `0x10005970`
  is held in one table, the mesh's vtable `0x1002057c`, and of the 54
  `call [reg + 0x6c]` in the install two are on a pointer that may be
  interface `0xb`. The control: the same search for that interface's slot 16
  finds `Effect.dll:0x100061ce`, on the interface an effect keeps at `+0x1c`.
- The contact asks for the system's first class-10 item, the detection shield, which hides
  a machine from radar and has camouflage as one of its states
  (`0x1001a903`), and that item's state, property `0x600`. When the state
  reads **`0x1000`, camouflage on** (`0x1001a923`,
  [25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)),
  the reference is the contact's `+0xa4`, the world face under the machine.
- Otherwise it is the empty reference at `0x10046338`, which undoes it.
- So **a camouflaged machine is drawn in the material of the ground it stands
  on**, every batch, sign and all, and in its own skin again when the shield
  is switched off. The names say so: `CMD_CAMOUFLAGE_WEAR`,
  `CIS_CHAMELEON_INV`, `VOICE_CHAMELEON_SYS_ON`.

### The material is the one of the face underfoot

**The face slot 27 takes** is the five-word record a world query answers with:
an object, a node and three words more. It is empty when the object is 0, the
node −2 or any of the three −1 (`AniMesh.dll:0x10005979`–`0x10005991`), which
is the record a search that met nothing leaves. The ground contact hands on the
one it holds at `+0xa4` (`Control.dll:0x1001a92d`–`0x1001a95d`).

**The material is what the world answers for that face.** Slot 27 asks
`CWorld::GetWorldFace` with 8 (`Terrain.dll:0x10024d70`, at
`AniMesh.dll:0x100059b8`) and keeps the answer's `+0x74`. That word is the
`+0x34` of what the face's owner answers from interface `0x18` slot 3
(`Terrain.dll:0x10024dd3`, `0x10024e2e`–`0x10024e31`):

- **The landscape's is the face's first material** (`0x100200d0`). Its `+0x34`
  is a copy of its `+4`, the fetched record's `+0x18`
  (`0x1002025c`–`0x10020271`), and the fetch fills that from byte 4 of the
  file's face, the low byte of word 2 (`0x1001add0`–`0x1001adeb`). The second
  material, byte 5, goes to the record's `+0x58` (`0x1001adf1`–`0x1001ae06`)
  and no further. Nothing is mixed: a face under a second layer at full alpha
  still gives the first.
- **A building's footing gives slot 0.** The faces its insertion lays between the
  two contours are landscape faces like any, and the insertion writes each one's byte 4,
  tex1, as 0 (`Terrain.dll:0x1000d9c4`,
  [03-terrain](../../03-terrain/evidence/building-sites.md#what-a-basement-face-wears)): a machine
  standing on one wears the map's layer-1 slot 0, on Tut_2 `B_S0` on `B_FOUND.0`, a grey
  concrete. The pieces of the faces the outer contour cut keep their own face's pair.
- **A mesh's is the struck batch's own** (`AniMesh.dll:0x100134d0`): the
  node's wear base with the batch's material byte (`0x100135c8`–`0x100135ce`).
  So on a building's floor, a bridge's deck or another machine it is that
  batch's material, fetched through that object's own manager (`0x100059e3`).
- **A building hands the face on to its mesh.** Its own slot 3
  (`Terrain.dll:0x10056c10`, table `0x1009b4ec`) is a call of slot 3 on the
  interface it keeps at `+0x1c` (`0x10056c2d`), so a floor answers as a mesh
  does.
- It is the word the ground contact reads the surface from
  (`Control.dll:0x1001aaee`,
  [materials](materials.md#the-class-byte-is-the-grounds-surface-id)), so a machine wears the
  material whose dust it raises.

**The draw swaps one word of each batch.** The mesh builds a batch's
descriptor in `0x100134d0`, and with a handle set its `+4`, the material, is
the handle in place of the batch's own (`0x10013595`–`0x100135b2`). The batch's
flags, its vertex and index ranges and its second byte, at `+8`, are as they
were. So:

- **every batch takes it**: hull, guns, the fifth slot's cockpit, the lights
  and the sign;
- **the texture coordinates and the normals are the mesh's own**: the ground's
  texture at the model's scale, shaded as the machine is;
- **track 0**, the sign not asked for
  ([above](#who-picks-an-object-meshs-material-track));
- a batch keeps its own flags, and what the material's alpha and blend decide
  is now the ground's.

**No face, no camouflage.** An empty record puts the mesh's own manager back
and the handle to −1 (`0x10005993`). A flyer's contact holds the face its
ground search finds below it, so it wears that in flight
([*seen*](#in-the-recordings)).

### What openparkan does

**The engine** dresses every machine: `parkan_world::Play::camouflage_of` names
the material, and every batch of its nodes, its own view's and the hull another
eye sees, takes that material's look on track 0 (`Model::wear_ground`), the
hero's, a boarded bot's and the AI's alike; on a building's footing, layer-1 slot 0.

## How it looks

### In the recordings

**Seen**, with the HUD's third indicator lit
([35-hud](../../35-hud/evidence/cockpit.md#the-indicators)):

- **From outside.** "training mission 1 line of fire" (9wNogdbFvec), 3:38.4
  to 3:40.4, the outer camera on the hero. Launcher tube, shoulder pods, torso,
  arms, legs and feet are all in the island's olive grass and nothing of the
  silver and blue skin shows. The figure is opaque, its silhouette whole against
  the sky, and its faces are shaded each by its own normal. The mottling is
  finer than the ground's beside it and turns with each part. The cyan and red
  lights of its own skin are gone. At 3:40.43, the indicator out, it is in its
  own skin, whole and at once.
- **The view's own geometry takes it.** In "Let's Play - Parkan: Iron
  Strategy, Part 1" (9_rcJkRzgZQ) the gun bar across the bottom of the cockpit
  is cyan, white and pink through 12:32.90 and olive from 12:32.95, the frame
  the indicator lights.
- **It follows the ground.** The same bar is olive over grass (12:36–13:16),
  orange over sand (13:20, 13:24) and sand-brown (13:28).
- **On a floor it takes the floor's, face by face.** Part 1 on the bunker:
  grey-lilac stripes, dark purple, lilac-grey (13:29–13:31). Part 2
  (LjjOqRyCV7o), a boarded flyer inside the factory: green, grey-brown, bright
  green, the yellow and white hazard stripes, red-brown (3:03–4:06).
- **A flyer in flight wears the ground under it** (Part 2, from 2:21; Part 4,
  Qqs8_i9IeUU, 2:38–3:36).
- **Firing and being hit do not put it out.** "Tricky Tellus mission 2"
  (1X-DyyPw0_w): the indicator is lit in all 725 samples from 1:20.5 to 7:33.5,
  through the fights at 1:33–2:15 and 6:51–7:15.
- **On a MK1 shield too** (*inferred*). Part 2's flyer is the only one clan 0
  has on C01 M04, `13fly1`, whose shield is `i_dsh_l_df`.
- **On an AI's machine**: two of the player's wingmen in training mission 1, at
  242 to 245 s, both on a MK1
  ([25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)).
- **The indicator is often lit.** It is on 279 of 299 cockpit samples of training mission 1's
  recording.

### On a building's footing

*Seen* 2026-12-20: a camouflaged machine from outside, on a building's footing. In "training
mission 2 The constructor" (VUOXXTEuxeQ), 331.75 to 336 s, the LFW-2 Warrior the hero has
just stepped out of, *[no order]*, 13 to 18 m off, is grey and dark all over and nothing of
the vivid blue and yellow of its own skin shows, which it wears at 248.0 leaving the
factory, 32 m off: its turret's front (22, 24, 25) at 332.0, and at 332.75 its hull's side
(27, 25, 24), its upper slope (45, 45, 48) and its nose (35, 32, 34), the colour across them
never more than 4 to 14 levels from grey. Its two lamps' glare stays, as the hero's
[streak](#the-dark-box-on-the-heros-back) does. It wore camouflage while the player flew it
(the lamp lit from 256 to 331.5 s), and a machine let go keeps its shield as it stands
([25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)).
- **It stands on the Outpost's footing, and wears `B_S0`.** Its altitude reads 11, the
  island's ground at 151.67 under its origin 9.30 up
  ([39-boarding](../../39-boarding/evidence.md#against-the-recording)); the hex plates its
  cockpit looks down at as it sets down (328–331 s) are the Outpost's own deck ahead of
  it. The radar fixes the rest: south on the left and north on the right of the hero's
  disc as it steps out, so the hero looks west at the bot, as the exit's first place, due
  +x, has it; its target figure reads 13 m as it lands 3 m up and 14 m at 332.0, against
  14.4 m from the exit's place standing. The engine sets it down there, at (1312, 765),
  south-east of the Outpost and inside its outer contour, on a face of the footing.
- **openparkan dresses it in the footing's slot 0** there. A footing face is no piece of a
  map face, so the dress asks for it apart. From the exit's place at the recording's hour
  (the sky's clock moved on by a probe, not kept), its pixels, found against the same frame
  in its own skin, are **(29, 31, 38)**, median luminance 24, 13 levels from grey, where its
  own skin was (40, 39, 73), 67 from grey: the recording's grey within 8 levels, the
  engine's a little bluer, at about 10:09 on Tut_2's clock, 325 s into the mission
  (`mission_02s_camouflaged_flyer_let_go_on_the_outposts_footing_wears_its_foundation`). The
  hero stepped out 13 m east, past the footing's edge, wears the island's `L11`.

### The dark box on the hero's back

In every camouflaged frame of training mission 1 a dark patch with a white highlight sits
where the hero's backpack lights are (*read*, and *measured*). The highlight is an effect's
sprite, and the patch is the deflector's box. The box wears the ground's material as every
batch does, and is dark because its faces turn down from a sun 56° to 60° up.

- **It is no see-through batch** (*measured* 2026-12-18). The training hero (`tut1_p`: `r_h_02` and
  `o_tur_ha_02`) draws 164 batches, **none** with a lightmap byte, so no baked
  light stays over the ground's material; **37** of the turret's 133 carry
  `0x100` in their word, 36 of them `NH_GLS`, and the swap leaves a batch's
  word as it is. The patch is none of those. The model faces +y (its feet reach
  0.33 forward and 0.27 back). The 18 of the 37 on the turret's level-0 upper
  body (`B_Up_m1o1`, batches 8 to 25) are the canopy's glass, their centres
  at y −0.06 or more and every normal's y +0.16 or more: none faces back, the
  ones at the sides turned out by |x| 0.5 to 0.88; the Eye's one `DEFAULT` faces up; the other
  18 are the same glass in the lower levels. The patch is on the hero's back,
  seen from behind at 3:38–3:40, and what the turret has there is the radar's
  `NH_RADR1` (batch 28, 4 triangles, centre y −0.39, z 0.97, normal
  (0, −0.70, 0.46)) and the deflector's `NH_DEFL1` (batch 26, 8, y −0.42,
  z 0.46), neither flagged, their (u, v) spanning their textures as the
  hull's do.
- **The engine's camouflaged hero, set against the patch** (*measured* 2026-12-20).
  openparkan draws the hero from the outer camera off screen
  (`--sight-level --tap 2:SCAN_H --outer 1 --screenshot`,
  [below](#drawing-the-camouflaged-hero-in-openparkan)), from behind and beside
  it, as training mission 1 has it at 218.6–220.3 s. Three things of the patch part. The
  **white streak** is an effect's sprite at the back box's edge beside the launcher's tube:
  openparkan draws it there too, the same with camouflage on and off, and in neither is it
  in the ground's texture. The **piece above** the box, with the radar's cell, takes the
  ground's texture in both, the recording's olive (109, 105, 44), its luminance spread 14.5
  over 35 × 35 pixels at 218.8 s. The **box** itself, the deflector's, seems not to in
  the recording: it is dark and flat, (19, 18, 9) with a spread of about 2 over 26 × 40 pixels in
  the same frame, and no cyan of its own skin shows; openparkan draws it in the ground's
  texture like the rest, as the read has every batch. Its node, `Defl_m1o1`, carries the mesh
  flag `0x10` as the radar's `Radar_m1o1` above it does, and both are the turret's, so
  neither the flag nor the mesh tells them apart. Nothing keeps the box out: it is the
  ground's material turned from the sun (next).
- **Why the box is dark** — *read*, and *measured* 2026-12-20. **It wears the ground's
  material, as the read has every batch.** The descriptor the draw asks of the mesh for each
  batch (`Terrain.dll:0x1004501e`, slot 3 of interface `0x18`) takes the handle in place of
  the material before it reads anything of the node (`AniMesh.dll:0x10013595`), and the
  mesh's walk over its nodes passes over a node flagged 1 alone (`0x10014e57`): no flag
  `0x10`, no node's own material, and no draw of the deflector's by another path enter it.
  **What darkens it is which way its faces look.** Both nodes stand in their rest pose
  unturned on the torso, which only yaws (`Turn_m1o1`; the pitch channels move the arms and
  the guns). The deflector's face a camera behind the hero sees leans back at the top, its
  normal (0, −0.92, −0.38), 22° below level; its sides, (±0.63 to ±0.73, −0.61 to −0.72,
  −0.30), and its bottom, (0, −0.30, −0.95), look further down. The radar's faces look up:
  (0, −0.82, 0.57) and (±0.73, −0.58, 0.35).
  - **The sun is high at that hour.** Training mission 1's day is 15 minutes long and its
    clock opens at 1:30 (`sky.ske`); the briefing fills 5.5 to 35.5 s of the recording, so
    218.8 s of it is 183 to 213 s into the mission, 6:22 to 7:10 on the clock, and the sun,
    up from 0:30 to 14:30, stands 0.42 to 0.48 of its way, **56° to 60° high**
    (`openparkan.sky.body_direction`). A face like the box's back takes at most 0.13 to 0.20
    of it, at the one heading that turns it to the sun, and the radar's up to 0.92.
  - **So the box shows the scene colour's floor.** The sky's slot 20 is (40, 40, 40) through
    the day, and the olive grass at the hero's start is `L00` (what the engine's hero wears
    there, below), white diffuse and no ambient (`Material.lib`), on `L00.0`, whose mean is
    (102, 99, 37): an unlit face in it is 0.157 of that, **(16, 16, 6)**, and the recording's
    box is (19, 18, 9): that is the mean of 267 of its 589 flat windows of 26 × 40 pixels, and
    the rest are within two levels, (19, 18, 8) on 90 of them. The radar's piece, lit, shows the
    texture whole, (109, 105, 44).
    Which face the recording's hero stands on at 218.8 s was not read; its lit colour is
    `L00.0`'s within 7 levels.
  - **Flat because it is dark.** The ground's texture's spread of 14.5 at full light is 2.3
    at the floor; the recording's flattest 26 × 40 windows on the box read 1.4 to 2.2.
  - **The same frame's other faces turned from the sun are as dark and as flat**, the
    control: the radar head's back, (14, 14, 5) with a spread of 2.4 over 22 × 26 px, and the
    right hand's, (19, 15, 10) with 1.2 over 26 × 30.
  - **openparkan draws it so** (*measured*). In the mission's first second, the sun still 2°
    under the horizon (its arc starts a tenth of a turn below and has gone 7% of the way),
    the radar's piece is dark too, (42, 22, 12). With the sky's clock moved on to the
    recording's hour, 182, 200 and 212 s (a probe, not kept), the hero on the olive ground
    at the start turned to 0 and to π/2, and each batch's pixels found by drawing it again
    in its own skin, the box's flattest 26 × 40 is **(16–20, 16–20, 7–9)**, spread 2.3 to
    5.7, and the radar's piece's 35 × 35 **(99–124, 95–119, 37–54)**: against the
    recording's (19, 18, 9) and (109, 105, 44). At the eight headings by eighths, at 200 s,
    the radar's piece is lit at four, (98–125, 94–120), and dark at two, (21, 20, 7), and
    the box is never lighter than (38, 37, 22).

### Drawing the camouflaged hero in openparkan

A run given `--headless` and `--screenshot` draws its picture off screen
(`a_headless_run_writes_its_screenshot_and_the_outer_camera_shows_the_camouflaged_hero`).
The outer camera stands 3.6 m behind the hero after its half second. It looks along the
hero's own look, which starts 24.4° up, so the hero stands below the frame's foot until the
sight is brought down.

## When the enemy hides

Status: *read*, and *seen* 2026-12-20, on *Interception*'s convoy, in "Let's Play - Parkan:
Iron Strategy, Part 7" (SClHxo5ydjQ), at full size and 60 frames a second.

### The rule, and the enemies it leaves

An AI unit asks for camouflage when its radar holds a hostile, none within 150 m, and its
guns have been still 10 s
([25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)).
Every enemy unit the campaign places after training mission 1 carries a detection shield but
*Brute Force*'s lobster, an animal, and a MK1 wears the ground as well as any; so the design
rules none out, and the moment does. Its radar finds the hero uncamouflaged to 0.968 of its
range (242 m for a 250 m radar, 678 m for a 700 m one) and camouflaged to 0.374 (0.333 for
`41hero`): under 150 m for every radar up to 400 m, so against a camouflaged hero alone only
the 450 m to 700 m radars of C01 M03, C02 M01 and every mission from C03 M01 on ever hide.
And an armed one mostly fires from as far as it finds him: of the 119 armed placements whose
rounds `units` reads (it reads none of the four monsters' turrets), 110 reach past their
radar's find of an uncamouflaged hero, so it hides in the few seconds between finding him
and its first shot, and again from 10 s after its last shot, if its radar still holds him
beyond 150 m: in those 10 s the check asks for *off* (`Behavior.dll:0x10017fb8`). Only three
placed enemies with a
shield have no gun: training mission 1's spider `tut1_e1` and *Interception*'s two
transports `34tbwlk1` (a 700 m radar, a large MK4 shield); the five dummies have neither.
Those never fire, so they hide whenever a hostile is between 150 m and their radar's find,
from the mission's tenth second on.

### *Interception*'s two transports

- **Seen.** At 144.5 to 147 s the hero, his third lamp dark, walks at the two transports
  across the red plain, his target panel on the one he targets reading 198 m at 143.0 s,
  151 m at 146.0 and 149 m at 146.1. Both are in the ground's rock: brown and textured as the slope
  behind them, grey stone under the lilac flash at 144.8–145.1 s, the targeted one's cargo
  box (57, 10, 6) at 146.567 against the ground under it, (62, 11, 7). **Each turns to its
  own blue, orange and purple whole, from one frame to the next**: the targeted one at
  146.583 s, (85, 18, 23), 0.53 s after its panel passed 150 m, at 142 m; the other at
  146.983 s, (88, 24, 28) from (64, 13, 11). Two checks of their own, as the read has them,
  and as the training wingmen turned 0.5 s apart. At 151.5 s and after, fought at 4 to 47 m,
  both are in their own skin. `tut1_e1`, which the rule hides at training mission 1's 201 m,
  stands behind the cliff, its marker in the rock (239–257 s).
- **A sweep of the recordings at a smaller size finds none, and could not**: every keyframe
  of the twelve 4K Parts, one each 5.07 s, 4,239, with its lamp row read (2,619 carry the
  HUD, 302 the third lamp lit, all views from a cockpit), and the seven `.mkv` recordings
  twice a second, 6,607 samples; an enemy 150 m off is a few pixels at the size swept, and
  an armed one's window a few seconds.
- **openparkan does it**
  (`interceptions_transports_wear_the_ground_while_the_hero_is_past_150_metres_and_drop_it_inside`):
  the escorts sent off, the hero 220 m north, both transports wear the map's `L20` by the
  mission's twelfth second, and with him set 100 m off each takes its own skin at its own
  check, 1.3 and 2.3 s on.

## What turns it off

### The shield's state

The shield's state turns camouflage off, and what turns that is in
[25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again):
the key, a power level that no longer covers the shield's plain draw, and for the AI its
engagement check and every new task. The [ground contact](#the-call-that-dresses-it) asks
for the state and nothing else (`0x1001a923`): not the shield's value 3,
camouflage's cut of the signatures, which is 0 on a MK1.

### Part 1's shaft, at 13:35

In Part 1 (9_rcJkRzgZQ) the hero's camouflage goes out as he rises through a bunker's shaft
into its pod room. Neither the pod nor the capture does it, nor the shield's power test, and
nothing but the player's own key is left.

- **It is not the pod, nor the capture** (*measured* 2026-12-18), Part 1
  sampled ten times a second. The third lamp's mean over its icon
  falls from 96 to 63 between 13:35.0 and 13:35.5 while the repair lamp, the
  control, holds at 121 to 122, and the gun bar takes its own cyan and white in
  the same frames (13:35.2): it is the shield's state, not the look alone. The
  hero has come down through the bunker's roof into a dark shaft (13:32.5) — the
  altitude and the speed above the lamps read 0 from 13:34 — and is rising into
  the pod room as it goes out. The bunker is taken 15 s later (the assistant's
  *"Excellent, captain…"* at 13:50), so **neither the pod nor the capture puts it
  out**. The control is "Tricky Tellus mission 2": the hero walks into the Small
  Generator and takes it at its pod, 7:27 to 7:32, with the lamp lit throughout
  (89 to 90 against the repair lamp's 122 to 123) until the HUD goes at 7:34.
- **What else could** (*read*). Besides the key's toggle (`0x4000`) and the AI's device
  manager, what moves the shield off `0x1000` is its own power test
  (`Control.dll:0x10026510`), whose `push 0x2000` at `0x10026561` is the only one of
  the install's 29 that is not `MEM_RESERVE` handed to `VirtualAlloc` in a module's
  runtime heap; and a state below `0x1000` goes to the generic component setter
  (`0x10021f30`). The shaft sets off neither.
- **The battery is not run down there** (*measured* 2026-12-18), which is against the power
  test. The own panel's orange arc, the batteries' fill
  ([35-hud](../../35-hud/evidence/target-panel.md#battery-the-orange-arc)), runs from 703 to
  910 px down the 1080-line frame (its 314 to 408 of 480), and in the dark shaft, sampled
  twice a second from 13:30.5 to 13:39.5, its top stands at 752 px to 13:34.5 and at 754
  from 13:35.0 on: about three quarters full, and two pixels lower across the frame the lamp
  goes out.
- **Which it was** (*read*, and *measured* 2026-12-20, frame by frame in the 4K recording).
  At 60 frames a second the third lamp falls from 87 to 45 between **13:35.183 and
  13:35.200**, in one frame, while the repair lamp holds at 119.5. The hero is rising out of
  the dark into the pod room, whose floor's edge it has been passing since 13:35.0.
  - **Not the power test.** The test takes the level the power tick hands the shield's
    slot 6, and the tick serves channels 2 and 5 as one group at one level, which the radar,
    the detection shield and the deflector are each handed (`Control.dll:0x1002d3f3`–
    `0x1002d40a`, `0x1002dca0`; the deflector keeps it at `+0x4c`, `0x10021890`). The HUD's
    six shield sectors are that same level times each sector's fill (`0x1002c430`), so
    they watch it. The hero's shield (`hero_t`: 0.11 plain, 0.3 more worn) puts camouflage
    out below 0.11 ÷ 0.41 = 0.27, where a full sector would draw red. Across the switch the
    own panel's sectors do not move: all 120 frames from 13:34.50 to 13:36.48 show the full
    top sector green, (23–31, 126–132, 24–30), and the part-full front and side ones as they
    were. Nor could the budget fall so far: the hero's battery gives 6.8 a second full and
    5.2 at the arc's three quarters, against 0.08 for the radar, 0.41 for the shield worn,
    2.2 for the bubble idle and 0.6 more recharging, and 0.7 for the repair — 4.0 before
    the guns, which are served after (`0x1002d422`).
  - **Nothing sends a detection shield a state below `0x1000`**, so the generic setter is
    never reached through it (*read*, as a search). What sends a class-10 component a state
    is three things, and the search finds all three, which is its control: the input
    tables, whose one class-10 row in `hero.tbl`, `m1.tbl` and `m2.tbl` is `H`'s
    `CIS_CHAMELEON_INV`, `0x4000`; `Behavior.dll`'s device manager, which sends its class-10
    list (filled at `0x10018825`) `0x1000` or `0x2000` and nothing else (`0x10019a10`); and
    the test's own `0x2000` (`0x10026561`). Inside `Control.dll`, of the 82 calls through
    `+0xc`, the one on a component from the device list (`+0x5b0`) is the property-`0x600`
    setter's (`0x1002c32f`), and that property's four senders there address class 24 with 1
    (`0x10007c7d`, `0x10031ab2`), class 15 with 0 (`0x10012c87`, the burn), and the
    interface `0x202`'s slot 6 that the outside calls (`0x1002ed48`). Firing does not reach
    it either: the left button's release sends `CIS_SWITCHOFF` to class 2, the guns, and the
    lamp stays lit through every fight of "Tricky Tellus mission 2"
    ([In the recordings](#in-the-recordings)).
  - **And the device manager does not drive a hero.** Its engagement check runs only from
    the unit takt, which runs only with the behaviour's movement flag `0x10`
    (`Behavior.dll:0x100050aa`), and the hero's take gives every word to the player
    ([40-command-mode](../../40-command-mode/evidence.md#telepresence-mode-2)). A task's start
    sends *off* through the latch `+0xae`, which sends only a change (`0x10019a19`), and
    which only the constructor's 0 (`0x100037c2`) and the sender write.
  - **So it is the player's own key, `H`** (*inferred*, by elimination): the power test did
    not fire, and nothing else that can move a hero's shield did. The key itself is not in
    the recording: no keyboard is in frame, and the audio's high band (over 3 kHz) is at its
    floor, under 0.25 × 10⁻³, from 13:34.80 to 13:35.28, where a mono burst starts, 3 to
    6 kHz for 0.1 s and then 0.3 to 1 kHz for 0.16 s, 0.1 s after the lamp. The cue the
    game plays at any change of the lamp, `VOICE_CHAMELEON_SYS_OFF` (`vc_010.wav`, 2.2 s;
    `iron3d.dll:0x100a5508`), is not clearly in the audio: its best match is 0.20 at the
    burst, and at training mission 1's own switch, 220.43 s, no cue of the four matches over
    0.09, so the recordings' mix may not carry the cues at all.
  - The engine does the same: a hero's camouflage goes out on its key or on the power test,
    and the shaft does nothing to it.
