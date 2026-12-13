//! What a saved game names and does not hold: the meshes and the effects, which the install has
//! (docs/17, "The engine's own saves"). While [`with`] runs, a [`Mesh`] and an effect are written
//! as their numbers in the lists it was handed, and read back as what has that number there.
//!
//! A writer and a reader of serde's have no room for anything beside the data, so the lists are
//! the thread's for as long as `with` runs.

use std::cell::RefCell;
use std::rc::Rc;

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::fxid::Effect;
use crate::mesh::Mesh;

/// Something that has a mesh loaded from the install.
pub trait HasMesh {
    fn mesh(&self) -> &Mesh;
}

/// The assets a save may name.
#[derive(Default)]
pub struct Held {
    pub meshes: Vec<Rc<dyn HasMesh>>,
    pub effects: Vec<Rc<Effect>>,
}

thread_local! {
    static HELD: RefCell<Held> = RefCell::default();
}

/// `run` with `held` for what it writes or reads to name.
pub fn with<T>(held: Held, run: impl FnOnce() -> T) -> T {
    struct Back(Held);
    impl Drop for Back {
        fn drop(&mut self) {
            HELD.set(std::mem::take(&mut self.0));
        }
    }
    let _back = Back(HELD.replace(held));
    run()
}

impl Serialize for Mesh {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        // Most are copies of what the install's loader keeps.
        let is = |m: &Mesh| std::ptr::eq(m, self) || m.name == self.name && m == self;
        let at = HELD.with_borrow(|held| held.meshes.iter().position(|m| is(m.mesh())));
        let at = at.ok_or_else(|| S::Error::custom(format!("{} is no mesh of the install's", self.name)))?;
        (at as u32).serialize(to)
    }
}

impl<'de> Deserialize<'de> for Mesh {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Mesh, D::Error> {
        let at = u32::deserialize(from)? as usize;
        let mesh = HELD.with_borrow(|held| held.meshes.get(at).map(|m| m.mesh().clone()));
        mesh.ok_or_else(|| D::Error::custom(format!("no mesh {at}")))
    }
}

/// An `Rc<Effect>` as its number: `#[serde(with = "parkan_formats::held::effect")]`.
pub mod effect {
    use super::*;

    pub fn serialize<S: Serializer>(effect: &Rc<Effect>, to: S) -> Result<S::Ok, S::Error> {
        let at = HELD.with_borrow(|held| held.effects.iter().position(|e| Rc::ptr_eq(e, effect)));
        let at =
            at.ok_or_else(|| S::Error::custom(format!("{} is no effect of the install's", effect.name)))?;
        (at as u32).serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Rc<Effect>, D::Error> {
        let at = u32::deserialize(from)? as usize;
        let effect = HELD.with_borrow(|held| held.effects.get(at).cloned());
        effect.ok_or_else(|| D::Error::custom(format!("no effect {at}")))
    }
}
