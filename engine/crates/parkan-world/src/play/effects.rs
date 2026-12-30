//! What a play shows and sounds of what happens in it: load groups, gun and critical effects,
//! flashes, explosions, lights and sprites (docs/11, docs/29).

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use glam::{Mat4, Vec3};
use parkan_formats::control::{
    ACT_EFFECT_OFF, ACT_EFFECT_ON, ACT_RESTART_EFFECT, ACT_START_EFFECT, CONDITIONS, ENTRY_CRITICAL,
    ENTRY_RECOVERED, ENTRY_SURFACES, SURFACES, TRIPLE_TOP_SPEED, TRIPLE_TURN, run_group,
};
use parkan_formats::exp::Explosion;
use parkan_formats::mesh::{NO_SLOT, SLOTS_PER_VARIANT};
use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};
use parkan_formats::pose::Pose;
use parkan_sim::combat::{Event, Round, RoundEnd};
use parkan_sim::effects::{Frame, Sprite};
use parkan_sim::weather::{BOLT_HEIGHT, BOLT_WIDTH};

use super::{
    GUN_EFFECTS_MADE_BEFORE_MS, LANDSCAPE_LIT, LightDisc, Lit, NO_FACE_SURFACE, Play, SHIELD_FLASH_MODE,
    SHIELD_FLASHES, VertexLight, light_nudge,
};
use crate::battle::EffectCommand;
use crate::building_fx::BuildingEffects;
use crate::fx::Owner;
use crate::robot::{ByTarget, Robot};

/// The `.exp` placement that turns an effect along the contact record's vector
/// (`Control.dll:0x10011704`).
const PLACE_CONTACT: i32 = 7;

/// `frame` taken through `pose`: its origin as a point, its axes turned.
fn carried(pose: &Pose, frame: &Frame) -> Frame {
    let out = |v: [f64; 3]| Vec3::from_array(v.map(|c| c as f32));
    let of = |v: Vec3| v.to_array().map(f64::from);
    Frame {
        origin: out(pose.apply(of(frame.origin))),
        axes: frame.axes.map(|a| out(parkan_formats::pose::rotate(pose.rotation, of(a)))),
        ..*frame
    }
}

impl Play {
    /// Every placed object's load groups as it is placed (docs/13, "A building's load group").
    pub(super) fn start_building_effects(&mut self) {
        for b in std::mem::take(&mut self.building_effects) {
            self.start_load_group(&b, 0.0);
            self.building_effects.push(b);
        }
    }

    /// One load group as its part is loaded: its action-3 and action-4 effects on its nodes and
    /// control points, each in its own time mode, then action 10's starts by id. Action 5's, the
    /// construction sphere, is left to construction.
    pub(crate) fn start_load_group(&mut self, b: &BuildingEffects, now: f64) {
        let Some(part) = self.battle.combat.targets.get(b.target).and_then(|t| t.parts.get(b.part)) else {
            return;
        };
        for e in &b.effects {
            if let Some(frame) = b.frame(part, e.on) {
                self.fx.start(Owner::Building(b.target, e.id), &e.name, frame, 1.0, now, None);
            }
        }
        for &(id, mode) in &b.starts {
            self.fx.restart(Owner::Building(b.target, id), now, Some(mode));
        }
    }

    /// The material the hero's machine draws every batch in ([`Play::camouflage_of`]).
    pub fn camouflage(&self) -> Option<&str> {
        self.camouflage_of(None)
    }

    /// Whether the detection shield of machine `t`, or of the hero for `None`, has its camouflage
    /// on: the state the AI or the player last turned it to, unless it ran out of power since.
    pub fn camouflaged(&self, t: Option<usize>) -> bool {
        match t {
            None => self.hero.pilot.switches.camouflage,
            Some(t) => match self.driving.as_ref().filter(|d| d.target == t) {
                Some(d) => d.pilot.switches.camouflage,
                None => self.machine(t).and_then(|r| r.power.as_ref()).is_some_and(|p| p.camouflaged),
            },
        }
    }

    /// The material machine `t`, or the hero for `None`, draws every batch in while its
    /// camouflage is on: that of the face its ground search holds under it, or `None` with the
    /// camouflage off or no face held, when it draws in its own (docs/07, "What a camouflaged
    /// machine wears"). A flyer's is the face under it in flight.
    ///
    /// The ground contact hands the mesh the face it holds while the detection shield's state
    /// reads `0x1000` (`Control.dll:0x1001a923`-`0x1001a95d`), and the mesh takes the
    /// material the world answers for that face (`AniMesh.dll:0x100059b8`,
    /// `Terrain.dll:0x10024e31`): on the landscape the face's **first**, `Land1.wea` at its low
    /// byte (`0x1002025c`, `0x1001add0`), and never the second laid over it; on a building's
    /// floor or a bridge the struck batch's own, in that object's wear
    /// (`AniMesh.dll:0x100135c8`).
    pub fn camouflage_of(&self, t: Option<usize>) -> Option<&str> {
        if !self.camouflaged(t) {
            return None;
        }
        let walker = match t {
            None => &self.hero.walker,
            Some(t) => &self.machine(t)?.walker,
        };
        let hit = walker.ground?;
        match (hit.solid, hit.face) {
            (Some((s, f)), _) => {
                let (part, material) = self.ground.solids.get(s)?.faces.get(f)?.skin?;
                let wear = self.battle.placed.get(s)?.wears.get(usize::from(part))?;
                wear.get(usize::from(material & 0xFF)).map(String::as_str)
            }
            (None, Some(f)) => {
                let land = &self.ground.land;
                land.layer1.get(usize::from(land.faces.get(f)?.tex1)).map(String::as_str)
            }
            // A face the insertion laid that is no piece of a map face is one of the footing's,
            // which it stamps with layer-1 slot 0 (`Terrain.dll:0x1000d9c4`).
            (None, None) if hit.laid.is_some() => self
                .ground
                .land
                .layer1
                .get(usize::from(crate::basement::FOUNDATION_LAYER))
                .map(String::as_str),
            (None, None) => None,
        }
    }

