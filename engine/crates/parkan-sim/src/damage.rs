//! Hit points and what a hit does to them: `docs/26-damage.md`.

use parkan_formats::ndp::NodeDamage;
use serde::{Deserialize, Serialize};

/// A mesh node flag the life system reads as vital: the stream-1 node record's own
/// flags word, bit 9.
///
/// The life loader asks `IAnimation` query `0xe` and tests `ah & 2`
/// (`Control.dll:0x1000f9aa`). Query `0xe` is the node's **mesh** flags word:
/// `AniMesh.dll:0x10005242` takes the mesh behind the runtime node record's `+0x12c`,
/// indexes it by the record's `+8` at a stride of 38 bytes and reads the `uint16` at
/// offset 0 -- stream 1's node record, and its first field
/// (docs/26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured).
pub const VITAL_NODE_FLAG: u16 = 0x200;

/// `min(damage, linear × damage + square × damage²)` (`0x10010030`).
pub fn armour(damage: f32, linear: f32, square: f32) -> f32 {
    damage.min(linear * damage + square * damage * damage)
}

/// What a blast of `damage` in `radius` does to a node sphere of radius `r` whose
/// centre is `distance` away (`0x10010030`): nothing from `R + r` out, the whole of
/// it while one sphere lies strictly inside the other, and between them
/// `((R + r − d) ÷ 2R)³` of it. A node of radius 0 takes nothing.
pub fn blast(damage: f32, radius: f32, r: f32, distance: f32) -> f32 {
    if r == 0.0 || distance >= radius + r {
        0.0
    } else if distance < radius - r || distance < r - radius {
        damage
    } else {
        damage * ((radius + r - distance) / (2.0 * radius)).powi(3)
    }
}

/// A round dies from full health, so it hits for `ratio × (its hit points + the .exp damage)`.
pub fn round_hit(ratio: f32, hit_points: f32, explosion_damage: f32) -> f32 {
    ratio * (hit_points + explosion_damage)
}

/// A mesh node flag the loader reads as never hidden: a building's shell
/// (`Control.dll:0x1000f9bd`).
pub const NEVER_HIDDEN_NODE_FLAG: u16 = 0x100;
/// Mesh node flags the loader reads as a node that copies its parent: `0x400` its life fraction
/// (status 4, `Control.dll:0x1000f9d0`), and `0x1` without `0x80` its stage (status 8,
/// `0x1000f9e3`). *Measured*: 221 nodes of the install's 1,912 carry either, every one of them a
/// `fortif.rlb` node of 0 hit points, and all 221 of those do -- 213 both, 4 the first alone and 4
/// the second (docs/26-damage.md, "Hit points").
pub const COPIES_FRACTION_NODE_FLAG: u16 = 0x400;
pub const COPIES_STAGE_NODE_FLAG: u16 = 0x1;
pub const COPIES_STAGE_UNLESS_NODE_FLAG: u16 = 0x80;

/// The status bits 4 and 8 a node's mesh flags give it.
pub fn copies(flags: u16) -> u32 {
    let fraction = if flags & COPIES_FRACTION_NODE_FLAG != 0 { STATUS_COPIES_FRACTION } else { 0 };
    let stage = flags & COPIES_STAGE_NODE_FLAG != 0 && flags & COPIES_STAGE_UNLESS_NODE_FLAG == 0;
    fraction | if stage { STATUS_COPIES_STAGE } else { 0 }
}

/// A node's status bits (the life record's `+0x28`, docs/26, "What a damaged node, a
/// destroyed part and a dead unit draw").
pub const STATUS_VITAL: u32 = 0x1;
pub const STATUS_NEVER_HIDDEN: u32 = 0x2;
/// Takes its parent's life fraction at each stage check, and its parent's stage
/// (`0x1001130e`-`0x10011344`).
pub const STATUS_COPIES_FRACTION: u32 = 0x4;
pub const STATUS_COPIES_STAGE: u32 = 0x8;
pub const STATUS_DESTROYED: u32 = 0x10;
pub const STATUS_HIDDEN: u32 = 0x20;
/// Knocked off and flying; taken down by a part that is flying; taken down where it stood.
pub const STATUS_FLYING: u32 = 0x40;
pub const STATUS_CARRIED: u32 = 0x80;
pub const STATUS_DOWN: u32 = 0x100;
/// A destroyed node with any of these is not knocked off (`0x100102dc`).
pub const KNOCK_OFF_BARS: u32 = 0x1ce;
/// How long a knocked-off part flies (`Control.dll:0x100424a4`, set by `0x10006350`).
pub const FLIGHT_MS: f64 = 3000.0;
/// The knock-off's push: the hit's damage × this over the mass it sends flying, in m/ms
/// (`Control.dll:0x10010405`, the 0.08 at `0x1003bc94`).
pub const KNOCK_OFF_PUSH: f32 = 0.08;
/// The fastest a part leaves, m/ms (`0x10010566`, the 0.03 at `0x1003bc90`): 30 m/s.
pub const KNOCK_OFF_TOP_SPEED: f32 = 0.03;
/// The fastest it turns, rad/ms (`0x10010595`, the 0.01 at `0x1003b370`): 10 rad/s.
pub const KNOCK_OFF_TOP_SPIN: f32 = 0.01;
/// Under this push and this turn, both, a destroyed node is not knocked off at all
/// (`0x100105aa`-`0x100105cc`, the 1e-5 at `0x1003bb4c`).
pub const KNOCK_OFF_LEAST: f32 = 1e-5;
/// A part turning at no more than this does not turn (`0x100105d2`, the 1e-4 at `0x1003bc8c`).
pub const KNOCK_OFF_SPINS: f32 = 1e-4;

/// The hit a destroyed node is offered to the knock-off with (`Control.dll:0x100102a0`, its
/// second argument, the hit record): every hit offers the nodes it reaches that are destroyed
/// once it has been dealt -- a direct one the node it struck (`0x1000ee3f`), a blast every
/// destroyed node of each object it reaches (`0x1000ed91`) and of the object that went off
/// (`0x10012fce`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blow {
    /// The hit's centre (`+0x1c`): the sphere centre of the node whose stage made it.
    pub at: [f32; 3],
    /// A direct hit's own axis (`+0x28`), which its `.exp`'s placement picks: the struck face's
    /// vector for the 63 that sit at the impact (placement 7). `None` for a blast, whose push
    /// runs from its centre to the node's origin instead (`0x10010477`-`0x100104cf`).
    pub along: Option<[f32; 3]>,
    /// Its damage (`+0x34`), the whole of it, whatever share of a blast reached the node.
    pub damage: f32,
}

impl Blow {
    /// The push it gives a part of `mass` kg, m/ms, before the top speed holds it: the damage ×
    /// [`KNOCK_OFF_PUSH`] over the mass, a mass under 1 counting as 1 (`0x10010398`-`0x1001041d`).
    pub fn push(&self, mass: f32) -> f32 {
        self.damage * KNOCK_OFF_PUSH / mass.max(1.0)
    }
}

