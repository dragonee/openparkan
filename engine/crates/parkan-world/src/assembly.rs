//! What a placed object is made of, and where each visible part sits.
//!
//! The port of `openparkan/assembly.py`, checked against it by the golden
//! cross-check. A child part's root node takes its host socket's pose, so its
//! transform is the socket composed with the inverse of the part's root,
//! composed down the assembly tree. See `docs/07-objects.md`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Result};
use parkan_formats::mesh::{self, Mesh};
use parkan_formats::nres::Archive;
use parkan_formats::objects::{self, ResourceRef};
use parkan_formats::pose::{IDENTITY, Pose};
use parkan_formats::{gamedir, mission, wea};

use crate::keys::Keys;

/// One visible mesh of a placed object.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The `objects.rlb` record the part is built from.
    pub record: String,
    pub reference: ResourceRef,
    /// Where it sits in the object's own frame.
    pub pose: Pose,
    /// The part it hangs from, or -1.
    pub host: i32,
    /// The node of that part it hangs from, or -1.
    pub node: i32,
}

/// A mesh and its wear, parsed once.
pub struct LoadedMesh {
    pub mesh: Mesh,
    pub wear: wea::Wear,
}

#[derive(Clone)]
pub struct Assembly {
    pub game: PathBuf,
    pub library: objects::Library,
    archives: HashMap<String, Option<Archive>>,
    meshes: HashMap<(String, String), Option<std::rc::Rc<LoadedMesh>>>,
    /// `.dat` assemblies held in memory under a virtual path, read before the disk.
    units: HashMap<String, Rc<[u8]>>,
    /// The install's `.dat` files read so far, or `None` where there is none, by [`unit_key`].
    /// The install does not change under a running game, and a unit's records are asked for
    /// every step of a walker's search for a building to capture (`capture`'s `way_of`): read
    /// from the disk each time, that was a tenth of a long mission's run.
    read: RefCell<HashMap<String, Option<Rc<[u8]>>>>,
    /// The keys the units' tables are given.
    pub keys: Keys,
}