    /// Each control system's life update as it bears on its effects (docs/13, "Critical damage:
    /// block entries 6 and 7"): every effect its load group made reads its owner's life fraction,
    /// property `0x31`, which a time-mode-14 fire runs on (`Effect.dll:0x10005f2d`); and as the
    /// frame's life updates turn the owner critical block entry 6 runs, and as they turn it back
    /// entry 7, each over the condition bytes with byte 14 as it stood before
    /// ([`Play::life_updates`]). A tree's and the hero's switch on the fires their load groups
    /// made switched off -- `tree_flame`, `smoke_fr_01` -- and switch them off again.
    pub(super) fn critical_damage(&mut self) {
        use parkan_formats::control::COND_CRITICAL;
        use parkan_sim::critical::life_fraction;
        let turns = std::mem::take(&mut self.critical_turns);
        let turned = |t: usize| turns.iter().rev().find(|(x, _)| *x == t).map(|&(_, on)| on);
        let mut switches: Vec<(Owner, bool)> = Vec::new();
        for i in 0..self.building_effects.len() {
            let t = self.building_effects[i].target;
            let Some(target) = self.battle.combat.targets.get(t) else { continue };
            let (total, full) = target.life_totals();
            if full <= 0.0 {
                continue;
            }
            let b = &self.building_effects[i];
            let fraction = life_fraction(total, full);
            for e in &b.effects {
                for instance in self.fx.owned(Owner::Building(t, e.id)) {
                    instance.life = fraction;
                }
            }
            let Some(on) = turned(t) else { continue };
            let mut conditions = [false; CONDITIONS];
            conditions[COND_CRITICAL] = !on;
            let group = if on { &b.critical } else { &b.recovered };
            switches.extend(
                crate::building_fx::switches(group, &conditions)
                    .into_iter()
                    .map(|(id, on)| (Owner::Building(t, crate::building_fx::key(b.part, id)), on)),
            );
        }
        let (total, full) =
            self.hero_lives().fold((0.0f32, 0.0f32), |(t, f), l| (t + l.total(), f + l.full()));
        if full > 0.0 {
            let fraction = life_fraction(total, full);
            for e in &self.chassis_effects {
                for instance in self.fx.owned(Owner::Chassis(e.id)) {
                    instance.life = fraction;
                }
            }
            if let Some(on) = turned(self.battle.combat.hero_index()) {
                let mut conditions = self.ground_conditions();
                conditions[COND_CRITICAL] = !on;
                let entry = if on { ENTRY_CRITICAL } else { ENTRY_RECOVERED };
                let group: Vec<parkan_formats::control::Reference> =
                    self.hero.walker.controller.group(entry).into_iter().cloned().collect();
                switches.extend(
                    crate::building_fx::switches(&group, &conditions)
                        .into_iter()
                        .map(|(id, on)| (Owner::Chassis(id), on)),
                );
            }
        }
        for (owner, on) in switches {
            self.fx.switch(owner, on);
        }
    }

    /// A placed object's load-group effects follow the nodes they hang on. One on a node an item
    /// plays, a door's, a deflector's or a barrel's, reads the item's channel value, as time
    /// modes 4, 16 and 17 read a node's animation value (docs/11, "Effect time t"), and one whose
    /// node is gone or damaged is put out until it is whole ([`Instance::point_lost`]). A unit's
    /// read its speed and its spin over its controller's own two triples (`Effect.dll:0x10005d56`,
    /// `0x10005e2e`), which its dust and its engines run on.
    ///
    /// [`Instance::point_lost`]: parkan_sim::effects::Instance::point_lost
    pub(super) fn follow_building_effects(&mut self) {
        use crate::fx::Placing;

        let mut places: HashMap<(usize, i32), Placing> = HashMap::new();
        let robots: HashMap<usize, &Robot> = self.robots.iter().map(|(t, r)| (*t, r)).collect();
        for b in &self.building_effects {
            let Some(part) = self.battle.combat.targets.get(b.target).and_then(|t| t.parts.get(b.part))
            else {
                continue;
            };
            let items = self.buildings.iter().find(|d| d.target == b.target);
            let life = part.life.as_ref();
            for e in &b.effects {
                let (Some(frame), Some(node)) = (b.frame(part, e.on), b.node(e.on)) else { continue };
                let timed = e.timed_by.unwrap_or(node);
                let value = items
                    .and_then(|d| d.node_value(b.part, timed))
                    .or_else(|| robots.get(&b.target)?.node_value(b.part, timed))
                    .map(|v| v.clamp(0.0, 1.0));
                let gone = life.and_then(|l| l.nodes.get(node)).is_some_and(|n| n.hidden() || n.flying());
                let damaged = crate::capture::node_value(life, node) != 0;
                places.insert((b.target, e.id), Placing { frame, value, gone, damaged });
            }
        }
        self.fx.follow(|owner, _| match owner {
            Owner::Building(t, id) => places.get(&(t, id)).copied(),
            _ => None,
        });
        let ratio = |v: [f32; 3], top: [f32; 3]| {
            let (v, top) = (Vec3::from_array(v).length(), Vec3::from_array(top).length());
            if top > 0.0 { v / top } else { 0.0 }
        };
        for (owner, instance) in &mut self.fx.instances {
            let Some(robot) = owner.target().and_then(|t| robots.get(&t)) else { continue };
            let (body, frame) = (&robot.walker.body, &robot.walker.controller);
            instance.speed = ratio(body.velocity, frame.triples[TRIPLE_TOP_SPEED]);
            instance.spin = ratio(body.spin, frame.triples[TRIPLE_TURN]);
        }
    }

    /// The sun's draw tells every unit and building when its light crosses 1.1, message 6 with 23
    /// for day and 24 for night (`Terrain.dll:0x1007e77b`–`0x1007e7a0`, `0x1007d7e0`, which walks
    /// the queue's lists 4 and 3), and once at its first draw. The effect manager of each keeps it,
    /// and a lamp's effect time stands at 0 by day (docs/11, "A lamp burns by night"). Only what
    /// stands at the turn hears it, so a building raised by day keeps its lamps lit until the next.
    pub(super) fn turn_lamps(&mut self) {
        let Some(by_day) = self.weather.as_ref().map(|w| w.by_day(self.hero.time_ms)) else { return };
        if self.sun_told != Some(by_day) {
            self.sun_told = Some(by_day);
            self.daylit.clear();
            if by_day {
                let told = |k: u32| matches!(k, KIND_UNIT | KIND_BUILDING);
                self.daylit.extend((0..self.units.len()).filter(|&t| told(self.units[t].kind)));
            }
        }
        for (owner, instance) in &mut self.fx.instances {
            instance.by_day = owner.target().is_some_and(|t| self.daylit.contains(&t));
        }
    }

    /// What a unit's controller asks of its effects as it goes (docs/13, "A unit's load groups"):
    /// each contact that landed runs its group, and a change of the surface under it runs the
    /// block entry of the new one, 10 plus its id (`Control.dll:0x1001ab39`–`0x1001ab4d`). Action
    /// 10 starts an effect in the record's time mode and 11 lets it fall back into its own; a
    /// wheeled or tracked chassis's `dust_*` are held at time 0 on stone by the first and given
    /// back to its speed on sand and grass by the second (docs/24, "The eleven surface groups
    /// switch the dust").
    pub(super) fn step_unit_groups(&mut self, now: f64) {
        let mut asks: Vec<(usize, i32, i32, i32)> = Vec::new();
        for r in 0..self.robots.len() {
            let t = self.robots[r].0;
            let landed = std::mem::take(&mut self.robots[r].1.walker.landed);
            if !self.battle.combat.targets.get(t).is_some_and(|x| x.alive) {
                continue;
            }
            let walker = &self.robots[r].1.walker;
            let conditions = self.conditions_on(walker.ground);
            let surface = conditions[..SURFACES].iter().position(|&on| on);
            let mut groups = Vec::new();
            if let Some(state) = walker.controller.states.get(walker.machine.current) {
                for c in landed {
                    if let Some(contact) = state.contacts.get(c).filter(|c| c.group >= 0) {
                        groups.push(walker.controller.group_at(contact.group));
                    }
                }
            }
            if surface.is_some() && self.unit_surfaces.get(&t).copied() != surface {
                groups.push(walker.controller.group(ENTRY_SURFACES + surface.unwrap_or(0)));
            }
            for group in groups {
                for x in run_group(&group, &conditions) {
                    asks.push((t, x.action(), x.values[4], x.values[5]));
                }
            }
            if let Some(s) = surface {
                self.unit_surfaces.insert(t, s);
            }
        }
        for (t, action, id, mode) in asks {
            self.ask_effect(Owner::Building(t, id), action, mode, now);
        }
    }