/// What the knock-off took for a node it sent flying (`0x100102a0`): the hit, and the node with
/// the nodes under it that still stood (`0x10010760`, which walks only a child without status
/// `0x10`), the mass of all of them summed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Launch {
    pub node: usize,
    pub blow: Blow,
    pub mass: f32,
    /// The node first, then the standing nodes under it, each before its children.
    pub standing: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct NodeLife {
    pub life: f32,
    pub max: f32,
    pub destroyed: bool,
    /// Its stage count: how many of variants 0, 1 and 2 in a row have a level-0 slot, 1
    /// when none does (`AniMesh.dll:0x10005840`).
    pub stages: u8,
    pub stage: u8,
    pub status: u32,
    /// Its life as its stage was last worked out, the life record's `+0xc`: the stage routine
    /// writes the life there as it ends (`0x100118ea`), a flying node excepted.
    pub checked: f32,
    /// What it lost between its last two stage checks, `+0xc − +8` at the check (`0x100117ac`):
    /// the share of a rising stage's hit that is not the `.exp`'s own.
    pub lost: f32,
    /// The life record's `+0x14` where its life does not say it: what a node that copies its
    /// parent's life fraction took from it at the last stage check, and 1 -- the loader's
    /// (`0x1000fa37`) -- on a node of no hit points that copies nothing, whose life never changes.
    #[serde(default = "whole")]
    pub copied: f32,
}

fn whole() -> f32 {
    1.0
}

impl NodeLife {
    /// The variant it draws: its stage held below its count (`0x100118b1`).
    pub fn block(&self) -> usize {
        usize::from(self.stage.min(self.stages.saturating_sub(1)))
    }

    /// Gone from the world: not drawn, struck, collided with or stood on.
    pub fn hidden(&self) -> bool {
        self.status & STATUS_HIDDEN != 0
    }

    /// Flying off, or carried by a part that is.
    pub fn flying(&self) -> bool {
        self.status & (STATUS_FLYING | STATUS_CARRIED) != 0
    }

    /// Its life fraction, the life record's `+0x14`: life over maximum, written with every change
    /// of life (`0x10010f30`), or [`NodeLife::copied`] where it copies its parent's or has no hit
    /// points. A device on the node stops while it reads 0 (component slot 2, `0x10021820`).
    pub fn fraction(&self) -> f32 {
        if self.status & STATUS_COPIES_FRACTION != 0 || self.max <= 0.0 {
            self.copied
        } else {
            self.life / self.max
        }
    }

    /// `N − ceil(N × fraction)`, held to N (`0x10011346`–`0x10011389`); a node with no hit
    /// points that copies nothing stays whole.
    fn stage_now(&self) -> u8 {
        let n = f32::from(self.stages);
        (n - (n * self.fraction()).ceil()).clamp(0.0, n) as u8
    }
}

/// What a life takt did to a node, for the world to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Its stage rose: its `.exp` plays (`0x100113b2`).
    Staged(usize),
    /// It reached its last stage and is gone (`0x10011920`).
    Hidden(usize),
    /// It was knocked off, and flies from now (`0x100102a0`).
    KnockedOff(usize),
    /// Its stage fell as it gained life back, shown again if its last stage had hidden it
    /// (`0x100118d8`, `0x10011920` with 1).
    Restored(usize),
}

/// An object's nodes' hit points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Life {
    pub nodes: Vec<NodeLife>,
    /// Each node's parent, from the mesh.
    pub parents: Vec<Option<usize>>,
    /// Whether a node's death kills the object: node 0, and nodes flagged vital.
    pub vital: Vec<bool>,
    /// The armour fitted: its linear and square factors.
    pub armour: Option<(f32, f32)>,
    /// Agent kind 3, a building: node 0 or a vital node dying only marks it, and no part is
    /// knocked off.
    pub building: bool,
    /// The owner word reads `0xfffe` (`0x10011098`): node 0 or a vital node is destroyed.
    pub marked: bool,
    /// The object died: marked, and not a building.
    pub dead: bool,
    /// Each flying part and when its flight ends, ms.
    pub flights: Vec<(usize, f64)>,
    /// What each node's life record holds at `+0x20`, kg (`Control.dll:0x1000fac0`): its density
    /// × level-0 volume, armour's weight over its area and the mass of the devices on it. The
    /// world sets it from the object's weigh; a node it does not name weighs 0.
    pub masses: Vec<f32>,
    /// The destroyed nodes the hits since the last takt offered the knock-off, each with its
    /// hit, in the order they came: the first to send a node flying bars the rest.
    pub offers: Vec<(usize, Blow)>,
    /// The parts the last takt knocked off, for the world to send flying.
    pub launches: Vec<Launch>,
}

impl Life {
    /// `0x1000f940`: life = maximum = the `.ndp` hit points × the volume scale × the
    /// level ratio; one stage a node until [`Life::staged`] says otherwise.
    pub fn new(
        table: &[NodeDamage],
        parents: Vec<Option<usize>>,
        vital: Vec<bool>,
        volume_scale: f32,
        level_ratio: f32,
    ) -> Self {
        let nodes = (0..parents.len())
            .map(|i| {
                let max = table.get(i).map_or(0.0, |d| d.durability) * volume_scale * level_ratio;
                let status = if vital.get(i).copied().unwrap_or(false) { STATUS_VITAL } else { 0 };
                NodeLife {
                    life: max,
                    max,
                    destroyed: false,
                    stages: 1,
                    stage: 0,
                    status,
                    checked: max,
                    lost: 0.0,
                    copied: 1.0,
                }
            })
            .collect();
        Self {
            nodes,
            parents,
            vital,
            armour: None,
            building: false,
            marked: false,
            dead: false,
            flights: Vec::new(),
            masses: Vec::new(),
            offers: Vec::new(),
            launches: Vec::new(),
        }
    }

    /// Each node's stage count, and which nodes are never hidden.
    pub fn staged(mut self, stages: &[u8], never_hidden: &[bool]) -> Self {
        for (i, n) in self.nodes.iter_mut().enumerate() {
            n.stages = stages.get(i).copied().unwrap_or(1).max(1);
            if never_hidden.get(i).copied().unwrap_or(false) {
                n.status |= STATUS_NEVER_HIDDEN;
            }
        }
        self
    }

    /// Which nodes copy their parent's life fraction or stage: each node's mesh flags
    /// ([`copies`]).
    pub fn copying(mut self, flags: &[u16]) -> Self {
        for (n, &f) in self.nodes.iter_mut().zip(flags) {
            n.status |= copies(f);
        }
        self
    }

    /// `0x10010f30`: a hit on one node, after armour; its life is held at 0, and a node at
    /// 0 is destroyed. Node 0 or a vital node dying marks the object and kills it
    /// (`0x10011098`), unless it is a building, which is only marked (`0x100110ab`). What
    /// the loss does to the node's stage, its children and its drawing waits for the
    /// object's next [`Life::takt`]. Returns whether this hit destroyed the node.
    pub fn hit(&mut self, node: usize, damage: f32) -> bool {
        let damage = self.armour.map_or(damage, |(l, s)| armour(damage, l, s));
        self.lose(node, damage)
    }

