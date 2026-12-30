# Evidence: rounds

What [rounds.md](../rounds.md) rests on, under the same headings. Addresses with no module are
`Control.dll`'s.

## Kinds of round

### The rounds

Status: *measured*, and *read*.

- **Speed** is the round controller's third triple, **range** its +108.
  Every laser and taser round flies at 10,000 m/s — a beam; lasers reach
  1,000 m, tasers only 90–130. Bullets fly at 250–500, rockets and missiles
  at 35–100, flame at 40–50, the two howitzers' shells at 100 and 85,
  rockets at 75–100 and missiles at 35–75 ([guns.md](guns.md)). The 14 rockets and missiles leave at their shooter's velocity
  alone and thrust up to theirs ([The round's start](firing.md#the-rounds-start)).
- **Hit kind** is the `.exp` kind: bullets, beams, tasers and the rail gun hit
  one node directly; howitzer shells, flame, rockets and missiles blast.
  No other "damage type" field was found: a taser and a laser differ only in
  their numbers.
- **Missiles are guided and rockets are not.** The rounds of all ten missile
  launchers carry a class-17 seeker; those of the six rocket launchers do not.
  The two howitzer shells carry one too.

## Which target it follows

### Guided rounds follow the turret's target

A gun's target (`+0x108`) is its turret's (`0x10028130`). The turret's target
is set through the unit's interface `0x204` slot 16, which also sets the
unit's own seeker.

**The AI and the player's target list set it** (*read*):

- **Four writers.** Of `Control.dll`'s 20 stores at `+0x94` and 16 at `+0x98`, four pairs are the turret's:
  its constructor's (0, −2) (`0x10027064`, `0x1002706a`), its set-target method's (`0x100280d0`, at
  `0x10028102`), the restore from a stream (`0x1002806f`), and **the trace's own**, which puts (0, −2) back
  once nothing in the world answers the id (`0x10028684`).
- **One way in.** That method is reached only through the device interface's
  slot 16, `SetTarget` (`0x1002cb00`), which sets the unit's seeker too.
- **Seven callers.** Of the 116 calls at that slot's offset in all the modules, 28 push nothing before
  it, as this slot takes its pair in a register; read one by one, seven are it and 21 are other
  interfaces'. Five are in `Behavior.dll`'s fight code, and these five addresses are its:
  - `0x10024b1b` and `0x10024f8f` aim, in the fight module's takt, both with the pair it has picked;
  - `0x10025107` clears the target with (0, 0) when the module is reset
    ([below](#when-a-turret-lets-its-target-go));
  - `0x100253dc` sits in `0x10025320`, which only the takt's playback branch
    calls (`0x10004f13`): it plays a recording's 'Targeting' and 'Fireing' back, with the id the
    recording names and part 0;
  - `0x10025aa5` sits in `0x10025a00`, which only the fight takt calls and only with `+0x5c` or `+0x60`
    set, which nothing ever sets ([31-packages](../../31-packages/evidence/reactions.md#the-fire-control)). It would aim at
    an object by its logic id, with a lead speed of 100.
- **The sixth caller** is the gun handing its target to its round
  (`0x1002a514`), and the seventh interface `0x202` slot 13 (`0x1002ee10`), the player's way in, below.
- **The fight module runs only while `MBehaviour` flag `0x40` is set**
  (`Behavior.dll:0x100050c5`). Taking the hero over clears it
  ([Who may drive a unit's guns](firing.md#who-may-drive-a-units-guns)).
- **The player's target comes in sideways.** `iron3d.dll` never calls slot 16
  itself: it calls **interface `0x202` slot
  13** (`Control.dll:0x1002edf0`), which passes its (id, part) pair straight to
  the device interface's slot 16 and ignores its own index argument. A machine's
  control system installs that same method (vtable `0x1003d1fc`, constructor
  `0x100314c5`). The next section follows it.

The player always has a target while anything is on its radar
([25-sensors](../../25-sensors/evidence.md#the-players-target)).

### The player's target reaches the turret

Status: *read*.

Whenever the player's target list sets a target (`iron3d.dll:0x10090b6a`,
`0x100915d8`), and when a unit changes hands (`0x10060679`, `0x100606b2`,
`0x100606eb`), `0x10091a80` hands it to the unit's turrets:

- **The unit record's weapon entries** (`+0x68`, 36 bytes each, built by
  `0x1009fe50` from `0x10075b25`) keep a gun's component index at `+4` and, at
  `+8`, the index of the turret listed before it (`0x100759d3`).
- **For each entry whose turret may take input** (bit 0 of the manual
  controller's slot 6, `0x10091aff`), it calls interface `0x202` slot 13 with
  the target's object id and part 0 (`0x10091b13`). So the turret gets
  `SetTarget` (`0x1002cb00`, `0x100280d0`), and the unit's seeker gets the same
  pair.
- **The turret relinks its guns** (`0x10028130`): each gun takes the target
  (`+0x108`) — **except an unguided gun on a turret whose state word is
  `0x200`**, `CIS_MANUALCONTROL`, which gets none (`0x10028164`; value 9 below
  zero marks it unguided, [A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock)). Every turret is built in `0x200`
  (`0x10027103`) and no turret record sets another (*measured*), and a take puts
  a fighting unit's back there
  ([30-turrets](../../30-turrets/evidence.md#a-turret-handed-to-the-player-looks-ahead)).
  So on a player's unit **only the guided guns receive the target** (*derived*).
- **A relink restarts each gun's lock** (`0x1002a160`): state 2, the lock back to
  value 9.

**Lead is the AI's too** (*read*). Property `0x54` on a turret is its lead speed
`+0xa8` (`Control.dll:0x1002ea10`). The fight module copies a gun's round speed
into it (`Behavior.dll:0x10024ba2`), and a turret in `CIS_POINTTRACE` aims at
the point where a target moving at its velocity (property `0x27`) **less the shooter's own**
(`Control.dll:0x100287fe`–`0x10028830`) meets a round at that speed (`Control.dll:0x10028640`), and
[a recording bears it out](ai-fire.md#a-turret-follows-the-target-its-unit-has-lost). Nothing sets
it for the player.

## When a turret lets its target go

Status: *read*.

What a turret holds is the pair and nothing else: no place, no contact's record, no time. Each takt in
`CIS_POINTTRACE` it looks the object up by that id and asks it where it is
([30-turrets](../../30-turrets/evidence.md#what-a-turret-traces)). So what counts is who touches the pair,
and on which events (2026-12-28):

| the target | the turret |
|---|---|
| leaves the unit's radar, or passes 500 m | traces it on: the pass that finds none ends before the turret (`Behavior.dll:0x100249fe`) |
| changes clan, or is captured | traces it on: the trace asks its owner word for `0xfffe` alone, and no relation |
| dies | goes back ahead at once (`Control.dll:0x100286c4`), and keeps the pair |
| has the part the turret holds destroyed | goes back ahead (`0x1002871e`), until a pass hands it another part |
| is taken out of the world | goes back ahead, and the pair is (0, −2) (`0x10028684`); its guns are relinked to none (`0x10027fb2`) |
| is the hero, and boards a bot | traces him on, riding with the bot ([39-boarding](../../39-boarding/evidence.md#what-becomes-of-the-hero)) |

And of the unit itself:

- **The fight module's reset** (`Behavior.dll:0x10025070`) hands every turret (0, 0) and puts it in
  `0x400` (`0x1002519e`), so it goes back ahead. It has two callers. One is the end of the behaviour's mode
  set (`Behavior.dll:0x10007004`, in `0x100067b0`), wherever that leaves the unit its fight: as the unit's record is
  bound (`iron3d.dll:0x10074d8d`), as the player lets it go or takes it at auto-driver level 2, where the AI keeps the driving and the guns
  ([40-command-mode](../../40-command-mode/evidence.md)), all through the Wizard's words (`Wizard.dll:0x10002070` → `0x10003890`). The other is a shutdown's start (`Behavior.dll:0x10031b51`).
- **Taken by the player** at level 0 or 1 it is in `0x200`, looks ahead, and is handed the player's own target.
- **A new task, or fire mode 0,** touches nothing: a unit that has stopped fighting looks where its last
  target is.

**Going ahead** is what a trace that fails comes to: the takt writes the channels' first values and steps
to them at their rates (`0x1002763b`–`0x100276ca`).

**No last seen place is kept anywhere** (*read*). The radar module's lists and the three pickers keep logic ids
and look each up as they need it (`Behavior.dll:0x10023240`, `0x100254b0`, `0x100255a0`, `0x100256e0`), and the fire
control keeps a mode, two ids and a part (`+0x28`, `+0x2c`, `+0x50`, `+0x58`, `+0x68`).

**The fire control picks a target only every 1.98 to 2.94 s** (*read*, and *measured*). Its pick waits on a timer of
its own (`+0x40`, words 31 and 15,
`Behavior.dll:0x10023eee`–`0x10023ef4`, asked at `0x10024092`), and it goes on with the one it
has in between, looked up afresh each pass. Neither a contact that leaves the list nor a request for another
mode or another id starts it sooner. Run in an emulator, the module's own code hands a target that has left the
list over for up to **2.68 s more**, 1.20 in the mean of 300 losses, and one a task has asked it to drop for up to
2.72 s, over 200. So a unit looks up at a new enemy as late, 1.2 s in the mean. openparkan
keeps the timer (`a_unit_keeps_the_target_its_fire_control_picked_until_the_next_pick`).

**openparkan** does the same on each of these events, and hands a unit's first target over as to a turret the
reset has reached ([How the AI fires](ai-fire.md#how-the-ai-fires)).

## Waiting for a lock

### A guided gun waits for a lock

Status: *read*, and *measured*.

**The gun fills values 8–10 from its round** when it links it, in the code that
also keeps the round's speed and gravity (`0x100297ef`):

- **Value 8, a range.** The round's range, its frame's `+108`, when that is
  positive (`0x100297e0`). With a seeker, the smaller of that and the seeker's
  reach, value 1 (`0x10029896`).
- **Value 10, a cone.** The cosine of the seeker's value 0 (`0x100298bc`), or −1
  with no seeker (`0x100298d5`).
- **Value 9, a lock.** The seeker's value 2 × 0.001, in seconds (`0x100298f1`),
  or −1 with no seeker (`0x10029907`). The gun's lock (`+0x170`) starts there.

**The gate** runs each time the gun would start a stroke, once its rounds,
capacitor and ready byte have passed
([The gun's takt](firing.md#the-guns-takt-a-stroke-then-the-interval)), and only while
value 8 is positive (`0x10029d3a`):

1. **No target.** With value 9 positive the gun reports state 2 and does not
   fire (`0x10029f60`). With value 9 at or below zero it fires as if there were
   no gate.
2. **Too far.** When the target's point (its part's where it names one,
   `0x1002a8c0`) is farther from the unit's position than value 8
   (`0x10029e28`, squared — value 8 is squared first unless it is `FLT_MAX`
   already, `0x10029dfc`): state 7, no shot, and the lock goes back to value 9
   (`0x10029e37`). **Report 7 is two refusals**: this one, and the ready byte
   clear before the gate is even reached (`0x10029d27`,
   [A gun with no follower is ready from birth](firing.md#a-gun-with-no-follower-is-ready-from-birth)).
   **The point is the centre of one node's own sphere** (*read*
   2026-10-01). The gun's pair is an id and a node, and with a node other than
   −1 or −2 the routine asks interface `0x20` slot 3 with the pair and the
   request at `0x10048348` (`0x1002a936`–`0x1002a959`), whose fourth word is 1:
   the sphere of that node's level-0 slot. The turret hands its guns a node of
   0 or more whenever it has a target — node 0 for the player's, the picked part
   for an AI unit's
   ([The part the AI aims at](ai-fire.md#the-part-the-ai-aims-at)). The
   other branch (`0x1002a95b`–`0x1002a97f`), with the default request
   `{0xfff, 0, 1, 2}` at `0x10048238`, gets the object's node sphere
   ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)), and a gun with a
   target does not reach it. In the file the bytes of both requests are zeros. Only an object that
   does not answer `0x20` gives its matrix's position (`0x1002a9a5`). The
   **unit's own** position in the comparison is its node sphere's centre, asked
   with the default request (`0x10029dba`).
3. **Off the barrel.** With value 10 positive, the barrel point's direction and
   the line from the unit to the target are normalised. A dot product no greater
   than value 10 gives state 8, no shot, and the lock back to value 9
   (`0x10029edd`). Otherwise the state is 1.
4. **The lock.** While value 9 and the lock are both positive, a gun in state 1
   takes the time since its last wake × 0.001 off the lock and does not fire
   yet (`0x10029f2c`). In any other state it does not fire either.
5. **The shot.** Past the gate the gun fires when its state word asks, and
   starting the stroke puts the lock back to value 9 (`0x10029fbb`).

So the lock counts down whether or not the button is held: it needs a ready
gun and a target in range and inside the cone. It counts only at the gun's
wakes, and a stroke's wakes continue the stroke before the gate
(`0x10029cb6`), so it does not count during a stroke (*derived*).

*Measured*, on the hero turret `o_tur_ht_02`:

| gun | round | range, m | seeker: cone rad, reach m, value 2 ms | value 8, m | value 10 | value 9, s |
|---|---|---:|---|---:|---:|---:|
| 1, cannon | `bb_h_01` | 500 | none | 500 | −1 | −1 |
| 2, plasma rifle | `bp_h_01` | 150 | 0.25, 500, 250 | 150 | 0.9689 | 0.25 |
| 3, laser | `bl_h_01` | 1,000 | none | 1,000 | −1 | −1 |
| 4, missiles | `bm_h_01` | 350 | 0.85, 500, 4,000 | 350 | 0.6600 | 4 |

So for the hero (*derived*):

- **The plasma rifle and the missiles do not fire without a target.** Nor do
  they fire at one more than 150 m or 350 m away, or more than 0.25 rad or
  0.85 rad off the barrel. The target is the player's
  ([25-sensors](../../25-sensors/evidence.md#the-players-target)).
- **They need the target held**: 0.25 s before each plasma bolt and 4 s before
  each missile. The missile's lock outlasts its 1,250 ms interval, so a
  launcher held on a target fires about 4 s after each stroke ends.
- **The cannon and the laser never meet the gate.** Their relink gives them no
  target ([above](#the-players-target-reaches-the-turret)), and an
  unguided gun with no target fires. An AI unit's turret is in `0x400` from its reset on, so its unguided
  guns do have the target, and the range gate with it ([How the AI fires](ai-fire.md#how-the-ai-fires)).

**What the HUD reads of the lock** (*read*, and *measured*). The gun's slot 10
(`0x10029be0`) keeps a share at `+0x17c`, and the time driver calls it every
frame (`0x1002d317`):

- in report 1 the share is 1 − lock left ÷ value 9, or 1 with value 9 not
  positive;
- in report 4 it is the wait's progress;
- otherwise it is left alone;
- it is held to 0..1.

Interface `0x202` slot 10 hands it out as property `0xf00`
(`0x1002eaa0`). Linking a round copies the 27-word block of the round's frame,
from its `+20`, into the gun's `+0x9c` (`0x100297a4`). Property `0x64` hands
that block out (`0x1002e60b`). The HUD reads its `+0x60`, which is the frame's
`+116`, and draws a lock only for the value 16. *Measured*: `+116` reads 16 on
exactly the 20 rounds of `weapon.rlb` that carry a class-17 seeker, and on no other
round. What
the HUD draws is [35-hud](../../35-hud/evidence/cockpit.md#the-guided-lock)'s.

*Measured* over the 66 rounds in `weapon.rlb`: every one has a range, so every
gun that loads one keeps a range gate. 20 of the 66 have a seeker, and 17 of the 20 carry a lock.
The three without (value 2 of 0) are animals' rounds: `ba_m_04`, the small spider's (`a_l_04`), `ba_b_05`, the
large spider's (`a_l_05`), and `ba_b_04`, which no gun loads. Such a gun's gate lets it fire untargeted.
Of the 100 gun and builder components that are no clips, 39 load a round with a seeker, and
those two alone have no lock.

## How well it steers

### Guided rounds differ in how hard they steer

Status: *read*, and *measured*.

A seeker keeps `cos(value 0)` as its cone (`Control.dll:0x100247a0`). Each tick
the round's own control system asks it for a heading (`0x1000ccc5`): the seeker
answers only while its target is within **value 1** m and inside the cone
(`0x100247c0`). The round then turns towards that heading on each axis at up to
its **controller's turn rate** — the frame's fourth triple, the same field that
turns a machine ([24-motion](../../24-motion/)) — which clamps the command
(`0x1000cde5`). So how well a guided round follows a target is two numbers:
how wide it looks, and how fast it can turn.

| round | cone, rad | follows within, m | turns, rad/s | lock, ms (value 2) |
|---|---:|---:|---:|---:|
| missiles, tiny to large (`bm_t/l/m/b_01`) | 0.80–0.95 | 500 | 1.2–1.6 | 3,000–5,000 |
| huge missile (`fm_h_01`) | 1.57 | 700 | 1.3–1.4 | 3,500 |
| winged SSMs (`bm_m/b_04`) | 0.70 | 500 | 0.5 | 7,000–10,000 |
| howitzer shells (`bb_m/b_02`) | 0.26–0.27 | 350–400 | 0.35–0.40 | 500–750 |
| rockets (`br_*`, `fr_l_01`) | no seeker | — | 1.52, unused | — |

*Measured*: every missile round looks wider and turns faster than both guided
shells. A howitzer shell corrects gently inside a 15° cone; a missile looks
through about three times the angle and turns three to four times as fast; the
winged SSMs look wide but turn slowly.

**The steering** (*read*, `0x1000cd0a`):

- **Two angles.** The seeker's heading, in the round's frame, becomes the angle
  of its z against its y and of its x against its y (`0x1000cd6d`).
- **±π/2 when the target is abeam.** When the forward part is 0 the angle is a
  quarter turn, signed; `0x100430d4` holds π × 0.5, set at load (`0x1000d9f0`).
  That is all the "scale on the steering command" is.
- **One tick.** Each angle is divided by the tick (× −1000 ÷ ms,
  `0x1000cd7d`) and clamped to the turn rate. A round asks to swing onto its
  target within one tick, and the turn rate is what slows it.

**The velocity turns with the round** (*read*). The two angles are a **spin**, not a
heading: the round hands them to its own `IControl` slot 4 (`0x1000cea8`), which writes
the control's `+0x1d4` (`0x10004440`), and with no answer from the seeker it hands it
zeros (`0x1000cc94`–`0x1000ccbd`, `0x1000cea0`). The round's takt then runs its state
steps (`0x1000cbf9`–`0x1000cc7c`), each through the machine's own step (`0x10005370`):

1. the frame `+0xb0` is kept as the step's start, `+0xf0` (`0x100145b0`, at
   `0x1000539a`);
2. the velocity, kept in the round's own frame at `+0x1c8`, is turned into the world
   by that start frame (`0x10014610` at `0x10005406`, `g_FastProc`'s `+0x1c` at
   `0x10014756`);
3. the spin turns the frame: `+0xb0` becomes the step's rotation × `+0xf0`
   (`0x10014780` at `0x100058c0`, `0x10014e43`);
4. the velocity is integrated in the frame (`0x100153c0` at `0x100058ce`), and
5. the body moves by the world velocity of step 2 (`0x10015920` at `0x10005914`).

Nothing turns the velocity back into the old frame: so whatever the frame turns, the
velocity turns with it, a step behind. There is no lag for thrust to pull round, and a
missile does not slide outward in a turn. openparkan keeps it in the frame too.

**Value 2 is the gun's lock**, in ms. The seeker's own methods read value 0
(`0x100247a0`) and value 1 (`0x100248d6`), and no request for value `0x302`
is aimed at a seeker. The gun has it another way: it asks the round's device getter for ids 10, 11 and
12 when it loads the round, and those are the seeker's values 1, 0 and 2 (`0x1002b738`,
`0x1002b75e`, `0x1002b784`). Value 2 becomes the gun's value 9
([A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock)).

A seeker's target is the gun's target, handed to the round as it leaves
([The round's start](firing.md#the-rounds-start)). A turret's gun has its turret's
target, and a unit the player drives has the player's: the target list is
that unit's (`iron3d.dll:0x10091a80`). **The seeker steers at the centre of
the own sphere of the node it was handed** (`Control.dll:0x100248b6`, the
request at `0x10047a68` with a fourth word of 1;
*read* 2026-10-01): node 0's for a round the player fires, and
for an AI unit's the part its fight module aims at
([The part the AI aims at](ai-fire.md#the-part-the-ai-aims-at)). A
seeker whose node has no life left takes node 0 in its place, and stops
steering when node 0 has none (`0x10024836`–`0x10024860`). A winged SSM
(`bm_m_04`: mode 0, 45 m/s) flies straight at that point, so a crest between it
and a tower on a hill takes the missile.

## How a round ends

Status: *read*, and *measured*.

A round's controller names three groups in its 84-byte block: entry 2 runs on
a hit (`+0x4e4`), entry 3 at the map edge (`+0x4e8`) and entry 4 at the end of
its range (`+0x4ec`). On all 66 rounds (*measured*):

| group | action | what it does | rounds |
|---|---|---|---|
| hit | 17 (`0x100033d0`) | clears invulnerability and **kills the round** through `ILifeSystem`, so its own `.ndp` explosion goes off where it stopped | 63 |
| hit | 15 (`0x10003341`) | marks it dead and takes it out of the collision pass, with no explosion | the 3 builder beams |
| map edge | 15 | the same | all 66 |
| range | 27 (`0x100030ce`) | **explodes it with a named `.exp`**: `<round>_end.exp` on bullets, beams and shells, `<round>r.exp` on rockets and missiles | 58 |
| range | 17 or 15 | as above | the animal shots and builder beams |

Each group also starts with action 0, which stops the body (`0x10002926`).
Where a round carries a tracer, the group stops it (action 19) or starts a
hit effect (action 10). The hero's missile explodes at range with
`bm_h_01r.exp`, 200 in 10 m. Its hit `.exp` is 170 in 7 m. The other three
hero rounds hit directly (*measured*).

**A range is the path flown** (*read*). Each tick the round's remaining range
(`+0x4c8`, from `.ctl` +108) is compared with the length it moved that tick,
the distance from where it began the tick to where it is now (`0x1000cfc6`):

- **A longer move** is cut to what remains, and `+0x664` is set
  (`0x1000cfd0`–`0x1000d069`), so block entry 4 runs next.
- **Either way** the length comes off the remaining range (`0x1000d070`).
- **A guided round that turns** spends its range along its curve, not as
  distance from the muzzle (*derived*).

**Nothing else changes over the flight.** A round hits for its `.ndp` hit
points plus its `.exp` damage, times the level ratio
([26-damage](../../26-damage/evidence/hits.md#a-hit-from-the-round-to-the-node)), and no
term in that is distance. So a round hits as hard at the end of its range as
at the muzzle, and not at all beyond it (*derived*).

**The hero's four rounds** (*measured*):

| gun | round | m/s | range, m | at range | what it plays |
|---|---|---:|---:|---|---|
| cannon | `bb_h_01` | 350 | 500 | `bb_h_01_end.exp`, kind 2, 1 | `bb_h_01_end` |
| plasma rifle | `bp_h_01` | 150 | 150 | `bp_h_01_end.exp`, kind 2, 1 | `pls_h_end` |
| red laser | `bl_h_01` | 10,000 | 1,000 | `bl_h_01_end.exp`, kind 2, 1 | `bl_h_01_end` |
| missile | `bm_h_01` | 70 | 350 | `bm_h_01r.exp`, kind 3, 200 in 10 m | `exp_m_mis` |

- **The three puffs are one effect**: 1.5 s of two type-7 smoke bursts
  (`smoke_g`, `smoke_g_add`, bit 8 set) and two type-4 `glow_eng` sprites,
  under the `Smoke` settings switch
  ([11-effects](../../11-effects/evidence/running.md#which-effects-run-the-settings-switch)).
- **The missile's is a blast**: 3 s of `expl5`, `fire_smoke_w`, a light and
  `hit_mis_metal.wav`, under `Explode`.
- **Where and how big.** All four `.exp` carry placement 0. Action 27 plays
  them through node 0's damage stage, so each goes off at the round's
  bounding-sphere centre along its second axis, scaled by the `.exp` radius.
  That axis is the flight direction, since a round is created facing it
  (*derived*)
  ([11-effects](../../11-effects/evidence/running.md#what-an-explosion-plays)).
  It is slot 0 they play for want of another: a round that met nothing holds a contact record
  with no object, which asks for slot 11, and none of the 58 `.exp` of a range's end names one
  (*read* and *measured* 2026-12-23, same section).
- **A puff strikes nothing** (*derived*). A kind-2 hit takes its node from
  the round's contact record, and a round that ran out of range has none.
- **A round that leaves the map box first** is removed with no puff. That
  includes the box's doubled top, which is 2 × the land's highest point
  ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)).

## Beams

### A beam outlives its round

Status: *read*, and *measured*.

**None of the three groups deletes the round at once** (*read*):

- **Action 15** (`0x10003341`) marks the owner word `0xfffe` and, unless the
  agent is a building or carries `+0x104` bit `0x10000000`, sets the death time
  `+0x59c` to the clock `+0xe4` plus the controller's `+92` (`+0x4b8`,
  `0x10003375`–`0x1000339b`), then sends the object message `0x15` with 7.
  That is the same death time a dead unit gets
  ([26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)).
- **Action 17** kills the round through `ILifeSystem`, which takes the same path.
- **Action 27** (`0x100030ce`) swaps node v4's explosion for the named `.exp`, deals
  that node minus the life at `+0x590` (`0x1000330d`–`0x10003319`, through
  `0x10010f30`), runs its stage, and puts the old explosion back. Node 0 is out
  of life, so the round is dead.

Each way, **the round stays in the world for its controller's `+92` ms**, with its
body stopped by action 0, until the control tick calls `KillGameObject`. Its
effect manager, and every effect on it, goes with it.

**Every beam round restarts its bolt as it stops** (*measured*):

- 23 rounds in `weapon.rlb` create an effect with a type-5 bolt at load: the 16
  lasers (`bl_*`), the 4 tasers (`bt_*`) and the 3 builder beams (`bld_*`).
- On all 23, the hit, edge and range groups each run action 10 on effect id 0,
  that bolt, in time mode 1, before their 17, 15 or 27.
- The lasers' and tasers' bolt effects last **0.75 s** and their `+92` is 3000.
  The builder beams' `builder_tail` lasts 10 s and their `+92` is 11000.
- The cannon, the plasma rifle and the other rounds stop their tracers with
  action 19 instead.

**`hero_laser_bullet`**, the hero's laser round's bolt effect (*measured*):

- header time mode 0, duration 0.75 s, flags `0x1010`: keep running while the
  attach point is hidden, and take the manager's target point;
- two bolts over the window 0 to 1, fading 1 → 0: `NE_Laser_R`, widths +24 and +28
  of 0.4, and `NE_Laser_Y`, 0.1;
- both materials add (flags 8) the grey, alpha-striped `LASER.0` with a black
  diffuse, `NE_Laser_R` under an ambient of (255, 26, 26) and `NE_Laser_Y`
  under (255, 255, 0).

**Where a beam starts** (*read*):

- As the round is made, the gun asks it for interface `0x13`, its effect manager,
  and calls slot `0x44` (`0x1002a517`–`0x1002a56d`). It passes the pair (the
  shooter's id, node 0), 2, and the muzzle's world point.
- The manager (`Effect.dll:0x10004c50`) keeps the pair at `+0x94`/`+0x98`. It looks the
  shooter up, takes that node's matrix (`AniMesh` interface `0xb`, slot `0x10`),
  and stores the point in the node's frame at `+0x9c`
  (`g_FastProc`, `Effect.dll:0x1001e0bc`, slot `0x84`).
- On every manager tick (`Effect.dll:0x10003d6c`–`0x10003e34`) the manager takes the node's
  matrix again and carries the point back into the world (slot `0x18`). It then
  hands the point to every instance that asked for it (`Effect.dll:0x10007b60`), and a bolt
  takes it as its start (`0x10003070`).

So **a beam runs from the muzzle to where the round is**:

- the muzzle end rides on the shooter's body, and the far end stays where the
  round stopped;
- the beam is drawn at full strength while the round flies, since mode 0's
  time is 0 until something sets it;
- once the round stops, action 10 runs the bolt's time over 0.75 s, and its
  fade falls straight from 1 to 0 (`Effect.dll:0x10002dd4`);
- the bolt's effect has no flag 2, so it holds at the fade's 0, which draws
  nothing (`Terrain.dll:0x1002887e`), until the round goes 3 s after it stopped.

A laser round crosses its 1,000 m in a tenth of a second, so the beam stands for the
flight and **0.75 s after it, fading** (*derived*). The manager updates an instance
only every 100 ms ([11-effects](../../11-effects/evidence/running.md#how-an-effect-runs)), so the
fade steps and its last step can land up to 0.1 s later.

**Measured** on the recording of Mission 01 (30 fps, the game drawing about 20):

- The hero fires the cannon and the laser together from 132 s. The laser's muzzle
  glow shows every 0.47 to 0.5 s: a 250 ms stroke and 200 ms of wait.
- Consecutive beams overlap, so the beam never goes out while the button is held.
- The last glow is at 135.07 s, and the round leaves 125 ms into the stroke,
  about 135.19 s.
- Measured on its middle, the beam stays at the brightest the video holds until
  135.73 s, dims, and is gone by 135.97 s. That is 0.78 s after the round
  left, and 0.9 s after the glow.
- Over the lavender sky it is pink with a white core. The only red anywhere in
  its textures and materials is `NE_Laser_R`'s ambient, so the ambient colours it
  (*seen*).
