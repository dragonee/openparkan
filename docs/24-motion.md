# Motion — how a machine moves, and what moving costs

A machine's movement is one `Control.dll` control system (the 0x670-byte class
[23-economy.md](23-economy.md) describes) driving a motion body it embeds at
`+0x1b4`. The controller file supplies three things: an **animation state
graph** (section 1), a **parameter block** of speeds and limits (the frame),
and **components** (section 4) whose engines and masses feed the limits. What
follows is read from the code and checked against the 531 shipped controllers.

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured*
is re-derived by `openparkan verify`, *read* comes from the disassembly at the
address given, *guess* fits the evidence and is not established.

## The pieces — *read*

| Where | What |
|---|---|
| `+0x46c` | pointer to the authored block, file +20 (`0x10008ee9`) |
| `+0x470`–`+0x4d8` | the live block: a copy of the authored one that the engine overwrites |
| `+0x100`–`+0x19f` | the current state, a copy of one section-1 record (`0x1000c36f`) |
| `+0x1b4` | the motion body (`0x10014260`); it keeps its own pointers, `+0x1ac` authored and `+0x1b0` live (`0x100143e0`) |
| `+0x1c8` | **velocity**, in the machine's own frame, y forward (body `+0x14`) |
| `+0x1d4` | spin: the fraction of the live turn rate the spin setter wrote, z is yaw (body `+0x20`); the step turns the hull by it × the rate × dt, and the planner tests it as it stands ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)) |
| `+0xf0` | the length in ms of the state step last begun (`0x100058ae`), which the Wizard takes for its dt as property 101 |
| `+0x21c` | the settle angles: the pitch and roll that would stand the hull up (body `+0x68`, `0x1000c576`) |
| `+0x254` | the lean: pitch, roll and yaw offsets in radians (body `+0xa0`, `0x10014e5f`) |
| `+0x354`, `+0x358` | the left and right running gear's mean life (`0x10012a40`) |
| `+0x538` | total mass, kg (`0x1000fac0`) |
| `+0x4d8` | spare payload, kg — the live copy of file +124 |
| `+0x1a8` | the ground's speed factor (`0x1001a450`) |

## Section 1 is the animation state graph — *read*, and *measured*

`counts[0]` states of `156 + 16 × counts[1]` bytes, then a `counts[0]²` table
of floats — transition costs, not the int32 [13-control.md](13-control.md)
once took them for. The loader copies each state whole and keeps its 16-byte
conditions behind a pointer (`0x10001730`).

| Offset | Field |
|---|---|
| +0x00 | flags: bits 0–2 switch on the velocity box per axis, bits 4–6 the spin box |
| +0x04 | flags: bit 0 an **anchor** the planner chooses among (`0x1000524c`); `0x10000` moves by velocity; `0x100000` a fixed step with no motion; `0x1000000` jitters the step ([Playing a state](#playing-a-state--read-and-measured)); `0x10`–`0x80` and `0x400000` how the hull rights itself ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured)) |
| +0x08..+0x0a | the lean: one selector byte per axis, what leans the body about x, y, z ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured), [13-control.md](13-control.md#the-lean-and-triple-6--read-and-measured)) |
| +0x0c, +0x10 | frame pair **A**: first and last frame |
| +0x14, +0x18 | frame pair **B**: first and last frame |
| +0x1c | the blend base toward B |
| +0x20 | the step's fixed length in ms; 0 lets speed set it |
| +0x24 / +0x30 | velocity box, min xyz / max xyz |
| +0x3c / +0x48 | spin box, min xyz / max xyz |
| **+0x54** | **the engine factor** |
| +0x94 | a **use count**: how many times the planner may still choose this state, −1 for unlimited ([below](#a-states-use-count-and-its-request-code--read-and-measured)) |
| +0x98 | the **request code** the state waits for, −1 for any ([below](#a-states-use-count-and-its-request-code--read-and-measured)) |
| 16 × B | the **contacts**, a foot, wheel or leg each: a control point, flags, the group run when it lands. `0x100` makes the state need that point's node intact, `0x200` destroyed (`0x10001107`) — a walker's limping states; `0x2` lays the point's carrier node on the ground ([13-control.md](13-control.md#section-1s-conditions-are-contacts--read-and-measured)) |

A state applies while the machine's velocity and spin lie inside the boxes its
flags switch on, its contacts' nodes are intact or destroyed as they ask, and
its request code matches (`0x10001000`). An anchor that stops applying queues the
cheapest path to an anchor that does (`0x100051c0`); the table's row is the
destination
([Playing a state](#playing-a-state--read-and-measured)).

*Measured:* 1,690 states in 207 controllers. The 4,323 bounds a flag bit
switches on all read min ≤ max; the 5,817 it leaves off are all exactly
−FLT_MAX..FLT_MAX. On `r_l_01` (Small Walking Chs) the boxes read like gaits:
standing within ±0.6 m/s, walking forward 0.6–12, running 12–25 and backward
the same negated, turning in place with the yaw spin between ±0.1 and ±2.28 — a fraction
of the live turn rate, which never passes 1 ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)).

## Playing a state — *read*, and *measured*

A controller runs its states one at a time on a clock of its own (`+0xdc`, in
ms). Each tick, while that clock is not ahead of the game's time, the machine
tick (`0x1000bcf0`, loop at `0x1000c2a5`):

1. has the Wizard run its takt, at the clock's time and not the frame's
   (`0x1000c2d5`: interface `0x201` at `+0x2c`, slot 3), which writes the
   velocity and spin of a machine the AI drives
   ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen));
2. plans, if the current state is an anchor (below);
3. takes the next state off its queue, copies it to `+0x100` and runs its
   action group (`+0x90`);
4. runs one **state step** (`0x10005370`, at `0x1000c38c`), which moves the
   clock on by the step's length.

**How long a step lasts** (`0x10005370`):

| State | Step |
|---|---|
| `+0x04` bit `0x100000` | `+0x20` ms, and nothing is integrated: 420 building states in `fortif.rlb` and one in `system.rlb` (*measured*) |
| `+0x20` set | `+0x20` ms; a velocity-driven state is cut so that speed × step ≤ 5 (`0x1000550e`), the speed the one it moves at, held to its own box |
| `+0x20` = 0 | ((1 − q) × stride A + q × stride B) ÷ speed (`0x100057c1`) |

- **Then** bit `0x1000000` jitters it by up to ±12.5% (30 states), and it is
  held to 0.01–5 s (`0x100057d6`). The step gains
  *step × 0.25 × (r ÷ 65536 − 0.5)*, with r the draw
  ([below](#the-jitter-draws-from-a-pair-of-16-bit-words--read)).
- **Speed** is the largest component of the velocity in the machine's frame, as the
  step finds it, before the integrator, and held to the live top speed and the
  state's box (`0x10005406`–`0x100054ce`).
- **A stride** is how far node 0, the body, moves from a pair's first frame to
  its last. It is measured once per state through the mesh
  (`0x10019df0`), into `+0x58`–`+0x8c`; those bytes are zero in all 1,690
  states in the files.

**What moves the body.**

- A velocity-driven state (`0x10000`) moves it by velocity × step
  (`0x10015920`): the velocity the step finds, turned into the world by the hull the
  step finds, its matrix copied at the step's start (`0x100145b0`), before the
  integrators touch either (`0x10005406`, `0x100058c0`, `0x100058ce`, `0x10005914`).
- Any other state moves it by its blended root stride, (1 − q) A + q B, turned
  into the world (`0x10015990`).
- The attitude and velocity integrators run once a step, with dt the step.
- Between steps the drawn body is interpolated by the phase s (`0x10015a50`).
- The picture adds no second copy of the stride: the pose walk clears the
  root node's translation and keeps its rotation (`AniMesh.dll:0x10008d88`,
  [07-objects.md](07-objects.md#how-the-engine-plays-it--read)).

**The step velocity is a report, not a state.** The move writes the velocity
it used into `+0x200` (body `+0x4c`): a velocity-driven state the integrated
velocity clamped into its own box and turned into the world (`0x10001160`,
`0x10014610`, stored at `0x1001592b`); any other state its world stride ÷ the
step (`0x10015990`). Nothing copies it back:

- the planner tests the boxes against the integrated velocity `+0x1c8` and
  spin `+0x1d4` (`0x100051ef`);
- only the integrator, `SetTangSpeed` (`0x100044a0`) and the step's own clamp to
  the live top speed (`0x10014624`–`0x100146e8`) write `+0x1c8`;
- `+0x200` is read by the property getter alone — 0x27 the vector, 0x28 and 0x67
  its length, 0x66 mass × it (`0x1000deee`, `0x1000df1a`, `0x1000e145`,
  `0x1000e0e1`) — where property 0x23 is the length of `+0x1c8` (`0x1000de5d`).
  Property 0x27 is the velocity the AI's walker has of its own machine
  (`Behavior.dll:0x10014ca9`), so what it times a leg's first point from is the
  speed the machine moves at, not the one it was asked for.

**State bit `0x40000` lifts the limits** (`0x100053f4`, passed to all three
body routines):

- no clamp of the velocity to the live top speed (`0x1001461e`, `0x100158c4`);
- no slope brake (`0x10015681`);
- no turn-rate clamp on the pending turn (`0x10014c02`).

*Measured:* 153 states carry it — 70 in `weapon.rlb`, 80 in `static.rlb` (the
trees and stones) and 3 in `system.rlb`. No chassis or animal state does.

**What the mesh plays** (`0x100059a0`, through `AniMesh.dll`'s interface
`0xb` at `+0x20`):

- **Phase:** s = (t − step start) ÷ step length, held to 0–1.
- **Frames:** A = A₀ + s (A₁ − A₀) and B = B₀ + s (B₁ − B₀)
  (`AniMesh.dll:0x10008b30`).
- **Weight:** w eases from the last step's q to this step's over the first
  quarter: u = min(4s, 1), w = (1 − u) q₋₁ + u q.
- **q** is 1, except on a state that is neither velocity-driven nor fixed in
  length, while the machine moves (speed above 1e-9, `0x1000553e`). There
  q = p + (1 − p) × `+0x1c`, where p = (speed − lo) ÷ D held to 0–1
  (`0x100057a3`). Both are taken over all three axes of the velocity box,
  switched on or not (`0x1000555b`–`0x1000576d`):
  - **lo** is the smaller of the largest |min| and the largest |max|;
  - **D** is the largest ||max| − |min|| — the absolute bounds, their
    difference and its absolute value (`0x100055d4`), then the largest
    component (`0x10001af0`). An axis left off gives 0, and a box that
    straddles zero gives less than its span. D = 0 leaves q at 1.

  *Measured:* 348 states take this branch. All 348 switch on all three
  velocity axes, so lo is finite. On 324 D equals the box's largest span; on
  the other 24 D is 0, and their blend base is 1 anyway.
- **Pose:** each node takes frame A's pose at w = 0, frame B's at w = 1, and a
  blend between ([07-objects.md](07-objects.md#how-the-engine-plays-it--read)).

So a walk plays one stride of animation per stride of ground covered, and the
feet do not slide.

**Which state comes next** (`0x100051c0`):

- **Only an anchor plans** (bit 0; 593 of the 1,690 states). The states
  between anchors play from the queue.
- **An anchor that still applies** queues the path back to itself: a whole
  cycle.
- **Otherwise** it queues the path to the cheapest other anchor that applies,
  and that anchor's use count `+0x94` goes down by one unless it is −1 or
  already 0 ([below](#a-states-use-count-and-its-request-code--read-and-measured)).
- **With none that applies** it is its own destination as if it did
  (`0x1000531a`): a whole cycle back to itself, and a use of its own count. Either
  way whatever was still queued is dropped first (`0x10004f77`). Every anchor of the
  24 `bases.rlb` chassis has a way back to itself (*measured*, 176 of 176). Where there is
  none the queue stays empty and the tick's loop ends without a step (`0x1000c303`);
  of the 592 anchors of the libraries that hold machines only 31 are so, the run anchor of
  `a_a_l1.ctl` and one state of each `fortif.rlb` building's.
- **The path** is the cheapest by Dijkstra (`0x100019d0`).
  - The row is the destination: `table[to][from]` (*measured*: all 826
    zero-cost edges join a state whose B ends where the next one's starts; read
    the other way, none do).
  - A cost of 1,000,000 or more is no edge. The planner compares the scaled
    costs (`0x10001a0e`).
  - At load each cost is scaled (`0x10001790`, called from the loader at
    `0x10008f57`): it is multiplied by 1 + g_v + g_s.
    - g_v is the largest distance, over the velocity axes the **source** state
      switches on, from the centre of the destination's velocity box to the
      minimum of the source's.
    - g_s is the same over the spin box (`0x10001af0` takes the larger of
      three).
    - It is not the gap between the boxes. *Measured:* of the 3,522 edges
      under 1,000,000 in the 531 controllers, the factor changes 1,925
      non-zero costs, by up to ×46.5, and lifts none to 1,000,000. One plus
      the gap between the velocity boxes would give the same factor on only
      776.
    - It is what keeps a gait going (*measured*). On `r_h_02`, 8 of the
      velocity-driven anchors have exits running both ways, and the file ties
      every such exit at 1. Scaled, the exits that keep the direction are the
      cheapest on all 8. At the end of the forward run, state 78 goes on to 85
      at 5, not to the backward run's 79 at 17.

**The hero** (*measured*, `r_h_02` against `R_H_02.msh`):

- **Standing** is state 0: frame 2, 50 ms steps, |vy| ≤ 2 m/s.
- **Starting to walk** plays frames 65→66 or 3→4 in two 125 ms halves (states
  1–2 into the cycle at 9, or 5–6 into it at 33).
- **The walk cycle** is frames 5→13, in third-of-a-frame steps (states 33–44,
  then 9–20). Backward plays the same frames reversed. The walk box is vy 2 to
  10.
- **The run cycle** is frames 18→34, in steps of 4/3 frame (states 73–96). It
  is entered through half-frame transitions, q 0.6, that blend toward pair A,
  frame 2. The run box is vy 6 to 14.
- **Strides:** the body node moves 0.08–0.14 a walk step and 0.46–0.49 a run
  step, and all 72 velocity-driven states stride the way their box runs. A walk
  cycle covers 2.445 and a run cycle 5.674.
- **So** a walk cycle at 5 m/s takes 0.49 s, and a run cycle at the hero's
  14 m/s takes 0.405 s (*derived*).

### The state clock is a single — *read*, *measured* and *heard*

**The control system is handed the computer's uptime and keeps it in a single** (*read* 2026-12-28). The
queue's message 1 and message `0x1c` carry `timeGetTime`'s whole milliseconds less the pauses
([11-effects.md](11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)),
and the control system loads each as a whole number and stores it in four bytes before it calls its own
slot 22 or 24 (`Control.dll:0x1000787a`–`0x10007884`, `0x10007cf9`–`0x10007d03`). So the tick's time
goes by 1 ms on a computer on for under 4.66 hours, by 2 to 9.3, by 4 to 18.6, by 8 to 37.3, by 16 to
3.1 days and by 32 to 6.2.

**What goes wrong is not the reading but the adding.** The tick's own dt is the difference of two such
times (`0x1000bcfd`), a whole number of the clock's steps, and what is worked out from it loses nothing:
each starts where the last ended. A state's step is another matter. Its end is the last end plus its
length, added in singles (`0x100058b4`–`0x100058ba`; the processor is in single precision,
[03-terrain.md](03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured)), so the sum is
**rounded to the clock's step**, and by the same amount every time. The turn, the pull and the move that
the step makes take the length as it is, `+0xf0` (`0x100058ae`, `0x100058c0`–`0x10005914`). So a machine
whose 10 ms step the clock keeps as 8 makes five steps in the time of four, and goes a quarter faster
than its speed. It adds up without end.

*Measured*, by running those instructions in an emulator on made-up clocks, 400 steps each: what the
clock makes of a step, and how fast what it plays goes for its speed.

| the step | whose | to 4.7 h | 2 ms, to 9.3 h | 4 ms, to 18.6 h | 8 ms, to 37.3 h | 16 ms, to 3.1 days | 32 ms, to 6.2 days |
|---|---|---:|---:|---:|---:|---:|---:|
| 10 ms | the L-7f's fast anchor; the 23 lasers and the one round of 500 m/s | 1.00 | 1.00 | **1.25** | **1.25** | **0.63** | never ends |
| 14.3 | the three rounds of 350 m/s | 1.02 | 1.02 | 0.89 | 0.89 | 0.89 | never ends |
| 20 | the two of 250 m/s | 1.00 | 1.00 | 1.00 | **1.25** | **1.25** | **0.63** |
| 25 | 17 rounds, most of the missiles among them | 1.00 | 1.04 | 1.04 | 1.04 | 0.78 | 0.78 |
| 32.8 to 34.8 | the hero's run, twelve to a cycle | 1.00 | 1.01 | 0.99 | **1.06** | 1.06 | 1.06 |
| 35.7 | the Tiny Spider's turn on the spot | 0.99 | 0.99 | 0.99 | 1.12 | 1.12 | 1.12 |
| 50 | the hero standing, three rounds | 1.00 | 1.00 | 1.04 | 1.04 | 1.04 | 0.78 |
| 250 | 14 of the 24 `bases.rlb` chassis, every wheeled and tracked one and the flyers but the L-7f | 1.00 | 1.00 | 1.01 | 1.01 | 0.98 | 0.98 |

A round is a machine too, its state's step cut to 5 m of its flight and held to 10 ms at the least
([above](#playing-a-state--read-and-measured)). A tie goes to the even step of the clock, which is why
10 ms on a clock of 4 is 8 every time and not 8 and 12 by turns.

**On a computer on for 3.1 days a 10 ms step ends where it began** (*derived* from the same run). The
tick's loop runs while the clock is not ahead of the time (`0x1000c717`, and a round's at `0x1000cc71`)
and nothing else ends it but an empty queue, which a round's one state, an anchor with a way back to
itself, never leaves. So a laser's first tick has no end: the game would hang at the first shot. *Not
seen*: no recording's computer is known to have been on for so long.

**All nineteen recordings run by it, and each one's clock is known** (*measured* 2026-12-28). A running hero's
cycle is twelve steps, 5.675 m, which at 14 m/s are 32.8 to 34.8 ms each and 405.4 in all. Rounded, they are
**406 on a clock of 1 ms, 400 on one of 2, 408 on one of 4 and 384 on one of 8, 16 or 32**, by the same run of
the game's instructions. Three things in a recording tell it:

- **His feet**, by ear: they land at the same two states of each cycle
  ([13-control.md](13-control.md#a-footstep-end-to-end--read-and-measured)). The install's own footsteps
  (`Step_hm`, `Step_hs`, `Step_hg`, `Step_ha`, `Step_hf`) are laid against the sound, and every chain of three
  steps and more is fitted for its own period.
- **His legs**, by eye: his own panel draws him in the pose he stands in, so the legs on it go round once a
  cycle. The brightness of 440 cells about them, its slow drift taken off, has a line at the cycle and at half
  of it in any four seconds he runs through; the table has the median over such stretches, one begun every
  half second. It wants no sound, so it reads the recordings whose steps cannot be
  heard.
- **His guns**, by the time between the shots of one that is held, which tells 1, 2 and 4 from 8 and 8 from 16
  ([below](#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)).

| recording | his legs, ms (stretches) | his feet, ms | the clock's step | on for |
|---|---:|---:|---:|---|
| Part 1 (9_rcJkRzgZQ) | **408.0** (655) | 407.8 ± 0.9 | **4 ms** | 9.3 to 18.6 h |
| Part 2 (LjjOqRyCV7o) | **407.5** (203) | 410.5 ± 1.2 | **4 ms** | 9.3 to 18.6 h |
| Part 3 (UfyUzq8k2kY) | **408.0** (224) | 409.4 ± 1.3 | **4 ms** | 9.3 to 18.6 h |
| Part 4 (Qqs8_i9IeUU) | **408.0** (380) | 408.0 ± 0.3 | **4 ms** | 9.3 to 18.6 h |
| Part 4.5 (C9kZR__WpIQ) | **408.0** (466) | 408.2 ± 0.5 | **4 ms** | 9.3 to 18.6 h |
| Part 5 (PfAg6zSe-yM) | **400.0** (90) | 399.4 ± 1.0 | **2 ms** | 4.7 to 9.3 h |
| Part 6 (-yNnsqudMzw) | **400.0** (247) | 400.0 ± 0.3 | **2 ms** | 4.7 to 9.3 h |
| Part 6.5 (9SBZOCWv_vE) | **384.0** (75) | 385.1 ± 1.0 | **8 or 16** | 18.6 h to 3.1 days |
| Part 7 (SClHxo5ydjQ) | **384.0** (217) | 384.4 ± 0.4 | **8 ms** | 18.6 to 37.3 h |
| Part 8 (Q5lESz4E-dw) | **384.0** (3) | 383.3 ± 0.5 | **8 ms** | 18.6 to 37.3 h |
| Part 9 (jCwaTHDE8RM) | **405.5** (252) | 405.1 ± 0.9 | **1 ms or less** | under 4.7 h |
| Part 10 (hR6FlNr1H38) | **406.0** (207) | 406.7 ± 0.7 | **1 ms or less** | under 4.7 h |
| training mission 1 (9wNogdbFvec) | **399.5** (116) | none heard | **2 ms** | 4.7 to 9.3 h |
| training mission 2 (VUOXXTEuxeQ) | **400.0** (96) | none heard | **2 ms** | 4.7 to 9.3 h |
| training mission 3 (DW8XuX10y0U) | **400.0** (152) | none heard | **2 ms** | 4.7 to 9.3 h |
| training mission 4 (xoPlGMdKVSY) | **400.0** (208) | 400.2 ± 0.6 | **2 ms** | 4.7 to 9.3 h |
| *The Arrival* (GOg6Dy_K-F8) | **400.0** (168) | 399.6 ± 1.5 | **2 ms** | 4.7 to 9.3 h |
| *Outflanking Maneuver* (1X-DyyPw0_w) | **384.0** (179) | 384.3 ± 0.9 | **8 ms** | 18.6 to 37.3 h |
| *Unstable Equilibrium* (CxlS0fqCI5M) | **384.0** (190) | 383.0 ± 1.6 | **8 or more** | over 18.6 h |

- **The controls are the two whose clocks were known.** The effects had put Part 6's at 2 ms and Part 7's at 8
  ([11-effects.md](11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)), by
  sparks and by a plume, and the hero's feet, legs and guns say the same by three other roads. The hero of Part
  7 covers 14.8 m a second at a speed of 14.
- **Part 9's L-7f is a third.** Its fast anchor is the 10 ms one, and it crosses 454 m in the time its 28.65 m/s
  takes, to 0.3 s
  ([above](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)): on a clock
  of 4 or 8 ms it would have come 3 s early.
- **What 8, 16 and 32 share is the cycle**, so a gun tells those apart: the cannon of Parts 7 and 8 fires every
  280 ms where 16 would make it 289, and *Outflanking Maneuver*'s cannon goes as fast as 278 ms and 16 has none
  under 288. *Not told apart*: 8 from 16 in Part 6.5, whose only gun heard is the bunker's, every 2.27 s, and 8
  from more in *Unstable Equilibrium*, which has none.
- **A recording's clock is one from end to end**, wherever it was heard or seen in more than one place, through
  the loads as well. A load puts back the clock of the save, so the saves were made in the same sitting
  (*inferred*). The gun Part 2's player holds keeps to 4 ms from 3:50 to 22:19.
- ~~Part 4.5's is 1 or 4, Parts 1, 2, 5 and 6.5 hold no train long enough, and 6.5's stretches by no more than
  2%.~~ The last was read off the bunker's gun, whose 2% are its frames' and not its clock's.

**And two are seen to hop** (*measured* 2026-12-28). What is drawn between two steps goes by the tick's
time, so a machine in even motion moves by 16 ms and now and then by a step more. The hero flies the
same chassis, an L-2f, in two recordings, and how far the ground under it shifts from one frame to the
next at 60 a second, over the running median, in the stretches where he holds it steady, is:

- **Part 7**, 15:31.5 to 15:39.3: of 162 frames 149 at 0.99 ± 0.03 and 13 above them, 1.45 at the
  median, one in 12.5. 16 ms and 24 are 1 and 1.5, one in 11.8.
- **Part 3**, 17:35 to 17:50: of 400 frames 338 at 1.00 ± 0.02 and **62 at 1.24**, one in 6.5. 16 ms and
  20 are 1 and 1.25, one in 5.9: a clock of 4 ms, as his feet have it.

**What that does to what the docs read off a recording** (*measured* 2026-12-28, as a sweep). Of some 400
paragraphs that name a recording and a time or a speed, most give a time of day in the video, and most of the
rest what goes by dt or by a whole clock: a radar's scan, a power tick, ore, research, a message, the sky, a
briefing's camera. **49 measurements go by the state clock.** The control for the sweep is the ones known
beforehand, the hero's cycle, Part 9's 454 m and the guns' strokes of [29-weapons.md](29-weapons.md), all of
them in it. Each was reckoned again on its own recording's clock:

- **31 are within 1% of what they were**, two of them perhaps within 2.3%, and nothing is to be put right in
  them: 19 of machines of 250 ms steps, the transport's, the helicopter's, the L-2f's and the raider's among
  them (Part 6.5's marks at the bridge the one of the two, should its clock be 16); Part 9's five of the L-7f,
  whose clock is the one that keeps 10 ms; two of a construction's states; the winged SSM's 9.7 s, whose step of
  50 a clock of 2 holds; and the medusas' spits, a Transformer's walk (the other), a deflector's vanes and a
  door.
- **Two are 5.6% too fast, and no conclusion turns on either.** The hero's speeds across the Light Tower's line,
  read off his places in Part 7, are what he covers and not what the tower's score is handed, the velocity of
  his step: 10.9, 13.7 and 14.8 m/s are 10.3, 13.0 and **14.0**, the last the most he can do, and the score
  passes its bar at 567.0 s as before
  ([29-weapons.md](29-weapons.md#how-far-a-gun-tower-fires--read-measured-and-seen)). His 10.4 m/s across the
  Transformer's in Part 8 is 9.8, and its bar 158 m for 157, the first flash at 155.
- **Six are guns**, late by their frames
  ([below](#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)). One bore a conclusion that
  was wrong: Part 6.5's bunker, whose 2% this project took for the most its clock could stretch by, where that
  clock has the hero cover 5.6% more.
- **Nine are the hero on foot** where he is 1.4% fast, at 2 ms, or 0.6% slow, at 4, and none is read finely
  enough to be moved but two: he covers 14.3 m/s past C03 M01's factory (Part 5) and 14.1 by *The Field Base*'s
  radar, where 14.2 is wanted. The last of the 49 is his cycle itself.
- **What was left over is not the clock's.** *The Field Base* ran at 2 ms, which keeps a step of 250 whole, so
  its transport's round, slower than the engine's until 2026-12-24, owed it nothing
  ([23-economy.md](23-economy.md#a-transports-round--read-and-seen)); nor does the 0.5 s by which Part 6's
  missile is quicker than the read's.
- **Run on their own clocks** the engine agrees with one a little better and with one a little worse: at 7 hours
  its medusa spits every 0.841 s where a fresh clock has 0.85 and the recording 0.839; at 12 its L-2f flies Part
  3's Route in 17.9 s, its middle in 8.95, where a fresh one has 17.7 and 8.75 and the recording 17.1 and 9.0.
  At 24 its Light Tower opens on the hero 123.9 m off, and on a fresh one 123.7, against 121. The transport's
  round is 87.4 s at 7 hours and 90.9 on a fresh clock, by two ways the search drew, 403 and 432 m to the mine,
  and not by the clock.

**No constant of the engine's was fitted to a skewed recording** (*measured*, a sweep of its 98 comments that
name a recording and a time, and of every `STAND-IN`). What was fitted to one is a colour, a place or a picture;
every speed, step and stroke is read. What the recordings bound in a test is among the 49.

**What else keeps the clock, and how** (*read* 2026-12-28, as a sweep). A `DWORD` of milliseconds
reaches the processor as eight bytes, the upper four zero, and every `fild` of the install's modules,
1395 in 14 of them, was listed with where its number comes from and where it goes. The controls are the
two known sites, the effect manager's (`Effect.dll:0x10003d68`) and the control system's.

| what | how it keeps the time | on a clock of 8 ms, and of 32 |
|---|---|---|
| a machine's tick, message 1 (`Control.dll:0x1000787a`) | a single; dt a difference of two (`0x1000bcfd`) | 16 and 24 ms at 60 frames a second; 0 and 32. **A tick of under 1 ms returns at once** (`0x1000bd09`), so at 32 every other frame plays nothing |
| the state clock `+0xdc` (`0x100058b4`, `0x100053d7`) | a sum in singles | the table above |
| the root's motion, the lean, the camera's jolt | the step's own length, whole | so many a step, and the steps come fast or slow with the clock |
| the ground contact's dt (`0x1001b41b`), message `0x1c` | the tick's | a fall takes its true time; 0 moves nothing |
| the Wizard's takt and the behaviour's slot 7 | the state clock, made whole again (`0x1000c2cb`, `0x1000c2e7`) | its walk points come due by the clock, so a unit that goes too fast for them is slowed where it is asked to be |
| a turret under a target (`0x1002752e`) | its step ends with the state's, and its dt is the difference | it turns at its own rate; the hull under it does not |
| an item's step: a door, a rotor, a dish (`0x10022180`) | a sum in singles | a building's within 0.4% of its length on any of them. The wheels and rotors within 4% at 8 ms, but the M-42t's belts are 9% fast and the S-42t's, steps of 4.5 ms, turn at 0.56 of their rate; at 32 both all but stop ([28-chassis.md](28-chassis.md#what-a-devices-value-turns--read-and-measured)) |
| a gun's stroke and its wait (`0x1002a085`) | a sum in singles, but for what waits for a frame ([below](#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)) | its steps within 4.2% on all 152 guns, the 100 ms one's 96; the hero's cannon at 60 frames a second 4.6% slower than on a clock of 4 |
| a gun's lock, the capacitors, the shields, the repair, the burn of the ground | dt, a difference | nothing; the 219 to 281 ms between two power ticks are counted from the last |
| a radar's scan, a wreck's end (`0x100243e0`, `0x100110c8`) | the time plus a wait, once each | half a step early or late, once |
| a round's seeker (`0x1000cd83`) | 1000 over dt | **on a tick that has not moved it divides by 0** (below) |
| the pose of the body, `0x100059a0` | the time less the step's start, over the step's length as it is | the hops above; a step cut short is left at 0.8 or 0.95 of its way and the next begins at its end |
| the effects | a single | [11-effects.md](11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen) |
| the behaviours' own takts, their tasks, timers and mines (`Behavior.dll:0x10001696`, `0x10018afc`, `0x1001ae0e`, `0x1002d068` and nine more) | whole; the difference is taken first | nothing |
| the Wizard's curve (`Wizard.dll:0x10002f5e`) | whole, the same | nothing |
| the collision pass (`Control.dll:0x1001c040`) | whole, handed on to a building's own pass and used by none | nothing |
| a key's ramp ([14-controls.md](14-controls.md#a-row-that-stays-down--read)), a material's track, the clans' AI | whole (`World3D.dll:0x10010c86`, `0x1000325c`; `ai.dll:0x100017ae`) | nothing |
| the sky, its day and its layers, the water, the snow, a door's 5 s, the sounds | whole (`Terrain.dll:0x1007049a`, `0x1007abaf`, `0x1002cbb1`, `0x100735a8`; `Ngi32.dll:0x1000ca49`) | nothing |
| the briefing's camera and its waits | whole (`services.dll:0x100058cc`, `iron3d.dll:0x1002f165`) | nothing |
| the menus' fades, the credits and the turning models of the panels | a single, from the timer's slot 2 (`iron3d.dll:0x10006e72` and 32 more) | a wait of 20 ms, the credits', is over a frame early on every frame of 24 |

No number of these is a double, and none is signed. A physical model, the module's third kind of object,
takes its dt the same way (`0x1003089b`), but no module asks for its maker, `LoadPhysicalModel`.

**A guided missile on a tick that has not moved is asked for a turn that is no number** (*read*, and run
in an emulator). A round's tick has not the machine's test for 1 ms. Its steering is the angle to its
target times 1000 over dt, held to the round's turn rate; over 0 that is the full rate about x and z,
and about its own axis, where the angle is 0, it is 0 times infinity, which the hold lets through
(`0x1000cd9b`–`0x1000ce3b`). With 8, 16 and 24 ms the third is 0. The next step turns the missile by it
with no test between (`0x10014b41`–`0x10014deb`). It takes a frame shorter than the clock's step: every
other one at 60 a second on a computer on for 3.1 days, or any past 125 a second on one on for 18.6
hours. What the eye would see is *not established*.

**openparkan** adds as the game does since 2026-12-28 where `--uptime HOURS` is given: the state clock
of every machine, its guns' strokes and waits, and the flight of every round, so that the hero's cycle
is 400 ms at 7 hours, 408 at 12 and 384 at 24
(`a_running_heros_cycle_is_as_long_as_the_clocks_step_makes_it`), and he covers 5.6% more ground. Its guns
wake by the tick's time as that clock has it
([below](#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)). Left
alone it is a computer just switched on, whose clock adds as it is, and nothing differs from before: the
game's own is within a sixteenth of a millisecond a step for a computer's first 35 minutes. A step the
clock is too coarse for takes one of the clock's, where the game's has no end. What is drawn between two
steps goes on the play's own clock, so nothing hops; and the items and a construction's states keep
their lengths.

### A held gun loses what its frames leave over — *read*, *measured* and *heard*

A component's step that has no length ends where it began, and the driver begins the next **at the tick's own
time** (`Control.dll:0x1002d2ad`–`0x1002d2d3`); one with a length begins where the last ended. A shot has two
such steps: the one the round leaves in, and the wait of a gun whose value 3 is 0
([29-weapons.md](29-weapons.md#the-guns-takt-a-stroke-then-the-interval)). So each time the second half of the
stroke waits for a frame, and the time to the next frame is lost. *Measured*, by running the same steps on a
frame every 16.683 ms, a gun held down, the mean between one shot and the next in ms:

| the gun | its figures | 1 ms | 2 ms | 4 ms | 8 ms | 16 ms | heard |
|---|---:|---:|---:|---:|---:|---:|---|
| the hero's cannon | 250 | 266.9 | 266.9 | 266.9 | **279** | 289 | **266.88 ± 0.03** (Part 10, 660 shots), 266.94 ± 0.06 (Part 6), 267.02 ± 0.05 (Part 4), 266.86 ± 0.08 (Part 3); **280.05 ± 0.09** (Part 7), **280.06 ± 0.15** (Part 8) |
| his laser | 450 | 461 to 464 | 456 to 459 | 456 to 457 | **467** | 480 | 462.8 ± 0.3 (Part 10); 460.0 ± 0.5 (Part 6); 457.3 ± 0.5 (Part 4), 456.4 ± 0.7 (Part 3); **467.08 ± 0.06** (Part 7), 466.9 ± 0.2 (Part 8) |
| `o_gun_la_01`, the one gun of `gun_can_02.wav` | 500 | 510 to 513 | 513 to 515 | **508** | 517 | 529 | **507.1 ± 0.4** (Part 2), 506.0 ± 1.2 (Part 4); 514.7 ± 0.1 (Part 5) |

The two figures of a cell are for frames that keep to the refresh and ones a millisecond or two uneven. So the
hero's cannon, four shots a second by its figures, fires 3.75 at 60 frames a second and 3.57 on a computer on
for a day. Two animals' guns read off the picture are the same: a small spider's spits begin 3.34 s apart where
its figures make 3.33 (Part 6, 2:21.60, 24.95, 28.28, 31.62, 34.95 and 38.30), and a medusa's 0.839 for 0.833
(VUOXXTEuxeQ, twelve from 3:21.27 to 3:30.50); on a clock of 2 ms the first wants 3.337 and the second 0.836 to
0.840.

**openparkan**'s guns have run the driver so all along, and fired the cannon every 266.7 ms. What `--uptime`
left out was the tick's own time: on a clock of 8 ms it is 16 or 24 on from the last and not 16.683, so the half
stroke of 128 is not always eight frames. Since 2026-12-28 a gun reads it off that clock, whole milliseconds in
a single, and the cannon is 279.6 at 24 hours and the laser 456 at 12, where they were 266.9 and 450
(`a_held_guns_shots_fall_as_far_apart_as_the_recordings_have_them`).

### The state a machine starts in — *read*

The constructor (`0x10006bf0`) puts the state **index** at 0 (`0x10006d19`) and
zeroes the current-state copy at `+0x100`, except that it writes `0x10001` into
its `+0x104` — anchor, and moves by velocity (`0x10006d43`, `0x10006d49`). So
the record the machine begins with is not a state of the file at all, and its
own use count, zero, stops it applying ([below](#a-states-use-count-and-its-request-code--read-and-measured)).
On the first tick the planner therefore plans from index **0** to the cheapest
anchor that applies, and the machine plays the path to it. The loader writes
neither field. *Read*, enumerating every access to the two displacements in the
module: `+0xfc` is written by the constructor and by the pop off the queue
(`0x1000c317`, `0x1000cc1a`), and `+0x100` by the constructor alone. The one
other write to each (`0x10029584`, `0x10029562`) is in another class's
constructor, whose vtable is `0x1003cbd8`.

So "the machine starts in state 0" is right as the graph's **source**, and
wrong as the state it plays: the first state it plays is whichever anchor the
plan reaches.

### A state's use count and its request code — *read*, and *measured*

The last two dwords of the 156-byte record are the two things that can stop a
state applying, and the applicability test reads them one after the other
(`0x1000112c`–`0x10001147`):

- **`+0x94`, the use count.** A state whose count is **0 does not apply**, ever
  again. The planner spends one each time it picks a state as its destination
  anchor: −1 is left alone, 0 is left alone, anything else goes down by one
  (`0x100052fd`–`0x1000530f`). Nothing else writes the field, so a finite count
  is a state the machine may take that many times in its life.
- **`+0x98`, the request code.** A state applies when its code equals the
  controller's current one, or when the state's own is −1
  (`0x10001136`–`0x10001147`). The controller's is at `+0x1ac`, `IControl`
  slot 19 sets it (`0x10004800`), and **the constructor starts it at 0**
  (`0x10006ecf`, where `ebx` is the zero the constructor clears at
  `0x10006bfc`) — not at −1.

*Measured*, over the install's 1,690 states:

| `+0x94` | states | where |
|---:|---:|---|
| −1 | 1,607 | everything else |
| 30 | 80 | 15 `s_stn_a_*` stones and 65 `s_tree_a_*` trees |
| 20 | 2 | `bm_b_04` and `bm_m_04` in `weapon.rlb` |
| 10 | 1 | `mtcheck` in `system.rlb` |

All 83 finite counts sit on **anchors**, which is the only place the planner
spends one, and every one of them is its controller's state 0. The 80 in
`static.rlb` are the whole of a **one-state** controller, each a 500 ms step, so
the count is a lifetime: 30 steps, 15 seconds, and then the only anchor there is
no longer applies and the machine stops planning. `mtcheck` has two states and
the two `bm_*_04` rounds three.

*Measured* for `+0x98`: 1,510 states ask for no code; the other 180 are the
`fortif.rlb` building controllers' — 30 controllers of 14 states each, with
codes 0, 1, 2, 6, 8 and 10 opening exactly one state apiece
([32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)).
Since the controller starts at 0, **the state a finished building applies from
the start is the code-0 one** — the state that stops the construction ray — and
the other five wait for the construction task to send their code.

### The jitter draws from a pair of 16-bit words — *read*

The generator bit `0x1000000` draws from is inlined at the jitter itself
(`0x100057de`–`0x1000582f`), over two 16-bit words laid side by side in one
dword at `0x10042230`:

    s₀ ← (s₀ << 1) xor s₁        then        s₁ ← (s₁ >> 1) xor s₀

and the draw r is the new s₁, an integer 0–65535, scaled by 1/65536 (the float
at `0x1003b374`; the 0.25 at `0x1003b378` is the ±12.5%). It is **not**
`rand()` — no call is made at all — and not an xorshift over 32 bits.

**It is seeded, once, at load.** A static initialiser at `0x10006330` writes
the whole dword from `ngiGetClocks` (`NGI32.dll` ordinal 52, `0x100045b0`:
`QueryPerformanceCounter`, or `rdtsc` when the module's flag `0x20000` is set),
and it is reached through the module's `_initterm` table — the pointer sits at
`0x1003e160`, inside the range `0x1003e000`–`0x1003ed78` that `0x10034166`
walks. That matters: **all-zero is a fixed point of the recurrence**, so
without the seed every jittering step would come out at exactly −12.5%.

The same generator is inlined a second time, with its own words at
`0x10043228` and its own seeder at `0x1000dc20`, in the machine tick
(`0x1000c74a`) — there it jitters the interval between life updates, not a
step.

## A driven machine's step, and what holds a big flyer at a creep — *read*, *measured*, and *seen*

**The Wizard writes, the planner tests, and only then the step holds** (*read* 2026-12-24).
For every state step the machine's tick calls the Wizard's takt with the step's own time
(`Control.dll:0x1000c2d5`), then the planner (`0x1000c2f6`), then the step (`0x1000c38c`).
`SetTangSpeed` stores what it is handed as it stands (`0x100044d7`–`0x100044e8`), and what holds
it to the live top speed is in the step (`0x10005406` → `0x10014624`–`0x100146e8`, and again at
`0x100158f2`). So **the planner tests the velocity the Wizard asks for, not the one the
machine can do.** This page had the reverse, that the step holds the tested velocity in place
(2026-12-15), which is so of the word and not of the order.

- **The step's velocity is the one it finds**: held to the live top speed, then to the state's
  box, and turned into the world by the hull as it stood before the step turned it
  ([Playing a state](#playing-a-state--read-and-measured)). The step is cut by that
  velocity too, so a slow anchor's is as long as the file has it.
- **The hull the Wizard sees is the one last posed**, at the end of the last frame or the start of
  the last step (`0x100059a0`, handed on at `0x10005a85`). So at the first takt after a long
  step a hull still has the last frame's share of its turn to go, turns by it again, and
  comes back: a step or two of 250 ms before its velocity lies along it to a degree.
- **The walker has its machine's velocity from property `0x27`**, the step's own
  (`Behavior.dll:0x10014ca9`), so a unit held slow and planned again has its first point
  timed from the slow speed.

**A slow anchor lets go only of a velocity inside the fast one's box.** `r_b_07.ctl`, the L-7f's
chassis, has four states, all anchors moved by velocity (*measured*):

| state | forward, m/s | across | up | step |
|---:|---|---|---|---|
| 0 | −4 to 4 | ±0.5 | ±15 | 250 ms |
| 1, 2 | 4 to 5 | ±0.5 | ±15 | 750 ms |
| 3 | 5 to 30 | ±0.5 | ±15 | 10 ms |

The way up is 0, 1, 3 and the way down 3, 2, 0, and 1 and 2 lead to each other. Asked for more than
30 forward, 15 up or down, or half a metre a second across, none applies, and the machine keeps to
the cycle it is in: from 3 it goes on at its live top speed, 28.65 on *The Dead City*, and from the
others at 4 or 5 m/s. A flyer in the open is often asked for more. The monster, `42_mons`, rides on
its body sphere 29.7 m over the ground, where its points stand 15 over it, so each point asks it down
by 15 m in the 0.7 s it is timed at, and 20 to 30 m/s on the curve; behind its points, it is asked for
30 to 60 forward. It is held from the start of a leg until a step falls where both are inside, most
often after its walk is planned again from where it stands.

**Against the recording** (*seen*: Part 9 of the let's play, jCwaTHDE8RM; the monster's red cross on
the satellite map, four frames a second, a pixel 6.6 m, the clans' clock the video's − 74.5 s). The
second raid sets off from (599, 1449) at 5 m/s, two pixels in 3.8 s, and only then goes to 28; it
is at (248, 1120) at 936.75, creeps the first 20 m of the next leg in 4.0 s, and goes on at 28. So
**the time is lost at the ends of the legs**, in the slow anchors, and not on the way: over the
454 m between the two the recording and the engine of before agree within 0.3 s.

| the second raid, s | recording | engine before | with the planner as read, six frame rates | and since 2026-12-27, the same six |
|---|---:|---:|---|---|
| the order to (248, 1120) | 31 to 33 | 38.0 | 34.0 to 37.8 | 29.7 to 33.7, and 35.5 |
| there to (249, 1079), the end of a leg and the start of the next | 6.3 | 4.2 | 4.6 to 9.3 | 6.2 to 9.0 |
| on to (291, 520) (the control) | 20.5 | 20.2 | 20.0 to 20.8, and 24.5 | 20.0 to 21.4, and 24.0, 26.0 and 33.2 |
| on to (641, 247), the ends of two legs | 31.3 | 24.4 | 29.6 to 38.4, and 43.8 | 30.8 to 34.8, and 45.6 |
| on to (880, 184) (the control) | 8.8 | 8.8 | 9.0 to 9.2 | 8.8 to 9.0 |

The last column has the lean and the stones at their model's size, below. The engine's second raid is played with the bunker the player's and brought down by hand at 142 s, and the
monster kept whole, so that it lives to be sent again; both engines alike.

*Measured on openparkan's engine*, over ten instants of the order: the first 20 m of the leg from
(248, 1120) take 1.5 to 2.0 s with the planner of before, and 1.6 to 4.0 since, two of the ten held at
5 m/s all the way as the recording's is
(`c04_m02s_monster_may_creep_over_the_first_twenty_metres_of_a_leg_as_the_recordings_does`).
Which draw a leg gets turns on where the steps fall against the order, so on the frame rate and the
instant, and no two raids take the same time.

**The second raid's first leg goes as the recording's, and two things had held it** (*read* and
*measured* 2026-12-27, on openparkan's engine over 200 draws of the takts, the start within 3.3 m and
the instant of the order, against the recording's mark, followed at 60 frames a second and good to a
map pixel, 7.07 m). Seconds at the median, the least and the most in brackets:

| metres along, from (599, 1449) | under it | recording | the engine of before | the points alone | the lean alone | both |
|---|---|---:|---:|---:|---:|---|
| 60 to 128 | flat ground | 3.2 | 3.4 | 3.4 | 2.9 | 2.9 |
| 128 to 173 | `s_stone_11`, a flyer's points at z 179 to 188 | 4.0 | 5.9 | 5.9 | 4.6 | 4.6 (3.6 to 6.0) |
| 173 to 217 | ground, and up to `s_stone_12` | 6.0 | 6.7 | 6.3 | 6.5 | 6.5 (4.4 to 12.2) |
| 217 to 262 | `s_stone_12`, as it is drawn | 2.5 | 2.1 | 3.1 | 3.5 | 3.6 (1.7 to 10.4) |
| 262 to 302 | past the edge one sees | **1.8** | **4.9** | **1.5** | 4.2 | **1.6** (1.4 to 7.4) |
| 302 to 440 (the control) | a hillside | 6.5 | 6.5 | 7.1 | 6.8 | 6.4 (5.7 to 8.0) |
| 60 to 440 | | **24.0** | **29.8** (27.4 to 33.1) | 27.4 | 29.0 | **25.8** (21.7 to 40.2) |

- **A flyer's points stand over a scaled stone at its model's own size** (*read*,
  [Finding the ground](#finding-the-ground--read)). `s_stone_12` is placed at 0.7. The engine had the
  points over it end where it is seen to, some 270 along, and its flyer dived there from z 198 to 75, 4.4 s
  between two points 20 m apart. As read they stand at 222 down to 178 from 200 to 320 along, and the
  hillside is up to 102 by then: half the drop, and in the recording's own slow stretch, 322 to 352.
- **The lean turns part of a climb into speed ahead**
  ([The lean steers](#the-lean-steers-a-driven-machine--read-measured-and-seen)), which is what the first stone wanted.
- **Neither alone will do.** Taken root mean square over eight marks from 128 to 440 along, no draw of the
  200 comes within 1 s of the recording on the engine of before, one does with the points alone, none
  with the lean alone, and 51 with both, the nearest to 0.23 s. What is left of the median, 1.8 s, is
  inside the draws: one in sixteen is as quick as the recording's or quicker.
- **The game strikes the stones, and pushes the flyer off them** (*seen*). The recording's mark is 11 to
  12 m off the line from 192 to 212 along, a pixel and a half. The engine's is 3.9 off at 203 at the median, over
  8.2 on one draw in ten and 12.5 at the most, so most draws are struck less than the recording's was.

~~No draw of the 200 passes the far edge as the recording does, and no one height over a stone will do: at
40 over its top in place of 100 the leg takes 21.9 s and at none 17.4.~~ — *corrected* 2026-12-27: it was
the stone's outline that was wrong, and not the height over it.

**The first raid agrees too.** From its order to (1434, 805) the recording takes 89.4 s, and the engine
78.8 to 100.4 over 16 frame rates, 87.2 on average, where it took 81.4 with the planner as read and 73.6
before that. The bunker, handed to the player, falls at 145.4 to 166.7 s, 154.8 at the median of the same 16,
where it was 147.0 and 139.3. **The recording's falls at 155.8 s** (*seen*): its flag is on the satellite map in
the frame at 230.30 s of the video and gone from the next. All of it is the lean's: the points alone leave
it at 147.0.

- **The lean makes it slower, not quicker.** The speed ahead it adds is on top of a velocity already near
  the fast anchor's 30 m/s, and takes it over: from the order to 131 s the monster is in its slow anchors for
  15.4 s on average over the 16, and was for 10.1.
- **Its creeps have a longer tail** (*measured* 2026-12-27, 200 draws of the leg from (248, 1120), of which 156 start
  short enough of it to be timed). From 146 to 600 m along, in the open, the monster takes 16.3 s at the
  median with the lean and without, and from 41 to 600 20.2, against the recording's 20.5. But 40 of the 156
  take over 22.5 s with it, and 8 without: it creeps on past the first 22 m. The recording's four seconds are
  the commoner case, and one flight does not tell how common.
- **The raid's end had nothing to find.** From 374 m off, where the engine's monster drops its first bomb,
  the recording's bunker stands 3.6 s and the engine's 3.5 to 3.8, on either engine; the monster is
  293 to 299 m off as it falls, and the engine's 290 to 315.
- ~~It is not in the set-offs, for with each held to 4.0 s at the least the 81.4 would be 83.4.~~ —
  *corrected* 2026-12-27: it is in the slow anchors, which hold a leaning flyer for longer than those 4 s.
- **The soundtrack tells nothing.** The gun's sound, `H_fire_prifle.wav`, the bomb's, `hit_mis_metal.wav`, and
  its engine's, `eng_mis.wav`, laid against the recording from 120 to 245 s, match no instant of the raid's
  last 15 s better than one outside it, 0.07 to 0.17 of a perfect match; a door's, `f_door_move.wav`, is
  found at 0.97 in the same stretch. A sound the game moves and pitches need not match its file, so this
  does not say they are not there.

**Mission 04's opening is on an edge the change crosses** (*measured* on openparkan's engine). The
helicopter's first escape has it over the Small Generator's roof, at z 171, as the escape's 20 s run
out ([31-packages.md](31-packages.md)), 12 cm from the seam of the roof's nodes 17 and 20. Node 20
has a hall-way vertex and it is put there; 17 has none and it is left in the air. The engine of
before had it on 20 in 150 draws of 150, and since it is on 17 in 150 of 150: one place, not 150.
~~Moved 12 cm over the seam as the time runs out, each engine does as the other did, the escape over
at 43 and 52 s on 20 and at 113 to 124 on 17. So it takes the two buildings 261 s after its order at
the median, where it took 211. Which side the game's is on is not known.~~ **The seam is the game's
too, and on the wrong side of it a flyer goes on to a new point, and does not lose 70 s** (*read*
and *corrected* later the same day): the 70 were the engine's, which left the walk empty for a frame
as the time ran out and so walked the helicopter out of the generator's hole at 7 m/s
([31-packages.md](31-packages.md#which-paths-a-unit-leaves-a-building-by--read-and-measured)). As
read, the escape is over at 38.7 to 56.4 s over 150 draws of the takts, 44.8 at the median, and the
two buildings are taken 166 to 230 s after the order over 150, 198.9 at the median where it was
263.0, the second 78.4 s after the first at the median against the recording's 80.5. The recording's
helicopter never met the seam: its first point lay in the open. From the recording's own start, one
run each, the factory is taken in 85.8 s, where it was 85.4, against 89.5, and the Research Center
63.4 s after it, where it was 78.1, against 80.5: farther off than before, and inside the 63.8 to
91.1 of the search's own draws to within half a second
([31-packages.md](31-packages.md#against-the-recording--seen)).

**With the lean** (*measured* 2026-12-27, on openparkan's engine) the T-2 has its nose down as it flies ahead, so
part of its speed comes out as climb: over 20 draws of a 242 m go it rides 4.0 m over the line of its points
at the median, 3.0 to 4.8, where it was within half a metre of it, and takes the same 23.0 s. The two
buildings are taken 171.9 to 299.1 s after the order over 150 draws, 211.3 at the median, where 60 draws of
the engine without it take 173.2 to 227.2, 209.2 at the median. The opening escape is over at 39.5 s at the
median of 150 draws and at 38.5 on the same without the lean, but takes over 60 on 14 of them, and 3
without: the 20 s run out on it a second time, 4 to 30 m short of its point, on 25, and 11 without. The
one escape on a recording, its first point in the open, does not tell the two apart. From the
recording's own start, one run, the factory is taken in 85.8 s, as it was, against 89.5, and the
Research Center in 84.0, where it was 63.4, against 80.5.

**The engine** (2026-12-24) runs the Wizard's takt before each state step, with the hull last
posed, plans on what it writes, velocity and spin, drops the queue where none applies, takes a step's
velocity and length as read, for a commanded machine too, and hands the walker the step's
velocity. **A machine with no box to be held in is the control**: Mission 03's transport, one
state of 250 ms, takes, in the test's one run, 90.7 s from one unloading's start to the next, where it took 88.4, and
70.7 from the end of one to the next's start, where it took 68.4, against the recording's 90.7 and 70.6
(`mission_03s_transport_round_takes_the_recordings_time`); with the lean, 90.9 and 70.4. It crosses the land between its two exits
in 12.8 to 14.5 s on 17 walks of 20 and in 15.8 to 17.6 on three, against 13.5 to 14.6
([23-economy.md](23-economy.md#a-transports-round--read-and-seen)).

## The engine factor is the state's — *read*, and *measured*

The factor at `+0x154` in the engine draw (`0x100266e1`) is **state +0x54**,
copied in with the rest of the current state. So an engine draws

    power × (largest |velocity| component ÷ largest |authored top speed| component)
          × the current state's factor × dt

and a machine standing in a factor-0 pose draws nothing, whatever its engines.

| Factor | States | Where |
|---:|---:|---|
| 0 | 1,144 | idle poses; **every** state of the hero chassis (105) and of four of the five animals |
| 1 | 496 | walking and turning, and the single state of every one-state chassis — all the wheeled and tracked ones and most flyers |
| 1.5 | 29 | `r_l_01` (8) and the `a_a_l1` animal (21) |
| 2 | 21 | `r_l_01` (12), `r_m_01` (8), `a_a_l1` (1) |

So **the hero on foot spends no energy walking**, and neither do most animals.

## Speed is a target approached at a fixed acceleration — *read*

Each state step (`0x10005370`, dt = the step's length, held to 0.01–5 s:
[Playing a state](#playing-a-state--read-and-measured)) the
velocity integrator (`0x100153c0`) moves each axis of the velocity toward
*command × live top speed* by at most *live acceleration × dt*, stops at the
target, and clamps the result to the live top speed (`0x10016810`). The
command is the body's `+0x08` triple, `IControl` `+0x1bc`, and `SetTangAccel`
(`0x100043d0`) writes it — from the input table
([From input to motion](#from-input-to-motion--read-and-measured)) or the AI.
`0x10014610` does not write it: it clamps the velocity and turns it into the
world frame.

- **Triple 1 (+20) is the acceleration**, and the live copy is **twice** the
  authored value (`0x1000fe26`).
- **Triple 3 (+44) is the top speed** in m/s, y forward. The game's own stat
  panel shows `+48 × 3.6` as "Max speed" in km/h (`iron3d.dll:0x1006f3c7`).
- **Triple 4 (+56) is a turn rate**: multiplied by dt as the largest angular
  step (`0x100147dd`), and scaled by engines and load below.

## What sets the live limits — *read*

`0x1000fca0` recomputes the live block from the authored one. With

- **E** = Σ over the machine's engines of *value 0 × condition* (id 0x100,
  `0x1002c06d`), times *(left gear + right gear) ÷ 2*
- **r** = spare payload ÷ payload, 1 empty and 0 full
- **G** = the ground's speed factor

it writes

| Live | From authored |
|---|---|
| top speed | `top × G × E × (1 + r) ÷ 2`, **capped at the authored top on each axis** |
| turn | `turn × E × (1.5 r + 0.5)` — not capped |
| acceleration | `accel × 2` |

It runs at load, at reset, after any node takes damage (the flag at `+0x598`
set in `0x10010f30`, `0x1001102f`, acted on next tick by `0x10012a40`), and
when a node reaches or leaves its last damage stage
([below](#what-a-nodes-last-stage-takes-out-of-the-load--read-and-measured)).

What follows from it:

- **Damage slows a machine**: an engine's condition and the running gear's
  life both enter E.
- **A power shortage does not.** E uses the condition bit (0x100), not the
  power level bit (0x200); nothing in `Control.dll` asks an engine for 0x200
  (a sweep of every value-id query, not a proof). A starved engine's draw is
  what gets cut, not the machine's speed.
- **No other module stops it either** — *read*, as a search.
  - A device's power level is its property 1 (`0x1002bbb1`).
  - Outside `Control.dll`, that property is asked for once in the whole
    install: `Behavior.dll:0x100182ba`. That is a docked unit's guns being
    refilled, on class 2 only. The positive control is `Control.dll`'s own
    ask, at `0x1002e6dd`.
  - What the AI does watch is the live top speed. A unit's behaviour copies
    it every takt ([below](#how-the-ai-asks-for-speed--read)).
  - While it is at least 0.5 and above triple 2's forward component, the takt
    sets flag `0x800` at `+0xa04` and runs the walker
    (`Behavior.dll:0x100051b0`).
  - Once it is not, the takt clears the flag and, if the flag was set, clears
    the walker's three target queues (`0x1000528f`, `0x1003dc90`): the AI
    stops driving it — and stops ordering it at all
    ([below](#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)).
  - Engines and running gear shot to nothing trip that. A flat battery does
    not, because it never lowers the top speed.
- **A robot has one engine, and its mark caps its speed.** The fitted engine replaces
  the chassis slot's drive of 1 ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)),
  so E is its drive, 0.7 on a Mk1 to 1.0 on a Mk4, times its condition and the gear.
  An empty robot on flat ground reaches at most that fraction of the chassis's
  authored top speed, and turns that much slower — *derived*.
- **Load halves top speed at most**: a machine carrying its full payload runs
  at half speed on one healthy engine.
- **The body's damage is the engine's.** An engine's condition is the life
  left in its model node, over its maximum
  ([23-economy.md](23-economy.md), "What a value id is"). **Every chassis's
  engine sits on node 0** (*measured*, 24 of 24 `bases.rlb` robot controllers),
  and a fitted engine keeps the slot's node
  ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
  So a robot whose body is down to half its hit points has half its E: it
  runs at half speed and turns at half its rate. The hero too, whose built-in
  engine sits on its body node (*derived*).

### What a node's last stage takes out of the load — *read*, and *measured*

**A node leaves with everything on it, its devices among them.** The weigh leaves
in each node's 44-byte life record, at `+0x20`, the node's density × volume
(`0x1000fb5a`), armour's weight over its area (`0x1000fbb4`), and the mass of every
device whose node it is (`0x1000fc31`, `0x1000fc39`). Those three are the field's only
writers. `Control.dll:0x10011920`, the routine a node's last stage goes through
([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)),
then takes it as one sum. With 0, as the node is hidden, and undoing each line with 1,
as it comes back:

| field | moves by |
|---|---|
| area `+0x530` | the node's area, query `0xf` (`0x10011a70`) |
| volume `+0x534` | the node's volume, query `0x10` (`0x10011a80`) |
| mass `+0x538` | all of `+0x20` (`0x10011a94`) |
| spare payload `+0x4d8` | all of `+0x20` back; on a node of part 0, the chassis's own, less its density × volume (`0x10011aa4`–`0x10011ace`) |

The live limits are then rerun (`0x10011adc`). `0x100118e2` is its one caller, and a
sweep of `Control.dll` for the four fields finds no other writer but the weigh and the
constructor; the two weighs, at load (`0x100079fb`, `0x10007d6d`), are the sweep's
control.

- **The spare comes out as the weigh would have it,** which is why a root node's body
  is held back: it never counted against the payload
  ([Load](#load--read-and-measured)).
- **With one exception.** The weigh holds the spare to 0 (`0x1000fc51`) and this does
  not, so a unit loaded past its payload has every kilo it loses to spend at once, from
  0, however far over it still is. *Measured*: 10 of the 382 assemblies.
- **Only a hidden node counts.** A node that never hides, status 2, keeps its weight at
  0 life. A part in the air, status `0x40`, keeps its until its flight ends and its
  stage runs, and whatever it carried with it, status `0x80`, likewise.
- **The device stays on the list.** Nothing here touches the device itself: its condition
  is its node's, which is 0, and its mass has gone. What the device list does with a
  device on a hidden node is its own business, and it is the same one it had at 0 life.
- **The figures go on to whoever asks**: the mass as property `0x7c` to the collision
  pass and the three of them as the sensor figures
  ([25-sensors.md](25-sensors.md)).

**Where a device hangs** — *read*. An external part's device on its own node *n*
is rebased as the part's first merged node − 1 + *n* (`0x10009090`), and on its node
0, which is not merged, to the node the part attaches to (`0x10009081`). An internal
part's re-parse keeps the slot's node
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).

*Measured*, over the 382 assemblies with a root controller and a model: 6752 devices,
3175 with a mass, and **none names a node its model has not got**. 1843 of the 3175
sit on merged node 0, which dies with the unit; **1332 sit elsewhere, 1,337,275 of the
3,772,662 kg**, on a turret's body or the node a gun bolts to. One assembly in 373 with
any device mass, `m_crab`, carries all of it on node 0, and at the other end `23_m2` has
66% of it off.

### Flag `0x800` is the unit's leave to be ordered — *read*, and *measured*

Three routines in the whole install touch bit `0x800` of the behaviour's flag
word `+0xa04` — the takt that keeps it, and two that read it — and the
enumeration is the answer.
**Every access to `+0xa04` anywhere in the fifteen modules is in
`Behavior.dll`** — 51 of them, all at that one displacement; the only other
hit in the install is a `lea` of a log buffer in `Effect.dll`. Bit `0x800` is
at **five** of the 51:

| where | what |
|---|---|
| `0x100051e9` (`or ch, 8`), `MBehaviour` vtable slot 56, the unit takt `0x10005110` | **sets** it while the copied live forward top speed `+0x614` is at least 0.5 (`0x100595c0`) and above triple 2's forward `+0x600` |
| `0x10005295` (`test ah, 8`), `0x100052b0` (`and ah, 0xf7`), the same takt | **clears** it once that fails, and, only if it had been set, empties the walker's three queues (`0x1000528f`, `0x1003dc90`) |
| `0x10004b25` (`test ah, 8`), **`MBehaviour::AddOrder`**, vtable slot 3 (`0x10004a90`, vtable `0x10059250` installed at `0x10003bdd`) | without it the order is **refused**: `AddOrder` returns 0 and never reaches `MBehaviour::MakeNewOrder` (slot 28, `0x10004280`, which names itself in its own log) |
| `0x10034579` (`test ch, 8`), the self-given task factory `0x10034510` | without it **no task is built**: the six-way switch on the reason is never reached, so no `M_Task_Attack` and no `M_Task_Reload` ([31-packages.md](31-packages.md#between-orders--read)) |

One more write reaches the bit without naming it: the constructor (`0x10003600`) ORs `0xff8` into
the word (`0x10003c95`, stored at `0x10003ca1`), so every behaviour starts with its leave, and a
unit made by a load takes its saved orders back at its first takt, before its unit takt can take
the leave away (*read* 2026-12-20,
[15-behaviour.md](15-behaviour.md#what-else-a-superai-built-anew-starts-from--read-and-measured)).

**Both readers let a building through.** Each falls back on the object's Type,
`MBehaviour` `+0xafc` through slot 14 (`0x10008c50`): a Type carrying
`0x80000000`, `CLASS_BUILDING`, passes with the flag clear (`0x10004b37`,
`0x1003458b`). The task factory tests the live top speed against 0.5 itself
first (`0x10034539`), with the same escape.

So the flag is not a detail of the walker: **it is the unit's leave to be
ordered at all.** A unit that has lost it refuses every order `ai.dll`'s
script function 15 gives it — which the scripts read as *refused* and mark the
problem solved ([23-economy.md](23-economy.md)) — and never engages,
retaliates, answers a call for help or goes to refit.

**The control** is the same sweep at the word's other bits, which finds their
readers: `0x1` and `0x2`, the initialisation flags whose tests log
*"GMSG_INTERNAL_INIT … twise"* and *"Invalid initialization messages"*
(7 and 12 tests, set at `0x10005e51` and `0x10005fcb`); `0x4` (11 tests);
`0x10` (3 tests and 2 sign-extracts, `shl 0x1b; sar 0x1f`); `0x20`; `0x40`;
and `0x1000` (2 tests, set at `0x10004d79` and `0x10008cce`). No module
outside `Behavior.dll` reaches the word, through the plain displacement or
through the second interface's (`+0xc`, so `+0x9f8`, which is a float field of
the object's own).

*Measured*, over the 531 controllers: the live forward top is the authored
top × G × E × (1 + r) ÷ 2 **capped at the authored top**, so a controller
whose authored forward top is at or below max(0.5, triple 2's forward) can
never carry the flag. **94 of the 531 can; 437 cannot** — and of those 437,
30 are `fortif.rlb` buildings, which the Type escape covers, and the rest are
guns, internal parts and scenery with no behaviour of their own. Of the 24
`bases.rlb` chassis, **21 can and three cannot**: `r_h_01` and `r_h_03`, the
two shooting-range targets, and `r_b_06`, the Small Tower, all three authored
at a forward top of 0.2 against a floor of 0.1.

- **Those three are fielded.** 18 of the shipped assemblies sit on them, and
  the missions place **33**: `l_targ` ×3 and `m_targ` ×2 on *Line of Fire*,
  and 28 Small Towers across C01 M03, C02 M02, C03 M01/M03/M04, C04 M02 and
  `Multi.05`. Their Type is `0x01008000`, a warrior, not a building, so the
  escape does not apply: **a Small Tower can never be given an order and never
  takes a task of its own.** What it does to a passing hero is its guns' free
  fire, which is not on this path ([29-weapons.md](29-weapons.md)).
- **For everything that moves the flag is on.** A chassis loses it only once
  E × G × (1 + r) ÷ 2 falls to between 0.0113 (`r_l_02`) and 0.0429
  (`r_h_02`, the hero) — under 5% of its authored top speed, which takes both
  sides of the running gear or the engine gone. So on a healthy machine the
  flag changes nothing a player would see; on a wreck it is what stops the AI
  giving it anything more to do.

### What shipped units get — *measured*, then *derived*

The table puts the tutorial missions' units through the formula: the fitted
engine's drive, the load of [below](#load--read-and-measured), undamaged, on
ground factor 1. The top speed is forward, in m/s.

| unit | chassis | E | r | top speed, authored → live | yaw rate, authored → live |
|---|---|---:|---:|---|---|
| the hero, every mission | `r_h_02` | 1.0 | 0.9997 | 14.0 → 13.998 | 25.12 → 50.23 |
| Mission 01's `tut1_e1` | `r_t_01` | 0.7 | 0.188 | 26.39 → 10.97 | 3.5 → 1.92 |
| Mission 01's `helic` | `r_t_02` | 0.8 | 0.059 | 33.33 → 14.13 | 4.0 → 1.89 |
| Mission 01's `tut1_mf1` | `r_m_02` | 1.0 | 0.096 | 34.72 → 19.03 | 3.8 → 2.45 |
| Mission 03's enemy flyers `tut3_f1`, `f2`, `f3` | `r_l_02` | 0.8 | 0.003, 0.127, 0.047 | 44.44 → 17.84, 20.03, 18.62 | 6.5 → 2.63, 3.59, 2.97 |
| Mission 03's builder `tut3_b` | `r_l_03` | 1.0 | 0.367 | 33.33 → 22.79 | 6.0 → 6.30 |
| Mission 03's transport `tut3_t` | `r_l_03` | 1.0 | 0.439 | 33.33 → 23.98 | 6.0 → 6.95 |
| Mission 04's HQ `tut4_hq` | `r_b_03` | 1.0 | 0.114 | 26.39 → 14.70 | 2.28 → 1.53 |
| Mission 04's helicopter `tut4_f1` | `r_t_02` | 0.8 | 0.059 | 33.33 → 14.13 | 4.0 → 1.89 |

So most warbots run at under half their chassis's "Max speed". The 24 m/s of
Mission 03's transport is the one [23-economy.md](23-economy.md) times its
round with. A driven hull follows its turret at 0.7 × the live yaw rate
([30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)).

## From input to motion — *read*, and *measured*

**Walking.** `W` sends `MCMD_WALK_F` 1 and `S` sends `MCMD_WALK_B` −1.

- Both set the command's y to ±1, so the hero walks at the full live top
  speed: 14 m/s, `r_h_02` triple 3 (*measured*).
- Release sends 0.
- `World3D.dll` tracks what is held in flags at the input context's
  `+0x20`/`+0x24` (W, S), and in global `0x10795244`, "walking".

**Strafing** is `A`/`D`, `MCMD_LEFT`/`RIGHT` (`0x10010350`, `0x10010457`). It
is not the command's x axis. Each strafe key keeps a held flag (globals
`0x1079523c` left, `0x10795240` right).

- **Going down** sets the command's y to ±1 by the sign of the y it finds, +1
  from standing, and hands `SetStrafeAngle` f × π/2 for left and −f × π/2 for
  right (`0x10020b60`, `0x10020b58`). f is 1 standing, and while walking ½
  with the sign of that y: +½ walking forward, **−½ backing up**, and 1 again
  within ±0.001 of 0 (`0x10020b5c`, `0x10020250`).
- **Coming up** sets the angle to the other strafe key's, worked out the same
  way, or to 0 when it is up too, and the command's y to 0 when neither strafe
  key is held and nothing walks.
- **So backing up mirrors the angle.** `S` then `A` turns the hull π/4 to the
  right and walks it backwards: back and to the left, 225° clockwise from the
  heading. `S` then `D` goes back and to the right, 135°. The player sees the
  same in the game (*seen*, `playthrough-feedback` on Mission 01).

**A walk key while strafing** (`0x100101b2`, `0x100102b9`). The handler first
keeps W's and S's flags. A walk key coming up while the other is still held
sets y to that key's ±1 and does nothing more (`0x10010215`, `0x10010250`).
Otherwise "walking" becomes |magnitude| ≥ 1e-4 (`0x10020b68`), and:

- with no strafe key held, y takes the row's value, as above;
- with one held and walking, y becomes the sign of the magnitude and the angle
  ±π/4 by it, negated for right: `A` and then `S` also turns the hull right;
- with one held and not walking, the walk key's release, the angle becomes
  ±π/2 by the sign of the y left standing, negated for right, and y is left
  alone, so the strafe keeps going: `W` coming up under `A` strafes left at
  full speed, and `S` coming up under `A` backs the hull, turned right, to the
  left.

Both handlers run a key's row once (docs/14, [A row that stays
down](14-controls.md#a-row-that-stays-down--read)), so what is held is worked
out only as each key goes down or comes up.

**The hull turns and the turret turns back** (*read*):

- **The hull.** The attitude integrator adds the *change* in strafe angle to
  the step's turn after the turn-rate clamp (`0x10014cf0`: previous angle at
  body `+0x17c`, the change at `+0x188`), so the hull swings by the whole
  change in one step.
- **The turret.** The control takt (`0x100059a0`, at `0x10005ab8`) hands the
  turret z = (1 − s) × change − angle, s being the fraction of the step
  gone. That is −(previous + s × change). The turret keeps it ÷ its yaw span
  at `+0xe8` (`0x10028990`), negated on a hung mounting.
- **The yaw channel.** Its first entry adds that offset before it wraps and
  inverts (`0x10021bd0`; slot 12, `0x100294b0`, returns it).
- **What it does.** Pressing `A` walks forward on a hull turned π/2 while the turret
  counter-turns, easing across the step, and the sight stays ahead. Only the
  hull's yaw carries the strafe.

A strafe to the left is +z on the hull. A right-handed frame (left gear at
−x, below) makes that a left turn, and so do the tables, whose
`OBJ_TURN_LEFT` key sends a +0.7 spin. The turret's frames make the matching
counter-turn a right one ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)).
That the two cancel on screen is *derived*.

**Turning is a pending turn.** The angle triple `+0x1e0` (body `+0x2c`) holds a
rotation not yet made. Each tick the attitude integrator:

- reads it as (v − 0.5) × 2π radians per axis (`0x1001480f`);
- turns the body by at most the live turn rate × dt, scaling all three axes by
  the same factor so the largest one fits;
- adds the step back into the triple and wraps it (`0x100149d2`), so the
  triple returns to 0.5 when the turn is done.

So the mouse queues a turn and the hull pays it out. On the hero:

- mouse X is 0.15 × 0.006 × 2π = **0.00565 rad (0.32°) a filtered count**;
- the turn rate is **25.12 rad/s** about z (`r_h_02` triple 4, *measured*);
- so the hull keeps up with any hand.

The two other axes have 1.57 rad/s. Triple 6 is (0, 0, 6.28) on the hero
(*measured*), but it is not what keeps the hero from pitching or rolling. It
limits the lean, and every hero state leans on no axis
([below](#the-hull-leans-and-rights-itself--read-and-measured)). An earlier
*guess* on this page, that triple 6 was the per-axis turn limit, was wrong.

**The keypad cruise** — *measured* rows, *read* effect:

- `*` sends `MCMD_FORWARD` 1 and `/` sends 0.
- `+` and `−` send ±1 with the table's ramp 0.05 over 1000. They reach the
  walking handler (`0x100101b2`), which sets the command's y to what the
  row's axis function returns (`0x10010a50`).
- **A pressed key's row with a ramp time stays active**, and every active row
  is run again on each input update (`World3D.dll:0x1000f477`). The key coming
  up clears it ([14-controls.md](14-controls.md#a-row-that-stays-down--read)).
  With a strafe key held the run sets y to the sign of the magnitude and the
  strafe angle to ±π/4, as a walk key does.
- **Each run moves y toward ±1** by 0.05 × min(1, held ms ÷ 1000), and never
  past it.
- **So the ramp is a step per update, not per second.** The step grows over
  the first second held and is 0.05 after that. A stopped cruise reaches full
  in 31 runs. Letting go leaves y where it got to.
- **The update runs once a game frame, uncapped** (*read*,
  [14-controls.md](14-controls.md#a-row-that-stays-down--read)). The mission
  loop calculates and renders once a pass with nothing but a `Sleep(0)` at its
  end; `stdCalculateGame` sends every object message 1 with the game clock,
  and the Wizard hands that on to the manual manager, whose slot 2 runs the
  update. So the 31 runs take 31 frames: about half a second at 60 a second
  and a second at 30, and **the keypad ramps faster the faster the game
  draws**. The manager passes the update over while the clock stands on the
  same whole millisecond (`World3D.dll:0x1000ec90`), which is the only cap on
  it.

## The hull leans and rights itself — *read*, and *measured*

Triples 5 (+68) and 6 (+80) do not limit the turn. They shape how the hull
sits: **triple 6 is the most it leans** on each axis, and **triple 5 is how
fast it rights itself**. Both take effect in the spin integrator
(`0x10014780`), once a state step. Axis x is pitch and y is roll, since y
points forward.

**The lean follows the state's `+0x08` word** (`0x10014e46`).

- Byte 0 drives pitch, byte 1 roll and byte 2 yaw.
- In each byte the low seven bits pick a source (jump table `0x1001538c`), and
  bit `0x80` negates it:

  | selector | source, on that byte's axis of the machine |
  |---:|---|
  | 1, 2, 3 | this step's turn about x, y, z ÷ (authored turn rate × dt) |
  | 4, 5, 6 | velocity x, y, z ÷ the authored top speed on that axis |
  | 8, 9, 10 | this step's change of velocity on x, y, z (body `+0x170`, `0x10015906`) ÷ the authored acceleration |
  | 0, 7 | none: the lean on that axis is set to 0 |

- The target is that fraction × triple 6 on the axis (`0x10014f80`).
- The lean (`+0x254`) moves toward it by at most the live turn rate × dt, and
  is held within ± triple 6 (`0x100151ae`).
- It is turned into a rotation (body `+0x90`, the last step's kept at `+0x80`): the
  roll first, then the pitch, then the yaw (`0x10015351`, `0x1001535c`).
- **The body as it is posed takes it**, blended between the two by the step's phase
  (`0x10015a50`), and that is the matrix the control hands the game object
  (`0x100059a0`, `0x10005a85`). ~~Only the drawn body takes it~~ — *corrected* 2026-12-27:
  all that asks the object where it stands has the lean too, the Wizard among them
  ([below](#the-lean-steers-a-driven-machine--read-measured-and-seen)).

*Measured*: 28 of the 1,690 states set the word, in 16 controllers.

| word | on | pitch | roll |
|---|---|---|---|
| `0x0386` | every state of the other eight flyers, and all 10 of the `a_a_l2` animal's | −(vertical speed ÷ top) | the turn about z: banks into a turn |
| `0x8389` | the six wheeled and tracked chassis | −(forward speed gained ÷ acceleration): squats as it pulls away | −(the turn about z): leans out of a turn |
| `0x8405` | the Tiny Helicopter T-2 | forward speed ÷ top: nose down | −(sideways speed ÷ top): banks the way it slides |

The three readings in that column are confirmed by the turn's sense, which is
*read* [below](#the-hull-leans-and-rights-itself--read-and-measured): a
positive pitch tips the nose **down**, a positive roll the top to the **left**,
a positive yaw the nose to the **left**. A flyer's `0x03` roll is therefore a
left turn's positive yaw tipping the top left — into the turn — and a wheeled
chassis's negated `0x83` tips the top the other way, out of it.

Byte 2 is 0 on all 1,690, so nothing leans in yaw and triple 6's z of 6.28 is
never used. Every walker, the hero and four of the five animals carry 0
everywhere: they never lean, whatever their triple 6. The flyers' triple 6
allows 0.1 to 0.76 rad; the wheeled and tracked chassis 0.15 to 0.25 rad of
pitch and 0.02 to 0.1 of roll.

**Righting follows the state's `+0x04` bits** (`0x1000c3a2`, in the machine
tick).

- **Bit `0x400000`** skips the step.
- **Bits `0x40` and `0x80`** aim at the world's up, (0, 0, 1), turned into the
  hull's frame by its matrix (`+0x264`).
- **Bits `0x10` and `0x20`** aim instead at the vector at `+0x348`
  (`0x1000c439`). **That vector is the averaged ground normal** (*read*). The
  reason no writer turned up is arithmetic: the motion body sits at control
  `+0x1b4`, so control `+0x348` is body **`+0x194`**, and the lift writes it
  through the body's own `this` (`0x10015e55`, in `0x10015d60`, called with
  `lea ecx, [esi+0x1b4]` at `0x1001b440`). The body's `+0x194` has exactly two
  writers — the body constructor (`0x1001432c`) and that lift — and two
  readers, the mode-2 slope brake (`0x100156c6`) and this righting. The same
  arithmetic already underlies two rows of
  [The pieces](#the-pieces--read): `+0x21c` is body `+0x68` and `+0x254` is
  body `+0xa0`.
  - So a machine with bits `0x30` **stands its hull along the ground it last
    landed on**: the face under the body sphere and each flag-1 contact's,
    averaged over their count plus one, refreshed every frame the lift is
    taken ([Holding the body](#holding-the-body-on-the-ground--read-and-measured)).
    With nothing under it the average is the default (0, 0, 1), so the hull
    stands upright.
- Pitch is taken from the target when bit `0x10` or `0x40` is set, and roll
  when `0x20` or `0x80` is; an axis not taken is left at 0 (`0x1000c4af`).
- The angles land in `+0x21c`. Each step the hull turns by triple 5 × those
  angles, on top of its spin (`0x10014b0b`).
- The same bits zero the spin about x and y (`0x10014af9`).

So triple 5 is the share of the hull's tilt taken back each step: 1 rights it
at once, 0.15 slowly, 0.01 (the L-8f) barely.

*Measured*, across the same 1,690 states:

- **808 aim at up** (`0xC0`): every flyer, the hero and its two targets, the
  small and medium walkers, the Transformer, the Small Tower, 14 of the Tiny
  Spider's 27 states and one of the Large Walking Chs's 92, three of the five
  animals, and 44 trees.
- **390 aim at `+0x348`** (`0x30`): the six wheeled and tracked chassis, the
  other 91 Large Walking and 13 Tiny Spider states, the other two animals, 15
  stones, 21 trees and one `system.rlb` controller.
- **421 skip it** (`0x400000`): the 420 building states and one in
  `system.rlb`. The 70 rounds set none of these bits, and the flying camera
  sets `0x40` alone.

So the wheeled and tracked chassis follow the slope and the rest stand upright
— *read* now that `+0x348` is the averaged ground normal, where this page once
called it *derived* from a guess.

**What the slope does to a building's ramp** (*measured*, on the engine).
- A wheeled bot holding its hull level on the way down a building's ramp dips
  its front wheels under the floor over the ramp. The contacts' up pass takes
  that floor within r₂, and the lift puts the machine on it.
- `22swel1` held 45.8 m short on top of C02 M03's Small Bunker's ramp.
  `24swele1` circled the entrance of C02 M04's plateau Light Tower for good.
- Nose down along the ramp, they take the bunker in 17 s and 33 s, and the
  tower in 41 s.
- Over the 12 bots standing tilted at three mission starts, the tilt as
  computed leaves the smallest spread in their running gear's height over the
  ground in 11. The negated tilt leaves the largest. The one exception is a
  tracked bot in motion, whose tilt lags the ground.

**Which way a positive angle turns the hull** (*read*). The step's turn triple
— spin × dt plus triple 5 × the settle angles, added (`0x10014b83`) — is built
into three axis-angle quaternions about y, x and z (`0x100141c0`, axes pushed
at `0x10014d80`, `0x10014da1`, `0x10014dc0`), each q = (cos a/2, sin a/2 ×
axis) from `ngiGetSinCos`. `g_FastProc` slot `+0x3c` turns that into a matrix
(`Ngi32.dll:0x10014450`) and it is applied row by row (slot `+0x1c`,
`0x1001f790`). Reading the matrix out, it is **S · R · S with S = diag(1, 1,
−1)**: `M01 = 2xy − 2wz` and `M10 = 2xy + 2wz` as a right-handed R has them,
but `M02`, `M12`, `M20` and `M21` all carry the opposite sign
(`0x100144e9`, `0x1001450c`, `0x10014517`, `0x10014522`). So

| a positive angle | about | turns |
|---|---|---|
| pitch | x | the **nose down** |
| roll | y | the **top to the left** |
| yaw | z | the **nose to the left** |

The righting is what fixes it and is the check on it: the settle angles are
asin of the target in the hull's frame — pitch from its y, roll from its x
negated (`0x1000c4b4`, `0x1000c562`) — and they are **added** to the spin, so
they can only right the hull if a positive pitch tips the nose down. Two other
readings agree without being used to get there: a positive yaw turning left
matches the camera's ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)),
and the running gear's `(right − left)` added to the yaw turns a machine toward
its own damaged side ([below](#running-gear-legs-wheels-and-tracks-by-side--read-and-measured)).

### The lean steers a driven machine — *read*, *measured*, and *seen*

**The Wizard writes a machine's velocity in a frame that has the lean, and the step turns it back
by one that has not** (*read* 2026-12-27).

- **In.** The Wizard's takt takes the object's matrix, as it was last posed, into its `+0x1b0`
  (`Wizard.dll:0x10001dc0`). It has the machine's place from it and its way ahead (`0x10002cd6`), and
  turns the velocity it wants into that frame (`0x10003750`).
- **Out.** The step turns the velocity it was handed into the world by body `+0xf0`, the hull's own
  attitude (`Control.dll:0x10014726`).
- **So a leaning machine does not go the way it is asked.** It goes that way turned back by its
  lean. A flyer in a climb has its nose up, and some of the climb asked of it comes out as speed ahead; in
  a dive, nose down, some of the dive does. At a pitch *p* and a climb *w* that is *w* sin *p*: 3.5
  m/s of the 14.3 the monster of C04 M02 climbs at, at its 0.25 rad, and up to 7 of the 28 it is asked for before
  the step holds it.
- **The step's own speed**, which cuts its length, is taken in the leaned frame too
  (`0x1000541e`–`0x1000545b`).
- **A wheeled or tracked chassis the AI drives does not squat.** Its pitch goes by the velocity the
  integrator gained, and a written velocity skips the integrator (`0x100153f4`), so that is 0. It
  still leans out of its turns.
- **A player's flyer is steered by none of this**: his command moves the velocity in the
  hull's own frame ([A flyer's height](#a-flyers-height--read-and-measured)). He sees it lean.

**The recording's monster has it** (*measured* on openparkan's engine, against the recording). The lean
alone takes the monster's first raid from 81.4 s to 87.2 on average, where the recording's takes 89.4,
and with it the bunker falls at 154.8 s at the median, and not 147.0, against 155.8
([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)).

**And a flyer is seen to bank** (*seen*: Part 3, UfyUzq8k2kY, 17:34.35 to 17:35.6, *Ballen's Crossing*'s
L-2f under the player's hand). The panel's picture of the machine rolls top to the left as he turns it left,
from level to 22° in half a second, 23° at the most, and comes back at 45° a second. The engine's, turned
as sharply, goes to 22° and comes back at 47.5, which is its live turn rate about y, 0.83 rad/s
(`ballens_crossings_l_2f_banks_into_a_turn_as_the_recordings_does`).

**The engine** leans every machine as read since 2026-12-27, and everything that hangs on one with
it: turret, sight, cockpit, muzzles and collision sphere.

## Running gear: legs, wheels and tracks by side — *read*, and *measured*

`.ndp` flag **0x20 is the left running gear and 0x40 the right**.
`0x10012a40` averages the life fraction of each side's nodes into `+0x354` and
`+0x358`; a machine with no such nodes keeps the constructor's 1.0 on both.

The spin integrator also takes the **difference**: yaw rate gains
`(right − left)` times either the forward speed ÷ the authored top forward
speed or the body's forward command, chosen by a flag at body `+0x1a8`
(`0x1001478e`, `0x10014b3e`), so a machine with one side shot up veers.

*Measured:* 15 `.ndp` tables carry the flags, 28 nodes a side — twelve
chassis and three animals. All 28 flagged 0x20 rest at
x < 0 and all 28 flagged 0x40 at x > 0, where the models' other off-centre
nodes split 74 and 75. The names agree where they have a side letter:
`LFdd`/`RFdd`, `WFLa`/`WFRa`, `TFL`/`TFR`. The twelve chassis are every
walking, wheeled and tracked chassis in the table below, the Transformer,
the Tiny Spider and one flyer, the S-2f, whose pair is `LWB`/`RWB`; the hero
and the other flyers carry none.

## Load — *read*, and *measured*

`0x1000fac0` weighs the machine:

- each node: `.ndp` float +8 × the volume of the node's level-0 geometry slot
  (the slot record's `+0x34`, its bounding box's volume; id 0x10, which
  `AniMesh.dll:0x100051f0` scales by all three of the object's scale factors)
  — a density, which the round body weights of the player chassis bear out
  ([28-chassis.md](28-chassis.md#what-a-chassis-weighs--read-and-measured))
- when the unit has armour, armour's first value × the node's area (`+0x30`,
  `0x1000fbac`)
- each component: its **mass at record +0x1c**, in kg, added to its node
  (ids 0x100 and 0x200, `0x1002bb40`)
- **spare payload** = file +124 + the chassis's own body − the total, never
  below 0 (`0x1000fc51`)

**The chassis's own body is the root object's nodes** — *read*.

- **The range.** The sum asks the model, through `AniMesh.dll` interface slots
  14 and 15 with part id 0, for the first node carrying that id and how many
  do (`0x1000fafa`, `0x1000fb08`; `AniMesh.dll:0x10005780`, `0x100057c0`).
- **The node records.** A model node record (`0x130` bytes at model `+0x1a8`)
  begins with the id of the part that brought it (`AniMesh.dll:0x100123eb`).
- **Id 0 is the root.**
  - The agent enters its own object as part 0 when it is built
    (`AniMesh.dll:0x1000311f`), and merges that mesh with id 0
    (`0x10016a70`).
  - Every part attached after it takes the smallest id not yet used, so 1 or
    more (`0x10003775`). They are attached in the assembly's order
    ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
  - On a robot the root is the chassis.
- **What comes back.** Only those nodes' density × volume returns to spare
  payload (`0x1000fb6f`). Armour's weight on them does not, since it is added
  after (`0x1000fbac`). So a chassis's body never eats into its payload, and
  its armour does.

The stat panel shows **file +124 × 0.001 as "Max payload" in t** and the total
mass × 0.001 as "Weight" (`iron3d.dll:0x1006f300`, IControl 136 and 124).

*Measured:* every internal part but armour carries a mass — 100 to 40,000 kg
over the 104 in `intsys.rlb`, against 0 on all 24 armour parts — and so does
every `o_cNN` ammunition clip, 6.25 to 6,000. The guns' own components and the
slots a chassis or a building declares for its parts carry none, bar one
detection-shield slot of 10. (This page once called the clips guns;
[29-weapons.md](29-weapons.md) sorts them out.) An internal engine's mass
rises with its value and draw:

| | df (0.7) | 01 (0.8) | 02 (0.9) | 03 (1.0) |
|---|---|---|---|---|
| `o_eng_l` | 450 kg, 0.75/s | 675, 1.2 | 900, 1.5 | 1,350, 1.85 |
| `o_eng_m` | 1,200, 2 | 1,800, 2.5 | 2,400, 3.1 | 3,000, 3.75 |
| `o_eng_b` | 1,600, 4.5 | 2,400, 6.8 | 3,700, 9 | 4,800, 11.2 |

and payload rises with chassis size without overlap: tiny 2.775–3.25 t, small
4.25–10 t, medium 24–36 t, large 55–500 t. Five carry 1,000 or 10,000 t, which
reads as no limit: the Small Tower, the L-7f, L-8f and S-7f flyers, and the
hero.

## Ground and slope — *read*

- **The ground is the material under the unit.** Each tick the ground contact
  (`0x1001a450`) finds the world face under the machine
  ([below](#finding-the-ground--read)) and asks that face's owner, through its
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
    has it ([below](#what-the-shipped-surfaces-carry--measured)).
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
    ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)),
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
    ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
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
  ([Walking out](#walking-out--read)), and a point it has passed more than 10 m off
  plans the walk again
  ([Dropping the points](#dropping-the-points-a-unit-has-passed--read)), so a machine
  held up on a rise does not stand pushing at it.
  **The engine brakes no written velocity now, as read**, and neither symptom it was
  held back for comes through the AI's own control path. The 40° face of Tut_1 at
  (125, 1050) that an AI unit "walked up" was a velocity a test wrote into the body:
  it does still, 61 m in 6 s, but that face lies on an areal of word 0 and no walk is
  sent there. A warbot ordered between two walkable places on Tut_1 291 m apart with a
  rise past the cone on the straight line between them gets there in 23.8 s, on a face
  past the cone for 0 of 1429 ticks. With only the brake taken off the engine as it stood
  before this page's walker sections (the control), 22.7 s and 0 of 1364, and a small
  warbot's refit reaches Mission 03's bunker dock all the same.

*Measured:* all 509 mode-0 controllers keep the default cone of 1.57079; all
16 mode-2 controllers carry 0.6 rad (34°); the six mode-3 controllers carry
0.6 or 1.52 and take a different branch, the one that adds gravity
([below](#gravity--read-and-measured)).
Among the chassis, mode 2 is every wheeled and tracked chassis, the small and
medium walkers, the Transformer, the Small Tower and the hero; the Large
Walking Chs, the Tiny Spider and every flyer are mode 0 and ignore slope.

## Ground and collision — *read*, and *measured*

### What the shipped surfaces carry — *measured*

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
  [Water and lava beds, in detail](#water-and-lava-beds-kill--read-and-measured)
  gives the cadence and how the loss is shared.
- **The terrain uses five surface ids.** Counting the faces of both levels of
  detail, surface 1 covers 208406 (`L02`, `L33`, `L35` and most others), 2
  covers 54220 (`L00`, `L19`, `L20`, `L28`, `L32`), 0 covers 9626 (`L08`), 7
  the 1006 `WATER` faces, and `0xFF` the 2624 `ENV_NLAVA` lava surfaces.
- **Tut_1** has 5250 faces of `L02` (1), 2208 of `L00` (2), 478 of
  `WATER_BOT` (a bed, 1, at 10000) and 354 of `WATER` (7).

### Water and lava beds kill — *read*, and *measured*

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
`0x1003b190`'s), so 31.25 either side of 250. This page had it as 250 give or
take 125 until 2026-12-05, reading the quarter as a whole
([13-control.md](13-control.md#critical-damage-block-entries-6-and-7--read-and-measured)).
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
way ([28-chassis.md](28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).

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
([26-damage.md](26-damage.md#hit-points--read-and-measured)). No shield and no
armour is asked.

**On Mission 01** (*measured*, then *derived*). The hero's two models carry
7355 hit points — `r_h_02` 2881 over 10 nodes, `e_tur_ht_02` 4474 over 36 —
and its seven fitted parts 1 each, 7362 in all. Whether the fitted parts count
in the unit's total is not traced, and the answer below holds either way. The
player's own hero is never given the difficulty ratio
([26-damage.md](26-damage.md#the-difficulty-ratio--read-and-measured)).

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

### The eleven surface groups switch the dust — *measured*

The 84-byte block after section 4 holds **21 section-5 group indices**. The
loader rebases them and copies them to `+0x4dc` (`0x100093ee`), so `+0x504` is
entries 10–20; entry 0 runs once at load (`0x10009408`). On all 531
controllers every entry is -1 or a valid group, and read two bytes early none
of the 273 blocks with an entry set still indexes groups.

Nine chassis set the surface entries: `r_b_03`, `r_b_04`, `r_b_05`, `r_l_01`,
`r_l_03`, `r_l_04`, `r_m_01`, `r_m_03` and `r_m_04`. On all nine, surfaces 0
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

So on the commonest ground, stone class 1, a wheeled or tracked chassis raises
no dust, and on sand and grass it raises it above a fifth of its top speed
([11-effects.md](11-effects.md#how-an-effect-runs--read)). The footstep effects
(`step_*`) are not in these groups: a contact runs its own group when it lands,
and that group picks the step by surface
([13-control.md](13-control.md#a-records-condition-and-runs--read-and-measured)).

### Finding the ground — *read*

1. **Body sphere.** Two spheres of the agent give the contact its figures
   (*read*). The control keeps its agent's interface `0x18` at `+0x24` and
   interface `0x20` at `+0x28` (`0x10007922`–`0x1000793d`).
   - **The radius r** is interface `0x18` slot 9's, asked with 2 into a
     four-float answer (`0x1001a487`): the **agent's sphere**, the chassis's
     and every hung part's header spheres joined (`AniMesh.dll:0x10014580`
     reads it from the object's `+0x114`/`+0x120`, which `0x10009510` works
     out; [26-damage.md](26-damage.md)). A radius under 20 is held to at most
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
     ([30-turrets.md](30-turrets.md#the-turret-decides-what-the-unit-is--measured-and-read)).
     Every robot carries it, whatever its turret — battle, transport, builder,
     HQ and hero alike — and an animal (`0x20000000`) and a building do not. The
     pair's push-out asks the same word of its mover
     ([Collision between objects](#collision-between-objects--read)).
   - **r₂ is the node sphere's radius, and it is not r** (*measured*,
     *corrected* 2026-12-13 with the node sphere below). r comes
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
     (*corrected* 2026-10-01). The record at `AniMesh.dll:0x10026ad0` lies in
     the module's uninitialised data, so its bytes in the file are zero, and a
     static initialiser writes it as the module loads (`0x10011fe0`): the OR of
     the twelve bit constants at `0x10020990`, then 0, 1 and 2. `Control.dll`
     carries the same header's record twice, once for the ground contact
     (`0x10046328`, written at `0x1001bcf0`) and once for the collision object
     (`0x10046e40`, at `0x10020550`), each from its own copy of the twelve
     constants (`0x1003bfa0`, `0x1003c320`). The three are equal, which is why
     both asks get the node sphere; the earlier reading reached the same answer
     from the file's zeros.
   - **The node sphere** (`0x10009e0a`–`0x1000a147`) joins, as the parts'
     spheres are joined, a sphere for every node of the merged model whose
     flags pass two masks set once to 0 and 1 (`0x1000c7f0`): every exterior
     node. **A node's sphere is its level-0 slot's own** (*corrected*
     2026-12-13; the current variant, `0x100124d0`): the centre at slot `+0x20`
     through the node's matrix and the radius at `+0x2c`. The join asks slot 3
     for each with the record at `0x10026688` (`0x10009eef`), whose bytes are zero
     in the file and whose initialiser writes `{0xfff, 0, 0, 1}` (`0x1000c7c0`),
     and a fourth word of 1 is the one-node path (`0x1000f3c5`), taken before the
     slot looks at which node it is. A node with no level-0 slot is a point at its
     origin, and node 0 counts like any other; a hung part's own node 0 is left
     out as the parts are merged (`0x1000a79d`). An earlier reading took the
     record's zeros for its value and so the box branch (`0x1000f694`), half the
     diagonal of the slot's box, with node 0 adding nothing.
   - **When the two are worked out** (*read*). Both sums are the one routine
     `0x10009510`, which has three call sites and no pointer to it in
     `AniMesh.dll`, all in the agent mesh's message handler (`0x10006fc0`,
     slot 2 of the vtable at `0x1002057c`):
     - message 4 with a non-zero argument, the attach's second pass
       (`0x100070bd`). The argument is the game clock's word
       (`World3D.dll:0x10032a38`), and an object is given such a pass twice,
       by `CreateObject` (`0x10007e6e`) and by `AddObjectToGame`
       (`0x100080a9`)
       ([35-hud.md](35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen));
     - the `0x80000020` part load, after the merge `0x1000a460`, when the load
       record's `+0x40` is set (`0x10007254`–`0x10007261`), as the unit's
       parts are assembled
       ([28-chassis.md](28-chassis.md#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured));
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
     ([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)). The mesh's constructor (`0x100068a0`)
     leaves both frames and the blend between them at 0 (`+0x1e4`, `+0x1e8`,
     `+0x1f4`) and sets the two bytes the walk tests (`+0x1fc`, `+0x1fd`), so
     at the attach and through the assembly the nodes stand at **frame 0**,
     the rest pose. No frame's own step calls it.

     **Who takes a part out of an agent** (*read*). Every call through
     `IGameObject` slot 13 (`+0x34`) in the 18 shipped binaries was read for
     its message and sub-code, the pushed arguments recovered past the calls
     nested among them: 376 calls. **Five** pass message 6 with 20, and all
     five are `iron3d.dll`'s designer taking a part off its own project, the
     model at its `+0xbc90`'s `+0x74`: the removal `0x10053a50` (`0x10053bab`,
     `0x10053c2e`, `0x10053c94`), a turret off `0x10053df0` (`0x100540ff`) and
     a gun off `0x10054210` (`0x100543ba`)
     ([38-designs.md](38-designs.md#fitting--read-and-measured)). The control
     is the part load beside it: the same sweep finds the **seven** sends of
     message 6 with `0x80000020` — the designer's five, the unit build in play
     (`Behavior.dll:0x1001ce5b`,
     [28-chassis.md](28-chassis.md#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured))
     and `ArealMap.dll:0x10014cab`, beside its "SubItem has … child items" log —
     and 21 of message 6 with 7, the mode setter
     ([31-packages.md](31-packages.md#the-escape--read)).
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
       ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)).
       The two spheres are worked out as the unit is attached and as each part
       loads, both at frame 0, and never again in play: the L-2f whose turret
       body `e_tur_bb_01` is shot off keeps the spheres it was built with. Only
       the designer's project has them worked out again, at whatever pose its
       model then holds.

   So **the contact holds the body by the agent's sphere's radius about the
   node sphere's centre** (*read*). An earlier reading took both from the
   agent's sphere, from the slot 9 ask alone; it put the L-2f's centre 2.75
   below its origin and left the flat ground of Mission 02's island a
   "Risk area!".
   - **Mission 04's helicopter:** r 2.45, about a node centre 0.52 below the
     origin; resting, its origin stands 2.97 over flat ground (*measured*).
   - **The L-2f:** the agent's sphere 12.26, held to 7.5, about a node centre
     1.80 below; resting, its origin stands **9.30** over flat ground. Its node
     sphere's radius is 11.65 (*measured*, the parts' and nodes'
     spheres as the two routines join them).
   - **The recording agrees** (*seen*). Mission 02's warbot, resting on the
     island's flat ground by the Outpost at 151.67, reads altitude 11 over
     Tut_2's water at z 150 (160.97), and the hero it lets out reads 3
     ([39-boarding.md](39-boarding.md#against-the-recording--seen)). The
     agent's sphere alone would read 12 there (161.92) and refuse every place;
     the chassis's own sphere would read 9.
2. **Keep the face.** If a face from the last tick is still held (`+0xa4`),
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

   **Each contact point keeps a face of its own** (*read* 2026-12-13). A
   contact's live record, `0x5c` bytes in the list at `+0xc4`, holds the face it
   stood on at `+0x40` and the point it dropped to at `+0x28`, and the contact
   loop walks from the one to the point's new place, through the same slot with
   the same limit, before it searches (`0x1001ace6`–`0x1001ad2a`). So a foot on a
   floor is not asked about the storey within reach over it, nor about a door's
   leaf beside it, until its own floor gives out.

   **A building's faces are walked as the landscape's are** (*read*, and
   *measured*). The walk reads a face through `CWorld::GetWorldFace`
   (`Terrain.dll:0x10024d70`), which asks the face's object, interface `0x18` slot
   5: the landscape (`0x100202a0`), whose three neighbours are the face record's;
   or an object's mesh (`AniMesh.dll:0x10013680`, a building's through
   `0x10056c40`), whose neighbours are the stream-7 record's
   ([07-objects.md](07-objects.md#stream-7-is-the-per-face-record)), found among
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
     ([03-terrain.md](03-terrain.md#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)),
     so a walker comes onto a building's floor by a search.
   - **Onto a footing it goes face by face** (*read* 2026-12-15). The pieces the
     insertion lays of a face its outer contour runs through, the faces round
     them and the footing are linked edge to edge within 0.01
     ([03-terrain.md](03-terrain.md#how-the-laid-faces-are-linked--read-and-measured)),
     so the walk crosses them as any faces: each piece counts towards the 24, and a
     footing face steeper than 80° ends it as any other does. A face held from
     before a building went in is gone from its slot, and the walk from it fails.
     openparkan walks them so since 2026-12-15 (`parkan_sim::insertion`). Before,
     it walked the landscape whole and took the footing's surface where the walk
     ended: a walk that reached its end as the 24th face, where a piece of the face
     the contour cut and a footing face now make it the 25th, tells the two apart
     (`a_walk_onto_a_footing_goes_face_to_face_over_the_faces_the_insertion_laid`).
     The water's sheet is left whole: it is not ground, and whether the insertion
     cuts it is not read.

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

   A face's inside is left of all three edges, so the walk assumes faces wind
   counter-clockwise from above and that adjacency slot *e* is the edge from
   vertex *e* to *e* + 1. *Measured:* both hold on every map — 817150 of 817150
   neighbours share those two vertex positions, and 272580 of 272580 walkable
   faces wind counter-clockwise — and on Tut_1 the rule walks from a face to
   the face under a point 7.6 or 10.3 away on 97 of 97 samples.
3. **Otherwise search.** `IWorld` slot 10 (`Terrain.dll:0x10026b20`) is a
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

   **What the filter excludes** (*read*, and *measured*). The ground search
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
     **surface word** in its high half. Two identities this document already
     holds confirm it: landscape `0x2000`, the liquid bed, is the flags word's
     `0x2000`, set on exactly the 6102 bed faces, and landscape `0x20000`, the
     liquid surface, is the surface word's `0x02`, set on exactly the 3630
     water faces ([03-terrain.md](03-terrain.md#the-face-records-last-unread-fields)).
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
     to no effect ([03-terrain.md](03-terrain.md#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)).
     A plain immediate scan for `0x20` does not discriminate: `Terrain.dll`
     carries the world-to-landscape mask converter inlined at a dozen sites and
     the constant is in every one of them.
   - The other readers are the **draw-order rebuild**: the builder that lays
     out a cell's batches skips a face carrying `0x20` (`0x10060530`, beside
     `0x800`), and a later builder gathers the faces that do carry it and gives
     each one a batch of its own (`0x100644dc`). So a face with the bit would
     still be drawn, one batch apiece, and not walked on.

   **Buildings are ground; scenery and units are not** (*read*). The type the
   filter tests is `IGameObject` slot 11. The collision pass reads the same
   number as the landscape's collision kind 1 (`Control.dll:0x1001c185`).
   `CBuilding` answers 3 (`Terrain.dll:0x10057da0`), and so does a building's
   own agent, which takes its parent's kind. The agent build reads a parent's
   kind through this same slot (`AniMesh.dll:0x10003174`). An agent's kind
   comes from its tag: 4 for a unit, 10 for a `STAT` tree or stone
   (`0x1000317f`). That its own slot 11 hands out that kind is *derived*. So the
   walk-face query asks the landscape and every building, the bridges among
   them, and never a tree, a stone or another unit (*derived*).

   **How an object's faces answer** (*read*):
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
     no limit on the slope (*corrected* 2026-12-28: this gave it slot 2's 0.173648, which
     only `0x1000d0ef` reads). The one face it passes over for its slope is one that stands
     along the axis, its normal level (`0x10015d77`), and it takes one looking down like one
     looking up. `IWorld` slot 8 asks objects this and nothing else (`Terrain.dll:0x10025c03`), so a
     lightning strike and a knocked-off part in the air meet a building's leaning walls and
     its ceilings, and openparkan, which asked slot 2's question for both, does so since 2026-12-28.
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
     ([04-missions.md](04-missions.md#the-scale)), and interface `0x25` is asked of neither, so it
     shows where slot 7 is: under a flyer's walk points
     ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)) and a lightning strike.
   **A face steeper than 80° is never held for more than a tick** — 323 of the
   173827 level-0 terrain faces across the maps are so steep (*measured*): only
   fallback 3 holds one, from below, and the next tick's walk gives it up at its
   first step. From above it is stood on for as long as the sphere is over it, and
   never held.
4. **Ground point.** The centre dropped **vertically** onto the face plane
   goes into `+0x70` — x and y kept, z solved from the plane through the
   face's first vertex (`0x1001bfc0`) — and the face normal into `+0x7c`;
   `+0x8c` keeps the point (`0x1001a848`). With no face, the ground point is
   the centre.
5. **Touching** means `|ground point − centre|² ≤ 2r²` (`0x1001a9f9`), and the
   surface record is read only then. The exception is a face with world flag
   `0x400` — the liquid bed, the terrain's `0x2000`: its record is read when
   `IWorld` slot 8, the same vertical query in both directions for faces
   with bit `0x200`, the liquid surface (`Terrain.dll:0x10025ba0`), finds one
   with **centre z − surface z < r** (`0x1001aa99`). A sphere is wet from r
   above the water down.
6. **Contact points.** The same walk and search run for each of the current
   state's `counts[1]` contact points (`0x1001abcc`) — the feet, wheels or
   tracks, placed on their nodes — each from the face it held itself (step 2). Each
   16-byte record in the state is one contact: `+0` a node, `+4` flags, `+8` a
   group. Flag 1 lets it lift the body and join the averaged normal (below); **flag
   2 lays the node the point carries along the ground it has just found**
   (`0x1001affd`,
   [28-chassis.md](28-chassis.md#the-belt-lies-along-the-ground--read-and-measured))
   — the tracked chassis's belts, twelve contacts in the game. The live record's
   byte `+0x59` is set when the contact's node lacks flag `0x10` in its 44-byte life
   record (`+0x55c`, `0x1001ac39`) — whether the node still stands: status `0x10` is
   a node at 0 life (`0x1001106c`, *read* in
   [13-control.md](13-control.md#section-1s-conditions-are-contacts--read-and-measured))
   — and it is that byte a state's `0x100` and `0x200` conditions test
   (`0x10001107`). A contact whose node lacks it searches from the next node that
   has it when flag 4 is set, and is skipped otherwise (`0x1001ac3e`).
7. **Placement.** Unless state bit `0x8000000` is set, the object is placed on
   its held face through `IWorld` slot 11, `PlaceObjectOnWorldFace`
   (`0x1001b4c3`).
   - **It becomes a child of what it stands on** (*read*,
     `Terrain.dll:0x10025fc0`). The face record names an object and a part. If
     the machine already hangs on that object and part, nothing happens, nor where its agent's sphere does not lie
     wholly inside the object's (`0x100261a0`–`0x100262ae`, *read* 2026-12-28;
     [26-damage.md](26-damage.md#hit-points--read-and-measured), "What hangs on a node").
     Otherwise the machine's world matrix is kept (`0x100262c8`), its parent
     removes it (slot 5, `0x100262ee`), the face's object adds it at the face's
     part (slot 4, `0x10026314`), and the world matrix is put back
     (`0x1002632c`). On a bridge's deck the hero is the bridge's child; back on
     the landscape, the landscape's.
   - **Its collision object moves with it** (*read* in part). A collision
     object takes message 21 (`Control.dll:0x1001f548`, table
     `0x1001f638`). With sub-code 6 it leaves its manager and joins the first
     ancestor that answers `0x203` (`0x1001f585`, `0x1001fe40`); with 7 it only
     leaves. That the reparenting sends message 21 is a *guess*. The code that
     sends it was not found.
   - **It is deleted with what it hangs on** (*read* 2026-12-29). `DeleteGameObject`
     (`World3D.dll:0x100087e0`) has the object's parent let it go and calls its slot 1. A
     building's (`Terrain.dll:0x10057490` → `0x10056da0`) calls slot 1 of the agent it was made
     with (`+0x34`, set at `0x10056064`), whose destructor (`AniMesh.dll:0x100011b0`) begins with
     its children: `0x100174a0` walks the list `AttachChild` fills (`+0x10`, its count at `+0x14`)
     from the last and calls `DeleteGameObject` on each, at once and whatever it is. So a unit on
     a deleted building goes without dying: no kill, no explosion. Dying is another matter, as a
     destroyed building stays in the world
     ([26-damage.md](26-damage.md#hit-points--read-and-measured)). When a building is deleted, and
     who can still be on it, is in
     [32-builder.md](32-builder.md#upgrading-a-building--read).

### Holding the body on the ground — *read*, and *measured*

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
  toward ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured)).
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
  ([13-control.md](13-control.md#not-established)).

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
ends it ([Collision between objects](#collision-between-objects--read)). Its dt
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
([A walker's feet](#a-walkers-feet-lie-flat-where-the-animation-lays-them--read-and-measured)),
not to place anything.

*Measured:* bit `0x4` is set on exactly the 961 states of the controllers
that declare contact points — the walkers, wheeled and tracked chassis, the
hero, three animals, the trees and stones — and on no other. So everything
with legs, wheels or tracks falls under gravity 10, and every flyer holds its
height. A mode-0 or mode-2 machine falls exactly when its state has contact
points.

**The target dummies drop, or rise, onto the one contact of their pole** (*read*, *measured* and
*seen* 2026-12-23). `l_targ` and `M_targ` are robots by their Type and the only two of the 374 with no
turret ([33-units.md](33-units.md#how-a-unit-is-put-together--measured)). Their controllers `r_h_01` and `r_h_03` hold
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
- openparkan gave them no body until then, since it built one only for a unit with a turret. They have the
  ground contact now, and what shots, blasts, locks and radars find goes with them.

#### A contact's up pass reaches the node sphere's radius — *read*, and *measured*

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
(*corrected* 2026-12-13: the third column of the body's matrix at control
`+0x2e4`, not the translation of one at `+0x2e0`). The compare reads that word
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
([Finding the ground](#finding-the-ground--read), step 2), so the up pass decides
only where the walk has given out: on a floor's last edge, at a node's border, on
the first frame.

*Measured*, the cost: over 18 captures on that mission, every small chassis
against every enemy building, **15** are taken with the bound at r and **14**
with it at r₂ — the Large Factory 5 s faster for a wheeled bot and 15 s faster
for a walker, and the Small Bunker lost for a walker, which stalls 34 m short
of its pod with no lift over 0.5 and no segment stop anywhere near it, so by
something other than this.

**It was the sphere the pair pushed out** (*measured* 2026-10-01, on
openparkan's engine, each walker sent from 60 m north of C02 M03's Small Bunker
`l_bunk1` with its guns off). Pushed out as their agent spheres, 3.45, the
placed designs `21swlk1` and `22swlk1` never take the bunker — the first ends
37.8 m from the pod and the second 94.6 — and the SSW-X walker takes it in
24 s. Pushed out as their node spheres, 2.22
([Collision between objects](#collision-between-objects--read)), all three
take it: `21swlk1` in 61 s, `22swlk1` in 14 and the SSW-X in 15.

### A tree or a stone is set down once — *read*, *measured* and *seen*

The control tick sends a tree or a stone, agent kind 10, past its states (`0x1000c294`), so the
ground contact above never holds one. **Its attach sets it down instead**: at the end of message 4
with a non-zero argument, after the load group has run (`Control.dll:0x10031997`), kind 10 alone goes
to `0x10018800` (`0x100319a5`–`0x100319ad`), the routine that also places an object with no parent
([39-boarding.md](39-boarding.md)).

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
from the file's place** ([below](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured))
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
recording's 10 ([11-effects.md](11-effects.md#not-resolved) has what is left of that).

The `0xC0` branch makes its axis of *hull's up × world's up*, the other way about from the ground
branch's, and puts it through the same matrix, so on a hull that already leans it would turn it further
over (*derived*). No tree or stone does when it is set down. What it makes of an object with no parent
that leans is not followed.

### A contact point sits on one node and dies with another — *measured*

The contact names a control point, and the point's first triple carries **two**
node numbers ([07-objects.md](07-objects.md#ctpt--control-points)): the second
slot is the node the point **sits on**, the third the node it **dies with**,
which is what the state's `0x100` and `0x200` conditions test and what
[13-control.md](13-control.md#section-1s-conditions-are-contacts--read-and-measured)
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
quarters of its own 3.10 wheel, and visibly hovers. openparkan did this until
it was measured; the mistake is easy to make and hard to see, because it is
invisible on the walkers and on anything with four small wheels.

**What is left is terrain.** The lift is the **largest** rise over the flag-1
contacts, so a unit is held at the highest ground under any one wheel and the
rest of it hangs. That is a real gap and the game has it: measured across the
campaign, `R_B_03` rides up to 0.67 clear where the ground under its six
wheels is broken, and `R_B_01` up to 0.98.

### A walker's feet lie flat where the animation lays them — *read*, and *measured*

A contact's flag `0x2`, `CONTACT_PLACE`, lays the node the contact carries
along the ground under it. Twelve contacts in the game are authored with it,
the tracked chassis's belts
([28-chassis.md](28-chassis.md#the-belt-lies-along-the-ground--read-and-measured)).
**Flag `0x20` asks for the same flag to be worked out from the state's own
pose**, and 2410 of the install's 2634 contacts carry it.

**When it is worked out** (*read*; *corrected* 2026-12-13). **Once, as the machine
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
  belts and 2217 feet — against the twelve this document counted before.

**What it looks like.** A walker's foot node is turned onto the patch of ground
under it and put back where it stood, so the foot conforms to the slope and the
leg above it does not move. The states it is withheld from are the ones whose
last frame has the foot on its side: 20 of the hero's 210, 37 of `r_l_01`'s
210. The Large Walking Chs and `r_b_05` keep their feet flat throughout and
place in every state.

The engine does it in `place_by_pose`, once per state as the controller loads,
since the answer depends on nothing but the state; `Feet::stands_up` is the
test and `Walker::lay_belts` the turn, the same path the belts take.

### A flyer's height — *read*, and *measured*

**Only the command's z climbs or sinks a flyer** (*read*).

- **The key.** R and F set the command's z to 1 and −1, and letting go sets
  0 ([39-boarding.md](39-boarding.md#driving--read-and-measured)).
- **The speed.** The velocity integrator moves the vertical velocity toward
  command z × the live top z by at most the live acceleration z × dt, as it
  does on every axis
  ([Speed is a target](#speed-is-a-target-approached-at-a-fixed-acceleration--read)).
- **The frame.** `0x10014610` holds the velocity to the live top speed. It
  then turns the velocity by the matrix at body `+0xf0` (`0x10014726`, through
  `g_FastProc` `+0x1c`): the hull's own attitude, which the spin integrator
  builds from its quaternion (`+0x58`, `0x10014dfb`–`0x10014e43`).
- **What the frame leaves out.**
  - *The turret's pitch.* The turret is a component, and its target goes to
    its own channels. Of the triple, the component setter passes only the
    change in x to the body (`0x1002ec23`,
    [30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)).
  - *The lean.* It is a rotation of its own (`+0x90`), which the body as it is posed takes and this
    frame does not ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured)). It tells on a
    flyer the AI drives, whose velocity is written in the posed frame
    ([The lean steers](#the-lean-steers-a-driven-machine--read-measured-and-seen)).
- **The hull stays level.** Every flyer state sets the righting bits `0xC0`
  (*measured*, above), which zero the spin about x and y (`0x10014af9`) and
  right the hull toward world up. So a flyer's velocity frame turns only about
  z (*derived*): W flies level along the hull, and the height changes only
  with R and F.

**Nothing holds a height above the ground** (*read*). A flyer's states have no
contact points, so the ground contact only lifts it out of the ground and
never pulls it down
([above](#holding-the-body-on-the-ground--read-and-measured)). Flying into
rising ground raises it, and it stays up when the ground falls away again
(*derived*, and *seen* below). **The ceiling** is the world's box: a flyer more
than 20 above its top is pushed back ([The map edge](#the-map-edge--read)). A
flyer the AI drives holds the heights its walk points are given, 15 m over the
ground and 115 over a building, a tree or a stone, except that a follower flies
at its leader's height + 5 ([A flyer's walk
points](#a-flyers-walk-points--read-and-measured)).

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

### Standing on a bridge — *read*, and *measured*

A bridge is a building (`Type` `0x80001000`), so its level-0 faces answer
the ground search as the landscape's do
([Finding the ground](#finding-the-ground--read)). A machine walks onto the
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

#### The cap where two halves meet — *measured*, and *read*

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
being `0x24` ([07-objects.md](07-objects.md#stream-7-is-the-per-face-record)).

**Nothing drops the face, and nothing has to.** A mover's pair with a building
takes a triangle mask of 4 (`0x1001dbad` for the segment, `0x1001dbce` for the
push-out, [below](#collision-between-objects--read)), and a cap flagged `0x20`
is a wall to it. But a mover on the deck does not reach the cap, and it is never
paired with the half whose cap faces it. Either is enough.

- **The cap lies under the mover** (*measured*). On `fr_e_brige` the six faces
  reach from z 7.54 up to the deck's own 8.14, and stand over it only as the two
  kerbs, 0.18 from 7.92 out from the middle and 0.90 from 11.88 out. The pair
  pushes out a unit's **node sphere** about the centre the ground contact holds
  an agent sphere's radius over the ground
  ([below](#collision-between-objects--read)): the hero's 1.59 about a centre
  2.18 up clears the deck by 0.59, a small wheeled warrior's 2.59 about 3.25 by
  0.66.
- **On a half, a mover is that half's alone.** The face under its centre makes it
  the half's child ([Finding the ground](#finding-the-ground--read), step 7),
  and its collision object leaves the world's manager for the half's own
  ([Walking into a building](#walking-into-a-building--read-and-measured)). The
  world's pass pairs its own members, and it is such a pair that lists a mover
  as a building's visitor; a pair of the two halves has no contact record on
  either side and is dropped (`0x1001c1e9`–`0x1001c1f5`). So the far half's pass
  never holds a mover that stands on the near one
  ([Collision between objects](#collision-between-objects--read)).
- **Its own half's cap faces away.** The cap looks down the span, +y, and the
  mover comes at it from behind. The segment stop wants a move against the
  normal (`0x1001dd42`) and the push-out passes over a face whose plane lies
  behind the centre (`AniMesh.dll:0x1000e900`).
- **By the time it is the far half's, that cap is behind it.** The held face is
  the one under the centre, so the mover changes hands as its centre crosses
  the join, where the far half's cap stands, facing back the way it came.
- **Neither word could have hidden it** (*measured*). The cap's batch word is
  `0x100`, with no 8 for the batch mask to take (`0x1001db25`), and all three of
  the pair's filters carry 0 in both node words (`0x1001db53`–`0x1001db5d`,
  `0x1001db84`–`0x1001db98`, `0x1001dbea`–`0x1001dbf3`), so the node's own
  `0x0010` is not asked.

**Where the wall came from** (*measured* on openparkan's engine, the hero walked
up C02 Mission 04's bridge with the cap a wall to it):

| the sphere the pair pushes out | the hero is paired with | |
|---|---|---|
| the agent's, 2.18, which rests on the deck | every building its sphere meets | stops 183.8 m along, 1.7 short of the join |
| the agent's | the half it stands on | crosses |
| the node sphere, 1.59, as read | every building its sphere meets | crosses |
| the node sphere | the half it stands on | crosses |

The first row is the engine this was raised on, 2026-09-20: it pushed out the
agent's sphere, which the read of 2026-10-01 replaced with the node sphere, and
it paired a mover with every building, which this read replaces. So all four
bridges cross as read, twice over, and the three that flag their cap 4 need the
flag for nothing a mover does.

<a id="a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in"></a>
#### A pod's canopy and a mover too tall for it — *measured*, and *read*

The other faces flagged `0x20` are glass. Of the 260 level-0 faces that carry
the bit alone, 26 are the energy bridge's and **234 are `B_COMP_3G`**, in
two-sided batches whose word is `0x102`. They are a control pod's canopy: on 18
of the 21 buildings with a pod they are on the node its **first computer**'s
first entry plays, and on the three factories on the node its second entry plays,
the one before the first's.

- **A pod waits with its canopy up** (*measured*, *read*, and *seen*; *corrected*
  2026-12-20). The item plays the node between its channel's two frames, and from
  its first step the channel is at 0: the filing's word 2 holds the progress at 0
  and the update still sends every channel that 0 (`Control.dll:0x10020a87`–
  `0x10020b93`), and a channel flagged 2 plays 1 − v (`0x10009950`). Taken through
  the entry that plays the canopy, on **19 of the 21** pods the mesh's own rest pose
  has the canopy **down** on the pod's floor, which is where the item's open end puts
  it, and the shut end hangs it up: by 5.52 to 5.88 m on eighteen and by 8.68 on
  `fr_l_angar` (`openparkan verify`). `fr_l_gener` rests up and comes down 5.76 as it
  opens; `fr_m_mtp`, the main teleport, rests and waits with its ring under its pad's
  floor, its top 0.09 m below it, and raises it 8.76 as it opens. The 2026-12-15
  count of 15 left out the Small Mine, whose channel plays frames 0 to 1 flagged 2,
  so 0 puts it at frame 1, up, and the three factories, whose first entry plays a
  node beside the canopy whose lowest point does not move. So "opening" for whoever
  stands in the zone ([27-ownership.md](27-ownership.md#capture--read)) lowers the
  canopy over them everywhere but at the main teleport, where it rises round them,
  and no pod waits ringed by it. What the red is that closes round the view as the
  hero steps onto a pad in the Light Tower ("Let's Play - Parkan: Iron Strategy,
  Part 4", 21:45.1–21:46.4) is not the canopy and not that tower's pod
  ([below](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)).
- **Read, the canopy is a wall to a mover**, like the bridge's cap, from its
  front. Standing inside it a mover is behind every face. Coming to it, the hero
  passes under: the pair's sphere, its node sphere of 1.59 about a centre 2.18
  over the ground, tops out at 3.77.
- **A small wheeled warrior's tops out at 5.84** — 2.59 about a centre 3.25 up —
  and on the Small Tower the way down passes beside the hanging canopy. Played
  as read on the engine, the warrior sent to take C02 M04's plateau tower gets
  to 6.2 m from the pod, 7.6 m over its floor, is turned back by the canopy's
  side and goes round again for good. (*Measured* 2026-10-10. Standing level on the engine
  as it is on 2026-12-18, that warrior, `24swele1.dat`, has its pair's sphere 2.46 about a
  centre 1.10 m up, topping out at 3.56, and C01 M03's hero 1.59 about 1.39, at 2.98:
  [below](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read). The way down
  beside the hanging canopy was not measured again.)

**What more the read and the meshes say** (2026-12-15):
- **The canopy is a ring of walls facing out** (*measured*). All 234 faces stand
  upright, their normals level to within 1e-4, and every one faces away from its
  ring's centre; none faces up or down. On 18 meshes it is a ring of 12 faces, on
  `fr_l_angar`, `fr_l_gener` and `fr_m_mtp` of 6, 5.5 to 8.7 m tall and open above
  and below. So a mover inside the ring is behind all of it, and one outside meets
  the side that faces it.
- **Its two-sided batch does not make it push from behind** (*read*). The
  push-out's gather builds each face's plane from its stream-7 normal and first
  corner and hands `0x1000e900` that plane, the triangle and the sphere
  (`AniMesh.dll:0x1000e0c0`–`0x1000e185`); nothing between the node visit and that
  test reads the batch word, whose 2 only the hider test asks (`0x1000d865`). The
  filter's batch masks exclude 8 and `0x200` (`Control.dll:0x1001db25`), so `0x102`
  passes.
- **Nothing in the push-out leaves it out while it waits** (*read*). The node visit
  passes over a node only for its runtime flag 1, *hidden* (`0x1000dfe9`), which a
  node's last stage and a building's action 1 while it goes up set
  ([26-damage.md](26-damage.md#what-a-hidden-node-is-left-out-of--read)); the
  pair's filters carry 0 in both node words
  ([above](#the-cap-where-two-halves-meet--measured-and-read)).
- **It waits with its lower edge at the first face over the pad, or just under it**
  (*measured*, the
  canopy's node at its channel's first frame, against every node's faces at rest
  over the pod's hall-way vertex). On the 15 pods that hang it up, that edge stands
  5.48 to 5.80 m over the pad's floor, and the first face over the pad is within
  0.05 m of it on ten — 5.77 over the stores, bunkers, mines and `fr_b_tower`, 8.62
  on `fr_l_angar` — and 0.48 to 0.52 m above it on the four institutes and
  `fr_m_tower`, the plateau's Light Tower (5.62 against 6.11). *Measured* again
  2026-12-20 over all 21, each canopy at the frame its own entry plays at 0, against
  the highest floor (flagged 2) under its ring's centre: the lower edge stands
  **5.48 to 5.80 m** over it on 19, the Small Mine's at 5.78 and the three factories'
  at 5.76 to 5.79 among them, 8.67 on the hangar, and the main teleport's under its
  floor.
- ~~**The Small Mine's pod waits ringed by its canopy**~~ — **corrected** 2026-12-20:
  it waits with it up like the rest. `fr_l_mine`'s first computer plays its canopy's
  node over frames 0 to 1 and its keys stand the canopy on the floor at frame 0 and
  5.8 m up from frame 1 on, as was said, but the channel carries flag 2, so the
  item's 0 plays frame 1 and its 1 frame 0, the order `fr_b_mine` and `fr_m_mine`
  reach over frames 1 to 3. So no recording of a Small Mine is needed to see whether a
  ring keeps a unit out of a pod: none waits ringed.
- **The recording does not show it coming down** (*seen*, "Let's Play - Parkan: Iron
  Strategy, Part 4" at 10 frames a second from 21:44.5 to 21:47.4; *corrected*
  2026-12-20: the pad is the tower's dock and not its pod, and the red is the hero's own
  cockpit, [below](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)). The red the
  hero meets on the Light Tower's pad enters at the foot of the view at 21:46.3 and
  rises to about a quarter of it by 21:46.5, and its top edge stays below the eye to
  21:47.4, the walls and stairs above it untinted. A wall 5.6 m tall come down round
  the hero would cross the view from above and stand over the eye. So either what is
  red is not the canopy, or the canopy does not come down as its channel is read.
- **The red comes to rest under the eye** (*seen* 2026-12-18, bounded to this one
  lead). Read again ten frames a second from 21:45.8 to 21:47.6, the topmost red row of
  each column of the view: the red rises from the foot of the view from 21:46.3, its
  top edge reaches its place by 21:46.6 to 21:46.9 and holds it, row for row, until the
  view leaves the cockpit at 21:47.5. At rest that edge stands 55 to 60 rows of the
  view's 540 under its middle in the middle columns, about 7° under the line of sight at
  the cockpit's 1.3 rad across, and slants lower toward the sides. So what is red, once
  still, reaches from the foot of the view to under the eye and no higher. The canopy
  at either end of its channel as read could not look so: hanging 5.6 m over the pad it
  is not in view at the foot at all, and standing on the pad it is a ring 5.5 m and more
  tall round an eye lower than the 3.77 m the hero's sphere tops out at, over the eye on
  every side. What is red was not looked for further.
- **No recording looked at shows a Small Mine at its pod** (*seen*, as a sweep,
  2026-12-18; moot since the Small Mine waits with its canopy up, above). Three campaign
  missions place `smine01.dat`: *The Lost Key* (C02 M03),
  the enemy's, which is not in the let's play; *The Dead City* (C04 M02), the player's
  own from the start, so the player has none to take; and *The Convoy* (C03 M02), the neutral clan's,
  at (1085, 1351), 105 m from the vacant LWW-2 Warrior the hero boards. The target
  panel's name box was read off both of *The Convoy*'s recordings every 6 s with OCR,
  702 frames of "Part 6" and 410 of "Part 6.5", which read the buildings the player
  targets as legibly as its units (*Small Bunker*, *Small Generator*, *Small Factory*). *Small
  Mine* is up only in Part 6.5 from 3:54 to 4:06, the player in the LWW-2 Warrior with
  the mine 150 m off and going away, to 230 m; *Medium Mine* only in Part 6 at
  65:24–65:30. So neither run takes the Small Mine, and the question stays where it was.

**What lowers the canopy is the pod's own tick, for what already stands in its zone** (*read*
2026-12-18). Computer 0's record, `0x6c` bytes at the building's `+0x68`, keeps a state at its
`+0x50` that `CBuilding::SendMsg` (`Terrain.dll:0x10057550`) steps:

- **0, waiting.** For each object standing on the building it asks the zone
  (`0x10057795` → `0x10059d80`), keeps the one in it at `+0xb0`, and switches the computer's item
  on through the building's item manager, its `+0x3c`, slot 6 with 1 (`0x100577bf`–`0x100577df`),
  state 2;
- **2, opening**, until the item's state word reads 0: then 1, and the capture callback if the
  same object is still in the zone, else slot 4 below (`0x1005795d`–`0x10057a9c`);
- **1, open**, while that object stays in the zone; when it leaves, slot 4 (`0x10057865`–
  `0x100578a0`);
- **3, closing**, until the item's state reads 0, then **4**, and 5,000 ms later 0 again
  (`0x10057aa1`–`0x10057af7`).

The building's start switches each door and computer off, slot 6 with 2 (`0x1005854f`,
`0x100585be`), and `IBuilding` slot 4 (`0x1005b270`) switches computer i off and sets 3. Those,
the door opener's (`0x1005b4ce`, a door at the building's `+0x5c`, with 1), the door tick's close
(`0x1005768e`, with 2) and `0x100577df` are all the calls on the item manager in `CBuilding`'s
code: of the 17 calls through `+0x18` between `0x10056000` and `0x1005e000` the rest are the
constructor's file reads, two forwards to the agent at `+0x30`, the basement's, the render's
through the joint mesh at `+0x38`, the face query's and the construction sphere's. The zone test
reads the object's sphere centre alone, no size
([27-ownership.md](27-ownership.md#capture--read)). So the canopy comes down only round an object
already inside its zone, and nothing lowers it, or raises it further, for one outside: a unit too
tall for the hanging canopy meets it as it waits.

**No unit the AI may send is too tall for it** (*measured* 2026-12-18). The capture order is
refused above size class 2 (`Behavior.dll:0x100301a9`). Every tiny and small robot the 29
missions place on the ground, **27** models, flyers, animals and heroes left out, stands a second
into its mission with its pair's sphere topping out **2.56 to 4.07 m** over the ground, under
the 5.48 m the lowest waiting canopy hangs at
(`every_tiny_and_small_robot_on_the_ground_passes_under_a_waiting_canopy`). Of the medium ground
models measured the same way 27 of 34 top out above 5.48 m (5.35 to 6.58), and of the large all
31 (6.32 and more). So a unit too tall reaches a pod's zone only driven by the player, or by a
way in that runs beside the hanging canopy, or flying.

**The training and *Tricky Tellus* recordings** (*seen*, as a sweep, 2026-12-18). The System
line was read once a second with OCR over all seven, 3,302 frames of their lower right. *Building
is captured* stands at 107 s of training mission 2, the hero's Large Factory; at 202 s and 392 s
of *Tricky Tellus* mission 2, the hero on foot in a Small Bunker and a Small Factory; and at
273–290, 636–653, 719, 777 and 805–817 s of mission 3, *Unstable Equilibrium*. The first of
those was looked at, 200 to 274 s every 4 s: the player is on the command screen with the clan's
SWW and SFW Warriors on *Search and capture*, and at 274 s the SWW-2 is *escaping*, as a unit is
once it has taken a building. An SWW-X Warrior on `R_L_03`, `tut3_p2.dat`, tops out at 3.53 m on
the engine, so that is a small unit under the canopy and settles nothing; the later ones were
not looked at. None of the seven missions places a mine: the four training missions' buildings
are bridges, generators, factories, a hangar, a bunker, a warehouse, an institute and a main
teleport, and C01's three are bridges, generators, bunkers, factories and a main teleport, where
the same scan of the missions finds `smine01.dat` on C02 M03, C03 M02, C04 M02 and `Single.01`.
Part 2 of the let's play plays *Unstable Equilibrium* too and was not swept.

**What the push-out does with a mover taller than the canopy's lower edge** (*derived* 2026-12-20
from the read above, every step of it read). A mover's sphere meets the waiting canopy only in the
pair's third step: its segment runs at the sphere's centre, which on every ground model stands under
the 5.48 m edge, so the face query of the first step crosses no canopy face, and the second takes
only batches flagged 8, which `0x102` is not. The push-out gathers a canopy face where its plane
lies in front of the centre by h, 0 to r (`AniMesh.dll:0x1000e93b`, `0x1000e94d`), and, the
centre's projection lying under the face, takes the nearest point the first edge it lies beyond
gives (`0x1000e9a7`, `0x1000eb70`): for a face standing on its lower edge, the foot on that edge,
s under it, at D = √(s² + h²), which must be within r. The face then pushes the sphere along the
line from that point to its centre by r − D: **out by (r − D) h ÷ D and down by (r − D) s ÷ D**.
So the outward share is greatest part way in and falls to nothing as the centre comes under the
face's plane, where the face, behind it from then on, stops pushing at all; and the downward share
is the ground's to answer. Each frame's push is taken at the end of that frame's move, so a mover
is held at the canopy only where the outward share it meets exceeds its step, and a sphere that
reaches far over the edge is held where one that barely does slips under: with r 2.5 and the centre
2 m under the edge the outward share tops out at about 0.13 m, a step at 4 m/s at 30 frames a
second. A building has no contact record, so the mover takes the whole push. ~~What a ground
walker's body does with the downward share was not followed here.~~

**What the mover does with the push down: takes it, and its contact lifts it back** (*read*
2026-12-20). The push lands in the machine's slot 23 on message `0x1b` (`Control.dll:0x1000c990`,
[below](#collision-between-objects--read)). In a state with bit `0x4`, which every walker's and
every wheeled and tracked chassis's state carries, it asks the machine's object for its parent
(slot 3) and the parent's kind (slot 11, `0x1000c9eb`–`0x1000ca08`): where that is 3, a building,
and the push's z is 0 or under (`0x1000ca0d`–`0x1000ca1c`, against the 0.0 at `0x1003b18c`), it
jumps to the whole push (`0x1000ca3b`–`0x1000ca3e`, to `0x1000cae2`) and adds all three of its
parts to the body's three matrices (`0x1000cae6`–`0x1000cb62`); else it drops z and scales x and
y by |P| ÷ |P_xy|, at most 4 (`0x1000ca44`–`0x1000cad8`). A mover at a pod's canopy stands on the
pod room's floor, a face of the building, so it is the building's child
([Finding the ground](#finding-the-ground--read), step 7), and the canopy's push points down: it is
taken whole, out and down. The frame's ground contact runs after it
([Holding the body](#holding-the-body-on-the-ground--read-and-measured)): a contact that holds the
floor walks from it, finds the floor where it was, and the lift, the largest rise over the flag-1
contacts, stands the body back up by what the push took it down, in the frame the push lands in —
as it does a medium walker under C02 M03's warehouse ceiling
([Walking into a building](#walking-into-a-building--read-and-measured)). So the step neither
drops the downward share nor clamps it: it keeps it, and the contact undoes it. What moves the
mover is the outward share alone, and the reading above stands — held where that share meets the
frame's step. Off a building, on open ground, the same push would be flattened and the downward
share turned outward, by up to four times the outward part; no pod's canopy stands over open
ground.

**Part 4's red, looked at once more** (*seen* 2026-12-20, two frames a second from 21:47.4 to
21:53.4, and four a second from 21:44.5). It does not end at 21:47.5, nor does the view leave
the cockpit there: the hero, standing on the pad, has turned to another wall by 21:49.9, and the
red is still across the foot of the view at the new heading, its top edge level and lower in the
view than before. As he walks off the pad toward the doorway (21:50.4 to 21:52.4) it lowers and
goes, and the next room shows no red. So it rings the pad under the eye on every side the hero
faced, and he walks out through it, as a mover inside the canopy's ring, behind every face of it,
could; what it is, and whether it is the canopy, is not established.

**Part 4's red is the hero's own cockpit, lit red on the tower's dock** (*seen* and *read*
2026-12-20, the 4K recording at 60 frames a second, 21:45.0 to 21:53.0 and 25:57.0 to 26:03.0).
- **It is the cockpit shell.** Every first-person frame carries the hero's fifth slots at the foot
  of the view ([07-objects.md](07-objects.md#the-fifth-slot-is-what-the-units-own-view-draws)), a
  dashboard whose top edge stands at about 750 of the game view's 1080 rows, with a block at the
  lower left (x 330 to 480). Grey-blue at 21:45.0 (the band over it (83, 71, 76)) and again at
  21:52.25, it is the same shape in red between: the red's top edge is the dashboard's, the lower
  left block is red, and under the HUD's rings the shell's own panels show darker red. A band of
  it reads red over 200 at every frame from 21:46.3 to 21:49.8, and (250–253, 70–75, 60–63) at
  every tenth of a second from 21:46.7 to 21:49.9, and the red moves in the view as the shell
  does when the hero turns and walks. So "the red closes round the view" is the
  shell turning red, and its "top edge under the eye" is the dashboard's.
- **The pad is the tower's dock, not its pod.** The pod is two rooms on: at 21:51.5 the hero
  walks toward it down the corridor, its hexagon glowing green, and at 26:01–26:03 in the second
  visit he stands on it, the ring of green hanging over it and then the view going green as it
  comes down. That is `B_COMP_3G`: no diffuse, an ambient of (113, 255, 113), four cells of
  `SUN4.0` looped, blended by its alpha (source alpha over its inverse). The engine's frame of the hero on the valley tower's pod at one
  second into C02 M04 is green the same way. The orange-floored room the red comes in is `i05`, whose
  hall-way vertex P009, at (2.87, 24.16, −10.73) in the tower's frame, stands over the three
  `rech_*_i` points (2.88, 24.15, −13.09) the load group hangs `f_recharge_r` on, the dock's
  glow, id 2001; P011 and P012 lead on to the pod's P013 and P014 in `i08`.
- **The same red comes at the same dock in the second visit**, and at another: the cockpit is
  grey on the dock's floor at 25:59.75 and bright red half a second on, the hero walking through
  to the corridor; and in
  "Part 6" (-yNnsqudMzw) the hero's cockpit on the Small Bunker's dock goes red, (140, 27, 38)
  over *The Convoy*'s red scene colour with flashes to (229–238, 55–81, 54–81) at 28:26.4,
  28:27.9 and 28:29.1–28:29.4.
- **Not a canopy, a shield, a panel or a warning.** The canopy is green. The tower's shield
  effect, `f_shield_r`, has no light and draws its domes in the world. The row of indicators
  under the radar is the same before, through and after the red: repair, infrared and camouflage
  grey, the figure and the palm lit; and the figure beside it is the speed, 50 → 22 → 0 at
  21:47.25, 7 at 21:49.75 as he turns, 50 by 21:51.5.
- **What can light it there** (*read*). A light reaches the shell as it reaches any of the
  hero's batches, from the list the shade gathers for the hero's mesh
  ([11-effects.md](11-effects.md#what-a-light-does-to-a-surface--read-and-measured)), and a light
  flagged `0x80000000` only when the object drawn is its manager's own
  (`Terrain.dll:0x10047a52`–`0x10047a62`): every building lamp, kind 6, lights its building
  alone. Of the tower's load-group effects the one red light that is not kept to its owner is
  `f_recharge_r`'s, kind 7: (3, 0.6, 0.6), a range of 0 to 5 times the frame's first axis,
  `rech_d_i`'s 5.56, so to 27.8 m, falling off as x + x². Its lamps, `f_smalllight_r` on
  `Sign_Bound1` and `Sign_Bound2`, are kind 6 and stand outside on `o01`.
  **Owner-only is the object itself, not its children** (*read* 2026-12-20). The mesh's draw
  hands the shade its own interface (`AniMesh.dll:0x10014dbe`–`0x10014dd0`). The gather asks that
  object alone for its light manager (`QueryInterface` `0xe`, `Terrain.dll:0x100472f9`–`0x10047317`),
  passes over a registered manager whose lights are all owner-only unless the object registered
  with it is the one drawn (`0x10047619`–`0x10047631`), and keeps an owner-only light only on the
  same test (`0x10047a52`–`0x10047a62`): pointer against pointer, and no parent or child is asked
  for anywhere in the walk. So a hero standing in the tower, its child, takes none of the
  tower's lamps, and openparkan matches an owner-only light to its owner's instances alone
  (`parkan_render::frame::PointLight::owner`). Nor is any lamp of the tower red near the dock:
  the two red ones stand outside, 24.6 and 27.3 m from the dock's points, and reach 7 m. The
  hero's own are
  `hero_helm_light`, warm (1, 0.8, 0.5) over 0.15 to 0.35 m, and the guns' flashes, whose
  `hero_redlaser` (3, 0.2, 0.2) burns only while the laser's barrel plays.
- ~~**Narrowed, not closed.**~~ **It is the dock's room** (*read* 2026-12-23): the building's own
  lamps, which its mesh carries as area lights for whoever stands in it
  ([A building's rooms light whoever stands in them](#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
  What follows is why it is not the dock's glow, the only red an effect's light lets reach the hero in
  that room. The red is seen on the dock and in the corridor from it, grey again as the
  hero comes to the pod room (21:52.25). But by the read the dock serves only units of the
  building's clan or an ally's (`Behavior.dll:0x100192ff`–`0x10019320`), and the valley tower is
  the Enemy's, allied to the Neutral clan alone where the hero is the player's, its frame in the
  world drawn red, hostile, at 21:50.75 and 26:00.25; and the glow is a 3 s ping-pong whose range
  falls to nothing each sweep, where the red holds steady for 3.2 s and Part 6's dock flashes.
- **And the dock's glow was not running** (*seen* in the sound tracks' spectra). It strikes
  `f_recharge.wav` each sweep, a 2.3 s buzz of pulses 0.23 s apart over a line near 200 Hz. In
  "Part 6" it fills the track over the hero on the bunker's dock, 28:26.2 to 28:31.0, the control;
  in Part 4 the stretch from 21:47.6 to 21:49.6, the hero standing on the tower's dock with the
  shell red and no one speaking, holds nothing of it, only a faint tone near 4.9 kHz that runs
  before and after. So the light that turns the shell red is not the dock's glow either.
  ~~Of the lights the read lets reach the hero there none is red and on: what lights it is not
  established.~~ It is the room's (above): in the original a dock lights whoever stands on it,
  steadily, with its glow at rest and its building neutral.

**So a medium or large unit driven at a waiting canopy slides under it, unless the room's
ceiling has it first** (*derived* 2026-12-20 from the read, and *measured* on openparkan's
engine). The canopy holds a mover where the outward share it meets reaches the frame's step, and
that share is set by how far the sphere reaches over the lower edge. The ring hangs at the room's
first face over the pad or half a metre under it (above), so a sphere that reaches more than
0.05 m over its edge on ten pods, or 0.52 m on the other five measured, reaches the ceiling beside
it as well, a face the pair takes as it takes any other. *Derived*, the outward
share of a sphere of 4.38 whose centre is 4.16 under the edge — C02 M04's own medium tracked
warbot, `24mtrk1`, at the plateau Light Tower's 5.62 m ring — tops out at 0.026 m a frame, 1.6
m/s at 60 frames a second, and one of 7.5 reaching 0.5 m over at about 0.07, 4 m/s. Over the 66
medium and large ground models the missions place (35 and 31, each standing level a second into
its mission on the engine), the share against a ring at 5.48 m peaks at 0.003 to 0.33 m a frame on
the 27 medium ones that reach over it, and against one at 5.80 m at 0.001 to 0.20 on 16; the large
ones' peaks run to 4.8, but all 31 stand 6.32 m and more, over the first face over the pad of
every pod room measured but the hangar's, 8.62, under which three stand (6.32 to 7.85) without
reaching its ring at 8.67.
- *Measured*, `24mtrk1` set down on the plateau tower's pod-room floor 10 m out on its open side
  and driven at the pod: its sphere reaches 1.56 m over the ring's edge as it comes to the ring;
  the canopy's push on its sphere, taken there from the tower's own faces, is the read's to the
  millimetre, out 0.026 and down 0.141; at its 18.1 m/s, 0.30 m a frame, it slides under and
  reaches the pod (`c02_m04s_medium_tracked_warbot_driven_at_a_light_towers_pod_slides_under_its_waiting_canopy`).
- *Measured*, a unit taller than the room does not reach the canopy. C02 M04's medium walker,
  `24mwlke1`, 4.07 about a centre 2.49, topping out 6.56, set down on the same room's floor, is
  carried up out of it, ending 18.6 m over the pad; driven the small wheeled design's way into
  C02 M03's Large Factory it is held at the foot of the ramp down into the pod room, 15.8 m from
  the pod, and set down in that room at the pad's rim, 8.2 m from it, with the canopy let
  through or not. What the ceiling and the rim do to it is not followed here.

No recording looked at shows a unit too tall for the canopy at a pod, and none is needed to see
what the read gives: the waiting canopy keeps out only a mover that crawls under its edge, slower
than its outward share a frame.

**The engine does as read** (2026-12-20). A face flagged `0x20` is a wall to every mover's pair
whatever its batch, the 234 canopy faces and the energy bridge's cap alike (`parkan_sim::solid`);
until then the engine let every mover through a face flagged `0x20` in a two-sided batch, a
stand-in. The machine takes a downward push whole on a building's floor and its contact lifts it
back, as it already did. And a face the building's walk strikes from behind, which it does in a
two-sided batch, stops nothing: the pair sets the mover back only where its move runs against the
struck face's normal, (end − start) · n under 0 (`Control.dll:0x1001dd42`–`0x1001dd78`), which the
engine had asked only off a building. With the canopy a wall that mattered at once: Mission 04's
helicopter, having taken the Research Center at its pod, stood inside the lowered ring for the
whole of its escape, stopped at the glass from behind every frame; it leaves in 15 s now
(`squad::a_click_on_the_research_centre_sends_the_helicopter_to_take_it_alone_then_it_escapes`).

### A building's rooms light whoever stands in them — *read*, *measured* and *seen*

**A dock lights a unit standing on it, steadily and whatever the building's clan** (*seen*
2026-12-21, in the original): *The Field Base*'s generator, `gener01` on `fr_l_gener`, clan 2's,
lights the hero's body on its indoor dock (vertex 28, `0x620`, on node 7) with no glow drawn, no
`f_recharge.wav` and no pulse. That is Part 4's red, the hero's cockpit shell on the valley Light
Tower's dock, the Enemy's
([above](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)). ~~What lights a docked
unit is not read.~~ **It is not the dock's light but its room's** (*read* 2026-12-23). A building's
rooms are lit by their lightmaps, which a unit in them cannot take, so the building's mesh carries
its glowing faces as area lights as well, stream 20
([07-objects.md](07-objects.md#stream-20-is-a-buildings-glowing-faces-as-lights--read-and-measured)),
and a unit's draw asks the building it stands on what they shine on it. A dock's room has a red floor
and a red ceiling.

**What a unit has.** A mesh whose agent answers class 2, 3 or 4 makes six directional lights of its
own at its set-up, along both ways of its own three axes, flagged owner-only (`0x80000000`) and
against a specular, and off (`AniMesh.dll:0x100070c9`–`0x1000718a`;
[35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)). They light that unit alone and
leave no highlight.

**What its draw asks** (`0x1000b480`, its one call at `0x10014db9`). Each draw whose flags carry no
`0x200`, so every one but a panel's view:
- takes the unit's parent (`IGameObject` slot 3) and the node it hangs on (slot 16), and asks nothing
  where there is no parent or the node is −1 (`0x1000b4b4`–`0x1000b4bf`), which is a unit on the
  landscape. **Standing on a face makes the unit the building's child at that face's node**
  ([Finding the ground](#finding-the-ground--read)), whatever node it is, indoors or out;
- takes the **centre of its own node sphere** in the world (`IJointMesh` slot 3 with the request at
  `0x10026528`, {`0xfff`, 0, 1, 2}, the default one, `0x1000b4f6`–`0x1000b516`), and turns the six
  ways by its own matrix, `+0x164` (`0x1000b51d`–`0x1000b54a`);
- hands them to the parent's `IJointMesh` slot 11 (`0x1000b581`). Where it answers 0 the six stay
  off; otherwise each takes its colour and goes on (`0x1000b5c9`, `0x1000b5d7`) until the draw has
  filed its batches (`0x10015153`–`0x1001517f`).

**What the building answers** (`0x10011260`). It takes the mesh the node belongs to, answers 0 where
that has no stream 20 (`0x10011306`), and otherwise adds up **every** record of it, each through its
own node's matrix as posed. With *v* the way from the light to the unit's middle, *n* the light's
normal and *w* the way one of the six travels, that one gains

    colour × 3 × area × (v · n) × (v · w) ÷ |v|⁴

where v · n is above 0, and v · w × −0.1 stands in for v · w where that is below 0 (3 at
`0x10020a38`, −0.1 at `0x10020a3c`): the light of a flat lamp, both cosines over the square of the
distance, with a tenth of it on the unit's far side. There is no reach, no test of which room the
unit is in and nothing standing in the way, so a unit takes a little through the walls.

So **it lights units and nothing else**, the hero, a warbot and an animal alike; it is steady, takes
no notice of clans or of speed, and makes no sound. A dock at work sweeps its glow's light over it,
on another manager, and neither gives way: Part 6's shell on the Small Bunker's dock holds
(140, 27, 38) with flashes to (229–238, 55–81, 54–81) at 28:26.4 to 28:29.4.

**Which rooms light what** (*measured* over the 21 buildings that have an interior). The rooms are
marked by colour:

| room | the lamps' colour | area, m² |
|---|---|---|
| the ten indoor docks | red, over the floor and the ceiling, and yellow lamps | 238.9–241.3 and 46–97 |
| the generator's dock, of the ten | a darker red, (0.49, 0, 0), and red lamps | 184.2 and 16.3 |
| the nineteen pod rooms | light green, (0.63, 1, 0.48), over floor and ceiling, and red lamps | 178.5–218.3 and 28–59 |
| the generator's pod room, of those | dark green, (0.01, 0.5, 0.01), and green lamps | 184.2 and 16.3 |
| the main teleport's and the large ruin's out places | near white and blue | 305–306 and 81.0 |
| halls, stairs and corridors | white, blue, green or yellow | 9–224 |

The outdoor docks, the ore places and the main teleport's in places (`0x8000`) are on exterior nodes
and have no lamp of their own, so a unit there takes only what comes through from the rooms; the
Outpost, a bridge and the small ruins carry no stream 20 and light no one.

**Set against Part 4** (*seen* and *measured* 2026-12-23, the 4K recording, ten frames a second). The
hero runs in along the corridor from the east at 14 m/s and stops on the dock. The shell's panel
under its rail, and its flat face under that, against the engine's from the same corridor by the
distance to the dock:

| recording | panel | face | engine, m out | panel | face |
|---|---|---|---|---|---|
| 21:45.7 | (87, 114, 94) | (53, 68, 67) | 12 | (78, 106, 78) | (43, 57, 51) |
| 21:46.0 | (116, 114, 95) | (62, 57, 59) | 8 | (91, 106, 78) | (50, 57, 51) |
| 21:46.1 | (172, 111, 92) | (102, 61, 62) | 6 | (163, 106, 78) | (94, 57, 51) |
| 21:46.2 | (212, 110, 91) | (127, 54, 56) | 4 | (229, 106, 78) | (145, 57, 51) |
| 21:46.5 | (244, 114, 94) | (246, 55, 56) | 1 | (255, 106, 78) | (251, 57, 51) |

Green and blue stand still while red climbs from under them to the top: a pure red light on a shell
the other lamps light evenly, which is what the read's two flat lamps of (1, 0, 0), 119 m² each over
the floor and the ceiling, give. ~~Its colour is a
fifth green and blue, the share of (3, 0.6, 0.6)~~: that was red held at the top while the frame's
own green and blue were still coming up. The steps are the run's: 0.4 s from 12 m to 6 m is 14 m/s.
Walking out toward the pod the red goes the same way, (240, 112, 95) and (246, 48, 51) at 21:51.4,
(224, 94, 80) and (160, 47, 51) at 21:51.7 against (250, 106, 78) and (162, 59, 53) 8 m out in the
engine, and by 21:52.2 the shell is the corridor's brown.

**What it is not** (*read* 2026-12-21, and it stands). The red comes at seven times the speed a place
counts an occupant at (`Behavior.dll:0x10018924`, `0x10018492`), so it was never the dock's work:
- **Not the dock's glow.** A dock serves its building's clan and a clan its behaviour calls friendly
  (`Behavior.dll:0x100192ff`–`0x10019320`; `MBehaviour` slot 53, `0x1000d4f0`: the same clan,
  or a relation of 1 or 2 and the second record's 2), and only an occupant it counts. The glow's
  light is made switched off (`Effect.dll:0x1000f6ab`–`0x1000f6b1`, its latch `+0x24` at 0 by
  `0x1000f4c5`). Mode 0's *t* is the instance's `+0x28` (`0x10005cd1`), which only the
  constructor (`0x100074a7`) and the manager's slot 7 (`0x100047c6`) write, and ping-pong takes
  0 to 0 (`0x100060dd`–`0x100060f0`). A stopped glow falls back to its own mode at its end
  (`0x10008134`), and an instance switched off runs every emitter at *t* = −1 (`0x10007a30`),
  which turns the light off (`0x1000f490`). The class-25 item, its word clear and its latch at 0,
  runs neither group (`Control.dll:0x1002091a`–`0x10020922`). Nor is it heard: `f_recharge.wav`
  correlates at 0.654 at 28:27.37 over Part 6's own dock, *the control*, and at 0.058 at best over
  Part 4's 21:35–22:00, where the same sweep finds `f_door_move.wav` (0.687), `Step_hm.wav` (0.409)
  and `i_radar.wav` (0.514).
- **Not the dock's own work.** The occupancy refresh (`Behavior.dll:0x10018310`) asks what it
  counts for two interfaces, its velocity and its origin, and writes only its id into the place's
  own list (`0x100184d1`).
- **Not an effect's.** Every lamp effect of either building stands 18.1 m and more from its indoor
  dock and lights its owner alone. The earlier search for "a light made outside the effects" went by
  who asks for a light manager, interface `0xe`, and the mesh was on its list; what it makes there
  had been read, but not whom its draw asks for the colours.

**The engine does as read** (2026-12-23, in place of a light it stood at every dock): the mesh reader
keeps stream 20 (`parkan_formats::mesh::RoomLight`), `parkan_sim::room_light` adds it up,
`Play::room_light` asks for whoever stands on a building, and the model's shader takes the six on
the material's diffuse, in the world's views and not the panels'. *Measured* on it, the hero on the
valley tower's dock takes (181.5, 0.1, 0) on a face turned down and (32.5, 0.4, 0) on one turned up,
both far past the 7 the knee ends at; on *The Field Base*'s (69.3, 0.6, 0) and (14.2, 0.2, 0); 8 m
out on the tower's corridor (2.8, 0.4, 0) on a face to the dock; a medium tracked warbot on the
dock (155.7, 0.1, 0) (`campaign::a_dock_room_lights_whoever_stands_in_it_red_steadily_and_whatever_its_clan`).

**Not established.** Whether the recordings show a warbot lit so in a room: by the read it is, and no
clip looked at has one on an indoor dock.

### Collision between objects — *read*

**Who is in the pass** (*read*):
- **Every agent has a collision object.** The agent build makes one whatever
  its kind, once the world has a collision manager (`AniMesh.dll:0x10003382`).
  A tree, a stone, a building's agent and a unit alike.
- **Where it registers.** It joins the manager of the first ancestor above its
  owner that answers `0x203` (`Control.dll:0x1001fe40`), which for a placed
  object is the world's. A building's agent makes a manager of its own
  ([26-damage.md](26-damage.md)), so objects placed inside or on a building
  join that one instead.
- **Who has a contact record.** Only rounds and units do, and a unit's is what
  moves it.
- **An entry is the collision object plus 0x20.** The object keeps two vtables,
  `0x1003c2fc` and `0x1003c2f4` (`Control.dll:0x1001f2f4`), and joins its
  manager by handing it `this + 0x20` (`0x1001f611`). So every offset below,
  and the flags and mass the pass reads, are that much past the object's own:
  entry `+0x10` is object `+0x30`, the flags; `+0x14` is `+0x34`, the mass;
  `+0x18` is `+0x38`, the first sphere; `+0x38` and `+0x3c` are `+0x58` and `+0x5c`,
  the face source (interface `0x18`) and the push-out (`0x25`); `+0x40` is
  `+0x60`, the manager itself (interface `0x203`). All seven are written by the
  attach, message 4 with a zero argument (`0x1001f598`–`0x1001f607`).
- **A unit and a building keep two spheres** (*read* 2026-10-01). Each is seven
  floats: a start, an end and a radius. The first lies in the object, at `+0x38`
  (entry `+0x18`). The second is a record of its own, 0x1c bytes, that the
  constructor allocates for kinds 4 and 3 alone and keeps at `+0x54`, entry
  `+0x34` (`0x1001f2ee`–`0x1001f332`); every other kind leaves that pointer 0.
  - **Message 1 fills both** (`0x1001fec0`, case 0 of the switch at
    `0x1001f548`, whose byte table at `0x1001f64c` is indexed by the message
    less one: 1, 4, 21 and `0x1c` are its four cases). Start and end are both set
    to the centre, so each frame's segment begins where the object stands as the
    frame's message 1 reaches it. Message `0x1c` (`0x10020010`) then writes the
    two ends again, after the move.
  - **The first is the agent's sphere**: interface `0x18` slot 9 asked with 2
    (`0x1001fef5`), the parts' header spheres joined
    ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)). **Slot 9's
    argument is a space, not a choice of sphere** (`AniMesh.dll:0x10014587`):
    with 2 the sphere at `+0x110` goes through the matrix at `+0x160` into the
    world, and with anything else it is handed out as it lies. The slot answers
    no other sphere.
  - **A unit's second is its node sphere**: interface `0x20` slot 3
    (`AniMesh.dll:0x1000f3b0`) asked with 2, no node and the request at
    `Control.dll:0x10046e40` (`0x1001ff3a`–`0x1001ff9e`). That request is
    `{0xfff, 0, 1, 2}`, which is `AniMesh.dll`'s own default, so the slot
    answers the sphere over the exterior nodes' boxes
    ([Finding the ground](#finding-the-ground--read)) — the sphere whose centre
    the ground contact holds the body about.
  - **A building's second is its construction sphere** (*read* 2026-10-10). The
    fill asks its device manager, interface `0x204`, slot 12 with 2
    (`0x1001ffb3`–`0x1001fffa`, `0x1002c500`), and copies the four floats it
    writes; message `0x1c` moves a unit's second sphere's end and leaves a
    building's alone (`0x10020086`). Slot 12 is one routine with two answers.
    - **Through its pointer, a sphere.** It asks the control system's owner for
      interface `0x17`, `IBuilding` (`0x1002c507`–`0x1002c51f`). A building
      answers, and its slot 15 is handed the space and the pointer
      (`0x1002c532`): `Terrain.dll:0x1005c540`, which its own panic names
      `CBuilding::GetConstructionSphere`. Anything else falls to interface
      `0x18` slot 9, the control's `+0x24` (`0x1002c537`–`0x1002c543`): the
      agent's sphere, the same one its first sphere is.
    - **In `al`, whether a shield's bubble is up**: both shield devices present,
      switched on and whole (`0x1002c546`–`0x1002c581`,
      [26-damage.md](26-damage.md#shields-a-generator-a-deflector-six-sectors--read-and-measured)).
      The sphere is written either way, shield or none, and the collision
      object does not look at the answer.
    - **The construction sphere**, in the building's own frame
      (`Terrain.dll:0x1005bd70`, kept at `IBuilding + 0xe0` and worked out
      while its radius reads 0): the outer ring of the ground plan as
      `IBasement` slot 3 hands it out unplaced (`0x10057eaf`); the centre the
      middle of the box round its points; the radius the farthest point's
      distance from that centre **with the point's own z taken as 0**
      (`0x1005c3bd`), + 5 (`0x1005c46c`), and + 15 more where the name the
      object's interface `0x24` hands out, lower-cased, holds `mine`
      (`0x1005c480`–`0x1005c50c`). **The box's upper corner starts at
      `FLT_MIN`**, the smallest positive float, where its lower starts at
      `FLT_MAX` (`0x1005bdf9`–`0x1005be2b`), so on an axis the whole ring lies
      below 0 the box ends at 0. *Measured*: that is z on 17 of the 30 plans
      and no other axis on any — a ring drawn under the model's origin, at
      −12.16 on three bridges and −29.39 on `fr_l_ruin`, puts the centre half
      way up to it. Asked with 2, the centre goes through the building's
      matrix and the radius is kept (`0x1005c56b`–`0x1005c5dd`).
    - *Measured*, over the 30 ground plans of `fortif.rlb` against each mesh's
      own header sphere: the construction sphere is the **wider on 23**, by
      10.8 to 31.8, and sits on the ground plan where the header's sits in the
      body, 1.1 to 40.6 away on those 23 — the Small Tower's 46.7 about
      (0, 5.3, 2.7) against 33.6 about (0, 5.3, −3.8), the Large Factory's 118.8
      against 107.2. The other seven are the four bridges, `fr_l_ruin` and the
      two main teleports. A bridge half's ring is its abutment's, y −44.8 to
      2.6 on three and ±63.1 on the energy bridge, so its sphere, 39.4 on the
      three and 74.6 on the fourth, stands at the bank and holds little of the
      span, whose decks run out to y 37 to 186.
    - **The name `mine` is looked for in is the agent's own member** (*read*
      2026-11-10). `CBuilding`'s `QueryInterface` (`0x10057d50`, then the table
      at `0x10057d2b`) answers 0, 6, `0x11`, `0x17` and `0x18` itself and hands
      every other id to its agent's own table (`0x10057cf6`, through `+0x34`, the
      agent's `+0x130`, whose slot 0 looks the id up at `+0x198` and asks no
      outer, `AniMesh.dll:0x100012d0`). The agent's constructor files its
      sub-object `+0x134` as `0x24` (`0x10001181`), and that interface's slot 2
      (`0x100025e0`) looks up the part whose id is the key in the agent's part
      list (76-byte entries at `+0x6e4`, the id at `+0x48`) and hands out the
      entry's `+0x20`. The routine asks for key 0 (`0x1005c4a7`), and part 0 is
      the one the agent's load enters with the library and member it was loaded
      from (`0x10003102`–`0x10003147`, the id 0 at `0x1000311f`).
      `CBuilding` loads its agent from its `FORT` record's first slot
      (`Terrain.dll:0x10055e95`, the record's `+0` and `+0x20`), so the name is
      the `bu_` record's: `bu_b_mine`, `bu_l_mine`, `bu_m_mine`. *Measured*: on
      all 34 `FORT` records the first slot's member holds `mine` exactly where
      the record's own name does, on the three mines, and of the 76 building
      assemblies the 8 whose root names a mine are the 8 of Type `0x80000004`.
      The engine reads the `bu_` name now; the `fr_` name it took before agrees
      on every shipped building.
    - **A building's own pass drops a bubble contact under its lowest contour
      corner** (*read* 2026-11-10). After the touch (`0x1001d703`) the resolve
      compares the object the bubble belongs to with the manager's context entry
      (`0x1001d7fb`–`0x1001d80c`, the pass's `+0x3c`), and where they are one,
      asks the manager's `+0x14` slot 7 for a height and clears the contact's
      flag 4 when the height is above the contact point's z
      (`0x1001d846`–`0x1001d85b`). The manager's `+0x14` is what its attach
      gets from its owner for interface `0x11` (`0x1001ce30`–`0x1001ce3b`); a
      building's manager is made by its agent with the building as its owner
      (`AniMesh.dll:0x10003538`, the agent's `+4`), and `CBuilding` answers
      `0x11` with its `IBasement`, `+4` (`Terrain.dll:0x10057cb9`). Slot 7 of that
      (`0x10056aa0`) hands out `CBuilding + 0xe0`, which the constructor sets to
      100,000 (`0x100569c4`) and slot 6 (`0x10056a80`) overwrites. The one call
      of slot 6 on an `IBasement` in the install is the insertion's
      (`0x10014654`; `analysis/slotcalls.py 0x11 6` finds 4 candidates among the
      608 calls at `+0x18`, the other three a `g_FastProc` transform, an archive
      read and a collision object's slot 6), and it hands the building the
      **lowest corner of the cut outer contour**, the
      minimum kept beside the mean in the same loop (`0x10010ea8`,
      `0x10010f55`–`0x10010f79`). A round meets a building only in the
      building's own pass, as its visitor
      ([Walking into a building](#walking-into-a-building--read-and-measured)),
      so the drop holds for every bubble contact a building has: the part of the
      construction sphere under the ground round it meets nothing, and a
      building not yet inserted, at 100,000, has no bubble contact at all.
      *Measured* over the 167 placed buildings: the floor is at or under the
      base on 163, a median 1.11 m and at most 11.78 under it; three stand over
      it by under a centimetre and Campaign 2's first bridge, on its file
      height, by 1.00. The sphere's centre is over the floor on 136 and within a
      millimetre of it on the other 31, so the drop takes the sphere's lower half
      or more and leaves its dome.

    A round is swept against this sphere, and against a unit's first
    (`0x1001d6c4`–`0x1001d6da`): what the touch finds is the round's **bubble
    contact**, flag 4 in its contact record, kept in order of distance
    (`0x1001d703`–`0x1001d97f`). The mesh test follows whatever the touch found
    (`0x1001d982`–`0x1001d990`), so the sphere gates nothing; whether there is
    a bubble to meet is asked later, when the round answers its contacts
    ([26-damage.md](26-damage.md#a-round-meets-a-bubble--read)).
- **What the pass skips.** It passes over an entry whose flags carry 1
  (`0x1001c1e3`), and one whose first sphere's radius is still below 0
  (`0x1001c15a`).
  **Nothing sets that flag** (*read*, with a control). The flag is object
  `+0x30` bit 0; the constructor clears it (`0x1001f2c0`), the object's own
  slot 4 sets it (`0x1001fe10`) and slot 3 clears it (`0x1001fe00`), and slot 3
  is called once, by the object itself, at the end of message 4 with a non-zero
  argument — the detach (`0x1001f62d`). Neither body is referenced anywhere in
  `Control.dll` outside the vtable, and of every indirect call at `+0x10` in
  the install that passes no argument, **none** has a receiver that could be a
  collision object. The control is the same enumeration at `+0x8`, slot 2,
  which finds `AniMesh.dll:0x10001850` sending a message to the collision
  object the agent keeps at `+0x154`. So **no entry is ever skipped** in the
  shipped game.
- **Which pairs go on.** A manager keeps its **members** (`+0x20`, eight bytes
  each: the entry and its contact record; the count at `+0x24`) and, for the
  length of one pass, its **visitors** (`+0x30`, `+0x34`). The pass takes each
  member against every member before it, and each visitor against every member
  (`0x1001c1b7`–`0x1001c256`). A pair goes on only when one side has a contact
  record (`0x1001c1e9`) and the swept spheres touch within the frame
  (`0x1001e9f0`). The spheres swept are the **first** ones, the agents'
  (`0x1001c203`, `0x1001c206`). A unit against a tree, a stone, a building or
  another unit qualifies; two pieces of scenery never do, nor two buildings.
- **A mover standing on a building meets that building and no other**
  (*read* 2026-10-10). An object is a member of one manager, the first
  ancestor's that answers `0x203`: on becoming a child it leaves the one it was
  in (`0x1001fea0`, the manager's slot 6 with its id) and joins that
  (`0x1001fe40`, slot 5), and a unit on a building's face is the building's
  child. It is then no member of the world's manager, and the world's pass is
  what lists a mover as some building's visitor, out of a pair of its own
  members (`0x1001c222`–`0x1001c244`). So a mover on a building is handed to
  that building, the context of the pass it is a member of, with no swept test
  (`0x1001c1ae`), and to that pass's other members and visitors — units and
  rounds. Another building, a tree or a stone is never brought into it: none has
  a contact record, and a pair of two without one is dropped. It is one of the
  two things that carry a mover over a bridge's join
  ([The cap where two halves meet](#the-cap-where-two-halves-meet--measured-and-read)).
- **Nothing takes a unit out of the pair with the building it stands in**
  (*read* 2026-10-01). From the top of the pass (`0x1001c040`) the gates are
  the manager's own context entry's skip flag (`0x1001c04d`), each entry's skip
  flag and radius, the contact record and the swept test. A building's own pass
  hands every member and visitor with a contact record to the pair against the
  building with no swept test at all (`0x1001c1ae`–`0x1001c1b2`). Inside the
  dispatcher the one exclusion is a round against the **unit** that fired it:
  the owner's id and kind 4 both (`0x1001d6a9`–`0x1001d6c1`), so a building's
  own round is not taken out here. No child relation, property or door is asked
  before the push-out, which asks the door only face by face.
- **Handlers.** A pair one of whose entries has a handler (`+0x40`, slot 7)
  goes to it, the later entry's first (`0x1001c222`–`0x1001c244`); a pair of two
  with none goes straight to the resolve (`0x1001c246`). `+0x40` is **the
  object's own manager**, not the one it joined: the attach asks the object's
  owner for interface `0x203` (`0x1001f600`), and where it answers makes the
  object that manager's context (slot 4, `0x1001f616`). A building's agent
  answers and a unit's does not, so the handler is a building's alone, and its
  slot 7 lists the other entry as a visitor (`0x1001c500`,
  [Walking into a building](#walking-into-a-building--read-and-measured)). The
  manager an object joined is its `+0x1c` (`0x1001fe54`).
  A pair with no round goes to `0x1001daf0`, with **the larger sphere as the
  obstacle A and the smaller as the mover B** (`0x1001d647`), measured by the
  first spheres' radii. A must answer interface `0x25`, or the pair ends
  (`0x1001db07`).
- **The landscape** is the manager's context entry, kind 1. A unit meets it
  only through the map box ([below](#the-map-edge--read)); the ground search
  holds it up.

**B's move.** The pair copies B's seven floats from its **second** sphere
where it has one, and from the first only where it has none
(`0x1001dc9d`–`0x1001dcb0`): a unit moves, is stopped and is pushed out as its
node sphere, not as the agent's. B's segment runs from that sphere's start to
its end, with its end moved by B's accumulated push this pass less A's
(`0x1001dcb2`). Every contact record's push is zeroed as the pass starts
(`0x1001c077`). A push P starts at 0:

1. **Faces stop B.** B's segment runs through A's level-0 faces (interface
   `0x18` slot 6). Triangles flagged 4 are passed, and so are batches flagged 8
   and, unless B's collision flags carry 4, batches flagged `0x200`. The filter
   has the round query's shape with triangle mask 4 in place of `0x24`
   (`0x1001db5f`–`0x1001dbb8`). If B's move runs against the struck face's
   normal, B's end goes back to its start and P becomes start − end
   (`0x1001dd42`).
2. **Small faces stop large movers.** A second query takes only batches flagged
   8 (`0x1001dbeb`). When the face it strikes has a shortest edge whose square
   is under 235 and B's class is 4 or more, or under 160 and B's class is 3 or
   more, B's end goes back to its start the same way (`0x1001deb7`,
   `0x1001deea`). **The class is the size class** (*read*).
   It is the first dword of message `0x201` through B's interface `0x10` slot
   26; interface `0x10` is the `MBehaviour` the agent build puts at `+0x17c`
   and files under that id (`AniMesh.dll:0x100034bd`, `0x1000361f`), its slot
   26 is `Behavior.dll:0x1000a490`, and variable `0x201` there answers
   `&[this + 0x960]` (`0x1000a533`) — the field set once at `0x10005e8f` from
   the machine's own slot 54, `0x1000cee0`. So the hero, class 2, is never
   stopped this way, and a class-3 or class-4 machine is.
3. **A's shape pushes B out** (`AniMesh.dll:0x1000d410`, *read*). B's sphere
   at its end goes to A's interface `0x25` slot 3, **its radius held to 7.5
   when B is a robot** (`0x1001df7a`–`0x1001dfb2`, the float at `0x1003c044`).
   The word the hold tests for `0x1000000` is B's **Type**: B's interface
   `0x10`, its `MBehaviour`, asked at `0x1001dde2`, and that interface's slot 14
   (`Behavior.dll:0x10008c50`), which answers `+0xafc`
   ([30-turrets.md](30-turrets.md#the-turret-decides-what-the-unit-is--measured-and-read)).
   `0x1000000` is `CLASS_ROBOT`, on every robot's Type; an animal's is
   `0x20000000` and a building's carries `0x80000000`, so theirs go whole.
   Unlike the ground contact's hold this one has no 20 from which the radius is
   kept. The push it returns is added to P (`0x1001e007`):
   - **Gather.** The pose walk runs. Every node whose level-0 slot sphere
     overlaps B's sphere is visited (`0x1000dfe0`). Each triangle that
     `0x1000e900` accepts, given the triangle, its plane and the sphere, gives a
     direction to B's centre and a distance, turned into the world
     (`0x1000e0c0`). The faces are kept sorted by distance. `0x1000e900`
     (*read*) passes over a triangle whose plane lies behind the centre or more
     than r in front of it. It projects the centre into the plane and keeps
     that point when it is inside the edges; otherwise it takes the closest
     point on an edge or a corner (`0x1000eb70`). So a face pushes only from its
     front, from its closest point.
     - **Which edge** (*read*, `0x1000e9a7`–`0x1000eb1e`). The edges are taken
       in the order a→b, b→c, c→a, each as (e × n)·(q − start) with e the edge
       made unit and q the projection. The **first** edge that gives more than
       0 decides alone; the other two are not looked at.
     - **That edge's point** (`0x1000eb70`–`0x1000ed4e`). The projection must lie
       within √(r² − h²) of the edge's line, h the height over the plane, or the
       triangle is passed over. Then t = (q − start)·e: below 0 the point is the
       edge's start and above its length its end, either of which must lie
       within r of the centre; between, the point is the foot on the edge at a
       distance √(s² + h²). So near a corner the first edge's end stands in for
       a nearer point through the next edge (*derived*).
   - **Hidden faces go** (*read*, `0x1000d7a5`–`0x1000dac0`). A face whose
     centroid, (a + b + c) ÷ 3, is hidden from B's centre by another gathered
     face is dropped.
     - **The order.** The faces are tested from the last, the farthest, to the
       first. A hidden face is taken out of both lists at once
       (`0x1000dade`–`0x1000db57`), so it hides nothing after. Each is tested
       against every other face still in the list, from the last.
     - **The crossing** is `Ngi32.dll`'s `g_FastProc` slot `+0xb4`, whose
       generic build is `0x1001fa00` (set at `0x10003cca`): with p₀ in front of
       the face's plane or on it, it answers only a segment that runs against
       the normal and reaches the plane before p₁
       (`0x1001fa2a`–`0x1001fa66`). The test runs it from the centre to the
       centroid (`0x1000d8c5`). When the hider's batch word, record `+0x40`,
       carries 2, it runs it both ways, centroid to centre first
       (`0x1000d86c`–`0x1000d8a4`).
     - **Inside the hider** (`0x1000d8d3`–`0x1000dab8`). The crossing is
       measured in the plane that drops the normal's largest axis, x before y
       and either before z on a tie. Each edge in the order c→a, a→b, b→c gives
       the cross product's component on that axis times the normal's. The
       first edge within 1e-5 of 0 (the float at `0x1002097c`) hides the face
       at once, whatever the others give; one below 0 does not hide it; three
       above 0 hide it.
     - **Floors hide too.** The test reads no triangle flag, so a floor, flagged
       2, hides a face behind it before the filter below takes the floor out.
     - **The record** (`0x1000d61b`–`0x1000d765`, 0x48 bytes): the three
       corners, the normal twice, the plane's −n·a, the batch word `+0x40` and
       the triangle word `+0x44`.
   - **Filter.** What is left is filtered by batch and triangle flags. The
     batches go as in step 1. The triangles go by a third filter of the pair's:
     flagged 4, and **flagged 2 unless B's collision flags carry 8**
     (`Control.dll:0x1001db2b`, `0x1001dbce`). The pair passes that filter as the
     push-out's fourth argument (`0x1001dfdb`), and the push-out tests every face
     against it (`AniMesh.dll:0x1000db93`). The step-1 filter goes in as the
     third argument, and where the push-out uses it is not traced.
   - **Accumulate**, nearest first (`0x1000dd7d`–`0x1000def8`). Take a face
     with unit direction d and depth p = r − distance, and let s = P·d. If
     s < p, take d′ = d − (d·P)P ÷ |P|², the part of d square to the push so
     far (d′ = d while |P|² ≤ 1e-4). Then P += d′ × (p − s) ÷ (d′·d), or
     P += normalised d′ × (p − s) when |d′·d| ≤ 0.002. So P meets each face's
     depth without undoing the faces before it.
   - **Clamp.** P is held to 4r (`0x1000df50`, `0x10020970`).

**Sharing the push.** P under 1e-6 in squared length is no contact. Otherwise P
is shared by **mass squared** (`0x1001e0db`), the owner's property 0x7c copied
to the collision object on message `0x1c` (`0x10020038`). B moves by
P × m_A² ÷ (m_A² + m_B²) and A by −P × m_B² ÷ (m_A² + m_B²). A side with no
contact record does not move, and the other takes all of P (`0x1001e05f`). So
a unit meeting a tree, a stone or a building takes the whole push. Each moved
record gains flag 8.

**The mass is what the machine weighs** (*read*, and *measured*). Property
`0x7c` is one of the 37 the control system's own property interface implements
([13-control.md](13-control.md#the-property-interface-is-not-where-the-names-are));
all the addresses here are `Control.dll`'s. `id − 1` indexes the byte table at
`0x1000e5e8` into the jump table at `0x1000e554`, and 124 shares its case with
104 and returns `&control[+0x538]` (`0x1000e0ac`). `+0x538` is where the weigh
routine accumulates ([Load](#load--read-and-measured)): it is zeroed at
`0x1000fadb`, each node's density × volume and armour's weight over its area
are added at `0x1000fbba` and `0x1000fc3f`, and the spare payload is the
authored payload plus the chassis's body less it (`0x1000fc57`). It is the
"Weight" the stat panel shows × 0.001 in t, and it is **not** the file's +124:
that is the authored payload, which property `0x88` hands out from
`[+0x46c] + 0x68` (`0x1000e17a`).

- *Measured*, over the shipped assemblies: **all 382** units under `UNITS`
  weigh something, from **271 kg** (`s_arah`, an `A_L_04` animal) to
  **4,804,877 kg** (`m7_tow`, the Small Tower on `R_B_06`), and by size class
  2,523–3,501 (class 1), 271–76,155 (2), 16,510–40,511 (3) and
  43,367–4,804,877 (4).
- **A static object answers nothing.** The mass field starts at 0
  (`0x1001f2c3`) and only message `0x1c` writes it, from the owner's property
  `0x7c`; a tree, a stone or a bridge carries no control system to answer it.
  It never matters: neither has a contact record, so it takes none of the push
  anyway.
- *Derived*, on Mission 01: the hero weighs **3,300 kg** and `tut1_e1`
  **3,239**, so a push between them is shared almost evenly — 0.491 of it to
  the hero. The neutral flyer `tut1_mf1` weighs **25,699**, so a push between
  the two gives the hero **0.983** and the flyer 0.017: the hero is shoved
  aside and the flyer hardly moves.

**When it happens** (*read*,
[26-damage.md](26-damage.md#the-hit-test--read-and-measured); *corrected*
2026-10-31). The world's takt (`World3D.dll:0x10006bf0`) sends every object
message 1, and the control system's tick moves the machine. Then the pass runs,
and **the push is the pass's last act**: for each member whose contact record's
flags are set, last member first, it calls the object queue's slot 8 with
message 6 and sub-code `0x1b` (`Control.dll:0x1001c2e7`–`0x1001c318`; the queue
is what `GetQueue` hands the manager, `0x1001ce3d`). Slot 8
(`World3D.dll:0x10006460`) is no post. It finds the object in the registry and
sends it the message there and then (`0x10006a80`). The post is slot 7
(`0x10006090`), whose records wait in a list the takt delivers only after
message `0x1c` (`0x10006cf9`–`0x10006d5f`), and an earlier reading here put the
pass's sends in that list. So the frame is **the move, the pass with its push,
and then the ground contact**: the push lands before this frame's contact, and
the contact holds the body where the push has left it.

**The ground contact is message `0x1c`** (*read*). The control system's message
switch (`Control.dll:0x10007cc2`, messages `0x14` to `0x1c`) sends `0x1b` to
slot 23 (`0x10007cda`, the push below) and `0x1c` to slot 24 (`0x10007d03`).
Slot 24 (`0x1000cb80`) runs the ground contact (`0x1001a450`) for an agent of
kind 4, a unit, at `0x1000cb98`, the ground contact's only caller. So:

- **it runs once a frame, not once a state step:** after the move, the
  collision pass and the push;
- **its dt is the frame's:** the machine tick keeps the milliseconds since its
  last at `+0xe8` (`0x1000bcfd`–`0x1000bd03`), and the lift's fall reads that
  × 0.001 (the float at `0x1003c018`, `0x1001b41b`).

**The machine takes the push** on message `0x1b` (`0x1000c990`, slot 23),
for record flags 8 or `0x10`, by moving its position — the velocity is
kept:

- with state bit `0x4` the push is made **horizontal**: its z is dropped and
  x and y are scaled up to keep its length, at most ×4 (`0x1000ca44`) — unless
  the machine's parent is of type 3 and the push points down, when it is
  taken whole (`0x1000c9eb`);
- without bit `0x4` it is taken whole.

**Where the frame is drawn** (*read*, and *seen*). After all of it. The mission
loop calls `stdCalculateGame` (`iron3d.dll:0x1005ea69`) and then, on the same
pass, `stdRenderGame` (`0x1005ed4e`), and the takt runs whole inside the first
(`World3D.dll:0x10013a69`). Each of the three hands the mesh its matrix as it
moves the body, through the agent's `IGameObject` slot 7 (`AniMesh.dll:0x10001fb0`;
the mesh copies the answer to its `+0x164` and marks its walk due,
`0x100072bd`–`0x100072de`): the tick its phase pose (`Control.dll:0x10005a85`),
the push (`0x1000cb6b`, once it has added itself to all three of the body's
matrices) and the contact (`0x10015f0f`). So **what is drawn is the contact's
answer to the push**. A push down on a building's floor is lifted back in the
frame it lands in, by the contact's lift straight up, and only what the push
moved sideways shows. C02 M03's medium walker under the Small Warehouse's ceiling
([Walking into a building](#walking-into-a-building--read-and-measured))
stands where its legs hold it in every frame: no dip to see, which
is what "Let's Play - Parkan: Iron Strategy, Part 4" has at 60 fps (1:43,
15:13–15:15). openparkan runs the four in this order since 2026-12-13.

**The machine stands between its step's two ends all this while** (*read*). The
body keeps three matrices: where its step began (`+0xf0`), where it ends
(`+0xb0`) and where the tick has put the mesh between them (`+0x130`). The push
(`0x1000cb6b`) and the lift (`0x10015e7f`–`0x10015f03`) are added to all three, so
neither is undone as the step plays on. The collision object takes its spheres
from the mesh's matrix: where the last contact left it as message 1 reaches the
agent, before the control's tick, and where the tick has put it straight after,
the agent handing the object `0x1c` at the end of its message 1
(`AniMesh.dll:0x10001410`–`0x1000145f`, `Control.dll:0x1001fec0`, `0x10020010`). So
the segment a unit is stopped along is what it has moved since the last frame's
contact, and no more. Everything else that asks for a unit's place gets the same:
a door opens for a flyer up to a state step, a quarter of a second, later than for
the place its step ends.

**Between the two ends the way depends on the state** (*read* 2026-12-13,
`0x10015a50`). A state with bit `0x10000`, one driven by velocity, is put a straight
share of the step's way along, the phase's (`0x10015af7`–`0x10015b5c`). Any other, a
walker's stride, is put where node 0's own animated travel has got to at that phase
(`0x10015b65`–`0x10015ca7`), which the step was made from.
- **What the travel is** (*read* 2026-12-15). The tick hands the routine the phase s
  and the pose's weight w at s (`0x100059a0`, the eased w the mesh plays). The routine
  asks the mesh's slot 32 (`AniMesh.dll:0x10005df0`) for node 0's translation in the
  pose the mesh plays now — the slot poses the first node record whatever node it is
  asked for, and scales by the mesh's scale — and takes away where the step's frames
  start node 0: (1 − w) × the state's `+0x68` + w × its `+0x84` (`0x10013a60`,
  `0x10015f80`). Those two are node 0 at pair A's first frame and at pair B's, which
  the stride pass measures with the strides (`0x10019df0`: `+0x58` stride A, `+0x64`
  its length, `+0x68` A's start, then `+0x74`, `+0x80`, `+0x84` for B). The difference
  is turned by the step's start matrix and the phase's share of its turn, slerped from
  the identity (`0x1003b0a8` slot `0x44`), and added to the start's translation. At
  s = 1 it is the blended stride the step moved the body by.
- **Which states** (*measured*). Of the install's **1690** states, **889** carry
  `0x10000` — every one of the 421 fixed states among them, so no building, tree,
  stone or round is drawn this way — and **801** do not, all in twelve controllers:
  450 in nine of `bases.rlb` (`r_b_01`, `r_b_05`, `r_b_06`, `r_h_01`, `r_h_02`'s 33 of
  105, `r_h_03`, `r_l_01`, `r_m_01`, `r_t_01`) and 351 in the animals `a_a_l1`,
  `a_a_l4` and `a_a_l5`.
- **How far the two part** (*measured*, node 0's translation over each state's frames
  against the straight line between its ends, at w 0 and 1). On the hero, `r_h_02`,
  not at all; nor on `r_b_01`, `a_a_l4` or the three one-state targets. More than
  5 cm on 115 states: 47 of `r_b_05`'s, up to 10.6 m on its anchor 51, whose frames
  66–78 carry node 0 out 11 m and back; 32 of the Small Walking Chs's, whose run
  (state 82, frames 123–131) carries it 13.66 m forward and **2.6 m up by the
  stride's middle** — a bound; 16 of the Medium's, surging 2.4 m ahead of the
  straight share; 8 of `a_a_l1`'s, up to 2.5 m; 8 of `a_a_l5`'s and 4 of the Tiny
  Spider's, by 0.09 and 0.11. Drawn along its animation a walker's planted feet stay
  where they stand, which the straight share slid by the same amounts (*derived*).

openparkan draws a state without `0x10000` along node 0's animation since 2026-12-15
(`Walker::drawn`); the ground contact and the pair take the body from that place, as
they take it from the mesh's matrix in the game.

So units slide around each other's meshes, the lighter one giving way, and
no collision costs speed or life. Every geometry step reads level 0: no `.bas`
polygon, areal or fifth slot (the first-person view's geometry, once read as
collision hulls; see [07-objects.md](07-objects.md#the-fifth-slot-is-what-the-units-own-view-draws))
takes part in this pass.

**A straight-up push goes nowhere** (*derived*). A walker pressed up by a floor
under it has almost no x and y to keep, so even ×4 moves it next to nothing.
On a slope, though, the push keeps a sideways part. A machine standing on a
building is the building's child
([Finding the ground](#finding-the-ground--read), step 7), and its collision
object is then in the building's own manager, whose pass the world's runs: the
building's faces push it too
([Walking into a building](#walking-into-a-building--read-and-measured)).

*Measured*, the spheres on Mission 01. The first is the parts' header spheres
joined as `0x10009510` joins them, times the placement's scale; the second, a
unit's alone, is its node sphere as the pair hands it on:

| object | the pass's sphere | the pair's | level-0 triangles | flagged |
|---|---:|---:|---:|---|
| the hero, `tut1_p` | 2.18 | 1.59 | 688 | none |
| `l_targ` / `M_targ` dummies | 5.22 / 15.45 | 6.13 / 7.5, of 16.74 | 104 / 174 | none |
| `tut1_e1`, `helic`, `tut1_mf1` | 2.72, 2.45, 5.98 | 1.86, 1.81, 4.84 | 756, 812, 1054 | none |
| `s_tree_29` | 3.43 | | 178 | none |
| `s_tree_04`, scaled | 43.5–65.2 | | 404 | 192 flagged 4, its leaves |
| `s_stone_05`–`_10`, scaled | 41.2–78.9 | | 52–86 | none |
| `m_bridge` | 61.9 | | 230 | 16 flagged 2, 18 flagged 4 |

The hero is the smaller sphere against every one of them, so it is always the
mover. Its sphere is pushed out of their triangles, and its segment is
stopped by their faces. A leaf never stops it.

**The pair's sphere is what fits a door** (*measured* 2026-10-01, over the
missions' units, the AI's designs and `fortif.rlb`'s doors).

- **The units.** The missions place 296 units of **148** models, **143** of
  them robots by their Type and 5 animals. The node sphere is the smaller of
  the two on 136. It is over 7.5 on **28** robots, all 28 held to 7.5 in the
  pair; the ground contact keeps two of those whole, `51_alien` at 40.97 and
  `42_mons` at 29.92, the only robots at 20 or more. The animals' go unheld:
  2.19 (`tushka`) to 29.04 (`l_arah`).
- **The AI's designs.** `UNITS\UNITS\AI\` holds 77 assemblies, **70** robots and
  7 buildings. The **15** on a large chassis have agent spheres of 10.79 to
  14.20 (`AI_LS_31`, the largest) and node spheres of 8.17 to 9.65, every one
  held to 7.5.
- **The doors.** A door is its class-12 component's node, and its opening the
  box of that node's level-0 triangles at rest — the ones flagged `0x10` where
  the node carries any ([07-objects.md](07-objects.md#stream-7-is-the-per-face-record)). There
  are **56** on 20 controllers:

  | door | wide | high |
  |---|---:|---:|
  | Large Factory `fr_b_plant`, front `i05` | 22.1 | 15.4 |
  | Medium Factory `fr_m_plant`, front `i05` | 19.2 | 12.9 |
  | Small Factory `fr_l_plant`, front `i05` | 15.4 | 7.6 |
  | the three factories' side doors `i19`, `i21` | 11.5 | 5.9 |
  | Small Bunker `fr_l_bunker`, `i03` | 9.8 | 5.8 |
  | Medium and Large Bunker, front `i02` / sides `i05`, `i07` | 9.1 / 8.1–8.2 | 5.7 / 5.8 |
  | the mines' `i02`, `i06`; the warehouses' `i10` | 9.1; 9.5 | 5.8 |
  | the institutes' `i08` / `i02`, `i05` / `i12`, `i14` | 11.5 / 11.0 / 7.6 | 6.2 |
  | Small Generator, four leaves in two pairs | 6.2–6.8 each | 5.7 |
  | Light and Medium Tower `fr_b_tower`, two leaves / `fr_m_tower` | 5.8 each / 7.7 | 6.8 / 6.3 |
  | the ruin `fr_b_ruin`, four leaves in two pairs | 9.1–9.6 each | 7.7 |

- **Against the factory that builds them.** A factory builds no chassis larger
  than itself, and what it builds walks out by its front door. The small and
  medium robots pass theirs by either sphere: of the 106 placed models on a
  tiny, small or medium chassis only two have an agent sphere wider than the
  Small Factory's 15.4 or the Medium's 19.2 — the target `M_targ` at 15.45 and
  the monster `41_mons` at 14.75, neither of them built. The large ones do not.
  Of the **37**
  placed models on a large chassis the agent sphere is wider than the Large
  Factory's 22.1 m door on **20**, the node sphere unheld on 10, and the pair's
  on **none**. Of the AI's 15 large designs it is the agent sphere on **10**,
  and on the other five its diameter is 21.6 to 22.06; the pair's 15 m leaves
  3.5 m on either side.
- **The LSW-3 Warrior** the AI builds on C03 M02, `AI_LS_10.dat` on `R_B_01`:
  an agent sphere of 13.72 about (0, 0.94, 2.39) and a node sphere of 9.58
  about (0.01, 0.14, 0.28), its origin 2.95 over its feet. The agent sphere
  would top out 19.1 over the floor under a 15.4 m lintel; the pair's, at 7.5,
  tops out at 10.73. *Measured on openparkan's engine*: pushed out by its agent
  sphere the walker stood at the hall's door for the whole mission, pressed 2 m
  into the floor, its Leave given again every 10 to 20 s; by the pair's it is
  out on the landscape 3.5 s after it is made and at its Leave's goal, 74 m
  off, in 12.
- **Under a bunker's lintel.** A small walker on `R_L_01` (`21swlk1`) stands
  with its origin 1.63 up: its agent sphere, 3.45, tops out at 5.55 and its
  node sphere, 2.20, at 3.75, under doors 5.7 to 5.9 high. A medium walker's
  node sphere (`22mwlk1`, 3.92) tops out at 6.34 and a large one's at 10.73, so
  neither passes a bunker's, a mine's, a warehouse's or a factory's side door.

### Walking into a building — *read*, and *measured*

Nothing enters a building by command. A unit walks in: the building's faces
are its floors and its walls, and its doors open for whoever stands on the
building near them. The capture that follows is
[27-ownership.md](27-ownership.md#capture--read)'s.

**A unit standing on a building is in the building's own collision manager**
(*read*):

1. Standing on a building's face makes the unit the building's child
   ([Finding the ground](#finding-the-ground--read), step 7). `CBuilding`
   passes adding and removing a child to its agent (`Terrain.dll:0x100569f0`,
   `0x10056a20`).
2. Adding a child tells the parent (event 2) and then the child (event 6,
   `AniMesh.dll:0x10017670`); removing one tells the parent 3 and the child 7
   (`0x10017716`). An agent passes each event on as message 21 to its mesh,
   its control system and its collision object (`IGameObject` slot 20,
   `0x10001ba0`).
3. On 6 the collision object leaves its manager and joins the first ancestor
   that answers `0x203`; on 7 it only leaves (`Control.dll:0x1001f585`). Its
   next landscape face adds it back to the landscape's.
4. A building's agent answers `0x203`. Its build makes the building a
   collision manager of its own (`AniMesh.dll:0x10003538`) and files it in the
   agent's interface table (`0x100035ef`), and `CBuilding` passes the request to
   the agent (`Terrain.dll:0x10057cf6`).

**The world's pass runs the building's** (*read*). When the building's own
collision object attaches its interfaces, it asks its owner for `0x203`, keeps
the manager as its entry's pair handler and makes itself that manager's context
entry (`Control.dll:0x1001f600`–`0x1001f616`). In the world's pass:

- a pair of the building's entry and a mover goes to the handler's slot 7
  (`0x1001c22f`), which only lists the mover as a visitor (`0x1001c500`);
- after the pairs, each entry with a handler has the handler's slot 3 run with
  the frame's time (`0x1001c2d3`): the building's own pass (`0x1001c040`),
  over its members and its visitors. Its context is the building, not the
  landscape, so every one of them goes to the ordinary pair against it
  (`0x1001c1b2`, `0x1001d630`). The building is the larger sphere, the
  obstacle, and its level-0 faces push the unit out
  ([above](#collision-between-objects--read)). Members and visitors are paired
  with each other the same way, and the visitors are forgotten at the end
  (`0x1001c2b4`).

So **a building's walls and floors push every unit on it or near it**, the one
it stands on included. The exception is a floor flagged 2, which pushes only a
mover whose collision flags carry 8
([above](#collision-between-objects--read)). A walker standing on a building
takes a push that points down whole (message `0x1b`). A bridge's deck pushes
the hero crossing it, except where its faces are flagged 2.

**A low ceiling and a walker on the floor under it** (*measured*, and *seen*
against it). C02 M03's Small Warehouse (`sto_l_n1`) is 6.3–7.5 m high inside:
its floor face stands at 36.62 and its ceiling's faces, on the interior node
`i09`, at 42.88–44.08. The medium walker `22mwlk1` the mission places on that
floor, logical id 28, has an agent sphere of 5.87 about a centre 0.41 above its
origin, which stands 3.04 over its feet: under that ceiling the agent sphere
would be pressed 2.85 m down, and the walker left with its hull at the floor
and its legs through it in every frame the push lands in. **That is not the
sphere the pair pushes out** (*corrected* 2026-10-01): it is the node sphere,
3.92 about a centre 0.62 *below* the origin
([Collision between objects](#collision-between-objects--read)), which tops
out 6.34 over the floor, 0.08 into the ceiling's lowest face and clear of the rest.
Where it stands nothing presses it (*measured* on openparkan's engine: its body
stays 3.04 over the floor across ten seconds). ~~It is pressed 0.28 m~~, as this
page had it, by a node sphere of 4.26 worked out from the nodes' boxes
(*corrected* 2026-12-13). The recording shows it
upright on its legs in the briefing and in play, and in **every** frame at
60 fps as the hero walks up to it, with no frame sunk ("Let's Play - Parkan:
Iron Strategy, Part 4", 1:43, 15:13–15:15); and a press would not show in any
case: the frame is drawn after the contact has lifted the push back
([Where the frame is drawn](#collision-between-objects--read)).

**Doors** (*read*). `CBuilding` files each class-12 item as a door, with the
nodes its channels play (`Terrain.dll:0x100583a2`–`0x100584e8`), and each
class-13 item as a computer. A door has a state, the time it opened, a lock
flag and value, and a hold.

- **Filed, it is shut** (*read*). Once every item is filed, the filing hands
  each door's item, and the **first** computer's, switch word 2 through
  `IItemManager` (interface `0x202`, `CBuilding +0x3c`) slot 6
  (`0x10058532`–`0x1005854f`, `0x100585a1`–`0x100585be`; `Control.dll:0x1002ed30`
  sets the item's property `0x600`, its switch word). That is the word the
  timed close sends (`0x1005766d`). It then puts the door's state at 2, closing,
  and its lock flags and hold at 0; the computer's state at 0. A word of 2 runs
  the progress back from its 0, which is an end at once, so the item holds 0
  and clears its word
  ([28-chassis.md](28-chassis.md#what-a-devices-value-turns--read-and-measured)):
  every door and pod starts shut and still, whatever the constructor's 5.
- **A second computer is left running** (*read*, and *measured*). The filing
  switches index 0 of the computer list alone (`0x1005858e`), and
  `CBuilding::SendMsg` drives that one alone (`0x100577ad`–`0x100577ed`). **18 of
  `fortif.rlb`'s 30 controllers carry two class-13 records**, each second one
  on a single node beside the first's: the Outpost's `o04` beside its pod `o03`,
  the Small Bunker's `i14` beside `i13`. The second keeps the constructor's word
  5, open and wrapping, so its node plays round for ever; 10 of those 18
  channels wrap.
- **It opens for a child that comes near.** A child that moves tells its
  parent (event 1: an object setting its matrix tells its parent,
  `AniMesh.dll:0x10017be1`). The building's notification (`CBuilding` slot 20,
  `0x10059f40`) first drops every door's hold. Then, for each door part, it
  takes the part's capsule from the building's mesh — two points and a radius
  (`0x1005a27f`) — and measures the child's bounding-sphere centre to the
  capsule's segment. Within the child's radius plus the capsule's, the door
  opens (`0x1005b480`) and that child holds it (`0x1005a5a0`). A door locked
  shut (the lock flag with value 1) is passed over. A child that leaves
  (event 3) drops the holds it made.
- **The capsule is the part's box stood on its longest side** (*read*). The
  call is `IJointMesh` (interface `0x20`, `CBuilding +0x38`) slot 5
  (`AniMesh.dll:0x1000fd60`), asked in world space (2) about the door part's
  node. It asks its own slot 4 for that node's level-0 box — the current
  variant's, its eight corners through the node's matrix (`0x1000f760`) — and
  takes the diagonal *E* = corner 7 − corner 0 in the world. The corners are
  laid out as `0x10011850` writes them: 0 the minimum, 7 the maximum, and 1, 2,
  3, 4, 5, 6 taking the maximum on x; x and y; y; y and z; z; x and z.
  - Along **z** when *E*'s z is at least its x and its y (`0x1000fdd3`): from
    the middle of corners 5 and 7 to the middle of 0 and 2, the centres of the
    box's top and bottom faces.
  - Otherwise along **x** when its x is at least its y (`0x1000ff32`): from the
    middle of 1 and 7 to the middle of 0 and 4.
  - Otherwise along **y** (`0x1001007e`): from the middle of 3 and 7 to the
    middle of 0 and 6.
  - The radius is the distance from the first end to corner 7 (`0x100101b1`),
    half the diagonal of the end face.

  *Measured* over `fortif.rlb`'s **56** door parts at rest: 19 run along x,
  25 along y and 12 along z, and the capsule is narrower than the node's
  level-0 sphere on **56 of 56**. The Large Factory's front door `i05` is a
  capsule 22.1 long and 7.73 wide across the doorway at mid-height, against a
  sphere of 13.48; its side doors `i19` and `i21` are 11.5 long and 3.08 wide,
  against 6.53; the Small Bunker's `i03` 9.8 and 2.92, against 5.70.
- **Its states** (`CBuilding::SendMsg`, `0x10057550`). Opening switches the
  item on. Once the item stops, the door is open and the time is kept; the
  building sees it stop when the state word clears, at 0.9 ÷ rate
  ([27-ownership.md](27-ownership.md#capture--read)). An open door that nothing
  holds and nothing locks open closes 5000 ms after it opened: the item is
  switched off, and the door is shut once it stops.
- **An open door lets units through.** The push-out asks the building, for a
  face on a door's node, whether that door is open (`IBuilding` slot 17,
  `0x1005b620`), and drops the face when it is
  (`AniMesh.dll:0x1000dd13`–`0x1000dd46`). A shut, opening or closing door
  pushes like a wall, from wherever its channel has moved its node.
  - **A door that sinks pushes down** (*derived*, and *measured* on openparkan's
    engine). The Small Bunker's door `i03` lowers into the floor for 3.6 s. A
    hero pressed against it meanwhile keeps meeting its upper triangles, while
    the floor in front, at 74.63, hides the lower ones whose centroids have gone
    under it. The upper triangles' ends lie above the hero's centre, so their
    push points down and back, and a walker on a building takes a downward push
    whole. The ground contact that ends the frame lifts it again: held on W
    against the leaf, the hero's origin stays 1.25 m or more over the floor in all
    208 frames. An
    engine that runs the ground contact only at state steps lets those pushes
    add up between steps: the hero sank 1.2 m there, its origin to the floor, and
    on one build fell through it.
  - **A sinking leaf is gone before the door is open** (*derived*, and
    *measured* on openparkan's engine, 2026-10-01, when its contact searched afresh
    at each state step). The Large Factory's front
    leaf `i05` sinks its 15.4 m in 2.5 s, and the building counts the door open
    at 2.25. Both of its triangles' centroids are under the floor well before
    that and the floor hides them, and the centre's segment is stopped only by
    a face it crosses. So Mission 02's L-2f, whose pair sphere's centre flies
    8 m over the floor, goes over the leaf once its top is under that centre —
    3.7 m up, 0.27 s before the door reports open. A large walker, its centre
    3.2 m up, reaches the leaf while half of it still stands and is held
    there. Its feet's up pass reaches 7.5 and takes the leaf's top for ground:
    it is lifted 5.6 m onto the leaf and rides it down for a second
    (*measured* on the engine, C03 M02, and again 2026-12-13 with each foot keeping
    the face it holds: the floor's node ends at the sill, so the foot that crosses
    it searches, and takes the leaf's top at 7.2; the collision puts the walker back
    the next frame and it comes down over the next second). **The game's would be too**
    ([below](#a-doors-leaf-is-ground-to-the-walk-face-query--read-and-measured)).
- **Two more openers:** a hit struck on a door's node opens it
  (`Control.dll:0x1000ec7e`, [below](#a-shot-opens-a-door--read-and-seen)),
  and a hall-way link opens the doors listed on it
  (`ArealMap.dll:0x1000b170`), which is how a unit routed through a building
  gets through.

*Derived*: only the building's children are tested, so a door does not open for
a unit on the landscape outside it. It opens for a walker that stands on the
building's own floor near it, and a closed door it meets pushes it.

**What is drawn inside** (*read*, in part). Nothing is hidden by where the
camera is: the node flag the draw skips starts clear (`AniMesh.dll:0x10012407`)
and only a destroyed node sets it
([26-damage.md](26-damage.md#a-hit-from-the-round-to-the-node--read)). The
interior's coloured lamps are the building's lightmap on its lit batches
([07-objects.md](07-objects.md#baked-lighting)): the lightmap replaces the
scene's light on them, times their texture
([How a lightmapped batch is drawn](07-objects.md#how-a-lightmapped-batch-is-drawn--read-and-measured)).
Its consoles, signs, lamps, chimney smoke and dock glow are its controller's
load group ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).

**The Large Factory and the Outpost of *The Constructor*** (*measured*, in
model space with z up from the placement):

| | Large Factory, `fr_b_plant` (`lplant01.dat`) | Outpost, `fr_l_angar` (`shang01.dat`) |
|---|---|---|
| way in | to the pod: the west side door `i21` (node 16) at x −26, up an 8° ramp to 0.96 ([below](#the-way-to-the-pod--measured-and-seen)); the front door `i05` (node 3) across x −11…11 at y 87.5–89.2, z 0–15.4, behind a forecourt floor at z 0 from y 87.4 to 108.5, into the entrance hall | no door: ramps from z 0 to 1.9 at both ends of its hall |
| doors | 3, on nodes 3, 16 and 14 (the entrance and two side doors at x ±26), rate 0.4: open in 2.5 s | none |
| floors | entrance hall `i01` at 0; the pod room at −12.4 | hall at 1.9; under the pod 0.48 |
| pod | node 25 (`i17`), radius 4.77, centre (0.06, −48.66, −9.67): zone 3.82 across | node 2 (`o03`), radius 6.37, centre (19.40, 8.79, 4.79): zone 5.10 across |
| capture fires | 4.5 s after the pod starts opening | 3 s |
| lightmap | on 100 of its 438 batches | none |

Mission 02 places the Large Factory 0.08 above the ground under it, so a unit
walking up to a door is the building's from the forecourt, or the floor before
a side door, on.

**Against the recording** (*seen*, 30 fps). The hero comes up to a side door,
the factory's west one ([below](#the-way-to-the-pod--measured-and-seen)), not
the forecourt, at 92–94 s. It is in the dark doorway at
94.5 s and under the cross corridor's lamps at 96.5 s. It stands on the pod from
102 s at the latest, and at 106.3 s the
factory screen and "Building is captured" appear in the same frame. The
autocannon's count drops from 500 to 499 at 94.5 s, as the hero reaches the
door. A door that opens for the hero needs no shot, and the recording does not
show which opened it. Walking out, from 158 s to 166.5 s, the hero fires
nothing. Inside the Outpost, at 334–338 s, it is captured the same way.

**For an engine** — *derived*, in this order each frame:

1. A unit whose nearest walkable face is a building's is that building's
   child. The building keeps its children and their bounding-sphere centres.
2. For each child that moved: drop every door's hold. For each door not locked
   shut, for each of its nodes, if the child's centre is within
   (child radius + capsule radius) of the part's capsule's segment, open the
   door (switch its item on, unless already open or opening) and hold it. The
   capsule is the node's level-0 box stood on its longest world axis, from one
   end face's centre to the other's, as wide as half an end face's diagonal
   ([above](#walking-into-a-building--read-and-measured)).
3. Tick every door: opening → open when its item stops (the time kept);
   open → closing when unheld, not locked open, and 5 s past opening; closing
   → shut when the item stops. A door's item steps like any other
   ([28-chassis.md](28-chassis.md)).
4. Collide: a building's faces push every unit on it or touching its sphere,
   the faces of a door that is open excepted; units on the same building push
   each other. Work the pushes out, run each unit's ground contact, and only
   then move the units by their pushes
   ([When it happens](#collision-between-objects--read)).
5. Tick the pod ([27-ownership.md](27-ownership.md#capture--read)): a child in
   the first computer's zone switches it on; when it has opened, and that child
   is still there, the capture callback runs once. For another clan it takes the
   building, shows string 5039 "Building is captured" as a System line with its
   voice, and at once opens the building for the player (a plant's page 5); for
   the player's own clan it only opens it.
6. Leaving is walking out: a door ahead opens as the unit nears it, and once a
   landscape face is nearer the unit is the landscape's again.

#### A door's leaf is ground to the walk-face query — *read*, and *measured*

**The query reads a door's faces as it reads a floor's** (*read* 2026-12-05). A
`CBuilding` passes a request it does not answer itself to its agent
(`Terrain.dll:0x10057cf6`), so the walk-face query's interface `0x25` is the
agent mesh's, and its slot 2 (`AniMesh.dll:0x1000ccb0`):
1. **poses the mesh first** (the pose walk, `0x10008b30`, at `0x1000ccc3`), so
   a leaf stands wherever its channel has moved its node;
2. **visits every node** of level 0 of the current variant (`0x10007e90`) whose
   flags carry all of the query's word 1 and none of its word 2, every batch
   whose word carries all of word 4 and none of word 5, and every triangle
   whose flags carry all of word 6 and none of word 7
   (`0x10007f2e`–`0x10007f48`, `0x10007fdd`–`0x10007ff9`, `0x1000802d`–`0x10008043`).
   The ground contact's query carries 0, 2, 0, 0, `0x208`, 0, 8 in words 1 to 7
   after its type mask (`Control.dll:0x1001a66c`–`0x1001a687`): **no node whose
   flags carry 2**, no batch flagged 8 or `0x200`, no triangle flagged 8;
3. passes over a hidden node and one the point is not within its sphere of
   (`0x1000ce90`), and a face steeper than 80° or out of reach
   (`0x1000cfa0`).

Nothing on that way asks the building about a door. Every call the query and
its visitor make was listed: the pose walk, the visit, the slot lookup
`0x100124d0`, the visitor's own three slots, the shared vector routines
(`[0x100200f4]` slots 6, 7 and 30), the point test `0x1000d220`, and the
object's id for the answer. The control is the push-out's own door test, which
the same listing finds where it is known to be: interface `0x17` asked for at
`0x1000dd1f` and slot 17, `IsDoorOpen`, called at `0x1000dd3f`.

*Measured*: **no node** of the install's 435 meshes carries flag 2. The nodes of
`fortif.rlb`'s 56 door parts all carry `0xd1`, and 56 nodes of the 435 meshes
do. **54 of the 56 leaves have an upward face**, 184 faces in all, at rest —
156 of them flagged 2, the floor, 28 flagged 0 — in batches whose words are
`0x2000` (112) and 0 (72): none the query shuts out. The Large Factory's `i05` has four, its top at
15.36, flagged 2. So the leaf's top is ground to the game's contacts as it
sinks, open or shut, and a walker whose feet's up pass reaches it is lifted onto
it as the engine's is. **The engine** reads a door's faces this way already. It
did not shut out the doorway and portal batches, though: 24 level-0 faces in a
batch flagged 8 face up past 80°, the four institutes' portal quads on `i09`
(normal z 0.46), and the contact took them for ground. It now passes them
(`parkan_sim::solid::GROUND_SKIPS_BATCH`).

#### A shot opens a door — *read*, and *seen*

**The hit's opener** (`Control.dll:0x1000ebc0`, `ILifeSystem` slot 8, *read*)
runs before the hit's kind is looked at
([26-damage.md](26-damage.md#a-hit-from-the-round-to-the-node--read)):

1. **The object hit must be a building.** Its agent kind (`+0x50`) must be 3
   (`0x1000ebf7`), and it must have a device list (`+0x38`).
2. **The hit must name a node.** It needs an object (`+0xc`), a node that is
   not a shield sector's −2, and a batch (`+0x14`) that is not −1
   (`0x1000ec01`–`0x1000ec11`).
3. **It looks for a door on that node.** It walks the components from the last
   to the first (`0x1000ec13`–`0x1000ec54`). For each of class 12 it asks
   property `0x200` and stops at the first whose answer is the hit's node.
   **Property `0x200` is the component's node** (*read*). The walk goes through
   the control system's own `IDeviceManager`, which the system asks itself for
   (interface `0x204`) into its `+0x38` as it loads (`Control.dll:0x10007972`):
   slot 3 is the component count (`0x10008830`), slot 8 a component's class
   word (`0x1002c390`), and slot 6 (`0x1002bb40`) the component query by index
   and id, whose case for `0x200` (`0x1002bc1f`) answers the component's `+4`
   with no class test. That `+4` is the `.ctl` record's own node, copied by the
   shared parser ([13-control.md](13-control.md#the-component-record)). The
   weighing asks the same query the same way and takes the answer for a node
   index: `0x200`, then `0x100` for the mass, which it adds to the node record
   at control `+0x55c` + 44 × the answer (`0x1000fbf5`–`0x1000fc31`,
   [Load](#load--read-and-measured)). So every door component's node, which is
   the node its channel plays on 56 of 56 in `fortif.rlb` (*measured*), is what a
   hit is matched against. (The controller's actions 1 and 2, `IAnimation` slot
   8 with modes `0x200` and `0x201`, are another thing,
   [13-control.md](13-control.md#the-section-5-record--read-and-measured).)
4. **It opens that door** through `IBuilding` slot 14 (`0x1000ec7e` →
   `Terrain.dll:0x1005b5d0`). Slot 10 turns the component into its door, and
   `0x1005b480` runs. A door that is shut (state 0) or closing (2) has its item
   switched on and becomes opening (3). An opening or open door is left as it
   is.

The hit then does its damage like any other.

*Derived* from those steps:
- **Nothing else is asked.** No clan, no hold, no lock: a shot opens any
  building's door, whoever fires. Nothing holds a door a shot opened, so it
  closes 5 s after it has opened unless a child near it holds it
  ([above](#walking-into-a-building--read-and-measured)).
- **Any hit that names a node** opens a door: a direct hit, and a blast's,
  which carries the struck face's node. A blast's hit reaches every building
  in range with the same node number, and only the number is compared. A
  nearby building with a door on that node index would open too; this is not
  seen.
- **From any range, and so often first.** The hit's opener has no reach; the
  proximity opener waits for a child of the building within its radius plus the
  capsule's of the door part. A door shot from outside that reach starts to
  open the moment it is hit, as early as the round can get to it. The recording
  shows it happen at both of Mission 03's doors (below).
- **Only the node is compared, not the face.** A round's face query excludes
  triangle flags 4 and `0x20` and batches flagged 8 and `0x200`
  ([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)),
  so any door face that carries none of them is struck, and its node opens its
  door, whatever its triangle flags.
- **Enough of them take the door.** Its node has hit points of its own, 3,500 to 100,000 in its
  `.ndp`, and a hit's damage goes on after it has opened the door. A door whose node is gone
  stays as it stood, hidden, and every hall-way link through it is open from then on ([A leg
  inside a building](#a-leg-inside-a-building-and-its-doors--read-and-measured)).

**No door is locked in play** (*read*, as a search). `IBuilding` slot 6
(`0x1005b2f0`) locks a door: bit 1 of its `+0x58` and a value at `+0x60`, where
a value of 0 opens it at once. It is the only code that sets that bit. It has
no direct caller. Within 0x80 bytes after each of the 25 `IBuilding` queries
(interface `0x17`) in the install's DLLs and executable, no call goes through slot 6.
So the proximity opener's lock test (`0x1005a1ca`) never passes a door over.
That opener tests no clan either (`0x10059f40`): a neutral building's door
opens for a hero on its floor as the hero's own does.

**Mission 03's Small Bunker**, `fr_l_bunker` (*measured*, in model space):
- **The door.** One door, `i03`, node 9, component 3, with rate 0.25. It opens in
  4 s, and the building sees it open at 3.6 s. Its channel lowers the node
  from z 2.87 to −2.89, the door's own 5.76 m, into the floor.
- **The ramp.** The door (y −2.5 to 0.3) stands at the foot of the building's
  own ramp. The ramp falls from z 3.47 at y −35 to −5.56 at y −3, and lies
  below the landscape under it from about y −18 on. So a walker coming down
  it stands on the bunker's faces, the bunker's child.
- **The reach.** The door's capsule runs across the doorway along x, from
  (4.58, −2.07, −2.83) to (−5.03, −0.16, −2.83), 2.92 wide
  ([above](#walking-into-a-building--read-and-measured)). On the ramp at y −6,
  a hero's centre on the doorway's middle line is 4.8 from its segment, inside
  2.01 + 2.92. So walking down should open the door with no shot (*derived*),
  from about y −6 on.

**Mission 03's Small Generator**, `fr_l_gener` (*measured*): **its sliding doors
are two class-12 doors**, one leaf each: `i32`, node 13, component 4, and `i31`,
node 14, component 5, each driving one channel of rate 0.7 on its own node, at
the south doorway; components 6 and 7 (`i21`, `i22`, nodes 10 and 11) are the
north doorway's pair. The leaves' faces carry triangle flags 0 and their one
level-0 batch the word `0x2000`, so a round strikes them, and a hit on node 13 or
14 opens that leaf. Each leaf's capsule is its box's thin side, 0.89 long across
y −28.84 to −29.72 at x −2.38 (radius 4.44) or 2.64 (4.24), z −2.87: on the
ramp's middle line a hero's centre comes within 2.01 + 4.44 of `i32`'s from
about y −35 on.

**Against the recording** (*seen*, 30 fps, and *measured* off its HUD): **at
both doors the shot came first**, and at each the door was already moving while
the hero was still outside its reach.

- **Where the hero is.** The target panel's figure is the distance between the
  two spheres' centres ([35-hud.md](35-hud.md#distance--read)), and the radar
  draws each contact 60 × d ÷ R from its centre, R the 250 under the disc (the
  range of `tut3_p.dat`'s radar, where Mission 01's hero carries 300), turned by
  the north mark's angle ([35-hud.md](35-hud.md#the-radar--read-and-seen)).
  At the generator the two building marks, the generator's grey and the
  warehouse's blue, give fixes 1 to 5 m apart, and the generator's distance
  agrees with the panel's (67.6 against 67 at 109 s, 47.3 against 47 at 110.5 s).
- **The generator.** The hero comes up from the south-south-west heading 60°,
  crosses the row of the south exits at model y −64.2 at about x −8 (109.2 s),
  and turns onto the ramp's middle line, at model (0.0, −49.7) at 110.25 s and
  (1.7, −47.2) at 110.5 s. The beam first strikes ahead at **110.7 s**, the hero
  at about y −45, some 10 m short of the leaves' reach. By **111.4 s** the green
  corridor shows through the opened doorway, when the hero, at 14 m/s, would
  only just have come within reach, and the hero walks through without a stop:
  the panel's distance falls 3 m every 0.2 s to 111.4 s.
- **The bunker.** The panel reads the transport, which stands west of the
  bunker nearly on the ramp's axis, so the figure counts the hero's way down
  the ramp: 193 m at 166.0 s, rising 2 to 3 m every 0.2 s to 226 m at 168.4 s,
  then 226–227 m to 169.0 s, where the hero stands at the sinking door. The
  beam first strikes the door at **166.93 s**, at about 205.5 m, and the gap
  under the door's top edge first shows at **167.23 s**, at about 210.5 m. The
  hero's stop at the door, its centre about y −4.5, is at 226.5 m, so the beam
  struck with the hero some 21 m back up the ramp (y ≈ −26) and the door moved
  with it 16 m back (y ≈ −20), against the reach from about y −6. **The
  approach would have started the door at about 168.1–168.3 s**, 225 m, some
  1 s after it began to lower; the hero reached it at 168.4 s and waited for it
  to sink until about 171 s, where a door started by proximity would have held
  it about a second longer.

So the recording's hero opened both doors by shooting them, about 0.7 s (the
generator) and 1 s (the bunker) sooner than walking up to them would have. The
walk alone gets through both as well (*measured* on openparkan's engine, which
opens a door either way,
[below](#the-ways-into-mission-03s-small-generator-and-small-bunker--measured-and-seen)).

**For an engine**: when a hit on a building names a node, open the first door on
that node as proximity would, with no hold. Gate neither opener by clan. The
round has to reach the door first: the black doorway quad stands a step in front
of every door that has one, and a round passes it as a mover does
([The doorways are portal quads](#the-ground-inside-a-building--read-in-part-and-measured)).

### The ground inside a building — *read* in part, and *measured*

**The landscape is gone from under a building** (*derived*). Placing it deletes
every landscape face inside or across its `.bas` outer contour, and stitches in
new faces only outside the inner one
([03-terrain.md](03-terrain.md#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)).
So inside the building the walk-face query
([Finding the ground](#finding-the-ground--read)) meets only the building's
level-0 faces. Its down pass takes the nearest walkable face under the body's
centre, and its up pass one less than r₂ above it. A unit can go down to the
Large Factory's pod floor at −12.4, although Tut_2's ground under the building
lies only 0.08 below its base. An engine that keeps the landscape draws sand
through the floor, and can hold a walker up on ground that is not there.

**What the collision query lets through** (*read*). The pair's face query
(`Control.dll:0x1001daf0`) builds its filter from the mover's collision flags
(`+0x10`, `0x1001db1e`):
- It excludes batches flagged `8` always, and `0x200` unless the mover's flags
  carry 4 (`0x1001db25`–`0x1001db48`, into the filter's `+0x14`).
- For the segment, it excludes triangles flagged 4 (`0x1001dbad`).
- For the push-out, it excludes triangles flagged 4, and flagged **2** unless
  the mover's flags carry 8 (`0x1001db2b`, `0x1001dbce`–`0x1001dbd1`, into a
  third filter's `+0x1c`, passed at `0x1001dfdb`).

`AniMesh.dll`'s push-out tests each gathered face against the filter: its
batch word at `+0x40` against required and excluded masks `+0x10`/`+0x14`, and
its triangle word at `+0x44` against `+0x18`/`+0x1c` (`0x1000dbd7`–`0x1000dc19`).
A face whose triangle word carries **`0x10`** goes on to the door test
(`0x1000dbba`, `0x1000dc5b`–`0x1000dd46`): the building's `IsDoorOpen` for the
face's node, and the face is dropped while it is open.

*Measured*: triangle flag `0x10` is the **door face**. On 17 of the 20 meshes
that carry it, the flagged triangles lie exactly on the controller's class-12
door nodes. On two institutes they lie on all their door nodes but one. On the
generator they lie on other nodes than its doors.

**The batch word is the file's** (*read*, and *measured*). The gathered face's
batch word is the first word of what the face source's slot 3 returns
(`AniMesh.dll:0x1000d71f`), and that slot, interface `0x18`'s
(`0x100134d0`), looks the batch record up in the node's mesh — stream 13, 20
bytes a record — and copies its **first dword** into its answer's first word
(`0x10013534`–`0x10013538`). The ray walker keeps the same dword for its own
batch masks (`0x100081ca`,
[26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)).
So bits 8 and `0x200` are the
file's, and so is the 2 that makes a hider hide both ways (`0x1000d865`).
Across the install's **15153** batches: **8 is on 633**, every one a
`DEFAULT`, `PORTAL_001` or `PORTAL_004` batch of `fortif.rlb` — 567 of its 594
`DEFAULT` batches and all 66 `PORTAL_*` ones, the 27 others lying in
lower levels of detail and damage variants, none at level 0 of the intact
variant — and **`0x200` is on none**. Each of the 633 also names a node in
its record's `+6` halfword, where the other 14520 hold `0xFFFF`
([below](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).

**Who sets a mover's collision flags** (*read*, and *measured*). The flags the
query reads (collision object `+0x30`) are written by the object's slot 5
(`Control.dll:0x1001f670`): 2 from the word's `0x20000`, 4 from its
`0x4000000`, and **8 unless the word carries 4**. Its only callers in the
install are the two control dispatchers, at the end of message 4 with a
non-zero argument (`0x10007bd0`, `0x100319c5`), passing the current state's
flag word (`+0x104`, the state's `+0x04` copied to `+0x100`), to the object
the control keeps as interface `0x28` (asked for at its attach, `0x10007966`)
— the id the agent's build asks its new collision object for
(`AniMesh.dll:0x10003389`). A sweep of the sixteen modules for calls through `+0x14` that
push no argument and load `edx` finds these two and no other whose receiver is
a control's interface `0x28`. *Measured* over
the install's **206** controllers with states: **none mixes** states with and
without bit 4. **99 carry it in every state** — the 15 chassis of `bases.rlb`
that do not fly, the hero's `r_h_02` among them with 105 of 105; three
animals; the 80 trees and stones of `static.rlb`; and one of `system.rlb` —
and so lack 8; **107 carry it in none**: the nine flying chassis (`r_t_02`, `r_l_02`, `_05`, `_06`, `_07`,
`r_m_02`, `r_b_02`, `_07`, `_08`), the animals `a_a_l2` and `a_a_l3`, the 30
buildings and 66 rounds, and so carry 8. `0x20000` is on no state; `0x4000000`
on 31, all rounds, which pass batches flagged `0x200` (none is).

**A level floor only touches the flyer over it** (*derived* from the two reads,
and *measured* 2026-10-01). A flyer's flags carry 8, so the floors push it, and
whole. But the sphere the pair pushes out is the node sphere, held to 7.5 on a
robot ([Collision between objects](#collision-between-objects--read)), and the
ground contact holds a flyer's centre — the same node sphere's centre — the
agent sphere's radius, held to 7.5 under 20, over the face under it
([Holding the body](#holding-the-body-on-the-ground--read-and-measured)). On
**140** of the 148 unit models the missions place the first radius is no larger
than the second (*corrected* 2026-12-13, with the node sphere), so the floor a flyer
rests on or is made on lies at or under the
foot of its pair sphere. The eight others are six towers on `R_B_06` and the dummy
`l_targ`, which do not fly, and the medusa, 6.50 on a contact of 6.25. Mission 02's
L-2f, made 5 m over the Large Factory's
hall floor, is lifted by its own contact to 9.30 over it and takes no push from
it; pushed out as its 12.26 m agent sphere it left the hall through the roof,
38 m up, in its first frame (*measured* on openparkan's engine, the floors
kept in both runs).

**A flyer's way down is the hall way's, as a walker's is** (*read*, *measured* and
*seen*, 2026-12-15). A place on a building goes to `TrajectoryInBuilding`
(`Behavior.dll:0x1003fde0`) for a walker and a flyer alike, and takes its point from
the vertex itself (`0x1003fe6a`), at the vertex's own height
([A leg inside a building](#a-leg-inside-a-building-and-its-doors--read-and-measured)).
So a flyer sent to a pod under a floor goes where the hall way's links go: in at an
exit, through the doorways and down the stairs and the ramps, and no floor stands
across its way. Only the links themselves differ, the four flyer's links into the
Large Factory from exits 68 and 69
([The hall-way gates](#the-hall-way-gates-in-the-shipped-buildings--read-and-measured)),
and the search picks among the ways as it does for a walker
([How a walk joins a hall way](#how-a-walk-joins-a-hall-way--read-and-measured)).

*Measured* on openparkan's engine, the floors pushing the helicopter as its flags
are read, on Mission 04, sent on Search and capture from the HQ's command view: it
hovers over exit 67's approach, 15 over the ground, at 67 s, and is counted at the
exit at 71.8 s, at the vertex's 54.8. It then counts itself at 66, 65 (74.8 s), 58
past the side door (78.4 s, the door opening), 59, 37 and 36 down the stairs (82.4 s),
6, 7, 25 and 35 down the ramp (86.9 s), 28, and the pod 31 at 88.9 s; the factory is
taken at 92.5 s. With no floor pushing it, it takes the same vertices at the same
times. The recording's helicopter goes in by exit 67 at 152 s, is 9.5 m from vertex 58
at 156 s, and takes the factory at 175.5 s: 23.5 s, against the engine's 25.2 from the
approach ([31-packages.md](31-packages.md#against-the-recording--seen)). A run of the
engine's before the hall-way legs were read had the helicopter stop over the hall floor
with the floors kept, 14 m from the pod, and sink through it without them; neither
happens now.

What a floor still does to a flyer is push it out along its normal, taken whole: with the
floors kept, the helicopter put at rest halfway down the 30° stairs is moved 0.75 m across
the ground in its first quarter second, where the contact alone lifts it straight up
(*measured* on openparkan's engine).

**What left C04 Mission 02's bunker view was the monster's raid, not the floors** (*read*, and
*measured* on openparkan's engine, 2026-12-15). With a flyer keeping the floors the view was left at
138.3 s because the bunker under it was destroyed. `c4m2e1`'s `Problems0` sends the clan's monster,
`42_mons`, logical id 15, once its timer `dTime0` of 60 s is up, by (1467, 1309) and (1528, 855) and
onto `CLASS_BUILDING|1`, the player's bunker (nodes 8–28), and `C04M02_I01` warns of it: *"the
machine might be very dangerous"*. Its `bp_b_02` bombs, 120,000 across 45 m, take 76,839 off the
bunker's node 0 of 60,000 at the first that lands; the bunker becomes nobody's, and the frame's end
rolls a bunker's command view back once its building is destroyed (`iron3d.dll:0x1005ece0`–`0x1005ed37`,
[39-boarding.md](39-boarding.md#what-the-frame-rolls-back--read)): ~~the hero is on foot on the pod~~ —
*corrected* 2026-12-20: a hero left on the pod is killed in that tick with the pod room's floor `i12`,
node 4, which copies the hull's stage, as every unit hung at a node whose stage changes is
(`Control.dll:0x100118ac` → `0x10011af0`,
[26-damage.md](26-damage.md#hit-points--read-and-measured)), and the mission fails; one who walks
off the bunker first lives. So
**the game leaves the view there too**, whenever the raid brings the bunker down. The floors moved only
the time of it. With the flyers keeping them the monster's flight over the buildings on its way
differs a little: its bombs land at 138.3 s, against 141.2 s with the floors let by, and the small
flyer takes the research centre at 131.8 s against 131.2. The install test that met it looked every
5 s and left the view 3 s after it saw the centre taken, at 138.9 s: after the bombs with the floors,
before them without. It now leaves the view as soon as the centre is taken, and the raid has a test
of its own (`c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it`: the view lost
at 139.4 s with the hero idle on the pod; the recording's bunker falls at about 156, and since
2026-12-24 the engine's monster is held on its way as the game's is
([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen))).

**So the engine keeps the floors as read** (2026-12-15). A flyer's push-out takes them, its flags
carrying 8; a walker's does not. Every mover's segment, the push's first step, keeps them
(`0x1001dbad`), and so does the wall test a walk asks before it sets off, which is the same segment:
a centre that would cross a floor against its normal is stopped, walker or flyer. The 185 install
tests of the missions' buildings, pods, flyers, boarding and walkers on ramps pass with it.

**The doorways are portal quads** (*measured*, *read*, and *seen*). `fr_b_plant`
carries 87 triangles of the material `DEFAULT`, all with triangle flags 0. 80
are at level 0, and 70 of those are on interior nodes. 8 of the 10 on outer
nodes have a coincident twin on an interior node, facing the other way. At the
entrance they are triangles 118 and 119 on node 1 (`o01`) and triangle 2294 on
node 2 (`i06`), all at y 89.3 across x −11…11, z 0…15.4. That is the whole
doorway, a step outside the door `i05`, with a third quad at y 87.4 on the hall
`i01` a step behind it.
- `DEFAULT` is `Material.lib`'s flags-4 material: blend mode 4, a black diffuse,
  the ambient alpha the device sees at 1, and the texture `DEFAULT.0`, 16 × 16,
  black and opaque. `World3D.dll` also falls back to it for a material it cannot
  find (`0x10004354`). `PORTAL_001` and `PORTAL_004` wear `PG23.0` and a bright
  green ambient.
- **How each is drawn is its batch word's**
  ([below](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
  One carrying `0x40` is never seen: 170 `DEFAULT` quads. A `DEFAULT` doorway
  without it, 397, is unseen within 75 of the camera and fades to black by 95,
  and beyond that the room behind it is not drawn at all. The 66 `PORTAL_001`
  and `PORTAL_004` quads are **signs**, green pictograms that fade in from 4 to
  36.
- *Seen*: Mission 03's Small Bunker carries a `DEFAULT` quad on its outer node
  `o01` at y −3.4…−1.5, in front of its door `i03` at y −2.5…0.3, and the hero
  comes down the ramp from −y. In the recording at 164.4–166.6 s that door is
  plainly in view, dark with hazard stripes along its foot, and the lit interior
  shows through the windows beside it. That quad's word is `0x148`, never seen.
- The Large Factory's entrance still reads black from outside at 88–93 s because
  the hall behind it is unlit, not because the quad covers it: its quads on
  `o01` are `0x148` too.
- It does not stop a walker either (*read*, and *measured*): every level-0
  doorway and portal batch carries 8 in its batch word, which the query
  excludes for every mover ([above](#the-ground-inside-a-building--read-in-part-and-measured)).
  **A round passes it too**: the round's query builds its filter the same way
  (`Control.dll:0x1001d9fa`), and with the quad solid a shot at the Large
  Factory's entrance strikes node 1, `o01`, a metre in front of the door, so no
  shot could ever open a door that has a doorway quad (*measured* on
  openparkan's engine).

#### A building is drawn cell by cell through its portals — *read*

`CBuilding` splits its mesh into **cells** and draws only the ones the camera
can see. The lists are built once, as the items are filed
(`Terrain.dll:0x100580b0`):

- node count into `+0xa0`, a byte per node into `+0x98` (drawn this frame) and
  a dword per node into `+0x9c` (the node's stream-1 flags, property `0xe`);
- node 0 always goes into the **exterior** list at `+0x80`;
- every other node whose flags carry **4** is a cell: with flag **1**, the
  interior bit, it joins the **room** list at `+0x74`, otherwise the exterior
  list.

*Measured* on `fr_b_plant`: 0x4 marks `o01`, `o03` and every `i*` room; the
three door nodes `i05`, `i19`, `i21` carry `0xd1` — no 4 — so each is drawn
with the room it hangs under, and `i16`, `i17` (`0x451`) with `i15`.

`CBuilding::Render` (`0x10058b90`) then:

1. culls the building's bounding sphere against the six frustum planes and
   hands the draw to its agent when it is out;
2. clears the drawn bytes and empties the portal queue at `+0x8c`/`+0x90`;
3. **camera outside the building's sphere**: draws the exterior list's entry 0
   and marks every exterior node drawn;
4. **camera inside it**: walks the room list, turns the camera into each room's
   frame (node matrix, property 2) and keeps the rooms whose box it lies in,
   then draws each;
5. drains the queue `CBuilding::PortalDrawNotify` (`0x1005a5d0`) fills as those
   cells draw: a portal names a node, and a node not yet drawn is queued — an
   interior one marks itself drawn, an exterior one marks the whole exterior
   list. Each queued node draws as a room if its flags carry 1, else as the
   exterior.

**The steps, read closer** (*read* 2026-12-15). `Render` is entered on the interface at
`CBuilding +0x10`, so its own offsets are `0x10` short of the object's.
- **The sphere** is the agent's own, `IMesh2` slot 9 asked with 2 (`0x10058c5e`,
  `AniMesh.dll:0x10014580`). The camera counts as **inside** only when its parent
  (`IGameObject` slot 3, `0x10058f01`) answers class 4, a unit (`0x10058ff6`), and the eye
  lies within that sphere (`0x10059122`–`0x1005915b`); a camera with no parent, or another
  class, leaves the kept rooms none, and the building draws as from outside.
- **Which cameras hang on a unit** (*read* 2026-12-15). The cockpit's camera is made under its
  unit's object (`Control.dll:0x10023910`, `CreateObject` with the control's object for parent), and
  the outer camera is attached to the unit it follows (`iron3d.dll:0x100389c8`). A building's own
  camera, the one a tower's or a bunker's guns are looked through, is made the same way under the
  building, class 3, which the camera's own make tells apart (`Control.dll:0x100238c0`–`0x100238c9`).
  The view camera `0x100364a0` hands `AddNewObjectToGame` its fifth argument for the parent
  (`0x100366a5`–`0x100366b4`), and its two makers pass the level's `+0xae0`: the command view's two
  cameras (`0x10036db1`) and the briefing's (`0x10031527`); the outer camera's make passes 0 and
  attaches it later (`0x10038b5e`). `+0xae0` is what the mission load's `AddNewObjectToGame` of the
  landscape answers (`0x100a2322`–`0x100a2327`), and the landscape's `IGameObject` slot 11 answers 1
  (`Terrain.dll:0x1001f140`). Nothing moves those cameras on: an attach refuses a child that has a
  parent (`Terrain.dll:0x1008a7aa`–`0x1008a7b6`), and the three attaches in `iron3d.dll` that pass −1 for
  the joint are the outer camera's and the hero's two (`0x100389c8`, `0x1006045a`, `0x1006392b`). So
  **the command view, the second camera and the briefing never stand in a building**, nor do a
  tower's or a bunker's guns: from any of them every building draws its exterior and what its
  portals name.
- **From outside, node 0 is drawn with everything under it.** `IJointMesh` slot 6
  (`AniMesh.dll:0x100101d0`, called at `0x10058b2c`) draws a node's slot unless the node is
  hidden, then visits every later node whose parent it is (`0x100103c0`–`0x1001042b`),
  passing over a room, flags 5 (`0x100103e5`), and visiting nothing under a node whose
  flags carry `0x10` (`0x10010394`). *Measured* over `fortif.rlb`'s 30 meshes and 516
  nodes: node 0's walk reaches 243 and the rooms' walks 273, **none both and none
  neither**. So a door node, `0xd1`, and the pod's `0x451` are drawn with the room they hang
  under, and nothing under them is.
- **The rooms kept from inside** (`0x10059166`–`0x1005986a`), in the list's order: the first
  must hold the eye in its level-0 box, in its own frame, **and** in its mesh, the count of its
  triangles along its z (`IJointMesh` slot 7, `AniMesh.dll:0x10010550`, the test
  [10-sky.md](10-sky.md#the-weather--read-and-seen) reads for the rain); each after it only its
  box grown by 1.0 on every side (`0x1009a168`, `0x10059583`–`0x1005964c`). With none kept the
  building draws as from outside. A kept room draws at level 0 (`0x10058b63`).
- **The queue** is drained after them, its count read again on each pass
  (`0x10059ac9`–`0x10059ae1`), so a queued room's own portals queue more the same frame, to
  any depth, each node once. A queued room draws at level 0 (`0x10059b32`), a queued exterior
  node by node 0's walk (`0x10059b4b`).
- **The fade runs as each portal batch is filed**, inside `CShade`'s mesh draw (`0x10045d30`,
  before its `ret` at `0x10045e38`), so the far test is per batch and per frame.

~~`PortalNearDist` and `PortalFarDist` are registered as variables
(`0x1005f24d`, `0x1005f26f`) and nothing reads them~~ — they are the render
settings' entries 27 and 28, 75 and 95 by default
([10-sky.md](10-sky.md#the-render-settings)), and `CShade` copies them to
`+0x1660` and `+0x1664` (`0x10046d77`, `0x10046d8e`) for the portal fade below.
`Ngi32.dll` exports `n3dGetPortalClipRect` and no module imports it: a portal
does not clip what is drawn through it.

**What a portal names** (*read*, and *measured*). `PortalDrawNotify` is slot 4
of the interface at `CBuilding +0x10` (vtable `0x1009b4ec`, whose slot 11 is
`Render`), and takes one argument, a face handle. It hands that to the
building's `IMesh2`, interface `0x18` (`CBuilding +0x2c`, so named by its
constructor's panic at `0x10055efa`; the notify reads it as its own `+0x1c`),
slot 3 (`AniMesh.dll:0x100134d0`), and reads the node
from the answer's `+0x18` (`0x1005a5ed`–`0x1005a5fc`). That slot fills `+0x18`
with the face's **batch record's `+6` halfword** plus its part's first node
(`0x1001353e`–`0x10013550`), and the notify refuses a node past the count
(*"Illegal joint #"*, `0x1005a60d`). *Measured*: that halfword is `0xFFFF` on
14520 of the install's 15153 batches and a node index on the other 633 — the
batches flagged 8, every doorway and portal quad — and on **625 of the 625** of
those that lie in a level-0 slot it is another node than the batch's own: the
room beyond. On `fr_b_plant` the entrance quads on `o01` name `i06`, `i06`'s
name `o01` and `i01`, and the `PORTAL_001` pair at the ramp's foot names `i15`
from `i13` and `i13` from `i15`. ~~**Not read**: who calls the notify with a
portal's face — no call through that slot is found — and so when during a
cell's draw it happens.~~ — **read**: `CShade`'s portal fade, as each portal
batch is drawn (below).

**Who calls the notify** (*read*). Interface `0x18` is `IMesh2`'s, and
`CBuilding` answers it with this interface at `+0x10` (its inner
`QueryInterface`, `0x10057c20`, jump table `0x10057d13`): a stand-in for its
real mesh at `+0x2c` whose slots pass on to the mesh's (slot 3, `0x10056c10`)
except slot 4, the notify, slot 6 (`GetFirstIntersectedFace`, `0x1005a6c0`) and
slot 11, `Render`. `AniMesh.dll`'s own `IMesh2` slot 4 is a bare `ret 4`
(`0x10007e80`), so for every mesh but a building's the notify does nothing.
1. `Render` hands that interface to `CShade` as the mesh it is drawing:
   `StartMeshRender`, `CShade` slot 5 (`0x100437c0`, called at `0x1005991f`),
   keeps it at `CShade +0xcb0`.
2. `CShade`'s mesh draw, slot 21 (`0x10044ea0`), asks that mesh for each
   batch's record (slot 3, `0x10045016`) and reads its first word. A batch
   carrying 8 and `0x20` is skipped whole (`0x10045044`–`0x1004505a`); one carrying 8 or
   `0x100` is filed translucent ([07-objects.md](07-objects.md#what-a-blended-batch-writes-and-the-alpha-tests-reference--read)).
3. Once the batch's primitive is built, a batch carrying 8 goes to
   `0x1002c4d0` (`0x10045d30`, its only caller), which sets the primitive's
   alpha and calls the mesh's slot 4 with the batch's face (`0x1002c65e`) —
   or does not.

**How a portal quad is drawn** (*read*). `0x1002c4d0` takes `d`, the distance
from the camera, `CShade +0xb98` (column 3 of the camera's matrix,
`0x1004651f`), to the primitive's first vertex, the first corner of its first
triangle (the primitive's slot 5, `0x1003c340`, a length through `Ngi32.dll`'s
reciprocal square root, `g_FastProc` entry 11). `f` is the camera's field of
view across, in radians (`ICamera` slot 7's `+0x14`, the angle slot 6 sets,
`0x100848a0`): **the field the frame is drawn with** (*read* 2026-12-15). A view hands
itself to `CShade` as its draw begins (its slot 3, `Terrain.dll:0x10081ba0`, calls
`CShade::StartOfFrame`, slot 30, `0x10045ef0`, at `0x10081be5`), which keeps the camera at
`+0xc` (`0x10045f3c`), the eye at `+0xb98` and a copy of slot 7's field at `+0xbb4`
(`0x100465d8`); slot 7 itself reads the view's own field afresh on each call
(`0x10084918`–`0x1008492f`). The doorway's branch reads `+0xbb4` (`0x1002c44c`,
`0x1002c463`), the sign's asks slot 7 (`0x1002c52f`). So it is 1.3 on the cockpit's camera,
whose value 2 is 1.3 on all 61 controllers, and on the outer camera
([10-sky.md](10-sky.md#the-lens-flare)), and it is **what the zoom has made it**: at the zoom's
0.2 ([30-turrets.md](30-turrets.md#the-zoom--read-and-measured)) a doorway is black and its
room left out only from 1.3 × 95 ÷ 0.2 = 618 on (*derived*). By the batch word:
- **`0x10`**: the alpha runs from 0 where √d is 2.6 ÷ f to 1 where it is 7.8 ÷ f
  (`0x1009a8ec`, `0x1009a8f4`), and the room beyond is always drawn;
- **`0x40`**: the alpha stays 0 and the room beyond is always drawn;
- **neither**: from `0x1002c410`, near = 1.3 × `PortalNearDist` ÷ f and
  far = 1.3 × `PortalFarDist` ÷ f (`0x1009a908`), **75 and 95 at the game's 1.3
  rad**; the alpha is 0 within near, 1 beyond far and runs between, and **beyond
  far the notify is not called**, so the room beyond is not queued.

The alpha is written to the primitive's `+0x90` (`0x1002c63a`), its copy of the
material's ambient alpha (the material block at `+0x70`, `0x10029aa0`, whose
`+0x20` the draw also tests against 1 at `0x10045567`), which is the alpha the
device takes ([07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)):
0 is not drawn at all, the alpha test dropping it, and 1 is opaque. So a
`DEFAULT` doorway is gone near by and a black wall far away, the black standing
in front of the room left undrawn behind it; and a sign is gone within 4 of the
camera and whole from 36 on, at 1.3 rad.

*Measured*, over the 633 batches flagged 8: **397** carry neither `0x10` nor
`0x40`, every one `DEFAULT`; **66** carry `0x10`, all 36 `PORTAL_001` and all 30
`PORTAL_004`, and no other batch in the install carries `0x10`; **170** carry
`0x40`, all `DEFAULT`. None carries `0x20` in the file; all carry `0x100`, and 307 `0x4000`.

**A doorway is tied to the door in it, and passed over while the door is shut** (*read*, and
*measured*, 2026-12-15). The `0x20` the draw skips a portal batch by is the face source's
(`AniMesh.dll:0x100135d4`–`0x10013647`), over items the mesh's load files:
1. **The load ties the doorways** (`0x1000af10`, the last step of every `IAnimation` slot 2 load,
   `0x10007268`, `0x1000728c`). It poses the mesh at rest (`0x10008b30`) and walks every level-0
   triangle of a node flagged 4, a cell, in a batch whose word carries 8 (`0x10007e90` with the words
   at `0x1000afd7` and `0x1000afe7`). For each, the visitor (`0x1000b050`) casts a segment from the
   triangle's centroid along its own normal, one unit long (the stored normal over 32767,
   `0x1000c650`), through the mesh's own segment query (`IMesh2` slot 6, `0x1000b208`) with a filter
   of nodes flagged **`0x80`** and no batch flagged 8 (`0x1000b1c7`–`0x1000b1dd`). The node it strikes
   first is filed against the portal's batch (`0x1000b20f`–`0x1000b255`, the 16-byte items at the
   mesh's `+0x1d4`) and marked `0x1000` in its runtime flags (`0x1000b25a`–`0x1000b279`).
2. **A channel on a struck node takes `0x100`** (`Control.dll:0x10009a7e`–`0x10009a93`, as a state
   is set), and as its item plays it sets its node's runtime `0x20` while its value is 0 and clears
   it otherwise (`0x10021c9a`–`0x10021cd0`, `IAnimation` slot 8 with `0x20`). A door filed shut holds
   0 ([Walking into a building](#walking-into-a-building--read-and-measured)).
3. **The face source marks the batch** when it has an item and every item's node carries `0x20`,
   lacks the hidden flag 1 and stands at stage 0 (`+0x1c`, the block its damage draws,
   [26-damage.md](26-damage.md#hit-points--read-and-measured)), and the mesh draw skips it whole
   (`Terrain.dll:0x10045044`–`0x1004505a`): no black quad, and no room named.

*Measured* over the install (`openparkan verify`): of the **625** level-0 portal batches on cells,
**102** are tied, every one a `DEFAULT` doorway with neither `0x10` nor `0x40`, by **112** ties to
**all 56** door nodes, `0xd1`, the only nodes in the install flagged `0x80`. Each door stands in a
doorway room (`0x445`) with one tied doorway on either side of it, naming the room beyond: the Large
Factory's `i06` holds the front door `i05` and the doorways to `o01` and to the hall `i01`, `i18` and
`i20` the side doors `i19` and `i21` and the doorways to `o03` and to `i10`. `fr_b_ruin`'s,
`fr_b_tower`'s and `fr_l_gener`'s double doors tie both leaves to each doorway. No sign and no open portal
is tied, where the same search ties the 102. So **a shut door hides the room behind it**, whatever
the distance: through the Large Factory's open entrance quads the eye reaches `i06`, and no further
by that way while `i05` is shut. And it **shows from any distance**, the quad that would black it out
from afar being the one passed over: *seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM,
0:54, 0:59 and 28:38) on the Research Center from about 220 m and on the Large Factory. openparkan
walked the rooms so and drew the quads all the same, a black hole for each shut door past 95 m, until
2026-12-23.
`fr_b_plant`'s level 0 holds 32 of the first, 4 signs and 9 open quads, the two
at the entrance on `o01` among them (`0x148`). `PG23.0` is an atlas of arrows
and pictograms, which the `PORTAL_*` materials' green ambient lights: these are
the signs *"follow the signs to the main engine room"* speaks of.

**`DEFAULT` without the portal bit is an ordinary black batch** (*measured* 2026-12-15, and
*read*). 624 of the install's batches wear `DEFAULT`: 567 carry 8, and **57** do not. All 57 carry
the word `0x100` and nothing else, and each is one triangle, or two on three of them:

| where | batches | what they are |
|---|---:|---|
| level 0 of the whole model | **26** | |
| — `static.rlb`: `s_tree_0_80`, `_86`, `_92` | 6, 1, 6 | a pyramid 1.28 m across at the foot of `s_tree_0_80`'s box, another 0.32 m across at the foot of `s_tree_0_92`'s, and a sliver of 0.006 m² |
| — `intsys.rlb`: `o_dsh_b_03`, `o_eng_l_01`, `o_pws_f_01`, `o_pws_f_df` | 2, 4, 4, 2 | slivers of 0.001 to 0.003 m², and the bottoms of the two `o_pws_f_*` boxes |
| — `turrets.rlb`: `o_tur_ha_02`, the hero's turret | 1 | a sliver of 0.006 m² on its `Eye` node |
| level 0 of a damage variant | 8 | one on each of the three mines, the three stores and two factories, 10 to 110 m² |
| a lower level of detail | 23 | 19 on the buildings, among them squares 11.5 m across at x ±25.9 on three factories' `o03`, where level 0 has its side doors' doorway quads, and 4 on two bunker turrets |

Nothing read in the draw passes them over: the mesh draw skips a batch by its word only for 8
with `0x20` ([above](#a-building-is-drawn-cell-by-cell-through-its-portals--read)), and `DEFAULT` is a
material `Material.lib` holds, blended on alpha with a black diffuse and an opaque black
texture. So **they are drawn black**, and filed among the see-through surfaces by their `0x100`.
Only two missions' scenery could show the trees', C01 Mission 01's one `s_tree_92` and one
`s_tree_86`, the pyramid at the foot of a box 59 m tall; no recording looked at shows either.
openparkan left the 57 out, and draws them now.

**So a building draws**: from outside its sphere, or to any camera not on a unit, its
exterior; from inside, the rooms the camera stands in; and then every room a drawn portal
names, as the portal's batch is drawn — always through a sign or an open portal, and through
a `DEFAULT` doorway only while the camera is within far of it and the door the doorway is tied
to, if any, is not shut.

*Seen*: in the recording at 98–99 s, at the foot of the Large Factory's stairs,
green arrow signs stand on both walls of `i13` and a green band at the far end
of its ramp, and a green translucent sheet fills the left of the frame.
openparkan drew none of them before the signs were read, and draws them now from
the same place.

**The engine** draws a building cell by cell as above, node by node, for the eye it draws
with, and each portal quad by the fade, the eye's own field of view taking the zoom
(`parkan_sim::cells`, 2026-12-15; until then it drew every cell, the rooms beyond far
hidden behind the doorways' black). It ties each building's doorways to its doors as the load
does (`parkan_sim::cells::doorways`) and names no room through a tied doorway while every door it
is tied to holds its channel at 0, whole and shown. The quad itself it still draws by its fade:
each tied quad faces its door from 0.001 to 0.93 m off (*measured*, the tie's own segment), so
the shut door covers it. And only the cockpit's camera and the outer camera on
a unit count as inside (`Play::camera_on_a_unit`; both 2026-12-15: until then every doorway queued
its room by the file's word, and every camera counted as inside within the sphere). *Measured* on
Mission 04's Large Factory: from the HQ, some 550 m off, its exterior and the rooms `i06`, `i18`
and `i20` that open portals and signs name are drawn, and not the hall `i01` nor the pod room
`i15`; 30 m in front of the entrance the hall is not drawn while the front door is shut, and is
once it moves; 300 m in front of it the hall is not, and is at a field of 0.2; on the pod its
room is. From Mission 03's bunker command view the bunker draws as from outside, where the hero's
own eye on its pod stands in a room
(`the_bunkers_command_view_draws_the_bunker_as_from_outside_and_the_hero_on_its_pod_does_not`).

**The hall way's second word is the vertex's node** (*measured*). Posed through
the node it names, a vertex lands where it belongs:
- the Outpost's pod place on node 1 lands 0.3 from its pod's centre across the
  ground;
- the Large Factory's pod place (node `0x17`) lands at (0.02, −48.66, −11.02),
  over the pod floor.

Raw, the same vertices sit tens of metres off.

**The Large Factory's hall way is three groups with no link between them**
(*measured*): the forecourt and entrance, 9 vertices on nodes 1 and 4; the
interior with the pod, 62 vertices; and the rear, 13. Counting all 85 links,
the four gated ones among them
([The hall-way gates](#the-hall-way-gates-in-the-shipped-buildings--read-and-measured)),
the groups stay apart, with three lone vertices (18, 19, 20) beside them. The
front group never reaches the pod. The interior group does, from its three
side exits (flag 1): vertex 67 on the west at z 2.3, 68 above it at 9.4, and 69
on the east. Along the links their ways to the pod are 115.5, 161.4 and
170.3 m.

**For a walker only the low west exit leads in** (*measured*). The four gated
links are all a flyer's (`0x10000`) and all inside the interior group: 69–60
and 60–46 on the east, 68–64 and 64–41 on the west. With them out of the graph
68, 69, 60 and 64 stand alone, and the interior is 58 vertices whose one exit
is 67. So the only way to the pod the search gives a walker is 67's, through
the west side door `i21`, which the recording's hero takes; 68 and 69 are a
flyer's.

**What joins the groups is the areal map** (*read*). An exit is linked to the
walkable areal under it at a cost of 1 (`ArealMap.dll:0x1002363f`,
[The global path](#the-global-path--read-and-measured)), and each group has
its own: the front group's 2, 78 and 79 (flag `0x10000001`, any size), the
rear group's 70, 73 and 76, and the interior's 67. On Tut_2 all nine exits
stand over areals whose word is 1 (*measured*, the placement turning them into
the world as the table below does: 67 lands at (337.4, 790.0)). So a walker
sent to the pod from the forecourt is led off the front group, over the areals
round the building and in at 67 (*derived*).

From the front there is a way on the faces alone (*measured*). A flood over
the walkable level-0 faces on a half-metre grid, from the forecourt at 0,
reaches the pod floor only when a step may rise more than 0.3 m. With steps of
up to 0.6 m it gets there in about 240 m, over a gallery at 7.1. The recording
does not take it.

#### The way to the pod — *measured*, and *seen*

**The hero goes in by the west side door.** The hall way's shortest way from
the west exit runs through the side door `i21` (node 16) and down to the pod.
Its vertices stand about 1.4 above the floor, and the floor under each is the
walkable level-0 face nearest that height.
- *Model* is model space, z up from the placement.
- *World* is Tut_2's, from the placement (392.42, 788.73, 151.75) turned by
  −0.0246 rad.
- *Along* is the distance along the links.

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 67, the exit | `o03` | (−55.08, −0.04, 2.30) | none: the landscape | (337.36, 790.04, 154.05) | 0 |
| 66 | `o03` | (−39.66, −0.04, 2.30) | none: the landscape | (352.77, 789.66, 154.05) | 15.4 |
| 65 | `o03` | (−28.68, −0.04, 2.96) | 0.70, 8° | (363.75, 789.39, 154.71) | 26.4 |
| 58 | `i10` | (−22.56, −0.04, 2.96) | 0.96, flat | (369.87, 789.24, 154.71) | 32.5 |
| 59 | `i10` | (−22.20, 4.40, 2.96) | 0.96, flat | (370.33, 793.67, 154.71) | 37.0 |
| 37 | `i12` | (−16.86, 4.56, 2.90) | 0.71, 30° | (375.68, 793.70, 154.65) | 42.3 |
| 36 | `i12` | (−6.18, 4.56, −3.58) | −5.52, 30° | (386.35, 793.44, 148.17) | 54.8 |
| 6 | `i13` | (0.00, 4.26, −3.58) | −5.76, flat | (392.52, 792.99, 148.17) | 61.0 |
| 7 | `i13` | (0.00, −4.80, −3.58) | −5.76, flat | (392.30, 783.93, 148.17) | 70.1 |
| 25 | `i13` | (0.02, −10.26, −3.58) | −5.76, flat | (392.19, 778.47, 148.17) | 75.5 |
| 35 | `i13` | (0.02, −32.88, −12.04) | −13.85, 21° | (391.63, 755.86, 139.71) | 99.7 |
| 28 | `i15` | (0.02, −39.24, −12.04) | −14.02, 5° | (391.47, 749.50, 139.71) | 106.0 |
| 31, the pod | `i15` | (0.02, −48.66, −11.02) | −12.40, flat | (391.24, 740.08, 140.73) | 115.5 |

Between the vertices, on half-metre samples:
1. **66 → 58.** A floor at 0 and an 8° ramp up to 0.70 on the outer shell
   `o03`. Then the side door `i21` at x −26 and the cross corridor `i10` at 0.96.
   The doorway's `DEFAULT` quads stand at x −26.9 on `o03` and −25.0 on `i20`.
2. **59 → 36.** The stairs `i12`. Their collision faces are a smooth 30° ramp,
   with 64° side pieces, down to −5.52.
3. **6 → 25.** The corridor `i13` at −5.76.
4. **25 → 35.** A 21° ramp, 24 m long, down to −13.85.
5. **35 → 28.** The pod room `i15`, at 5°, between −13.85 and −14.32.
6. **28 → 31.** A 28° rise of 1.6 onto the pod's floor at −12.4, over the pod
   `i16`/`i17`.

All 191 samples lie on faces flagged 2, and the slopes are 0, 5, 8, 21, 28 and
30°. The floor runs from −14.32 to 0.96 and never changes by more than 0.30
between neighbouring samples. So the way has no step, only ramps.

*Seen*, against the recording:

| time | where the hero is |
|---|---|
| 94.5 s | the dark doorway |
| 96.5 s | the cross corridor's green lamps |
| 98.0 s | `i13`'s arches |
| 99.0 s | `i13`'s ramp, sloping down |
| 100.5 s | the pod room |
| by 102 s | on the pod |

*Derived*: 89 m from the door to the pod in about 7.5 s is 12 m/s on average,
with the door's opening on the way. The recording draws the interior lavender
and white where openparkan's engine draws it red; that is not looked at here.

**Portal quads stand between the rooms** (*measured*). The passages between
the interior's rooms hold pairs of see-through quads with triangle flags 0, like
the doorways. They are `Material.lib` flags-4 materials: `DEFAULT`,
`PORTAL_001` and `PORTAL_004`.
- On the way, four `PORTAL_001` triangles on `i13` cross the ramp's foot at
  y −34.1, before the pod room.
- Across `fortif.rlb`'s level-0 faces, the see-through faces with no flag are
  `DEFAULT` 1240, `PORTAL_001` 140, `PORTAL_004` 112 and the `NE_S…` family 121.
  What the `NE_S…` ones are was not looked at.
- Every see-through face's flags lie within 0, 2, 4 and 32.

*Measured on openparkan's engine*, the hero walking the table's waypoints:
- It waits 2.3 s at the side door for the door to open.
- Its stand-ins pass `DEFAULT` and let walkable faces not push. With those, it
  walks down the stairs and the ramp and stops at `PORTAL_001`.
- Passing `PORTAL_*` too, it reaches the pod, and the capture fires 4.4 s after
  it arrives.
- With the read rule in place of the walkable stand-in (faces flagged 2 and 4
  pass, the rest push), and `DEFAULT` and `PORTAL_*` passing, it walks the whole
  way, the stairs' side pieces included. It takes 7.8 s from vertex 65, before
  the door, to the pod (each vertex counted within 2.5), against the recording's
  7.5 s.

**What a gathered face carries** (*read*). The push-out copies each gathered
face into a 72-byte record (18 words, `AniMesh.dll:0x1000d75d`):
- its batch word `+0x40` is the first word of what the face source's slot 3
  returns (`0x1000d71f`, stored at `0x1000d724`);
- its triangle word `+0x44` is the first word of the triangle record that the
  source's slot 5 returns for (2, 3) (`0x1000d668`, stored at `0x1000d738`).

No instruction in `AniMesh.dll` writes 8, `0x200` or `0x2000` into a `+0x40`,
because nothing needs to: the word is the batch record's own first dword
([above](#the-ground-inside-a-building--read-in-part-and-measured)).

The pair's query builds its filter with a constructor of six words
(`Control.dll:0x10013f60`). Its first word is the OR of five of the mask
globals at `0x1003c1ac` (2, 4, 8, `0x10`, `0x400`): `0x41e` (`0x1001db14`).
What that word selects is not read.

**How the machine takes a building's push** (*read*, `0x1000c990`). With state
bit 4:
- The push is taken whole when the machine's parent answers 3 in slot 11 (a
  building) and the push's z is 0 or less (`0x1000ca08`, against the 0.0 at
  `0x1003b18c`).
- Otherwise its z is dropped, and x and y are scaled by |P| ÷ |P_xy|, at most
  4.0 (`0x1000ca8b`). A push with no x or y part moves nothing.

So a ceiling's push, downward, is taken whole. A flat floor's push, straight up,
moves nothing, and a sloped floor's becomes a push down the slope.

**The floors do not push a walker: flag 2 is the exemption** (*read*,
[Collision between objects](#collision-between-objects--read)). The push-out's
filter drops triangles flagged 2 unless the mover's collision flags carry 8.
Every floor on the way to the pod carries 2, so none of them pushes a mover
without 8. The walls, the stairs' 64° side pieces and the portal quads carry no
2, and they still push.

Without that rule the ramps would push the hero back (*derived*). The sphere is
the agent's joined sphere
([26-damage.md](26-damage.md), `AniMesh.dll:0x10009510`): r 2.18 for the hero.
Its centre stands about h = 1.37 above the feet (*measured* on openparkan's
engine, which poses the same parts). A floor at slope θ lies h cos θ from the
centre, less than r, so it is always in reach. Its push has depth p = r − h cos θ, a
horizontal part p sin θ, and after the rule the lesser of p and 4 p sin θ:

| floor on the way | depth p | horizontal part | pushed down the slope |
|---|---:|---:|---:|
| flat | 0.81 | 0 | 0 |
| 5°, the pod room | 0.82 | 0.07 | 0.28 |
| 8°, the side ramp | 0.82 | 0.11 | 0.46 |
| 21°, `i13`'s ramp | 0.90 | 0.32 | 0.90 |
| 28°, onto the pod | 0.97 | 0.46 | 0.97 |
| 30°, the stairs | 0.99 | 0.50 | 0.99 |

*Measured on openparkan's engine*, walking the way:
- with r 2.18 the largest horizontal part is 0.32, on `i13`'s ramp, as the
  table has it;
- with the ground search's own sphere, r 1.15, no walkable face comes in reach
  anywhere on the way.

Such a push would land each time the pass runs, and shove the hero down every
ramp, and back against every one on the way out. The recording shows the hero
walk in at about 12 m/s and out again from 158 to 166.5 s. So the hero's
collision flags lack 8, which was *derived* here first and is now **read**:
every state of the hero's controller carries bit 4, and a walker's flags take
8 only from a state that lacks it
([above](#the-ground-inside-a-building--read-in-part-and-measured)). A flyer's
states all lack it, so a building's floors push a flyer. Triangle flag 2 marks
exactly the walk-through floors
([07-objects.md](07-objects.md#stream-7-is-the-per-face-record)).

**The slope brake reads a building's normals, and not its floors** (*read*).
The mode-2 brake tests the body's ground normal `+0x194` (`0x100156c6`), whose
only writers are the body's constructor and the lift (`0x10015e47`), which
averages the normals of whatever faces the sphere and the flag-1 contacts stood
on, a building's or the landscape's
([Holding the body](#holding-the-body-on-the-ground--read-and-measured)). But
it acts only while the body's `+0x1aa` is set, and the ground contact clears
that on a face whose class carries 2: on a building, a triangle flagged 2
([Ground and slope](#ground-and-slope--read)). Every floor on the way to the
pod carries 2, the 30° stairs among them (all 191 samples,
[below](#the-way-to-the-pod--measured-and-seen)), so **a hero climbing out is
not braked**, where a hillside as steep would hold it to 2 (cos 30° − cos 0.6)
÷ (1 − cos 0.6) = 0.47 of its speed (*derived*). Mission 04's teleport chamber
is the same: every face the hero stands on from the landing to the field carries
triangle flag 2, up faces tilted as much as 33° (*measured* on openparkan's
engine, which walks it on the read rule), and the hero is on the field and the
mission won 6.0 s after the landing, where the recording's takes 4.6 s
([27-ownership.md](27-ownership.md#the-main-teleport--read-measured-and-seen)).
The two reads that seemed at odds — the brake on a building's normals, and the
recordings' heroes climbing a building's stairs and ramps at a walk — are one:
the stairs and ramps are floors. The recording's hero walks out of the Large
Factory from 158 to 166.5 s, a second slower than in. ~~What that second is, is
not read.~~ It is the side door (*seen* 2026-12-28): he turns about on the pod to 160.3 s, runs at full
speed from 160.5,
and stands before the leaf from 164.8 to 167.3, his panel reading 0, while it sinks. Coming in he had shot
it at 94.5 s and never
broke his run. The engine's hero waits 2.3 s there.

**Steps and lift** (*read*,
[Finding the ground](#finding-the-ground--read) and
[Holding the body on the ground](#holding-the-body-on-the-ground--read-and-measured)).
- A contact takes the nearest walkable face below it, or one less than r₂ above
  the centre.
- The lift is the largest rise over the flag-1 contacts, whatever its height.
- No step limit is read.

On this way the floor never rises more than 0.30 between half-metre samples, so
neither limit comes into play.

**For an engine**, walking into a building:

1. Cut the landscape under every building
   ([03-terrain.md](03-terrain.md#for-an-engine)): inside the outer ring the
   building's faces are the only ground and the only thing drawn.
2. Find the ground inside by the walk-face query over the building's level-0
   faces (normal z above cos 80°): the nearest below the centre, or one less
   than r₂ above it. Lift the body onto it.
3. Collide against the building's faces, the one stood on included, except:
   - triangles flagged 4;
   - door faces (flag `0x10`) while their door is open;
   - faces whose batch's flags dword carries 8: the `DEFAULT`, `PORTAL_001` and
     `PORTAL_004` quads, and only they.
4. In the push-out, drop faces flagged 2 unless the mover's collision flags
   carry 8: a walker's, every one of whose states carries bit 4, never do, and
   a flyer's do. The floors and ramps are then climbed by the lift alone. The
   stairs' 64° side pieces carry no 2 and still push, and the hero still walks
   the stairs (*measured* on openparkan's engine). A floor does not throw a
   flyer made on it — the pair's sphere only touches it — and a flyer goes down
   to a pod by the hall way, so no floor bars its way
   ([above](#the-ground-inside-a-building--read-in-part-and-measured)). STAND-IN
   in openparkan: no robot keeps the floors, for C04 Mission 02's command view
   ([above](#the-ground-inside-a-building--read-in-part-and-measured)).
5. Take the push as the machine does: with state bit 4, whole when the parent
   is a building and z ≤ 0; otherwise flattened, lengthened to |P| and at
   most ×4.
6. Brake a mode-2 climber by the averaged normal only while the face its
   sphere holds is not flagged 2 ([Ground and slope](#ground-and-slope--read)):
   the floors, stairs and ramps never brake it.
7. The way to the Large Factory's pod is the hall way's, over the links the
   unit may cross: for a walker, from the west exit alone, vertices 67, 66, 65,
   58, 59, 37, 36, 6, 7, 25, 35, 28 and 31, in the world as the table gives
   them; a flyer may come in at 68 or 69 as well. The side door opens as the
   walker nears it (step 2 of
   [Walking into a building](#walking-into-a-building--read-and-measured)),
   and takes 2.5 s to open at rate 0.4.
8. Draw the portal quads by their batch word's fade, the open ones (`0x40`) never,
   and the building cell by cell through them: the `DEFAULT`, `PORTAL_001` and
   `PORTAL_004` faces are the openings between its cells, and a drawn open one would
   hide the door a step behind it and the next room beyond it
   ([above](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
9. Pass them with a round as well as with a mover, by the same batch word, so
   a shot reaches the door behind the doorway
   ([A shot opens a door](#a-shot-opens-a-door--read-and-seen)).

#### The ways into Mission 03's Small Generator and Small Bunker — *measured*, and *seen*

*The Field Base* sends the hero into two buildings for their pods: the Small
Generator (`gener01.dat`, `fr_l_gener`) and the Small Bunker (`sbunk01.dat`,
`fr_l_bunker`). **Both ways in are their hall ways' shortest ways from an exit
(flag 1) to the pod (flag `0x40`)**, as the Large Factory's is, and each is
walkable on the rules above with nothing more. The columns are the table's
above; *world* is Tut_3's, from the placements (651.79, 1051.17, 92.51) turned
by −0.0631 rad and (1260.93, 813.89, 80.35) turned by −1.6016 rad.

**The Small Generator** is two mirrored halves: 57 vertices, 56 links, the pod
vertex 16. Of its eleven exits, five reach the pod: 46 and 49 to the north
(`o06`, both also ground places, `0x10000000`), and 51, 53 and 54 to the south
(`o07`), 112.5 to 119.7 along. The three south exits stand in a row across the
ramp's mouth at model y −64.24, 54 at x −13.07, 51 at 0 and 53 at 13.07, and all
three join the way at 55. **The recording's hero takes the south way**
(*measured* off the radar, [A shot opens a door](#a-shot-opens-a-door--read-and-seen)): it comes from the south-south-west, past the
warehouse, crosses the exits' row between 54 and 51, about 5 m from 54 and 8 m
from 51, and turns down the ramp on its middle line. The way:

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 51, the exit | `o07` | (0.00, −64.24, 2.72) | none: the landscape | (647.73, 987.06, 95.23) | 0 |
| 55 | `o07` | (0.00, −55.93, 2.72) | none: the landscape | (648.26, 995.35, 95.23) | 8.3 |
| 52 | `o07` | (0.00, −51.32, 2.95) | −0.30, 14° | (648.55, 999.96, 95.46) | 12.9 |
| 56 | `o07` | (0.00, −32.20, −2.21) | −5.14, 14° | (649.76, 1019.04, 90.30) | 32.7 |
| 35 | `i12` | (0.00, −26.50, −3.51) | −6.27, 13° | (650.12, 1024.73, 89.01) | 38.6 |
| 30 | `i12` | (0.00, −15.99, −5.82) | −7.68, flat | (650.78, 1035.22, 86.69) | 49.3 |
| 33 | `i12` | (8.67, −13.79, −5.14) | −7.68, flat | (659.57, 1036.86, 87.37) | 58.3 |
| 32 | `i12` | (13.30, −17.60, −5.85) | −8.17, 9° | (663.95, 1032.77, 86.66) | 64.4 |
| 15 | `i04` | (18.21, −20.11, −6.15) | −8.88, 5° | (668.69, 1029.95, 86.36) | 69.9 |
| 8 | `i04` | (23.54, −19.59, −7.27) | −9.58, 17° | (674.04, 1030.13, 85.24) | 75.3 |
| 7 | `i04` | (27.72, −14.65, −7.80) | −10.55, 6° | (678.53, 1034.81, 84.71) | 81.8 |
| 9 | `i04` | (27.72, −8.01, −7.80) | −10.56, flat | (678.95, 1041.43, 84.71) | 88.5 |
| 6 | `i04` | (20.88, 0.00, −8.20) | −11.97, 10° | (672.62, 1049.86, 84.31) | 99.0 |
| 17 | `i05` | (13.50, 0.00, −10.24) | −12.48, flat | (665.26, 1050.32, 82.27) | 106.7 |
| 16, the pod | `i05` | (7.68, 0.00, −10.12) | −12.48, flat | (659.45, 1050.69, 82.39) | 112.5 |

Along it, on half-metre samples:
1. **51 → 52.** No face of the building under the first 12 m: the way starts
   on the landscape, crosses the inner ring between 55 (between the rings) and
   52 (inside), and the building's floor starts under it at model y −52.3, at
   −0.04.
2. **52 → 56.** A 14° ramp down, 19 m long. Half-way to 35 it passes the
   entrance's `DEFAULT` quads (`o07`, `i30`, `i12`) and the sliding door `i32`
   (node 13, rate 0.7, sliding 5.18 across), the west one of the doorway's two
   leaves: its faces carry triangle flags 0, not the door face's `0x10`, and its
   lower edge gives the only two samples off a floor, a 51° face at −3.80. Both
   leaves are class-12 doors a shot opens
   ([A shot opens a door](#a-shot-opens-a-door--read-and-seen)).
3. **35 → 6.** Corridors and ramps of up to 17°, with `DEFAULT` quads between
   `i12` and `i04`.
4. **6 → 16.** `PORTAL_001` quads between `i04` and the pod room `i05`, and the
   pod's floor at −12.48.

203 of the 205 samples lie on faces flagged 2, from −12.48 to −0.04.

**The Small Bunker** is 44 vertices and 51 links with **one exit, 43, and its
pod, 6**, 149.8 along. The way comes down the sunk ramp
([A shot opens a door](#a-shot-opens-a-door--read-and-seen)) and through the
bunker's one door:

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 43, the exit | `o01` | (−13.66, −63.24, 6.06) | none: the landscape | (1198.14, 829.49, 86.40) | 0 |
| 42 | `o01` | (−10.30, −51.88, 6.06) | none: the landscape | (1209.39, 825.78, 86.40) | 11.8 |
| 41, the ramp's top | `o01` | (−7.26, −35.24, 6.82) | 3.47, flat | (1225.93, 822.23, 87.17) | 28.8 |
| 40 | `o01` | (−3.58, −17.80, 4.22) | 0.38, 23° | (1243.24, 818.02, 84.56) | 46.8 |
| 39, before the door | `o01` | (−0.86, −3.88, −3.33) | −5.18, 20° | (1257.07, 814.87, 77.01) | 62.9 |
| 37 | `i02` | (1.06, 6.20, −3.33) | −5.75, flat | (1267.09, 812.64, 77.01) | 73.1 |
| 36 | `i02` | (9.70, 4.60, −3.33) | −6.03, 24° | (1265.22, 804.06, 77.01) | 81.9 |
| 25 | `i09` | (21.70, 2.52, −9.09) | −11.35, 23° | (1262.78, 792.13, 71.26) | 95.4 |
| 27 | `i09` | (27.17, 1.43, −9.09) | −11.48, flat | (1261.52, 786.69, 71.26) | 101.0 |
| 28 | `i09` | (28.16, 5.52, −9.09) | −11.50, 15° | (1265.58, 785.58, 71.26) | 105.2 |
| 23 | `i09` | (29.93, 14.34, −11.17) | −13.91, 15° | (1274.34, 783.54, 69.17) | 114.4 |
| 22 | `i09` | (31.45, 22.95, −11.17) | −13.96, flat | (1282.90, 781.75, 69.17) | 123.1 |
| 8 | `i12` | (16.79, 26.03, −13.00) | −13.74, 5° | (1286.42, 796.31, 67.35) | 138.2 |
| 6, the pod | `i12` | (5.66, 28.16, −10.79) | −12.04, flat | (1288.90, 807.37, 69.55) | 149.8 |

Along it:
1. **43 → 41.** No face of the building under the first 17 m: the way crosses
   the inner ring between 42 (between the rings) and 41 (inside), and the
   building's floor starts under it at model y −45.3, at 3.02, and runs flat at
   3.47 to the ramp's top.
2. **41 → 39.** The ramp, 20 to 23°, down to −5.18.
3. **39 → 37.** The door `i03` (node 9, rate 0.25, lowering 5.76): its faces
   carry `0x10`, and `DEFAULT` quads stand on `o01`, `i01` and `i02` at it.
   The two samples at its threshold have no floor.
4. **37 → 22.** The corridors `i02` and `i09`, ramps of up to 24°, `DEFAULT`
   quads between them.
5. **22 → 6.** `PORTAL_001` quads between `i09` and the pod room `i12`, and a
   see-through `B_COMP_3G` face flagged `0x20` before the pod.

All 258 floored samples lie on faces flagged 2, from −13.96 to 3.70.

**Off the way the ramp's mouth has walls** (*measured*). A walker heading east
along world y 815, 9 m south of the way, meets the building at model
(0.18, −41.94): `o01`'s vertical `B_GEN_08` face (normal −x) and a 32°
`B_RL_06` face stand within 0.4 of (0.18, −41.94, 4.45), where a hero's centre
is at world z 84.8.
They carry no flag 2, so they push. *Measured on openparkan's engine*, a hero
started there at (1212, 815) facing east slides along them and walks round the
building.

*Measured on openparkan's engine*, the hero walking each table's vertices with W
held from the exit, each vertex counted within 1.2:
- **The Small Generator.** On the building's floor 1.15 s in, on the pod at
  8.32 s, and captured at 9.37 s: 8.2 s from the floor to the capture. Its step
  from the landscape onto the floor lifts it 2.8, from 89.50 to 92.28. The door
  `i32` opens as it comes, and objective 1 completes at the next Mission handler.
- **The Small Bunker.** On the building's floor 1.60 s in, the ramp's top at about
  2.5 s, at the closed door from 4.75 to 8.0 s, on the pod at 13.72 s, and in
  command mode at 17.07 s: 14.6 s from the ramp's top. Its step onto the floor
  lifts it 1.6, from 81.98 to 83.55.

*Seen*, the recording at 2 fps:

| time (s) | the Small Generator |
|---|---|
| 104.0 | walking north between the pillars |
| 108.0 | the grey apron under the hero |
| 109.2 | across the south exits' row, at model x about −8, by the radar |
| 109.5 | down the dark ramp |
| 110.7 | the laser strikes the door ahead (30 fps) |
| 111.4 | the green corridor through the opened doorway (30 fps) |
| 111.5 | through the doorway |
| 112.0–114.0 | the green corridors |
| 116.0 | on the pod |
| 116.5 | *"from: System / Building is captured"* |

| time (s) | the Small Bunker |
|---|---|
| 162.5 | the forecourt's grey under the hero |
| 164.0 | at the exit 43's end of the way, model (−16.8, −67.9) by the radar, the tower ahead |
| 166.0–166.2 | the ramp's top, by the target panel's distance (below) |
| 166.93 | the laser strikes the door (30 fps) |
| 167.23 | the door's top edge starts down (30 fps) |
| 168.4 | at the sinking door, until about 171 |
| 178.2 | command mode ([40-command-mode.md](40-command-mode.md#against-the-recording--seen)) |

The 164.0 s row once read *"the ramp's top"* off the view; the target panel puts
the hero there only at about 166.1 s
([A shot opens a door](#a-shot-opens-a-door--read-and-seen)).

*Derived*: the generator's apron to its capture takes 8.5 s in the recording
and 8.2 on the engine; the bunker's ramp top to command mode about 12.1 s in the
recording and 14.6 on the engine. The recording's hero shot both doors before
they would have opened for it
([A shot opens a door](#a-shot-opens-a-door--read-and-seen)), which saved it
about a second at the bunker's door, where the engine's hero, walking with no
shot, waits 3.25 s.

**For an engine**: walk Mission 03's buildings by their hall ways, as step 7
above does the Large Factory's: the Small Generator's from 51 (or 46, 49, 53,
54), the Small Bunker's from 43, in the world as the tables give them. The rules
above let a walker through; a walker off the bunker's way meets the ramp's
walls.

### What a buoy does to a walker — *read*, *measured*, and not established

The five buoys on Mission 01 — objects 25, 26, 27, 29 and 30 — are `s_tree_29`,
kind 2 at scale 1 (*measured*). Its model `s_tree_0_29` has 178 level-0
triangles at two dozen slopes. 36 are vertical, and 12 face out and up at
normal z 0.49, a horizontal part h of about 0.87. That the 0.49 faces are the
ones a walker meets head-on is *derived* from the creep measured below, which
matches that h.

**What the read steps do at it** (*read*):

- **No handler of its own.** The collision object's constructor
  (`0x1001f290`) zeroes the handler at `+0x40` (`0x1001f2c6`), and no other
  writer was found among the collision code's functions. So the pair takes the
  default path, `0x1001d630` → `0x1001daf0`.
- **The face stop is a point's segment.** Step 1's query goes through A's
  `+0x38` slot 6, `AniMesh.dll:0x10013ef0`, with two points and no radius
  (`0x1001dd24`). It stops B only when B's **centre** would cross a face.
- **The small-face stop needs class 3 or 4.** `0x1000cee0` gives a unit its
  class from the third letter of a name (`Behavior.dll:0x1000cfb1`). Which name
  it is handed is not traced. `tut1_p` gives `t`, 1, and `r_h_02` gives `h`,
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
seen here. What could stop it, all unconfirmed:

- a handler set at `+0x40` by code outside the functions searched;
- a class of 3 or more reaching message `0x201`;
- a stop that tests the swept sphere rather than the centre's segment.

### The map edge — *read*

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
and is removed ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)).

### Jumping — *read*

There is none. `CanJump` is bound from `chas_wlk.var` into `MBehaviour`
`+0x7d0` (`Behavior.dll:0x100176bf`) and never read: of the 27 calls to the
profile getter (`0x10014670`), the fields read after them are `CanFly` (+0xc)
and `WalkChassis` (+0x18), never +0x10, and nothing else addresses the
profile. No `MCMD_` command jumps, and iron3d's only `jump` is a camera-path
edge type.

### Gravity — *read*, and *measured*

`CWorld` sets gravity to **10.0** at `+0xc` when it is built
(`Terrain.dll:0x10024c1a`); slot 4 returns it and slot 5 sets it. Only a
mode-3 controller uses it: the velocity integrator adds −g along world z,
turned into the machine's frame (`0x10015879`). The six mode-3 controllers are
the four `bf_*_01` rounds in `weapon.rlb` and the two hero targets `r_h_01`
and `r_h_03`. **Modes 0 and 2 — every other machine, the hero `r_h_02`
included — have no gravity term in the integrator.** Gravity reaches them
through the ground contact instead: a state with contact points falls at the
same 10.0 until a contact lands
([Holding the body on the ground](#holding-the-body-on-the-ground--read-and-measured)).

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

### Lakes in the areal map — *measured*

An areal whose third flag word has all of `0xF0` set (240 or 242 on the
shipped maps) covers **only water and bed faces**: 1845 beds and 1272 water
faces across the maps, counting the level-0 faces whose centre falls in
exactly one areal. Every other areal is ground apart from 12 shore faces.
Tut_1 has 5 lake areals among its 378. See
[08-arealmap.md](08-arealmap.md).

## The chassis, in the game's own units — *measured*

The 22 chassis with a stat panel in `objects.dlb`, each joined to the
same-stem controller in `bases.rlb`. Max speed is `+48 × 3.6`, payload
`+124 ÷ 1000`, acceleration the live `2 × +24`.

| Chassis | Code | Max speed km/h | Accel m/s² | Payload t | Slope | States (factors) |
|---|---|---:|---:|---:|---|---|
| Tiny Spider Chs | T-12w | 95 | 32 | 3.25 | — | 27 (0, 1) |
| Tiny Helicopter Chs | T-2 | 120 | 40 | 2.775 | — | 1 (1) |
| Small Walking Chs | S-12w | 100 | 34 | 6 | 34° | 111 (0, 1, 1.5, 2) |
| Small Wheel Chs | S-31 | 120 | 50 | 6.5 | 34° | 1 (1) |
| Small Track Chs | S-42t | 105 | 40 | 7.5 | 34° | 1 (1) |
| Small Flying Chs | S-2f | 160 | 50 | 4.25 | — | 1 (1) |
| Small Flying Chs | S-4f | 135 | 80 | 5.5 | — | 1 (1) |
| Small Flying Chs | S-6f | 126 | 50 | 10 | — | 1 (1) |
| Small Flying Chs | S-7f | 108 | 60 | 1,000 | — | 1 (1) |
| Medium Walking Chs | M-12 | 90 | 30 | 28 | 34° | 53 (0, 1, 2) |
| Medium Wheel Chs | M-32 | 110 | 40 | 32 | 34° | 1 (1) |
| Medium Track Chs | M-42t | 95 | 30 | 36 | 34° | 1 (1) |
| Medium Flying Chs | M-2f | 125 | 50 | 24 | — | 1 (1) |
| Large Walking Chs | L-12w | 85 | 20 | 65 | — | 92 (0, 1) |
| Large Wheel Chs | L-32 | 95 | 40 | 70 | 34° | 1 (1) |
| Large Track Chs | L-42t | 90 | 26 | 80 | 34° | 1 (1) |
| Large Flying Chs | L-2f | 110 | 44 | 55 | — | 1 (1) |
| Large Flying Chs | L-7f | 108 | 44 | 1,000 | — | 4 (0, 1) |
| Large Flying Chs | L-8f | 72 | 12 | 1,000 | — | 1 (1) |
| Transformer Chs | L-22w | 90 | 12 | 500 | 34° | 131 (0, 1) |
| Small Tower | L-22w | 0.72 | 2 | 1,000 | 34° | 1 (0) |
| Hero chasis | HERO | 50.4 | 140 | 10,000 | 34° | 105 (0) |

Every max speed that moves is a whole number of km/h except the hero's —
20 of 21, against 8 that are whole in m/s — so the speeds were typed in km/h.

## What a full-speed minute costs — *measured*, then *derived*

Every chassis controller declares an engine slot of power 20 and a battery slot of
10,000 at 250 a second (*measured*), but a robot runs on the parts fitted into them
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
At top speed in a factor-1 state the fitted engine draws its own power figure — 0.75 on
a small Mk1 to 11.2 on a large Mk4 — so a minute at full speed costs 45 of a small Mk1
battery's 3,000 (1.5%) or 672 of a large Mk4's 31,000 (2.2%) — *derived*. Half speed is
half that and a factor-2 state doubles it. The hero's built-in engine asks 0.1 and its
factor is always 0: it walks for free.

Six chassis carry a **second store** with no slot (*measured*): the Transformer, the
L-7f, L-8f, S-6f and S-7f hold a further 1,000,000 at 1,000 a second, and the Small
Tower a generator; those stay beside the fitted battery.

## How the AI asks for speed — *read*

`MBehaviour`'s orders take a fraction of the unit's speed (`Behavior.dll`
`+0x5fc`): a go order at `Go_SpeedPercent` (`0x1002b59b`). The compiled
defaults (`0x10016250`) are 1 for going, building, transport and patrolling a
unit; 0.8 for patrolling a place and for pathfinding near a building; 80 for
patrolling a building (sic); `Attack_MinAttackSpeedPercent` 0.7 with `Del`
0.3, `MinNearing` 0.8 with `Del` 0.2; `Movement_InsideBuilding_Speed` 3;
`Movement_SpeedPercent` and `Movement_MinSpeedPercent` 1;
`Movement_MaxSpeed` 600. The mission property `MaxSpeedPercent` reads back
`Movement_SpeedPercent` and its setter does nothing (`0x1000b621`). `ai.dll`
asks for the live top speed (IControl 145) and compares it with 1
(`0x100091b0`).

**`+0x5fc` is the live block's forward top speed.**

- **When it is taken.** Every unit takt starts by copying six live figures
  (`Behavior.dll:0x10005133` into `0x1001bbe0`). The source is the answer to
  IControl slot 13 with id `0x12`, which is the live parameter block at
  control `+0x470` (`Control.dll:0x1000dd6f`).
- **What is copied**, twice over (once at `+0x5fc`, again at `+0x614`):

  | behaviour | live block | what |
  |---|---|---|
  | `+0x5fc` | `+0x1c` (file +48) | top speed, forward |
  | `+0x600` | `+0x10` (file +36) | triple 2, forward |
  | `+0x604`, `+0x608` | `+0x18`, `+0x20` | top speed, x and z |
  | `+0x60c` | `+0x2c` (file +64) | turn rate about z |
  | `+0x610` | `+0x04` | acceleration, forward (twice the file's) |

- **So the base is the limited speed.** It is the authored top × G × E ×
  (1 + r) ÷ 2, not the authored top.

**`Speed_MaximumFactor` caps what the AI asks the walker for.**

- **Where.** An order hands its speed to `MWalker::SetTarget`
  (`Behavior.dll:0x1003bad0`, called from 15 places). It holds the speed in
  turn (the cap is at `0x1003be4f`):
  1. to at most the live forward top × `Movement_SpeedPercent` ×
     `Speed_MaximumFactor`;
  2. to at most `Movement_MaxSpeed`, 600;
  3. to at least triple 2's forward component × `Movement_MinSpeedPercent`
     (`0x1003bed0`);
  4. to at least 2 m/s (`0x1003bf05`).
- **Where the factor lives.** It is the first float of the difficulty block
  at the behaviour's `+0x8d4` ([26-damage.md](26-damage.md#the-difficulty-block-every-behaviour-holds--read-and-measured)).
- **What it is: 1, for every unit** (*read*, as a search with a control). The
  block's constructor sets it to 1 (`Behavior.dll:0x10019b90`), and the one
  thing that would replace it, the profile loader's kind 5, is handed a
  `diff_*` name by nothing in the install. `diff_slow.var`'s 0.7 is never
  loaded, so no AI unit is driven at less than what its engines and load allow.
- **Triple 2's forward component is the walker's floor.** It is 0.6 on the
  walkers, the Transformer and the hero, 0.49 on the Tiny Spider, 0.1 on the
  Small Tower and the two targets, and 0 on every wheeled, tracked and flying
  chassis. That is under the 2 m/s floor either way — *measured*.

## How the AI drives a machine — *read*, and *measured*

The AI presses no keys. A task gives `MWalker` (`MBehaviour` `+0xb8`) a place
and a speed. The walker plans and cuts the plan into timed **movement points**.
It hands them to the unit's interface `0x201`: the `Wizard.dll` object that
also decides who drives ([29-weapons.md](29-weapons.md)). The Wizard follows
the points and writes the machine's velocity and spin.

**The walker** (`Behavior.dll`):

- **The global path** is `0x10036730`, which `MWalker::SetTarget` calls at
  `0x1003bfda` and `AppendTarget` at `0x1003c3b3`. It searches the walker's
  `MWorldGraph` (`+0x128`) and puts a waypoint into the global queue `+0xe8`
  for each step ([The global path](#the-global-path--read-and-measured)). The
  local queue `+0xfc` and the trajectory `+0x110` (records of `0x48` bytes)
  are built from it.
- ~~`0x1003fbf0` is the global path~~: nothing calls it, and no pointer to it
  lies anywhere in `Behavior.dll`; it is dead code. The interface `0x303` slot
  14 it asks for is `MHallWay`'s `0x1000a930`, which always answers 0; the
  system areal map's query (`ArealMap.dll:0x10020c60`) answers only 0, `0x302`
  and `0x305`.
- **Each takt** (`0x1003d280`) looks up the unit's areal ("is out of
  ArealMap" when there is none). It grows the trajectory to at least
  `PathFind_MinPointInTrajectory`, 3 points, in at most six tries.
- **The hand-over** (`0x1003d960`) sends the Wizard every record past the
  Wizard's own count, through slot 17. It panics past 300. A point holds a
  position, a velocity, a heading, a time in ms and flags, the record's `+0`,
  `+0xc`, `+0x18`, `+0x24` and byte `+0x44`, which gives flag bit 0. **`0x3030`
  is added unless the chassis profile has `CanFly` and not `WalkChassis`**
  (`0x1003daab`). The heading is not a unit vector: the trajectory writes the
  point's velocity there, the leg's direction × the walk's speed, or the
  direction alone for a walk of no speed (`0x1003a7f9`–`0x1003a848`).
- **A stop** (`0x1003d7f0`) goes through slot 19. It is the **machine's own**
  position plus 0.5 × its velocity, at velocity 0, 1000 ms later, with flags
  `0x3031` or 1 (~~the last point's~~, corrected 2026-12-13). From v to 0 over a
  second covering 0.5 v is an even deceleration, so the easing is in the points —
  *derived*. It is sent when a walk has been emptied (`+0xb4`) and at each takt
  that finds nothing left to follow.
- **What its points are and when they are due** is read too
  ([A leg's points](#a-legs-points-and-their-times--read),
  [A leg inside a building](#a-leg-inside-a-building-and-its-doors--read-and-measured)).
- **A clear** (`0x1003c540`) empties the three queues and sets `+0xb4`.

**The point flags** apply to the velocity in the machine's frame, one nibble
per axis: x at bit 4, y at bit 8, z at bit 12 (`Wizard.dll:0x10003750`).

| nibble | the axis |
|---:|---|
| 1 | never negative |
| 2 | never positive |
| 3 | 0 |
| 5, 6 | + or − the live top speed on that axis |

So `0x3030` leaves only forward and back: a walker, wheel or track neither
side-slips nor climbs by its points. `0x3331` zeroes all three axes.

**The Wizard's takt** (`Wizard.dll:0x10001d50`), which the machine's own tick runs
once before every state step, at the step's time ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)):

1. **Inputs.** dt is IControl property 101 (ms) × 0.001 (`0x10001d8c`–`0x10001da0`).
   The live parameter block comes from property `0x12`, and the matrix from
   `IGameObject` slot 8: the hull as it was last posed, its lean with it
   ([The lean steers](#the-lean-steers-a-driven-machine--read-measured-and-seen)), at the end of the
   last frame or the start of the last step (`Control.dll:0x10005a85`). **Property 101 is not the frame** (*read* 2026-12-18): the
   control's getter answers it with a pointer to its own `+0xf0` (`Control.dll:0x1000e1d4`,
   the jump table's entry `0x13` at `0x1000e5a0`, reached through the machine's getter,
   whose own table sends `0x65` on to it), and `+0xf0` is **the length of the state step
   the machine last began**, in ms: the step stores it as it moves the clock on, a fixed
   step at `0x100053d1` and every other at `0x100058ae`, just before it turns the hull
   (`0x100058c0`), and the getter's `+0x65c` (property `0xb3`) and `+0x1c8` (`0x23`) are
   the same object's. The constructor makes it 1 (`0x10006d02`). So every dt below is a
   state step: 250 ms on Mission 03's transport at rest, its one state's `+0x20`, and 5 m
   over its speed once that is shorter (`0x1000550e`).
2. **Who drives.** It follows only while `+0x1f7` is set. That is off when
   the unit's own group word `+0x200` gives it to the player: mode 1 with
   word 0, or word 3 (`0x10003c25`). With mode 1 and word 0 the refresh also
   empties the Wizard's points (`0x10003c12`).
3. **A new segment** (`0x10002c80`) starts when the last one is due. It drops
   the points whose time has passed. It fits a cubic from the machine's
   position and the last velocity to the next point's position and velocity,
   over the time between (the 3 and 2 at `0x100030cc`, `0x1000310d`). With no
   point left it heads for the stop point if there is one. Otherwise it holds:
   velocity 0 and flags `0x3331`, 1000 ms at a time (`0x10002f2d`).
4. **Sampling** (`0x100031a0`) takes the curve's velocity at t + dt/2 and a
   heading at t + dt ([The heading curve](#the-heading-curve--read)).
5. **The writes** (`0x10003750`), only while `+0x1f8` is set (1 from the
   constructor; `0x10002b00` sets it):
   - **velocity**: the sampled velocity in the machine's frame, through the
     flags, into IControl slot 5, `SetTangSpeed` (`+0x1c8`,
     `Control.dll:0x100044a0`);
   - **spin**: (0, 0, s) into slot 4 (`+0x1d4`, `0x10004440`). s is the
     signed yaw angle from the machine's forward axis to the heading, ÷ (dt ×
     the live yaw turn rate), held to ±1 (`0x100034c0`). Both vectors are taken
     across the ground, their z zeroed (`0x10003536`–`0x10003560`); the angle is
     the arc-cosine of their normalised product held to ±1 (`0x1000360f`–`0x10003651`),
     its sign that of their cross product's z (`0x1000365a`–`0x100036f2`); two equal
     vectors, or either shorter than 10⁻⁹, give 0, and a live rate under 0.001 the
     sign alone (`0x10003702`).

   It never writes the command `+0x1bc`, the pending turn `+0x1e0` or the
   strafe angle.

   **The hull does not turn past the heading** (*read* 2026-12-18). The state step
   turns it by (s + the gear's veer) × the live rate × **its own** dt
   (`0x10014b56`, the dt the step was handed at `0x100058c0`), and its clamp to the
   live rate × dt is passed over while a written velocity stands, body `+0x1a8`
   (`0x10014c0f`), as it is for a driven machine. With s's dt the step last begun, a step as
   long as the last turns the hull by the angle exactly, or by the rate × the step
   where the angle is more. It turns past only by the angle × (this step ÷ the last −
   1), where a step outlasts the one before: a jittered state's, up to 12.5% either
   way (30 states), or a stride step slowing down; and where two steps run between
   two takts, each turning by the same s. That is *derived*; no recording shows a hull
   close enough to tell. Taken as the frame's, the same s would turn a 250 ms step
   fifteen times the angle at 60 frames a second: openparkan's engine, so driven, swings
   a flyer leaving a pod a full ±1 each way about its heading (*measured* on it).
   **What `+0x1d4` holds is that fraction, never a rate.** Slot 4 is its one writer
   (`0x10004479`–`0x1000448b`, a sweep of the three words), with the turret-led
   spin's ±0.7 through the body (`0x10014aef`) and the state bits that zero x and y
   (`0x10014aff`, `0x10014b08`); and the planner tests the spin box against it as it
   stands (`0x100051e9`, `0x10001085`–`0x100010e9`). So the boxes' ±0.1 to ±2.28 are
   met by a fraction of the live rate, which is at most 1: a turning state of `r_l_01`
   (0.1 to 2.28) applies from a tenth of the rate up, and a standing one (±0.1) to a
   tenth of it.

   **The engine** (2026-12-18) hands its Wizard the length of the step its machine last
   began for dt, writes the spin as read and turns the hull by it × the live rate × each
   step. It had turned the hull by the angle, held to the rate × the step, with the
   frame for dt. ~~**Its planner departs from the read** (a stand-in): it, a device's
   selector and an effect's time read the step's turn ÷ its length, a rate, which a unit
   turning at a live rate over 2.28 takes past every box. Put in, the fraction strands
   C02 M03's capturer for good in the neutral mine's hall way, 55 m short of its pod, its
   body against something at (275.7, 288.4) with 8 to 12 m/s written, where with the rate
   it takes the pod 71 s in (`a_capture_walks_round_c02_m03s_mine_to_the_door_it_can_reach_rather_than_at_its_wall`);
   why is not followed.~~ — **closed** 2026-12-24 for a machine the Wizard drives: with
   its takt run before each step and the planner reading what it writes
   ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen))
   the capturer takes its pod with the fraction, and all three read it. A commanded
   machine's still read the rate. *Measured*: 338 of the 1,689 states that parse switch a spin box
   on, in 10 controllers, and none of the hero's 105 does.
6. **What the machine does with it** (*read* 2026-12-13). The planner tests it as it is
   written, before anything holds it. While a written velocity
   stands, body `+0x1a8`, the state step **skips the velocity integrator whole**
   (`Control.dll:0x100153ec`–`0x100153f4`, on to `0x1001566b`): there is no pull
   toward the command and no acceleration limit. The clamp to the live top speed,
   each axis by itself, still applies (where the velocity is turned into the world,
   `0x10014624`–`0x100146e8`, and `0x100158d0`–`0x100158f2`). It is passed over
   only with the machine's `+0x618` set as well, an object simulated elsewhere
   ([13-control.md](13-control.md#not-established)). So a point handed over too late
   to be reached makes the machine go flat out and fall short, and cannot throw it.
7. **Points given while it holds wait for the hold.** A hold lasts 1000 ms, points
   appended do not cut it short (slot 17, `Wizard.dll:0x10001e10`), and only a clear
   does (slot 18, `0x10001e70`). A segment starts from the velocity of the point the
   last one ran to (`+0xf4`), not the machine's.

**Flying** — *measured*, then *derived*. `CanFly` without `WalkChassis` is on
`chas_fly.var` alone, of the six chassis profiles. So only a flyer's points
keep x and z, and only a flyer strafes and climbs along its path. Mission 01's
two neutral warriors both fly:

| unit | chassis | top speed x, y, z (m/s) | yaw rate |
|---|---|---|---:|
| `helic.dat` | `r_t_02` Tiny Helicopter, `chas_fly` | 20, 33.3, 35 | 4.0 |
| `tut1_mf1.dat` | `r_m_02` Medium Flying, `chas_fly` | 4, 34.7, 20 | 3.8 |
| `tut1_e1.dat` | `r_t_01` Tiny Spider, `chas_wlk` | 10, 26.4, 1 | 3.5 |

All three controllers are mode 0, with no gravity term
([Gravity](#gravity--read-and-measured)). Moving a flyer to a point needs
nothing more than a walker does: timed points with flags 0 or 1, the cubic's
velocity in the machine's frame each tick, and the yaw spin. The height its
points are given is the walker's own
([A flyer's walk points](#a-flyers-walk-points--read-and-measured)).
`Movement_FlyHeight` is 40 and `FlyNearLandHeight` 15, and they reach no point:
the profile binds them at `+0xa8` and `+0xac`, and their one reader,
`Behavior.dll:0x100153a0`, which sets a point's z to the ground under it plus one
of the two, is never called — no call or jump reaches it, its address stands in
no shipped DLL as a pointer, and it is not exported, where the same scan finds
all 7 calls of the ground routine `0x100146b0` it calls
([36-factory.md](36-factory.md#not-established)).

### A leg's points and their times — *read*

The local path hands the trajectory one place after another, and each becomes a leg
(`Behavior.dll:0x1003a480`, called from the takt at `0x1003d6b7`; all *read*
2026-12-13). A leg starts at the last record of the trajectory, or with none at the
machine's own position, velocity and forward axis. Below, v₀ is the speed it starts
with, v the walk's, d the leg's length in three dimensions, A the angle across the
ground it has to turn through, and the rate the live yaw rate (`+0x624`).

- **How many.** A leg is cut into ⌊d⌋ ÷ 20 points with `CanFly` and ⌊d⌋ ÷ 7777 without
  (`0x1003a5f1`–`0x1003a625`, d across the ground), and into one where that comes to less than
  two. So **a walker's leg is one point** on any shipped map, and a single cubic: out of a
  corner it swings wide of the straight line, the more the longer the leg.
- **Where it ends.** The speed at its last point is v, or 0 at a place marked to rest
  (place word `+0x18`, `0x1003a4e9`), and 0 at the end of the walk: the global queue
  empty and one place left locally, unless the unit is an animal
  (`0x1003d675`–`0x1003d69c`).
- **The times.**

  | point | seconds after the one before |
  |---|---|
  | a turn on the spot, only for a cut leg begun below 1 m/s | 2A ÷ rate, at least 0.2 |
  | the first of several | 2d ÷ max(2, v₀ + v) + A ÷ rate, at least 0.2 |
  | one between | 2d ÷ max(2, 2v) |
  | the last, and a walker's one | 2d ÷ max(2, end + v), with no term for the turn |

- **Coming to rest.** Where the end speed is under 0.1 two more copies of the last
  point follow, 500 and 200 ms on (`0x1003b1a2`–`0x1003b1f9`), so a machine at rest
  stays 0.7 s longer before its walker is done.

**The takt runs on two timers** (*read*): the unit's, `+0x938`, and one of the
walker's own, `+0x948`, each 448 ms and up to 448 more, drawn again as it fires
(`0x10005110`, `0x100052c5`). `SetTarget` zeroes the first, so a walk just given is
planned and cut in the next frame. Points are dropped, and a task told its walker is
idle, only when one of them fires, which is why a unit that has arrived stands a
moment before its task moves on.

**What a takt's six tries buy** (*read* 2026-12-23). While the trajectory holds fewer than 3 points
the takt tries again, six times at most (`0x1003d534`–`0x1003d53a`), and a try does one of two
things: with a place in the local queue it cuts that one into a leg (`0x1003d6b7`); with none
it runs the generator (`0x10038e00`, called at `0x1003d719`), which moves the global queue's
head, and what the local path puts before it, into the local queue. So a place on open ground
costs two tries, and three places are all a takt has tries for. A head dropped for lying within
3 m of the last place queued costs one and gives no point: the generator answers 1 for it all
the same (`0x1003a453`), and 0 only while it waits for a booked vertex or has nothing left. If
the place dropped was one to rest at, its mark goes to the last local place, where there is one
(`0x1003a207`–`0x1003a227`). A try that changes nothing ends the takt's tries.
The engine spent a try a place whatever it was, and lost a dropped place's rest; since
2026-12-23 it does as read
(`a_takt_grows_the_trajectory_in_six_tries_two_a_place_and_one_for_a_place_passed_over`). On
Mission 03's transport it changes nothing that can be measured
([23-economy.md](23-economy.md#a-transports-round--read-and-seen)).

**Nothing stops on C02 M03's west bridge** (*measured* on openparkan's engine,
2026-12-15). On 2026-12-05, before the points were timed as read, the engine's SWW-10 stood for
good from about 570–600 s on the bridge's southern half at (232, 1006). Played headless now for
30 minutes at each of the three levels, the hero idle and every unit sampled once a second, the
walkers that step onto either half (targets 24 and 25, at (231, 1009) and (241, 935)) make 23
runs over it, by 3 units on each level, SWW-10 one of them both ways on the easy level: each run
lasts 5 to 30 s, and in none does a unit stay within 2 m of a place for more than 1 s (measured
again 2026-12-16 on the Wizard's whole-millisecond clock,
[The heading curve](#the-heading-curve--read)). The east bridge's halves see 25 runs, and one
stand: SWW-13 on the hard level, on the escape, waits 26 s on the northern half with no velocity
written and its walk in hand, and goes on. Over the whole map the only units that stay within 2 m for a minute
with a walk in hand are the three tushkans
([A walking animal's points](#a-flyers-walk-points--read-and-measured)), none of them on a
bridge. What stopped SWW-10 then is not established, and with these runs the engine no longer
shows it.

### A leg inside a building, and its doors — *read*, and *measured*

A place with a building goes to `0x1003fde0`, *"TrajectoryInBuilding"* (*read*
2026-12-13), for a walker and a flyer alike.

- **The same vertex again**: within 1 of it the place is dropped
  (`0x1003fee2`–`0x1003ff41`). So the pod, which the capture hands over each time it
  plans, gives no point to a unit already on it.
- **The link** between the vertex the last record stands on and the next is
  `MHallWay` slot 17's. With none it logs *"Link … is incorrect"*.
- **A link with a gate** (slot 20) is planned only once the trajectory is empty and
  the link passable (slot 15). Until then slot 16 asks its door to open and the unit
  waits, *"Walking/Flying machine is waiting Door/Elevator link"*. A waiting **flyer**
  more than 1.5 from the point 1 under its vertex goes back to 2 under it, at rest
  (`0x10040086`–`0x10040304`).
- **Corners are rounded.** Between two links walked at speed the unit passes a point
  3.5 short of the vertex and one 3.5 past it, 14 ÷ max(2, 2v) s apart, and the leg is
  timed over the whole distance from vertex to vertex. Where the end speed is under 1
  it goes right onto the vertex.

**The four pairs of a link's tail are its doors.** Each is a node and a state mask:
the first and third pairs are what a walker and a flyer ask, −1 for a mask asks
nothing, 0 is never passed, and 1 wants the door on that node open and still
(`ArealMap.dll:0x10009b40`, `0x10009cb0`). The live link's `+0x28`–`+0x34`, the list
the opener reads, is filled by `0x10009910` as the building's behaviour attaches
(`MHallWay` slot 21), with the items whose channels play those four nodes.
*Measured* over the 1096 shipped links: 44 name a door node with mask 1, the Large
Factory's 65–58 with node 16 and the Large research centre's two ways onto its pod with
18 and 23 among them, and the 18 a flyer alone may cross are gates too, passable to a
flyer at once.

**What a gate asks of its door is its item** (*read* 2026-12-20). Slot 15 (`0x1000b140`) hands
the link to `0x10009cb0` with the building's `IItemManager`, interface `0x202`, which the hall
way asks its owner for on its message 4 (`0x1000a97c`, *"HallWay panic: Cannot receive
ItemManager"*); a walker's pair and a flyer's are weighed the same way. The link's item is
asked its class (slot 7): 12 goes to the door's test, `0x10009b40`, and 11 to an elevator's,
which nothing ships (0 of the install's 1066 components are class 11; 56 are class 12). The
door's test answers one bit, and the link passes where its mask holds it:
- **1, open and still**: the item not moving — slot 10 answers a door's `+0x9c`, which its
  update sets to 1 while it steps and to 0 when it stops at an end (`Control.dll:0x1002eb03`,
  `0x10020972`, `0x10020ad0`) — and its progress, property `0x71`, the item's `+0x94`, rounding
  to 1;
- 2, shut and still: not moving, its progress rounding to anything else;
- 4 and 8, opening and closing: moving, its switch word's bits 1 or 2 (slot 5, property
  `0x600`).

So the gate waits on the item, not on `CBuilding`'s count of the door, and not on where the
leaf stands. **A door whose node is gone is open and still.** The last thing the test asks, and
the first it weighs, is property `0x52` (`ArealMap.dll:0x10009b9c`), which `IItemManager` slot
3 turns into the component query's `0x400` (`Control.dll:0x1002e68c`), and that into the life
system's node query 1 on the component's own node (`0x1002bc3c`): its life fraction, the node
record's `+0x14` (`0x1000dc8f`), the very value the item's update asks before it steps
(component slot 2, `0x10021820`). Where it reads 0 the test takes the item as still and its
progress as 1 (`0x10009bb3`–`0x10009bc2`), whatever the item holds. So a link through a door
whose node is gone passes at once: the unit's points run out short of it as at any gate, the
next takt plans the link, and slot 16 never asks the door to open. The door stays as it stood,
its item doing nothing while that fraction reads 0 (`0x10020900`) whatever word an opener sends
it, and `CBuilding`, which counts a door open or shut only as its word clears, never sees it
reach either end again. Its node is hidden as it goes, and the push-out's visitor passes a
hidden node over (`AniMesh.dll:0x1000dfe0`, its flag 1, as the walk-face query's does at
`0x1000ce90`), so the doorway is clear.

**A door's node goes while its building stands** (*measured* over `fortif.rlb`). All 56 door
components stand on nodes with hit points of their own, in their `.ndp`s 5,000 on 45, 3,500 on
the Small Generator's four leaves, 10,000 on the three factories' front doors `i05` and 100,000
on the Large Ruin's four. None copies its parent (their mesh flags are `0xd1` on 56 of 56), and
every one hangs from a node of 0 hit points that copies its parent's fraction and stage, up to
a hull ([26-damage.md](26-damage.md#hit-points--read-and-measured)). So a door goes either way:
a hit that takes its own hit points, or its parent's walk, which hands it minus its life as
soon as that parent leaves its first stage — on 48 of the 56, at their hull's damaged block, a
never-hidden hull of two stages; the Large Ruin's four under a hull of one stage, and the Small
Generator's four under its node 0, at the building's death.

~~**Booking a vertex stops nobody but an escape.**~~ **Booking a vertex stops everyone but an
escape** (*read again* 2026-12-20, [The local path](#the-local-path--read)). The walker looks
whether a unit of its own clan holds one of the next places (`0x10040f90`, asked at `0x10038ea8`
and `0x1003a418`), and waits ~~**only where its own head task is order 20, the escape**~~ for any
head task but type `0x14`, order 20, the escape (`0x10041089`, `jne` to the answer 1). It books
the two places next in its queue and the run of hall-way places after them (`0x100410c0`,
*"LockNextPath"*), and gives each back as it passes. ~~Any other unit walks on over a vertex
another holds.~~ An escaping unit walks on over a vertex another holds. ~~The engine still waits
for an escape alone, a stand-in.~~ The engine books and waits as read since the second 2026-12-20
pass ([The local path](#the-local-path--read)).

**The engine** does all of this (`parkan-sim`'s `walker`). Until 2026-12-20 it stepped a door
whatever its node's life and asked a gate only whether the building counted the door open, so a
warbot sent through a door shot dead waited for the hidden leaf to sink: from 3 m short of
Mission 02's vertex 65 to past the west side door's leaf in 4.4 s, as at a whole one. Now a
door's item asks its node before it steps, and a gate passes where its door's node reads 0
(`Building::gate_passes`): the leaf stays shut and the warbot is through in 2.4 s, the stand
any gate's run-out points make, where the whole door holds it 4.5 s
(`a_warbot_taking_mission_02s_factory_goes_straight_through_the_west_door_whose_node_is_gone`).
For a living door the engine's gate still asks the building's count. That turns open in the
tick the item stops at its open end, as the game's test does, but goes as the building switches
the item off, where the game's test reads open until the item's next step moves it.

### The heading curve — *read*

The Wizard turns the machine toward a heading it samples from a second cubic,
built beside the position's for each segment (`Wizard.dll:0x10003d80`, called
at `0x10003171`, the segment's last act before it samples).

- **Its ends.** It runs from the machine's position to the point's, over the
  segment's time, the same Hermite fit as the position's (`0x10003d80` builds
  c₂ = (3 (p₁ − p₀ − h₀ T) − (h₁ − h₀) T) ÷ T² and c₃ = ((h₁ − h₀) T − 2 (p₁ −
  p₀ − h₀ T)) ÷ T³). Its end tangents are not velocities: h₀ is the hull's
  forward axis as the segment starts, the second column of the machine's matrix
  (`0x10002cd6`–`0x10002d15`, a unit vector), and h₁ the point's heading (the
  record's `+0x18`,
  [above](#how-the-ai-drives-a-machine--read-and-measured)). A segment of 0.1 ms
  or less keeps h₀ (`0x10003de4`).
- **Its sample.** Each takt the heading is its tangent, h₀ + 2 c₂ t + 3 c₃ t², at
  t + dt from the segment's start (`0x100033dc`–`0x100034a2`, into `+0x18c`).
  With the point's flag bit 0 — a stop's, and a record whose byte `+0x44` is
  set — it is instead the straight blend (1 − u) h₀ + u h₁, u = (t + dt) ÷ T
  (`0x1000335d`–`0x100033d7`).
- **Past the segment's end** (*read* 2026-12-15). Neither sample is held to the
  segment: the velocity's t + dt/2 and the heading's t + dt go into their cubics as
  they come (`0x100031c3`–`0x1000326c`, `0x100033dc`–`0x100034a2`), and the blend's
  u is not held to 1. What keeps them inside is the takt. A segment is kept only while
  its end is at least dt on: the new one starts once the end is less than now +
  dt, dt rounded to the whole millisecond (`Wizard.dll:0x10001da6`–`0x10001ded`, the
  `fistp` at `0x10001000`). So on every takt but a segment's first, t + dt passes T by
  no more than that rounding, under half a millisecond. On its first, t is 0, and the
  sample runs further past the end only where the segment is shorter than dt,
  its point due less than dt after now: the segment starts at now (`0x10002d4a`) and
  runs to the first point not yet due (`0x10002db3`–`0x10002dbd`). The velocity's runs
  past only under dt/2. That dt is a state step, not a frame
  ([above](#how-the-ai-drives-a-machine--read-and-measured), *read* 2026-12-18): 250 ms
  on Mission 03's transport at rest, so a segment shorter than that is sampled up to a
  quarter of a second past its end, and the velocity's sample is the curve's halfway
  through the step that moves the body by it.
- **The clock is in whole milliseconds** (*read* 2026-12-16). The takt is handed its
  time as an integer, adds the rounded dt to it and compares the sum with the
  points' times as integers (`0x10001de9`–`0x10001ded`, `0x10002dba`); a segment's
  time is the difference of two of them (`0x10002f3e`–`0x10002f5e`). So the point
  a segment runs to is at least 1 ms off, and the shortest segment the sampler meets
  is a millisecond, where the blend's u comes to at most about dt ÷ 1 ms.
- **So** (*derived*) a segment starts turning from the way the hull already
  faces, not from the chord, swings onto the chord as fast as the chord's pull
  of about 6 |p₁ − p₀| ÷ T outgrows the unit h₀, and arrives facing along the
  point's velocity. A point 20 m ahead reached in 2 s from a hull at right angles
  to it faces 0.4 rad off the chord 0.1 s in and within 0.1 of it half-way
  (*measured* on openparkan's engine, which samples it as read).
- **The spin** is then as before: the yaw angle from the forward axis to the
  heading, over dt × the live yaw rate, held to ±1 (`0x100034c0`).

**The engine** samples both curves as read, past the end too (2026-12-15); it had held them to
the segment's end. It times its walker's points and runs its Wizard's clock in whole milliseconds,
its own frames' sum rounded to one (2026-12-16). Without that the samples ran far astray: summed
1000/60 ms a frame, the clock read 999.9999999999991 where a stop was due at 1000, the segment
it began lasted 10⁻¹² s, and Mission 03's two idle `r_l_02`, whose stops face as their hulls do
but for a float's last bits, were turned to −3π/4 and π/2 and their engines' sound started for a
moment. *Measured* on it since, over the 14 campaign missions the install tests play, 150 s each
at 30 Hz with the hero idle: of 635,304 heading samples 8,984 fall past their segment's end, 8,781
of them on a blend, and all but 14 by less than the third of a millisecond a 33.3 ms frame loses
in its rounding; 8 velocity samples do. That was with the frame for dt. Since 2026-12-18 the engine
hands its Wizard the length of the state step the machine last began, and the samples look a step
ahead: Mission 03's transport comes to rest about 3 m short of its mine's exit, swings its hull
1.7 rad round and back over a second as it samples a segment shorter than the step past its end,
and takes the vertex at speed, where it stood on it before
([23-economy.md](23-economy.md#a-transports-round--read-and-seen)).

### A flyer's walk points — *read*, and *measured*

**The walker gives a flyer's points their heights, not the task.** The
trajectory builder (`Behavior.dll:0x1003a480`) takes each place of the local
queue in turn and cuts the leg to it:

- **Every 20 m across the ground, for a flyer** (`0x1003a5e5`–`0x1003a627`). The
  leg's length d across the ground (`0x10020f70`) is cut into ⌊d⌋ ÷ 20 points, the
  last on the place, when that is more than one (`0x1003a6ab`); the division is a
  multiply by `0x66666667` and a shift by 3. The chassis profile's `CanFly`
  (`+0xc`) picks it; without it the divisor is 7777 (`0x21b5253b`, shift 10), so a
  walker's leg is never cut.
- **Each point is given its height** by `0x10040f20` whenever the place's word
  `+0x14` is 0 (`0x1003a726`, and the loop's own `0x1003ac3f`, `0x1003aefe`). The
  point's z becomes the ground under its x and y (`0x100146b0`) **plus 15**, a
  compiled constant (the float at `0x10059974`), not the profile's
  `FlyNearLandHeight`. For an **animal**, a unit whose Type (`MBehaviour`
  `+0xafc`, the behaviour's slot 14) is `0x20000000`, it is that plus 30 plus
  `rand()` ÷ 32767 × 50 (`0x10040f52`–`0x10040f7c`): **45 to 95 m over the
  ground**, drawn afresh for each point.
- **Whose places get it.** The tasks' walk to a point (`0x10001960`), called
  from 28 sites, migrate's (`0x1002cc84`) and the escape's five among them,
  builds its place with `+0x14` 0 (`0x10001981`); the walk to a place taken from
  an object and an offset (`0x100019e0`) sets it to 1 (`0x10001a34`), and keeps
  its own height. The global path's waypoints carry 0 (`0x10036f9e`, `0x1003711d`,
  `0x100372e9`, `0x10037775`). A walker's points are given the height too, and
  zero their z axis with `0x3030`, so only a flyer's is ever flown.
- **With `+0x14` at 1 the leg keeps its line.** The cut points are the leg's
  start plus *i* ÷ *n* of the whole three-dimensional span to the place
  (`0x1003a6bc`–`0x1003a722`), and only the test at `0x1003a726` raises them; so a
  place that keeps its own height is flown to along the straight line from where
  the flyer is, over or through whatever lies between.
- **The seven sites that build their own place** (*read*). `MWalker::SetTarget`
  has 15 direct calls: the two helpers above (`0x100019cb`, `0x10001a99`), a
  third that logs *"Maked Inside dest"* and sets 0 (`0x10001bc2`, call
  `0x10001bdb`), five inside `MWalker` itself, and these seven:

  | site | task | `+0x14` | the place's height |
  |---|---|---:|---|
  | `0x1002dd74` | the patrol's loop, the next point (slot 7, `0x1002d900`) | 0 | the ground + 15: `esi`, cleared at `0x1002d916` and never set again on the way to the store at `0x1002dcec` |
  | `0x10027a1f` | the attack's move (`MakeGoCommand`, `0x10027580`) | 0 | the ground + 15: `ebx`, cleared at `0x100275b8`, stored at `0x100279c0` |
  | `0x1002b5f2`, `0x1002b954` | go's start and takt (`0x1002b540`, `0x1002b670`), on the task's own place `+0x5c` | 0 by place | the ground + 15: slot 3 clears `+0x70`, the place's `+0x14`, for a `TARGET_BY_PLACE` (`0x1002b3e8`); a go into a building takes the place `0x10001270` builds, not read |
  | `0x10033083` | the transport's walk to a building's point (`0x10032f30`, from `0x10032802` and `0x10032844`) | 0 | the ground + 15: `ebx`, cleared at `0x10032fc1` |
  | `0x1002b059` | follow's takt (`0x1002ae20`) | 1 (`0x1002affc`) | **the leader's height + 5** (`0x1002b011`, the 5.0 at `0x10059608`) |
  | `0x1002b240` | get on board's start (`0x1002b110`, vtable `0x10059dc0`, order 23) | 1 (`0x1002b20f`) | not written in the routine: its z is whatever the stack held |

  The patrol's other two walks, its start's and a fresh loop's first point, go
  through the tasks' walk to a point (`0x1002d8b6`, `0x1002dc67` → `0x10001960`),
  so **every point a patrolling flyer is sent to stands 15 m over the ground under
  it**, 115 over a building. Only follow and get on board keep a height of their
  own ([31-packages.md](31-packages.md#what-follows--derived) has what that means
  for Mission 03's patrol).

  *Measured on openparkan's engine*, which gave every flyer's walk its points 15 m
  over the ground until this read: Mission 01's two captured flyers, told to follow
  a hero 127 m off on open ground at z 22.7, hold 28.7 and 28.9 m, within 1.3 m of
  his height + 5, where the ground + 15 under them is 34.5 and 35.3 m; walked the
  old way one held 35.4. The engine has no get on board task.

**The ground routine** (`Behavior.dll:0x100146b0`) looks straight down at x and
y from 1000 over the top of the map's box (`0x100146d5`), through slot 8 of the
object at the behaviour's `+0x3c`, with query records of the round's form
([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)):

1. **Buildings, trees and stones first**: classes 3 and 10 (query word
   `0x408`), excluding batches flagged `0x400` (`0x10014703`–`0x1001476b`). A face
   struck there answers **its height plus 100** (`0x100148a5`). The mesh's own visit takes a
   face **whichever way it is wound**, the nearest to where the query starts winning
   (*read* 2026-12-24: `AniMesh.dll:0x10015ca0` passes only a triangle whose normal lies
   level, `0x10015d77`); the engine asked for one facing up until then. **A scaled tree or stone answers at
   its model's own size** (*read* 2026-12-27, [Finding the ground](#finding-the-ground--read)): a point
   stands high past the edge one sees of a stone placed at 0.7, and low over most of one placed at 20.
2. **Then the landscape**, class 1 (`0x10014779`), at the point, 0.1 off in x,
   and 0.1 off in x and y (`0x10014788`–`0x100147f6`). Its answer is the face's
   height as it stands; the query excludes the liquid bed's world flag `0x400`
   ([Finding the ground](#finding-the-ground--read)), so over water it is the
   water's sheet.
3. With nothing struck it reports *"Error: hole at landscape or water"*
   (`0x1001483e`) and answers 0.

So a flyer's point over open ground stands 15 m over it, and one over a building,
a tree or a stone **115 m over its top** (*read*). *Measured* on openparkan's
engine, on Mission 02: over the forecourt at (395.8, 940) a flyer's point stands
at the landscape and 15; over the Large Factory's hall at (408.7, 868.5), the
point Mission 02's escape once picked, at the factory's top face there and 115;
and 200 of an animal's points, drawn at the forecourt, fall between 45 and 95 over
it, spread across the 50.

*Measured on openparkan's engine*, which gives the points their heights as read:
- **Mission 02's built warbot.** The escape's first point, inside the Large
  Factory's footprint, is raised over the roof, so the L-2f leaves by the front
  door, turns back and climbs clear of the factory to hang more than 100 m over
  its roof, where the stand-in's 15 over the hall floor had it pushed up over the
  shut door onto the roof. Its escape ends there; hanging over the factory, it is
  given the escape again, and it ends that one 15 m over open ground to the
  east. The recording's bot, whose escape point is a random pick, hangs off the
  factory's end by 234.5 s, low over the ground
  ([39-boarding.md](39-boarding.md#against-the-recording--seen)).
- **Mission 02's medusas** climb to them
  ([34-progression.md](34-progression.md#the-medusas--read-and-measured)). Placed
  10 m over the ground, unprovoked, they stand 16 and 15 m over it after 60 s,
  21 and 23 after 120 s, and 35 and 69 after 200 s (2026-12-24, one draw; 25 and
  40, 31 and 48, and 44 and 85 with the planner of before).

**What lets a medusa climb** (*read* 2026-12-15). A hovering medusa plans only
at an anchor (`Control.dll:0x100051c8` tests the current state's anchor bit),
and its hover's anchors are states 0 and 23 of a cycle of 24 states of 166.7 ms,
so one comes round 3.83 s after the last. It leaves the hover only if that
instant finds the velocity the Wizard wrote inside a moving state's box: forward
0.1 to 10, across and up −0.1 to 5.5. The planner tests the control's `+0x1c8`
(`0x100051ef`), which is the body's own velocity, `+0x14` of the body at
`+0x1b4`. ~~The body's step holds it to the live top speed in place, each axis by
itself (`0x100153cb`, `0x100158e7`–`0x100158f2`), 2 across, 13 forward and 2 up
on `a_a_l3.ctl`. So no climb is out of the box, and~~ — *corrected* 2026-12-24: the step
does, after the planner has tested, and the Wizard writes afresh before every test
([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)), so a climb asked at over 5.5 is out of the box. The climb and the forward speed are both in it
while the first segment from rest ramps through 0.1 to 10 m/s. A point 45 to 95 m
up, cut 20 m off across the ground, makes that leg steep and its forward ramp
slow: on C01 M02 the first anchor, 3.83 s into the first walk, finds 1.70 m/s
forward and 4.16 up asked of one medusa and 0.62 and 2.15 of the other, and both leave
their hover (*measured* on openparkan's engine). On a level leg the ramp passes 10 m/s about 2.4 s in, and
a hover whose anchor comes later holds the whole walk, the segments after it
starting from the walk's 13 m/s
([34-progression.md](34-progression.md#the-medusas--read-and-measured)). Once in
a moving anchor with none applying, the planner keeps it there
(`0x1000531a`), and it flies at the velocity held to that box until its walk
stops.

~~**The engine departs from the read for an animal** (a stand-in): an animal's
points keep the walk's own height, at least 15 over the ground under them, on the
player's account of medusas that stay where they hover until provoked, never
flying.~~ — **dropped** 2026-12-15. The recording of Mission 02 shows the medusas
high before the hero's first shot, the farther at least 42 m over the ground under
it from 196 to 199 s, and the targeted one at least 50 m over it at 203.5 s, 229 m
off ([34-progression.md](34-progression.md#the-medusas--read-and-measured)). The
stand-in held them under 15 m: its level legs ramp past the moving boxes before
the hover's anchor comes round. The engine gives an animal the walker's heights,
and plans an animal's walk again where it passes a point more than 10 m off, as
every unit's: the replan tests no Type (`0x1003c80a`–`0x1003c8d5`,
`0x1003f41b`–`0x1003f435`), where `0x10040f52`, the control, compares the Type
with `0x20000000`.

**A walking animal's points** (*read*, *measured*, and a stand-in). The height call is
gated by the place's `+0x14` alone, with no `CanFly` test (`0x1003a726`, `0x1003ac3f`,
`0x1003aefe`), and its 30 to 80 more go to a Type *equal* to `0x20000000` (`0x10040f52`,
a `cmp`), which every one of the 29 animals the missions place carries exactly: 9 birds
and 9 medusas, which fly, and 5 tushkans, 4 small and 2 large lobsters, which walk
(*measured*, all `data.tma` files). So the walker raises a tushkan's or a lobster's points
45 to 95 m too. Only a flyer flies them: the hand-over's `0x3030` zeroes a walker's up axis
before the machine sees it ([above](#how-the-ai-drives-a-machine--read-and-measured)), so no
climb ever reaches the planner's boxes. A walker feels the height through its leg, whose
direction and length are both taken in three dimensions (`0x1003a74b`–`0x1003a7f5`): the
point's velocity is the direction × the walk's speed, so a first leg from the ground to a point
70 m up and 6 m across is all climb, and its time is its length in three dimensions.

*Measured on openparkan's engine*, driven so: C02 M03's tushkan, replanned at 6.3 s as it falls
behind its points, is handed a point whose velocity is 1.6 m/s across of its 18; it stops, backs,
and is in its stand anchor by 8.7 s, where from 10.8 s it stands with 6 to 18 m/s written, since
the run anchor 107 of `a_a_l1.ctl` has no edge in or out of the cost table (all 109 of each
1,000,000) and nothing else applies past its walk anchors' 6 m/s. And on hard *Brute Force*'s
monsters fought it out otherwise, leaving its S-7f with more life than the neutral warbot's rockets
and shells take before they run dry, or than the hero takes on foot after them; that was the engine
of 2026-12-15, whose Wizard sampled a frame ahead (below).

**The heights are not what holds a tushkan** (*measured* 2026-12-15). With every walking
animal's points at the walker's 15, as the stand-in had them, the tushkans stand all the
same, later: over 600 s of each of the 14 campaign missions the install tests play, the measure
of [What a wall does to a walk](#what-a-wall-does-to-a-walk--measured-and-a-stand-in) finds three
units standing with more than 5 m/s written, C02 M03's three tushkans, where with the read's
heights it finds two of them; and over 25 minutes of C02 M03 all three stand, 252, 953 and 391 s,
target 10 from 425 s. The way in is the
same. A walker's leg of one point is timed as though begun at the walk's speed, 2d ÷ (end + v)
([A leg's points](#a-legs-points-and-their-times--read)), so out of a stop the cubic asks up to
twice that speed in its first sixth of a second, which the body holds to the tushkan's 18; and a
plan made again starts its first segment from the velocity of the point the last one ran to
(`Wizard.dll:0x10002d18`, which the clear at `0x10001e70` leaves as it is), 16 to 18 m/s. Once in
its stand anchor with more than 6 m/s written, a tushkan stays there. The lobsters, the same
measure says, do not. ~~What would let a tushkan out is the control's, and not read: whether its
run anchor, or any state, applies at 6 to 18 m/s
([Playing a state](#playing-a-state--read-and-measured)).~~

**Nothing lets it out** (*read* 2026-12-18, and *measured*). The planner runs only at an anchor
(`Control.dll:0x100051c8`). It first asks whether the current anchor still applies
(`0x100051fe`), and the stand anchor, state 0 of `a_a_l1.ctl`, holds forward speed to ±0.6;
then it tries every other state with the anchor bit (`0x1000524c`) whose boxes hold the velocity
and spin (`0x10005275`), each by the cheapest path to it (`0x10005288`), a cost of 1,000,000 or
more being no edge. `a_a_l1.ctl` has 8 anchors of its 109 states: the stand 0, the four walk
anchors 41 to 44, whose boxes hold forward 0.6 to 6 or −6 to −0.6, the two turns on the spot
45 and 46, which hold it to ±0.6, and the run 107, forward 6 to 19 (*measured*). At 6 to 18 m/s
only 107's box applies, and 107 has no edge in or out: every cost from or to it of the other
108 is 1,000,000 or more. So state 0 queues its own cycle (`0x1000531a`) and plays again; its stride is nothing,
so the tushkan stands, until what is written falls under 6. A walk out of a stop has to be caught
between 0.6 and 6 m/s by a stand step that comes round every 250 ms, sampled half a step ahead
([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)); and a walk
planned again starts from its last point's speed, 16 to 18 m/s, never under 6
(`Wizard.dll:0x10002d18`).

*Measured on openparkan's engine*, which samples a step ahead since 2026-12-18: C02 M03's
tushkan, target 11, starts its first walk from its stand at once, its written speed 6.3 m/s
0.33 s in, past 6 before the stand step comes round, and stands from then on with 17.4 to 26 m/s
written, through the 150 s the stands-at-speed measure plays; C02 M02's two stand 149 and 23 s of
theirs. Sampled a frame ahead, as the engine did, the stand step saw the ramp 117 ms earlier and
caught it, and they walked. That the game's tushkans stand so is *derived*; no recording shows one.
A turn on the spot holds a tushkan as the stand does (*measured* 2026-12-23): anchors 45 and 46 keep
forward speed to the same ±0.6, and over twelve draws of the walker's search one of C02 M02's two
is held in state 46 at (769, 1638) on two or three, for 108 to 131 of the 150 s, with 14 to 16 m/s
written.

**A walker's point under a tree stands it** (*measured on openparkan's engine* 2026-12-23, the
read's own consequence; not seen in a recording). The height call answers the top of a tree, a
stone or a building and 100 more (`Behavior.dll:0x100148a5`), and a walker's leg is timed by its
length in three dimensions. On one of those twelve draws a patrol of C02 M02 is sent to (1061.6, 736.5), under a
tree whose top is at 106 m: its point stands at 221 m, 27 m off across the ground and 200 up, so the
leg is timed at 33 s, at most 1.2 m/s of it along the ground, and the warbot stands from 58 to 91 s
and then goes on.

**Against the recording** (*seen*). *The Convoy* (C03 M02, Part 6 of the let's play, the easy
level) starts the hero 141 and 156 m from its two small lobsters, inside their pasture. They come
for him at once: at 1:55 the target panel reads *Animal* at 102 m, by 2:05 one fills the screen,
and through the fight to 3:10 both move, dust at their feet. The engine's two, either way, close
to between 55 and 75 m of an idle hero within 20 s and go on in starts and stops, so the
recording does not tell the read from the stand-in. The tushkans' missions, *Ballen's Crossing*
and *The Lost Key*, are not near any recording's way: Part 3's hero starts 1,300 m from the
tushkans and *The Lost Key* is not in the let's play.

~~**The engine departs from the read here** (a stand-in): a walking animal's points take every
other walker's 15, a flying animal's the read's 45 to 95. It no longer stands for anything about
the tushkans. What raising the points does besides is what keeps it: *Brute Force*'s hard fight
goes so that its install test is won neither by the neutral warbot nor by the hero on foot after
it, and two of the program's three quick-load tests on C03 M02 draw a picture after the load that
differs from the one saved, the difference first met on 2026-12-15 with the lobsters raised and
not established.~~ — **dropped** 2026-12-18.

**The engine does as read** (2026-12-18). The walker raises every point of a unit whose Type is
`0x20000000` and nothing else, walking or flying, 30 and up to 50 more over its 15
(`c02_m03s_tushkans_and_c03_m02s_lobsters_walk_to_points_45_to_95_m_up`: every point the Wizards
of C02 M03's three tushkans and of C03 M02's two small lobsters hold, looked at every half second
over their first minute, stands 45.3 to 94.5 m over the ground the behaviour finds under it; the
large lobster is given no walk in that minute). Neither thing that kept the stand-in comes back
on today's engine, whose Wizard is timed by the state step:

- ***Brute Force*'s fight.** The large lobster, `l_arah`, is one of its three monsters. Raised, and
  played as its install test plays it (*measured* on openparkan's engine, by a test of this round's
  that is not kept), `41_mons` is the last left on all three levels, the lobster gone before
  `41_trans` on easy and hard and within the same ten seconds on medium, and the neutral warbot
  hunts `41_mons` down and the mission is won: on hard the lobster is gone by 108 s,
  `41_trans` by 278 s, and the warbot ends `41_mons` from 80 m. At the stand-in's 15 the hard fight
  ends the same way sooner, the lobster gone by 98 s and `41_trans` by 208 s. The pass-over by
  areal that came after the same day moves the medium hunt
  ([The local path](#the-local-path--read)).
- **The quick loads.** All seven of the program's save tests pass raised, the three quick loads on
  C03 M02 among them, and so do the install's save tests that play C03 M02 on after a load and the
  sweeps of campaigns 2 to 5.

What made either go otherwise on 2026-12-15 is not followed: both were met before the Wizard's dt
was read as a state step, and neither is met since.

### The global path — *read*, and *measured*

**The areal map links only walkable areals** (`ArealMap.dll:0x10023240`,
run at load at `0x1001e657` and again as a static object is added or
removed). An areal whose record's first flag word (`+0x20`,
[08-arealmap.md](08-arealmap.md)) is 0 gets no links at all
(`0x100232ab`). Across each edge, a neighbour whose word is 0 is skipped
(`0x100232f4`). The engine's own strings call such an areal
*Non-Walkable*. So the word is the one command mode tests before it sends a
non-flyer anywhere ([42-selection.md](42-selection.md#a-valid-place--read-and-measured)).

**What the links cost:**

| link | cost | where |
|---|---|---|
| areal to areal across an edge | the distance between the two records' centres, across the ground, + 1 | `0x1002342b` |
| a walkable areal to a building's exit over it, and the exit back to it — two links, made at different times ([below](#who-relinks-a-hall-way--read)) | 1 | `0x1002363f` (in), `0x1000b56f` (out) |
| hall-way vertex to vertex | 3 × the distance + 5; 10 when either vertex has flag 2 | `0x1000a1dd` |
| a vertex with flag 4 to another building's with flag 4, closer than 50 | 0.1 | `0x1000b663`, `0x1000b6bc` |

An exit is a hall-way vertex with flag 1 over a walkable areal. ~~Buildings do
not cut areals: only a tree or a stone (object kind 10) cuts the areals it
stands on.~~ Corrected 2026-12-13: **a building cuts them with its ground ring**
([A building is a static too](#a-building-is-a-static-too--read-and-measured)), as a
tree or a stone does with its box
([below](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)).

**A bridge's halves meet at their flag-4 vertices.** *Measured*: each of the
four half-span `fr_*_brige` hall ways has three or five exits at its landward
end and one vertex with flag 4 toward the joint. On Tut_1 and KM_4 every exit stands on a
walkable areal, and the two halves' flag-4 vertices are 6.96 and 8.24 apart.
So the only link across either canyon runs over the deck.

**The search** (`MWorldGraph`, `Behavior.dll:0x10042c10`):

1. It is A\*, its open list ordered by the cost so far plus the distance from
   a node's centre to the goal's (`0x100431c0`); an areal's centre is its
   record's `+0`..`+8`, at height 0, as the map's load leaves it: a record whose centre lies
   outside its areal has a drawn point written over it
   ([below](#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
2. Each link's new cost is (the cost so far + the link's) × (1 + `rand()` ÷
   32767 × 0.7). The 0.7 is the graph's `+0x38` (`0x1003642b`, `0x10042e0b`).
   The factor compounds along the path.
3. It stops as soon as it reaches the goal (`0x10043011`, "Reached"). It
   fails after taking 2048 nodes off its open list (`0x100207df`).
4. A flag `0x20000` on a link is never crossed; `0x10000` only with `CanFly`
   (`0x10036934`). Links between areals carry `0xffff`.
5. A hall-way vertex also gates the unit by size (`0x10042d08`): flag
   `0x10000000` passes; `0x20000000` passes when the building's property
   `0x201` is at least the unit's `+0x960`; otherwise only a unit whose
   `+0x960` is at most 2.
   Before that it refuses a vertex **on a node that shows its damage** to everyone
   (`0x10042d44`, *read* 2026-12-13): `MHallWay` slot 4 fills the record's `+0x28` from
   the node's stage value, the building's `IAnimation` slot 29 `+8`
   (`ArealMap.dll:0x1000a735`–`0x1000a748`, `AniMesh.dll:0x10005b87`), which is 0 while
   the node is whole
   ([31-packages.md](31-packages.md#the-escape--read)). A unit already there may walk off.
   `+0x960` is the **size class** — T 1, S 2, M 3, L 4 — which the behaviour
   takes from the root component's member name, a unit's third letter and a
   building's fourth ([below](#not-established)), so the gate measures a unit
   against the building it is walking into.

The function names itself: both its bug lines read
*"\*\*\* Bug!!!: MWorldGraph::AddNeighbourToFront()"* (`0x10042d7d`,
`0x10042d84`).

#### The hall-way gates, in the shipped buildings — *read*, and *measured*

**A vertex's gate is its own flag word**, the one the file carries at +0xc of
its 20-byte record. The loader keeps it at the live vertex's `+0x10`
(`ArealMap.dll:0x1000a4fb`–`0x1000a534`, 92 bytes a vertex), and the search
reads it back through `MHallWay` slot 4. *Measured* over the **29 hall ways,
1056 vertices and 1096 links** the install ships, all of them in `fortif.rlb`:

| gate | vertices | where |
|---|---:|---|
| `0x10000000`, any size | 165 | every bridge vertex (9, 9, 9, 10), the mines' and stores' yards, the hangar, the Small Generator, the factories' approaches |
| `0x20000000`, the building's own size | 7 | the three factories alone — `fr_b_plant` 2, `fr_l_plant` 3, `fr_m_plant` 2 |
| neither, size class 2 or less | 884 | everything else |

So the gate says what the capture rule says. **All 21 control pods are
"size 2 or less"** vertices, which is the same bound the capture order puts on
a capturer ([27-ownership.md](27-ownership.md#capture--read)) — the path graph
refuses a medium or large bot the pod a second time. Of the 124 exits (flag
1), 66 are ground-level and 58 are not. The missions place **190 units and
buildings of size class 3 or 4** against 222 of size 1 or 2, so the gate is
shut to nearly half of what is on a map.

**The link flags come from the link's own tail.** The loader builds a 56-byte
link and copies the file's forty bytes — start, end and eight further words —
to its front, the eight as four pairs at `+8`..`+0x24`
(`ArealMap.dll:0x1000a568`–`0x1000a5a0`). The neighbour the search is handed
takes `0x20000` when **both** the link's `+0xc` and `+0x1c` are zero and
`0x10000` when the first is zero and the second is not (`0x1000a274`,
`0x1000a294`, and the same pair for the other direction at `0x1000a2d4`,
`0x1000a2f4`) — so they are the file's tail words 1 and 5.

*Measured*, over all 1096 links: **1078 carry neither, 18 carry `0x10000` and
none carries `0x20000`.** The eighteen sit on the three mines (2 each) and the
three factories (4 each), and are the only links in the shipped game a walker
may not cross; a flyer may, and nothing in the install is shut to everything.
The tail takes three shapes: all −1 on 1034, (−1, 0, −1, 0, −1, −1, −1, −1) on
the eighteen, and a node index with 1 beside it, four times over, on 44. This
page's reader had the tail down as "0xFFFFFFFF throughout"; it is not.

*Not established* beside it: the door list a link opens
(`ArealMap.dll:0x1000b170`, [above](#walking-into-a-building--read-and-measured))
is four dwords at the live link's `+0x28`, which is past the forty bytes the
load copies, so whether the 44 tails above are where it comes from is not read.
The opener takes each of the four that is not −1, asks the building for that
child's class and, on class 12, `CICLS_DOOR`, opens it.

#### Who relinks a hall way — *read*

**A building does, as its own behaviour attaches** (*read* 2026-12-13,
[A building is a static too](#a-building-is-a-static-too--read-and-measured)): it goes
to `OnAddStatic` by its own id, so the areals under its own exits are linked in and
every building's exits are linked out. What follows was read first and had that call
missing; the parts it overturns are struck.

A link between the ground and an exit is two links, one each way, and they are
made in different places at different times (*read* 2026-12-05).

**The way out: `MHallWay` slot 11** (`0x1000b390`; the vtable is `0x10039420`,
installed by `CreateHallWay` at `0x10009749`). It walks the hall way's exit list
(`+0x50`, `+0x48` records of 56 bytes, each naming a vertex of the array at
`+0x28`) and gives each record its links afresh:
- its own vertex (`0x1000b49c`);
- for a vertex with flag 1, **the walkable areal or sub-areal under it**, a
  place of kind 1 or 2 whose areal's word is not 0, at a cost of 1
  (`0x1000b4db`–`0x1000b56f`);
- for a vertex with flag 4, every vertex with flag 4 of every other building,
  closer than 50, at 0.1 (`0x1000b593`–`0x1000b719`);
- for a vertex with flag `0x20000` or `0x40000`, a third pass over the buildings
  that adds no link at all (`0x1000b745`–`0x1000b7df`).

A hall way whose own building answers no id is passed over (`0x1000b3e4`).
**Two sites in the whole install call slot 11**, both in `ArealMap.dll` and
both at the end of the same pass: `OnAddStatic` (`0x10022cae`) and
`OnRemoveStatic` (`0x10023168`). Each takes the game queue's class-3 list,
every building, and runs slot 11 on the hall way of every one that answers
interface `0x303`: no flag or kind of building is chosen among them. So **every
building's exits are linked out to the ground whenever a static is added or taken
away** ([below](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)),
~~and at no other time — not as the map loads, and not as a building is made~~ which a
building's own attaching is.

**The way in: the areal link pass** (`0x10023240`). The only links from the
ground to an exit are made there, as the pass relinks one areal: for every
building in the class-3 list with a hall way and an id, each vertex with flag 1
that resolves to this areal itself (kind 1, logged *"LINK: Areal-Out"*,
`0x10023666`) or to one of its sub-areals (kind 2, *"LINK: SA-Out"*,
`0x10023db5`) gets a link from it at a cost of 1. Those are the module's only
two `LINK:` lines, and the pass has three calls and no pointer kept to it:
- **the map's load**, every areal (`0x1001e657`), inside `CreateSystemArealMap`,
  which the landscape's constructor calls (`Terrain.dll:0x10017369`).
  `iron3d.dll` makes the landscape (`0x100a2322`) before it makes any building
  (`0x100a26c3`, [below](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)),
  so **at load there is no building to link in**;
- **`OnAddStatic` and `OnRemoveStatic`** (`0x10022c70`, `0x1002312a`), on the
  areals the static breaks, their walkable neighbours, one step out
  (`0x10022b1c`–`0x10022ba7`), and the areals under the static's own hall-way
  vertices — the static looked up by its own id (the game queue's slot 11,
  `0x10022bbc`). A tree or a stone has none; **this part is for a building**, whose
  exits stand outside its ring.

**The search runs from the unit's end.** The walker hands it the unit's place
first and the goal second (`Behavior.dll:0x10036865`–`0x1003695a`), it starts
from the first (`0x10020915`–`0x10020986`), and each step takes the links of the
node it is on (`0x10042c80`). So a walk **into** a building needs a link in,
and a walk out a link out.

*Measured* over the 28 missions with a hero to play: 1075 exits, 28 of them off
walkable ground, and 11 of the other 1047 inside a building's ring, so **1036 are linked**.
~~266 of the 1047 exits over walkable areals stand on an areal a placed tree or stone
relinks, and 7 of the missions place none. On Tut_4 the read and the recording disagree:
its one tree relinks the areal under the Large Factory's exit 70 and no other exit's, the
engine's search, given links in only there, finds no way to the pod in 200 of 200 plans, and
the recording's helicopter goes in by exit 67.~~ They agree: exit 67 at (733.1, 1022.2)
is linked in as the factory itself attaches.

**The engine** links every live building's exits both ways, and the flag-4 vertices of
two buildings to each other. A unit's walk is searched over all of them.

**Where a walker may be sent.** `MWalker::SetTarget` first empties the three
queues, and answers 1 only once the global path is found (`0x1003bfdf`).
It then looks up the areal under the goal (system areal map slots 7
and 6). It refuses the goal when there is none, or when the areal's word is 0
and the chassis profile lacks `CanFly` (`0x1003bd5d`). A flyer is not
searched at all on open ground: `SetTarget` copies `CanFly` into walker
`+0x28` (`0x1003bb94`) and queues the goal straight (`0x10036915`). It clears
`+0x28` when either place is on a building (`0x1003bfcc`).

**The waypoints** (`0x10036a80`). Each step from one areal into the next finds
a point on an edge the two share. Where the straight line to the goal crosses
that edge, the point is the crossing. Otherwise it is one of the edge's ends
moved 3 along it (`0x10036cc5`): the one that makes the way through it,
from the last point to the goal, shortest. The line runs from where the walk
stands, which after a step is the point it queued last (below), and the edges
asked are the whole areal's own with the next areal across, whether or not that
areal is broken (`0x10036aeb`). A crossing is taken whatever came before it, and
an end where its way through is shorter than the best so far, which a crossing
counts from itself to the goal alone (`0x10036ba6`–`0x10036c8c`, `0x10036d99`).

**The waypoint is not queued: a point either side of it is** (*read* 2026-12-20,
`0x10036f6f`–`0x10037436`). This page had it queued with the step's first areal.
From a whole areal the step goes on:

1. **The second crossing search** (`0x10036f9e`–`0x10037082`). The way from
   where the walk stands to the waypoint is tested against every other edge of
   the areal, both ends of each included (`0x10022060`). Where it crosses one, the
   walk asks every building in the game queue's class-3 list for its contour,
   variable `0x203`, and whether the way meets one of its edges or has an end
   inside it (`0x100418c0`, the edge test `0x100416b0`, a crossing within both
   segments' boxes). A tree's or a stone's box is not asked. With both, it logs
   *"bCrosBadAreal:0"* and **queues the areal's corners**, from the one nearest
   where the walk stands towards the waypoint's edge, each 1 m in along the unit
   normal of the chord between the corners either side, up to and not including
   the edge's own first corner, so that the way back round queues the edge's other
   end and the way on does not (`0x1003743b`–`0x100377d1`). It goes
   on round, by rising index, where the edges from that corner to the edge's end
   come to less than the other way's sum, and **that sum is two edges**: the one
   behind the nearest corner and the one behind the waypoint's edge, the loop
   stepping straight to the edge's own corner where it should step to the corner
   before (`0x100375a8`, `mov esi, ebp` with `ebp` the edge). So an areal round
   which the honest way back is shorter is walked round the long way.
2. **A point either side** (`0x10037088`–`0x10037436`). The waypoint is moved
   along the edge's left normal, into the areal, by 0.2, 0.4, … while below 2,
   to the first the areal's polygon holds (`0x100214a0`), or to the last tried,
   and queued with the areal's id. Every shipped areal turns counter-clockwise
   (*measured*: all 34,662), so the left of an edge is its own areal. Then the
   waypoint is moved the other way by 0.5, 0.7, … while below 3, to the first
   the next areal's own polygon holds, whether that areal is broken or not, and
   queued with the next areal's id and, for a sub-areal, its index. The walk
   measures the next step from this second point. Both points are queued at
   height 0 and with no rest mark.

From a sub-areal the step is the same in kind (`0x100377d6`–`0x100381ef`,
[below](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)): its
waypoint, the walk round the sub-areal, `0x10041a00`, from where the walk stands to
the waypoint, and the two points, the first from 0.2 while below 2 inside the
sub-areal and the second from 0.2 while below 4 inside the next sub-areal, or the
next areal where that is whole.

**The walk round a sub-areal** (`0x10041a00`, *read* 2026-12-20). It does nothing
for a whole areal (`0x10041a26`). Where the way from its start to its end meets an
edge of the sub-areal (`0x100416b0`) and a building's contour (`0x100418c0`), it
queues the sub-areal's corners from the one nearest the start, the shorter way round
by the edges' lengths both ways, to the corner it is handed, or, handed none, the
one nearest the end, not including it (`0x10041b3f`–`0x10041c92`). Each is pushed in
along the unit normal of the chord between its neighbours by **the last** of −3,
−2.79, … below 6 that leaves it inside the sub-areal's polygon, so as deep as 5.82
m (`0x10041cff`–`0x10041e6b`); failing all, by the first of 100 points drawn about
the corner by `rand()`, each axis moved by ±1 and never within 0.2 of 0, that lies
inside (`0x10041e85`–`0x10041f3d`); failing those, 0.1 in (`0x10041f97`). Each is
queued at height 0 with the sub-areal's ids. Three places ask it: a step out of a
sub-areal, handed the corner at its waypoint's edge (`0x10037e74`); a step onto a
hall way's exit, to the exit's approach (`0x10038511`); and the goal, where its node
is a sub-areal (`0x10038cb1`–`0x10038d15`). The polygon the corners are pushed into
holes nothing: a sub-areal a building lies wholly inside is the areal's own
corners, and a corner may be pushed into the building.

**The engine** does all of this since 2026-12-20 (`Graph::cross`, `round_whole`,
`round_piece`; `a_step_queues_a_point_either_side_of_its_waypoint_and_none_on_the_edge`,
`a_way_that_leaves_a_whole_areal_across_a_building_goes_round_its_corners_the_two_edge_way`,
`a_way_out_of_a_piece_that_meets_a_building_goes_round_the_pieces_corners_pushed_deepest_in`),
its building contours the ones it cuts the areals by. It queued the waypoint itself.
Its `rand()` is not the game's (a stand-in it has for the search's draws), and a
piece's edges are its triangles' ([The local path](#the-local-path--read)).

**Off a non-walkable areal** (`0x1003dde0`). A walker idle on an areal with
word 0 logs "Cannot leave Non-Walkable Areal" (`0x1003e2dc`). It then tries 50
random points in a square about itself, of half-width 30 (`0x1003e2f4`). Each
round adds 3 to the half-width, while it stays under 500 (`0x1003e400`). It takes
the first point on a walkable areal, empties its queues and goes there straight,
not by the search ([Walking out](#walking-out--read)). With none it logs "Warbot
is absolutely in non-walkable". The square doubles its half-width on every try
for an animal, a unit whose slot 14 answers `0x20000000`.

**The areals are not all convex** (*measured*). 10,441 of the 34,662 areals
turn back by more than 0.6° at some corner, many by a right angle. A
straight line between two points of one of them can leave it.

**KM_4's canyon** (*measured*). *The Iron Monster* (C02 M01) has a canyon
across its valley. Its floor under the bridge lies at 18 m, the plateaus
either side at about 50 m. Every areal of the canyon floor and walls has the word 0,
and the plateaus either side have 1. So the walker finds no way down into
it, and none across but over the bridge.

### Dropping the points a unit has passed — *read*

**The shipped game does not run `MWalker::ClearMoverReachedPoint`.** Two routines
keep this book, and a switch picks between them at each of its readers: the static
`0x1005d378`, 1 in the file, which `Behavior.ini`'s `UseWizard` overwrites
(`0x1000349d`). The shipped file says `UseWizard = 1`, so the live routine is
**`0x1003c5c0`**, which asks the Wizard how many points it still holds (slot 4). The
one that names itself in its log line (`0x1003cfd0`, `0x1003d16e`) counts the mover's
points at `MBehaviour` `+0x250` instead, and runs only with the switch off. This page
read the second as though it were the game. Both do steps 1 to 5; only the first does
what follows them. It runs from the unit's takt (`0x10005202`) and first thing in the
walker's own (`0x1003d3d2`).

The trajectory is the list at `+0x11c`, `0x48` bytes a record, `+0x114` records long.

1. **It gives up the place it was holding.** If the walker's `+0x88` is a
   building id rather than −1, it finds that object, asks its hall way
   (interface `0x303`) who holds vertex `+0x8c` (slot 9) and, if that is this
   unit's own id (`MBehaviour` slot 12), sets the vertex free — slot 10 with
   −1 (`0x1003c654`).
2. **Nothing more happens while the Wizard is not behind** — its count at least
   `+0x114` goes straight to the tail (`0x1003c6a0`).
3. Otherwise *n* = `+0x114` − the count records come off the **front** of the
   list. The Wizard keeps the point it is running to at the head of its own list
   until that point's time has passed (`Wizard.dll:0x10002d69`), so these are points
   whose time is up, whether or not the unit got there. Before they go, the last of
   them becomes the walker's own place: its position into `+0x6c`, and the record's
   `+0x28`, `+0x2c`, `+0x30` and `+0x34` into `+0x78`, `+0x7c`, `+0x88` and `+0x8c`
   — so the building and vertex the walker now counts itself at are the last passed
   point's.
4. **Every place the dropped stretch had booked is handed back**, record by
   record, by the same three calls as step 1 on each whose `+0x30` is a
   building id (`0x1003c706`–`0x1003c785`).
5. The list then drops its first *n* (`0x1003c7b1`), and what is left, if
   anything, gives the walker its next point at `+0x90`.

So a unit that walks on does not hold the hall-way places behind it, and a
walker replanned part way along keeps the place it has reached rather than the
one it set out from.

**A point passed too far off plans the walk again** (`0x1003c800`–`0x1003c8a8`).
With points dropped, the walker measures across the ground from the machine to the
place it now counts itself at. The bar is 10; while that place, or the one it held
before, is on a building it is the radius of the unit's sphere (`0x10016050`, from
interface `0x20`), and never less than 2.5 (the float at `0x10059fd0`). Within the bar
it zeroes its counter `+0x2c` (`0x1003cf21`). Past it the counter goes up, and **the
unit's takt, after the task's tick, answers any counter above 0** with
`MWalker::SetTarget` on the goal and speed the walker holds, `+0xb8` and `+0xdc`
(`0x1003f3a0`, `0x1003f41b`–`0x1003f435`). So a unit shoved, held up or left behind by
its own clock more than 10 m from a point due plans its whole way afresh, with fresh
draws of the search's random factor, from where it stands.

**"RESET PATH !!!" is a second, rarer answer** (`0x1003ca34`). The counter reaches 2
only where two calls drop an off point with no `0x1003f3a0` between: one in a walker's own
takt, whose replan comes first and is past, and the next in a unit's takt (*read*
2026-12-13). It empties everything, stops the Wizard, and, for a unit on a building
that is not a bridge (its parent's kind 3, Type other than `0x80001000`), logs *"Teleport
to"* and **puts the unit on its hall way's nearest vertex** of the joint it stands on
(`MHallWay` slot 27, `ArealMap.dll:0x1000be50`, the nearest in three dimensions; the move
at `0x1003ccbb`), with that building and vertex as its place. Then it calls `SetTarget`
and the takt again. The move hangs the unit on **the landscape**: what behaviour `+0x34`
answers at slot 12 is the game queue's root object (`GetQueue`, `0x10005d77`–`0x10005d8a`;
*"No Root object"*, and asked for `IMesh2`, `ISystemArealMap` and `ITerrain` at
`0x10005ddc`–`0x10005e46`).

**With no vertex to go to it takes back the place it had** (*read* 2026-12-24). Before it asks for a
vertex the reset writes the place held before the points just dropped over the last of them
(kept at `0x1003c65c`, written back at `0x1003c9a3`–`0x1003c9ec`), so a unit on the ground, on a bridge
or on a node with no vertex plans again from where it last was, not from a point it never came to.

**The engine** does both as read, with the bar of a unit on a building its node sphere's
radius, and the place taken back since 2026-12-24; it kept the last dropped point's until then. ~~An animal does not plan again, under the stand-in that holds its height~~ — an
animal plans again too, since 2026-12-15, the stand-in dropped
([A flyer's walk points](#a-flyers-walk-points--read-and-measured)).

### A flyer shut out of a pod room — *read*, and *measured*

Mission 04's helicopter may come to stand in the Research Center's corridor at (938.0, 873.2) or
(945.5, 857.2), against the outside of the pod room's wall, counted at the pod's vertex 0 with a capture
in hand. *Measured* on openparkan's engine, it is still there 120 s on, within a few centimetres;
from (946.7, 867.1), inside, it has the building in 3.8 s, and from vertex 12, by the door, in 6.2.
**Every step that keeps it there is the game's** (*read* 2026-12-24):

1. **It counts itself inside by the clock.** A place is taken from the last point whose time is up,
   whether or not the unit got there
   ([Dropping the points](#dropping-the-points-a-unit-has-passed--read)), so one held up in the corridor
   is counted at vertex 0.
2. **From there the way to the pod is one straight line.** A search whose start is its goal answers that
   one node (`Behavior.dll:0x10020934`–`0x10020956`), the walk from index 1 finds none after it
   (`0x100369b3`), and the goal alone is queued. A leg from a vertex to itself passes over the tests
   of the link and of the door (`0x1003fedc` → `0x100403eb`). The corridor's vertices 2 to 12 ring the
   pod about 19 m out, so the line meets the wall square, and the push that keeps the flyer out
   leaves it nothing to slide along.
3. **The reset wants two points off with no plan between, and gets one.** Each `SetTarget` zeroes the
   count (`0x1003bc29`, `0x1003f435`), and both of the takts end in one: the capture's own, as it finds its
   walker idle, or the walker's, on a count above 0 (`0x1003f3a0`). The leg's other point is the turn
   on the spot, which stands where the flyer does and is never off.
4. **Nothing else looks.** The walk out of a hole wants a place on no building (`0x1003de51`). A capture
   has no limit of time (`0x1003036b`), and asks nothing of where its unit stands. The unit's
   takt gives the escape only to one with no order.

What would free it comes from outside: another order, a hit it answers, a building that turns.
**The reset does work where it is reached**, the control: with the points of the walk before left in its
hands, the helicopter at the same place is put on vertex 8 after 0.6 s. It is rare: sent
on Search and capture it came to stand there in 2 runs of 150, and in none of 150 with its opening
escape as read, which does not establish a difference (Fisher's exact test, p 0.50); with the lean it does
in 1 of 150. No recording has been seen to show one.

### How a unit's place comes onto a building — *read*

**The search sets out from the place the walker counts itself at.** `SetTarget`
builds the start of its search from the unit's position, the areal under it, and the
walker's `+0x88` and `+0x8c` (`0x1003bfae`–`0x1003bfc0`). With a building id there the
start is a node of kind 6, that vertex (`0x100422d0`), whatever the position says.

Those two words change in the dropper's step 3, from the last point passed, and in the
teleport above. So **a unit's place comes onto a building by the Wizard passing a point
the search put on it**, or by being teleported there. Standing on a building's floor is
not it: a unit that has walked up a ramp of its own accord counts itself on the areals.
That no third writer exists was read in the walker's own routines, not swept for: a sweep
for `+0x88` over `Behavior.dll` finds other objects' fields beside it.

**The first node gives no point** (the walk from index 1, `0x100369b3`). A unit planned
again part way along a hall way goes from where it stands to the next vertex and never
back to the one it counts itself at.

**The engine** does this: each place a search gives carries its building and vertex, and the
last one passed is the unit's place.

### How a walk joins a hall way — *read*, and *measured*

**There is no join: one search runs over both.** A place on a building is a node of
kind 6, its building and vertex (`0x100422d0`), so `MakeInsideDest`'s place ends the
same A\* that crosses the areals. The kinds of a node's low nibble, read where a node
maps to a graph record (`0x10043220`) and where a point resolves
(`ArealMap.dll:0x10024110`):

| kind | what | a node of the search |
|---:|---|---|
| 1 | a whole areal | yes (the areal map's slot `0xc4`) |
| 2 | a sub-areal of a broken one | yes |
| 3 | a hall way's exit, by its place in the exit list | yes (the hall way's slot `0x58`) |
| 6 | a hall way's vertex | yes |
| 8, 9, 10 | a broken areal's ground in no sub-areal; a hole; an inflated contour | **no** |

An areal holds an exit of kind 3 at a cost of 1 (`ArealMap.dll:0x10023666`), and the
search goes on from there. **So the exit a capturer takes is the search's**: the first to
generate the goal, under the search's early stop (`0x10043011`), its random factor and a
hall way that costs three times its length and five. Nothing weighs the exits against
each other, and two walks to one pod may come in by different doors.

**The waypoints** (the step from an areal or sub-areal to kind 3, `0x100381f4`):

1. It finds the exit's vertex, and the first entry of kind 6 in that vertex's link list
   (`0x1003833a`), a list in the file's link order, whatever the link's flags
   (`ArealMap.dll:0x1000a348`).
2. **Its approach is 3 beyond the exit, on the line from that vertex**: the exit + 3 × the
   unit vector from the vertex to the exit, in three dimensions (`0x10038381`–`0x10038490`).
3. It routes to the approach across the areal: from a sub-areal, round the sub-areal's
   corners where the way meets a building's contour (`0x10041a00`, through `0x100416b0` and
   `0x100418c0`, [The global path](#the-global-path--read-and-measured)); from a whole areal,
   straight, the local path taking the leg.
4. It queues the approach twice, the second carrying the building and vertex. A place with
   a building goes to the hall-way trajectory (`0x1003a4ff` → `0x1003fde0`, *"TrajectoryInBuilding"*),
   which takes its position from the vertex itself (`0x1003fe6a`), so the unit then walks
   to the exit.

From there a step between vertices of one building queues the next vertex; a step off an
exit onto an areal queues the exit's own position with the areal's ids, no approach
(`0x100385c0`–`0x10038722`); a step between two buildings' vertices queues the far one
(`0x10038a4f`). A step that fits none logs *"Code is under contruction..."* and the
search's answer fails (`0x10038771`).

**Mission 04's helicopter**, measured on the engine's search as read, from the factory's
corner vertex 9 to its pod over 1000 plans, the buildings' rings cut out: 969 come in by exit 67,
26 by the exit beside it at (732, 1023), and 5 by the one at (823, 959). The recording's goes by exit
67, at (733.1, 1022.2) ([31-packages.md](31-packages.md#against-the-recording--seen)).

**A flyer hovers at its corner** (*read*). Its walk to a corner of the outer ring builds a
place of word `+0x14` 0 (`0x10001981`), so the corner's point stands at the ground under it
+ 15 ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)); nothing on that
walk sends it lower. The recording does not say otherwise and cannot: from 118 s to 150 s it
shows the commander's map and the unit panel, whose page reads *"Max. speed: 51 kph"* and whose
picture does not show the helicopter (*seen*), and the next thing on screen is the hero's
cockpit. So the touch-down half closes by the read alone. A flyer's search needs a walkable
areal to start from, which is what the corner's filter gives it: the ring keeps only vertices
on walkable areals. The engine stood it at the ground + 15 already.

**A flyer against the walls outside the hall way** is a walker: `SetTarget` clears `+0x28`
when either place is on a building (`0x1003bfcc`), so its points are the search's, across the
areals to the approach, raised since all of them are places of word 0, and nothing about them
knows the building is there. An areal's own edges are all that turn a leg, and the leg to
exit 67 skirts the factory's west side because the search's areals run there.

**An upper-storey exit is kept from a walker by its links, not its height** (*read*, and
*measured* 2026-12-13). Nothing in the search weighs how far an exit stands over the ground
under it. Of the 1075 exits the missions place, 43 stand more than 10 m up. 41 are mines' and
factories', and without the links only a flyer may cross each of those is a vertex by itself, or on
a piece of the hall way with no pod and no dock. The other two are the generator's on the
training Mission 02, 12 m over ground that is not walkable, so no areal links to them.

**The engine** does this: `Graph::route` and `route_into` are the one search over the areals
and every building's hall way.

### What a wall does to a walk — *measured*, and a stand-in

**The premise of this section fell on 2026-12-13.** A building's ring is a hole of the areals
([A building is a static too](#a-building-is-a-static-too--read-and-measured)), so no way runs
across one, and a walker goes round it by the search. The engine's way round the ground contour,
which no read step did, is gone with it. What was measured of the engine without the ring is kept
below.

**Planning again does not get a walker off a wall.** ~~A building cuts no areal, so~~ Without the
ring the search's
way may run straight across one, with waypoints under its roof. A walker that meets the wall
falls behind its points, passes one more than 10 off, and plans again
([above](#dropping-the-points-a-unit-has-passed--read)), from the same areal to the same goal:
the same way, into the same wall. In a corner of the walls the pushes cancel and it stands, its
velocity written at full speed. *Measured* on C02 M03: the factory's second warbot, `23_swhl1`,
target 51, is held at (797.7, 1355.1) on the factory's own sloped faces from 80 s to the end at
150 s, velocity 13 to 15 m/s, planning again every 5 s or so, and its points run on through the
hall at (763, 1342) and (762, 1329). What let such a unit off before the walker planned again
is, *inferred* and not tried apart, the clock: the Wizard's points ran on past the wall, and its pull
swung with them.

**How many** (*measured*). Over the 14 campaign missions the install tests play, 150 s each at
30 Hz with the hero idle, the units alive and driven by the AI that are told more than 5 m/s for
20 s together and stay under 1 m:

| engine | standing | which |
|---|---:|---|
| before the walker planned again | 2 | C02 M01's target 4 at 178 m/s and C04 M02's 33 at 235 m/s, written velocities far past any moving state, as the medusas' are ([Not established](#not-established)) |
| planning again, no way round | 6 | those on C02 M01; four walkers against a building (C01 M03's 12, C01 M04's 11 for 147 s, C02 M03's 51, C02 M04's 10); C01 M03's flyer 7 |
| with the way round | 3 | C02 M01's 4; C01 M03's flyer 7; and one walker, C02 M04's 10, for 90 s |
| with the ring and the points timed as read (2026-12-13) | 3 | C02 M01's flying animal 4, at (541, 228), 30 s; C02 M02's walking animals 19 and 20, at (651, 1568) and (648, 1563), 22 and 33 s; all on the migrate task |
| with the walker's heights and replan for an animal (2026-12-15) | 0 | |

So it is general to a walker on a way across a building, not to one unit on one map. A count that
leaves out nothing shows 14 on the middle row: a destroyed unit's walker is no longer run and keeps
its last figures, and those are not standing. The flyer is a different thing: its patrol's point
(1429, 559) lies in the soft zone of [the map's edge](#the-map-edge--read), the push holds it at
x 1418, 11 from the point, and it plans again, as read, until the patrol's own loop timer moves it
on (*inferred* for the push, from the figures; the plan is measured). That is left as it is. C02 M04's
walker stands in a notch of building 5's steep faces, 4 m up its skirt at (1022, 1139), told 16 m/s
at a corner of the contour no wall the search for one can see lies in the way of; what pushes it back
there is not established, and the way round does not free it. With no way round it stands 30 s and
gets off when its patrol moves on, so this one is a shade worse for the stand-in.

**Counted again 2026-12-15: none.** The three of 2026-12-13 were all animals on the migrate task,
and what freed them was the engine's account of an animal's walk, changed that day
([A flyer's walk points](#a-flyers-walk-points--read-and-measured)). Put that account back in
place, an animal's points at the walk's own height and at least 15 over the ground, and no plan
made again from a point passed far off, and the same 150 s finds the same three: C02 M01's bird 4
at (540.8, 227.8) for 31 s, written 170 m/s, and C02 M02's tushkans 19 and 20 at (650.7, 1568.1)
and (648.0, 1562.8), 22 and 24 s. With the walker's heights, a walking animal's at the stand-in's
15, and its replan for every unit, which tests no Type (`0x1003c80a`–`0x1003c8d5`), it finds none
on any of the 14, and none after the heading curve was sampled as read either
([The heading curve](#the-heading-curve--read)). C02 M04's walker 10 and C01 M03's flyer 7 stay
free. Over 600 s rather than 150 the measure finds C02 M03's three tushkans, and nothing
else: what holds a tushkan is its own
([A walking animal's points](#a-flyers-walk-points--read-and-measured)). Whether the game's would
hold the three of 2026-12-13 does not arise: they stood under an account of the walker that was
the engine's, not the read's.

### Walking out — *read*

A walker has two walks that are not the search's. Each comes from `0x1003dde0`, which the
unit's takt runs either side of its task's tick (`0x1000520e`, `0x1000523a`), and only with
its three queues empty, on no building (`+0x88` −1) and walking out of nothing yet (`+0x164`
clear); a shutdown skips it (`0x1003de10`, order 19). The takt runs it only for a unit able to
move, whose live top speed is over 0.5 and over its floor (`0x100051b0`–`0x100051d8`).

- **Off a non-walkable areal** ("Cannot leave Non-Walkable Areal", `0x1003e2dc`), not for a
  flyer, which has the escape instead (below). The point is above ([The global path](#the-global-path--read-and-measured)); an
  animal, a unit whose slot 14 answers `0x20000000`, doubles the square before every try. The
  walker does not search for it: it queues the place twice and builds the trajectory itself
  (`0x1003e7d5`–`0x1003e80b`), **straight at 12 m/s, 20 for an animal** (`0x1003e7c1`,
  `0x1003e7b5`), whatever the unit's own speed.
- **Out of a hole** ("Leave Obstacle !!!!!!!!", `0x1003e81d`): a place of kind 9 or 10. From
  the contour's corner nearest the unit, **5 along the sum of the outward unit normals of its
  two edges** (`0x1003e9a2`–`0x1003ea92`), 7.1 m at a right angle, queued the same way
  (`0x1003f0c0`) at **7 m/s** (`0x1003f37a`).

Either sets `+0x164`, and **what is asked meanwhile waits**: `SetTarget` keeps the goal and
sets `+0x54` (`0x1003bb99`), and the dropper's tail hands it back once the queues have run dry
(`0x1003cf5f`).

**A flyer leaves both** (*read* 2026-12-13). The walk out of a hole has no `CanFly` test
(`0x1003de8d`). Idle over an areal whose word is 0, with no order or a stop, it is given order
20, the escape, at the head of its list (`0x1003e15e`–`0x1003e252`); an animal never is, being
made with the order to migrate (`0x100088f0`). *Seen* in Mission 04: the helicopter is placed
at (477.9, 530.6), over areal 355, whose word is 0, and stands *[no order]* at about
(508, 492), on walkable ground, at 86 s, before the player has given it any.

A flyer has one more of its own (`0x1003eacb`). Idle under task 0 or 1 and standing on a building,
it takes the first of 20 random points on a walkable areal at 70 m to a bound of 100, the bound
5 more each round up to 700, and goes there at 12, its point 50 up from where it is. The engine
has its own escape off a building and not this walk.

**A goal in a hole.** A place of kind 8, 9 or 10 maps to no node (`0x10043220` answers 0), and
the search refuses a null start or end before anything else (`0x1002091c`, `0x1002092c`). So
`SetTarget`, which tests only the areal's word, ends up answering 0, and a walk into a tree's or
a stone's box is refused as one over a canyon is. *"Finish is inside ObstacleContour"*
(`0x10039337`) guards a state the search has already ruled out. A unit standing in one fails its
search the same way, and walks out once idle.

**When the search fails** `SetTarget` has already emptied the three queues and set `+0xb4`, and
answers 0 (`0x1003c0a7`). The walker's next takt stops the Wizard: the machine's own position +
half its velocity, at rest, a second on (`0x1003d31e`, `0x1003d7f0`). What follows is the task's:
a go fails its order (*"Target is unreachable... Fail GoOrder"*, `0x1002b631`), the capture lands
first ([31-packages.md](31-packages.md#the-capture-tick-by-tick--read-measured-and-seen)), and so on. The
walker does not retry. **The engine** stops the machine the same way once a walk it held is
refused, and its tasks go on as they did: no task but those that test a place first hears of it.

### A tree or a stone cuts the areals it stands on — *read*, and *measured*

**Which objects** (*read*, and *measured*). The system areal map's slot 3
(`ArealMap.dll:0x1001f660`) hears of every child the landscape gains, loses or
moves: the landscape's child handler (`Terrain.dll:0x1001f150`) hands it the
object and the event before anything else (`0x1001f178`), 2 as the child is
added, 3 as it is removed, 0 and 1 around a move. Slot 3 keeps an object of
kind 10, a tree or a stone (`0x1001f68e`), and asks one thing more:
- **The gate is the module's own `GetSystemArealMap`** (`0x1001f697` →
  `0x10014580`, the export). It takes the game queue's first class-1 object,
  the landscape (`World3D.dll!GetQueue`, slot 12, `0x100079d0`), and asks it
  for interface `0x302`, which the landscape answers with the map its
  constructor made (`Terrain.dll:0x1001a2a2`, filled at `0x10017394`, where the
  constructor panics *"Unable to obtain ISystemArealMap interface"* without
  it). Nothing else writes that field. So the gate shuts out nothing once the
  landscape is in the game; the answer is not even used.
- **An add files the object by its id** (`IGameObject` slot 9) and does
  nothing for one already filed; a new one is logged *"static N Attached"* and
  goes to `OnAddStatic` (slot 44, `0x10022580`). A remove finds it, logs
  *"Detached"* and goes to `OnRemoveStatic` (slot 45, `0x10022d80`)
  (`0x1001f6c0`–`0x1001f960`). Event 1, after a move, takes the add's path and
  so re-files nothing, and event 0 is passed over.

**Every tree and stone a mission places reaches it.** `iron3d.dll`'s mission
load makes the landscape first, class 1 with no parent (`0x100a2322`), and from
the same routine (`0x100a26c3` → `0x100a3ea0`) the mission's records sorted by
kind: the buildings, then every record of kind 2 and of kind 3 as class 10 from
`objects.rlb` with the landscape for its parent (`0x100a4334`, `0x100a43e4`),
then the units. `AddNewObjectToGame` hands each to that parent's slot 4
(`World3D.dll:0x10008473`), which is the event 2. The agent of a `STAT` record
answers kind 10 (`AniMesh.dll:0x100031c5`, its slot 11 at `0x10002fd0`).
*Measured*: the 29 missions place **401** trees and stones, 303 of kind 2 and
98 of kind 3, of 71 models, and **every one** names a `STAT` record. No size,
flag or margin keeps one out. The routine makes the scenery only when its
second argument is set (`0x100a427d`), which its caller takes from the game's
`+0xe7` (`0x100a1fb4`), the byte
[34-progression.md](34-progression.md#the-parameter-blocks-modes--read) calls
the session's server and the game's constructor sets to 1
(`iron3d.dll:0x1005c531`); a network client's scenery is not followed here.
**The engine** cuts a footprint for each of the 401.

**Its footprint** (`0x1000f660`). The object's interface `0x18` answers slot
10 with mode 2. A mesh (`AniMesh.dll:0x10014620`) gives the 8 corners of its
header's box, each through its world matrix, and the areal map keeps the
first 4. *Measured*: on all 68 meshes of `static.rlb` those 4 are the box's
bottom face, (lo, lo), (hi, lo), (hi, hi), (lo, hi), counter-clockwise. So
the footprint is the model's whole box across the ground, turned and scaled
as it is placed: a tree's canopy, not its trunk. Height plays no part. Some
boxes are huge: `s_tree_0_87`'s is 92 × 113 m, `s_stn_0_13`'s 64 × 139 m.

**Which areals** (`0x10022580`). A walkable areal is broken when its box
overlaps the footprint's and its polygon meets it (`0x10018150`: a corner of
either inside the other, or two edges crossing). Each broken areal is built
again (`0x10011900`). It, its walkable neighbours and the areals under
hall-way vertices are then linked again (`0x10023240`). An areal left with
no static is made whole (`0x10007920`).

**Divide** (`MBrokenAreal::Divide`, `0x10010b10`) runs once per static,
starting from the whole areal:

1. The footprint joins the areal's holes. One inside a hole becomes that
   hole; one crossing a hole becomes their union. *Measured* over the 28 missions
   with a hero, 90 pairs of the 564 footprints meet on a walkable areal they both
   break, on 106 areals, in 53 runs. The engine has made each run one hole for the
   local path since 2026-12-20, the outer contour of their union traced from a
   corner outside the other and turning at each crossing of their edges
   (`footprints_that_meet_on_an_areal_are_one_hole_the_outer_contour_of_their_union`);
   it kept them two.
2. A sub-areal the footprint crosses is replaced by what is left of it
   outside the footprint, traced as one or more polygons (`0x1000fe00`). An
   edge along the footprint gets no neighbour. The tracer names itself in its two
   panics, *"GenerateSubAreal(): Logical Error"* (`0x100100ea`, `0x1001024e`), and
   steps round the two contours through trees of their points, its other panics
   being *MTree::FindPrev* and *FindNext* errors (`0x1001032a`, `0x100103fc`). ~~Which
   points a traced polygon keeps, and so where its vertices' average falls, is not
   read (2026-12-15).~~ **It keeps every point it passes** (*read* 2026-12-18,
   [below](#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
   A sub-areal the footprint lies
   wholly inside is kept whole, the footprint a hole in it. So **a stone in
   the middle of an areal leaves the links as they were**. A sub-areal inside
   the footprint is dropped.
3. On a crossing, the footprint's contour with each corner moved 1.5 out is
   kept (`0x10013190`). It only classifies points.

The footprint lies in no sub-areal, so it is not walkable.

**Links.** A broken areal gets no links of its own. A sub-areal's edge links
only where it lies on one of the areal's own edges. It links to the walkable
areal across, or, if that areal is broken, to its sub-areal whose edge ends
match within 2.0 (*read* 2026-12-20: each end against the other's opposite end,
`0x10023a99`–`0x10023af6`, the sub-areal's edge listed against the areal's at
`+0x70`). **A whole areal links to a broken neighbour only across an edge that
holds one sub-areal** (*read* 2026-12-20, `0x100232fd`–`0x10023357`): it looks the
twin edge up in the broken areal's table of edges (`+0x78`, 20 bytes an edge), and
where that edge's count of sub-areal edges is not 1, a footprint having cut it in
two, it logs *"!!! Logical Error: Non-BrokenAreal's edge … is equal to BrokenEdge
of BrokenAreal …"* and links nothing across it. The sub-areals either side still
link to it, so the edge is crossed out of the broken areal and not into it. A
whole areal with two edges on one neighbour links to it once
(`0x1002335f`–`0x100233b9`). A footprint that cuts an edge in two straddles it, so
it breaks the areal on the near side as well: *measured* over the 28 missions with a
hero, none of the 2400 edges from a whole walkable areal onto a broken one holds other
than one run outside the footprints, where a footprint across an edge between two
squares gives that edge two (`footprints_that_meet_on_an_areal_are_one_hole_the_outer_contour_of_their_union`,
the control). **The engine** shuts such an edge as read, and otherwise links a piece to
the pieces its triangles touch across the areal's edges (a stand-in,
[The local path](#the-local-path--read)). The cost is the distance between the centres across the
ground + 1 (`0x10017660`, which reads x and y alone), and a
sub-areal's centre is its vertices' average. A point on a broken areal
resolves to its sub-areal, else to a hole, else to an inflated contour
(`0x10024110`).

##### Which points a sub-areal keeps, and where its centre falls — *read*, and *measured*

*Read* 2026-12-18. `Divide` hands `GenerateSubAreal()` the sub-areal S it cuts, with S's
points at its `+0x5c` and the neighbour across each of its edges at `+0x70`, the footprint P,
and for each contour one tree per edge of the points where the two cross, filled by
`0x1000f880`: a crossing strictly inside both edges, or at an end by a rule on the two
directions' cross product, so that a crossing at a corner is counted once (`0x1000fa02`–
`0x1000fad4`), and two edges in line logged *"Lines are parallel... warning"*. From an
unvisited crossing (`0x100111e6`–`0x10011308`), on S or on P by the sign of the two edges'
cross product (`0x10011413`–`0x10011458`), the tracer (`0x1000fe00`):

- **on S, walks forward**: pushes the crossing it stands on, with the neighbour across S's edge
  there, and marks it visited (`0x10010045`–`0x10010104`); goes on to the next crossing on that
  edge, or past the edge's end, pushing the corner there with the next edge's neighbour, to the
  first crossing of a later edge (`0x1001010a`–`0x10010212`); marks that one visited and steps
  across to P at its twin (`0x10010214`–`0x10010295`);
- **on P, walks back**: pushes the crossing with no neighbour, −1 (`0x1000fe4b`–`0x1000fedd`),
  and goes to the crossing before it on that edge, or past the edge's start, pushing P's corner
  there with −1, to the last crossing of an earlier edge (`0x1000fedd`–`0x1000fff9`); then
  steps across to S at its twin (`0x1000fffb`–`0x10010040`);
- and stops on coming back to the crossing it began at (`0x10010299`–`0x100102ad`), logging
  *"GenerateSubAreal(): Logical Error"* on meeting a visited crossing again.

So a traced sub-areal is the polygon of S − P with every point the walk passes: each crossing
once, S's corners outside P, and P's corners inside S, in order, and nothing dropped, merged or
added. A sub-areal reset to the whole areal takes the areal's own corners (`0x10022acd`–
`0x10022adb` → `0x10025b10`), so a broken areal left in one piece, a stone wholly inside it, is
a sub-areal of the areal's corners.

**Its centre is those points' mean, unless that falls outside it** (`0x100134d0`, at the end of
the rebuild, `0x10011b10`; and the same code again at the end of every link pass over the broken
areal, `0x10023eaf`–`0x100240f9`). The rebuild first sets each point's height from the
landscape, its slot 8 asked at the point's x and y (`0x10011b70`), and the centre is the mean of
the points in x, y **and z**. Where the
mean lies outside the sub-areal's outline (the crossing test `0x10017b90`, the holes not asked),
the centre is the first of up to 100 points drawn by the module's own `rand()` (`0x1002e4b2`,
from 1, also stepped by its timers, its migration areals and every link pass) uniformly over the
square 30 m about the mean, `mean + 30 − r ÷ 32767 × 60` on each axis, that lies inside; failing
those, of up to 200 over the square 100 m about it; failing all 300, the mean (`0x100135c6`–
`0x10013712`). The height stays the mean's. A whole areal's centre is its record's, at height 0
(`0x1001eab0`), and the record's centre lies within 0.07 m of its corners' mean on all 34662
areals (*measured*, 2 cm at the median and 1 mm or less on only 65). The estimate measures in
three dimensions (`Behavior.dll:0x100431eb`–`0x1004320d`), so it sees a sub-areal at its ground's
height and a whole areal at 0; the links' cost does not.

**Nothing seeds the draws, and the map's load takes the first of them** (*read* 2026-12-20). The
module's `rand()` keeps its state at `0x1003ffcc`, 1 in the file, and its own two instructions
are the state's only references (`0x1002e4b2`, `0x1002e4c2`): no `srand` is linked in, and none of
the module's imports is one. The control is the same search in the five other modules that link a
`rand()`: `Terrain.dll` and `iron3d.dll` each have a third reference, a store from their
`srand` (`0x1008e986`, `0x100b47ca`), and `World3D.dll`, `ai.dll` and `Behavior.dll`, like this
module, none. `ArealMap.dll` is a static import of `iron3d.dll`, which `iron_3d.exe` loads once as
it starts (`0x401080`) and frees only as it ends (`0x401328`), so the state is 1 as the game
starts and runs on through every mission of the run. **The first draws are the map's load's**: as
it reads each areal (`0x1001e2cb`), the load tests the record's centre against the areal's own
outline (`0x1001e30a`, the crossing test `0x10017b90`) and, where it lies outside, draws exactly
as for a sub-areal, 100 points over the 30 m square and 200 over the 100 m one, and writes the
first inside over the record's centre (`0x1001e39b`); failing all 300 it leaves the record's
(`0x1001e317`–`0x1001e44b`). The link pass the load ends with (`0x1001e657`) draws only in its
pass over a broken areal's sub-areals (`0x10023eaf`–`0x100240f9`), of which there are none yet.
*Measured*, over the 33 maps: **the record's centre lies outside its areal on 1029 of the 34,662, 274 of them
walkable**, and 18 slivers, 4 of them walkable, take none of the draws
(`every_areal_whose_record_centre_lies_outside_it_is_measured_from_a_point_drawn_inside`). So a
whole areal's centre, which the links' cost and the estimate read, is the drawn point on those
1011, and the first mission of a run cuts its first static with the state where its 1029 areals'
draws left it. What a later mission starts from is the earlier missions' draws, their timers'
(`0x1002d530`, `0x1002d570`), their migration areals' (`0x1002227f`) and a pick at `0x1000bdfb`,
which the engine does not follow.

*Measured on openparkan's engine*, which cuts the footprints into the areals' triangles and now
traces each piece's outline back to these points, over the 28 missions with a hero: 1589
sub-areals, 1041 of them an areal left in one piece; the mean of **228** lies outside its piece,
and of those one sliver of 74 m² took none of the 300 draws from 1, and takes one since the draws
follow the load's (2026-12-20). Of the 1041 left in one piece, the
centre stands a median 12.0 m from the record's, 37.7 m at the ninetieth percentile and 114 m at
most, where a stone wholly inside would move it 0.07 m at most (`a_broken_areals_pieces_are_measured_from_the_corners_the_game_traces_them_by`).

**The engine** (2026-12-18) measures a piece of a broken areal as this: the mean of its outline's
corners, a corner of the areal or of a footprint or a point where a footprint's edge crosses the
areal's or another footprint's, the points where a footprint's edge was cut into the areal's own
triangles left out, and where the mean falls outside it, the first point drawn as above. It drew
the areal's record centre while the areal was one piece and its triangles' centre of area once it
fell apart. ~~The draws are the module's `rand()` from 1 at each cutting of the map, a stand-in for a
state the game steps elsewhere too.~~ Since 2026-12-20 a whole areal's centre is the one the load
leaves, drawn from 1 areal by areal as above, and each cutting draws on from where the load left
the state, as a run's first mission's first cutting does: a stand-in still for the order the game
cuts its statics in and for every later mission of a run. A corner's height is the areal's own,
not the landscape's.
On Mission 03 this shortens the transport's walks from 401.7 and 403.1 m to 397.8 and 397.1 m and
its round from 87.6 to 86.5 s ([23-economy.md](23-economy.md#a-transports-round--read-and-seen)).
With the local path run as read and a whole areal's centre the load's (2026-12-20) they are 401.3
and 400.2 m and the round 87.8 s, and the transport still stands nowhere short of the storage's
exit.

**Waypoints from a sub-areal** (`Behavior.dll:0x100377d6`). The edges asked are the
sub-areal's whose neighbour entry names the next node's areal and, where the next node
is a sub-areal, its index too (`0x10037935`–`0x1003794d`).
Where the line to the goal crosses the edge, the point is the crossing. Otherwise it
is an end moved 0.2 × the edge's length in, and an edge whose fifth is under 0.05 m
gives none (`0x10037b17`–`0x10037b2c`). ~~A second point is pushed into the next
node, 0.2 at a time up to 2.~~ *Read* 2026-12-20 (`0x10037dea`–`0x100381ef`): the
waypoint is not queued. The walk round the sub-areal goes first, from where the walk
stands to the waypoint; then a point 0.2, 0.4, … while below 2 into the sub-areal's
own polygon, with its ids; then one 0.2, 0.4, … while below 4 into the next
sub-areal's polygon, or the next areal's where that is whole, with the next node's
ids, from which the next step measures
([The global path](#the-global-path--read-and-measured)).

#### A building is a static too — *read*, and *measured*

`OnAddStatic` has a second caller, which this page did not have (*read* 2026-12-13): **a
building's own behaviour**, with the building's id.

- **As it attaches.** The behaviour's second handler of `GMSG_INTERNAL_INIT`
  (`Behavior.dll:0x10005e60`, slot 63 of `0x10059250`, called at `0x10005a78`), for a logic id
  with the top bit (`0x10006002`–`0x10006014`), runs its hall way's slot 21, logs
  *"CreateGraph()[…]: Attached Time"* and calls the system areal map's **slot 44**
  (`0x10006069`–`0x10006078`).
- **As its construction sphere runs** (`0x10006220`, the call at `0x10006243`): at each phase
  that writes its contour, and at the end (`0x10031355`, `0x10031386`, `0x10031759`,
  `0x1003178e`, `0x10031a91`).

The search that found both was for calls through slots 44 and 45 (`+0xb0`, `+0xb4`) in every
shipped DLL: the two above, and `ArealMap.dll:0x1001f960` and `0x1001f7b0`, the tree's and the
stone's, which were known. Four more calls at those offsets in `Behavior.dll` are through the
behaviour's own table.

**Its footprint is its contour.** `0x1000f660` has a branch for class 3 that asks the building's
variable `0x203` (`0x1000f728`–`0x1000f75c`): the `.bas` outer ring standing, eight points about
the construction sphere while its phase writes 2, or none
([31-packages.md](31-packages.md#the-plan-slot-15-0x100306f0--read)). So **the ground under a
building is a hole of the areals**: a walk goes round it, one to a point inside it is refused, and a
unit idle inside it walks out.

**Its exits are outside it.** *Measured* on the 42 building designs the missions place: an exit lies 2.7
to 31.6 m outside its own ring, but for `mplant01`'s 67, 9.2 inside, the main teleport's 4 and 10,
on the ring, and `e_ruin`'s 8, 7.1 inside.

**A building destroyed leaves its hole, for good** (*read* 2026-12-15). Only a building's own
behaviour takes its ring off, and only while it stands:

- **Filing a static takes it off first.** `OnAddStatic` opens as `OnRemoveStatic` does: it
  goes over every areal, looks the id up in the broken areal's tree of static ids (at the record's
  `+4`, its nodes at `+0x14` and its keys at `+0x28`), marks it gone and lists the areal
  (`ArealMap.dll:0x100225ee`–`0x100226a6`; `OnRemoveStatic`'s at `0x10022deb`–`0x10022eaf`). Only
  then does it ask for the contour (`0x100226c3` → `0x1000f660`), and with none it goes straight on to
  the areals it listed (`0x100226ca`, `0x100226d5` → `0x10022a3a`). So a building that files itself
  with no contour takes its own hole off.
- **Each listed areal is built again from the statics still filed on it**: made whole with none
  left (`0x10007920`), else each one looked up by its id in the game queue (slot 11, `0x10011994`),
  asked for its contour (`0x1000f780`) and cut in (`0x100119ec`). An id the queue no longer
  answers gives nothing (`0x1000f788`). The three routines have the two statics' routines for
  their only callers.
- **A building's contour is one state word.** Its behaviour answers variable `0x203`
  (`Behavior.dll:0x1000a611`) from its `+0x968`: 1 the `.bas` outer ring, 2 the octagon, anything
  else none (`0x1000a764`). The word has ten writers: the constructor's 1 (`0x1000397f` →
  `0x10003a1f`), and nine in the construction sphere's show (*"ShowUpgrade: Started"*,
  `0x100312de`): 1 at `0x100310bb`, `0x10031177`, `0x10031646` and `0x10031a7e`, 2 at
  `0x10031342` and `0x10031746`, and 0 at `0x10031377` and `0x1003177b`, each phase's followed by
  the slot-50 call that files the building again. So **what takes a ring off is a phase of the
  building's own construction sphere**, and the show's end puts it back.
- **A death touches none of it.** The death path stops for a building before the death time and
  message `0x15` (`Control.dll:0x100110ab`,
  [26-damage.md](26-damage.md#hit-points--read-and-measured)), so its shell stays in the queue
  under its id. The behaviour's killed branch (`Behavior.dll:0x10004d65`–`0x10004df4`) sets flag
  `0x1000`, which ends every later takt at once (`0x10004d54`), empties the walker, and empties
  its order list through `0x10017c20`, which calls the behaviour's **own** slot 45
  (`0x10005560`) — not the areal map's. `+0x968` stays 1, and no string in any module names a
  ruin, a wreck or debris.

So a destroyed building's ring stays cut, and when a later static breaks one of the same areals
the rebuild asks the shell, gets its ring, and cuts the same hole again. The search: every call
through `+0xb0` and `+0xb4` (slots 44 and 45) in every module, a pointer loaded into a register
first counted too, returns the four on the areal map — the tree's and the stone's
(`ArealMap.dll:0x1001f960`, `0x1001f7b0`) and the building's two filings (`Behavior.dll:0x10006078`,
`0x10006243`) — and none other: `Behavior.dll:0x1000580d`, `0x1000585f`, `0x10017c0e` and
`0x10017c4d` are on the behaviour's own table, and `Behavior.dll:0x10043515`, `iron3d.dll:0x100cd2e5`
and `Terrain.dll:0x10053d63` on tables of functions. Its control is the building's filing
itself, which it finds; and the same sweep at `+0xc8` in `Behavior.dll` returns the show's five
calls of slot 50 and one call on another object (`0x10043117`). *Inferred*, not followed: a
building killed while its sphere runs keeps the contour that phase left, since its takt, and the
show with it, stops.

**The engine** cuts each live building's contour, cuts them all again when one changes, and keeps
a destroyed building's as it was last filed, as the game does.

#### The local path — *read*

The generator (`0x10038e00`, from the takt at `0x1003d719`) takes the head of the
global queue as its finish, and the place the last leg ended as its start. Its outline
is the sub-areal's polygon or the whole areal's, and its obstacles every hole of a broken
areal (`0x10039002`–`0x10039089`); an unbroken areal gives it none, and a leg across one
that is not convex still has the outline to turn by. It logs a start or a finish inside
an obstacle contour (`0x10039365`, `0x10039337`).

1. **Each pass** tests the line from start to finish against the outline and every
   obstacle (`0x100223b0`, which counts crossings and logs an odd count as an error) and
   keeps the nearest crossing. A flyer takes no contours (walker `+0x28`, `0x10039156`).
   *Read* 2026-12-20: a contour is hit only where the line crosses it **twice or more**
   (`0x1003921f`, `0x100393cd`), so a line that ends inside an obstacle does not hit it. The
   crossing test (`0x10022060`) takes both ends of the line and of each edge inclusively and
   passes over an edge within 10⁻⁶ of parallel; it hands back the first crossing along the
   line and its edge, the last and its edge (`0x100224ca`–`0x10022520`). The outline is tested
   first and taken whatever its distance; an obstacle replaces it only where its first
   crossing lies strictly nearer the start (`0x1003941a`–`0x10039426`).
2. **A clear line** queues the finish locally, moves the start to it, and takes the
   global finish again (`0x100394cb`–`0x10039571`).
3. **A hit** chooses a way about that contour by which run is shorter
   (`0x10022650` for the outline, `0x10022540` for an obstacle), and walks its corners
   in that sense from the crossing until the corner where the line from the start no
   longer falls inside (`0x10039652`–`0x10039716`). An obstacle's run (*read*
   2026-12-15) is a length: from a point to the corner it starts at, along the
   contour's edges corner by corner, one way or the other round it, to the corner it
   ends at, and on to a second point (`0x10022540`–`0x10022636`); a corner out of the
   contour's range gives 0. ~~The outline's (`0x10022650`) is longer and is
   not read.~~ The outline's (`0x10022650`, *read* 2026-12-18) is **an angle, not a
   length**: seen from the point it is handed, it sums the signed angle each edge
   subtends, corner by corner one way or the other from the corner it starts at to
   the one it ends at, and then the angle from that corner to a second point
   (`0x100226a7`–`0x100228c4`). Each angle is the arc-cosine of the two directions'
   normalised product (`0x1004cfd0`), π where it is −1 or less, 0 where it is 1 or
   more or either direction is shorter than 10⁻⁶, signed by `0x10021270`; a corner out
   of the outline's range gives 0 (`0x1002265e`–`0x10022682`). The generator runs it
   both ways (`0x1003959a`, `0x100395c6`) and keeps the way whose sum is the smaller
   in size (`0x100395cb`–`0x100395f9`). So about its outline the generator goes the way
   that sweeps the smaller angle about that point, and about an obstacle the shorter way.
   *Read* 2026-12-20, in full:
   - **What the runs are handed.** The point is the first crossing; the second point the
     last. Back round the contour runs from the first crossing's edge's own corner to the
     corner after the last crossing's edge; on round it, from the corner after the first
     crossing's edge to the last crossing's edge's own corner (`0x10039576`–`0x1003963e`,
     an edge k running from corner k to k + 1). The outline's sum has a third term the
     2026-12-18 reading left out: before the corners, the angle from the second point to
     the first corner (`0x100227c4`–`0x100228c0`), so it is the winding of the loop the
     second point, the corners and the second point again make about the first. The
     outline goes on round where that sum is no larger in size than back round's
     (`0x100395fb`, `test ah, 0x41`), an obstacle only where its length is strictly the
     shorter (`0x10039649`, `test ah, 5`).
   - **Where the corners stop.** Going back, from the first crossing's edge's own corner,
     and going on, from the corner after it, the walk steps to the next corner while the
     start lies on the side of the edge it steps along that the contour faces: (c − s) ×
     (c − c₋₁) for a corner c reached going back, (c − s) × (c₊₁ − c) going on, times +1
     for an obstacle and −1 for the outline, below 0 (`0x10039652`–`0x10039716`,
     `0x10039976`–`0x10039a44`). So it stops at the corner past which the start sees no
     more of an obstacle, or round which an outline's notch opens; and at most once round.
4. **The new finish stands off that corner by the sum of the unit normals of its two
   edges** (`0x100397b4`–`0x1003986c`), √2 at a right angle, less on a shallow corner:
   each edge made a unit across the ground (`0x10021150`, z set to 0) and turned to its
   right for an obstacle, to its left for the outline, so out of a counter-clockwise
   obstacle and into the outline. ~~It is logged, not moved, if that falls out of the outline
   or into an obstacle (`0x100398d3`, `0x10039910`).~~ **Where that point falls out of the
   outline or into an obstacle, the generator walks the contour instead** (*read*
   2026-12-20). The log clears a flag (`0x100398de`, `0x1003991c`), and with it clear
   (`0x10039944`) it queues the first crossing (`0x10039a49`–`0x10039ac1`); then the
   contour's corners, each pushed off by its two edges' normals as above; then the last
   crossing (`0x10039fdf`–`0x1003a044`); and starts again 1 mm past the last crossing, on
   from the first (`0x1003a047`–`0x1003a0ea`, "Hardly generated vNowStart"), making for the
   global finish. **The corners walked are not the way it chose, as read.** Going on, they
   are those from the corner after the first crossing's edge up to, and not including, the
   last crossing's edge's own corner (`0x10039ad6`–`0x10039d5a`); going back, from the last
   crossing's edge's own corner down to, and not including, the corner after the first
   crossing's edge (`0x10039d5f`–`0x10039fd9`). Of the corners the way on passes between the
   two crossings, the walk on queues all but the last and the walk back all but the first, in
   reverse; neither queues the corners of the way back. Across a square from one side to the
   opposite, the way on passing two corners, either walk queues one of them.
5. It ends when the start is within 3 of the global finish across the ground
   (`0x1003a1f0`), and after 100 passes logs *"Infinite Cycle detected in LocalPath
   generator"* and queues the finish straight (`0x1003a27f`), **taking back what it queued
   in the meantime** (*read* 2026-12-20): the local queue's slot 5 drops everything past
   the count it held as the generator began, `[esp+0x16c]` (`0x1003a3bd`–`0x1003a3d5`).

**Which place it passes over** (*read* 2026-12-18). The takt runs the generator only when the
leg cutter (`0x1003a480`) finds nothing left in the local queue (`0x1003d6b7`–`0x1003d719`). It
hands it, for its start, the trajectory's last record with the areal the areal map finds under it
(slot `0xc0`, `0x1003d540`–`0x1003d63f`); the finish is the global queue's head, `+0xf4`, copied
whole (`0x10038e38`–`0x10038ea1`), its areal in `+0xc`.

- **A place a clan mate holds** (*read* 2026-12-20). The generator's first test, before any
  other (`0x10038ea8`; and `0x1003a418` for a hall-way head), asks `0x10040f90` whether any of the
  global queue's next two places, or of the run of hall-way places after them, is a hall-way
  vertex (`MHallWay` slot 9) held by another unit, and with one returns having cut nothing
  (`0x1003a453`). It passes over a holder of another clan (`0x1004106a`), and a holder of the
  walker's own clan only where the walker's head task is type `0x14`, the escape
  (`0x10041086`–`0x10041089`): every other walker waits for it. The places are held as a run
  only from a hall-way head (`LockNextPath`, `0x100410c0`, called at `0x1003a423`), and handed back
  as the dropper passes them ([Dropping the points a unit has passed](#dropping-the-points-a-unit-has-passed--read)).
  So a walker on open ground two places short of a building another of its clan is booked into
  runs out its points and stands until the run is free. A booking is exclusive: `LockNextPath`
  books only a vertex no other unit holds, and logs *"\*\*\* MWalker::LockNextPath(): Logical
  error"* for one another holds (`0x10041152`–`0x1004117d`). **What gives a booking back** (*read*
  2026-12-20): the dropper, the place the walker held and each place of the stretch it drops
  (`0x1003c654`, `0x1003c706`–`0x1003c785`), and `0x100411e0`, which frees every vertex the walker
  holds itself, its own place and the first four places of the global queue, of the local queue
  and of the trajectory with the run of hall-way places after each (slot 10 with −1 where slot 9
  answers its own id), and which `MWalker::SetTarget` (`0x1003bc5d`), the place written outright
  (`0x1003c4e6`), the walker's clears (`0x1003c57e`, `0x1003dc99`, which a death runs) and the
  dropper's plans made again (`0x1003c8d5`, `0x1003ceb2`) all call; `MWalker::UnLockOne`
  (`0x10041520`) gives back one, the walker's own place, at the dropper's tail. ~~**The engine**
  does not (a stand-in)~~ **The engine** does this since the second 2026-12-20 pass: each unit's
  walk keeps the vertices it holds, booked from a hall-way head where no other unit holds them and
  given back as passed and whenever its walk is set afresh, and every walker but an escaping one
  waits for its clan mate's (`a_walker_books_the_run_from_a_hall_way_head_and_gives_each_vertex_back_as_it_passes_it`,
  `a_walker_waits_for_its_clan_mates_vertex_among_its_next_two_places_but_not_its_local_points`).
  It took a vertex as held by any trail with it ahead and waited for an escape alone; put in as
  read on that account the rule held C02 M01's two wingmen off the bridge each for the other. Now
  the second waits 22 s on the first's run and both cross, the two never waiting at once
  (`c02_m01s_wingmen_follow_the_hero_over_the_bridge_and_keep_out_of_the_canyon`): the first books
  the run as it comes onto the deck at about 28 s and holds the second half's last two vertices,
  (27, 1) and (27, 0), from 41.5 s until its Wizard's clock passes them at 49.5 and 50.0 s, and the
  second sets off from the bridge's foot at about 52 s.

  **Where it waits** (*measured on openparkan's engine*, 2026-12-20). Every shipped mission played
  150 s with no input, a unit counted as waiting while a live clan mate holds a vertex of its run,
  an escaping one not: three units in two missions wait, all warbots on patrol crossing a bridge
  behind a patrol mate. On C02 M03, unit 17 stands 14.6 s at (1311, 1053) while unit 49 crosses the
  bridge of buildings 22 and 23, and unit 48 waits 6.2 s at the foot of 24 and 25 while unit 5 is on
  it, walking out the points it had; on C03 M01, unit 26 stands 17.8 s at (613, 1371) while unit 24
  crosses the bridge of buildings 0 and 1. No other mission waits in those 150 s. So the change moves
  C02 M01's wingmen and these patrols; with a player's orders it can move any two of one clan sent
  over one bridge or through one building's hall way within a run of each other: transports at one
  mine or storage, units out of one factory, a squad sent through a pod or a gate.
- **A head or a start on a hall way** goes to the hall-way leg (`0x10038ebf`, `0x10038ece`).
- **A walker's head in another areal than the start's** is queued locally as it is, with no
  outline and no test of distance (`0x10038ed7`–`0x10038f3c`, walker `+0x28` clear).
- **Otherwise**, a walker's head in the start's areal and any head of a flyer's, the first test
  is the 3 m one (`0x100390a3`–`0x100390fd`): within 3 m of the start across the ground, the
  head is dropped from the global queue and nothing is queued for it (`0x1003a207`–`0x1003a23f`).
  Its rest mark, `+0x18`, goes onto the last local place, which here is none, the local queue
  being empty; only the same test after a clear line (`0x1003a1f0`), on the head that follows the
  one just queued, hands the mark on.
- **What areal a head carries.** A waypoint's is the search's node at the step, `[esp+0x64]`
  (`0x100371c4`); an exit's approach and the exit are one record queued twice, with the rest mark
  and one areal, `[esp+0x2c]` at the step (`0x100384f1`, `0x1003852b`, `0x10038570`). ~~Which of a
  step's two areals each of those is, is not read.~~ **The step's first** (*read* 2026-12-18): the
  areal the walk is in on its way there. The path's loop keeps the node it comes from, its type
  word and its id, handed on at the loop's end from the node it stepped to (`0x10038ae7`–
  `0x10038af9`, read at the top as `eax` and `edi`), and reads the next from the path's record,
  `+0x10` and `+0x14` (`0x100369cd`–`0x100369e4`). A step between two areals stores the first's id
  in `[esp+0x64]` when its node type is one of 1, 2, 4, 5, 8, 9 and 10, and −1 else, and the
  second's in `[esp+0x68]` (`0x100369fd`–`0x10036a5d`); the waypoint takes the first into its
  `+0xc` (`0x100371a0`–`0x100371c4`). A step onto a hall-way exit, type 3, stores the first's id the same
  way at `[esp+0x10]` (`0x100381fe`–`0x1003822c`), which is the `[esp+0x2c]` the approach is
  queued with, read under the 28 bytes pushed for the call (`0x10038497`–`0x100384a8`). ~~The goal
  is queued as the caller's record (`0x10038d1a`), with whatever areal the task gave it, which is
  not read;~~ **The goal carries the areal under itself** (*read* 2026-12-18). The record queued at
  `0x10038d1a` is the walker's own goal, `+0xb8` (`[esp+0x78]`, made at `0x100367d4`–`0x100367eb`),
  and its `+0xc`, the walker's `+0xc4`, is written by `MWalker::SetTarget` and `AppendTarget` from
  the areal map's slot `0xc0` asked of the goal point itself: the areal's id for a node type of 1,
  2, 4, 5, 8, 9 or 10, else −1 (`0x1003bd8a`–`0x1003bdd7`, `0x1003c215`–`0x1003c259`), and its
  `+0x10` the sub-areal's index for a type of 2 or 5, else −1 (`0x1003bdd3`–`0x1003bdf3`,
  `0x1003c275`). The task's own record is copied in with its `+0xc` first and then overwritten;
  the walk helper every task walks through hands −1 there anyway (`0x10001960`). ~~A goal in a
  sub-areal has a point queued before it (`0x10038cb1`–`0x10038d15`).~~ Before a goal in a
  sub-areal the walk goes round the sub-areal's corners where the way to it meets a building's
  contour (`0x10038cb1`–`0x10038d15`, the walk round, `0x10041a00`), and not at all for a walk
  whose walker `+0x28` is set (`0x10038b16`).

So a walker passes over a waypoint or an approach within 3 m where the areal map finds the last
leg's end in the areal the walk was in on its way there, and walks a short leg to one where it
finds it in the next. The goal is passed over so near only where the areal map finds the last
leg's end in the goal's own areal. The engine does so since 2026-12-18, and ~~a flyer~~ a walk given
straight (below) passes over any so near
(`a_walker_passes_over_a_place_within_three_metres_in_the_areal_it_carries_and_a_straight_walk_any`); ~~it
passes over the walk's last place within 3 m whatever its areal, as before (a stand-in, the
goal's areal not read)~~ and since the same day its goal carries the areal under it, so a walker
walks a short leg to a goal within 3 m in another areal than its last leg's end.

**So the generator runs on every leg inside one areal, and never across an edge** (*read*
2026-12-20). A step queues no point on the edge it crosses but one either side of it, each with the
areal it was moved into, and a point the areal's polygon holds by 0.2 m and more
([The global path](#the-global-path--read-and-measured)). The leg to the first starts in the areal
it carries, and the generator runs; the hop to the second starts in the areal before, and goes as it
is; the leg from the second starts in the areal it carries again. Neither end of a leg the generator
takes lies on its outline, so the crossings it counts at a line's ends are none. Only a scan that
finds no point inside within its run, 1.8 m into the areal left or 2.9 m (3.8 m from a sub-areal)
into the next, leaves a point outside, and the hop or the leg after it then goes straight. And the
flag every test of a flyer asks is walker `+0x28`, not `CanFly` (`0x10038ed7`, `0x10039156`,
`0x10038b16`), which `SetTarget` clears wherever the search runs (`0x1003bfcc`): **a flyer whose walk
was searched is a walker to the local path**, its contours taken and its places passed over as a
walker's, and only one given straight, from open ground to open ground, has them all passed over
within 3 m. The leg cutter's 20 m cuts are the chassis profile's `CanFly` (`0x1003a5e5`).

*Measured on openparkan's engine*, played as *Brute Force*'s install test plays it on the medium
level: with the pass-over the neutral warbot's hunt of `41_mons` from 150 m takes 2.6 to 6.2
thousand of its life a round and its guns run dry after the 26th round with 182,499 of 245,462
left, from 80 m 176,273; before it the same hunt took about 4.7 thousand a round and one blow in
the 16th took the last 172,074. Easy and hard are won either way. So the medium win rested on
that blow, and the pass-over changes the fight's course enough to lose it.

**The size of the unit plays no part**: the routine's only calls on the behaviour are for
the areal map, and no read of `+0x960`, of a radius or of a sphere stands in it. A big unit
rounds a corner the same 1.4 m off as a small one, and the collision pass answers for the
rest. What it takes for a corner is the footprint's, which is a tree's whole box, so
the trunk stands well inside.

**The engine** (2026-12-20) runs the generator as read before each place of a walker's walk on
the ground (`parkan_sim::local`), in place of the walk through the piece's triangles pulled
straight it ran before: inside the outline the game traces the piece by, round every footprint
that meets the areal, or inside the whole areal's polygon with none
(`the_outline_is_rounded_at_the_corner_of_its_notch_pushed_in`,
`an_obstacle_is_rounded_by_its_shorter_side_off_each_corner_the_start_sees_past`,
`a_corner_pushed_into_another_obstacle_has_the_contour_walked_from_crossing_to_crossing`).
~~Three things stand in. **A crossing at the line's own ends is not counted** [...]. **A start on
the edge of the place's areal runs it too**, where the game runs it only for a start the areal map
finds in that areal (`0x10038edc`) [...].~~ Since the second 2026-12-20 pass it runs it only where
the areal map finds the leg's start in the place's areal, counts a crossing at a line's ends as the
game does (`a_crossing_at_the_lines_own_ends_is_counted`), and queues each step's two points, so
neither stand-in is left; and a flyer whose walk it searches walks the local path as a walker
(`a_walker_passes_over_a_place_within_three_metres_in_the_areal_it_carries_and_a_straight_walk_any`),
where it walked none; and footprints that meet on an areal are one obstacle, the outer contour of
their union, as the game keeps them, where they were two. One thing stands in still: **the pieces
are the triangles that hang together**, so a piece links to every piece its triangles touch across
the areal's edges, and a piece's edges, which a step's waypoint lies on, are its triangles' edges,
where the game's are its traced outline's.

A walker whose place is in a hole or an inflated contour logs "Leave Obstacle !!!!!!!!"
and fetches that contour to walk out of ([Walking out](#walking-out--read)).

***Ballen's Crossing*'s central stone** (*measured*). On C02 M02,
`s_stone_07` stands at (1026, 1031). Its box, 68.6 × 56.3 m, reaches off to
the south-west over ground the areal map leaves walkable. The laser walker's
patrol runs past it.

## Not established

- ~~What frees a flyer beside a pod room's wall.~~ — **read** 2026-12-24: nothing of its own does, and
  the game's can stand there as the engine's does
  ([A flyer shut out of a pod room](#a-flyer-shut-out-of-a-pod-room--read-and-measured)). Not seen in
  a recording.
- ~~What holds the monster of C04 Mission 02 back on its raids.~~ — **read**, the last of it
  2026-12-27. The planner tests the velocity the Wizard asks for before the step holds it to what the
  machine can do, and a big flyer asked down or on at more than its fast anchor's box stays in its
  slow ones, at 4 and 5 m/s, at the start of a leg
  ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen));
  its lean turns part of each climb and dive into speed ahead, and holds the first raid's
  other 3 to 12 s
  ([The lean steers](#the-lean-steers-a-driven-machine--read-measured-and-seen)); and its points stand over a
  scaled stone at the model's own size, so it does not dive past `s_stone_12`
  ([Finding the ground](#finding-the-ground--read)). The bunker falls at 154.8 s at the median and the
  recording's at 155.8, and the second raid's first leg takes 25.8 at the median of draws from 21.7 to
  40.2, and the recording's 24.0.
- ~~What keeps a walker standing on a building's floor upright under a low
  ceiling ([above](#collision-between-objects--read), "A low ceiling and a
  walker on the floor under it"): where the frame is drawn among the move, the
  collision pass, the ground contact and the push, or what keeps the pair from
  pushing. Which message runs the collision object's sphere refresh
  (`Control.dll:0x1001fec0`, case 0 of the switch at `0x1001f548`) is not read
  either.~~ — **read** 2026-10-01, in the part that mattered: nothing keeps the
  pair from pushing, and what it pushes out is not the agent's sphere but the
  unit's **node sphere**, held to 7.5 on a robot, which the collision object
  keeps in a second record and message 1 refreshes
  ([Collision between objects](#collision-between-objects--read)). Where the walker
  stands the warehouse's ceiling does not reach that sphere
  ([Walking into a building](#walking-into-a-building--read-and-measured)).
  ~~Still open: where the frame is drawn among the move, the collision pass, the
  ground contact and the push. A stand-in draws the body where the contact last
  held it.~~ — **read** 2026-10-31: after all four, and the order is the move, the
  pass, whose last act is the push, and then the contact, so a down push on a
  building is lifted back before the frame is drawn. The engine had the picture
  right, and the push's place in the frame was written up wrongly here
  ([Collision between objects](#collision-between-objects--read), "Where the frame
  is drawn").
- ~~How the velocity integrator's pull toward *command × top speed*, with the
  command left at 0, combines with a velocity the Wizard writes every frame.~~ — **read**
  2026-12-13: it does not. A standing written velocity skips the integrator, and only the
  clamp to the live top speed on each axis is left
  ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)). ~~Whether the
  Wizard's spin, held to ±1, is a rate or a fraction (a key sends +0.7)~~ —
  **read** for the spin integrator: the spin triple is a fraction, and a step
  turns the hull by spin × the live turn rate × dt (`0x10014b56`,
  [30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)).
  ~~That the Wizard writes the same triple is not traced.~~ It does, `+0x1d4`, with
  the angle over dt × the live turn rate
  ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)).
  ~~The slope brake, at least, is read to pass a written velocity over, body `+0x1a8`; what does the
  holding when it does is not established~~ — **measured** 2026-10-31: the areals
  do, 85 of 21700 walkable land faces lying past the cone against 75804 of 150291
  others, and the engine no longer brakes a driven machine
  ([Ground and slope](#ground-and-slope--read)).
  ~~Whether the game's hull turns past the heading the Wizard asks for: the spin is
  the angle over the frame's dt × the rate, and a step turns the hull by it × the rate ×
  the step's dt, so by the angle × step ÷ frame.~~ — **read** 2026-12-18: the Wizard's
  dt is no frame. Property 101 is the control's `+0xf0` (`Control.dll:0x1000e1d4`), the
  length of the state step it last began (`0x100058ae`), so a step as long as the last
  turns the hull by the angle, and past it only by the angle × (this step ÷ the last − 1)
  where a step outlasts the one before; and `+0x1d4`, which the planner tests, is that
  fraction, never a rate. The engine had the turn by the angle right and the dt wrong;
  it now samples a step ahead and turns by the spin × the rate × the step, and its
  planner still tests a rate, a stand-in
  ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured)).
- ~~The areal search (`MGraph`: algorithm, costs, and what the land answers for
  `0x303`)~~ — **read**
  ([The global path](#the-global-path--read-and-measured)), and how a tree or a
  stone cuts the areals it stands on
  ([read](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)).
  ~~How the local path goes round its obstacle contours, and whether it widens
  them by the unit's size~~ — **read** 2026-10-31: round the nearest contour the
  line hits, by the shorter way about it, past each corner by the sum of its two
  edges' unit normals, √2 at a right angle; it reads nothing of the unit
  ([The local path](#the-local-path--read)). The engine walks an areal's triangles
  pulled straight, a stand-in, and keeps √2 off a corner where it kept the unit's
  radius. ~~Which areal the goal carries into the local path's 3 m test~~ — **read**
  2026-12-18: the one under the goal itself, which `MWalker::SetTarget` and `AppendTarget` ask the
  areal map for (`Behavior.dll:0x1003bd8a`–`0x1003bdd7`); the engine's goal carries it now
  ([Which place it passes over](#the-local-path--read)). ~~Still open: the contour walk itself,
  which the engine does not follow.~~ **Read** 2026-12-20 and in the engine: a contour is hit
  where the line crosses it twice or more, the corners walked stop where the start sees the next
  edge from the contour's own side, and where the corner pushed off falls out of the outline or
  into an obstacle the generator queues the first crossing, the corners between, as read not
  those of the way it chose, and the last crossing, and starts 1 mm past it; after 100 passes it
  takes back what it queued ([The local path](#the-local-path--read)). ~~Left: which legs it runs
  on, the gate being the areal map's answer for a start on the edge two areals share, and what
  the global path queues about that edge besides the waypoint (`0x10037dea`–`0x100381d5`,
  `0x10036f6f` on), read in part.~~ **Read** 2026-12-20 and in the engine: every leg inside one
  areal and none across an edge. A step queues no point on the edge it crosses, only the waypoint
  moved 0.2 m and more back into the areal it leaves and 0.5 m (0.2 from a sub-areal) and more on
  into the next, each with the areal it lies in (`0x100370b0`–`0x10037433`,
  `0x10037ea9`–`0x100381ec`); before them, where the way to the waypoint leaves a whole areal and
  meets a building's contour, the areal's corners 1 m in, the way round chosen by a sum that
  measures two edges the other way (`0x1003743b`–`0x100377d1`, "bCrosBadAreal"), and, out of a
  sub-areal, onto an exit and to a goal on one, its corners pushed in as deep as 5.82 m where the
  way meets a building (`0x10041a00`). So no leg the generator takes starts or ends on its outline,
  and a crossing at a line's own ends, which it counts, does not arise. A flyer whose walk is
  searched is a walker to the generator, whose tests are walker `+0x28`, cleared wherever the
  search runs (`0x1003bfcc`) ([The global path](#the-global-path--read-and-measured),
  [The local path](#the-local-path--read)). The pieces of a broken areal are read too: overlapping
  footprints are one hole, the outer contour of their union, which the engine now keeps (90 pairs
  on 106 areals of the 28 missions), and a whole areal links to a broken one only across an edge
  that holds one sub-areal (`ArealMap.dll:0x10023316`), which no shipped edge fails; the engine
  still makes the pieces of the triangles that hang together, a stand-in, and the line is closed.
  ~~Which vertices the sub-areal tracer (`ArealMap.dll:0x1000fe00`)
  keeps, and so where a sub-areal's centre falls~~ — **read** 2026-12-18: every point its walk
  passes, forward along the sub-areal and back along the footprint, each crossing once; and the
  centre is their mean in three dimensions, or the first of up to 300 points drawn about it that
  lies inside where the mean does not, as the engine now measures a piece of a broken areal
  ([Which points a sub-areal keeps](#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
  ~~How a walker in a hole walks out of it, and what it does with a goal in
  one~~ — **read**: from the nearest corner, 5 along the two edges' outward normals
  at 7 m/s, once idle; a goal in one is no node of the search, which fails
  ([Walking out](#walking-out--read)). ~~A box for a mesh of several parts~~ —
  **measured**: none arises, all 401 trees and stones the 29 missions place, of
  71 kinds, being one part; the box is the one mesh's header box
  (`AniMesh.dll:0x10014620`). ~~Whether every scenery object reaches the areal map's
  slot 3: `CLandscape`'s `+4` interface calls it with each object,
  2 to add and 3 to remove
  ([11-effects.md](11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)),
  and slot 3 itself keeps out only what is not of kind 10 and what a gate on its
  own global refuses (`ArealMap.dll:0x1001f697` → `0x10014580`), which is not read.~~
  — **read** 2026-12-05, and **measured**: the gate is the module's own export
  `GetSystemArealMap`, the landscape's interface `0x302`, which refuses nothing
  once the landscape is in the game; the mission load makes every record of kind
  2 and 3 as class 10 with the landscape for its parent, so all 401 trees and
  stones go to `OnAddStatic`, and the engine cuts all 401
  ([A tree or a stone cuts the areals it stands on](#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)).
  ~~Whether the search measures a sub-areal from its centre~~ — **read**: the estimate
  (`0x100431c0`, through `0x100430d0`) asks the areal map's slot `0xc8`
  (`ArealMap.dll:0x1001ea60`) for a node's centre, a whole areal's the record's and a
  sub-areal's by its own index, its vertices' average, above; ~~the engine measures a piece
  from the record while its areal is one piece and from its triangles' centre once cut
  apart, a stand-in~~ — since 2026-12-18 it measures every piece of a broken areal as the game
  does
  ([Which points a sub-areal keeps](#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
  ~~How the walker drops the points a
  unit has passed (`MWalker::ClearMoverReachedPoint`, `0x1003cfd0`)~~ — **read**,
  and that routine is the branch `UseWizard = 1` does not take: `0x1003c5c0` does
  it, and plans the walk again from a point passed more than 10 m off
  ([below](#dropping-the-points-a-unit-has-passed--read)). ~~How the walker goes to the point
  it finds off a non-walkable areal~~ — **read**: straight, no search, at 12 m/s,
  20 for an animal ([Walking out](#walking-out--read)). ~~What it does when its
  search fails~~ — **read**: nothing of its own, the queues already empty and the
  Wizard stopped; the task decides
  ([Walking out](#walking-out--read)). ~~How a unit's place comes to be on a
  building's map object and which vertex the search starts from~~ — **read**: by
  the Wizard passing a point the search put there or by the teleport, and the
  search starts from that vertex, giving it no point
  ([How a unit's place comes onto a building](#how-a-units-place-comes-onto-a-building--read)).
  ~~How a walk to a door gets past the building's own walls~~ — **read** 2026-12-13: the
  building's ring is cut out of the areals, so the search goes round it to the exit, which
  stands outside it
  ([A building is a static too](#a-building-is-a-static-too--read-and-measured)). ~~Who calls
  `MHallWay` slot 11 (`0x1000b390`, which links a building's exits)~~ —
  **read**: `OnAddStatic` and `OnRemoveStatic` alone, on every building
  ([Who relinks a hall way](#who-relinks-a-hall-way--read)); and it links them
  only **out**: the links **in** are the areal link pass's, which a building's own
  `OnAddStatic` runs on the areals under its exits; ~~what a
  vertex's size gate reads from the unit (`+0x960`) and its record (`+0x28`),
  what the link flags `0x10000` and `0x20000` mean~~ — **read**, and
  **measured**: the unit's size class against the vertex's own flag word, and
  the link's tail words 1 and 5
  ([The hall-way gates](#the-hall-way-gates-in-the-shipped-buildings--read-and-measured));
  ~~the Wizard's heading curve (`0x10003d80`)~~ — **read**: the tangent at
  t + dt of a second cubic from the machine to the point, leaving along the
  hull's forward axis and arriving along the point's heading, its velocity; with
  flag bit 0 a straight blend of the two
  ([The heading curve](#the-heading-curve--read)); ~~the engine holds the sample
  at a segment's end where the game's t + dt runs past it, a stand-in~~ — **read**
  2026-12-15: the game holds neither sample, and its takt keeps a segment only while
  its end is a frame on (`Wizard.dll:0x10001da6`–`0x10001ded`), so a sample passes the
  end only by the frame's rounding or on the first takt of a segment shorter than the
  frame, a whole millisecond at least; the engine now runs on along both cubics there,
  on a clock of whole milliseconds as the game's
  ([The heading curve](#the-heading-curve--read)). ~~who
  reads `Movement_FlyHeight`~~ — **read**: only `Behavior.dll:0x100153a0`,
  which nothing calls
  ([How the AI drives a machine](#how-the-ai-drives-a-machine--read-and-measured));
  ~~and what height a flyer's walk points are given~~ — **read**: the walker's,
  the ground under each point, as the behaviour's ground routine answers it, and
  15 — 115 over a building, a tree or a stone — and for an animal 45 to 95
  ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)).
- ~~**What links the ground to Tut_4's Large Factory exit 67.** Read, a link
  from the ground into an exit is made only by the areal link pass, at the map's load, before
  any building is made, and on the areals a tree or a stone breaks; on Tut_4 that is exit 70's
  alone, yet the recording's helicopter goes in by exit 67.~~ — **read** 2026-12-13: the factory.
  Its behaviour sends its own id to `OnAddStatic` as it attaches, which relinks the areals under
  its own hall-way vertices
  ([A building is a static too](#a-building-is-a-static-too--read-and-measured)).
- ~~What cuts a destroyed building's hole again. No call to `OnRemoveStatic` for a building was
  found, the search above being over every shipped DLL, so its hole should stand until a static
  added beside it breaks the same areals. No recording looked at shows a walk across one.~~ —
  **read** 2026-12-15: nothing does, and a later cut puts it back. A building's ring is its
  behaviour's `+0x968` (`Behavior.dll:0x1000a611`), which only its constructor and its
  construction sphere's phases write, and its death leaves the shell in the game queue with the
  word at 1; the rebuild of an areal asks every static still filed on it for its contour afresh
  (`ArealMap.dll:0x10011994`–`0x100119ec`), and the shell answers its ring
  ([A building is a static too](#a-building-is-a-static-too--read-and-measured)).
- ~~**Whether the walk-face query reads a door's faces.** A large walker that
  reaches the Large Factory's front leaf while it is still sinking is lifted
  5.6 m onto the leaf's top by its feet's up pass, whose bound is 7.5, and rides
  it down for about a second, on the engine.~~ — **read** 2026-12-05, and
  **measured**: it does. The query poses the building's mesh first and visits
  every node whose flags lack 2, which no shipped node's carry, and nothing on
  its way asks about a door, where the push-out's asks `IsDoorOpen`. 54 of the 56
  leaves have an upward face, 156 of the 184 flagged 2, the floor; none is in a
  batch the contact's filter shuts out. So the game's walker rides the leaf down
  as the engine's does. The filter does shut out 24 portal faces on the
  institutes the engine took for ground, and the engine now passes them
  ([A door's leaf is ground](#a-doors-leaf-is-ground-to-the-walk-face-query--read-and-measured)).
- ~~**What keeps a flyer's sphere off a building's floor it is made on.** Its
  collision flags carry 8, so the floors push it, whole; Mission 02's L-2f, made
  5 m over the Large Factory's hall floor, would be pushed 33 m up in its first
  frame (*measured* on openparkan's engine), and the engine lets no robot keep
  the floors~~ — **read**, and **measured** 2026-10-01: nothing keeps it off;
  the floor only touches it. The pair pushes out the node sphere held to 7.5,
  not the 12.26 m agent sphere, and the contact rests that sphere's centre the
  held agent radius over the floor, which is no less on all 148 placed models
  ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
  ~~Still open, and what the engine's stand-in now stands for: **which way a
  flyer takes to a pod under a floor**. With the floors kept the engine's
  helicopter stops over the Large Factory's hall floor, 14 m from the pod.~~ —
  **read** 2026-12-15: the hall way's, as a walker's is. `TrajectoryInBuilding`
  (`Behavior.dll:0x1003fde0`) takes a flyer's points from the vertices at their own
  heights, through the doorways and down the stairs and ramps. With the floors
  kept, Mission 04's helicopter goes in by exit 67, as the recording's does at
  152 s, and down the walker's way to the pod, the factory taken 25.2 s after it
  comes over the exit, against the recording's 23.5, with the floors kept or not
  ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
  ~~The engine still lets a flyer past them: kept, they leave C04 Mission 02's command
  view three seconds after its flyer takes the research centre, which is not followed.~~ —
  **read** 2026-12-15: the view goes with the bunker, which `c4m2e1`'s monster raid destroys at
  138.3 s (its `Problems0`, sent at 60 s onto `CLASS_BUILDING|1`, `bp_b_02` bombs of 120,000 across
  45 m), and the frame's end rolls a bunker's view back once its building is destroyed; the game
  does the same. The floors only moved the bombs 2.9 s earlier, ahead of the install test's Esc.
  The engine keeps the floors now, a flyer's push-out and every mover's segment as read
  ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
- ~~**What brings a medusa's written velocity inside its moving states' boxes.**
  As read, a grazing medusa is asked for 13 m/s and a climb of tens of metres,
  and holds its hover; the recording's medusas fly in their fight.~~ — **read**
  2026-12-15: ~~the body's step holds the velocity the planner tests to the live
  top speed in place, 2 across, 13 forward and 2 up (`Control.dll:0x100158e7`,
  on the control's `+0x1c8` that `0x100051ef` tests), so the climb is always in
  the box~~ (*corrected* 2026-12-24: the planner tests what is asked, before the step
  holds it); the climb and the forward speed are in it while the first segment from rest ramps
  through 0.1 to 10 m/s, and the hover plans only at its anchors, 3.83 s apart
  (`0x100051c8`). A walk to a point 45 to 95 m up has a steep first leg whose
  forward ramp the anchor catches; a level leg's often passes 10 m/s first
  ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)). The
  farther of the recording's medusas hangs at least 42 m over the ground before any fight
  ([34-progression.md](34-progression.md#the-medusas--read-and-measured)).
- ~~**Whether the game's walking animals walk to points 45 to 95 m up.** As read they
  are given them, and the leg's three-dimensional direction makes a walk out of a stop all
  climb; the engine gives a walking animal a walker's 15 instead
  ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)).~~ *Narrowed* 2026-12-15:
  all 11 the missions place are given them, the animal's test at `0x10040f52` being an equality
  that all 29 placed animals meet, and the climb never reaches the planner, `0x3030` zeroing a
  walker's up axis; the height reaches a walker only through the leg's direction and time. Nor is
  it what holds C02 M03's tushkan: at the stand-in's 15 the tushkans stand too, three over 600 s
  of the 14 missions against the read's two. **Left**: ~~whether a tushkan in its stand anchor with
  6 to 18 m/s written can take any moving state (`a_a_l1.ctl`'s run anchor 107, with no edge in
  the cost table)~~ — **read** 2026-12-18: none can. At 6 to 18 m/s only the run anchor's box
  applies of the 8 anchors the planner tries (`Control.dll:0x1000524c`), and no edge of the cost
  table reaches it, so the stand plays again until what is written falls under 6. With the
  Wizard's dt read as a state step, the engine's tushkans on C02 M02 and C02 M03 stand so from
  their first walk; *derived* for the game. ~~Still left: a recording that tells the read from the
  stand-in, which *The Convoy*'s small lobsters do not, and why, raised, C04 M01's hard fight and
  two quick loads on C03 M02 go as they do~~ — **done** 2026-12-18: the engine gives all 11 the
  read's heights, and the stand-in is gone. Raised on today's engine, whose Wizard is timed by the
  state step, *Brute Force* is won on all three levels as its install test plays it, `41_mons`
  the last of its monsters left, and all seven of the program's save tests pass, the
  three quick loads on C03 M02 among them; what made both go otherwise on 2026-12-15, before that
  timing was read, is not followed. No recording tells a raised walk from a level one, and none
  needs to: the read stands without the stand-in
  ([A walking animal's points](#a-flyers-walk-points--read-and-measured)).
- ~~Whether the walker's clear (`0x1003c540`) also empties the points the Wizard
  already holds. `ClearWizardPath` is logged at `0x10040e3b`.~~ — **read** 2026-10-31:
  not itself. It sets `+0xb4`, and the walker's next takt asks the Wizard its count,
  empties it if it holds any (slots 4 and 18, `0x1003d327`–`0x1003d33d`) and gives it the
  stop (`0x1003d342`).
- ~~**What lets a mover past a face flagged `0x20`.** The collision's own two
  filters take a triangle mask of 4 (`0x1001dbad`, `0x1001dbce`), and a round's
  takes `0x24`. The shipped data needs `0x20` passed: `fr_e_brige` flags its
  join cap with it where the other three bridges flag theirs 4, and its halves
  abut like theirs, so as read the energy bridge cannot be crossed. The batch
  word is the obvious other candidate — the query excludes batches flagged 8,
  and the energy batches carry `0x100` and no 8 — so either a third filter or a
  flag set on the loaded batch is doing it.~~ — **read** 2026-10-10: nothing
  lets it past, and nothing has to, twice over. The cap ends at the deck's
  surface and the sphere a pair pushes out, a unit's node sphere, rides over
  it: the hero's clears the deck by 0.59. And a mover standing on a building is
  a member of that building's collision manager and of no other, so on one half
  of a bridge it is never paired with the other, whose cap is the one that faces
  it; its own half's cap faces away, and a face stops and pushes only from its
  front (`Control.dll:0x1001fe40`, `0x1001c1b7`–`0x1001c256`, `0x1001dd42`;
  `AniMesh.dll:0x1000e900`). The batch word and the node word are both ruled
  out: the cap's batch carries `0x100` and no 8, and the pair's three filters
  carry 0 in both node words
  ([The cap where two halves meet](#the-cap-where-two-halves-meet--measured-and-read)).
  The 183.8 m the hero walked before it stopped was the engine of 2026-09-20,
  which pushed out the agent's sphere and paired a mover with every building;
  either read alone takes it over. The engine no longer passes the bridge's
  `0x20`.
- ~~**Whether a control pod's glass canopy keeps out a unit too tall to pass under
  it.**~~ The canopy's faces are the other `0x20`, 234 of them, and read they are
  a wall to a mover as the bridge's cap is. A pod waits with its canopy 5.5 to
  5.8 m up, the hero passes under at 3.77, and a small wheeled warrior at 5.84
  does not, turned back on a Small Tower's way down. No recording looked at
  shows a warbot at a pod. The engine lets every mover through those 234 faces
  as a stand-in
  ([A pod's canopy and a mover too tall for it](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
  **Narrowed** 2026-12-15: every canopy face is an upright wall facing out of its
  ring, the push-out reads no batch word and hides no node for it, so the read
  leaves nothing that would let a tall mover by from outside; and the canopy waits
  with its lower edge 5.5 to 5.8 m up, at the first face over the pad or half a
  metre under it. Left: a
  recording of a warbot at a pod, and why Part 4's red on the Light Tower's pad
  rises from the foot of the view and stays below the eye, which a canopy coming
  down from the ceiling would not. The Small Mine's canopy, read, rings its pad as
  it waits, so a Small Mine taken at its pod in any recording would answer it
  ([A pod's canopy](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
  *Swept* 2026-12-18: no local recording has one. Of the three missions that place a Small
  Mine only *The Convoy*'s is anyone's to take, and the target panel read every 6 s over
  both its recordings names it once, at 150 to 230 m, the player driving away from it.
  ~~Why Part 4's red rises from the foot of the view and stays below the eye.~~ *Seen*
  2026-12-18, as far as one bounded look goes: it comes to rest there. Its top edge holds
  its rows from 21:46.6–21:46.9 until the view leaves the cockpit at 21:47.5, about 7°
  under the line of sight, where the canopy at either end of its channel as read could not
  stand; what is red is not established, nor the question
  ([A pod's canopy](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
  ~~The canopy's way down~~ — **read** 2026-12-18: only the pod's own tick switches its item on,
  in its waiting state, for an object already in its zone (`Terrain.dll:0x100577df`), so nothing
  lowers it for a unit outside. **Narrowed** the same day, *measured*: no unit the AI may send is
  too tall for it, the 27 tiny and small ground robot models the missions place topping out 2.56
  to 4.07 m standing level against its 5.48 m; the 5.84 m of a small wheeled warrior was the
  engine's of 2026-10-10, and it is 3.56 now. And *seen*, as a sweep: over the seven training and
  *Tricky Tellus* recordings, read once a second, buildings are taken by the hero on foot and in
  *Unstable Equilibrium* by the clan's small warriors, none too tall, and no mission of the seven
  places a mine. Left: a unit too tall, a medium or large one driven in by the player, or one on
  a way in that runs beside the hanging canopy, at a pod in a recording
  ([A pod's canopy](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
  ~~What the push-out does with the canopy's faces for a unit taller than their lower edge~~ —
  *derived* 2026-12-20 from the read: it pushes from the nearest point on the lower edge, out by
  (r − D) h ÷ D and down by (r − D) s ÷ D, the outward share falling to nothing as the centre
  comes under the face, so a mover is held only while that share outweighs its step, and one
  whose sphere barely reaches over the edge slips under. Part 4's red, looked at to 21:53.4,
  rings the pad under the eye at every heading the hero turns to and goes as he walks off
  through it. Left: what the ground does with the downward share, what the red is, and a unit
  too tall at a pod in a recording
  ([A pod's canopy](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
  ~~What the ground does with the downward share~~ — **read** 2026-12-20: the machine on a
  building's floor takes a push that points down whole (`Control.dll:0x1000c9eb`–`0x1000ca3e`,
  its parent's kind 3), and the frame's ground contact lifts it back by as much, so only the
  outward share moves it. ~~A unit too tall at a pod~~ — **derived** from it, and **measured** on
  the engine, which now does as read: the canopy hangs at the room's first face over the pad or
  half a metre under it, so a sphere that clears the ceiling reaches at most 0.52 m over its edge,
  meets an outward share of a few centimetres a frame, and slides under at any driving speed —
  C02 M04's `24mtrk1`, reaching over the plateau Light Tower's ring, takes 0.026 m a frame from it
  at most against its 0.30 and drives to the pod; the medium walker `24mwlke1`, taller than the
  pod rooms it was tried in, never came to a ring. So the canopy keeps out only a mover that
  crawls under its edge. And the Small Mine
  waits with its canopy up like the rest: its channel is flagged 2, which the 2026-12-15 reading
  had missed; 19 of the 21 pods hang it 5.48 to 5.80 m over the pad (8.67 on the hangar) and the
  main teleport's waits under its pad's floor
  ([A pod's canopy](#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-read)).
  ~~What Part 4's red is~~ — **narrowed** 2026-12-20, *seen* at 60 frames a second: the hero's own
  cockpit shell, lit red, on the valley Light Tower's dock and in the corridor beyond, in both of
  the recording's visits; not the pod, two rooms on, whose canopy is green, nor a shield or a
  warning; nor a lamp of the tower's, whose owner-only lights light the tower alone and not a
  child standing in it (`Terrain.dll:0x100472f9`–`0x10047317`, `0x10047619`–`0x10047631`,
  `0x10047a52`), its red ones outside and 24.6 m and more from the dock. The one red light the read
  lets reach the hero there is the dock's glow, `f_recharge_r`'s; but the dock serves only its
  clan's units and allies', and this hero is
  neither, its light is a 3 s ping-pong where the red holds steady for 3.2 s, and its sound, which
  fills the track over Part 6's dock, is not heard in Part 4's.
  *Seen* 2026-12-21, in the original: the dock lights whoever stands on it, *The Field Base*'s neutral
  generator's too, steadily, with no glow drawn and no sound, and at 14 m/s, seven times the speed a
  place counts an occupant at. **Read** 2026-12-23: it is the room, whose red floor and ceiling the
  building's mesh carries as area lights for whoever stands in it. The engine does as read
  ([A building's rooms light whoever stands in them](#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
- ~~What a building's second sphere is: the one its collision object takes from
  its device manager's slot 12 and a round is swept against.~~ — **read**
  2026-10-10: its **construction sphere**, in the world. Slot 12
  (`Control.dll:0x1002c500`) asks the control's owner for `IBuilding` and hands
  a building's slot 15 the question (`Terrain.dll:0x1005c540`,
  `CBuilding::GetConstructionSphere`); anything else gets its agent's sphere;
  and the same call answers in `al` whether a shield's bubble is up. The
  round's sweep against it makes the bubble contact and gates nothing
  ([Collision between objects](#collision-between-objects--read)).

- ~~How interface `0x25` slot 3 turns an object's level-0 triangles into a
  push, and what slot 2 does with its 0.5~~ — **read**: the push accumulates
  over the unhidden faces within the sphere, nearest first, and is held to 4r;
  the 0.5 is how far off a triangle, in x and y, a point may still find it
  ([Collision between objects](#collision-between-objects--read),
  [Finding the ground](#finding-the-ground--read)). `0x1000e900` is now read
  too: a face in front of the centre within r, from its closest point. Whether
  any `Terrain.dll` class answers `0x25` is not checked.
- ~~Which scene nodes are types 1 and 3~~ — **read** for buildings: a
  `CBuilding`'s slot 11 is 3, so a bridge is ground. That a unit's and a tree's
  slot 11 give their collision kinds 4 and 10, so they are not ground, is
  *derived*. ~~Still open: what class message
  `0x201` returns through a mover's interface `0x10` (the size class is a
  *guess*; that class is read from a name's third letter, `Behavior.dll:0x1000cfb1`,
  but which name is not traced), the masses property `0x7c` gives a unit and a
  static object, and who sets a collision entry's skip flag 1.~~ — all three
  **read**, and the first two **measured**. Message `0x201` is the size class
  (`MBehaviour` `+0x960`), taken from the **root component's member name** the
  object's source 0 gives (`AniMesh.dll:0x100025e0`) — a unit's third letter
  and a **building's fourth**, which is the kind the node's slot 11 answers,
  4 or 3 (`Behavior.dll:0x1000cee0`); property `0x7c` is control `+0x538`,
  what the machine weighs in kg, and a static object answers nothing; and
  **nothing sets the skip flag**
  ([Collision between objects](#collision-between-objects--read)).
- **What stops a walker at a small sloped object**, such as a buoy. No read
  step does
  ([What a buoy does to a walker](#what-a-buoy-does-to-a-walker--read-measured-and-not-established)).
  ~~Nor is it known who, if anyone, sets a collision object's pair handler
  (`+0x40`).~~ — **read**: the attach does, from interface `0x203`, so it is
  the manager the object registered with
  ([Collision between objects](#collision-between-objects--read)). What that
  manager's slot 7 does with a pair is still open.
- ~~Who sets the machine's counter `+0xd4`, which runs the life update — and so
  the ground damage — on every tick~~ — **read** 2026-12-15: the unit's own render, each
  frame it draws it through the unit's own first-person view (`IControl` slot 8 with 0,
  `AniMesh.dll:0x1001505a`); through any other camera it sets `+0xd0`, which does not run
  the life update
  ([Water and lava beds kill](#water-and-lava-beds-kill--read-and-measured),
  [28-chassis.md](28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).
  ~~Whether a flying machine runs the ground contact at all.~~ — **read**: it
  does. The pass's only gate is that the agent's kind is 4, a unit
  (`0x1000cb90`), which a flyer's is; it runs on message `0x1c`, once a frame,
  and state bit `0x4` is what decides whether the machine falls
  ([Holding the body](#holding-the-body-on-the-ground--read-and-measured)).
  ~~Still open beside it: which objects carry the flag `0x1000000` that holds r₂
  to 7.5.~~ — **read** 2026-10-01: the word is the unit's Type, which its
  behaviour's slot 14 answers, and the bit is `CLASS_ROBOT`, so every robot
  and no animal ([Finding the ground](#finding-the-ground--read)).
  ~~What the **contact points'** own up pass tests against~~ — **read**
  2026-09-30: r₂, the body sphere's own bound, which the pass copies into the
  fourth word of the record it builds from control `+0x2ec`, `+0x2fc` and
  `+0x30c` and compares with alone
  ([below](#a-contacts-up-pass-reaches-the-node-spheres-radius--read-and-measured)).
- ~~Whether `PlaceObjectOnWorldFace`'s reparenting sends a collision object its
  message 21, so that a machine on a building's deck leaves the world's
  collision manager for the building's; and so whether a bridge's own faces
  ever push a hero standing on it~~ — **read**: it does, and the world's pass
  runs the building's, so they do
  ([Walking into a building](#walking-into-a-building--read-and-measured)).
- ~~How the building's mesh builds the capsule a door part is tested against
  (`Terrain.dll:0x1005a27f`).~~ — **read**: `IJointMesh` slot 5
  (`AniMesh.dll:0x1000fd60`) stands the node's level-0 box on its longest world
  axis, from one end face's centre to the other's, as wide as half an end
  face's diagonal; over the 56 shipped door parts it is narrower than the
  node's sphere on 56
  ([Walking into a building](#walking-into-a-building--read-and-measured)).
  Also **read** there: the filing leaves every door and the first computer shut,
  and a building's second computer running. ~~The node whose box bounds a pod's zone in
  height (`0x10058607`)~~ — **read**: the pod node's parent, its level-0 box
  in world space
  ([27-ownership.md](27-ownership.md#the-zones-height-is-the-pod-nodes-parents-box--read-and-measured)).
  ~~How a lightmap combines with a batch's lit colour~~ —
  **read**: [07-objects.md](07-objects.md#how-a-lightmapped-batch-is-drawn--read-and-measured).
- ~~How a walker climbs a building's ramp while the ramp's faces push its
  sphere back; which way the hero takes to the Large Factory's pod~~ —
  **read** and **measured**. The push-out drops triangles flagged 2 unless the
  mover's collision flags carry 8, and every floor on the way carries 2. The way
  runs in by the west side door, down 30° stairs and a 21° ramp
  ([The way to the pod](#the-way-to-the-pod--measured-and-seen)). ~~Still open:
  who sets a collision object's flags (`+0x10`), and which movers carry 8 and 4.
  That the hero lacks 8 is *derived* from the recording.~~ — **read**, and
  **measured**: the control, through the collision object's slot 5
  (`Control.dll:0x1001f670`), from its state's word — 8 unless the word
  carries 4, 4 from `0x4000000`. None of the 206 controllers mixes; every
  walker lacks 8 and every flyer carries it, and 4 is on 31 rounds alone
  ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
  ~~Whether the slope brake reads a building's stair faces~~ — **read**: it
  does, since its normal is whatever faces the lift stood on; ~~how the
  recordings' heroes climb at a walk anyway is not read~~ — **read**: the brake
  is gated off on a face whose class carries 2, and the stairs and ramps are
  floors, flag 2, so they never brake
  ([Ground and slope](#ground-and-slope--read),
  [The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
- ~~Where a gathered face's batch word comes from. It is the first word of what
  the face source's slot 3 returns (`AniMesh.dll:0x1000d71f`), and the 8 and
  `0x200` the collision query excludes are not written by `AniMesh.dll`. Also
  open: whether the `DEFAULT` and `PORTAL_*` quads carry that word~~ — **read**,
  and **measured**: the batch record's own first dword (`0x100134d0`); 8 is on
  633 of the 15153 batches, exactly the doorway and portal quads, and `0x200`
  on none
  ([The ground inside a building](#the-ground-inside-a-building--read-in-part-and-measured)).
  Still open: what the filter's first word `0x41e` selects, where the
  push-out uses its third argument (the step-1 filter), and what else reads
  triangle flag 2.
- ~~What joins the Large Factory's three hall-way groups; the front group never
  reaches the pod.~~ — **read**: the areal map, each group's exits linked to
  the walkable areal under them at a cost of 1, and the front group still never
  reaches the pod, with all 85 links counted. For a walker only the west exit
  67 does: the east and upper west exits join the interior across four links
  only a flyer crosses
  ([A building is drawn cell by cell](#a-building-is-drawn-cell-by-cell-through-its-portals--read),
  where the hall way's groups are measured).
- ~~Who calls `CBuilding::PortalDrawNotify` with a portal's face.~~ — **read**:
  `CShade`'s portal fade (`Terrain.dll:0x1002c4d0`, from its mesh draw at
  `0x10045d30`), through the building's own `IMesh2` slot 4, as each portal
  batch is drawn: always for a sign (`0x10`) or an open portal (`0x40`), and for
  a `DEFAULT` doorway only within 1.3 × `PortalFarDist` ÷ the field of view of
  the camera, 95 at the game's 1.3 rad, beyond which the doorway is drawn black
  and its room not at all. ~~Which node a portal names~~ — **measured**: its
  batch record's `+6` halfword, the room beyond, on all 625 level-0 portal
  batches
  ([A building is drawn cell by cell](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- ~~What the camera's field of view is in play, which scales a portal's fade: the
  outer camera's 1.3 is a *guess* ([30-turrets.md](30-turrets.md)), and the
  buffering camera starts at 1.7 ([03-terrain.md](03-terrain.md#the-reflection-camera--read)).~~
  — **read** 2026-12-15: the field the frame is drawn with, which `CShade::StartOfFrame`
  (`Terrain.dll:0x10045ef0`) copies from the view handing itself over (`0x10081be5`,
  `0x100465d8`) and the doorway's fade reads (`0x1002c44c`): 1.3 on the cockpit's camera and
  the outer camera, and what the zoom makes it, so that zoomed to 0.2 a doorway's far is 618;
  the engine takes the eye's own, and now leaves out the cells the portals do not reach
  ([A building is drawn cell by cell](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- ~~Which cells a building draws, in two points: whether the command view's and the briefing's
  cameras count as in a building, theirs made with a parent out of a register
  (`iron3d.dll:0x100364a0`); and which portal batches the face source marks `0x20`
  (`AniMesh.dll:0x100135d4`–`0x10013647`), which the draw skips whole.~~ — **read** 2026-12-15.
  Their parent is the level's `+0xae0` (`0x10036db1`, `0x10031527`), the landscape
  (`0x100a2327`), class 1 (`Terrain.dll:0x1001f140`), so they never stand in a building, nor does a
  building's own camera, class 3; only the cockpit's and the outer camera on a unit do. The face
  source marks a doorway the load tied to doors (`AniMesh.dll:0x1000af10`, a segment one unit along
  each portal face's normal to the nodes flagged `0x80`) while every such door's channel stands at
  0 (`Control.dll:0x10021c9a`–`0x10021cd0`), whole and shown: **102** of the 625 level-0 portal
  batches, every one a `DEFAULT` doorway, one on either side of each of the 56 doors. The engine
  does both now
  ([A building is drawn cell by cell](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- ~~The 57 batches that wear `DEFAULT` with no portal bit — three trees, four
  internal systems, three turrets and some buildings' lower levels of detail —
  which nothing in the draw skips, so the game draws them black; openparkan
  leaves them out.~~ — **measured** 2026-12-15: all 57 carry `0x100` alone and are
  one or two triangles. 26 lie at level 0 of a whole model, 13 on three trees, 12
  on four internal systems and one on the hero's turret, all slivers, small
  pyramids at the foot of a tree's box and the bottoms of two boxes; 8 at level 0
  of a building's damage variant; 23 at lower levels of detail. They are drawn
  black, and openparkan draws them
  ([A building is drawn cell by cell](#a-building-is-drawn-cell-by-cell-through-its-portals--read)).
- ~~Which `Land.msh` faces carry the world face bit `0x8` and class bit 8 that
  the ground search excludes; the landscape converts them to its own mask at
  `Terrain.dll:0x10022da0` (world `0x8` → `0x20`, `0x200` → `0x20000`,
  `0x400` → `0x2000`)~~ — **read**, and **measured**: **none do**. The
  landscape's mask is the file's face record read as one dword, flags low and
  surface high, so the two are the flags word's `0x20` and the surface word's
  `0x04`, and 0 of the 275882 faces across the 33 maps carry either — against
  3630 and 6102 for the same filter's other two bits
  ([What the filter excludes](#finding-the-ground--read)). Still open: what
  would ever set them. Every masked access to the face array in `Terrain.dll`
  is a read, and the only readers beside the query filters are the draw-order
  rebuilders, one of which gives such a face a batch of its own.
- ~~The contact records' flag 2, which hands the contact to the object's
  interface slot `0x7c` (`0x1001affd`)~~ — **read**, and **measured**: it lays
  the node the point carries along the ground under it, through `IAnimation`
  slot 31 and node mask `0x10`, and the twelve contacts that ask for it are the
  tracked chassis's belts
  ([28-chassis.md](28-chassis.md#the-belt-lies-along-the-ground--read-and-measured)).
  ~~Still open: flag `0x20`~~ — **read**, and **measured**: it asks for `0x2`
  to be worked out from the state's own last pose, and it is on 2410 of the
  2634 contacts — every walker's feet — of which 2217 stand up and are placed
  ([A walker's feet lie flat where the animation lays them](#a-walkers-feet-lie-flat-where-the-animation-lays-them--read-and-measured)).
  Flag `0x1000` runs the
  record's group once while its node stands (`0x1001b08f`); no shipped record
  sets it.
- ~~Where G would ever differ from 1~~ — answered: nowhere but a `MAT0`
  record; the constructor and the ground contact are its only writers
  ([Ground and slope](#ground-and-slope--read)).
- ~~How the strafe angle's turn is split between the hull and the turret, and
  what `MCMD_FORWARD`'s ramp does~~ — **read**: the hull takes the whole
  change and the turret an offset that undoes it across the step; the ramp is
  a growing step per input update
  ([From input to motion](#from-input-to-motion--read-and-measured)).
- ~~How often `World3D.dll`'s input update (`0x1000f100`, the manager's slot 4)
  runs, which sets how fast the keypad cruise ramps.~~ — **read**: once a game
  frame, which the mission loop runs uncapped, so the ramp is that much faster
  on a faster machine
  ([From input to motion](#from-input-to-motion--read-and-measured),
  [14-controls.md](14-controls.md#a-row-that-stays-down--read)).
- ~~Which node range the payload sum counts as the chassis~~ — answered: part
  0's nodes, the root object's ([Load](#load--read-and-measured)).
- ~~Triples 5 and 6~~ — answered: 6 is the most the hull leans
  ([13-control.md](13-control.md#the-lean-and-triple-6--read-and-measured))
  and 5 how fast it rights itself
  ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured)).
  ~~Still open there: who writes the vector at control `+0x348` that bits
  `0x10` and `0x20` right the hull toward.~~ — **read**: it is the motion
  body's `+0x194`, the averaged ground normal the lift writes (`0x10015e47`),
  since the body sits at control `+0x1b4`; and the turn's own sense is read
  too, a positive pitch tipping the nose down, roll the top left and yaw the
  nose left
  ([The hull leans](#the-hull-leans-and-rights-itself--read-and-measured)).
- ~~Whether any module calls `CWorld` slot 5~~ — answered: none does
  ([Gravity](#gravity--read-and-measured)).
- ~~Where `Speed_MaximumFactor` is applied, and the `+0x5fc` speed base~~ —
  answered: it caps an order's speed in `MWalker::SetTarget`, and the base is
  the live forward top speed
  ([How the AI asks for speed](#how-the-ai-asks-for-speed--read)).
- ~~Whether a module outside `Control.dll` stops a machine whose engines are
  unpowered~~ — answered: none reads an engine's power level; the AI stops
  driving a unit whose live top speed falls to its floor
  ([What sets the live limits](#what-sets-the-live-limits--read)).
- ~~What behaviour flag `0x800` (`+0xa04`) changes besides clearing the
  walker.~~ — **read**, and **measured**: it is read in two more places, both
  of which refuse the unit unless it is a building — `MBehaviour::AddOrder`
  and the self-given task factory — so it is the unit's leave to be ordered at
  all, and the three chassis that can never carry it are the Small Tower and
  the two shooting-range targets
  ([Flag `0x800`](#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)).
  Triple 2 is never read inside `Control.dll` — nothing reaches +32..+40 in
  either copy of the block ([13-control.md](13-control.md)) — and the AI reads
  its forward component as a floor.
- ~~Which of the Small Generator's exits the recording's hero used (the south
  one was inferred), and whether a shot opens a door sooner than an
  approach.~~ — **measured** off the recording's radar and target panel: the
  south way, across the south exits' row between 54 and 51
  ([The ways into Mission 03's buildings](#the-ways-into-mission-03s-small-generator-and-small-bunker--measured-and-seen)).
  A shot opens a door from any range, and at both of Mission 03's doors the
  recording's hero shot it while still outside its reach: about 0.7 s and 1 s
  before the approach would have opened it
  ([A shot opens a door](#a-shot-opens-a-door--read-and-seen)). The generator's
  sliding leaves, whose faces carry no `0x10`, are class-12 doors a shot opens.
- ~~What component property `0x200` is, taken to be the door's node.~~ —
  **read**: `IDeviceManager` slot 6's id `0x200` (`Control.dll:0x1002bc1f`)
  answers the component's `+4`, the `.ctl` record's node, for every class; the
  weighing takes it as a node index too
  ([A shot opens a door](#a-shot-opens-a-door--read-and-seen),
  [13-control.md](13-control.md#the-component-record)).
- ~~What height the seven tasks that build their own place hand the walker.~~ —
  **read**: the patrol's loop, the attack's move, go by place and the
  transport's walk ask for the ground + 15; follow keeps its leader's height + 5
  and get on board a height its routine never writes
  ([A flyer's walk points](#a-flyers-walk-points--read-and-measured)).
