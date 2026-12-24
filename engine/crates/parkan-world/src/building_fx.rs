//! A placed object's load groups: the effects its controllers create as it is placed — a
//! building's console screens, signs and lamps on its control points, its chimney smoke, dock
//! glows and its doors' sounds on their nodes, a deflector's sparks; a plant's fire; a unit's
//! lamps, dust, jets and engine sounds — run as the hero's turret's load group is. See
//! `docs/13-control.md`, "A building's load group" and "A unit's load groups".

use glam::Vec3;
use parkan_formats::control::{
    ACT_EFFECT_NODE, ACT_EFFECT_OFF, ACT_EFFECT_ON, ACT_EFFECT_POINTS, ACT_EFFECT_TIME_POINT,
    ACT_START_EFFECT, CONDITIONS, Controller, ENTRY_CRITICAL, ENTRY_LOAD, ENTRY_RECOVERED, GUN_TYPE,
    Reference, TURRET_TYPE, run_group,
};
use parkan_formats::cpt::{self, ControlPoint};
use parkan_formats::mission::{self, Mission};
use parkan_formats::pose::rotate;
use parkan_sim::combat::Part;
use parkan_sim::effects::Frame;
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;

/// The time modes that read an owner node's animation value as it only rises, and as it only
/// falls (`Effect.dll:0x10005c60`, docs/11, "Effect time t").
pub const MODE_RISING: u32 = 16;
pub const MODE_FALLING: u32 = 17;

/// The placed objects whose controller's load group is run as they are placed: buildings, the
/// trees and stones and the units, whose controllers the loader runs alike, not asking what the
/// owner is (`Control.dll:0x10007bae`, docs/13, "A building's load group").
pub const LOADED_KINDS: [u32; 4] =
    [mission::KIND_BUILDING, mission::KIND_VEGETATION, mission::KIND_ROCK, mission::KIND_UNIT];

/// Where a load-group effect hangs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum On {
    /// Action 4: the centroid frame of three control points.
    Points([usize; 3]),
    /// Action 3: a node of the building's mesh.
    Node(usize),
}

/// One effect the load group creates, under its part's number × 0x10000 plus its record's id:
/// the record's id alone on the building's own part, which is part 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    pub name: String,
    pub on: On,
    pub id: i32,
    /// The node an action 14 gives it to take its time from, in place of the one it hangs on.
    pub timed_by: Option<usize>,
}

/// The key of record `id` of part `part`'s controller (`Control.dll:0x10002acc`).
pub fn key(part: usize, id: i32) -> i32 {
    ((part as i32) << 16) | id
}

/// A placed object's load group, on the part whose controller it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BuildingEffects {
    pub target: usize,
    pub part: usize,
    pub points: Vec<ControlPoint>,
    pub effects: Vec<Placed>,
    /// Action 10's starts: an id and the time mode it is started in.
    pub starts: Vec<(i32, u32)>,
    /// Block entries 6 and 7, run as its control system becomes critically damaged and as it
    /// recovers: a burning plant's fire is made switched off by the load group and switched on
    /// by entry 6 (docs/13, "Critical damage: block entries 6 and 7").
    pub critical: Vec<Reference>,
    pub recovered: Vec<Reference>,
}

/// What a group switches on and off over `conditions` (actions 18 and 19 on id v4,
/// `Effect.dll:0x10007a30`): each id, and whether it goes on.
pub fn switches(group: &[Reference], conditions: &[bool; CONDITIONS]) -> Vec<(i32, bool)> {
    let records: Vec<&Reference> = group.iter().collect();
    run_group(&records, conditions)
        .into_iter()
        .filter_map(|r| match r.action() {
            ACT_EFFECT_ON => Some((r.values[4], true)),
            ACT_EFFECT_OFF => Some((r.values[4], false)),
            _ => None,
        })
        .collect()
}

fn read(assembly: &mut Assembly, library: &str, member: &str) -> Option<Vec<u8>> {
    assembly.archive(library)?.read_name(member).ok().map(<[u8]>::to_vec)
}

