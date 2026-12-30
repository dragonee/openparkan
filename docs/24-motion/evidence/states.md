# Evidence: a machine's animation states

What [states.md](../states.md) rests on, under the same headings. Addresses
with no module are `Control.dll`'s.

## What a state is

### The pieces

Status: *read*.

A machine's movement is one `Control.dll` control system (the 0x670-byte class
[23-economy](../../23-economy/) describes) driving a motion body it embeds at `+0x1b4`. The
controller file supplies an animation state graph (section 1), a parameter block of speeds and
limits, and components (section 4) whose engines and masses feed the limits. What follows is
checked against the 531 shipped controllers.

| Where | What |
|---|---|
| `+0x46c` | pointer to the authored block, file +20 (`0x10008ee9`) |
| `+0x470`–`+0x4d8` | the live block: a copy of the authored one that the engine overwrites |
| `+0x100`–`+0x19f` | the current state, a copy of one section-1 record (`0x1000c36f`) |
| `+0x1b4` | the motion body (`0x10014260`); it keeps its own pointers, `+0x1ac` authored and `+0x1b0` live (`0x100143e0`) |
| `+0x1c8` | **velocity**, in the machine's own frame, y forward (body `+0x14`) |
| `+0x1d4` | spin: the fraction of the live turn rate the spin setter wrote, z is yaw (body `+0x20`); the step turns the hull by it × the rate × dt, and the planner tests it as it stands ([How the AI drives a machine](driving.md#how-the-ai-drives-a-machine)) |
| `+0xf0` | the length in ms of the state step last begun (`0x100058ae`), which the Wizard takes for its dt as property 101 |
| `+0x21c` | the settle angles: the pitch and roll that would stand the hull up (body `+0x68`, `0x1000c576`) |
| `+0x254` | the lean: pitch, roll and yaw offsets in radians (body `+0xa0`, `0x10014e5f`) |
| `+0x354`, `+0x358` | the left and right running gear's mean life (`0x10012a40`) |
| `+0x538` | total mass, kg (`0x1000fac0`) |
| `+0x4d8` | spare payload, kg — the live copy of file +124 |
| `+0x1a8` | the ground's speed factor (`0x1001a450`) |

### Section 1 is the animation state graph

Status: *read*, and *measured*.

`counts[0]` states of `156 + 16 × counts[1]` bytes, then a `counts[0]²` table
of floats, the transition costs. The loader copies each state whole and keeps its 16-byte
conditions behind a pointer (`0x10001730`).

| Offset | Field |
|---|---|
| +0x00 | flags: bits 0–2 switch on the velocity box per axis, bits 4–6 the spin box |
| +0x04 | flags: bit 0 an **anchor** the planner chooses among (`0x1000524c`); `0x10000` moves by velocity; `0x100000` a fixed step with no motion; `0x1000000` jitters the step ([Playing a state](#playing-a-state)); `0x10`–`0x80` and `0x400000` how the hull rights itself ([The hull leans](speed.md#the-hull-leans-and-rights-itself)) |
| +0x08..+0x0a | the lean: one selector byte per axis, what leans the body about x, y, z ([The hull leans](speed.md#the-hull-leans-and-rights-itself), [13-control](../../13-control/evidence.md#the-lean-and-triple-6)) |
| +0x0c, +0x10 | frame pair **A**: first and last frame |
| +0x14, +0x18 | frame pair **B**: first and last frame |
| +0x1c | the blend base toward B |
| +0x20 | the step's fixed length in ms; 0 lets speed set it |
| +0x24 / +0x30 | velocity box, min xyz / max xyz |
| +0x3c / +0x48 | spin box, min xyz / max xyz |
| **+0x54** | **the engine factor** |
| +0x94 | a **use count**: how many times the planner may still choose this state, −1 for unlimited ([below](#a-states-use-count-and-its-request-code)) |
| +0x98 | the **request code** the state waits for, −1 for any ([below](#a-states-use-count-and-its-request-code)) |
| 16 × B | the **contacts**, a foot, wheel or leg each: a control point, flags, the group run when it lands. `0x100` makes the state need that point's node intact, `0x200` destroyed (`0x10001107`) — a walker's limping states; `0x2` lays the point's carrier node on the ground ([13-control](../../13-control/evidence.md#section-1s-conditions-are-contacts)) |

A state applies while the machine's velocity and spin lie inside the boxes its
flags switch on, its contacts' nodes are intact or destroyed as they ask, and
its request code matches (`0x10001000`). An anchor that stops applying queues the
cheapest path to an anchor that does (`0x100051c0`); the table's row is the
destination
([Which state comes next](#which-state-comes-next)).

*Measured:* 1,690 states in 207 controllers. The 4,323 bounds a flag bit
switches on all read min ≤ max; the 5,817 it leaves off are all exactly
−FLT_MAX..FLT_MAX. On `r_l_01` (Small Walking Chs) the boxes read like gaits:
standing within ±0.6 m/s, walking forward 0.6–12, running 12–25 and backward
the same negated, turning in place with the yaw spin between ±0.1 and ±2.28 — a fraction
of the live turn rate, which never passes 1 ([How the AI drives a machine](driving.md#how-the-ai-drives-a-machine)).

## Playing a state

Status: *read*, and *measured*.

A controller runs its states one at a time on a clock of its own (`+0xdc`, in
ms). Each tick, while that clock is not ahead of the game's time, the machine
tick (`0x1000bcf0`, loop at `0x1000c2a5`):

1. has the Wizard run its takt, at the clock's time and not the frame's
   (`0x1000c2d5`: interface `0x201` at `+0x2c`, slot 3), which writes the
   velocity and spin of a machine the AI drives
   ([A driven machine's step](driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep));
2. plans, if the current state is an anchor
   ([Which state comes next](#which-state-comes-next));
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
  ([below](#the-jitter-draws-from-a-pair-of-16-bit-words)).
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
  [07-objects](../../07-objects/evidence/meshes.md#how-the-engine-plays-it)).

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
  blend between ([07-objects](../../07-objects/evidence/meshes.md#how-the-engine-plays-it)).

So a walk plays one stride of animation per stride of ground covered, and the
feet do not slide.

### The jitter draws from a pair of 16-bit words

Status: *read*.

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

## Which state comes next

Status: *read*, and *measured*.

The planner is `0x100051c0`.

- **Only an anchor plans** (bit 0; 593 of the 1,690 states). The states
  between anchors play from the queue.
- **An anchor that still applies** queues the path back to itself: a whole
  cycle.
- **Otherwise** it queues the path to the cheapest other anchor that applies,
  and that anchor's use count `+0x94` goes down by one unless it is −1 or
  already 0 ([below](#a-states-use-count-and-its-request-code)).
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

### The state a machine starts in

Status: *read*.

**It starts in its file's state 0.** The constructor (`0x10006bf0`) puts the state **index** at 0
(`0x10006d19`) and zeroes the current-state copy at `+0x100`, but for `0x10001` in its `+0x104`
(`0x10006d43`, `0x10006d49`). That blank record is never planned from: the attach, message 4 with
an argument, the first time it comes, while the machine's clock `+0xe4` is still 0 (`0x10007a10`;
`0x10031868` in the derived class every agent but a round has), puts the index at the end of the
queue and copies that state's record of the file whole into `+0x100` (`0x10007b63`, `0x10007b95`;
`0x1003194c`, `0x1003197e`). *Read*, enumerating every access to the two displacements in the
module, a copy's `lea` among them: `+0xfc` is written by the constructor and by the pop off the queue
(`0x1000c317`, `0x1000cc1a`), and `+0x100` by the constructor, the two attaches and the two ticks
(`0x1000c36f`, `0x1000cc4b`). The one other write to each (`0x10029584`, `0x10029562`) is in
another class's constructor, whose vtable is `0x1003cbd8`.

**So on the first tick the planner stands on state 0 as on any other** (*measured* over the
controllers with states of `bases.rlb`, `animals.rlb`, `static.rlb`, `fortif.rlb`, `weapon.rlb` and
`system.rlb`: state 0 is an anchor in every one). Where it applies, the attach's queue is dropped and
the cycle back to it queued:
- on all 24 chassis it applies at rest, and its cheapest cycle is itself, so **the first state a
  robot plays is state 0, whole**;
- the same on the trees, the stones, the rounds and three animals; on `a_a_l2` and `a_a_l3` the cycle runs through
  states 1 to 5 and 1 to 23 first;
- on the 30 buildings it does not: it asks for code 6 and the code starts at 0
  ([below](#a-states-use-count-and-its-request-code)). One that stands from the start plays the path to
  the anchor that asks for 0, state 7 and then 8; one going up is sent another code first
  ([32-builder](../../32-builder/evidence.md#the-construction-sphere)).

### A state's use count and its request code

Status: *read*, and *measured*.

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
([32-builder](../../32-builder/evidence.md#the-construction-sphere)).
Since the controller starts at 0, **the state a finished building applies from
the start is the code-0 one** — the state that stops the construction ray — and
the other five wait for the construction task to send their code.

## The hero's walk and run

Status: *measured*, `r_h_02` against `R_H_02.msh`.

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

## What a state costs the engine

### The engine factor is the state's

Status: *read*, and *measured*.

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

## Speed and the computer's uptime

### The state clock is a single

Status: *read* and *measured*.

**The control system is handed the computer's uptime and keeps it in a single** (*read* 2026-12-28). The
queue's message 1 and message `0x1c` carry `timeGetTime`'s whole milliseconds less the pauses
([11-effects](../../11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single)),
and the control system loads each as a whole number and stores it in four bytes before it calls its own
slot 22 or 24 (`Control.dll:0x1000787a`–`0x10007884`, `0x10007cf9`–`0x10007d03`). So the tick's time
goes by 1 ms on a computer on for under 4.66 hours, by 2 to 9.3, by 4 to 18.6, by 8 to 37.3, by 16 to
3.1 days and by 32 to 6.2.

**What goes wrong is not the reading but the adding.** The tick's own dt is the difference of two such
times (`0x1000bcfd`), a whole number of the clock's steps, and what is worked out from it loses nothing:
each starts where the last ended. A state's step is another matter. Its end is the last end plus its
length, added in singles (`0x100058b4`–`0x100058ba`; the processor is in single precision,
[03-terrain](../../03-terrain/evidence/drawing.md#which-squares-a-buildings-patch-lists)), so the sum is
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
([above](#playing-a-state)). A tie goes to the even step of the clock, which is why
10 ms on a clock of 4 is 8 every time and not 8 and 12 by turns.

**On a computer on for 3.1 days a 10 ms step ends where it began** (*derived* from the same run). The
tick's loop runs while the clock is not ahead of the time (`0x1000c717`, and a round's at `0x1000cc71`)
and nothing else ends it but an empty queue, which a round's one state, an anchor with a way back to
itself, never leaves. So a laser's first tick has no end: the game would hang at the first shot. *Not
seen*: no recording's computer is known to have been on for so long.

### What else keeps the clock, and how

Status: *read* 2026-12-28, as a sweep.

A `DWORD` of milliseconds
reaches the processor as eight bytes, the upper four zero, and every `fild` of the install's modules,
1395 in 14 of them, was listed with where its number comes from and where it goes. The controls are the
two known sites, the effect manager's (`Effect.dll:0x10003d68`) and the control system's.

| what | how it keeps the time | on a clock of 8 ms, and of 32 |
|---|---|---|
| a machine's tick, message 1 (`Control.dll:0x1000787a`) | a single; dt a difference of two (`0x1000bcfd`) | 16 and 24 ms at 60 frames a second; 0 and 32. **A tick of under 1 ms returns at once** (`0x1000bd09`), so at 32 every other frame plays nothing |
| the state clock `+0xdc` (`0x100058b4`, `0x100053d7`) | a sum in singles | the table under [The state clock is a single](#the-state-clock-is-a-single) |
| the root's motion, the lean, the camera's jolt | the step's own length, whole | so many a step, and the steps come fast or slow with the clock |
| the ground contact's dt (`0x1001b41b`), message `0x1c` | the tick's | a fall takes its true time; 0 moves nothing |
| the Wizard's takt and the behaviour's slot 7 | the state clock, made whole again (`0x1000c2cb`, `0x1000c2e7`) | its walk points come due by the clock, so a unit that goes too fast for them is slowed where it is asked to be |
| a turret under a target (`0x1002752e`) | its step ends with the state's, and its dt is the difference | it turns at its own rate; the hull under it does not |
| an item's step: a door, a rotor, a dish (`0x10022180`) | a sum in singles | a building's within 0.4% of its length on any of them. The wheels and rotors within 4% at 8 ms, but the M-42t's belts are 9% fast and the S-42t's, steps of 4.5 ms, turn at 0.56 of their rate; at 32 both all but stop ([28-chassis](../../28-chassis/evidence.md#what-a-devices-value-turns)) |
| a gun's stroke and its wait (`0x1002a085`) | a sum in singles, but for what waits for a frame ([below](#a-held-gun-loses-what-its-frames-leave-over)) | its steps within 4.2% on all 152 guns, the 100 ms one's 96; the hero's cannon at 60 frames a second 4.6% slower than on a clock of 4 |
| a gun's lock, the capacitors, the shields, the repair, the burn of the ground | dt, a difference | nothing; the 219 to 281 ms between two power ticks are counted from the last |
| a radar's scan, a wreck's end (`0x100243e0`, `0x100110c8`) | the time plus a wait, once each | half a step early or late, once |
| a round's seeker (`0x1000cd83`) | 1000 over dt | **on a tick that has not moved it divides by 0** (below) |
| the pose of the body, `0x100059a0` | the time less the step's start, over the step's length as it is | the hops [below](#which-clock-each-recording-ran-on); a step cut short is left at 0.8 or 0.95 of its way and the next begins at its end |
| the effects | a single | [11-effects](../../11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single) |
| the behaviours' own takts, their tasks, timers and mines (`Behavior.dll:0x10001696`, `0x10018afc`, `0x1001ae0e`, `0x1002d068` and nine more) | whole; the difference is taken first | nothing |
| the Wizard's curve (`Wizard.dll:0x10002f5e`) | whole, the same | nothing |
| the collision pass (`Control.dll:0x1001c040`) | whole, handed on to a building's own pass and used by none | nothing |
| a key's ramp ([14-controls](../../14-controls/evidence.md#a-row-that-stays-down)), a material's track, the clans' AI | whole (`World3D.dll:0x10010c86`, `0x1000325c`; `ai.dll:0x100017ae`) | nothing |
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

**openparkan** adds as the game does where `--uptime HOURS` is given: the state clock
of every machine, its guns' strokes and waits, and the flight of every round, so that the hero's cycle
is 400 ms at 7 hours, 408 at 12 and 384 at 24
(`a_running_heros_cycle_is_as_long_as_the_clocks_step_makes_it`), and he covers 5.6% more ground. Its guns
wake by the tick's time as that clock has it
([below](#a-held-gun-loses-what-its-frames-leave-over)). Left
alone it is a computer just switched on, whose clock adds as it is: the
game's own is within a sixteenth of a millisecond a step for a computer's first 35 minutes. A step the
clock is too coarse for takes one of the clock's, where the game's has no end. What is drawn between two
steps goes on the play's own clock, so nothing hops; and the items and a construction's states keep
their lengths.

## Which clock each recording ran on

Status: *measured*, *seen* and *heard*.

**All nineteen recordings run by the state clock, and each one's clock is known** (*measured* 2026-12-28). A running hero's
cycle is twelve steps, 5.675 m, which at 14 m/s are 32.8 to 34.8 ms each and 405.4 in all. Rounded, they are
**406 on a clock of 1 ms, 400 on one of 2, 408 on one of 4 and 384 on one of 8, 16 or 32**, by the same run of
the game's instructions. Three things in a recording tell it:

- **His feet**, by ear: they land at the same two states of each cycle
  ([13-control](../../13-control/evidence.md#a-footstep-end-to-end)). The install's own footsteps
  (`Step_hm`, `Step_hs`, `Step_hg`, `Step_ha`, `Step_hf`) are laid against the sound, and every chain of three
  steps and more is fitted for its own period.
- **His legs**, by eye: his own panel draws him in the pose he stands in, so the legs on it go round once a
  cycle. The brightness of 440 cells about them, its slow drift taken off, has a line at the cycle and at half
  of it in any four seconds he runs through; the table has the median over such stretches, one begun every
  half second. It wants no sound, so it reads the recordings whose steps cannot be
  heard.
- **His guns**, by the time between the shots of one that is held, which tells 1, 2 and 4 from 8 and 8 from 16
  ([below](#a-held-gun-loses-what-its-frames-leave-over)).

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
  ([11-effects](../../11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single)), by
  sparks and by a plume, and the hero's feet, legs and guns say the same by three other roads. The hero of Part
  7 covers 14.8 m a second at a speed of 14.
- **Part 9's L-7f is a third.** Its fast anchor is the 10 ms one, and it crosses 454 m in the time its 28.65 m/s
  takes, to 0.3 s
  ([A driven machine's step](driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)): on a clock
  of 4 or 8 ms it would have come 3 s early.
- **What 8, 16 and 32 share is the cycle**, so a gun tells those apart: the cannon of Parts 7 and 8 fires every
  280 ms where 16 would make it 289, and *Outflanking Maneuver*'s cannon goes as fast as 278 ms and 16 has none
  under 288. *Not told apart*: 8 from 16 in Part 6.5, whose only gun heard is the bunker's, every 2.27 s, and 8
  from more in *Unstable Equilibrium*, which has none.
- **A recording's clock is one from end to end**, wherever it was heard or seen in more than one place, through
  the loads as well. A load puts back the clock of the save, so the saves were made in the same sitting
  (*inferred*). The gun Part 2's player holds keeps to 4 ms from 3:50 to 22:19.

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
beforehand, the hero's cycle, Part 9's 454 m and the guns' strokes of [29-weapons](../../29-weapons/), all of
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
  ([29-weapons](../../29-weapons/evidence/ai-fire.md#how-far-a-gun-tower-fires)). His 10.4 m/s across the
  Transformer's in Part 8 is 9.8, and its bar 158 m for 157, the first flash at 155.
- **Six are guns**, late by their frames
  ([below](#a-held-gun-loses-what-its-frames-leave-over)). Part 6.5's bunker is one: its gun's 2% are its
  frames' and not its clock's, which has the hero cover 5.6% more.
- **Nine are the hero on foot** where he is 1.4% fast, at 2 ms, or 0.6% slow, at 4, and none is read finely
  enough to be moved but two: he covers 14.3 m/s past C03 M01's factory (Part 5) and 14.1 by *The Field Base*'s
  radar, where 14.2 is wanted. The last of the 49 is his cycle itself.
- **What was left over is not the clock's.** *The Field Base* ran at 2 ms, which keeps a step of 250 whole, so
  its transport's round owes it nothing
  ([23-economy](../../23-economy/evidence/mission-03.md#a-transports-round)); nor does the 0.5 s by which Part 6's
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

## A held gun loses what its frames leave over

Status: *read*, *measured* and *heard*.

A component's step that has no length ends where it began, and the driver begins the next **at the tick's own
time** (`Control.dll:0x1002d2ad`–`0x1002d2d3`); one with a length begins where the last ended. A shot has two
such steps: the one the round leaves in, and the wait of a gun whose value 3 is 0
([29-weapons](../../29-weapons/evidence/firing.md#the-guns-takt-a-stroke-then-the-interval)). So each time the second half of the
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

**openparkan**'s guns run the driver so, and fire the cannon every 266.7 ms. With `--uptime` a gun reads the
tick's own time off that clock too, whole milliseconds in a single: on a clock of 8 ms it is 16 or 24 on from the
last and not 16.683, so the half stroke of 128 is not always eight frames, and the cannon is 279.6 at 24 hours
and the laser 456 at 12
(`a_held_guns_shots_fall_as_far_apart_as_the_recordings_have_them`).
