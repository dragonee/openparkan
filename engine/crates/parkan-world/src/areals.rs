//! The statics the areal map cuts its areals about: every tree and stone by its box, and every
//! building by its contour. See `docs/24-motion.md`, "A tree or a stone cuts the areals it stands
//! on" and "A building is a static too".

use std::collections::BTreeMap;

use glam::Vec2;
use parkan_formats::arealmap::ArealMap;
use parkan_formats::mission::KIND_BUILDING;
use parkan_sim::path::Graph;
use serde::{Deserialize, Serialize};

use crate::construction::{Contour, Sphere};
use crate::play::Play;

/// What the walker's graph is cut from: the map's areals whole, the scenery's footprints, and
/// each building's contour as it was last filed.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Statics {
    #[serde(with = "crate::save::areals")]
    pub(crate) land: Option<Graph>,
    #[serde(with = "crate::save::scenery")]
    pub(crate) scenery: Vec<Vec<Vec2>>,
    buildings: BTreeMap<usize, (Contour, Vec<Vec2>)>,
}

impl Statics {
    /// The map's areals, and the footprints its trees and stones stand on.
    pub fn new(map: Option<ArealMap>, scenery: Vec<Vec<Vec2>>) -> Self {
        Self { land: map.map(Graph::new), scenery, buildings: BTreeMap::new() }
    }

    /// The map's areals cut about everything filed, where the map has any, and the buildings'
    /// contours, which a walk's step asks whether its way meets (`Behavior.dll:0x100418c0`).
    pub(crate) fn cut(&self) -> Option<Graph> {
        let filed: Vec<Vec<Vec2>> = self.buildings.values().map(|(_, ring)| ring.clone()).collect();
        let footprints: Vec<Vec<Vec2>> = self.scenery.iter().chain(&filed).cloned().collect();
        let mut graph = self.land.clone()?;
        graph.carve(&footprints);
        graph.set_rings(filed);
        Some(graph)
    }

    /// The contour building `t` is cut out by, empty where it has none or is not filed.
    pub fn contour(&self, t: usize) -> &[Vec2] {
        self.buildings.get(&t).map_or(&[], |(_, ring)| ring)
    }
}

impl Play {
    /// Cut the areals again if a building's contour has changed: one filed as its behaviour
    /// attaches (`Behavior.dll:0x10006078`, `ISystemArealMap` slot 44 with the building's id), and
    /// again at each phase of its construction sphere that writes its contour and at the
    /// sphere's end (`0x10006220`, primary slot 50, called at `0x10031355`, `0x10031386`,
    /// `0x10031759`, `0x1003178e` and `0x10031a91`).
    ///
    /// **A building that is destroyed stays cut out, for good.** `OnRemoveStatic` has one caller,
    /// the landscape's own child handler, for a tree or a stone alone (`ArealMap.dll:0x1001f68e`,
    /// `0x1001f7b0`), and a filing takes a static off before it asks its contour
    /// (`0x100225ee`-`0x100226d5`), so only a building filed with no contour loses its ring. Its
    /// contour is its behaviour's `+0x968` (`Behavior.dll:0x1000a611`), which only the constructor
    /// and the construction sphere's phases write; a death leaves the shell in the game queue with
    /// the word as it was, and an areal cut again asks it afresh (`ArealMap.dll:0x10011994`) and
    /// gets the same ring (docs/24, "A building is a static too"). So a dead building keeps the
    /// contour it was last filed with.
    pub(crate) fn cut_areals(&mut self) {
        if self.statics.land.is_none() {
            return;
        }
        let standing: Vec<(usize, Contour)> = (0..self.units.len())
            .filter(|&t| {
                self.units[t].kind == KIND_BUILDING
                    && self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            })
            .map(|t| {
                let sphere = self.construction.spheres.iter().find(|s| s.target == t);
                (t, sphere.map_or(Contour::Ring, Sphere::contour))
            })
            .filter(|(t, contour)| self.statics.buildings.get(t).map(|(c, _)| c) != Some(contour))
            .collect();
        if standing.is_empty() && self.graph.is_some() {
            return;
        }
        for (t, contour) in standing {
            let ring = self.contour_flat(t);
            self.statics.buildings.insert(t, (contour, ring));
        }
        self.graph = self.statics.cut();
    }
}