/// The value an owner node's animation shows through a rising or falling mode: mode 16 follows
/// the value up and to 0, holding it while it falls; mode 17 follows it down and to 1, holding
/// it while it rises (docs/11, "Effect time t").
pub fn monotone(mode: u32, last: f32, value: f32) -> f32 {
    match mode {
        MODE_RISING if value < last && value != 0.0 => last,
        MODE_FALLING if value > last && value != 1.0 => last,
        _ => value,
    }
}

impl BuildingEffects {
    /// Mission object `object`, target `target`: the load group of its own record's controller,
    /// reached through a building's FORT record, then of each external part's bolted to it.
    ///
    /// The root's group runs as its control system starts (`Control.dll:0x10007bae`), and every
    /// part merged into it runs its own as it is loaded (`0x10009408`, skipped for the root's id
    /// of 0 at `0x100093fd`). A part's effects are the manager's under the part's id × 0x10000
    /// plus the record's (`0x10002acc`), so the ids of two parts never meet. *Measured*: of the
    /// 458 assemblies' external parts on buildings, 63 deflectors have a load group, 2 to 4
    /// `deflector` sparks and their hum, and 51 guns, whose groups a gun runs
    /// ([`crate::robot::GunPart`]).
    pub fn load(
        assembly: &mut Assembly,
        mission: &Mission,
        object: usize,
        target: usize,
    ) -> Vec<BuildingEffects> {
        let Some(placed) = mission.objects.get(object).filter(|o| LOADED_KINDS.contains(&o.kind)) else {
            return Vec::new();
        };
        BuildingEffects::of_placed(assembly, placed.kind, &placed.path, target)
    }

    /// [`BuildingEffects::load`] for an object of this kind and path, a unit made in play too.
    pub fn of_placed(assembly: &mut Assembly, kind: u32, path: &str, target: usize) -> Vec<BuildingEffects> {
        let parts = assembly.parts(kind, path);
        parts
            .iter()
            .enumerate()
            .filter_map(|(p, part)| BuildingEffects::of_part(assembly, p, part, target))
            .collect()
    }

    /// Part `p`'s load group, where it has effects and the part is no fitted gun.
    fn of_part(
        assembly: &mut Assembly,
        p: usize,
        part: &crate::assembly::Part,
        target: usize,
    ) -> Option<BuildingEffects> {
        let ctl = assembly.library.record_slot(assembly.library.get(&part.record), "ctl", 0)?;
        let data = read(assembly, &ctl.library, &ctl.member)?;
        let controller: Controller = parkan_formats::control::parse(&data, &ctl.member).ok()?;
        let holds = |class: i32| controller.components.iter().any(|c| c.type_id == class);
        if part.host >= 0 && holds(GUN_TYPE) && !holds(TURRET_TYPE) {
            return None;
        }
        let id = |record: i32| key(p, record);
        let points = assembly
            .library
            .record_slot(assembly.library.get(&part.record), "cpt", 0)
            .and_then(|slot| read(assembly, &slot.library, &slot.member).map(|b| (b, slot)))
            .and_then(|(b, slot)| cpt::parse(&b, &slot.member).ok())
            .unwrap_or_default();
        let group = controller.group(ENTRY_LOAD);
        let mut effects = Vec::new();
        let mut starts = Vec::new();
        for r in run_group(&group, &[false; CONDITIONS]) {
            let [.., v4, v5, v6, v7, _] = r.values;
            match r.action() {
                ACT_EFFECT_POINTS if !r.resource.member.is_empty() => effects.push(Placed {
                    name: r.resource.member.clone(),
                    on: On::Points([v4, v5, v6].map(|v| usize::try_from(v).unwrap_or(0))),
                    id: id(v7),
                    timed_by: None,
                }),
                ACT_EFFECT_NODE if !r.resource.member.is_empty() => {
                    if let Ok(node) = usize::try_from(v4) {
                        effects.push(Placed {
                            name: r.resource.member.clone(),
                            on: On::Node(node),
                            id: id(v7),
                            timed_by: None,
                        });
                    }
                }
                ACT_START_EFFECT => starts.push((id(v4), u32::try_from(v5).unwrap_or(0))),
                _ => {}
            }
        }
        for r in group.iter().filter(|r| r.action() == ACT_EFFECT_TIME_POINT) {
            if let Some(e) = effects.iter_mut().find(|e| e.id == id(r.values[4])) {
                e.timed_by = usize::try_from(r.values[5]).ok();
            }
        }
        let critical = controller.group(ENTRY_CRITICAL).into_iter().cloned().collect();
        let recovered = controller.group(ENTRY_RECOVERED).into_iter().cloned().collect();
        (!effects.is_empty()).then_some(BuildingEffects {
            target,
            part: p,
            points,
            effects,
            starts,
            critical,
            recovered,
        })
    }