    /// One record of a group run on the effects `owner` holds: 10, 11, 18 or 19.
    fn ask_effect(&mut self, owner: Owner, action: i32, mode: i32, now: f64) {
        match action {
            ACT_START_EFFECT => self.fx.restart(owner, now, u32::try_from(mode).ok()),
            ACT_RESTART_EFFECT => self.fx.back_to_own(owner),
            ACT_EFFECT_ON => self.fx.switch(owner, true),
            ACT_EFFECT_OFF => self.fx.switch(owner, false),
            _ => {}
        }
    }

    /// Each fitted gun's effects (docs/29, "What a shot plays"): its load group's, created and
    /// started the first time the gun is seen, follow their control points or their node, and a
    /// time-mode-4 one reads the value of the barrel channel that plays its node, so a cannon's flash and
    /// its report run through each stroke; as a barrel starts its stroke the gun's shot group
    /// runs. A deleted unit's go with it (`World3D.dll!KillGameObject`).
    pub(super) fn follow_gun_effects(&mut self, now: f64) {
        let Play { robots, emplacements, fx, units, battle, gun_effects_made, .. } = self;
        // A gun built into a turret or a body runs its shot group on the effects that part's own
        // load group made: an animal's `sht_anl_03` and `_04` is started and let fall at once.
        let mut asks: Vec<(Owner, i32, i32)> = Vec::new();
        for (t, robot) in robots.iter_mut().chain(emplacements.iter_mut()) {
            let t = *t;
            if units.get(t).is_some_and(|u| u.deleted) || battle.combat.targets.get(t).is_none() {
                if robot.gun_parts.iter().flatten().any(|f| f.running) {
                    fx.retain(|o, _| !matches!(o, Owner::Gun(x, _, _) | Owner::Shot(x, _) if *x == t));
                    robot.gun_parts.iter_mut().flatten().for_each(|f| f.running = false);
                }
                continue;
            }
            for g in 0..robot.guns.len() {
                let strokes = std::mem::take(&mut robot.guns[g].stroked).len();
                let Some(Some(fitted)) = robot.gun_parts.get(g) else {
                    if strokes > 0 {
                        asks.extend(robot.built_in_shot(g).into_iter().map(|(action, id, mode)| {
                            (Owner::Building(t, crate::building_fx::key(robot.turret_part, id)), action, mode)
                        }));
                    }
                    continue;
                };
                // An effect whose points or node the gun's part does not carry is not made.
                let frame = |e: &crate::robot::GunEffect| robot.fitted_frame(g, e.on);
                if !fitted.running {
                    // An effect runs in its own mode from its making, and a laser's report is in
                    // mode 1, once through. The game makes a mission's before its first frame,
                    // behind the loading screen, where that run is over before anything is heard:
                    // no recording has one as its mission starts.
                    let made = if *gun_effects_made { now } else { now - GUN_EFFECTS_MADE_BEFORE_MS };
                    for e in &fitted.effects {
                        if let Some(frame) = frame(e) {
                            fx.start(Owner::Gun(t, g, e.id), &e.name, frame, 1.0, made, None);
                        }
                    }
                    for &(id, mode) in &fitted.starts {
                        fx.restart(Owner::Gun(t, g, id), now, mode);
                    }
                }
                for e in &fitted.effects {
                    let value = robot.guns[g]
                        .barrels
                        .iter()
                        .find(|b| fitted.channels.get(b.channel).is_some_and(|c| c.node == e.node))
                        .map_or(0.0, |b| b.value(robot.time_ms));
                    let Some(frame) = frame(e) else { continue };
                    for instance in fx.owned(Owner::Gun(t, g, e.id)) {
                        instance.frame = frame;
                        instance.value = value;
                    }
                }
                for _ in 0..strokes {
                    for act in &fitted.shot {
                        match act {
                            crate::robot::ShotAct::Create(e) => {
                                if let Some(frame) = frame(e) {
                                    fx.start(Owner::Shot(t, g), &e.name, frame, 1.0, now, None);
                                }
                            }
                            &crate::robot::ShotAct::Start((id, mode)) => {
                                fx.restart(Owner::Gun(t, g, id), now, mode)
                            }
                        }
                    }
                }
                if let Some(Some(fitted)) = robot.gun_parts.get_mut(g) {
                    fitted.running = true;
                }
            }
        }
        *gun_effects_made = true;
        for g in &mut self.hero.guns {
            g.stroked.clear();
        }
        for (owner, action, mode) in asks {
            self.ask_effect(owner, action, mode, now);
        }
    }

    /// Load the mission's weather from its directory's `sky.ske` and `sky.wea`, and the
    /// effects its lightning plays, so their looks resolve with the rest
    /// ([`Play::draw_rounds`]).
    pub fn load_weather(&mut self, mission_dir: &Path) {
        self.weather = crate::weather::Weather::load(mission_dir);
        for effect in self.weather.as_ref().map(|w| w.bolt_effects()).unwrap_or_default() {
            self.fx.template(&effect);
        }
    }

    /// The lightning's update (`Terrain.dll:0x10071cb0`): a strike puts its effect at a point
    /// drawn over the map's box, [`BOLT_HEIGHT`] ÷ 2 above the ground there, in a frame 40 ×
    /// 40 × 600 that is mirrored across one time in two, started in time mode 1 and switched
    /// on (`0x10071d70`). The object keeps one instance of the effect, so the last strike's
    /// goes as this one's is made. It calls nothing else: a bolt hurts nothing. The flash is
    /// the effect's own light, which the effects' lights carry like any other (docs/11, "What
    /// a light does to a surface").
    ///
    /// The ground is [`Ground::strike_floor`]'s: the face nearest the map box's floor of
    /// everything standing at the point, which over a lake is the bed. Where nothing answers,
    /// the game's query leaves its record's height unwritten; no point of the shipped
    /// landscapes lacks a face (0 of 118800 lattice points, docs/10, "Lightning"), and here the
    /// box's floor stands for it.
    pub(super) fn lightning(&mut self, now_ms: f64) {
        let (lo, hi) = self.ground.bounds();
        let Some((strike, effect)) = self.weather.as_mut().and_then(|w| w.strike(now_ms, lo, hi)) else {
            return;
        };
        let ground =
            self.ground.strike_floor(strike.x, strike.y).unwrap_or_else(|| self.ground.world_box().0.z);
        let across = if strike.mirrored { -Vec3::Y } else { Vec3::Y };
        let frame = Frame {
            origin: Vec3::new(strike.x, strike.y, ground + BOLT_HEIGHT * 0.5),
            axes: [Vec3::X * BOLT_WIDTH, across * BOLT_WIDTH, Vec3::Z * BOLT_HEIGHT],
            points: true,
        };
        self.fx.remove(Owner::Lightning);
        self.fx.start(Owner::Lightning, &effect, frame, 1.0, now_ms, Some(parkan_formats::fxid::TIME_ONCE));
    }

