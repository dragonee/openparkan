//! A building's doors and its control pod: `CBuilding` files its controller's class-12
//! items as doors and its class-13 items as computers, opens a door for a unit standing on
//! it nearby, and fires its capture when a unit stands in the first computer's zone until
//! it has opened. See `docs/24-motion.md`, "Walking into a building", and
//! `docs/27-ownership.md`, "Capture".
//!
//! Every other component that names channels is an item too, and nothing files those: the
//! controller's own time driver steps them from the switch word the record carries
//! (`docs/28-chassis.md`, "Every component is stepped, not only a device"). That is what
//! turns a mine's rotors, the Main Teleport's rings, the energy bridge's hub and, once, a
//! tower's mast.

use glam::Vec3;
use parkan_formats::control::{Controller, GUN_TYPE, TURRET_TYPE};
use parkan_formats::mission::{self, Mission};
use parkan_formats::pose::Pose;
use parkan_sim::combat::{Part, Target};
use parkan_sim::device::{Item, Motion};
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;

/// The item classes `CBuilding` files as doors and as computers (`Terrain.dll:0x100580b0`).
/// Those two are the only classes it looks for; every other component the controller holds
/// is left to the time driver, which steps whatever names a channel.
pub const DOOR_TYPE: i32 = 12;
pub const COMPUTER_TYPE: i32 = 13;
/// An open door nothing holds closes this long after it opened (`CBuilding::SendMsg`,
/// `0x10057550`).
pub const DOOR_CLOSE_MS: f64 = 5000.0;
/// A pod that has closed can fire again this long after (docs/27, "Capture").
pub const POD_REARM_MS: f64 = 5000.0;
/// The pod's zone across the ground: this share of its part's bounding radius
/// (`0x10059d80`).
pub const POD_ZONE_SHARE: f32 = 0.8;

/// Where a door or a pod is in its stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Shut,
    Opening,
    Open,
    Closing,
}

/// A unit standing on a building: the hero, or the robot that is target `t`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Child {
    Hero,
    Robot(usize),
}

/// A child's position, and its bounding sphere: the doors measure the sphere, and the pod
/// its centre (`Terrain.dll:0x10059ff1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub child: Child,
    pub position: Vec3,
    pub centre: Vec3,
    pub radius: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    pub item: Item,
    /// The nodes its channels play.
    pub nodes: Vec<usize>,
    pub phase: Phase,
    pub opened_ms: f64,
    pub held: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pod {
    pub item: Item,
    /// The first node its item plays (`Terrain.dll:0x100583a2`), whose sphere the zone is
    /// measured across the ground by.
    pub node: usize,
    pub phase: Phase,
    /// Who switched it on, and whether its capture has fired for them.
    pub occupant: Option<Child>,
    pub fired: bool,
    pub closed_ms: f64,
}

/// One building's doors and pod, on the part whose controller carries them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Building {
    pub target: usize,
    pub part: usize,
    /// The placement, the part's mount and the object's scale its nodes are posed from.
    pub place: Pose,
    pub mount: Pose,
    pub scale: f32,
    pub doors: Vec<Door>,
    pub pod: Option<Pod>,
    /// Every other component that names channels, stepped from the switch word its record
    /// carries: the nine class-26 and two class-29 records the install ships
    /// ([`running_items`]).
    pub running: Vec<Item>,
    /// The parts bolted to it whose own controllers play their nodes: its deflector.
    pub fitted: Vec<Fitted>,
    /// The pod's zone: its node's sphere at rest, as placed.
    pub zone: Option<(Vec3, f32)>,
    /// The controller's channels, which the items name.
    controller: Controller,
}

/// A part bolted to a building's own, and the items of its own controller that play its nodes.
///
/// An external part's components are appended to the building's one control system and stepped
/// with the rest (docs/28, "A fitted part takes over its slot"), so a building's deflector
/// turns: the component of each of the eleven `u_*_def_*` parts, class 21 and the plain base item
/// (`Control.dll:0x1002d599`), plays node 1 round its four frames at 0.5 turns a second. Its
/// turret, and what hangs from that, are an emplacement's ([`crate::robot::devices`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fitted {
    pub part: usize,
    /// Each item, and the node its component is on.
    pub items: Vec<(Item, Option<usize>)>,
}

impl Fitted {
    /// What `controller` plays on part `part`, if it plays anything and carries no turret or gun.
    fn of(part: usize, controller: &Controller) -> Option<Fitted> {
        if controller.components.iter().any(|c| matches!(c.type_id, TURRET_TYPE | GUN_TYPE)) {
            return None;
        }
        let items: Vec<(Item, Option<usize>)> = running_items(controller)
            .into_iter()
            .map(|item| {
                let node = usize::try_from(controller.components[item.component].node).ok();
                (item, node)
            })
            .collect();
        (!items.is_empty()).then_some(Fitted { part, items })
    }