    /// Control point `i` in the world: where it is on its node, as the node is posed now, and
    /// its direction. **The object's placed scale multiplies both** (`Control.dll:0x1001b4fa`–
    /// `0x1001b555`), so a frame made of a scaled plant's points has axes as long as its scale:
    /// 3 on C03 M03's `s_tree_34`.
    pub fn point(&self, part: &Part, i: usize) -> Option<(Vec3, Vec3)> {
        let p = self.points.get(i)?;
        let node = usize::try_from(p.nodes().0).ok()?;
        let pose = part.nodes.get(node)?;
        let at = pose.apply(p.position.map(|v| f64::from(v * part.scale)));
        let dir = rotate(pose.rotation, p.direction.map(|v| f64::from(v * part.scale)));
        let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        Some((f(at), f(dir)))
    }

    /// The node an effect hangs on, which takes it along and whose loss puts it out: action 3's
    /// own, or the one action 4's first control point is on (`Control.dll:0x10002ad8`).
    pub fn node(&self, on: On) -> Option<usize> {
        match on {
            On::Node(node) => Some(node),
            On::Points([first, ..]) => usize::try_from(self.points.get(first)?.nodes().0).ok(),
        }
    }

    /// The frame an effect hangs on now. An action-3 effect's is its node's world matrix: the
    /// instance asks `IAnimation` (interface `0xb`) slot 4 for the node with 2
    /// (`Effect.dll:0x1000625a`), which hands back the node record's `+0x20`
    /// (`AniMesh.dll:0x10005320`), the matrix the pose walk builds as the object's world matrix
    /// times the node's chain of keyed poses (`0x10008b30`, `0x1000919a`). So it stands at the
    /// node's own origin as the node is posed now, wherever the geometry the node draws lies:
    /// on 68 of `fortif.rlb`'s 112 door sounds more than 10 m from the door, 30.8 m on the three
    /// factories' side doors (docs/13, "A building's load group").
    pub fn frame(&self, part: &Part, on: On) -> Option<Frame> {
        match on {
            On::Points(points) => {
                let [a, b, c] = points.map(|i| self.point(part, i));
                Some(Frame::from_points([a?, b?, c?]))
            }
            On::Node(node) => {
                let pose = part.nodes.get(node)?;
                let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
                let at = f(pose.translation);
                let y = f(rotate(pose.rotation, [0.0, 1.0, 0.0]));
                Some(Frame::along(at, y, 1.0))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rising_mode_holds_while_its_value_falls_and_a_falling_mode_while_it_rises() {
        // A door opening, then closing: the open sound follows the rise, the close sound the fall.
        let values = [0.0, 0.4, 1.0, 0.6, 0.0, 0.5];
        let run = |mode| {
            let mut last = 0.0;
            values
                .iter()
                .map(|&v| {
                    last = monotone(mode, last, v);
                    last
                })
                .collect::<Vec<f32>>()
        };
        assert_eq!(run(MODE_RISING), vec![0.0, 0.4, 1.0, 1.0, 0.0, 0.5]);
        assert_eq!(run(MODE_FALLING), vec![0.0, 0.0, 1.0, 0.6, 0.0, 0.0]);
        assert_eq!(monotone(1, 0.7, 0.2), 0.2, "other modes take the value");
    }
}
