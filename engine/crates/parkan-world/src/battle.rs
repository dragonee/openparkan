//! A mission's fighting: its placed objects as targets, and the rounds they can be
//! struck by. See `docs/26-damage/` and `docs/29-weapons/`.

use std::collections::HashMap;
use std::rc::Rc;

use anyhow::Result;
use glam::{Mat4, Vec3};
use parkan_formats::control::{
    self, ACT_COMMAND_SCALE, ACT_DELETE_EFFECT, ACT_EFFECT_OFF, ACT_EFFECT_ON, ACT_EFFECT_POINTS,
    ACT_EXPLODE_NODE, ACT_SET_COMMAND, ACT_START_EFFECT, ENTRY_EDGE, ENTRY_HIT, ENTRY_LOAD, ENTRY_RANGE,
    SEEKER_CONE, SEEKER_LOCK, SEEKER_REACH, SEEKER_TYPE, TRIPLE_ACCELERATION, TRIPLE_TOP_SPEED, TRIPLE_TURN,
};
use parkan_formats::cpt::{self, ControlPoint};
use parkan_formats::exp::{self, Explosion};
use parkan_formats::mesh::{Mesh, NO_SLOT, SLOTS_PER_VARIANT};
use parkan_formats::mission::{self, Mission, Value};
use parkan_formats::ndp::{self, NodeDamage};
use parkan_formats::objects::ResourceRef;
use parkan_formats::pose::Pose;
use parkan_sim::combat::{Combat, Device, Part, RoundKind, Seeker, Target};
use parkan_sim::damage::{Life, NEVER_HIDDEN_NODE_FLAG, VITAL_NODE_FLAG};
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;
use crate::models::{Instance, Objects, build_model};
use crate::textures::TextureStore;

/// The `Type` words of a warrior, an HQ and a hero: the units a hostile clan's level
/// ratio scales (`iron3d.dll:0x10076010`).
pub const RATIO_TYPES: [i64; 3] = [0x0100_8000, 0x0101_0000, 0x0102_0000];
/// A round's frame +116 bit: its gun starts selected (`World3D.dll:0x1000ed20`).
pub const STARTS_SELECTED: i32 = 4;
/// How many of one round can be drawn at once.
pub const POOL: usize = 32;
/// The two properties of a mission's object its control system takes, ids 0 and 1 of the list
/// (`Control.dll:0x1000b360`): property 162, and the life fraction, property `0x31`.
pub const INVULNERABILITY: &str = "Invulnerability";
pub const LIFE_STATE: &str = "Life state";

/// A round record's controller frame flags, beside what the simulation keeps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loaded {
    pub record: String,
    pub frame_flags: i32,
    /// The effects its load group creates.
    pub effects: Vec<RoundEffect>,
    /// Its record's control points.
    pub points: Vec<ControlPoint>,
    /// What its hit, edge and range groups (block entries 2, 3 and 4) do to its effects, in
    /// [`RoundEnd`](parkan_sim::combat::RoundEnd)'s order.
    pub ends: [Vec<EffectCommand>; 3],
    /// Its controller's `+92`: the ms it stays in the world once its flight is over
    /// (docs/29-weapons/, "A beam outlives its round").
    pub death_ms: f64,
    /// Its model's materials: what a lump of its explosion that names none wears (docs/11, "Type
    /// 10 is a lump of geometry").
    pub wear: std::rc::Rc<[String]>,
}

/// An effect a round's load group creates (action 4): its name, the three control points it
/// sits on, and the id its groups name it by (v7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoundEffect {
    pub name: String,
    pub points: [usize; 3],
    pub id: i32,
}

/// What a group does to one of its object's effects, by id (docs/13, "The section-5 record").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectCommand {
    /// Action 10: start it now in a time mode.
    Start(i32, u32),
    /// Actions 18 and 19: switch it on or off.
    Switch(i32, bool),
    /// Action 8: delete it.
    Delete(i32),
}

