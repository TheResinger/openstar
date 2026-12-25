//! The full screen effects over the world (`spec/rules/full-screen-effects.md`): the red edges of low health, a blinded
//! player's shutters, a snare's frost. Which there are and how strong each is are
//! [`openstar_rules::screen_effect`]'s; here the player's health and the spells on them drive it, the pictures are
//! loaded, and the models play their birth, stand and death. [`crate::scene`] draws them.
//!
//! `OPENSTAR_WORLD_SCREEN=<FullScreenEffect id>` starts that effect, to capture it.
//!
//! [`openstar_rules::screen_effect`]: openstar_lua::openstar_rules::screen_effect

use std::collections::HashMap;
use std::sync::Arc;
use std::thread::JoinHandle;

use glam::Mat4;
use openstar_lua::openstar_rules::screen_effect::{ScreenEffect, ScreenEffectRow, ScreenEffects, Vitals, Wanted};
use openstar_lua::openstar_rules::{CombatUnit, Formulas};
use openstar_lua::Units;
use openstar_tables::format::Tbl;
use openstar_vfs::tex::Texture;
use openstar_vfs::FileSystem;

use crate::particles::{FxModel, StateValue};
use crate::scene::{screen_view, EffectMeshDraw, ScreenDraw, ScreenEffectsDraw, NO_TINT};
use crate::spell_fx::{FxLoader, Life, Slot};

const TABLE: &str = "ClientData://DB/FullScreenEffect.tbl";
const FORMULAS: &str = "ClientData://DB/GameFormula.tbl";

/// A texture, or the thread decoding it.
enum Picture {
    Decoding(JoinHandle<Option<Texture>>),
    Ready(Option<Arc<Texture>>),
}

/// A shown effect's model, playing.
struct Playing {
    fx: Arc<FxModel>,
    life: Life,
    /// [`ScreenEffect::since_ms`] as it began.
    since_ms: u32,
}

/// The full screen effects and what they show.
pub struct ScreenFx {
    fs: Arc<FileSystem>,
    rows: Vec<ScreenEffectRow>,
    formulas: Formulas,
    effects: ScreenEffects,
    models: FxLoader,
    textures: HashMap<Arc<str>, Picture>,
    /// By [`ScreenEffect::key`].
    playing: HashMap<u32, Playing>,
    /// What the spells asked for last frame.
    wanted: Vec<Wanted>,
    clock_ms: f64,
    /// `OPENSTAR_WORLD_SCREEN`.
    held_effect: Option<u32>,
}

pub fn env_number(name: &str) -> Option<u32> {
    let value = std::env::var(name).ok()?;
    let number = value.trim().parse().ok();
    if number.is_none() {
        log::warn!("{name}={value}: expected a number");
    }
    number
}

impl ScreenFx {
    pub fn new(fs: Arc<FileSystem>) -> ScreenFx {
        let table = |path: &str| {
            let bytes = fs.read(path).map_err(anyhow::Error::from);
            bytes.and_then(|b| Ok(Tbl::parse(b)?)).map_err(|e| log::warn!("{path}: {e:#}")).ok()
        };
        let rows = table(TABLE).and_then(|t| ScreenEffectRow::from_tbl(&t).map_err(|e| log::warn!("{TABLE}: {e}")).ok());
        let formulas = table(FORMULAS).and_then(|t| Formulas::from_tbl(&t).ok());
        let (rows, formulas) = (rows.unwrap_or_default(), formulas.unwrap_or_default());
        let mut fx = ScreenFx {
            models: FxLoader::new(fs.clone(), "screen-fx"),
            fs,
            effects: ScreenEffects::new(rows.clone(), &formulas),
            rows,
            formulas,
            textures: HashMap::new(),
            playing: HashMap::new(),
            wanted: Vec::new(),
            clock_ms: 0.0,
            held_effect: env_number("OPENSTAR_WORLD_SCREEN"),
        };
        fx.clear();
        fx
    }

    /// Begin anew: another world, which starts with its own.
    pub fn clear(&mut self) {
        self.effects = ScreenEffects::new(self.rows.clone(), &self.formulas);
        self.playing.clear();
        self.wanted.clear();
        if let Some(id) = self.held_effect {
            self.effects.start(id, 0, (0, 0));
        }
    }

    /// Start or stop effect `id` for a cinematic (`FUN_1403eb430`, `FUN_1403eb690`).
    pub fn set(&mut self, id: u32, on: bool) {
        if on {
            self.effects.start(id, 0, (0, 0));
        } else {
            let playing = self.effects.list().iter().find(|e| e.row.id == id).and_then(|e| self.playing.get(&e.key));
            self.effects.stop(id, (0, 0), playing.is_some_and(|p| p.life.has_death()));
        }
    }

