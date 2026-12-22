//! The models the UI's costume windows show (the Character window's paper doll, the Holo-Wardrobe, the Collectibles'
//! mounts, the quest contacts): `spec/rules/costume-window.md`.
//!
//! The window tree says which costume windows are drawn and what each shows ([`PreviewDraw`]). Here that becomes a
//! [`Look`] ([`crate::entities::Entities::look`]), whose model a worker thread reads and assembles; the scene
//! uploads it and renders it into the window's texture (`scene/preview.rs`), which the UI draws.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use openstar_lua::openstar_ui::{PreviewDraw, PreviewId};
use openstar_vfs::m3::Model;
use openstar_vfs::FileSystem;

use crate::costume::{self, Appearance, Costume, Piece, Visual};
use crate::entities::Entities;
use crate::scene::Scene;
use crate::world::DecodedTextures;

/// What a costume window's model is made of.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    /// A race's body with its gear.
    Figure(Appearance),
    /// A creature model, its geosets switched on, the textures put in its substitution slots, and the item models it
    /// holds.
    Creature { path: String, mesh_keys: Vec<u16>, textures: Vec<(u16, String)>, visuals: Vec<Visual> },
}

/// A [`Look`] read and assembled, ready to upload.
pub enum PreviewModel {
    Figure(Box<Costume>),
    Creature { model: Box<Model>, textures: DecodedTextures, pieces: Vec<Piece> },
}

/// The `ModelAttachment` points a mount's `ItemSlot`s (`Mount`, `MountFront`, `MountBack`, `MountLeft`, `MountRight`)
/// hang from. **PROVISIONAL**: matched by name (`BOARD`, `MOUNT_FRONT`, `MOUNT_BACK`, `MOUNT_LF`, `MOUNT_RT`).
const MOUNT_POINTS: [(u16, u16); 5] = [(65, 89), (66, 188), (67, 189), (68, 190), (69, 191)];
/// `HAND_RT` and `HAND_LF`, where a weapon that is not sheathed is held. **PROVISIONAL**: the client's choice
/// (`FUN_1401e6820`) is only read for a sheathed one.
const HANDS: [u16; 2] = [3, 2];

/// Where a costume window shows a piece of `slot` and `side` that hangs from `anchor`.
fn point(slot: u16, side: u8, anchor: Option<u16>, sheathed: bool) -> Option<u16> {
    match MOUNT_POINTS.iter().find(|m| m.0 == slot) {
        Some(&(_, point)) => Some(point),
        None if slot == costume::WEAPON_PRIMARY && anchor.is_some() && !sheathed => HANDS.get(usize::from(side)).copied(),
        None => anchor,
    }
}

/// Moves the pieces to the points a costume window shows them at.
fn place(pieces: &mut [Piece], sheathed: bool) {
    for p in pieces {
        p.anchor = point(p.slot, p.side, p.anchor, sheathed);
    }
}

fn assemble(fs: &Arc<FileSystem>, look: &Look, sheathed: bool) -> Option<PreviewModel> {
    match look {
        Look::Figure(appearance) => {
            let mut costume = costume::assemble_appearance(fs, appearance)?;
            place(&mut costume.pieces, sheathed);
            Some(PreviewModel::Figure(Box::new(costume)))
        }
        Look::Creature { path, mesh_keys, textures, visuals } => {
            let mut model = costume::load_model(fs, &crate::backdrop::qualify(path))?;
            for (slot, texture) in textures {
                costume::substitute_texture(&mut model, *slot, texture);
            }
            costume::apply_geoset_gating(&mut model, mesh_keys, path);
            let mut pieces = costume::held_pieces(fs, visuals);
            place(&mut pieces, sheathed);
            let textures = DecodedTextures::decode_all(Arc::clone(fs), std::slice::from_ref(&model));
            Some(PreviewModel::Creature { model: Box::new(model), textures, pieces })
        }
    }
}

/// Which model a look is: windows are given another one when it changes.
fn key_of(look: &Look, sheathed: bool) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (look, sheathed).hash(&mut h);
    h.finish()
}

/// Has the costume windows' models assembled and uploaded.
pub struct Previews {
    fs: Arc<FileSystem>,
    jobs: Sender<(u64, Look, bool)>,
    done: Receiver<(u64, Option<PreviewModel>)>,
    /// Asked for and not back yet.
    asked: HashSet<u64>,
    ready: HashMap<u64, PreviewModel>,
    /// Models that could not be made.
    failed: HashSet<u64>,
    /// The generation of each window's model that its `ModelLoaded` was told of.
    told: HashMap<PreviewId, u32>,
}