/// A unit path as the in-memory table keys it: separators one way, case folded.
fn unit_key(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

impl Assembly {
    pub fn new(game: &Path) -> Result<Self> {
        let library =
            objects::Library::open(&gamedir::resolve(game, "objects.rlb").context("no objects.rlb")?)?;
        Ok(Self {
            game: game.to_path_buf(),
            library,
            archives: HashMap::new(),
            meshes: HashMap::new(),
            units: HashMap::new(),
            read: RefCell::new(HashMap::new()),
            keys: Keys::open(game),
        })
    }

    /// Hold a `.dat` assembly in memory under `path`, as a design the constructor or the
    /// factory writes (`UNITS\temp_unit.dat`, `UNITS\bld_unit_<id>.dat`), so that
    /// [`Assembly::parts`] and [`Assembly::records`] load it without a file on disk.
    pub fn register_unit(&mut self, path: &str, bytes: Vec<u8>) {
        self.units.insert(unit_key(path), Rc::from(bytes));
    }

    /// The designs so held, for a save, and a save's in their place.
    pub(crate) fn designs(&self) -> std::collections::BTreeMap<String, Vec<u8>> {
        self.units.iter().map(|(path, bytes)| (path.clone(), bytes.to_vec())).collect()
    }

    pub(crate) fn hold_designs(&mut self, designs: std::collections::BTreeMap<String, Vec<u8>>) {
        self.units = designs.into_iter().map(|(path, bytes)| (path, Rc::from(bytes))).collect();
    }

    /// Every mesh loaded so far, by its archive and member, in their order.
    pub(crate) fn loaded(&self) -> Vec<((String, String), std::rc::Rc<LoadedMesh>)> {
        let loaded = self.meshes.iter().filter_map(|(key, mesh)| Some((key.clone(), mesh.clone()?)));
        let mut loaded: Vec<_> = loaded.collect();
        loaded.sort_by(|a, b| a.0.cmp(&b.0));
        loaded
    }

    /// A unit's `.dat` bytes: the one registered under `path`, else the file, read once.
    fn unit_bytes(&self, path: &str) -> Option<Rc<[u8]>> {
        let key = unit_key(path);
        if let Some(bytes) = self.units.get(&key) {
            return Some(bytes.clone());
        }
        self.read
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let file = gamedir::resolve(&self.game, path)?;
                std::fs::read(&file).ok().map(Rc::from)
            })
            .clone()
    }

    pub fn archive(&mut self, name: &str) -> Option<&Archive> {
        let key = name.to_ascii_lowercase();
        if !self.archives.contains_key(&key) {
            let opened = gamedir::resolve(&self.game, name).and_then(|p| Archive::open(&p).ok());
            self.archives.insert(key.clone(), opened);
        }
        self.archives.get(&key).and_then(Option::as_ref)
    }

    /// A mesh and its wear, or `None` when either archive member is missing.
    pub fn mesh(&mut self, reference: &ResourceRef) -> Option<std::rc::Rc<LoadedMesh>> {
        let key = (reference.library.to_ascii_lowercase(), reference.member.to_ascii_lowercase());
        if let Some(found) = self.meshes.get(&key) {
            return found.clone();
        }
        let loaded = self.archive(&reference.library).and_then(|archive| {
            let stem = reference.member.rsplit_once('.').map_or(reference.member.as_str(), |(s, _)| s);
            let wear = archive.read_name(&format!("{stem}.wea")).map(wea::parse).unwrap_or_default();
            let blob = archive.read_name(&reference.member).ok()?;
            let mesh = mesh::parse(blob, &reference.member).ok()?;
            Some(std::rc::Rc::new(LoadedMesh { mesh, wear }))
        });
        self.meshes.insert(key, loaded.clone());
        loaded
    }

    /// The material list `part` wears: its own record's `.wea`, a slot beside the mesh's (docs/07,
    /// "objects.rlb — resource reference records"). Every shipped record but two names the list its mesh is named after,
    /// which [`LoadedMesh::wear`] holds; `s_tree_42` and `s_tree_43` stand tree 41's mesh in lists
    /// of their own.
    pub fn wear(&mut self, part: &Part, loaded: &LoadedMesh) -> wea::Wear {
        let stem = |r: &ResourceRef| {
            let member = r.member.rsplit_once('.').map_or(r.member.as_str(), |(s, _)| s);
            (r.library.to_ascii_lowercase(), member.to_ascii_lowercase())
        };
        self.library
            .record_slot(self.library.get(&part.record), "wea", 0)
            .filter(|w| stem(w) != stem(&part.reference))
            .and_then(|w| self.archive(&w.library)?.read_name(&w.member).ok().map(wea::parse))
            .unwrap_or_else(|| loaded.wear.clone())
    }

    /// A unit's `.dat` read, the registered one or the file.
    pub fn unit(&self, path: &str) -> Option<objects::Unit> {
        objects::parse_unit(&self.unit_bytes(path)?, path).ok()
    }

    /// The visible parts of an object placed with this kind and path.
    /// Every component record a unit's `.dat` names, internal parts included, in order.
    pub fn records(&self, path: &str) -> Vec<String> {
        let Some(data) = self.unit_bytes(path) else { return Vec::new() };
        objects::parse_unit(&data, path)
            .map(|unit| unit.components.iter().map(|c| c.reference.member.clone()).collect())
            .unwrap_or_default()
    }

    /// Each internal part and clip fitted into a slot (docs/28, "A fitted part takes over its
    /// slot"): the part it is fitted to, numbered as [`Assembly::parts`] numbers them, the slot's
    /// index in that part's controller (the `.dat`'s attach field), and its record.
    pub fn fitted(&mut self, path: &str) -> Vec<(usize, usize, String)> {
        let Some(data) = self.unit_bytes(path) else { return Vec::new() };
        let Ok(unit) = objects::parse_unit(&data, path) else { return Vec::new() };
        let Ok(parents) = unit.parents() else { return Vec::new() };
        let mut slot_of: HashMap<usize, usize> = HashMap::new();
        let mut out = Vec::new();
        for (i, component) in unit.components.iter().enumerate() {
            let meshed = self.library.record_mesh(self.library.get(&component.reference.member), 0).is_some();
            if component.is_external() {
                if meshed {
                    slot_of.insert(i, slot_of.len());
                }
                continue;
            }
            let host = usize::try_from(parents[i]).ok().and_then(|p| slot_of.get(&p).copied());
            if let (Some(host), Ok(slot)) = (host, usize::try_from(component.attach_node)) {
                out.push((host, slot, component.reference.member.clone()));
            }
        }
        out
    }

    pub fn parts(&mut self, kind: u32, path: &str) -> Vec<Part> {
        if matches!(kind, mission::KIND_VEGETATION | mission::KIND_ROCK) {
            let reference = self.library.record_mesh(self.library.get(path), 0);
            return reference
                .map(|r| {
                    vec![Part { record: path.to_owned(), reference: r, pose: IDENTITY, host: -1, node: -1 }]
                })
                .unwrap_or_default();
        }
        let Some(data) = self.unit_bytes(path) else { return Vec::new() };
        let Ok(unit) = objects::parse_unit(&data, path) else { return Vec::new() };
        let Ok(parents) = unit.parents() else { return Vec::new() };
        let mut references: Vec<Option<ResourceRef>> = Vec::new();
        let mut poses: Vec<Pose> = Vec::new();
        let mut slot_of: HashMap<usize, usize> = HashMap::new();
        let mut out = Vec::new();
        for (i, component) in unit.components.iter().enumerate() {
            let reference = self.library.record_mesh(self.library.get(&component.reference.member), 0);
            let parent = parents[i];
            let mut pose = IDENTITY;
            if parent >= 0 {
                let p = parent as usize;
                pose = poses[p];
                let host = references[p].clone().and_then(|r| self.mesh(&r));
                let part = reference.clone().and_then(|r| self.mesh(&r));
                if let (Some(host), Some(part)) = (host, part)
                    && component.attach_node >= 0
                    && (component.attach_node as usize) < host.mesh.nodes.len()
                {
                    let socket = host.mesh.world_pose(component.attach_node as usize);
                    let mount = socket.compose(&part.mesh.root_pose().invert());
                    pose = pose.compose(&mount);
                }
            }
            poses.push(pose);
            if let Some(r) = &reference
                && component.is_external()
            {
                slot_of.insert(i, out.len());
                let (host, node) = if parent >= 0 {
                    (slot_of.get(&(parent as usize)).map_or(-1, |&s| s as i32), component.attach_node)
                } else {
                    (-1, -1)
                };
                out.push(Part {
                    record: component.reference.member.clone(),
                    reference: r.clone(),
                    pose,
                    host,
                    node,
                });
            }
            references.push(reference);
        }
        out
    }
}
