# Weapons

This folder follows a weapon from the parts it is made of to the hit it makes: what a shot costs, how fast a
gun can fire, where the shot goes, and how the AI decides to take it. The player meets all this in the
weapons list at the top right of the screen, and in the figures the robot constructor shows for each gun.

It goes like this:

1. **A gun needs energy, and most need ammunition.** The energy comes from the machine's battery, and the
   ammunition from a clip fitted to the gun.
2. **Somebody asks for a shot.** The player holds the button, which fires every selected gun. The AI judges
   each gun by itself, by how far off the target is and how well the gun points at it.
3. **The gun checks itself.** It must be in one piece, loaded, charged and ready. A guided weapon must also
   have a target, near enough and in front of it, and most have to keep it for a while first.
4. **The barrel moves, and the round leaves** when it is halfway.
5. **The round flies** until it hits something or has gone as far as it can. Missiles steer on the way.
   Rockets do not.

What the hit then does is in [26-damage](../26-damage/).

## Where to read what

| page | it answers |
|---|---|
| [guns.md](guns.md) | What a gun is made of. What a shot costs, and what refills it. Which guns take clips. What the stat panel's figures mean. Every weapon's damage, range and rate, side by side. |
| [firing.md](firing.md) | Which guns the button fires. Why the real rate of fire is lower than the panel's. When a gun is ready. Where a shot is aimed, and how fast it leaves. What it looks and sounds like. |
| [rounds.md](rounds.md) | What a shot does in the air. Which target a missile follows, how long it needs to lock, and how well it steers. What happens at the end of its range. Beams. |
| [ai-fire.md](ai-fire.md) | How the AI aims, which part of a target it picks, and when it fires. How far a gun tower reaches. |

Each page has its proof under the same name in [`evidence/`](evidence/). [references.toml](references.toml)
lists the places in the game's code, and [history.md](history.md) has the questions that were closed and the
readings that turned out wrong.

## Good to know first

- **A gun is anything that fires**: a cannon, a laser, a flame thrower, a missile launcher, an animal's spit.
  They all work the same way inside.
- **The damage is the round's**, and not the gun's. A round does as much at the end of its range as at the
  barrel.
- **There is no reload.** An empty gun stays empty until its machine stands in a dock.
- **A laser is a very fast round.** It flies at 10,000 m/s and stops after 1,000 m.
- **The hero's four guns** are a cannon, a plasma rifle, a laser and missiles. They sit on arms that fold out,
  and he is the only one who has those.

## What isn't known

Not seen in a recording, though the code says what should happen:

- a gun with no mount, such as the one in a builder's battle slot, firing past its range,
  and a taser or a flamer holding its fire on a first target past its range. Both are
  [being looked for](../../OPEN-QUESTIONS.md#does-a-recording-show-the-two-rules-of-an-unguided-guns-range);
- a unit that stands on a building firing without aim;
- a machine under orders waiting less between its shots than [the table](ai-fire.md#the-wait-between-shots)
  says. By the code, while it goes somewhere, attacks, leaves a building or stops, its guns' timers are
  cleared every 0.45 to 0.9 seconds. That leaves out gun towers and machines too crippled to move;
- a new robot's laser heard once as the robot is made;
- smoke at each shot of a gun that takes no clip, such as the *LSW-1 Warrior*'s;
- a held guided gun ignoring its lock during a shot, which is worked out and not read.

Measured only roughly:

- where the edge of an animal's facing lies. By the code it is 31.8°, and the recordings
  put it between about 31° and 56°;
- where a raider's lock starts. On C03 M02 the recording shows no range before 823 s, and
  only one such raid was found;
- why a winged missile of Part 6 strikes half a second early, which is
  [an open question](../../OPEN-QUESTIONS.md#why-does-a-winged-missile-of-part-6s-raid-strike-half-a-second-early).

Not read:

- what the game does when it is told that a gun has been selected;
- whether an arm's movement ends at exactly its last point, which decides whether its sound
  also plays when the gun is put away.