    /// The value the items' channels give node `node`, if one plays it.
    fn value(&self, node: usize) -> Option<f32> {
        played(self.items.iter().map(|(item, _)| item), node).map(|(_, v)| v)
    }
}

/// The first channel of `items` that plays node `node`, and its value.
fn played<'a>(
    items: impl Iterator<Item = &'a Item>,
    node: usize,
) -> Option<(&'a parkan_formats::control::Channel, f32)> {
    items
        .flat_map(|item| item.channels.iter().zip(&item.now))
        .find(|(c, _)| c.node == node as i32)
        .map(|(c, &v)| (c, v))
}

/// What a building tick asks of the play: the pod fired for a child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fired {
    pub target: usize,
    pub child: Child,
}

/// How many of a part's nodes both its mesh and its pose list hold.
fn mesh_nodes(part: &Part) -> usize {
    part.mesh.nodes.len().min(part.nodes.len())
}

/// A controller's items of `class`, switched off as `CBuilding` files them.
///
/// The filing (`Terrain.dll:0x100580b0`) hands every door's item and the **first** computer's
/// switch word 2 through `IItemManager` slot 6 (`Control.dll:0x1002ed30`, property `0x600`;
/// `Terrain.dll:0x10058532`, `0x100585a1`), the word its own timed close sends
/// (`0x1005766d`), and marks the door closing and the computer idle. A word of 2 runs the
/// progress back from its 0, which is at an end at once, so the item holds 0 and clears its
/// word: shut and still (docs/24, "Walking into a building").
fn items(controller: &Controller, class: i32) -> Vec<Item> {
    controller
        .components
        .iter()
        .enumerate()
        .filter(|(_, c)| c.type_id == class)
        .map(|(i, c)| {
            let mut item = Item::new(i, c, &controller.channels);
            item.state = 0;
            item
        })
        .collect()
}

/// An item of class `class` as its owner's behaviour leaves it within its first place tick.
///
/// **A class-29 item is switched to open, whatever word its record gave it.** `MBehaviour`'s
/// place set files its control system's items by class into lists of its own, class 29 among
/// them (`Behavior.dll:0x100187e1`, the list at the set's `+0x70`), and the first time its
/// tick runs -- on its own timer, 64 to 128 ms in, and before the takt returns for a neutral
/// clan -- it sends each of them switch word **1** through `IItemManager` slot 6 and latches
/// (`+0xad`, `0x1001982b`-`0x1001985e`). The fire control asks the same again every takt
/// through the latched setter (`0x100199b0`, called at `0x10024211` with 1), which sends
/// nothing while the latch holds; the setter's other arm sends 2, and nothing calls it with 0.
///
/// So the word 9 the two towers' records carry -- open and **bouncing** (`0x10020ae4`) -- is
/// replaced by 1, open with no end mode, five seconds before the progress first reaches an
/// end: the mast comes up once, holds, and the word clears (docs/28, "What stops a tower's
/// mast at the top"). The 64 to 128 ms the word stays 9 move the progress exactly as 1 does,
/// so the item is started on 1 here. *Measured*: the install's class-29 records are those two,
/// and they are the only records of its 1066 whose word bounces.
pub fn started(mut item: Item, class: i32) -> Item {
    if class == parkan_formats::control::MAST_TYPE {
        item.switch(true);
    }
    item
}

/// The controller's items that run by themselves: every component that names a channel and
/// that `CBuilding` does not switch -- every one but a door and the first computer -- in the
/// switch word its own record gives it (`Control.dll:0x10021d86`, else the constructor's 5).
///
/// The component factory (`0x1002d4b0`) files **every** class it builds in the controller's
/// timed list, and the time driver (`0x1002d260`) runs each one's update, so a class the
/// owner never looks at still steps its channels. *Measured*: across the 1066 component
/// records the install ships, the classes that name channels and that nothing else here
/// drives are **26** -- nine records, the three mines' rotors, the Main Teleport's twenty-eight
/// rings and `fr_e_brige`'s hub -- and **29**, two records, the Small and Large Towers' masts.
/// Class 26 is a plain base item (case 11 of the factory) and class 29 falls to its default
/// case, which is the base item too.
///
/// A **second computer** runs as well. The filing switches only the first of the computer list
/// (`Terrain.dll:0x1005858e`, index 0), and `CBuilding::SendMsg` drives only that one
/// (`0x100577ad`), so the other keeps the constructor's 5 and wraps for ever. *Measured*: 18 of
/// `fortif.rlb`'s 30 controllers carry two class-13 records, each second one on a single node
/// beside the first's -- the Outpost's `o04` beside its pod `o03` -- and 10 of those 18
/// channels wrap.
pub fn running_items(controller: &Controller) -> Vec<Item> {
    let first_computer = controller.components.iter().position(|c| c.type_id == COMPUTER_TYPE);
    controller
        .components
        .iter()
        .enumerate()
        .filter(|&(i, c)| c.type_id != DOOR_TYPE && Some(i) != first_computer && !c.entries.is_empty())
        .map(|(i, c)| started(Item::new(i, c, &controller.channels), c.type_id))
        .collect()
}