    /// This frame's rain and snow through `view`, updated to now as the game's draw updates
    /// them (docs/10, "The weather").
    pub fn weather_specks(&mut self, view: &parkan_sim::weather::View) -> Vec<crate::weather::Drawn> {
        let now = self.hero.time_ms;
        self.weather.as_mut().map(|w| w.specks(now, view)).unwrap_or_default()
    }

    /// The rain's background sound and its volume in decibels, while it rains.
    pub fn rain_sound(&self) -> Option<(String, f32)> {
        self.weather.as_ref().and_then(|w| w.rain_sound(self.hero.time_ms))
    }

    /// The materials of every owner whose explosion can play a lump that names none, which it
    /// then wears (docs/11, "Type 10 is a lump of geometry"): list 0 of a target's, the hero's
    /// and a round's own material manager.
    pub(super) fn preload_owner_materials(&mut self) {
        let mut lists: Vec<Rc<[String]>> = Vec::new();
        for t in 0..self.battle.placed.len() {
            let plays =
                self.battle.placed[t].explosions.iter().flatten().flatten().cloned().collect::<Vec<_>>();
            if plays.iter().any(|e| self.fx.plays_nameless_lump(e)) {
                lists.extend(self.owner_materials(t));
            }
        }
        let hero: Vec<Explosion> = self.hero.blasts.iter().flatten().flatten().cloned().collect();
        if hero.iter().any(|e| self.fx.plays_nameless_lump(e)) {
            lists.extend(self.hero_materials());
        }
        for k in 0..self.battle.combat.kinds.len() {
            let kind = &self.battle.combat.kinds[k];
            let plays: Vec<Explosion> = kind.explosions().cloned().collect();
            if plays.iter().any(|e| self.fx.plays_nameless_lump(e)) {
                lists.extend(self.battle.kinds.get(k).map(|l| l.wear.clone()));
            }
        }
        for list in &lists {
            self.fx.preload_materials(list.iter());
        }
    }

    /// Target `t`'s own materials as its manager's material manager holds them: list 0, its first
    /// part's wear (docs/11, "What an explosion plays").
    fn owner_materials(&self, t: usize) -> Option<Rc<[String]>> {
        self.battle.placed.get(t)?.wears.first().map(|w| w.clone().into())
    }

    /// The hero's own materials, its first part's wear.
    fn hero_materials(&self) -> Option<Rc<[String]>> {
        self.hero.parts.first().map(|p| p.mesh.wear.materials.clone().into())
    }

    /// A node of the hero's destroyed: its explosion at its sphere's centre, as a placed
    /// unit's node plays its own (docs/26).
    fn hero_node_blast(&mut self, p: usize, n: usize, now: f64) {
        let Some(Some(exp)) = self.hero.blasts.get(p).and_then(|b| b.get(n)).cloned() else { return };
        let mesh = self.hero.parts[p].mesh.clone();
        let Some(slot) = mesh.mesh.slots.get(usize::from(mesh.mesh.nodes[n].slot_index[0])) else { return };
        let node = self.hero.placement().compose(&self.hero.part_pose(p, n));
        let wear = self.hero_materials();
        self.node_blast(&exp, &node, slot.sphere, 1.0, now, wear, crate::fx::Exploded::Hero);
    }

    /// A hit met target `t`'s shield (`0x1002c83e`, played at `0x10025ca0`): the generator's
    /// effect at the bubble's centre, its first axis toward the hit, sized by the bubble's
    /// radius, in time mode 1, on the next of its three instances, the fourth restarting the
    /// first.
    /// It is kept on the object's node 0 (`0x1002c9ed`), and so goes and turns with it.
    pub(super) fn shield_flash(&mut self, t: usize, point: Vec3, now: f64) {
        let Some(target) = self.battle.combat.target(t) else { return };
        let Some(shield) = target.shield.as_ref().filter(|s| !s.effect.is_empty()) else { return };
        // The bubble the sector pick took the hit's direction from (`Control.dll:0x1002c5cf`):
        // a building's construction sphere, a unit's agent sphere.
        let (name, (centre, radius)) = (shield.effect.clone(), target.bubble_sphere());
        let frame = Frame::along(centre, point - centre, radius);
        let held = self.first_node(t).map(|node| carried(&node.invert(), &frame));
        let flashes = self.shield_flashes.entry(t).or_default();
        let owner = Owner::Shield(t, flashes.next);
        flashes.held[flashes.next] = held;
        flashes.next = (flashes.next + 1) % SHIELD_FLASHES;
        self.fx.retain(|o, _| *o != owner);
        self.fx.start(owner, &name, frame, 1.0, now, Some(SHIELD_FLASH_MODE));
    }

    /// Where target `t`'s node 0 stands in the world: a machine's, and none for a building, which
    /// goes nowhere.
    fn first_node(&self, t: usize) -> Option<Pose> {
        let robot = if self.is_hero(t) { &self.hero.robot } else { self.robots.of(t)? };
        Some(robot.placement().compose(&robot.part_pose(robot.chassis_part, 0)))
    }

    /// Every shield flash goes and turns with its machine's node 0.
    pub(super) fn follow_shield_flashes(&mut self) {
        let mut stand = Vec::new();
        for (&t, flashes) in &self.shield_flashes {
            let Some(node) = self.first_node(t) else { continue };
            let held = flashes.held.iter().enumerate();
            stand.extend(held.filter_map(|(k, f)| Some((Owner::Shield(t, k), carried(&node, f.as_ref()?)))));
        }
        for (owner, frame) in stand {
            for instance in self.fx.owned(owner) {
                instance.frame = frame;
            }
        }
    }

    /// The chassis's node effects follow their nodes, and each foot that landed runs its
    /// contact's group over the ground's condition bytes: action 10 restarts its step
    /// effect in the record's time mode (docs/13, "A footstep, end to end").
    pub(super) fn footsteps(&mut self) {
        let now = self.hero.time_ms;
        for e in self.chassis_effects.clone() {
            let (at, y) = self.hero.chassis_point(e.node);
            for instance in self.fx.owned(Owner::Chassis(e.id)) {
                instance.frame = Frame::along(at, y, 1.0);
            }
        }
        let landed = std::mem::take(&mut self.hero.walker.landed);
        if landed.is_empty() {
            return;
        }
        let conditions = self.ground_conditions();
        let controller = &self.hero.walker.controller;
        let Some(state) = controller.states.get(self.hero.walker.machine.current) else { return };
        let mut starts = Vec::new();
        for c in landed {
            let Some(contact) = state.contacts.get(c).filter(|c| c.group >= 0) else { continue };
            let records = controller.group_at(contact.group);
            for r in run_group(&records, &conditions) {
                if r.action() == ACT_START_EFFECT {
                    starts.push((r.values[4], u32::try_from(r.values[5]).ok()));
                }
            }
        }
        for (id, mode) in starts {
            self.fx.restart(Owner::Chassis(id), now, mode);
        }
    }