    /// A direct hit on `node` ([`Life::hit`]) that offers the node to the knock-off with `blow`
    /// once it is destroyed, by this hit or before it (`0x1000ee2e`-`0x1000ee4e`). Returns
    /// whether this hit destroyed it.
    pub fn strike(&mut self, node: usize, damage: f32, blow: Blow) -> bool {
        let destroyed = self.hit(node, damage);
        self.offer(node, blow);
        destroyed
    }

    /// `node` offered to the knock-off with `blow`, if it is destroyed.
    pub fn offer(&mut self, node: usize, blow: Blow) {
        if self.nodes.get(node).is_some_and(|n| n.destroyed) {
            self.offers.push((node, blow));
        }
    }

    /// Every destroyed node offered to the knock-off with `blow`, as a blast's life system does
    /// after the falloff (`0x1000ed83`-`0x1000edba`).
    pub fn offer_destroyed(&mut self, blow: Blow) {
        for node in 0..self.nodes.len() {
            self.offer(node, blow);
        }
    }

    /// `node` and, under it, each node that still stands, with nothing under one that does not
    /// (`0x10010760`): the part the knock-off sends flying, its mass summed from them.
    fn standing_under(&self, node: usize) -> Vec<usize> {
        let mut out = vec![node];
        let mut k = 0;
        while k < out.len() {
            let n = out[k];
            out.extend(
                (0..self.nodes.len()).filter(|&c| self.parents[c] == Some(n) && !self.nodes[c].destroyed),
            );
            k += 1;
        }
        out
    }

    /// `0x10010f30` past the armour: `damage` off one node, as [`Life::hit`] takes it.
    ///
    /// The new life is held to 0 and its maximum, and **a change that leaves it where it was
    /// does nothing** (`0x10010fbf`–`0x10010fca`): it returns before the destroyed bit, the
    /// fraction and the stage. So a node of 0 hit points -- 221 of `fortif.rlb`'s 516, and no
    /// other archive's -- is never destroyed, by a hit, a blast, the burn or its parent's walk
    /// (docs/26-damage.md, "Hit points").
    pub fn lose(&mut self, node: usize, damage: f32) -> bool {
        let Some(n) = self.nodes.get_mut(node) else { return false };
        if n.destroyed || damage <= 0.0 {
            return false;
        }
        let life = (n.life - damage).clamp(0.0, n.max);
        if life == n.life {
            return false;
        }
        n.life = life;
        if n.life > 0.0 {
            return false;
        }
        self.destroy(node);
        true
    }

    /// `0x10010f30` with a gain, as a building's repair hands it one node at a time
    /// (`0x10010d4f`): the node's life rises by `points`, held to its maximum, and a node with
    /// life again is no longer destroyed (`0x1001111e`). What its life now says of its stage,
    /// and whether it is attached and shown again, waits for the object's next [`Life::takt`].
    /// Returns what it took.
    pub fn gain(&mut self, node: usize, points: f32) -> f32 {
        let Some(n) = self.nodes.get_mut(node) else { return 0.0 };
        let give = points.min(n.max - n.life).max(0.0);
        if give <= 0.0 {
            return 0.0;
        }
        n.life += give;
        if n.life > 0.0 {
            n.destroyed = false;
            n.status &= !STATUS_DESTROYED;
        }
        give
    }

    fn destroy(&mut self, node: usize) {
        let n = &mut self.nodes[node];
        n.life = 0.0;
        n.destroyed = true;
        n.status |= STATUS_DESTROYED;
        if node == 0 || n.status & STATUS_VITAL != 0 {
            self.marked = true;
            self.dead = !self.building;
        }
    }

    /// The nodes in walk order, parents before children.
    fn walk_order(&self) -> Vec<usize> {
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut stack: Vec<usize> =
            (0..self.nodes.len()).rev().filter(|&i| self.parents[i].is_none()).collect();
        while let Some(i) = stack.pop() {
            order.push(i);
            stack.extend((0..self.nodes.len()).rev().filter(|&c| self.parents[c] == Some(i)));
        }
        order
    }

    /// The object's life after a tick's hits, at `now_ms` (`0x10012fce`, `0x10011130`,
    /// `0x100131da`):
    ///
    /// 1. **Flights end** once their time is up: flying turns to down (`0x10013568`).
    /// 2. **Destroyed parts are knocked off**: a destroyed node a hit offered ([`Life::offer`]),
    ///    with a parent, on an object that is not a building, with none of the bars, flies for
    ///    three seconds -- unless the hit's push on it and what stands under it is under
    ///    [`KNOCK_OFF_LEAST`], when it is not knocked off and takes its last stage where it is.
    ///    The turn the knock-off gives is never more than the push ([`Blow`]), so the two fall
    ///    short together. A node destroyed by no hit -- the burn's, the ground's -- is offered
    ///    nothing.
    /// 3. **The walk** from the roots down: a node that is not destroyed and was knocked off,
    ///    carried or brought down with its parent is put back on it (`0x100112e8`); a node not
    ///    flying takes its stage, its parent's fraction and stage first where it copies them; a
    ///    rise plays its explosion, and the last stage hides it unless it is never hidden, where
    ///    a fall from the last shows it again (`0x100118cd`–`0x100118e2`). A node whose stage
    ///    rose, or which is destroyed, hands each child minus its life, carried along when it is
    ///    flying and down where it stands otherwise.
    pub fn takt(&mut self, now_ms: f64) -> Vec<Change> {
        let mut changes = Vec::new();
        let (ended, flying): (Vec<_>, Vec<_>) = self.flights.iter().partition(|(_, end)| now_ms >= *end);
        self.flights = flying;
        for (n, _) in ended {
            let status = &mut self.nodes[n].status;
            *status = (*status & !STATUS_FLYING) | STATUS_DOWN;
        }
        self.launches.clear();
        for (i, blow) in std::mem::take(&mut self.offers) {
            let n = self.nodes[i];
            if !n.destroyed || self.parents[i].is_none() || self.building || n.status & KNOCK_OFF_BARS != 0 {
                continue;
            }
            let standing = self.standing_under(i);
            let mass = standing.iter().map(|&k| self.masses.get(k).copied().unwrap_or(0.0)).sum();
            if blow.push(mass) < KNOCK_OFF_LEAST {
                continue;
            }
            self.nodes[i].status |= STATUS_FLYING;
            self.flights.push((i, now_ms + FLIGHT_MS));
            changes.push(Change::KnockedOff(i));
            self.launches.push(Launch { node: i, blow, mass, standing });
        }
        for i in self.walk_order() {
            let mut rose = false;
            if !self.nodes[i].destroyed
                && self.nodes[i].status & (STATUS_FLYING | STATUS_CARRIED | STATUS_DOWN) != 0
            {
                self.nodes[i].status &= !(STATUS_FLYING | STATUS_CARRIED | STATUS_DOWN);
                self.flights.retain(|(n, _)| *n != i);
            }
            if !self.nodes[i].flying() {
                let n = &mut self.nodes[i];
                n.lost = n.checked - n.life;
                n.checked = n.life;
                // A node that copies takes its parent's fraction, then its stage, as they stand
                // after the parent's own check (`0x1001130e`-`0x10011344`), and the copied stage
                // is held to its own count like a worked one.
                let parent = self.parents[i].and_then(|p| self.nodes.get(p)).copied();
                let status = self.nodes[i].status;
                if let Some(p) = parent.filter(|_| status & STATUS_COPIES_FRACTION != 0) {
                    self.nodes[i].copied = p.fraction();
                }
                let new = match parent.filter(|_| status & STATUS_COPIES_STAGE != 0) {
                    Some(p) => p.stage.min(self.nodes[i].stages),
                    None => self.nodes[i].stage_now(),
                };
                let old = self.nodes[i].stage;
                if new != old {
                    rose = new > old;
                    self.nodes[i].stage = new;
                    if rose {
                        changes.push(Change::Staged(i));
                    }
                    let n = &mut self.nodes[i];
                    if new == n.stages && n.status & (STATUS_NEVER_HIDDEN | STATUS_HIDDEN) == 0 {
                        n.status |= STATUS_HIDDEN;
                        changes.push(Change::Hidden(i));
                    }
                    if new < old {
                        if old == n.stages {
                            n.status &= !STATUS_HIDDEN;
                        }
                        changes.push(Change::Restored(i));
                    }
                }
            }
            if rose || self.nodes[i].destroyed {
                let mark = if self.nodes[i].flying() { STATUS_CARRIED } else { STATUS_DOWN };
                let children: Vec<usize> =
                    (0..self.nodes.len()).filter(|&c| self.parents[c] == Some(i)).collect();
                for c in children {
                    let status = &mut self.nodes[c].status;
                    if *status & STATUS_FLYING == 0 {
                        *status = (*status & !(STATUS_CARRIED | STATUS_DOWN)) | mark;
                    }
                    // Minus its life (`0x100111df`-`0x100111ed`): a child of 0 hit points takes
                    // nothing and is put back on its parent as the walk reaches it, where it
                    // goes, if it does, by copying its parent.
                    let all = self.nodes[c].life;
                    self.lose(c, all);
                }
            }
        }
        changes
    }