/// A door part's capsule, two points and a radius (`IJointMesh` slot 5, `AniMesh.dll:0x1000fd60`,
/// asked by `Terrain.dll:0x1005a27f`), from the eight corners of the node's level-0 box in the
/// world as `IJointMesh` slot 4 gives them. It runs along whichever of the box diagonal's world
/// x, y and z is largest -- z when it is at least both others, else x when it is at least y,
/// else y -- from the centre of the box's face at the upper end of that axis to the centre of
/// the face at the lower, and it is as wide as the upper centre is far from the last corner.
///
/// The corners are numbered as `0x10011850` lays them out: 0 the minimum and 7 the maximum,
/// 1 (x), 2 (x, y), 3 (y), 4 (y, z), 5 (z) and 6 (x, z) taking the maximum on the axes named.
pub fn capsule(corners: &[Vec3; 8]) -> (Vec3, Vec3, f32) {
    let c = corners;
    let e = c[7] - c[0];
    let (upper, lower) = if e.z >= e.x && e.z >= e.y {
        (c[5] + c[7], c[0] + c[2])
    } else if e.x >= e.y {
        (c[1] + c[7], c[0] + c[4])
    } else {
        (c[3] + c[7], c[0] + c[6])
    };
    let (a, b) = (upper * 0.5, lower * 0.5);
    (a, b, a.distance(c[7]))
}