/// The effect commands of a group's records.
fn effect_commands(records: &[&control::Reference]) -> Vec<EffectCommand> {
    records
        .iter()
        .filter_map(|r| {
            let id = r.values[4];
            Some(match r.action() {
                ACT_START_EFFECT => EffectCommand::Start(id, u32::try_from(r.values[5]).ok()?),
                ACT_EFFECT_ON => EffectCommand::Switch(id, true),
                ACT_EFFECT_OFF => EffectCommand::Switch(id, false),
                ACT_DELETE_EFFECT => EffectCommand::Delete(id),
                _ => return None,
            })
        })
        .collect()
}

/// One of a round's other nodes drawn alone: the mesh node, its rest pose in the round's frame,
/// and its pooled instances.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodePool {
    pub node: usize,
    pub rest: Mat4,
    pub instances: Vec<usize>,
}

/// What is kept of a target beside what a round strikes of it: which object it is, and what its
/// parts were loaded with.
#[derive(Clone, Serialize, Deserialize)]
pub struct Placed {
    /// The mission object it is.
    pub object: usize,
    /// Its mission object kind: building, unit, vegetation or rock.
    pub kind: u32,
    /// Its parts' nodes' `.exp`: what a node plays when it is destroyed.
    pub explosions: Vec<Vec<Option<Explosion>>>,
    /// Its parts' wears: the material names their batches index.
    pub wears: Vec<Vec<String>>,
    /// Its parts' meshes with their wears, for drawing them node by node.
    #[serde(with = "crate::save::loaded_parts")]
    pub meshes: Vec<Rc<crate::assembly::LoadedMesh>>,
    /// How long it lasts once dead: its first part's controller's `+92`, ms.
    pub death_ms: f64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Battle {
    pub combat: Combat,
    /// The rest of each of [`Combat::targets`], by the same number ([`Battle::add`]).
    pub placed: Vec<Placed>,
    /// Each round kind's record.
    pub kinds: Vec<Loaded>,
    /// Each round kind's pooled instances, once drawing is set up.
    pub pools: Vec<Vec<usize>>,
    /// Each round kind's other nodes, a pool each, for the four of more than one node: what is
    /// drawn of a round once node 0 has gone off is the nodes a blast knocked off before
    /// ([`Battle::round_instances`]).
    #[serde(default)]
    pub node_pools: Vec<Vec<NodePool>>,
    /// The targets the mission makes invulnerable ([`INVULNERABILITY`]).
    #[serde(default)]
    pub proof: std::collections::BTreeSet<usize>,
    kind_of: HashMap<String, usize>,
}

fn read(assembly: &mut Assembly, r: &ResourceRef) -> Option<Vec<u8>> {
    assembly.archive(&r.library)?.read_name(&r.member).ok().map(<[u8]>::to_vec)
}

fn table(assembly: &mut Assembly, record: &str) -> Option<Vec<NodeDamage>> {
    // A building's root is a FORT record, and its table is on the record that one names, as
    // its controller is: `fr_b_plant` to `bu_b_plant`.
    let slot = assembly.library.record_slot(assembly.library.get(record), "ndp", 0)?;
    ndp::parse(&read(assembly, &slot)?, &slot.member).ok()
}

fn explosion(assembly: &mut Assembly, r: &ResourceRef) -> Option<Explosion> {
    if !r.is_set() {
        return None;
    }
    exp::parse(&read(assembly, r)?, &r.member).ok()
}

fn number(v: Value) -> i64 {
    match v {
        Value::Int(i) => i64::from(i),
        Value::Float(f) => f as i64,
    }
}

/// The level ratio an object's hit points take: the difficulty's, for a warrior, HQ
/// or hero of a clan not allied with the player's, and 1 otherwise.
pub fn object_ratio(
    clans: &[mission::Clan],
    object: &mission::Object,
    player_clan: Option<i64>,
    ratio: f32,
) -> f32 {
    let kind = object.property("Type").map(|p| number(p.value));
    let (Some(kind), Some(clan), Some(player)) = (kind, object.clan_id(), player_clan) else { return 1.0 };
    if !RATIO_TYPES.contains(&kind) {
        return 1.0;
    }
    let words = mission::relation_words(clans);
    let word = usize::try_from(player).ok().zip(usize::try_from(clan).ok());
    let allied = word.and_then(|(p, c)| words.get(p)?.get(c)).is_some_and(|&relation| relation != 0);
    if allied { 1.0 } else { ratio }
}

/// A part's nodes' hit points from its record's `.ndp`, at the volume scale `volume_scale`
/// and the level ratio `ratio`, and what each node plays when it is destroyed; no life where
/// the record names no table.
pub fn part_damage(
    assembly: &mut Assembly,
    part: &crate::assembly::Part,
    mesh: &Mesh,
    volume_scale: f32,
    ratio: f32,
    building: bool,
) -> (Option<Life>, Vec<Option<Explosion>>) {
    let Some(nodes_table) = table(assembly, &part.record) else { return (None, Vec::new()) };
    let blasts = nodes_table
        .iter()
        .map(|d| {
            let r = if d.explosion.library.is_empty() {
                ResourceRef { library: part.reference.library.clone(), ..d.explosion.clone() }
            } else {
                d.explosion.clone()
            };
            explosion(assembly, &r)
        })
        .collect();
    let parents = mesh.nodes.iter().map(|n| (n.parent != 0xFFFF).then_some(usize::from(n.parent))).collect();
    let vital = mesh.nodes.iter().map(|n| n.flags & VITAL_NODE_FLAG != 0).collect();
    // `AniMesh.dll:0x10005840`: variants 0, 1 and 2 in a row with a level-0 slot; none is 1.
    let stages: Vec<u8> = mesh
        .nodes
        .iter()
        .map(|n| {
            let run = (0..3).take_while(|&v| n.slot_index[v * SLOTS_PER_VARIANT] != NO_SLOT).count();
            run.max(1) as u8
        })
        .collect();
    let never_hidden: Vec<bool> = mesh.nodes.iter().map(|n| n.flags & NEVER_HIDDEN_NODE_FLAG != 0).collect();
    let flags: Vec<u16> = mesh.nodes.iter().map(|n| n.flags).collect();
    let mut life = Life::new(&nodes_table, parents, vital, volume_scale, ratio)
        .staged(&stages, &never_hidden)
        .copying(&flags);
    life.building = building;
    (Some(life), blasts)
}

/// The `.ndp` flags that mark a node the fight module weighs as running gear: `ILifeSystem`
/// slot 3 answers its id 2 for a node whose row carries any of them
/// (`Control.dll:0x1000dc76`–`0x1000dc88`). `0x20` and `0x40` are a machine's left and right
/// gear, and all three are on a round's one node (docs/07, "`.ndp` is a damage table").
pub const GEAR_FLAGS: i32 = 0x70;

/// The running-gear nodes of the object built from `path`, each as its part and its node.
pub fn gear(assembly: &mut Assembly, kind: u32, path: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (p, part) in assembly.parts(kind, path).iter().enumerate() {
        let rows = table(assembly, &part.record).unwrap_or_default();
        out.extend(rows.iter().enumerate().filter(|(_, d)| d.flags & GEAR_FLAGS != 0).map(|(n, _)| (p, n)));
    }
    out
}

/// An object's devices as its target keeps them, from [`crate::shields::devices`]'s list:
/// `loaded` gives an assembly part's index among the target's parts and `host` the socket a
/// target part hangs on. A fitted part's node 0 is not in the merged model — the socket
/// stands for it (`Control.dll:0x1000906a`–`0x10009095`, docs/39, "The turret's life is its
/// body's, node 1") — so a device on it sits on the socket.
pub fn devices_of(
    listed: Vec<(usize, i32, usize)>,
    loaded: impl Fn(usize) -> Option<usize>,
    host: impl Fn(usize) -> Option<(usize, usize)>,
) -> Vec<Device> {
    listed
        .into_iter()
        .filter_map(|(p, class, node)| {
            let p = loaded(p)?;
            let node = match (node, host(p)) {
                (0, Some(socket)) => socket,
                (n, _) => (p, n),
            };
            Some(Device { class, node })
        })
        .collect()
}

/// A pose placed at `position`, turned `yaw` about z.
fn placement(position: [f32; 3], yaw: f32) -> Pose {
    let half = f64::from(yaw) / 2.0;
    Pose { translation: position.map(f64::from), rotation: [half.cos(), 0.0, 0.0, half.sin()] }
}

impl Battle {
    /// Every placed object but `hero` as a target. Every one of them takes damage through
    /// its parts' `.ndp`, scenery included: a tree and a stone are agents like any other
    /// and carry a life system (`docs/26-damage/`, "Vegetation and rock carry node
    /// life"). A mission's building is a `CBuilding` around its agent, agent kind 3, which
    /// node 0's death only marks (`docs/26-damage/`, "Hit points").
    pub fn load(
        assembly: &mut Assembly,
        mission: &Mission,
        hero: Option<usize>,
        ratio: f32,
    ) -> Result<Battle> {
        let player = hero.and_then(|h| mission.objects.get(h)).and_then(mission::Object::clan_id);
        let mut battle = Battle {
            combat: Combat::default(),
            placed: Vec::new(),
            kinds: Vec::new(),
            pools: Vec::new(),
            node_pools: Vec::new(),
            proof: Default::default(),
            kind_of: HashMap::new(),
        };
        for (i, object) in mission.objects.iter().enumerate() {
            if Some(i) == hero {
                continue;
            }
            if let Some(t) = battle.add(assembly, &mission.clans, object, i, player, ratio) {
                battle.set_condition(t, object);
            }
        }
        Ok(battle)
    }