    /// A flight ended early, as the world query at `0x100134c1` ends one: its time is up
    /// at the next takt.
    pub fn end_flight(&mut self, node: usize, now_ms: f64) {
        for (n, end) in &mut self.flights {
            if *n == node {
                *end = end.min(now_ms);
            }
        }
    }

    /// The life its nodes have left.
    pub fn total(&self) -> f32 {
        self.nodes.iter().map(|n| n.life).sum()
    }

    /// The life its nodes could have.
    pub fn full(&self) -> f32 {
        self.nodes.iter().map(|n| n.max).sum()
    }

    /// Every node put at `share` of its own maximum, which restores a destroyed one
    /// (`0x1000e9c2`): its destroy, hide and knock-off marks go, its flight with them, and its
    /// stage falls back to what its life now says. The object is marked and dead again only
    /// while node 0 or a vital node is still destroyed.
    fn set_share(&mut self, share: f32) {
        let share = share.clamp(0.0, 1.0);
        for n in &mut self.nodes {
            n.life = n.max * share;
            if n.life > 0.0 {
                n.destroyed = false;
                n.status &=
                    !(STATUS_DESTROYED | STATUS_HIDDEN | STATUS_FLYING | STATUS_CARRIED | STATUS_DOWN);
                n.stage = n.stage_now();
            }
        }
        let nodes = &self.nodes;
        self.flights.retain(|(n, _)| nodes[*n].destroyed);
        self.marked = (0..self.nodes.len())
            .any(|i| self.nodes[i].destroyed && (i == 0 || self.nodes[i].status & STATUS_VITAL != 0));
        self.dead = self.marked && !self.building;
    }
}

/// `0x10010ba0` with its first flag set, the way the wreck's burn is taken
/// (`0x10010d87`–`0x10010e07`): the loss is held to the life the object has left
/// (`0x10010c6f`), then taken whole from its **last node down**, each node giving up all it has
/// before the one before it gives any, through `0x10010f30` with no armour asked. `order` is the
/// control system's nodes in its own order, each a life of `lives` and a node of it, so node 0
/// goes last. Returns the nodes it destroyed, as (life, node).
pub fn loss_from_last(lives: &mut [&mut Life], order: &[(usize, usize)], loss: f32) -> Vec<(usize, usize)> {
    let left: f32 = order.iter().filter_map(|&(l, n)| lives.get(l)?.nodes.get(n)).map(|n| n.life).sum();
    let mut owed = loss.min(left);
    let mut destroyed = Vec::new();
    for &(l, n) in order.iter().rev() {
        if owed <= 0.0 {
            break;
        }
        let Some(life) = lives.get_mut(l) else { continue };
        let take = life.nodes.get(n).map_or(0.0, |x| x.life).min(owed);
        if take <= 0.0 {
            continue;
        }
        owed -= take;
        if life.lose(n, take) {
            destroyed.push((l, n));
        }
    }
    destroyed
}

/// `0x10010ba0` with its first flag clear, the way the ground's damage is taken: the loss
/// is held to the unit's total life, and every node of every one of `lives` loses the
/// same share of its own life, with no armour asked. No node reaches 0 until the loss
/// reaches the total, and then all do. Returns each life's destroyed nodes.
pub fn share_loss(lives: &mut [&mut Life], loss: f32) -> Vec<Vec<usize>> {
    let total: f32 = lives.iter().map(|l| l.total()).sum();
    if total <= 0.0 || loss <= 0.0 {
        return vec![Vec::new(); lives.len()];
    }
    let share = (loss / total).min(1.0);
    lives
        .iter_mut()
        .map(|life| {
            (0..life.nodes.len())
                .filter(|&n| {
                    let take = share * life.nodes[n].life;
                    life.lose(n, take)
                })
                .collect()
        })
        .collect()
}

/// What a dock does to a unit's life (docs/26-damage.md, "Nobody repairs anybody else"): it
/// reads property `0x31`, the life fraction over the whole control system, and writes it back
/// raised (`Control.dll:0x1000e980` → `0x1000e9c2`, from `Behavior.dll:0x1001816a`). So the
/// life of every one of `lives` over their full life rises by `rise`, held to 1, and each node
/// is put at that share of its own maximum, destroyed nodes restored with the rest. Returns the
/// share written.
pub fn raise_life_share(lives: &mut [&mut Life], rise: f32) -> f32 {
    let (life, full) = lives.iter().fold((0.0, 0.0), |(l, f), x| (l + x.total(), f + x.full()));
    if full <= 0.0 {
        return 0.0;
    }
    let share = (life / full + rise.max(0.0)).min(1.0);
    for x in lives.iter_mut() {
        x.set_share(share);
    }
    share
}