/// How far `p` lies from the segment `a`-`b`.
pub fn to_segment(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t =
        if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// The controller of one part of a placed object, if its record names one.
fn part_controller(assembly: &mut Assembly, part: &crate::assembly::Part) -> Option<Controller> {
    let slot = assembly.library.record_slot(assembly.library.get(&part.record), "ctl", 0)?;
    let data = assembly.archive(&slot.library)?.read_name(&slot.member).ok()?;
    parkan_formats::control::parse(data, &slot.member).ok()
}

impl Building {
    /// Mission object `object`, target `target`, if one of its parts' controllers has a door
    /// or a computer. Doors are every class-12 item; the pod is the file's first class-13
    /// item (`Terrain.dll:0x100583a2`).
    pub fn load(
        assembly: &mut Assembly,
        mission: &Mission,
        object: usize,
        target: usize,
    ) -> Option<Building> {
        let placed = mission.objects.get(object).filter(|o| o.kind == mission::KIND_BUILDING)?;
        let parts = assembly.parts(placed.kind, &placed.path);
        for (p, part) in parts.iter().enumerate() {
            let Some(controller) = part_controller(assembly, part) else { continue };
            let doors: Vec<Door> = items(&controller, DOOR_TYPE)
                .into_iter()
                .map(|item| Door {
                    nodes: item.channels.iter().filter_map(|c| usize::try_from(c.node).ok()).collect(),
                    item,
                    phase: Phase::Shut,
                    opened_ms: 0.0,
                    held: false,
                })
                .collect();
            let pod = items(&controller, COMPUTER_TYPE).into_iter().next().map(|item| Pod {
                node: item
                    .channels
                    .iter()
                    .find_map(|c| usize::try_from(c.node).ok())
                    .unwrap_or(controller.components[item.component].node.max(0) as usize),
                item,
                phase: Phase::Shut,
                occupant: None,
                fired: false,
                closed_ms: f64::NEG_INFINITY,
            });
            let running = running_items(&controller);
            if doors.is_empty() && pod.is_none() && running.is_empty() {
                continue;
            }
            let fitted = parts
                .iter()
                .enumerate()
                .filter(|(_, x)| x.host == p as i32)
                .filter_map(|(f, x)| Fitted::of(f, &part_controller(assembly, x)?))
                .collect();
            let half = f64::from(placed.rotation) / 2.0;
            return Some(Building {
                target,
                part: p,
                place: Pose {
                    translation: placed.position.map(f64::from),
                    rotation: [half.cos(), 0.0, 0.0, half.sin()],
                },
                mount: part.pose,
                scale: placed.placed_scale(),
                doors,
                pod,
                running,
                fitted,
                zone: None,
                controller,
            });
        }
        None
    }

    /// The frame node `node` plays from the items' channels, if one drives it.
    fn frame(&self, node: usize) -> Option<f64> {
        played(self.own_items(), node).map(|(c, v)| f64::from(c.frame(v)))
    }

    /// The items of the building's own controller: its doors', its pod's and the rest.
    fn own_items(&self) -> impl Iterator<Item = &Item> {
        let door = self.doors.iter().map(|d| &d.item);
        door.chain(self.pod.iter().map(|p| &p.item)).chain(&self.running)
    }

    /// The animation value of node `node` of part `part`, `IAnimation` slot 9's
    /// (`AniMesh.dll:0x10005600`): what the channel that plays it last gave it, which an effect
    /// in time modes 4, 16 and 17 reads (docs/11, "Time mode 4 is a node's animation value").
    pub fn node_value(&self, part: usize, node: usize) -> Option<f32> {
        if part == self.part {
            return played(self.own_items(), node).map(|(_, v)| v);
        }
        self.fitted.iter().find(|f| f.part == part)?.value(node)
    }

    /// Step the items of the parts bolted to it at `now_ms`, `alive` saying whether a part's
    /// node has life left, without which its item does nothing (`Control.dll:0x10021820`).
    /// Returns whether any of their channels moved.
    pub fn turn_fitted(&mut self, now_ms: f64, alive: impl Fn(usize, usize) -> bool) -> bool {
        let mut moved = false;
        for f in &mut self.fitted {
            for (item, node) in &mut f.items {
                let before = item.now.clone();
                item.tick(now_ms, &Motion::default(), node.is_none_or(|n| alive(f.part, n)));
                moved |= item.now != before;
            }
        }
        moved
    }

    /// Pose the building's own part where its items have their channels now, as the placement
    /// poses a building at rest ([`crate::battle::Battle::load`]), and carry every part that
    /// hangs on one of its nodes along with it.
    ///
    /// **A building never stands at its mesh's rest pose where an item plays a node.** A
    /// channel plays its node between its own two frames, and from an item's first step the
    /// node is at the channel's first: a door and the first computer are filed with word 2
    /// (`Terrain.dll:0x10058532`, `0x100585a1`), which holds the progress at 0, clears the word
    /// and still sends every channel that 0 (`Control.dll:0x10020a87`-`0x10020b93`), which a
    /// channel flagged 2 plays as 1 (`0x10009950`). *Measured* over `fortif.rlb`'s 21 control
    /// pods, each through the entry that plays its glass canopy, faces flagged `0x20` in a
    /// two-sided batch: on 19 the canopy rests **down** on the pod's floor, hangs 5.5 to 5.9 m
    /// **up** at the shut end (8.7 on the hangar) and is down again at the open one -- the Small
    /// Mine's among them, its channel flagged 2, and the three factories', their second entry's;
    /// the Small Generator's rests up, and the main teleport's waits under its pad's floor and
    /// rises as it opens (docs/24, "A pod's canopy and a mover too tall for it"). So a pod waits
    /// with its canopy up, and "opening" for whoever stands in its zone lowers it over them. The
    /// play poses every building once as it loads for that, before its faces are taken: a mover's
    /// pair does not pass `0x20` ([`parkan_sim::solid`]), and a canopy left down at rest is a
    /// glass box round the pod.
    pub fn pose(&self, parts: &mut [Part], posed_elsewhere: impl Fn(usize) -> bool) {
        let Some(own) = parts.get(self.part) else { return };
        let (mesh, count) = (own.mesh.clone(), mesh_nodes(own));
        for (n, node) in parts[self.part].nodes.iter_mut().enumerate().take(count) {
            let world = mesh.world_pose_by(n, |k| match self.frame(k) {
                Some(frame) => mesh.pose_at(k, frame),
                None => mesh.local_pose(k),
            });
            let mut local = self.mount.compose(&world);
            local.translation = local.translation.map(|v| v * f64::from(self.scale));
            *node = self.place.compose(&local);
        }
        self.carry(parts, &posed_elsewhere);
    }

    /// Repose every part that hangs on a node this building plays, and everything hanging on
    /// those in turn: a tower's turret, its guns, its radar and its deflector all stand on
    /// nodes of the mast its class-29 item raises, and a part left where the assembly mounted
    /// it stays behind in the ground.
    ///
    /// A hosted part's nodes are its host's socket, less the part's own root pose, times the
    /// node's place in its mesh -- the chain [`crate::robot::Robot::part_pose`] walks for a
    /// warbot's turret and guns.
    fn carry(&self, parts: &mut [Part], posed_elsewhere: &impl Fn(usize) -> bool) {
        for p in 0..parts.len() {
            let Some((host, socket)) = parts[p].host else { continue };
            if host >= p || posed_elsewhere(p) || (host != self.part && !self.carried(parts, host)) {
                continue;
            }
            let Some(&mount) = parts[host].nodes.get(socket) else { continue };
            let mesh = parts[p].mesh.clone();
            let root = mesh.root_pose().invert();
            let scale = f64::from(parts[p].scale);
            let turned = self.fitted.iter().find(|f| f.part == p);
            let frame = |node: usize| {
                let (c, v) = played(turned?.items.iter().map(|(item, _)| item), node)?;
                Some(f64::from(c.frame(v)))
            };
            for n in 0..mesh_nodes(&parts[p]) {
                let world = mesh.world_pose_by(n, |k| match frame(k) {
                    Some(frame) => mesh.pose_at(k, frame),
                    None => mesh.local_pose(k),
                });
                let mut own = root.compose(&world);
                own.translation = own.translation.map(|v| v * scale);
                parts[p].nodes[n] = mount.compose(&own);
            }
        }
    }

    /// Whether part `p` hangs, through however many hosts, on the building's own part.
    fn carried(&self, parts: &[Part], p: usize) -> bool {
        let mut at = p;
        for _ in 0..parts.len() {
            match parts[at].host {
                Some((host, _)) if host < at => at = host,
                _ => return at == self.part,
            }
            if at == self.part {
                return true;
            }
        }
        false
    }

    /// Whether any of its items plays a node of its mesh, so the part has to be drawn node
    /// by node rather than as one model at rest: without this the energy bridge's three turning
    /// arms stand still while the rays hung on them sweep.
    pub fn plays_nodes(&self) -> bool {
        self.own_items().any(|item| !item.channels.is_empty()) || !self.fitted.is_empty()
    }

    /// Whether node `node` is a door's that is open, whose faces let units through
    /// (`IBuilding` slot 17, `AniMesh.dll:0x1000dd13`).
    pub fn open_door_node(&self, node: usize) -> bool {
        self.doors.iter().any(|d| d.phase == Phase::Open && d.nodes.contains(&node))
    }

    /// Whether the door that plays node `node` lets a hall-way link through that asks it to be
    /// open and still, the mask every shipped gate carries (`ArealMap.dll:0x10009b40`, asked by
    /// `MHallWay` slot 15): an item whose own node's life fraction reads 0 is taken as still at
    /// the open end, whatever it holds (`0x10009b9c`-`0x10009bc2`, property `0x52`, its node's
    /// fraction), and any other as its building counts it. So a link through a door whose node is
    /// gone is open at once, and the door, whose item no longer steps, is never asked to move.
    pub fn gate_passes(&self, part: &Part, node: usize) -> bool {
        self.doors
            .iter()
            .filter(|d| d.nodes.contains(&node))
            .any(|d| d.phase == Phase::Open || !self.item_alive(part, &d.item))
    }

    /// Open the door that plays node `node`, as the hall-way link that names the node asks
    /// (`MHallWay` slot 16, `ArealMap.dll:0x1000b170`, through `IBuilding` slot 14): one shut or
    /// closing starts opening, and one opening or open is left as it is.
    pub fn open_door(&mut self, node: usize) {
        for d in self.doors.iter_mut().filter(|d| d.nodes.contains(&node)) {
            if matches!(d.phase, Phase::Shut | Phase::Closing) {
                d.item.switch(true);
                d.phase = Phase::Opening;
            }
        }
    }

    /// A node's level-0 box in the world, the eight corners [`capsule`] numbers, from `part`'s
    /// poses: the variant its stage draws, as `IJointMesh` slot 4 takes it (`0x100124d0` with
    /// level 0 and variant -1), and none once the node is hidden.
    pub fn corners(part: &Part, node: usize) -> Option<[Vec3; 8]> {
        let slot = part.mesh.slots.get(usize::from(part.slot(node)?))?;
        let pose = part.nodes.get(node)?;
        let (lo, hi) = (slot.aabb_min, slot.aabb_max);
        let pick = [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1), (1, 0, 1), (1, 1, 1)];
        Some(pick.map(|(x, y, z)| {
            let at = [[lo[0], hi[0]][x], [lo[1], hi[1]][y], [lo[2], hi[2]][z]];
            let w = pose.apply(at.map(|v| f64::from(v * part.scale)));
            Vec3::new(w[0] as f32, w[1] as f32, w[2] as f32)
        }))
    }

    /// A node's level-0 slot sphere in the world, from `part`'s poses.
    fn sphere(part: &Part, node: usize) -> Option<(Vec3, f32)> {
        let slot = part.mesh.slots.get(usize::from(part.mesh.nodes.get(node)?.slot_index[0]))?;
        let pose = part.nodes.get(node)?;
        let [cx, cy, cz, r] = slot.sphere;
        let c = pose.apply([cx, cy, cz].map(|v| f64::from(v * part.scale)));
        Some((Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32), r * part.scale))
    }

    /// Keep the pod's zone from `part`'s nodes as placed, before anything plays them.
    pub fn place_zone(&mut self, part: &Part) {
        self.zone = self.pod.as_ref().and_then(|p| Self::sphere(part, p.node));
    }

    /// The pod's zone's centre in the world.
    pub fn pod_centre(&self, _part: &Part) -> Option<Vec3> {
        self.zone.map(|z| z.0)
    }

    /// The heights the pod's zone lies between: the z of the first and last corners of its
    /// node's parent's level-0 box, the current damage variant's, in the world
    /// (`Terrain.dll:0x10059ec8`, `IJointMesh` slot 4).
    pub fn zone_heights(&self, part: &Part) -> Option<(f32, f32)> {
        let pod = self.pod.as_ref()?;
        let parent = usize::from(part.mesh.nodes.get(pod.node)?.parent);
        let node = part.mesh.nodes.get(parent)?;
        let slot = part
            .slot(parent)
            .or_else(|| Some(node.slot_index[0]).filter(|&s| s != parkan_formats::mesh::NO_SLOT))?;
        let slot = part.mesh.slots.get(usize::from(slot))?;
        let pose = part.nodes.get(parent)?;
        let z = |corner: [f32; 3]| pose.apply(corner.map(|v| f64::from(v * part.scale)))[2] as f32;
        let (a, b) = (z(slot.aabb_min), z(slot.aabb_max));
        Some((a.min(b), a.max(b)))
    }

    /// Whether a child whose bounding sphere is centred at `at` is in the pod's zone
    /// (`Terrain.dll:0x10059d80`): across the ground within 0.8 of the radius of the pod
    /// node's level-0 sphere, and in height between the corners of its parent's box
    /// (docs/27, "The zone's height is the pod node's parent's box").
    pub fn in_zone(&self, part: &Part, at: Vec3) -> bool {
        let Some((centre, radius)) = self.pod.as_ref().and_then(|p| Self::sphere(part, p.node)) else {
            return false;
        };
        let Some((low, high)) = self.zone_heights(part) else { return false };
        centre.truncate().distance(at.truncate()) <= POD_ZONE_SHARE * radius && (low..=high).contains(&at.z)
    }

    /// One tick at `now_ms` with the units standing on the building: the doors open for a
    /// child whose bounding sphere reaches a door part's [`capsule`] and close once free; the
    /// pod opens for a child in its zone and fires when it has opened with that child still
    /// there. Returns whether any channel moved, and the pod's firing.
    ///
    /// STAND-IN: docs/24-motion.md#walking-into-a-building--read-and-measured -- holds are worked
    /// out afresh from every child each tick rather than on each child's move.
    /// Returns whether the doors' or the pod's channels moved, whether a running item's did,
    /// and a pod that fired.
    pub fn tick(&mut self, now_ms: f64, part: &Part, children: &[Standing]) -> (bool, bool, Option<Fired>) {
        let before: Vec<f32> = self.channel_values();
        let before_running: Vec<f32> = self.running_values();
        let alive: Vec<bool> = self.running.iter().map(|item| self.item_alive(part, item)).collect();
        for (item, alive) in self.running.iter_mut().zip(alive) {
            item.tick(now_ms, &Motion::default(), alive);
        }
        for d in &mut self.doors {
            d.held = children.iter().any(|c| {
                d.nodes
                    .iter()
                    .filter_map(|&n| Self::corners(part, n))
                    .map(|corners| capsule(&corners))
                    .any(|(a, b, r)| to_segment(c.centre, a, b) <= c.radius + r)
            });
            if d.held && matches!(d.phase, Phase::Shut | Phase::Closing) {
                d.item.switch(true);
                d.phase = Phase::Opening;
            }
        }
        let motion = Motion::default();
        // A door's item does nothing while its node's life fraction reads 0
        // (`Control.dll:0x10020900`, `0x10021820`), so a door whose node is gone stays as it
        // stood, whatever word it is sent, and the building, which counts it open or shut only
        // as its item stops, never sees it reach either end again. A hall way's gate passes it
        // all the same ([`Building::gate_passes`]).
        let alive: Vec<bool> = self.doors.iter().map(|d| self.item_alive(part, &d.item)).collect();
        for (d, alive) in self.doors.iter_mut().zip(alive) {
            d.item.tick(now_ms, &motion, alive);
            match d.phase {
                Phase::Opening if d.item.stopped() => {
                    d.phase = Phase::Open;
                    d.opened_ms = now_ms;
                }
                Phase::Open if !d.held && now_ms - d.opened_ms >= DOOR_CLOSE_MS => {
                    d.item.switch(false);
                    d.phase = Phase::Closing;
                }
                Phase::Closing if d.item.stopped() => d.phase = Phase::Shut,
                _ => {}
            }
        }
        let fired = self.tick_pod(now_ms, part, children);
        (self.channel_values() != before, self.running_values() != before_running, fired)
    }

    /// Whether `item`'s component's node still has life, which its update asks before it steps
    /// (component slot 2, `Control.dll:0x10021820`: its node's life fraction is not 0), and the
    /// hall way's door test asks as property `0x52` (`ArealMap.dll:0x10009b9c`). A node of 0 hit
    /// points reads the fraction it copies up its chain, so 280 of the 282 building components
    /// stop on a shell; every door's node has hit points of its own, 3,500 to 100,000, and stops
    /// its door once they are gone, by a hit or by its parent's walk (docs/26-damage.md, "Hit
    /// points"; docs/24-motion.md, "A leg inside a building, and its doors").
    fn item_alive(&self, part: &Part, item: &Item) -> bool {
        let node = self.controller.components.get(item.component).and_then(|c| usize::try_from(c.node).ok());
        node.is_none_or(|n| crate::play::node_share(part.life.as_ref(), n).0 > 0.0)
    }

    fn tick_pod(&mut self, now_ms: f64, part: &Part, children: &[Standing]) -> Option<Fired> {
        let inside: Vec<Child> =
            children.iter().filter(|c| self.in_zone(part, c.centre)).map(|c| c.child).collect();
        let target = self.target;
        let alive = self.pod.as_ref().is_some_and(|p| self.item_alive(part, &p.item));
        let pod = self.pod.as_mut()?;
        pod.item.tick(now_ms, &Motion::default(), alive);
        let mut fired = None;
        match pod.phase {
            Phase::Shut if now_ms - pod.closed_ms >= POD_REARM_MS => {
                if let Some(&first) = inside.first() {
                    pod.occupant = Some(first);
                    pod.fired = false;
                    pod.item.switch(true);
                    pod.phase = Phase::Opening;
                }
            }
            Phase::Opening if pod.item.stopped() => {
                pod.phase = Phase::Open;
                if let Some(child) = pod.occupant.filter(|c| inside.contains(c)) {
                    pod.fired = true;
                    fired = Some(Fired { target, child });
                }
            }
            Phase::Open if !pod.occupant.is_some_and(|c| inside.contains(&c)) => {
                pod.item.switch(false);
                pod.phase = Phase::Closing;
            }
            Phase::Closing if pod.item.stopped() => {
                pod.phase = Phase::Shut;
                pod.occupant = None;
                pod.closed_ms = now_ms;
            }
            _ => {}
        }
        fired
    }

    /// A hit naming node `node` (`Control.dll:0x1000ebc0`): the components are walked from the
    /// last to the first, and the first door whose node it is opens through `IBuilding` slot
    /// 14 (`Terrain.dll:0x1005b480`) if it is shut or closing; an opening or open door is left
    /// as it is. Nothing holds it: it closes 5 s after it has opened unless a child near it
    /// holds it. Returns whether it started opening.
    pub fn shot(&mut self, node: usize) -> bool {
        let components = &self.controller.components;
        let door = self.doors.iter_mut().rev().find(|d| {
            components.get(d.item.component).and_then(|c| usize::try_from(c.node).ok()) == Some(node)
        });
        match door {
            Some(d) if matches!(d.phase, Phase::Shut | Phase::Closing) => {
                d.item.switch(true);
                d.phase = Phase::Opening;
                true
            }
            _ => false,
        }
    }

    fn channel_values(&self) -> Vec<f32> {
        let doors = self.doors.iter().flat_map(|d| d.item.now.iter().copied());
        doors.chain(self.pod.iter().flat_map(|p| p.item.now.iter().copied())).collect()
    }

    fn running_values(&self) -> Vec<f32> {
        self.running.iter().flat_map(|i| i.now.iter().copied()).collect()
    }

    /// The controller the items belong to.
    pub fn controller(&self) -> &Controller {
        &self.controller
    }
}