    /// The condition a mission gives target `t`, a building or a unit it places, once it is made:
    /// whether it can be hurt, and how much of its life it has (docs/04, "What each property
    /// does"). Scenery is handed neither: `iron3d.dll:0x100a3ea0` applies a record's properties
    /// to the first two kinds alone (`0x100a41d0`, `0x100a45a0`).
    fn set_condition(&mut self, t: usize, object: &mission::Object) {
        if !matches!(object.kind, mission::KIND_BUILDING | mission::KIND_UNIT) {
            return;
        }
        if object.property(INVULNERABILITY).is_some_and(|p| number(p.value) != 0) {
            self.proof.insert(t);
        }
        if let Some(Value::Float(share)) = object.property(LIFE_STATE).map(|p| p.value) {
            self.combat.lower_life(t, share);
        }
    }

    /// Placed object `object`, numbered `index`, as a new target, with its clans' relations
    /// to `player` for the level ratio; its target, or `None` when nothing of it loads.
    pub fn add(
        &mut self,
        assembly: &mut Assembly,
        clans: &[mission::Clan],
        object: &mission::Object,
        index: usize,
        player: Option<i64>,
        ratio: f32,
    ) -> Option<usize> {
        let scale = object.placed_scale();
        let place = placement(object.position, object.rotation);
        // The control system re-reads its mesh's scale every tick and rescales every node's
        // life by the three factors multiplied (`Control.dll:0x10007ac6` -> `0x10009ee0`).
        // Only scenery is built at its placement scale, so only a tree or a stone has one
        // other than 1 (docs/04-missions.md, "The scale").
        let volume_scale = scale * scale * scale;
        let object_ratio = object_ratio(clans, object, player, ratio);
        let armour = crate::shields::armour(assembly, object.kind, &object.path);
        let mut parts = Vec::new();
        let mut blasts = Vec::new();
        let mut part_wears = Vec::new();
        let mut part_meshes = Vec::new();
        let mut lasts = 0.0;
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        // Each assembly part's index among the parts that load, which a part's host names.
        let mut loaded_as: Vec<Option<usize>> = Vec::new();
        let mut gear = Vec::new();
        for part in assembly.parts(object.kind, &object.path) {
            loaded_as.push(None);
            let Some(loaded) = assembly.mesh(&part.reference) else { continue };
            if parts.is_empty() {
                let ctl = assembly.library.get(&part.record).and_then(|r| r.slot_with_suffix("ctl")).cloned();
                lasts = ctl
                    .and_then(|c| read(assembly, &c).and_then(|b| control::parse(&b, &c.member).ok()))
                    .map_or(0.0, |c| f64::from(c.death_ms));
            }
            part_meshes.push(loaded.clone());
            let mesh = Rc::new(loaded.mesh.clone());
            // STAND-IN: docs/24-motion/evidence/states.md#playing-a-state -- the poses
            // other units are struck in are not played: every target's nodes stay at
            // their rest poses.
            let nodes: Vec<Pose> = (0..mesh.nodes.len())
                .map(|n| {
                    let mut local = part.pose.compose(&mesh.world_pose(n));
                    local.translation = local.translation.map(|v| v * f64::from(scale));
                    place.compose(&local)
                })
                .collect();
            for (n, node) in mesh.nodes.iter().enumerate() {
                let Some(slot) = mesh.slots.get(usize::from(node.slot_index[0])) else { continue };
                let [cx, cy, cz, r] = slot.sphere;
                let c = nodes[n].apply([cx, cy, cz].map(|v| f64::from(v * scale)));
                let c = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
                lo = lo.min(c - Vec3::splat(r * scale));
                hi = hi.max(c + Vec3::splat(r * scale));
            }
            let (mut life, part_blasts) = part_damage(
                assembly,
                &part,
                &mesh,
                volume_scale,
                object_ratio,
                object.kind == mission::KIND_BUILDING,
            );
            // One control system holds every part's nodes, so the one armour covers them all.
            if let Some(life) = life.as_mut() {
                life.armour = armour;
            }
            blasts.push(part_blasts);
            let portals = Rc::new(crate::models::passing_triangles(&mesh));
            let host = usize::try_from(part.host)
                .ok()
                .and_then(|h| loaded_as.get(h).copied().flatten())
                .zip(usize::try_from(part.node).ok());
            *loaded_as.last_mut().unwrap() = Some(parts.len());
            let rows = table(assembly, &part.record).unwrap_or_default();
            gear.extend(
                rows.iter()
                    .enumerate()
                    .filter(|(_, d)| d.flags & GEAR_FLAGS != 0)
                    .map(|(n, _)| (parts.len(), n)),
            );
            parts.push(Part { mesh, nodes, scale, life, portals, host });
            part_wears.push(assembly.wear(&part, &loaded).materials);
        }
        if parts.is_empty() || lo.x > hi.x {
            return None;
        }
        let centre = (lo + hi) / 2.0;
        // The node sphere's centre, placed; a unit's follows it as it moves ([`crate::play`]).
        let assembly_parts = assembly.parts(object.kind, &object.path);
        let (local, aim_radius) = crate::robot::node_sphere(assembly, &assembly_parts);
        let aim = place.apply((local * scale).to_array().map(f64::from));
        let aim = Vec3::new(aim[0] as f32, aim[1] as f32, aim[2] as f32);
        // The agent's own sphere, its centre times the scale and its radius times the largest
        // of the three, which is the one scale a placement carries (`0x10009510`).
        let (agent_centre, agent_radius) =
            crate::robot::agent_sphere(assembly, &assembly_parts).unwrap_or((Vec3::ZERO, 0.0));
        let agent_centre = place.apply((agent_centre * scale).to_array().map(f64::from));
        let agent_sphere = (
            Vec3::new(agent_centre[0] as f32, agent_centre[1] as f32, agent_centre[2] as f32),
            agent_radius * scale,
        );
        // A building's construction sphere, placed: its centre through the building's matrix and
        // its radius as it is (`Terrain.dll:0x1005c56b`-`0x1005c5dd`). The 15 a mine's gets
        // more is told from a name holding `mine` (`0x1005c480`-`0x1005c507`): the one interface
        // `0x24` hands out for part 0 (`AniMesh.dll:0x100025e0`), which is the member the agent
        // was loaded from (`0x1000311f`), and `CBuilding` loads its agent from its `FORT`
        // record's first slot (`Terrain.dll:0x10055e95`) -- `bu_l_mine` for `fr_l_mine`
        // (docs/24, "A building's second is its construction sphere").
        let construction = (object.kind == mission::KIND_BUILDING)
            .then(|| crate::basement::plan(assembly, &object.path))
            .flatten()
            .and_then(|(_, outer)| {
                let mine = assembly_parts
                    .iter()
                    .find(|p| p.host == -1)
                    .and_then(|root| assembly.library.get(&root.record))
                    .and_then(|fort| fort.slots.first())
                    .is_some_and(|agent| agent.member.to_ascii_lowercase().contains("mine"));
                crate::construction::construction_sphere(&outer, mine)
            })
            .map(|(centre, radius)| {
                let c = place.apply((centre * scale).to_array().map(f64::from));
                (Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32), radius)
            });
        let assembled = matches!(object.kind, mission::KIND_UNIT | mission::KIND_BUILDING);
        let shield = if assembled {
            crate::shields::load(assembly, object.kind, &object.path, object_ratio)
        } else {
            None
        };
        let devices = if assembled {
            let listed = crate::shields::devices(assembly, object.kind, &object.path);
            devices_of(listed, |p| loaded_as.get(p).copied().flatten(), |p| parts.get(p).and_then(|x| x.host))
        } else {
            Vec::new()
        };
        self.combat.targets.push(Target {
            parts,
            centre,
            radius: (hi - lo).length() / 2.0,
            alive: true,
            position: Vec3::from_array(object.position),
            velocity: Vec3::ZERO,
            aim,
            aim_radius: aim_radius * scale,
            shield,
            agent_sphere,
            construction,
            bubble_floor: None,
            level_ratio: object_ratio,
            devices,
            gear,
            // A tree's and a stone's agent is of kind 10 (docs/26, "Vegetation and rock").
            life_update: parkan_sim::critical::LifeUpdate::new(matches!(
                object.kind,
                mission::KIND_VEGETATION | mission::KIND_ROCK
            )),
        });
        self.placed.push(Placed {
            object: index,
            kind: object.kind,
            explosions: blasts,
            wears: part_wears,
            meshes: part_meshes,
            death_ms: lasts,
        });
        Some(self.combat.targets.len() - 1)
    }