/// What the ground under a machine deals it (docs/24-motion.md, "Water and lava beds
/// kill"): the rate its ground contact last read, which its control system's life update spends
/// first, before its gate (`0x10012a53`–`0x10012a7e`), at the update's own pace
/// ([`crate::critical::LifeUpdate`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroundDamage {
    /// Damage a second: the material record's `+0x1a4` of the last face touched.
    pub rate: f32,
}

impl GroundDamage {
    /// The contact read a face's record: a touched face's rate, or a wet bed's.
    pub fn read(&mut self, rate: f32) {
        self.rate = rate;
    }

    /// The loss a life update `seconds` after the last deals: the rate × the seconds
    /// (`0x1000c7e6`, `0x10012a7e`), nothing under a rate of 0.
    pub fn loss(&self, seconds: f32) -> f32 {
        if self.rate > 0.0 { self.rate * seconds } else { 0.0 }
    }
}

/// Whether a body sphere touches the ground point found under its centre: within √2 r
/// (`Control.dll:0x1001a9f9`).
pub fn touching(ground_point: glam::Vec3, centre: glam::Vec3, r: f32) -> bool {
    (ground_point - centre).length_squared() <= 2.0 * r * r
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use parkan_formats::objects::ResourceRef;

    fn table(points: &[f32]) -> Vec<NodeDamage> {
        points
            .iter()
            .map(|&p| NodeDamage { flags: 0, durability: p, density: 0.0, explosion: ResourceRef::default() })
            .collect()
    }

    #[test]
    fn a_blast_falls_off_with_overlap() {
        // R 7, r 1, d 7: ((7 + 1 - 7) / 14)³ of 370; at d 6 the node is not strictly inside.
        assert!((blast(370.0, 7.0, 1.0, 7.0) - 370.0 / 14.0_f32.powi(3)).abs() < 1e-4);
        assert!((blast(370.0, 7.0, 1.0, 6.0) - 370.0 / 7.0_f32.powi(3)).abs() < 1e-4);
        assert_eq!(blast(370.0, 7.0, 1.0, 8.0), 0.0);
        assert_eq!(blast(370.0, 7.0, 1.0, 4.0), 370.0);
        assert_eq!(blast(370.0, 1.0, 7.0, 5.0), 370.0);
        assert_eq!(blast(370.0, 7.0, 0.0, 1.0), 0.0);
    }

    #[test]
    fn armour_takes_most_off_small_hits_and_nothing_off_big_ones() {
        assert_eq!(armour(100.0, 0.5, 0.0001), 51.0);
        assert_eq!(armour(5000.0, 0.5, 0.0001), 5000.0);
    }

    #[test]
    fn a_round_hits_for_its_own_hit_points_and_its_explosion() {
        assert_eq!(round_hit(1.0, 199.0, 1.0), 200.0);
        assert_eq!(round_hit(0.7, 149.0, 1.0), 105.0);
    }

    /// A blast of `damage` from the origin, as a part's knock-off is offered it.
    fn blow(damage: f32) -> Blow {
        Blow { at: [0.0; 3], along: None, damage }
    }

    /// The small target dummy `r_h_01`: a base, two parts on it and a third on the second,
    /// the parts with a damaged block (docs/26, "What the shipped files give").
    fn dummy() -> Life {
        let parents = vec![None, Some(0), Some(0), Some(2)];
        Life::new(&table(&[500.0, 800.0, 800.0, 600.0]), parents, vec![false; 4], 1.0, 1.0)
            .staged(&[1, 2, 2, 2], &[false; 4])
    }

    #[test]
    fn a_part_draws_its_damaged_block_at_half_life_and_is_knocked_off_at_nothing() {
        let mut life = dummy();
        assert!(life.takt(0.0).is_empty());
        assert!(!life.hit(1, 400.0));
        assert_eq!(
            life.takt(10.0),
            vec![Change::Staged(1)],
            "half its life: the damaged block, and its .exp"
        );
        assert_eq!((life.nodes[1].stage, life.nodes[1].block()), (1, 1));
        assert!(life.strike(1, 400.0, blow(400.0)) && !life.dead);
        assert_eq!(life.takt(20.0), vec![Change::KnockedOff(1)]);
        assert!(life.nodes[1].flying() && !life.nodes[1].hidden(), "it flies, drawn");
        assert!(life.takt(3000.0).is_empty(), "its stage waits while it flies");
        assert_eq!(life.takt(3020.0), vec![Change::Staged(1), Change::Hidden(1)], "then explodes and goes");
        assert!(life.nodes[1].status & STATUS_DOWN != 0);
        assert!(life.takt(4000.0).is_empty(), "once");
    }

    /// The knock-off (`Control.dll:0x100102a0`) takes only a node a hit offered, and only when
    /// the hit's push on it and what still stands under it reaches 1e-5 m/ms: damage × 0.08 over
    /// the mass summed (`0x10010760`), a mass under 1 counting as 1.
    #[test]
    fn a_part_is_knocked_off_only_by_a_hit_that_pushes_it_and_what_stands_under_it() {
        // Not by the burn, which offers nothing: it takes its last stage where it stands.
        let mut life = dummy();
        assert!(life.lose(1, 800.0));
        assert_eq!(life.takt(0.0), vec![Change::Staged(1), Change::Hidden(1)]);

        // `ASd2` and `ASd3` under it, 600 kg and 400 kg: a 100-point hit pushes them at
        // 100 × 0.08 ÷ 1000 = 0.008 m/ms, 8 m/s.
        let mut life = dummy();
        life.masses = vec![2000.0, 300.0, 600.0, 400.0];
        assert!(life.strike(2, 800.0, blow(100.0)));
        assert_eq!(life.takt(0.0), vec![Change::KnockedOff(2)]);
        let launch = &life.launches[0];
        assert_eq!((launch.node, launch.mass, launch.standing.clone()), (2, 1000.0, vec![2, 3]));
        assert!((launch.blow.push(launch.mass) - 0.008).abs() < 1e-7);

        // A child already destroyed weighs nothing in it, and a hit too small to move the rest
        // leaves the node where it is: 0.05 × 0.08 ÷ 600 = 6.7e-6, where 400 kg more would have
        // made it 4e-6 and the 600 alone with a 0.1-point hit 1.3e-5.
        let mut life = dummy();
        life.masses = vec![2000.0, 300.0, 600.0, 400.0];
        assert!(life.strike(3, 600.0, blow(0.01)));
        assert_eq!(life.takt(0.0), vec![Change::Staged(3), Change::Hidden(3)], "2e-6 m/ms: it stays");
        assert!(life.strike(2, 800.0, blow(0.05)));
        assert_eq!(life.takt(10.0), vec![Change::Staged(2), Change::Hidden(2)], "6.7e-6 m/ms: it stays");
        assert!(life.launches.is_empty() && !life.nodes[2].flying());

        // A node offered twice in a tick flies by the first hit that sends it.
        let mut life = dummy();
        life.strike(1, 800.0, blow(5.0));
        life.offer(1, blow(9.0));
        assert_eq!(life.takt(0.0), vec![Change::KnockedOff(1)]);
        assert_eq!(life.launches.iter().map(|l| l.blow.damage).collect::<Vec<_>>(), vec![5.0]);
    }

    /// The life record's `+0xc` is the life as the stage routine last ran (`0x100118ea`), and a
    /// rising stage's hit adds `+0xc − +8`, what the node lost since (`0x100117ac`); a flying
    /// node's routine ends before it writes (`0x10011306`).
    #[test]
    fn a_stage_check_keeps_the_life_and_the_next_one_what_was_lost_since() {
        let mut life = dummy();
        life.takt(0.0);
        life.hit(1, 300.0);
        life.hit(1, 150.0);
        assert_eq!(life.takt(10.0), vec![Change::Staged(1)]);
        assert_eq!((life.nodes[1].lost, life.nodes[1].checked), (450.0, 350.0));
        life.takt(20.0);
        assert_eq!(life.nodes[1].lost, 0.0, "nothing since");
        life.strike(1, 350.0, blow(350.0));
        assert_eq!(life.takt(30.0), vec![Change::KnockedOff(1)]);
        assert_eq!(life.nodes[1].checked, 350.0, "a flying node's check waits");
    }

    #[test]
    fn a_damaged_parent_takes_its_child_down_where_it_stands_and_a_flying_one_carries_it() {
        let mut life = dummy();
        life.hit(2, 400.0);
        assert_eq!(life.takt(0.0), vec![Change::Staged(2), Change::Staged(3), Change::Hidden(3)]);
        assert!(life.nodes[3].destroyed && life.nodes[3].status & STATUS_DOWN != 0);
        assert!(life.takt(10.0).is_empty(), "a node taken down is not knocked off");

        let mut life = dummy();
        life.strike(2, 800.0, blow(800.0));
        assert_eq!(life.takt(0.0), vec![Change::KnockedOff(2)]);
        assert!(
            life.nodes[3].destroyed && life.nodes[3].flying() && !life.nodes[3].hidden(),
            "carried along"
        );
        let mut end = life.takt(3000.0);
        end.sort_by_key(|c| format!("{c:?}"));
        assert_eq!(end, vec![Change::Hidden(2), Change::Hidden(3), Change::Staged(2), Change::Staged(3)]);
    }

    /// A building's repair hands a destroyed node life again (docs/26, "Repair"): it is no longer
    /// destroyed at once, and the next takt puts it back on its parent, lowers its stage and
    /// shows it again; a child brought down with it waits, hidden, for its own share.
    #[test]
    fn a_node_given_life_again_is_put_back_lowered_a_stage_and_shown() {
        let mut life = dummy();
        life.building = true;
        assert!(life.hit(2, 800.0));
        life.takt(0.0);
        assert!(life.nodes[2].hidden() && life.nodes[3].destroyed && life.nodes[3].hidden());
        assert!(life.nodes[3].status & STATUS_DOWN != 0, "brought down with its parent");

        assert_eq!(life.gain(2, 100.0), 100.0);
        assert!(!life.nodes[2].destroyed && life.nodes[2].status & STATUS_DESTROYED == 0);
        assert_eq!(life.takt(10.0), vec![Change::Restored(2)], "its damaged block, shown");
        assert!(!life.nodes[2].hidden() && life.nodes[2].block() == 1);
        assert!(life.nodes[3].destroyed && life.nodes[3].hidden(), "the child keeps its place in line");

        life.gain(2, 700.0);
        assert_eq!(life.takt(20.0), vec![Change::Restored(2)], "whole: its first block");
        assert_eq!(life.gain(3, 600.0), 600.0);
        assert_eq!(life.takt(30.0), vec![Change::Restored(3)]);
        let n = life.nodes[3];
        assert!(!n.hidden() && !n.destroyed && n.status & STATUS_DOWN == 0 && n.stage == 0, "{n:?}");
        assert_eq!(life.gain(3, 5.0), 0.0, "nothing past its maximum");
    }

    #[test]
    fn node_zero_dying_kills_the_object_and_hides_every_part_still_standing() {
        let mut life = dummy();
        life.strike(1, 800.0, blow(800.0));
        life.takt(0.0);
        assert!(life.hit(0, 500.0) && life.dead && life.marked);
        let changes = life.takt(10.0);
        assert!(changes.contains(&Change::Hidden(0)) && changes.contains(&Change::Hidden(2)));
        assert!(changes.contains(&Change::Hidden(3)) && !changes.contains(&Change::Hidden(1)), "{changes:?}");
        assert!(life.nodes[1].flying(), "a part already flying keeps flying");
        assert!(life.nodes.iter().all(|n| n.destroyed && n.life == 0.0));
    }

    /// The hero's chassis `R_H_02`: its body and its eight leg segments carry mesh node flag
    /// `0x200`, and `Base_TL` does not (docs/26, "What the loader takes from the mesh").
    #[test]
    fn a_vital_node_kills_the_object_where_an_ordinary_one_is_only_knocked_off() {
        let parents = vec![None, Some(0), Some(1)];
        let flags = [0x0000_u16, 0x0200, 0x0010];
        let vital: Vec<bool> = flags.iter().map(|f| f & VITAL_NODE_FLAG != 0).collect();
        assert_eq!(vital, vec![false, true, false]);

        // The leaf, flagged 0x10 and nothing the loader reads, is knocked off and flies.
        let mut life = Life::new(&table(&[380.0, 350.0, 300.0]), parents.clone(), vital.clone(), 1.0, 1.0);
        assert!(life.strike(2, 300.0, blow(300.0)) && !life.marked && !life.dead);
        assert_eq!(life.takt(0.0), vec![Change::KnockedOff(2)]);

        // The leg segment above it marks and kills the machine instead; node 0 then takes
        // the whole of its own life ([`crate::combat`]'s `kill`), and the walk takes the rest.
        let mut life = Life::new(&table(&[380.0, 350.0, 300.0]), parents, vital, 1.0, 1.0);
        assert_eq!(life.nodes[1].status, STATUS_VITAL);
        assert!(life.hit(1, 350.0) && life.marked && life.dead);
        life.lose(0, 380.0);
        life.takt(0.0);
        assert!(life.nodes.iter().all(|n| n.destroyed), "the whole machine goes with it");
    }

    #[test]
    fn a_building_whose_node_0_dies_is_only_marked_and_its_shell_stays() {
        // Node 1 hangs off node 0 and dies with it; node 2 is a root of its own; node 0 is
        // never hidden.
        let parents = vec![None, Some(0), None];
        let mut life = Life::new(&table(&[1.0, 40_000.0, 40_000.0]), parents, vec![false; 3], 1.0, 1.0)
            .staged(&[1, 1, 1], &[true, false, false]);
        life.building = true;
        assert!(life.hit(0, 5.0));
        assert!(life.marked && !life.dead, "a shell, not a dead object");
        assert_eq!(life.takt(0.0), vec![Change::Staged(0), Change::Staged(1), Change::Hidden(1)]);
        assert!(!life.nodes[0].hidden(), "never hidden");
        assert!(!life.hit(2, 10_000.0) && life.nodes[2].life == 30_000.0);
        assert!(life.hit(2, 30_000.0) && !life.dead);
        assert_eq!(
            life.takt(10.0),
            vec![Change::Staged(2), Change::Hidden(2)],
            "no part of a building flies"
        );

        let mut unit = Life::new(&table(&[1.0]), vec![None], vec![false], 1.0, 1.0);
        unit.hit(0, 5.0);
        assert!(unit.marked && unit.dead);
    }

    /// A 2 by 2 wall facing -y at `y`, one node of `hit_points`, placed as a building or not.
    fn wall(y: f32, hit_points: f32, building: bool) -> crate::combat::Target {
        use parkan_formats::mesh::{Mesh, NO_SLOT, Node, Slot};
        use parkan_formats::pose::{IDENTITY, Pose};
        let mesh = Mesh {
            name: "wall".into(),
            positions: vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 2.0], [-1.0, 0.0, 2.0]],
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            nodes: vec![Node {
                name: "wall".into(),
                flags: 0,
                parent: 0xFFFF,
                anim_start: 0xFFFF,
                fallback_key: 0,
                slot_index: std::array::from_fn(|k| if k == 0 { 0 } else { NO_SLOT }),
            }],
            slots: vec![Slot {
                first_triangle: 0,
                triangle_count: 2,
                first_batch: 0,
                batch_count: 0,
                aabb_min: [-1.0, 0.0, 0.0],
                aabb_max: [1.0, 0.0, 2.0],
                sphere: [0.0, 0.0, 1.0, 1.5],
                area: 0.0,
                volume: 0.0,
            }],
            batches: Vec::new(),
            face_two_sided: Vec::new(),
            face_flags: vec![0, 0],
            face_normals: vec![[0.0, -1.0, 0.0]; 2],
            face_links: Vec::new(),
            keys: Vec::new(),
            frame_map: Vec::new(),
            frame_count: 0,
            sphere: None,
            corners: None,
            room_lights: Vec::new(),
        };
        let mut life = Life::new(&table(&[hit_points]), vec![None], vec![false], 1.0, 1.0);
        life.building = building;
        let at = Vec3::new(20.0, y, 0.0);
        let pose = Pose { translation: [20.0, f64::from(y), 0.0], ..IDENTITY };
        crate::combat::Target {
            parts: vec![crate::combat::Part {
                mesh: std::rc::Rc::new(mesh),
                nodes: vec![pose],
                scale: 1.0,
                life: Some(life),
                portals: std::rc::Rc::default(),
                host: None,
            }],
            centre: at + Vec3::Z,
            radius: 1.5,
            alive: true,
            position: at,
            velocity: Vec3::ZERO,
            aim: at,
            aim_radius: 1.0,
            shield: None,
            agent_sphere: (at + Vec3::Z, 1.5),
            construction: None,
            bubble_floor: None,
            level_ratio: 1.0,
            devices: Vec::new(),
            gear: Vec::new(),
            life_update: crate::critical::LifeUpdate::default(),
        }
    }

    #[test]
    fn a_dead_buildings_shell_stays_in_the_world_and_still_stops_rounds() {
        use crate::combat::{Combat, Event, RoundKind};
        use parkan_formats::exp::{Explosion, HIT_DIRECT};
        let laser = RoundKind {
            name: "bl_h_01".into(),
            top_speed: 10_000.0,
            range: 1000.0,
            radius: 0.12,
            hit_points: 249.0,
            hit: Some(Explosion {
                kind: HIT_DIRECT,
                damage: 1.0,
                radius: 1.0,
                values: [1.0; 2],
                placement: 7,
                slots: Vec::new(),
            }),
            range_end: None,
            ..RoundKind::default()
        };
        let g = crate::ground::tests::floor();
        let mut c = Combat { kinds: vec![laser], targets: vec![wall(30.0, 1.0, true)], ..Default::default() };
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        for _ in 0..2 {
            c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
            let events = c.tick(1.0 / 60.0, &g);
            assert!(events.iter().any(|e| matches!(e, Event::Struck { target: Some(0), .. })), "{events:?}");
            assert!(!events.iter().any(|e| matches!(e, Event::Killed { .. })), "a building is never killed");
        }
        let life = c.targets[0].parts[0].life.as_ref().unwrap();
        assert!(life.marked && life.nodes[0].destroyed && c.targets[0].alive);

        // A unit in its place dies at the first hit and lets the next round by.
        c.targets = vec![wall(30.0, 1.0, false)];
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        assert!(c.tick(1.0 / 60.0, &g).iter().any(|e| matches!(e, Event::Killed { target: 0 })));
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        assert!(c.tick(1.0 / 60.0, &g).iter().any(|e| matches!(e, Event::Gone { .. })));
    }

    #[test]
    fn the_level_ratio_scales_every_nodes_life() {
        let life = Life::new(&table(&[500.0]), vec![None], vec![false], 1.0, 0.7);
        assert_eq!(life.nodes[0].max, 350.0);
    }

    #[test]
    fn a_ground_loss_takes_a_share_of_every_node_and_kills_them_all_at_the_total() {
        // The hero's two models, 2881 and 4474, with a node in each vital to nothing.
        let mut chassis = Life::new(&table(&[881.0, 2000.0]), vec![None, Some(0)], vec![false; 2], 1.0, 1.0);
        let mut turret = Life::new(&table(&[4000.0, 474.0]), vec![None, None], vec![false; 2], 1.0, 1.0);
        chassis.armour = Some((0.5, 0.0001));
        for _ in 0..2 {
            let gone = share_loss(&mut [&mut chassis, &mut turret], 2500.0);
            assert!(gone.iter().all(Vec::is_empty) && !chassis.dead && !turret.dead);
        }
        let left = chassis.total() + turret.total();
        assert!((left - 2355.0).abs() < 0.1, "no armour asked: {left}");
        assert!((chassis.nodes[1].life / chassis.nodes[0].life - 2000.0 / 881.0).abs() < 1e-3);
        let gone = share_loss(&mut [&mut chassis, &mut turret], 2500.0);
        assert_eq!(gone, vec![vec![0, 1], vec![0, 1]]);
        assert!(chassis.dead && turret.dead && chassis.total() == 0.0);
    }

    #[test]
    fn a_docks_repair_raises_the_whole_units_life_share_and_brings_a_destroyed_part_back() {
        // A tenth of full life a second, so ten seconds from nothing to full (docs/27).
        let mut chassis = Life::new(&table(&[881.0, 2000.0]), vec![None, Some(0)], vec![false; 2], 1.0, 1.0)
            .staged(&[2, 2], &[false; 2]);
        let mut turret = Life::new(&table(&[4000.0, 474.0]), vec![None, None], vec![false; 2], 1.0, 1.0);
        chassis.strike(1, 2000.0, blow(2000.0));
        chassis.takt(0.0);
        assert!(chassis.nodes[1].destroyed && chassis.nodes[1].flying() && !chassis.flights.is_empty());
        let full = chassis.full() + turret.full();
        let share = raise_life_share(&mut [&mut chassis, &mut turret], 0.1);
        let left = (full - 2000.0) / full;
        assert!((share - (left + 0.1)).abs() < 1e-4, "a tenth of full life on: {share}");
        assert!((chassis.total() + turret.total() - share * full).abs() < 0.1);
        assert!(!chassis.nodes[1].destroyed && !chassis.nodes[1].flying(), "the part is back");
        assert!(!chassis.nodes[1].hidden() && chassis.flights.is_empty());
        assert_eq!(chassis.nodes[1].stage, 0, "and draws its whole block again");
        // A dead unit's every node comes back, and it is neither marked nor dead.
        let mut life = dummy();
        life.hit(0, 500.0);
        life.takt(0.0);
        assert!(life.dead && life.marked && life.nodes.iter().all(|n| n.destroyed));
        for _ in 0..10 {
            raise_life_share(&mut [&mut life], 0.1);
        }
        assert!(!life.dead && !life.marked && life.nodes.iter().all(|n| n.life == n.max && n.stage == 0));
        assert_eq!(raise_life_share(&mut [&mut life], 0.1), 1.0, "and it stops at full");
        assert_eq!(raise_life_share(&mut [], 0.1), 0.0, "with nothing to repair");
    }

    #[test]
    fn the_ground_deals_its_rate_times_the_seconds_and_a_body_touches_within_root_two_radii() {
        let mut g = GroundDamage::default();
        assert_eq!(g.loss(0.25), 0.0);
        g.read(10_000.0);
        assert!((g.loss(0.25) - 2500.0).abs() < 1e-3, "rate × the seconds since the last");
        g.read(-1.0);
        assert_eq!(g.loss(0.25), 0.0);
        let wide = glam::Vec3::new(0.0, 0.0, 2.0);
        assert!(touching(glam::Vec3::ZERO, wide, 1.5) && !touching(glam::Vec3::ZERO, wide, 1.4));
    }

    /// A Large Factory's pod room (`fr_b_plant`, docs/26, "Hit points"): the hull `o03` of 80,000
    /// and two stages, a floor of 0 hit points under it that copies its fraction and its stage
    /// (mesh flags `0x445`), a door of 5,000 on the floor, the pod (`0x451`) on the floor, and the
    /// side room `o01`'s floor `i06`, which copies its fraction alone.
    fn pod_room() -> Life {
        let parents = vec![None, Some(0), Some(1), Some(1), Some(0)];
        let mut life =
            Life::new(&table(&[80_000.0, 0.0, 5_000.0, 0.0, 0.0]), parents, vec![false; 5], 1.0, 1.0)
                .staged(&[2, 1, 1, 1, 1], &[true, false, false, false, false])
                .copying(&[0x104, 0x445, 0xd1, 0x451, 0x400]);
        life.building = true;
        life
    }

    /// A node of 0 hit points is never damaged: the clamped life equals the old, so the change
    /// returns before the destroyed bit (`0x10010fbf`-`0x10010fca`). It copies its parent instead
    /// (`0x1001130e`-`0x10011344`): its stage, so it takes its last as soon as the hull shows its
    /// damaged block, is hidden and hands its own children minus their life; and its fraction,
    /// which is what a device on it reads.
    #[test]
    fn a_node_of_no_hit_points_is_never_damaged_and_goes_with_the_parent_it_copies() {
        let mut life = pod_room();
        assert_eq!((life.nodes[1].status, life.nodes[3].status, life.nodes[4].status), (0xc, 0xc, 0x4));
        assert!(!life.hit(1, 1.0e9) && !life.hit(3, 1.0e9), "no hit takes anything");
        assert!(loss_from_last(&mut [&mut life], &[(0, 1), (0, 3)], 1.0e9).is_empty(), "nor the burn");
        assert!(life.takt(0.0).is_empty());
        assert!(life.nodes.iter().all(|n| !n.destroyed && !n.hidden()));

        // Over half its life the hull is whole, and so is all it holds up.
        life.hit(0, 30_000.0);
        assert!(life.takt(10.0).is_empty());
        assert!((life.nodes[3].fraction() - 0.625).abs() < 1e-6, "the pod reads the hull's fraction");

        // At its damaged block the floor takes its one stage: hidden, its door taken with it.
        life.hit(0, 20_000.0);
        let changes = life.takt(20.0);
        for c in
            [Change::Staged(0), Change::Staged(1), Change::Hidden(1), Change::Hidden(2), Change::Hidden(3)]
        {
            assert!(changes.contains(&c), "{c:?} in {changes:?}");
        }
        assert!(!changes.contains(&Change::Hidden(0)), "the hull is never hidden");
        assert!(life.nodes[2].destroyed && !life.nodes[1].destroyed && !life.nodes[3].destroyed);
        assert!(
            (life.nodes[3].fraction() - 0.375).abs() < 1e-6,
            "a pod still at work: {}",
            life.nodes[3].fraction()
        );
        assert!(!life.nodes[4].hidden(), "a node copying the fraction alone waits for 0");

        // The hull gone: every fraction below it reads 0.
        assert!(life.hit(0, 1.0e9) && life.marked && !life.dead);
        let changes = life.takt(30.0);
        assert!(changes.contains(&Change::Hidden(4)), "{changes:?}");
        assert_eq!([life.nodes[3].fraction(), life.nodes[4].fraction()], [0.0, 0.0]);

        // A dock's share back shows them again at the next walk.
        raise_life_share(&mut [&mut life], 1.0);
        let changes = life.takt(40.0);
        assert!(
            changes.contains(&Change::Restored(1)) && changes.contains(&Change::Restored(4)),
            "{changes:?}"
        );
        assert!(!life.nodes[1].hidden() && life.nodes[3].fraction() == 1.0);
    }

    /// The burn's loss comes off the last node first and node 0 last, each node emptied before
    /// the one before it is touched, and it is held to what is left (`0x10010d87`–`0x10010e07`).
    #[test]
    fn the_burn_takes_its_loss_from_the_last_node_down() {
        // A generator's shape: node 0 of one hit point under parts of thousands.
        let mut life =
            Life::new(&table(&[1.0, 400.0, 300.0]), vec![None, Some(0), Some(0)], vec![false; 3], 1.0, 1.0);
        life.building = true;
        let order = [(0, 0), (0, 1), (0, 2)];
        assert!(loss_from_last(&mut [&mut life], &order, 100.0).is_empty());
        assert_eq!([life.nodes[0].life, life.nodes[1].life, life.nodes[2].life], [1.0, 400.0, 200.0]);
        assert_eq!(loss_from_last(&mut [&mut life], &order, 250.0), vec![(0, 2)]);
        assert_eq!([life.nodes[0].life, life.nodes[1].life], [1.0, 350.0], "the last emptied first");
        assert!(!life.marked, "node 0 goes last");
        assert_eq!(loss_from_last(&mut [&mut life], &order, 10_000.0), vec![(0, 1), (0, 0)]);
        assert!(life.marked && !life.dead, "node 0 gone: a building is marked, not dead");
        assert!(loss_from_last(&mut [&mut life], &order, 10.0).is_empty(), "nothing left to take");
    }
}