impl Previews {
    pub fn new(fs: Arc<FileSystem>) -> std::io::Result<Previews> {
        let (jobs, rx) = mpsc::channel::<(u64, Look, bool)>();
        let (tx, done) = mpsc::channel();
        let worker_fs = Arc::clone(&fs);
        std::thread::Builder::new().name("ui-previews".into()).spawn(move || {
            for (key, look, sheathed) in rx {
                if tx.send((key, assemble(&worker_fs, &look, sheathed))).is_err() {
                    break;
                }
            }
        })?;
        Ok(Previews {
            fs,
            jobs,
            done,
            asked: HashSet::new(),
            ready: HashMap::new(),
            failed: HashSet::new(),
            told: HashMap::new(),
        })
    }

    /// Bring the scene's models in step with the costume windows drawn this frame. Hands back the windows whose
    /// model just came up, with its generation.
    pub fn sync(&mut self, draws: &[PreviewDraw], entities: &Entities, scene: &mut Scene) -> Vec<(PreviewId, u32)> {
        for (key, model) in self.done.try_iter() {
            self.asked.remove(&key);
            match model {
                Some(m) => drop(self.ready.insert(key, m)),
                None => {
                    log::warn!(target: "ui", "costume window: no model for {key:016x}");
                    self.failed.insert(key);
                }
            }
        }
        let mut wanted = HashSet::new();
        let mut loaded = Vec::new();
        for d in draws {
            let Some(look) = entities.look(&d.costume.look) else {
                scene.remove_preview(d.id);
                continue;
            };
            let key = key_of(&look, d.costume.sheathed);
            wanted.insert(key);
            if scene.preview_key(d.id) != Some(key) {
                if let Some(model) = self.ready.get(&key) {
                    if let Err(e) = scene.set_preview(d.id, key, model, &self.fs) {
                        log::warn!(target: "ui", "costume window: {e:#}");
                        self.failed.insert(key);
                        self.ready.remove(&key);
                    }
                } else if !self.failed.contains(&key) && self.asked.insert(key) {
                    log::debug!(target: "ui", "costume window {:?}: {look:?}", d.costume.look);
                    let _ = self.jobs.send((key, look, d.costume.sheathed));
                }
            }
            if scene.preview_key(d.id) == Some(key) && self.told.insert(d.id, d.costume.generation) != Some(d.costume.generation) {
                loaded.push((d.id, d.costume.generation));
            }
        }
        // Once uploaded for the windows that show it, or no longer wanted, a model is let go.
        let shown: HashSet<u64> = draws.iter().filter_map(|d| scene.preview_key(d.id)).collect();
        self.ready.retain(|key, _| wanted.contains(key) && !shown.contains(key));
        loaded
    }

    /// Models still on their way (a headless capture waits for none).
    pub fn pending(&self) -> usize {
        self.asked.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapons_are_held_unless_sheathed_and_mount_parts_have_their_points() {
        assert_eq!([point(20, 0, Some(36), false), point(20, 1, Some(36), false)], [Some(3), Some(2)]);
        assert_eq!(point(20, 0, Some(36), true), Some(36));
        // A weapon with a skinned model rides the skeleton, and gear stays where it is.
        assert_eq!([point(20, 0, None, false), point(3, 0, None, false)], [None, None]);
        for sheathed in [false, true] {
            assert_eq!([point(65, 0, Some(4), sheathed), point(68, 0, Some(4), sheathed)], [Some(89), Some(190)]);
        }
    }

    #[test]
    fn a_look_is_another_model_when_anything_of_it_changes() {
        let look = |visuals| Look::Figure(Appearance { race: 1, sex: 0, visuals });
        let hat = Visual { slot: 3, display: 7, color_set: 0, dye: 0 };
        let key = key_of(&look(vec![hat]), true);
        assert_eq!(key, key_of(&look(vec![hat]), true));
        assert_ne!(key, key_of(&look(vec![hat]), false));
        assert_ne!(key, key_of(&look(vec![Visual { dye: 1, ..hat }]), true));
        assert_ne!(key, key_of(&look(vec![]), true));
    }
}