    /// A round's flight is over (docs/29, "A beam outlives its round"): its hit, edge or range
    /// group runs on its effects, and it stays where it stopped for its controller's `+92` ms.
    pub(super) fn spend(&mut self, round: Round, end: RoundEnd, now: f64) {
        let Some(kind) = self.battle.kinds.get(round.kind) else { return };
        // A round a blast destroyed already has its death time, set as it died.
        let gone = now + round.dying.map_or(kind.death_ms, |left| f64::from(left.max(0.0)) * 1000.0);
        for command in kind.ends[end as usize].clone() {
            match command {
                EffectCommand::Start(id, mode) => {
                    self.fx.restart(Owner::Round(round.id, id), now, Some(mode))
                }
                EffectCommand::Switch(id, on) => self.fx.switch(Owner::Round(round.id, id), on),
                EffectCommand::Delete(id) => self.fx.remove(Owner::Round(round.id, id)),
            }
        }
        self.spent.push((round, gone));
    }

    /// Node 0 of the unit that fired a round, in the world: the hero's for `None`, else the
    /// robot's whose target `owner` is.
    /// It is the matrix `AniMesh` slot `0x10` hands the effect manager for its argument 2: the
    /// node record's `+0x20`, the unit's placement and the node as posed (docs/29, "Not
    /// established").
    pub(super) fn node_zero(&self, owner: Option<usize>) -> Option<Pose> {
        let robot = match owner {
            None => &self.hero.robot,
            Some(t) => self.robots.of(t)?,
        };
        Some(robot.placement().compose(&robot.chassis_pose(0)))
    }

    /// A round's control points in the world, as action 4's frame.
    pub(super) fn round_frame(&self, r: &Round, points: [usize; 3]) -> Frame {
        let axes = round_axes(r);
        let world = |v: [f32; 3]| axes[0] * v[0] + axes[1] * v[1] + axes[2] * v[2];
        let at = |i: usize| {
            self.battle.kinds[r.kind]
                .points
                .get(i)
                .map_or((r.position, Vec3::Y), |p| (r.position + world(p.position), world(p.direction)))
        };
        Frame::from_points([at(points[0]), at(points[1]), at(points[2])])
    }

    /// What an event plays: a round's explosion where it struck or ran out, and a
    /// destroyed node's own.
    pub(super) fn effects_for(&mut self, e: &Event, now: f64) {
        match e {
            Event::Struck { round, target, part, node, point } => {
                let kind = &self.battle.combat.kinds[round.kind];
                let Some(exp) = kind.hit.clone() else { return };
                let (surface, axis) = match (target, node) {
                    // A round a bubble stopped: its contact record is the object, node −2 and
                    // the sector, with no face (`Control.dll:0x1000d23f`–`0x1000d283`), which
                    // the damage stage gives surface 10 (`0x10011487`, `0x1001150b`), the
                    // `.exp`'s slot 11; and placement 7 turns it along the record's own vector,
                    // the unit vector from the bubble's centre to the hit the sector pick writes
                    // back (`0x1002c5da`–`0x1002c601`, `0x1002c84e`, `0x1002c9fd`).
                    (Some(t), None) => {
                        let centre = self.battle.combat.target(*t).map(|x| x.bubble_sphere().0);
                        let normal =
                            centre.map_or(-round.forward, |c| (*point - c).normalize_or(-round.forward));
                        (Some(NO_FACE_SURFACE), normal)
                    }
                    (None, _) => {
                        let face = self.ground.segment(round.previous, *point + round.forward * 0.01);
                        // A footing's faces are in no mesh, so they name no surface and the
                        // explosion stands on end, as it does on level ground.
                        let hit = face.and_then(|s| s.triangle);
                        let surface = hit.and_then(|t| self.surface(t));
                        let normal =
                            hit.map_or(Vec3::Z, |t| Vec3::from_array(self.ground.land.faces[t].normal));
                        (surface, normal)
                    }
                    (Some(t), Some(_)) => (self.struck_class(*t, *part, round, *point), -round.forward),
                };
                // Placement 7 turns the effect to the struck face; a round's `.exp` radius is its size.
                // Its lumps that name no material wear the round's own.
                let wear = self.battle.kinds.get(round.kind).map(|k| k.wear.clone());
                self.fx.explode(&exp, surface, Frame::along(*point, axis, 1.0), exp.radius, now, wear);
            }
            Event::Exploded { kind, point, forward, at_range: true } => {
                if let Some(exp) = self.battle.combat.kinds[*kind].range_end.clone() {
                    self.explode_in_the_air(&exp, *kind, *point, *forward, now);
                }
            }
            // A round a blast destroyed in the air: its node 0's `.exp` where that node is
            // (docs/26, "What a blast reaches").
            Event::Blown { round, point } => {
                if let Some(exp) = self.battle.combat.kinds[round.kind].hit.clone() {
                    self.explode_in_the_air(&exp, round.kind, *point, round.forward, now);
                }
            }
            // One of the other nodes of a round of more than one, its own `.exp`.
            Event::NodeWent { round, node, point } => {
                let nodes = &self.battle.combat.kinds[round.kind].nodes;
                if let Some(exp) = nodes.get(node - 1).and_then(|n| n.blast.clone()) {
                    self.explode_in_the_air(&exp, round.kind, *point, round.forward, now);
                }
            }
            Event::Staged { target, part, node } if *target == self.battle.combat.hero_index() => {
                self.hero_node_blast(*part, *node, now);
            }
            // A node's stage rising plays its `.exp` at its sphere's centre (docs/26).
            Event::Staged { target, part, node } => {
                let Some(Some(exp)) = self
                    .battle
                    .placed
                    .get(*target)
                    .and_then(|p| p.explosions.get(*part))
                    .and_then(|p| p.get(*node))
                    .cloned()
                else {
                    return;
                };
                let p = &self.battle.combat.targets[*target].parts[*part];
                let block = p.life.as_ref().and_then(|l| l.nodes.get(*node)).map_or(0, |l| l.block());
                let slots = p.mesh.nodes[*node].slot_index;
                let slot = [slots[block * SLOTS_PER_VARIANT], slots[0]].into_iter().find(|&s| s != NO_SLOT);
                let Some(slot) = slot.and_then(|s| p.mesh.slots.get(usize::from(s))) else { return };
                let (pose, sphere, scale) = (p.nodes[*node], slot.sphere, p.scale);
                let lost = p.life.as_ref().and_then(|l| l.nodes.get(*node)).map_or(0.0, |n| n.lost);
                let wear = self.owner_materials(*target);
                self.node_blast(&exp, &pose, sphere, scale, now, wear, crate::fx::Exploded::Target(*target));
                // A blast `.exp` is a hit as a round's is (`0x10011794`): `ratio × damage + the life
                // lost since the last stage check`, in its radius times the node's sphere's, about
                // that sphere's centre. Queued, as the game queues it on the object, for the next
                // frame. Only `o_tur_la_06`'s node 1 names one outside the rounds, on no shipped
                // design (docs/26, "Whose hit it is, and whom it spares").
                if exp.kind == parkan_formats::exp::HIT_AREA {
                    let [cx, cy, cz, r] = sphere;
                    let c = pose.apply([cx, cy, cz].map(|v| f64::from(v * scale)));
                    let centre = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
                    let ratio = self.battle.combat.targets[*target].level_ratio;
                    let events = self.battle.combat.node_blast(
                        *target,
                        *part,
                        *node,
                        centre,
                        exp.radius * r * scale,
                        ratio * exp.damage + lost,
                    );
                    self.pending_events.extend(events);
                }
            }
            _ => {}
        }
    }

