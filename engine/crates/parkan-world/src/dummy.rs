//! A unit with a chassis and no turret: the target dummies, `l_targ` and `M_targ`, the only two of
//! the 374 shipped robots that carry none (docs/33, "How a unit is put together").
//!
//! With nothing to aim it is no [`Robot`](crate::robot::Robot): it has no order, no gun and no
//! radar. But it is an agent of kind 4 with a controller, so its body rests on the ground as any
//! unit's does (docs/24, "Holding the body on the ground"): *Line of Fire* places its small ones
//! 3.20 m too high and its big ones 5.37 m too low, and the first frames stand both right.

use anyhow::Result;
use glam::Vec3;
use parkan_sim::ground::Ground;
use parkan_sim::machine::Walker;
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;
use crate::robot;

/// The body of a unit with no turret.
#[derive(Clone, Serialize, Deserialize)]
pub struct Dummy {
    pub walker: Walker,
    pub time_ms: f64,
}

impl Dummy {
    /// Placed unit `placed`'s body, if its chassis has a mesh and a controller.
    pub fn load(assembly: &mut Assembly, placed: &parkan_formats::mission::Object) -> Result<Option<Dummy>> {
        let parts = assembly.parts(placed.kind, &placed.path);
        let Some(chassis) = parts.iter().find(|p| p.host == -1) else { return Ok(None) };
        let Some(mesh) = assembly.mesh(&chassis.reference) else { return Ok(None) };
        let Some(controller) = robot::controller(assembly, &chassis.record)? else { return Ok(None) };
        let feet = robot::control_points(assembly, &chassis.record)?;
        let position = Vec3::from_array(placed.position);
        let mut walker = Walker::new(controller, &mesh.mesh, &feet, position, placed.rotation);
        robot::hold_by_spheres(assembly, &parts, placed, &mut walker);
        Ok(Some(Dummy { walker, time_ms: 0.0 }))
    }

    /// A frame of it, and how far it carried the body.
    pub fn advance(&mut self, dt_ms: f64, ground: &Ground) -> Vec3 {
        let from = self.walker.body.position;
        self.time_ms += dt_ms;
        self.walker.advance(self.time_ms, ground);
        self.walker.body.position - from
    }
}