    /// One frame, `dt` seconds on.
    pub fn tick(&mut self, dt: f32, units: Option<&Units>) -> ScreenEffectsDraw {
        self.clock_ms += f64::from(dt) * 1000.0;
        let now_ms = self.clock_ms as u64 as u32;
        let player = units.and_then(|u| u.get(u.player()?).map(|p| vitals(&p)));
        self.follow_spells(units.map(Units::wanted_screen_effects).unwrap_or_default());
        self.load();
        self.effects.advance(now_ms, player, &self.formulas);
        let effects = self.effects.list();
        self.playing.retain(|key, _| effects.iter().any(|e| e.key == *key && e.shown().is_some()));
        let mut draws = Vec::new();
        let mut over = Vec::new();
        for e in effects {
            let Some(opacity) = e.shown() else { continue };
            if e.row.model.is_empty() {
                let path: Arc<str> = e.row.texture.as_str().into();
                if let Some(Picture::Ready(Some(texture))) = self.textures.get(&path) {
                    draws.push(ScreenDraw::Texture { path, texture: texture.clone(), opacity });
                }
                continue;
            }
            match play(&mut self.playing, &self.models, e, dt * 1000.0) {
                Some(p) => draws.push(ScreenDraw::Model(mesh_draw(p, e, opacity))),
                None => over.push(e.key),
            }
        }
        for key in over {
            self.playing.remove(&key);
            self.effects.ended(key);
        }
        ScreenEffectsDraw { draws, saturation: self.effects.saturation() }
    }

    /// Start what the spells ask for that they did not last frame, and stop what they do not any more.
    fn follow_spells(&mut self, wanted: Vec<Wanted>) {
        let same = |a: &Wanted, b: &Wanted| (a.id, a.source) == (b.id, b.source);
        for old in self.wanted.iter().filter(|o| !wanted.iter().any(|w| same(o, w))) {
            let playing = self.effects.list().iter().find(|e| e.row.id == old.id).and_then(|e| self.playing.get(&e.key));
            self.effects.stop(old.id, old.source, playing.is_some_and(|p| p.life.has_death()));
        }
        for new in wanted.iter().filter(|w| !self.wanted.iter().any(|o| same(o, w))) {
            log::debug!("full screen effect {} starts for {} ms", new.id, new.duration_ms);
            self.effects.start(new.id, new.duration_ms, new.source);
        }
        self.wanted = wanted;
    }

    /// Load the effects' pictures, and tell those that are there.
    fn load(&mut self) {
        self.models.poll();
        let mut loaded = Vec::new();
        for e in self.effects.list() {
            if e.row.model.is_empty() {
                let path: Arc<str> = e.row.texture.as_str().into();
                let picture = self.textures.entry(path.clone()).or_insert_with(|| decode(self.fs.clone(), path));
                if let Picture::Decoding(job) = picture {
                    if !job.is_finished() {
                        continue;
                    }
                    let Picture::Decoding(job) = std::mem::replace(picture, Picture::Ready(None)) else { continue };
                    *picture = Picture::Ready(job.join().ok().flatten().map(Arc::new));
                }
                loaded.push(e.key);
            } else {
                let path: Arc<str> = e.row.model.as_str().into();
                self.models.request(&path);
                if let Some(Slot::Ready(_)) = self.models.get(&path) {
                    loaded.push(e.key);
                }
            }
        }
        for key in loaded {
            self.effects.loaded(key);
        }
    }
}

/// The player's health as the effects see it.
fn vitals(player: &openstar_lua::UnitState) -> Vitals {
    Vitals { health: player.health(), max_health: player.max_health(), dead: player.dead }
}

/// Decode a texture off this thread.
fn decode(fs: Arc<FileSystem>, path: Arc<str>) -> Picture {
    let read = move || {
        let bytes = fs.read(&crate::scene::qualify_path(&path)).map_err(anyhow::Error::from);
        let texture = bytes.and_then(|b| Ok(openstar_vfs::tex::decode(&b)?));
        texture.map_err(|e| log::warn!("full screen effect {path}: {e:#}")).ok()
    };
    match std::thread::Builder::new().name("screen-tex".into()).spawn(read) {
        Ok(job) => Picture::Decoding(job),
        Err(e) => {
            log::warn!("full screen effects: no texture thread: {e}");
            Picture::Ready(None)
        }
    }
}

/// Play effect `e`'s model `dt_ms` on: its birth from when the effect came to show, then its stand, and its death once
/// the effect is stopped. `None` when that is over.
fn play<'a>(
    playing: &'a mut HashMap<u32, Playing>,
    models: &FxLoader,
    e: &ScreenEffect,
    dt_ms: f32,
) -> Option<&'a Playing> {
    if playing.get(&e.key).is_none_or(|p| p.since_ms != e.since_ms()) {
        let Some(Slot::Ready(fx)) = models.get(&e.row.model) else { return None };
        let life = Life::held(&**fx);
        playing.insert(e.key, Playing { fx: fx.clone(), life, since_ms: e.since_ms() });
    }
    let p = playing.get_mut(&e.key)?;
    if e.ending() && !p.life.dying() && !p.life.end(&*p.fx) {
        return None;
    }
    p.life.advance(dt_ms, &*p.fx)?;
    Some(p)
}

/// This frame's mesh of `p`, at `opacity` (the instance's vtable `+0x70`).
fn mesh_draw(p: &Playing, e: &ScreenEffect, opacity: f32) -> EffectMeshDraw {
    let layers = p.life.layers();
    let root = StateValue { opacity, ..StateValue::DEFAULT };
    // Its particles are not drawn, so none are simulated.
    let skin = p.fx.advance(&mut Vec::new(), 0.0, &layers, Mat4::IDENTITY, None, None, Some(screen_view()));
    EffectMeshDraw { outline: None,
        id: e.key.into(),
        path: e.row.model.as_str().into(),
        fx: p.fx.clone(),
        world: Mat4::IDENTITY,
        skin,
        states: p.fx.submesh_states(&layers, NO_TINT, root),
        skins: p.fx.skin_values(&layers),
        lights: Vec::new(),
    }
}