    /// The `.exp` of a round that struck nothing, out of range or taken by a blast, at `point`: its
    /// contact record names no object and holds the world's up, (0, 0, 1), as every collision pass
    /// leaves it (`Control.dll:0x1001c0b4`-`0x1001c10f`). So it plays [`NO_FACE_SURFACE`]'s slot,
    /// or slot 0 where that is unset; and it stands on end under [`PLACE_CONTACT`], and under
    /// placement 0 lies along the round's second axis, the way it flies.
    fn explode_in_the_air(&mut self, exp: &Explosion, kind: usize, point: Vec3, forward: Vec3, now: f64) {
        let wear = self.battle.kinds.get(kind).map(|k| k.wear.clone());
        let axis = if exp.placement == PLACE_CONTACT { Vec3::Z } else { forward };
        self.fx.explode(exp, Some(NO_FACE_SURFACE), Frame::along(point, axis, 1.0), exp.radius, now, wear);
    }

    /// A destroyed node's explosion, on the node posed at `node` with its slot's `sphere`.
    /// Placement 0 is the node's second axis; a node's size is the radius × its sphere's. It is
    /// made on the object's own manager, so its lumps are lit by that object's draw (`by`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn node_blast(
        &mut self,
        exp: &Explosion,
        node: &Pose,
        sphere: [f32; 4],
        scale: f32,
        now: f64,
        owner: Option<Rc<[String]>>,
        by: crate::fx::Exploded,
    ) {
        let [cx, cy, cz, r] = sphere;
        let c = node.apply([cx, cy, cz].map(|v| f64::from(v * scale)));
        let centre = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
        let y = parkan_formats::pose::rotate(node.rotation, [0.0, 1.0, 0.0]);
        let axis = Vec3::new(y[0] as f32, y[1] as f32, y[2] as f32);
        if let Some(id) =
            self.fx.explode(exp, None, Frame::along(centre, axis, 1.0), exp.radius * r * scale, now, owner)
        {
            self.fx.exploded.insert(id, by);
        }
    }

    /// The effects' point lights drawn on the landscape this frame (`Terrain.dll:0x1002a130`,
    /// docs/11, "What a light does to a surface"): for each light the shade emulates -- a point
    /// light, not owner-only, not flagged `0x20000000`, its range above 0 -- the light template
    /// over every drawn landscape face within its range, clipped to the face. Each comes with the
    /// template's look, the light's colour over its own length, and a quarter of that length,
    /// held at 2, as its alpha (`0x1002adb4`–`0x1002ae41`). `view` places a corner's depth, the
    /// vertex nudge taking it toward `eye` ([`light_nudge`]).
    ///
    /// No object takes the template: a mesh batch would need `0x800` in its batch word, which is
    /// the file's own -- the mesh hands the shade the stream-13 record's first dword out of a
    /// read-only view of the archive, or-ing in `0x20` alone (`AniMesh.dll:0x100134d0`) -- and 0
    /// of the 15153 shipped batches carry it. What lights an object is the shade's vertex
    /// lighter ([`Self::vertex_lights`]).
    ///
    /// The gate is face field 0's `0x200` ([`LANDSCAPE_LIT`]): the record the cell draw tests
    /// is the landscape's face query's own, which copies the face record's first dword into its
    /// `+0x3c` at every ask (`Terrain.dll:0x1001a52c`–`0x1001a531`). Every shipped face carries
    /// it, and so does every face a building's insertion lays, the footing's `0x300` among them
    /// (`0x1000d9d8`): the footing's band takes the disc as the ground does.
    ///
    /// STAND-IN: docs/11-effects/evidence/lights.md#what-switches-the-disc-on -- the
    /// game draws the disc on the pieces of a cut face left outside a building's outer contour,
    /// which keep the face's own flags (docs/03, "What a basement face wears"); here a face whose
    /// centre is cut away is passed over whole, and one whose centre is not is drawn whole.
    ///
    /// The call is the cell draw's own, face by face, so a disc lies on the faces drawn: `levels`
    /// gives each square's from `eye` through a camera of field of view `field`, or, where it holds
    /// no runs, the full detail everywhere.
    pub fn light_discs(
        &self,
        eye: Vec3,
        view: Mat4,
        levels: &crate::terrain::Levels,
        field: f32,
    ) -> Vec<LightDisc> {
        use parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT;
        use parkan_sim::effects::{LIGHT_NOT_EMULATED, LIGHT_OWNER_ONLY, light_disc};
        let Some(look) = self.fx.light_look else { return Vec::new() };
        let land = &self.ground.land;
        let chosen = (!levels.runs.is_empty()).then(|| levels.choose([eye.x, eye.y], field));
        let mut out = Vec::new();
        for light in self.fx.lights(self.hero.time_ms) {
            if light.flags & (LIGHT_NOT_EMULATED | LIGHT_OWNER_ONLY) != 0 || light.range <= 0.0 {
                continue;
            }
            let length = light.colour.length();
            if length <= 0.0 {
                continue;
            }
            let tint = (light.colour / length).to_array();
            let alpha = 0.25 * length.min(2.0);
            let (p, r) = (light.position, light.range);
            let (lo, hi) = ([p.x - r, p.y - r], [p.x + r, p.y + r]);
            let faces = match &chosen {
                Some(chosen) => levels.faces_drawn(land, chosen, lo, hi),
                None => self.ground.faces_in(lo, hi),
            };
            for f in faces {
                let face = &land.faces[f];
                if face.flags & LANDSCAPE_LIT == 0 || face.flags & FLAGS_LIQUID_BED_BIT != 0 {
                    continue;
                }
                let tri = face.vertices.map(|v| Vec3::from_array(land.positions[usize::from(v)]));
                let centre = (tri[0] + tri[1] + tri[2]) / 3.0;
                if self.ground.cut(centre.x, centre.y) {
                    continue;
                }
                let polygon: Vec<(Vec3, [f32; 2])> = light_disc(tri, p, r)
                    .into_iter()
                    .map(|(q, uv)| (light_nudge(eye, q, (view * q.extend(1.0)).w), uv))
                    .collect();
                if polygon.len() >= 3 {
                    out.push(LightDisc { look, polygon, tint, alpha });
                }
            }
            // The footings' faces, flags `0x300`, within the light's box.
            for tri in self.ground.cuts().iter().flat_map(|c| &c.faces) {
                let (lo, hi) = (tri[0].min(tri[1]).min(tri[2]), tri[0].max(tri[1]).max(tri[2]));
                if lo.x > p.x + r || hi.x < p.x - r || lo.y > p.y + r || hi.y < p.y - r {
                    continue;
                }
                let polygon: Vec<(Vec3, [f32; 2])> = light_disc(*tri, p, r)
                    .into_iter()
                    .map(|(q, uv)| (light_nudge(eye, q, (view * q.extend(1.0)).w), uv))
                    .collect();
                if polygon.len() >= 3 {
                    out.push(LightDisc { look, polygon, tint, alpha });
                }
            }
        }
        out
    }

    /// The effects' point lights the vertices are lit with this frame (docs/11, "What a light
    /// does to a surface"): every draw item, an object's batch or a landscape cell's, carries
    /// the lights the shade gathered for it (`Terrain.dll:0x100457c5`, `0x1004482a`), and the
    /// item's render hands them, with its material, to the shade's own lighter
    /// (`0x1002ff31`–`0x1002ffa1`, `CShade::ShadeIndexedStrided` at `0x1004df70`). The gather
    /// (`0x100479c0`) keeps a point light whose range is not 0 and whose sphere meets the
    /// object's, an owner-only one (`0x80000000`) only on its owner. **`0x20000000` is not
    /// asked**: the lamps, the generator's ball and `mineglow` light as any other, and only
    /// the landscape's emulation passes them over.
    ///
    /// Each light comes with whom it lights. An owner-only light whose owner draws nothing a
    /// light could find here is left out. What a building's rooms shine on a unit in them is
    /// none of these: it is six lights of the unit's own ([`Play::room_light`]).
    ///
    /// STAND-IN: docs/11-effects/evidence/lights.md#which-lights-reach-what -- a
    /// unit's parts are agents with a light manager each, and a round is one too; here an
    /// owner-only light on a unit's gun lights the whole unit, and one on a round lights nothing.
    pub fn vertex_lights(&self) -> Vec<VertexLight> {
        use crate::fx::Owner;
        use parkan_sim::effects::LIGHT_OWNER_ONLY;
        self.fx
            .owned_lights(self.hero.time_ms)
            .into_iter()
            .filter_map(|(owner, light)| {
                let lit = if light.flags & LIGHT_OWNER_ONLY == 0 {
                    Lit::Everything
                } else {
                    match owner {
                        Owner::Building(t, _)
                        | Owner::Gun(t, _, _)
                        | Owner::Shot(t, _)
                        | Owner::Shield(t, _) => Lit::Target(t),
                        Owner::Turret(_) | Owner::Chassis(_) => Lit::Hero,
                        // The lightning's effect hangs in the landscape's own manager
                        // (`Terrain.dll:0x10071a8d`); `env_lightning`'s light is kind 7, which
                        // is not owner-only, so it lights everything above.
                        Owner::World | Owner::Round(..) | Owner::Lode(_) | Owner::Lightning => return None,
                    }
                };
                Some(VertexLight { light, lit })
            })
            .collect()
    }

    /// Every effect sprite at the current time, as seen from `eye`: an instance that tests
    /// its point casts a ray to it from the eye, and nothing struck is in view
    /// (`docs/11-effects/`, "Bit 8 and the tested point").
    ///
    /// The game tests **once per manager tick** -- the interval its next-test time is
    /// built from, `Effect.dll:0x10026a7c`, is 0 and nothing in the module writes it --
    /// which is what a test per frame here comes to; and the ray is the **sight ray's**
    /// query, which excludes no face class, so a lake surface hides what is behind it
    /// (docs/11, "How often the point is tested, and what the ray meets").
    ///
    /// Each instance is drawn at the **level** the shade answers for it through
    /// [`Play::lens`] (docs/11, "An instance's level"): not at all once it is under 4 pixels
    /// on the screen, or under 10 on a building, and with fewer of its bursts' and streams'
    /// particles from 70 pixels down, or 120.
    ///
    /// Every owner counts as seen here; [`Play::sprites_through`] is the same through a camera.
    pub fn sprites(&self, eye: Vec3) -> Vec<(usize, Sprite)> {
        self.fx.sprites_seen(
            self.hero.time_ms,
            eye,
            self.lens,
            |_, _, point| self.point_in_view(eye, point),
            |_, _| Some(true),
        )
    }

    /// [`Play::sprites`] through the camera `view_proj` draws with: an effect with `0x800`
    /// draws only while its owner is seen, and an owner in no cell the landscape's draw walks
    /// draws none (docs/11, "Which draw reaches a unit's own manager").
    pub fn sprites_through(&self, eye: Vec3, view_proj: glam::Mat4) -> Vec<(usize, Sprite)> {
        self.sprites_after_mirror(eye, view_proj, None, |_| false)
    }

    /// [`Play::sprites_through`] in a frame the water's mirror draws first, as it does under
    /// `REFLECTION_SHIFTED` (docs/03-terrain/, "When it draws"). An instance keeps its test's
    /// answer for the rest of its manager's tick, and the first camera to draw it after the
    /// tick asks (`Effect.dll:0x10007ea1`–`0x10007f92`); between the two draws `sendEndOfRender`
    /// lets the managers' eyes go and keeps the answers (`Terrain.dll:0x1008445c`,
    /// `Effect.dll:0x10004d50`). So an instance the mirror draws is answered from the mirror's
    /// eye, for the scene too: one in a manager whose owner `mirrors` -- the landscape's, the
    /// atmosphere's, a building's, a tree's or a stone's, the classes 1, 3, 7 and 10 its object
    /// mask takes (`0x10081544`) -- whose owner the mirror sees, which stands inside the
    /// mirror's planes and is big enough there to draw (`0x10007e0a`–`0x10007e7b`). A beacon
    /// whose line from the mirrored eye meets the water sheet is lost from both
    /// (docs/03-terrain/, "A sprite that goes without the depth test").
    pub fn sprites_after_mirror(
        &self,
        eye: Vec3,
        view_proj: glam::Mat4,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: impl Fn(Owner) -> bool,
    ) -> Vec<(usize, Sprite)> {
        let planes = crate::fx::Planes::of(view_proj);
        let sight = crate::fx::Sight::through(crate::fx::Grid::of(&self.ground.land), eye, view_proj);
        self.fx.sprites_seen(
            self.hero.time_ms,
            eye,
            self.lens,
            |owner, instance, point| self.point_seen(owner, instance, point, eye, mirror, &mirrors),
            |owner, instance| self.owner_seen(owner, instance, &planes, &sight),
        )
    }

    /// The levels each effect instance is drawn at in a frame drawn from `eye` through
    /// `view_proj` after `mirror`, in [`crate::fx::Fx::instances`]' order, for
    /// [`crate::fx::Fx::drawn`]: the mirror's draw first, where it draws the instance, and then
    /// the scene's.
    ///
    /// The instance's draw reaches its emitters, which step its bursts' fall and turn its lumps,
    /// only where its owner's manager draws it -- the pass its header's `0x800` waits for, and
    /// an owner the landscape's draw walks -- where its sphere is inside the drawing camera's six
    /// planes, and at a level under 8 (`Effect.dll:0x10007d44`, `0x10007e0a`–`0x10007e7b`). The
    /// mirror draws it where [`Play::point_seen`] asks from the mirror's eye.
    pub fn effects_drawn(
        &self,
        eye: Vec3,
        view_proj: glam::Mat4,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: impl Fn(Owner) -> bool,
    ) -> Vec<Vec<u32>> {
        use parkan_sim::effects::LEVEL_HIDDEN;
        let now = self.hero.time_ms;
        let planes = crate::fx::Planes::of(view_proj);
        let sight = crate::fx::Sight::through(crate::fx::Grid::of(&self.ground.land), eye, view_proj);
        self.fx
            .instances
            .iter()
            .map(|(owner, instance)| {
                let mut levels = Vec::new();
                let Some(sphere) = instance.sphere(now) else { return levels };
                if let Some(m) = mirror
                    && mirrors(*owner)
                    && self.mirror_sees(*owner, instance, &m.planes)
                    && m.holds(sphere.0, sphere.1)
                {
                    let level = instance.level(now, m.eye, m.lens);
                    if level < LEVEL_HIDDEN {
                        levels.push(level);
                    }
                }
                let pass = self.owner_seen(*owner, instance, &planes, &sight);
                if pass.is_some_and(|pass| crate::fx::draws(instance, pass))
                    && planes.hold(sphere.0, sphere.1)
                {
                    let level = instance.level(now, eye, self.lens);
                    if level < LEVEL_HIDDEN {
                        levels.push(level);
                    }
                }
                levels
            })
            .collect()
    }

    /// Whether `instance`'s tested `point` counts as in view in a frame drawn from `eye` after
    /// `mirror` ([`Play::sprites_after_mirror`]): asked from the mirror's eye where the mirror
    /// draws the instance, and from `eye` where it does not.
    pub fn point_seen(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        point: Vec3,
        eye: Vec3,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: &impl Fn(Owner) -> bool,
    ) -> bool {
        let now = self.hero.time_ms;
        let from = match mirror {
            Some(m)
                if mirrors(owner)
                    && self.mirror_sees(owner, instance, &m.planes)
                    && instance.sphere(now).is_some_and(|(centre, radius)| m.holds(centre, radius))
                    && instance.level(now, m.eye, m.lens) < parkan_sim::effects::LEVEL_HIDDEN =>
            {
                m.eye
            }
            _ => eye,
        };
        self.point_in_view(from, point)
    }

    /// Whether the water's mirror hands `owner`'s manager a pass of 1 through its `planes`: the
    /// landscape's and the atmosphere's always do, and a mesh's asks its agent's sphere
    /// (`AniMesh.dll:0x10014c70`). The mirror's own walk of the landscape's cells is not taken.
    fn mirror_sees(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        planes: &crate::fx::Planes,
    ) -> bool {
        match owner {
            Owner::World | Owner::Lightning | Owner::Lode(_) | Owner::Turret(_) | Owner::Chassis(_) => true,
            Owner::Round(..) => planes.hold(instance.frame.origin, 0.0),
            Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => {
                self.battle.combat.targets.get(t).is_none_or(|target| {
                    let (centre, radius) = target.agent_sphere;
                    planes.hold(centre, radius)
                })
            }
        }
    }

    /// Whether an effect's tested point is in view from `eye`: the segment the sight ray's query
    /// is given starts **one unit out from the eye towards the point** (`Effect.dll:0x10007ee1`–
    /// `0x10007f4f`, the direction made unit by `g_FastProc`'s `+0x34`) and ends on the point
    /// itself, with no margin at either end.
    ///
    /// A lamp whose header leaves its point at its own place, as 21 of the 114 effects with
    /// `0x400` do, may have it on the very face it stands on, and the last bits of a float then
    /// say which side: the Main Teleport's two `f_balllight_r` sit on the vertices at its arch's
    /// tips (docs/11, "How often the point is tested, and what the ray meets").
    fn point_in_view(&self, eye: Vec3, point: Vec3) -> bool {
        let from = eye + (point - eye).normalize_or_zero();
        self.battle.combat.clear_line(&self.ground, from, point)
    }

    /// Whether `owner` hands its manager a pass of 1 through `planes`, or `None` where the
    /// landscape's draw through `sight` does not draw it at all.
    ///
    /// The landscape's and the atmosphere's managers always do (`Terrain.dll:0x1001c921`,
    /// `0x10070cd5`). An object of the map is drawn only from a cell the landscape's draw walks,
    /// and with the flag 1 that makes the pass 0 unless one of them is seen
    /// (`Terrain.dll:0x1001c89d`–`0x1001c900`); a seen mesh's asks its agent's sphere, which a
    /// building culls with too (`AniMesh.dll:0x10014c70`, `Terrain.dll:0x10058c5e`). The hero's
    /// own stands around the camera in its own view and in front of it in the outer, so it is
    /// seen in both. A round is taken at its own place, the sphere of a mesh that small, and is
    /// drawn wherever it is: every object of class 9 goes into the draw's map, unseen
    /// (`0x1001be21`–`0x1001bed2`), and is seen from a seen cell like any other.
    pub(super) fn owner_seen(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        planes: &crate::fx::Planes,
        sight: &crate::fx::Sight,
    ) -> Option<bool> {
        match owner {
            Owner::World | Owner::Lightning | Owner::Lode(_) | Owner::Turret(_) | Owner::Chassis(_) => {
                Some(true)
            }
            Owner::Round(..) => {
                let at = instance.frame.origin;
                Some(sight.sphere(at, 0.0) == Some(true) && planes.hold(at, 0.0))
            }
            Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => {
                let Some(target) = self.battle.combat.targets.get(t) else { return Some(true) };
                let (centre, radius) = target.agent_sphere;
                sight.sphere(centre, radius).map(|seen| seen && planes.hold(centre, radius))
            }
        }
    }
}

