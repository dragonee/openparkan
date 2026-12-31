# Guns

Whatever a machine shoots with is a gun: cannons, lasers, tasers and flame throwers, and the launchers
of rockets and missiles too. Each shot takes a little energy, and most guns also need ammunition, which
comes in a clip fitted to the gun. This page says what a gun is made of, what a shot costs, and how the
weapons compare.

The proof behind this page is in [evidence/guns.md](evidence/guns.md), under the same headings. How a gun
is fired is in [firing.md](firing.md), and what its shot does in the air in [rounds.md](rounds.md).

## Three records make a weapon

- **The gun** says how much energy a shot takes, how long to wait after one, how many barrels there are,
  and which round it fires.
- **The clip** holds the ammunition. Only some guns take one.
- **The round** is what flies. It has the speed, the range and the damage. So a gun's damage is really its
  round's, and two guns that fire the same round hit equally hard.

Guns and clips are in `guns.rlb`, and rounds in `weapon.rlb`.

## A gun is a capacitor, a magazine and a clock

Four figures make a gun:

| figure | what it is |
|---|---|
| magazine | the rounds it holds, or no limit |
| capacitor | the energy it keeps ready for its next shots |
| energy a shot | what each shot takes out of the capacitor |
| interval | how long it waits after a shot |

A gun can shoot while it has a round left and enough energy in its capacitor for one shot. The shot takes
the energy and one round, and then the gun waits. The wait begins only when the barrel has finished
moving, so the time between shots is longer than the interval alone
([firing.md](firing.md#from-one-shot-to-the-next)).

The guns of five animals have no capacitor. Their shots cost nothing.

**Barrels take turns.** A launcher with nine tubes fires one rocket, then the next from the next tube.
Seven lasers with several beams are the exception, and so are the three mobile builders: they fire
everything at once.

A robot with several weapons does not choose between them when the AI has it. Each gun is judged by
itself ([ai-fire.md](ai-fire.md)).

## What refills the capacitor

The machine's own power does, about four times a second. With power to spare, the capacitor is full again
at the next top-up. When power is short, each top-up makes good only a part of what is missing.

- **Guns come last.** The engines, the repair system, the devices and the shield are served first, and the
  guns get what is left ([23-economy](../23-economy/)).
- **Where the power comes from.** A robot's guns use the battery fitted to the robot. A building's use the
  building's batteries, which its clan's generators refill. A bunker's battery never runs down.
- **A dock** also fills the capacitors of a unit that stands in it.

Every gun that needs energy can hold enough for at least two shots, so a single shot never fails for want
of a bigger capacitor. What costs is firing on and on. At full rate the guns take from 0.04 to 31 units of
energy a second, and a robot's battery gives 5 to 34.5 for everything on board.

## Energy or clips

| weapons | ammunition | energy a shot |
|---|---|---|
| lasers, tasers | none needed | large: 1.8 to 35 |
| Lrg Pumping Laser | "Pumping shell" clips of 30 to 50 | 1.4 |
| Large Rail Gun | clips | 12.5 |
| cannons, howitzers, flame throwers, rockets, missiles | clips | small: 0.1 to 2.2 |

So at full rate a laser asks its machine for 4.6 to 11.2 units of energy a second, and a cannon for less
than 1.

**Clips come in marks.** A higher mark holds more rounds and weighs more. The Small Autocannon's hold 300,
400 or 500. Most launchers' clips hold one or two rounds for each tube.

**A fitted clip becomes the gun's magazine.** The gun has a count of its own, but the clip's replaces it.
In a recording, an *LWW-1 Warrior* shows 18 rockets for each launcher and 60 shells for each cannon. Those
are its clips' counts. The guns' own are 9 and 200.

A clip changes two more things:

- It sets how long the AI waits before a shot. With a clip of 60 the wait is half a second to a second,
  and with a clip of 9 it is 3.3 to 6.7 seconds ([ai-fire.md](ai-fire.md)).
- A cannon or a howitzer fed by a clip makes no smoke when it fires
  ([firing.md](firing.md#what-a-shot-plays)).

**There is no reload.** A gun fires its clip round by round until it is empty, and then only a dock fills
it again. In a dock each gun gains a tenth of its magazine a second, and at least one round
([27-ownership](../27-ownership/)).

**A building would not need one.** By the code it fills all its guns at once, as soon as more than four fifths of
them are down to less than a fifth of their magazine. It never comes to that: no building in the game's files has a
gun that can run out.

## What the stat panel shows

| row | what it is |
|---|---|
| Wattage, MWt | the energy a shot |
| Rate of fire, 1/s | how many intervals fit in a second. It leaves out the time the barrel takes to move, so the gun really fires more slowly |
| Damage, HP | what one round does: its own hit points and the damage of its explosion together |
| Blast, m | how far the explosion reaches. A round that only hits what it strikes shows 1.0 |
| Range, m | how far the round can fly, measured along its path |

For seven lasers the panel's damage is that of all the beams they fire at once. The Large Red Laser's 1350
is three beams of 450.

## The weapons, one by one

These are the weapons the player can build. *Damage* is one round's, or one beam's. *Damage a second* is
worked out from the panel's rate of fire and counts every beam. It leaves out the barrel's movement,
armour and shields ([26-damage](../26-damage/)), so take it for comparing guns, and not for what a target
loses.

**Cannons, howitzers and the rail gun**

| weapon | code | clip | energy a shot | shots a second | damage | blast, m | speed, m/s | range, m | damage a second |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Tiny 37mm Cannon | T37Can | 300/600 | 0.1 | 5.00 | 100 | — | 350 | 300 | 500 |
| Small Autocannon | S75Can | 300/400/500 | 0.15 | 4.00 | 150 | — | 350 | 350 | 600 |
| Medium Cannon | M125Can | 60/100 | 0.55 | 1.11 | 500 | — | 300 | 400 | 556 |
| Medium Howitzer | M125How | 60/100 | 0.4 | 0.83 | 400 | 2.5 | 100 | 350 | 333 |
| Large Cannon | L152mmC | 40/60 | 1 | 0.50 | 900 | — | 250 | 500 | 450 |
| Large Howitzer | L152mmH | 60/80 | 0.75 | 0.33 | 700 | 4 | 85 | 400 | 233 |
| Large Rail Gun | L80mmRG | 75/100 | 12.5 | 0.83 | 1,200 | — | 500 | 600 | 1,000 |

**Flame throwers**

| weapon | code | clip | energy a shot | shots a second | damage | blast, m | speed, m/s | range, m | damage a second |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Small Flame Thrower | SFT | 60/80/100 | 0.1 | 2.00 | 105 | 2 | 50 | 140 | 210 |
| Medium Flame Thrower | MFT | 25/35/45 | 0.45 | 1.33 | 420 | 2.5 | 50 | 170 | 560 |
| Large Flame Thrower | LFT | 30/40/50 | 0.85 | 0.67 | 790 | 3.5 | 40 | 200 | 527 |

**Lasers and tasers.** Their beams fly at 10,000 m/s, and none has a blast.

| weapon | code | beams | energy a shot | shots a second | damage | range, m | damage a second | energy a second |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Tiny Laser | LTR | 1 | 3.2 | 1.43 | 150 | 1,000 | 214 | 4.6 |
| Small Red Laser | SRLs | 1 | 5 | 1.43 | 235 | 1,000 | 336 | 7.1 |
| Medium Red Laser | MRLas | 1 | 16 | 0.44 | 750 | 1,000 | 333 | 7.1 |
| Medium Dbl R.Las | MDRLas | 2 | 18 | 0.62 | 420 | 1,000 | 525 | 11.2 |
| Medium Dbl G.Las | MDGLas | 2 | 20 | 0.54 | 500 | 1,000 | 541 | 10.8 |
| Lrg Pumping Laser | LPumL | 1 | 1.4 | 0.40 | 1,300 | 1,000 | 520 | 0.6 |
| Large Red Laser | LTRedL | 3 | 28 | 0.32 | 450 | 1,000 | 435 | 9.0 |
| Large Green Laser | LTGrnL | 3 | 32 | 0.30 | 500 | 1,000 | 448 | 9.6 |
| Large Blue Laser | BTBluL | 3 | 35 | 0.28 | 550 | 1,000 | 458 | 9.7 |
| Tiny Taser | TTas | 1 | 1.8 | 1.25 | 160 | 90 | 200 | 2.2 |
| Small Taser | STasMK1 | 1 | 2.5 | 1.00 | 290 | 110 | 290 | 2.5 |
| Medium Taser | MTas | 1 | 8 | 0.57 | 900 | 130 | 514 | 4.6 |
| Large Taser | LTas | 1 | 14 | 0.36 | 850 | 90 | 309 | 5.1 |

**Rocket launchers**

| weapon | code | tubes | clip | energy a shot | shots a second | damage | blast, m | speed, m/s | range, m | damage a second |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| Small Rocket Lr | SRL9S | 9 | 9/18 | 0.24 | 1.33 | 225 | 2 | 100 | 250 | 300 |
| Medium Rocket Lr | MRL9M | 9 | 9/18 | 0.7 | 0.67 | 680 | 3.5 | 90 | 300 | 453 |
| Medium Rocket Lr | MRL16S | 16 | 16/32 | 0.24 | 1.33 | 225 | 2 | 100 | 250 | 300 |
| Large Rocket Lr | LRL9L | 9 | 9/18 | 2 | 0.67 | 1,900 | 4 | 80 | 450 | 1,267 |
| Large Rocket Lr | LRL16M | 16 | 16/32 | 0.7 | 0.67 | 680 | 3.5 | 90 | 300 | 453 |
| Large Rocket Lr | LRL36S | 36 | 36 | 0.24 | 1.33 | 225 | 2 | 100 | 250 | 300 |

**Missile launchers.** The three winged ones fire once in 13 or 16 seconds.

| weapon | code | tubes | clip | energy a shot | shots a second | damage | blast, m | speed, m/s | range, m | damage a second |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| Tiny Missile Lr | TML2T | 2 | 2/4 | 0.2 | 0.80 | 280 | 4 | 70 | 300 | 224 |
| Small Missile Lr | SML4S | 4 | 4/8 | 0.25 | 0.80 | 340 | 6 | 65 | 350 | 272 |
| Medium Missile Lr | MML4M | 4 | 4/8 | 0.75 | 0.50 | 810 | 10 | 60 | 400 | 405 |
| Medium Missile Lr | MML9S | 9 | 9/18 | 0.25 | 0.80 | 340 | 6 | 65 | 350 | 272 |
| Large Missile Lr | LML4L | 4 | 4/8 | 2.2 | 0.25 | 2,100 | 12 | 55 | 450 | 525 |
| Large Missile Lr | LML9M | 9 | 9/18 | 0.75 | 0.50 | 810 | 10 | 60 | 400 | 405 |
| Large Missile Lr | LML16S | 16 | 16/32 | 0.25 | 0.80 | 340 | 6 | 65 | 350 | 272 |
| Medium winged SSM | MWML1M | 3 | 1/2 | 0.5 | 0.08 | 60,000 | 45 | 45 | 700 | 4,615 |
| Large Winged SSM | LWML2M | 3 | 2/4 | 0.5 | 0.08 | 60,000 | 45 | 45 | 700 | 4,615 |
| Large Winged SSM | LWML1L | 3 | 1/2 | 0.7 | 0.06 | 100,000 | 60 | 35 | 700 | 6,250 |

**The enemy has versions of eleven of these that never run out.** Their figures are the same, but for the
pumping laser's, which does 200 a round and not 1,300.

**The nine huge guns** also have no limit, and a shot costs them next to nothing. All fire every 2 seconds,
except the Huge Missile Lr, which fires four times a second.

| weapon | code | damage | blast, m | speed, m/s | range, m | damage a second |
|---|---|---:|---:|---:|---:|---:|
| Huge Cannon | L152mmMC, H152mmBC | 640 | 2.5 | 200 | 500 | 320 |
| Huge Red Laser | HRLM | 800 | — | 10,000 | 1,000 | 400 |
| Huge Pumping Laser | HRLB | 1,700 | — | 10,000 | 1,000 | 850 |
| Huge DG Laser | HDGLB | 550 × 2 beams | — | 10,000 | 1,000 | 550 |
| Huge TB Laser | HTBLB | 470 × 3 beams | — | 10,000 | 1,000 | 705 |
| Huge Flame Thrower | HFTB | 790 | 6 | 45 | 250 | 395 |
| Huge Rocket Lr | HMRL9B | 1,350 | 5 | 75 | 400 | 675 |
| Huge Missile Lr | HBML9B | 3,000 | 15 | 75 | 700 | 12,000 |

Two more guns are in the game's files but on no machine. They are models left behind: nothing in them can
fire, and the player cannot research them.