/// A round struck part `part`'s node `node` of target `struck` at `point` (docs/24, "A shot
/// opens a door"). The hit opens the struck building's door on that node before its kind is
/// looked at, whoever fired. An area hit, whose radius is `reach`, carries the same node to
/// every building whose sphere it reaches, and only the number is compared. Returns the
/// targets whose door started opening.
pub fn open_shot_doors(
    buildings: &mut [Building],
    targets: &[Target],
    (struck, part, node): (usize, usize, usize),
    point: Vec3,
    reach: Option<f32>,
) -> Vec<usize> {
    let mut opened = Vec::new();
    for b in buildings.iter_mut() {
        let hit = if b.target == struck {
            b.part == part
        } else {
            reach.is_some_and(|r| {
                targets.get(b.target).is_some_and(|t| t.alive && (t.centre - point).length() < t.radius + r)
            })
        };
        if hit && b.shot(node) {
            opened.push(b.target);
        }
    }
    opened
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box's eight corners in `0x10011850`'s order.
    fn corners(lo: Vec3, hi: Vec3) -> [Vec3; 8] {
        [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1), (1, 0, 1), (1, 1, 1)].map(
            |(x, y, z): (usize, usize, usize)| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]),
        )
    }

    #[test]
    fn a_door_leafs_capsule_runs_along_its_longest_side_between_its_end_faces() {
        // A leaf 22 wide, 15.4 tall and a step thick, as the Large Factory's front door is: its
        // capsule runs across it at mid-height, from one end's face centre to the other's, as
        // wide as half that face's diagonal.
        let (a, b, r) = capsule(&corners(Vec3::new(-11.0, 0.0, 0.0), Vec3::new(11.0, 1.7, 15.4)));
        assert!(
            a.distance(Vec3::new(11.0, 0.85, 7.7)) < 1e-4 && b.distance(Vec3::new(-11.0, 0.85, 7.7)) < 1e-4
        );
        assert!((r - 0.85f32.hypot(7.7)).abs() < 1e-4);
        // So a hero of radius 2 standing 9 m out in front of its middle holds it, and one 11 m out
        // does not -- where the box's sphere, 13.5 in radius, reached out to 15.5.
        let held = |y: f32| to_segment(Vec3::new(0.0, 0.85 + y, 7.7), a, b) <= 2.0 + r;
        assert!(held(9.0) && !held(11.0));
        // A tall box runs up, from its top face's centre to its bottom's.
        let (a, b, r) = capsule(&corners(Vec3::new(-1.0, -2.0, 0.0), Vec3::new(1.0, 2.0, 10.0)));
        assert!(a.distance(Vec3::new(0.0, 0.0, 10.0)) < 1e-4 && b.distance(Vec3::ZERO) < 1e-4);
        assert!((r - 5f32.sqrt()).abs() < 1e-4);
        // And a deep one along y.
        let (a, b, _) = capsule(&corners(Vec3::ZERO, Vec3::new(1.0, 8.0, 2.0)));
        assert!(a.distance(Vec3::new(0.5, 8.0, 1.0)) < 1e-4 && b.distance(Vec3::new(0.5, 0.0, 1.0)) < 1e-4);
    }

    /// `Behavior.dll:0x1001982b`-`0x1001985e`: the place set's first tick sends every class-29
    /// item switch word 1, so a mast whose record says 9, open and bouncing, comes up over its
    /// five seconds and stops. The class decides it, not the word: an item of another class
    /// carrying the same word is sent nothing and bounces as `Control.dll:0x10020ae4` reads.
    #[test]
    fn a_class_29_item_is_switched_to_open_and_another_class_keeps_the_word_its_record_gives() {
        use parkan_formats::control::{Channel, Component, EFFICIENCY_TYPE, MAST_TYPE};
        use parkan_sim::device::{BOUNCE, OPENING};

        // The Small Tower's mast channel: frames 1 to 4 at 0.2 a second.
        let channel = Channel {
            node: 13,
            first: 1.0,
            last: 4.0,
            initial: 0.0,
            origin: -1,
            point: -1,
            rate: 0.2,
            span: 1.0,
            flags: 0,
        };
        let record = |class: i32, word: Option<i32>| Component {
            type_id: class,
            resource: Default::default(),
            index: word,
            entries: vec![0],
            label: String::new(),
            values: [0.0; 16],
            power: 0.0,
            node: 13,
            mass: 0.0,
            flags: 0,
            group: -1,
            started: -1,
            stopped: -1,
            weights: [1.0, 1.0],
        };
        let item =
            |class: i32, word: Option<i32>| started(Item::new(0, &record(class, word), &[channel]), class);
        let run = |mut item: Item, until_ms: f64| {
            let mut t = 0.0;
            while t < until_ms {
                item.tick(t, &Motion::default(), true);
                t += 1000.0 / 60.0;
            }
            item
        };

        let mast = item(MAST_TYPE, Some(OPENING | BOUNCE));
        assert_eq!(mast.state, OPENING, "word 9 is replaced by 1");
        let up = run(mast, 6000.0);
        assert!(up.stopped() && up.now[0] == 1.0, "up after five seconds and stopped: {:?}", up.now);
        let later = run(up, 30_000.0);
        assert_eq!(later.now[0], 1.0, "and it stays up");
        // Whatever the record says: the default 5, open and wrapping, is replaced as well.
        assert_eq!(item(MAST_TYPE, None).state, OPENING);

        // The same word on a class the place set sends nothing: it bounces, down again by 10 s.
        let other = item(EFFICIENCY_TYPE, Some(OPENING | BOUNCE));
        assert_eq!(other.state, OPENING | BOUNCE);
        let down = run(other, 10_200.0);
        assert!(down.now[0] < 0.05, "ten seconds on it is back at its start: {:?}", down.now);
    }
}