/// A round's own frame: y along its flight, z up, x to its side.
fn round_axes(r: &Round) -> [Vec3; 3] {
    let y = r.forward;
    let x = y.cross(Vec3::Z).normalize_or(Vec3::X);
    [x, y, x.cross(y)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shield's flash is kept on node 0 (`Control.dll:0x1002c9ed`): it is carried round with it.
    #[test]
    fn a_frame_held_on_a_node_goes_and_turns_with_it() {
        let quarter = std::f64::consts::FRAC_PI_4;
        let at = |x: f64, turned: bool| Pose {
            translation: [x, 0.0, 0.0],
            rotation: if turned { [quarter.cos(), 0.0, 0.0, quarter.sin()] } else { [1.0, 0.0, 0.0, 0.0] },
        };
        let struck = Frame::along(Vec3::new(10.0, 0.0, 2.0), Vec3::X, 3.0);
        let held = carried(&at(10.0, false).invert(), &struck);
        assert!(held.origin.distance(Vec3::new(0.0, 0.0, 2.0)) < 1e-5);
        // The unit has gone 20 on and turned a quarter to its left: what was struck from +x faces +y.
        let now = carried(&at(30.0, true), &held);
        assert!(now.origin.distance(Vec3::new(30.0, 0.0, 2.0)) < 1e-5, "{}", now.origin);
        assert!(now.axes[0].distance(Vec3::new(0.0, 3.0, 0.0)) < 1e-5, "{}", now.axes[0]);
        assert_eq!(now.points, struck.points);
    }
}