    /// The round kind a `BULL` record fires, loaded once.
    pub fn round_kind(&mut self, assembly: &mut Assembly, record: &str) -> Option<usize> {
        let key = record.to_ascii_lowercase();
        if let Some(&k) = self.kind_of.get(&key) {
            return Some(k);
        }
        let slots = assembly.library.get(record)?.slots.clone();
        let find = |suffix: &str| slots.iter().find(|s| s.is_set() && s.suffix() == suffix).cloned();
        let ctl_ref = find("ctl")?;
        let controller = control::parse(&read(assembly, &ctl_ref)?, &ctl_ref.member).ok()?;
        let nodes = table(assembly, record).unwrap_or_default();
        let hit_points = nodes.first().map_or(0.0, |n| n.durability);
        let hit = nodes.first().and_then(|n| explosion(assembly, &n.explosion));
        let range_ref = controller
            .group(ENTRY_RANGE)
            .into_iter()
            .find(|r| r.action() == ACT_EXPLODE_NODE)
            .map(|r| r.resource.clone());
        let range_end = range_ref.and_then(|r| {
            let r =
                if r.library.is_empty() { ResourceRef { library: ctl_ref.library.clone(), ..r } } else { r };
            explosion(assembly, &r)
        });
        let radius =
            find("msh").and_then(|m| assembly.mesh(&m)).and_then(|m| m.mesh.sphere).map_or(0.1, |(_, r)| r);
        // Each node's own sphere in the round's frame, its level-0 slot's through its rest pose:
        // what a blast takes it by (interface `0x20` slot 3, docs/26, "What a blast reaches").
        let node_spheres: Vec<Option<(Vec3, f32)>> = find("msh")
            .and_then(|m| assembly.mesh(&m))
            .map(|m| {
                let mesh = &m.mesh;
                (0..mesh.nodes.len())
                    .map(|n| {
                        let slot = mesh.slots.get(usize::from(mesh.nodes[n].slot_index[0]))?;
                        let [cx, cy, cz, r] = slot.sphere;
                        let c = mesh.world_pose(n).apply([cx, cy, cz].map(f64::from));
                        Some((Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32), r))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let node_sphere = node_spheres.first().copied().flatten().unwrap_or((Vec3::ZERO, radius));
        // The four rounds of more than one node: their others, each with its hit points, its
        // blast, its own sphere and the node it hangs on (docs/26, "What a blast reaches").
        let parents: Vec<usize> = find("msh")
            .and_then(|m| assembly.mesh(&m))
            .map(|m| {
                m.mesh
                    .nodes
                    .iter()
                    .map(|n| if n.parent == 0xFFFF { 0 } else { usize::from(n.parent) })
                    .collect()
            })
            .unwrap_or_default();
        let round_nodes: Vec<parkan_sim::combat::RoundNode> = nodes
            .iter()
            .enumerate()
            .skip(1)
            .map(|(n, row)| {
                let (centre, radius) = node_spheres.get(n).copied().flatten().unwrap_or((Vec3::ZERO, 0.0));
                parkan_sim::combat::RoundNode {
                    hit_points: row.durability,
                    blast: explosion(assembly, &row.explosion),
                    centre,
                    radius,
                    parent: parents.get(n).copied().unwrap_or(0),
                }
            })
            .collect();
        let wear: std::rc::Rc<[String]> = find("msh")
            .and_then(|m| assembly.mesh(&m))
            .map(|m| m.wear.materials.clone())
            .unwrap_or_default()
            .into();
        // The load group runs as the round is made, and a missile's sets its command there
        // (`Control.dll:0x10009408`, `0x100034ac`); the last one it runs stands.
        let command = controller
            .group(ENTRY_LOAD)
            .into_iter()
            .rfind(|r| r.action() == ACT_SET_COMMAND)
            .map_or([0.0; 3], |r| [4, 5, 6].map(|k| r.values[k] as f32 * ACT_COMMAND_SCALE));
        self.combat.kinds.push(RoundKind {
            name: record.to_owned(),
            top_speed: controller.triples[TRIPLE_TOP_SPEED][1],
            side_speed: [controller.triples[TRIPLE_TOP_SPEED][0], controller.triples[TRIPLE_TOP_SPEED][2]],
            acceleration: controller.triples[TRIPLE_ACCELERATION],
            command,
            range: controller.bounds[0],
            radius,
            hit_points,
            hit,
            range_end,
            // A missile's class-17 seeker, and the frame's fourth triple it turns at (docs/29).
            seeker: controller.components.iter().find(|c| c.type_id == SEEKER_TYPE).map(|c| Seeker {
                cone: c.values[SEEKER_CONE],
                reach: c.values[SEEKER_REACH],
                lock_ms: c.values[SEEKER_LOCK],
            }),
            turn_rate: controller.triples[TRIPLE_TURN],
            mode: controller.mode,
            step_ms: controller.states.first().map_or(0.0, |s| s.length),
            lasts_ms: controller.death_ms as f32,
            node_sphere,
            nodes: round_nodes,
        });
        let effects = controller
            .group(ENTRY_LOAD)
            .into_iter()
            .filter(|r| r.action() == ACT_EFFECT_POINTS && !r.resource.member.is_empty())
            .map(|r| RoundEffect {
                name: r.resource.member.clone(),
                points: [4, 5, 6].map(|k| usize::try_from(r.values[k]).unwrap_or(0)),
                id: r.values[7],
            })
            .collect();
        let points = find("cpt")
            .and_then(|c| read(assembly, &c).and_then(|b| cpt::parse(&b, &c.member).ok()))
            .unwrap_or_default();
        let ends =
            [ENTRY_HIT, ENTRY_EDGE, ENTRY_RANGE].map(|entry| effect_commands(&controller.group(entry)));
        self.kinds.push(Loaded {
            record: record.to_owned(),
            frame_flags: controller.flags,
            effects,
            points,
            ends,
            death_ms: f64::from(controller.death_ms),
            wear,
        });
        self.pools.push(Vec::new());
        self.node_pools.push(Vec::new());
        let k = self.combat.kinds.len() - 1;
        self.kind_of.insert(key, k);
        Some(k)
    }

    /// Give every round kind a model and a pool of hidden instances in `objects`, and each of
    /// the other nodes of a round of more than one a model and a pool of its own.
    pub fn draw_rounds(
        &mut self,
        assembly: &mut Assembly,
        store: &mut TextureStore,
        objects: &mut Objects,
    ) -> Result<()> {
        self.node_pools.resize(self.kinds.len(), Vec::new());
        for (k, loaded) in self.kinds.iter().enumerate() {
            if !self.pools[k].is_empty() {
                continue;
            }
            let Some(model) = build_model(assembly, store, mission::KIND_ROCK, &loaded.record)? else {
                continue;
            };
            objects.models.push(model);
            let model = objects.models.len() - 1;
            for _ in 0..POOL {
                self.pools[k].push(hidden_round(objects, model));
            }
            self.node_pools[k].clear();
            if self.combat.kinds.get(k).is_none_or(|kind| kind.nodes.is_empty()) {
                continue;
            }
            let msh = assembly
                .library
                .get(&loaded.record)
                .and_then(|r| r.slots.iter().find(|s| s.is_set() && s.suffix() == "msh").cloned());
            let Some(mesh) = msh.and_then(|m| assembly.mesh(&m)) else { continue };
            for node in 1..mesh.mesh.nodes.len() {
                let Some(model) = crate::models::build_node(&mesh, node, 0, 0, store)? else { continue };
                objects.models.push(model);
                let model = objects.models.len() - 1;
                let instances = (0..POOL).map(|_| hidden_round(objects, model)).collect();
                let rest = crate::models::pose_matrix(&mesh.mesh.world_pose(node));
                self.node_pools[k].push(NodePool { node, rest, instances });
            }
        }
        Ok(())
    }

    /// Where every pooled round instance goes this frame: its matrix, and whether it shows.
    ///
    /// A round whose node 0 a blast set off in the air is drawn no more but for the nodes a
    /// blast knocked off before it: node 0 is hidden at its last stage and the nodes that went
    /// off with it at theirs, but the walk from node 0 leaves a flying node as it is
    /// (`Control.dll:0x100111ae`), and the mesh draw skips a node on its own flag 1 alone
    /// (`AniMesh.dll:0x10014e57`, `0x100150a2`). Flag 4 only keeps its pose from being read
    /// again from its frames (`0x1000a2c0`); its matrix is its parent's times its own whenever
    /// the round moves (`0x10009153`-`0x1000925a`, the move setting `+0x1fd` at `0x100072de`), so
    /// it rides on with the round, at the pose it had, until the round is taken (docs/26, "What a
    /// blast reaches").
    pub fn round_instances(&self) -> Vec<(usize, Mat4, bool)> {
        let mut used = vec![0usize; self.pools.len()];
        let mut used_nodes: Vec<Vec<usize>> = self.node_pools.iter().map(|p| vec![0; p.len()]).collect();
        let mut out = Vec::new();
        for r in &self.combat.rounds {
            let y = r.forward;
            let x = y.cross(Vec3::Z).normalize_or(Vec3::X);
            let z = x.cross(y);
            let matrix = Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), r.position.extend(1.0));
            if r.blown {
                let Some(pools) = self.node_pools.get(r.kind) else { continue };
                for (p, pool) in pools.iter().enumerate() {
                    if pool.node > 8 || r.knocked & (1 << (pool.node - 1)) == 0 {
                        continue;
                    }
                    let Some(&instance) = pool.instances.get(used_nodes[r.kind][p]) else { continue };
                    used_nodes[r.kind][p] += 1;
                    out.push((instance, matrix * pool.rest, true));
                }
                continue;
            }
            let Some(pool) = self.pools.get(r.kind) else { continue };
            let Some(&instance) = pool.get(used[r.kind]) else { continue };
            used[r.kind] += 1;
            out.push((instance, matrix, true));
        }
        for (k, pool) in self.pools.iter().enumerate() {
            out.extend(pool.iter().skip(used[k]).map(|&i| (i, Mat4::IDENTITY, false)));
        }
        for (k, pools) in self.node_pools.iter().enumerate() {
            for (p, pool) in pools.iter().enumerate() {
                out.extend(pool.instances.iter().skip(used_nodes[k][p]).map(|&i| (i, Mat4::IDENTITY, false)));
            }
        }
        out
    }
}

/// A hidden instance of `model`, waiting in a round's pool.
fn hidden_round(objects: &mut Objects, model: usize) -> usize {
    objects.instances.push(Instance {
        model,
        position: [0.0; 3],
        rotation: 0.0,
        scale: 1.0,
        hidden: true,
        // A round is class 9, which the mirror's mask leaves out.
        in_mirror: false,
        own_view: false,
    });
    objects.placed.push(usize::MAX);
    objects.instances.len() - 1
}
