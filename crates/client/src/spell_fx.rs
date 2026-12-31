//! The effect models spells hold at the units' attachment points (`VisualEffect` type 5,
//! `spec/rules/spell-animation.md` §5) or put in the world (type 6, §6), played for their particles and their own
//! meshes, each submesh coloured and faded by its render state (§5.1). [`crate::cast_anim`] says what to play
//! ([`EffectCommand`]); the models load on a worker thread, and each frame every effect on a unit follows its unit's
//! point as the scene last posed it ([`crate::scene::Scene::unit_attachment`]).
//!
//! An effect's life (`FUN_14071c4e0`, `FUN_14071c730`, `FUN_14071c2e0`):
//! - it plays its sequence (`modelSequenceIdTarget00`, else `Default_Stand`), or, when the model carries both a birth
//!   (1334) and a death and `VisualEffect.flags` 0x40 is clear, its birth and then the sequence;
//! - while it lasts (until its cast ends, or for its `duration`), each time the sequence ends it is played again
//!   with a new seed, a new layer fading in over the last, which loops or holds its end until it is covered; with
//!   a duration of 0 it plays once;
//! - at its end it is gone with its particles, or plays its death (165) first when it played a birth.
//!
//! Its particles are tinted by `particleDiffuseColor` ([`tint`]). Where it stands is [`place`]'s. With a
//! `modelItemSlot` its point is the one of the item model the unit holds in that slot, on the side
//! `modelItemCostumeSide` names (`FUN_14071ccd0`), and that model is the one its trail shape (12) follows ([`trail`]);
//! without that item model it plays nothing. The mesh shapes (10, 11) of such an effect spawn nothing, as the item
//! models' meshes are not handed over.
//!
//! A model put in the world ([`WorldPlace`], [`place_world`]) is placed when it starts and stays there whatever its
//! unit does, but for one on a platform, which moves with it. It stands on the slope of the ground as its sequence asks
//! ([`on_slope`]).
//!
//! **PROVISIONAL**: an effect whose unit is not drawn yet waits for it (the client queues it on the unit until its
//! model loads, `FUN_140578460`), here for at most [`MAX_WAIT_MS`]; the turn of `VisualEffect.flags` 0x20 and the
//! weapon points' offset (attachments 84, 85 and 187) are not applied.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use glam::{EulerRot, Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::spell_visual::{Attach, ModelPlay};
use openstar_vfs::FileSystem;

use crate::cast_anim::EffectCommand;
use crate::particles::{FxModel, FxSims, Layer, Layers, MeshPose, SpawnMesh, StateValue, Trail, TRAIL_CENTER, TRAIL_POINTS};
use crate::scene::{EffectMeshDraw, EventDelay, FxDraw, UnitGlow, View};

/// `Default_Stand`, played when the table names no sequence (`FUN_14071c0b0`).
pub(crate) const SEQ_STAND: u16 = 150;
/// The birth and death an effect model plays around its sequence when it carries both (`FUN_14071c4e0`).
const SEQ_BIRTH: u16 = 1334;
pub(crate) const SEQ_DEATH: u16 = 165;
/// How long an effect waits for its unit to be drawn, ms (**PROVISIONAL**).
const MAX_WAIT_MS: f32 = 10_000.0;
/// How many sequences an instance blends at once: its play function drops the weakest past four (`FUN_1402f80c0`).
const MAX_LAYERS: usize = 4;

/// A model's load.
pub enum Slot {
    Loading,
    Ready(Arc<FxModel>),
    Failed,
}

/// Effect models loaded on a worker thread, each once, shared by every play of it.
pub struct FxLoader {
    models: HashMap<Arc<str>, Slot>,
    requests: Option<Sender<Arc<str>>>,
    loaded: Receiver<(Arc<str>, Option<Arc<FxModel>>)>,
}

impl FxLoader {
    /// Start the worker thread, named `name`.
    pub fn new(fs: Arc<FileSystem>, name: &str) -> FxLoader {
        let (request_tx, request_rx) = mpsc::channel::<Arc<str>>();
        let (loaded_tx, loaded) = mpsc::channel();
        let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
            for path in request_rx {
                let mut fx = FxModel::load(&fs, &path).map_err(|e| log::warn!("effect model {path}: {e:#}")).ok();
                if let Some(fx) = &mut fx {
                    fx.decode_mesh_textures(fs.clone());
                }
                if loaded_tx.send((path, fx.map(Arc::new))).is_err() {
                    break;
                }
            }
        });
        let requests = match spawned {
            Ok(_) => Some(request_tx),
            Err(e) => {
                log::warn!("{name}: no loader thread: {e}");
                None
            }
        };
        FxLoader { models: HashMap::new(), requests, loaded }
    }

    /// One with no worker thread, which loads nothing (tests).
    #[cfg(test)]
    pub fn idle() -> FxLoader {
        FxLoader { models: HashMap::new(), requests: None, loaded: mpsc::channel().1 }
    }

    /// Put a model in as loaded (tests).
    #[cfg(test)]
    pub fn insert(&mut self, path: &str, fx: FxModel) {
        self.models.insert(path.into(), Slot::Ready(Arc::new(fx)));
    }

    /// Start loading `path` unless it is loaded or loading.
    pub fn request(&mut self, path: &Arc<str>) {
        if !self.models.contains_key(path) {
            let sent = self.requests.as_ref().is_some_and(|r| r.send(path.clone()).is_ok());
            self.models.insert(path.clone(), if sent { Slot::Loading } else { Slot::Failed });
        }
    }

    /// Take the models loaded since the last call.
    pub fn poll(&mut self) {
        while let Ok((path, fx)) = self.loaded.try_recv() {
            self.models.insert(path, fx.map_or(Slot::Failed, Slot::Ready));
        }
    }

    /// Where `path`'s load is, `None` for one never requested.
    pub fn get(&self, path: &str) -> Option<&Slot> {
        self.models.get(path)
    }
}

/// Where an effect is in its birth, sequence and death (`obj + 0x148`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Birth,
    Main,
    Death,
}

/// The windows (ms) of a model's sequences by id, the window played for one it lacks, how long each fades in and
/// whether it loops.
pub(crate) trait Windows {
    fn window(&self, id: u16) -> Option<(u32, u32)>;
    fn fallback(&self) -> (u32, u32);
    /// Sequence `id`'s own blend time, ms (the M3 sequence's `blend_ms`, 0 for one the model lacks).
    fn blend_ms(&self, id: u16) -> u32;
    /// Whether sequence `id` loops (the M3 sequence's flag bit 0, `Animation::loops`).
    fn loops(&self, id: u16) -> bool;
}

impl Windows for FxModel {
    fn window(&self, id: u16) -> Option<(u32, u32)> {
        FxModel::window(self, id)
    }
    fn fallback(&self) -> (u32, u32) {
        self.first_window()
    }
    fn blend_ms(&self, id: u16) -> u32 {
        FxModel::blend_ms(self, id)
    }
    fn loops(&self, id: u16) -> bool {
        FxModel::loops(self, id)
    }
}

/// One of the instance's playing sequences (a layer of `FUN_1402f80c0`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Playing {
    id: u16,
    /// Its window of the timeline, ms.
    window: (u32, u32),
    /// Whether its time wraps past its end; otherwise it holds its last frame.
    loops: bool,
    /// How far into it, ms.
    pub(crate) clock_ms: f32,
    /// How long since it started fading in, ms.
    age_ms: f32,
    /// How long it fades in over the ones before it, ms.
    blend_ms: f32,
    /// Whether its end has come (the layer's `+0x2c`, set once by `FUN_140305fc0`).
    ended: bool,
}

impl Playing {
    pub(crate) fn new(id: u16, m: &dyn Windows) -> Playing {
        let window = m.window(id).unwrap_or_else(|| m.fallback());
        let blend_ms = m.blend_ms(id) as f32;
        Playing { id, window, loops: m.loops(id), clock_ms: 0.0, age_ms: 0.0, blend_ms, ended: false }
    }

    fn length(&self) -> u32 {
        self.window.1 - self.window.0
    }

    /// How far into it its end comes, ms: its length, or for a sequence of none the end of its blend (the layer's
    /// `+0x34`, `FUN_1402f80c0`; the effect plays at speed 1 from its start).
    fn end_ms(&self) -> f32 {
        match self.length() {
            0 => self.blend_ms,
            n => n as f32,
        }
    }

    /// Its model time, ms: past its end a looping sequence wraps and any other holds its last frame
    /// (`FUN_1402f1780`). The layer plays on either way.
    pub(crate) fn time(&self) -> f32 {
        let (t, n) = (self.clock_ms.max(0.0), self.length() as f32);
        self.window.0 as f32 + if self.loops && n > 0.0 && t > n { t % n } else { t.min(n) }
    }

    /// Its weight, rising linearly from 0 to 1 over its blend (`FUN_1402f1780`; the effect plays at speed 1, so the
    /// blend is not shortened).
    fn weight(&self) -> f32 {
        if self.blend_ms <= 0.0 { 1.0 } else { (self.age_ms / self.blend_ms).clamp(0.0, 1.0) }
    }
}

/// Where a started effect is in its sequences.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Life {
    /// The sequence it repeats.
    sequence: u16,
    /// Whether it plays a birth and a death.
    birth: bool,
    phase: Phase,
    /// The instance's playing sequences, the oldest first; the last is the one the effect plays.
    playing: Vec<Playing>,
    /// Whether the sequence starts again when it ends (`obj + 0x140`).
    keep: bool,
    /// Time left until a timed effect ends, ms.
    timer_ms: Option<f32>,
    /// How far its model's global sequences are ([`FxModel::layers`]).
    global_ms: f32,
}

impl Life {
    fn new(play: &ModelPlay, m: &dyn Windows) -> Life {
        let sequence = if play.sequence != 0 { play.sequence } else { SEQ_STAND };
        Life::of(sequence, play.birth, play.duration_ms, m)
    }

    /// One that plays the model's stand until it is ended, between its birth and its death if it has both.
    pub(crate) fn held(m: &dyn Windows) -> Life {
        Life::of(SEQ_STAND, true, None, m)
    }

    /// One that plays the model's stand until it is dropped.
    pub(crate) fn looped(m: &dyn Windows) -> Life {
        Life::of(SEQ_STAND, false, None, m)
    }

    /// One that plays `sequence` once and is over.
    pub(crate) fn once(sequence: u16, m: &dyn Windows) -> Life {
        Life::of(sequence, false, Some(0), m)
    }

    fn of(sequence: u16, birth: bool, duration_ms: Option<u32>, m: &dyn Windows) -> Life {
        let birth = birth && m.window(SEQ_BIRTH).is_some() && m.window(SEQ_DEATH).is_some();
        let birth_ms = if birth { m.window(SEQ_BIRTH).map_or(0, |(a, b)| b - a) } else { 0 };
        // The timer is set for the time past the birth; an effect with none past it keeps nothing.
        let (keep, timer_ms) = match duration_ms {
            None => (true, None),
            Some(d) if i64::from(d) - i64::from(birth_ms) >= 1 => (true, Some(d as f32)),
            Some(_) => (false, None),
        };
        let (phase, first) = if birth { (Phase::Birth, SEQ_BIRTH) } else { (Phase::Main, sequence) };
        Life { sequence, birth, phase, playing: vec![Playing::new(first, m)], keep, timer_ms, global_ms: 0.0 }
    }

    /// With its global sequences started where `seed` says.
    pub(crate) fn seeded(self, seed: u64) -> Life {
        Life { global_ms: crate::particles::global_start(seed), ..self }
    }

    /// Whether ending it plays a death.
    pub(crate) fn has_death(&self) -> bool {
        self.birth
    }

    /// Whether it has been ended.
    pub(crate) fn dying(&self) -> bool {
        !self.keep
    }

    fn top(&mut self) -> &mut Playing {
        self.playing.last_mut().expect("an effect always plays a sequence")
    }

    /// Play sequence `id` (the instance's vtable `+0x248`, `FUN_1402f80c0`, with no blend or flags of the effect's
    /// own). The one on top whose end has not come plays on: the play returns at once. Otherwise a new layer
    /// fades in over the ones before it over the sequence's own blend time (a replay after the end as well), and
    /// past four layers the one with the least share goes.
    fn start(&mut self, id: u16, phase: Phase, m: &dyn Windows) {
        self.phase = phase;
        if self.top().id == id && !self.top().ended {
            return;
        }
        self.playing.push(Playing::new(id, m));
        if self.playing.len() > MAX_LAYERS {
            // Shares from the newest down, the new one left out; the oldest goes on a tie.
            let mut left = 1.0;
            let mut weakest = (f32::INFINITY, 0);
            for (i, p) in self.playing.iter().enumerate().rev().skip(1) {
                let share = p.weight() * left;
                if share <= weakest.0 {
                    weakest = (share, i);
                }
                left *= 1.0 - p.weight();
            }
            self.playing.remove(weakest.1);
        }
    }

    /// The playing sequences' times and weights, the oldest first.
    fn layers(&self) -> Vec<Layer> {
        self.playing.iter().map(|p| (p.time(), p.weight())).collect()
    }

    /// What the tracks of the model it plays are sampled at.
    pub(crate) fn sampled(&self, fx: &FxModel) -> Layers {
        fx.layers(self.layers(), self.global_ms)
    }

    /// The playing sequence ended (`FUN_14071c730`). `false`: the effect is gone.
    fn sequence_ended(&mut self, m: &dyn Windows) -> bool {
        if self.keep {
            self.start(self.sequence, Phase::Main, m);
            return true;
        }
        match (self.birth, self.phase) {
            (true, Phase::Birth) => self.start(self.sequence, Phase::Main, m),
            (true, Phase::Main) => self.start(SEQ_DEATH, Phase::Death, m),
            _ => return false,
        }
        true
    }

    /// The effect is ended (its timer, `LAB_14071ca00`, or its cast, `FUN_14071c2e0`): on to its death if it has
    /// one. `false`: it is gone.
    pub(crate) fn end(&mut self, m: &dyn Windows) -> bool {
        self.keep = false;
        self.timer_ms = None;
        if !self.birth {
            return false;
        }
        if self.phase != Phase::Death {
            self.start(SEQ_DEATH, Phase::Death, m);
        }
        true
    }

    /// Advance by `dt_ms`; the model time to sample, or `None` when the effect is gone.
    pub(crate) fn advance(&mut self, dt_ms: f32, m: &dyn Windows) -> Option<u32> {
        if let Some(t) = &mut self.timer_ms {
            *t -= dt_ms;
            if *t <= 0.0 && !self.end(m) {
                return None;
            }
        }
        self.global_ms += dt_ms;
        // Every layer runs on, the ones under the top as well, looping or held at their end.
        for p in &mut self.playing {
            p.age_ms += dt_ms;
            p.clock_ms += dt_ms;
        }
        // The top one's end comes once (`FUN_140305fc0` queues it, `FUN_140327420` calls the effect's callback,
        // `LAB_14071c460`); what plays next starts from the tick it comes on, the time past the end not carried.
        let top = self.top();
        if !top.ended && top.clock_ms >= top.end_ms() {
            top.ended = true;
            if !self.sequence_ended(m) {
                return None;
            }
        }
        // What a fully faded in layer covers is gone (`FUN_1402f1720`).
        if let Some(i) = self.playing.iter().rposition(|p| p.weight() >= 1.0) {
            self.playing.drain(..i);
        }
        Some(self.playing.last()?.time() as u32)
    }
}

/// A started effect.
struct Run {
    fx: Arc<FxModel>,
    sims: FxSims,
    life: Life,
    /// The playing sequences' times and weights.
    layers: Layers,
    tint: [f32; 4],
    /// Where the model stands and its bones' skinning matrices, as last advanced (for its own mesh).
    world: Mat4,
    skin: Vec<Mat4>,
    /// The render state its own build on: its unit's at the point it is held at ([`FxUnits::state`]).
    root: StateValue,
}

impl Run {
    fn new(fx: Arc<FxModel>, play: &ModelPlay, seed: u64) -> Run {
        let life = Life::new(play, &*fx).seeded(seed);
        let sims = fx.sims(seed);
        let layers = life.sampled(&fx);
        let (world, skin, root) = (Mat4::IDENTITY, Vec::new(), StateValue::DEFAULT);
        Run { layers, fx, sims, life, tint: tint(play.tint), world, skin, root }
    }

    fn end(&mut self) -> bool {
        self.life.end(&*self.fx)
    }

    /// Advance by `dt_ms` with the model at `world` and the model it is attached to posed as `parent`, with its
    /// weapon-trail points `trail`. `false`: the effect is gone.
    fn advance(&mut self, dt_ms: f32, world: Mat4, parent: Option<&UnitMesh>, trail: Option<&Trail>, view: Option<View>) -> bool {
        if self.life.advance(dt_ms, &*self.fx).is_none() {
            return false;
        }
        self.layers = self.life.sampled(&self.fx);
        let parent = parent.map(|p| MeshPose { mesh: &p.mesh, skin: &p.skin, world: p.world });
        self.skin = self.fx.advance(&mut self.sims, dt_ms, &self.layers, world, parent, trail, view);
        self.world = world;
        true
    }
}

struct Effect {
    /// Which play it is, unique for the session.
    id: u64,
    cast: u32,
    play: ModelPlay,
    seed: u64,
    /// Time left before it starts, ms.
    wait_ms: f32,
    /// How long it has waited past its delay for its model and unit, ms.
    waited_ms: f32,
    run: Option<Run>,
    /// Where it stands, for one put in the world.
    world: Option<World>,
}

/// Where a world model is put (`FUN_140543630`, case 6; the record's `[0x34]`, `[0x38..0x47]` and `[0x58]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPlace {
    /// Whether it is put at its unit's attachment point, [`frame`](Self::frame) then standing in for a unit that has
    /// gone.
    pub anchored: bool,
    /// The turn and place it is put at.
    pub frame: Mat4,
    /// The unit that place is relative to, 0 for the world.
    pub platform: u32,
}

/// A world model's place, and what became of it.
struct World {
    place: WorldPlace,
    /// Whether its unit has had the point (`obj + 0x2c8`): without it, it never starts.
    found: bool,
    /// Where it was put when it started.
    placed: Option<Mat4>,
}

impl World {
    /// Where it stands before the slope of the ground, `None` while its unit's point is not there.
    fn place(&mut self, units: &impl FxUnits, play: &ModelPlay) -> Option<Mat4> {
        if self.placed.is_some() && self.place.platform == 0 {
            return self.placed;
        }
        self.found |= !self.place.anchored || units.attachment(play.unit, play.attachment, (0, 0)).is_some();
        self.found.then(|| place_world(units, play, &self.place))
    }

    /// Stands it on the ground's slope as sequence `id` of `fx` asks, unless it is put already (`FUN_14071f500`).
    fn settle(&mut self, at: Mat4, fx: &FxModel, id: u16, units: &impl FxUnits) -> Mat4 {
        if let Some(placed) = self.placed.filter(|_| self.place.platform == 0) {
            return placed;
        }
        let at = on_slope(at, fx.ground_align(id), |at| units.ground_normal(at));
        *self.placed.insert(at)
    }
}

/// The effect models playing on the units and in the world.
pub struct SpellEffects {
    loader: FxLoader,
    effects: Vec<Effect>,
    plays: u64,
    /// What the effects on each unit do to the colours of its model ([`FxModel::overlay`]), as last advanced.
    overlays: HashMap<u32, StateValue>,
    /// The glows of the effects on the units they hang on, as last advanced.
    glows: Vec<UnitGlow>,
}

impl SpellEffects {
    /// Start the worker thread the models load on.
    pub fn new(fs: Arc<FileSystem>) -> SpellEffects {
        SpellEffects { loader: FxLoader::new(fs, "spell-fx"), effects: Vec::new(), plays: 0, overlays: HashMap::new(), glows: Vec::new() }
    }

    /// What the effects held on `unit` do to the colours of its model, [`StateValue::DEFAULT`] for nothing. The client
    /// multiplies the model's own render states by it (`FUN_140305c20`), those of what it holds as well.
    pub fn overlay(&self, unit: u32) -> StateValue {
        self.overlays.get(&unit).copied().unwrap_or(StateValue::DEFAULT)
    }

    /// Forget every effect (a world change); the models stay loaded.
    pub fn clear(&mut self) {
        self.effects.clear();
        self.overlays.clear();
        self.glows.clear();
    }

    /// The glows of the effects on the units they hang on, as last advanced ([`crate::scene::Scene::set_unit_glows`]).
    pub fn take_glows(&mut self) -> Vec<UnitGlow> {
        std::mem::take(&mut self.glows)
    }

    /// Start an effect once its delay and `event_ms`, the time of the event it waits for, are over.
    fn add(&mut self, cast: u32, play: ModelPlay, event_ms: f32, seed: u16, world: Option<World>) {
        self.loader.request(&play.path);
        self.plays += 1;
        let (id, wait_ms) = (self.plays, play.delay_ms as f32 + event_ms);
        let seed = (u64::from(seed) << 32) ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.effects.push(Effect { id, cast, play, seed, wait_ms, waited_ms: 0.0, run: None, world });
    }

    /// Take what the casts did; `event_ms` is when a caster's animation event falls, ms.
    pub fn apply(&mut self, commands: Vec<EffectCommand>, event_ms: impl Fn(&EventDelay, u16) -> Option<f32>) {
        for command in commands {
            match command {
                EffectCommand::Play { cast, play, event, seed } => {
                    let event_ms = event.as_ref().and_then(|e| event_ms(e, seed)).unwrap_or(0.0);
                    self.add(cast, play, event_ms, seed, None);
                }
                EffectCommand::Place { cast, play, place, event, seed } => {
                    let event_ms = event.as_ref().and_then(|e| event_ms(e, seed)).unwrap_or(0.0);
                    self.add(cast, play, event_ms, seed, Some(World { place, found: false, placed: None }));
                }
                // The camera's (`camera_shake.rs`).
                EffectCommand::Shake { .. } => {}
                // Only those kept until their cast ends are linked to it (`cast + 0x218`, `FUN_14053ff40`).
                EffectCommand::Stop { cast } => self.effects.retain_mut(|e| {
                    if e.cast != cast || e.play.duration_ms.is_some() {
                        return true;
                    }
                    e.run.as_mut().is_some_and(Run::end)
                }),
                EffectCommand::End { cast } => {
                    self.effects.retain_mut(|e| e.cast != cast || e.run.as_mut().is_some_and(Run::end));
                }
                // `FUN_14071c2e0(0, 1)`.
                EffectCommand::Cut { cast } => self.effects.retain_mut(|e| {
                    e.cast != cast || e.play.duration_ms.is_none() && e.run.as_mut().is_some_and(Run::end)
                }),
            }
        }
    }

    /// Advance every effect by `dt` seconds, with the units as `units` has them, and return their particles and
    /// meshes to draw.
    pub fn tick(&mut self, dt: f32, units: &impl FxUnits) -> (Vec<FxDraw>, Vec<EffectMeshDraw>) {
        self.loader.poll();
        let dt_ms = (dt * 1000.0).max(0.0);
        let loader = &self.loader;
        self.effects.retain_mut(|e| {
            let world = match &mut e.world {
                Some(w) => w.place(units, &e.play),
                None => place(units, &e.play),
            };
            // One in the world is attached to nothing: no parent, and the states of a model of its own.
            let held = e.world.is_none();
            let root = held.then(|| units.state(e.play.unit, e.play.attachment, (e.play.item_slot, e.play.item_side)));
            let root = root.flatten().unwrap_or(StateValue::DEFAULT);
            // The unit's mesh and the trail points of the model the effect is on, for the emitters that spawn on them.
            let parent = |fx: &FxModel| {
                (held && fx.wants_parent() && e.play.item_slot == 0).then(|| units.mesh(e.play.unit)).flatten()
            };
            let trail_of = |fx: &FxModel| (held && fx.wants_trail()).then(|| trail(units, &e.play));
            if let Some(run) = &mut e.run {
                // The unit is gone, and its effects with it.
                let Some(world) = world else { return false };
                let (parent, trail) = (parent(&run.fx), trail_of(&run.fx));
                let world = match &mut e.world {
                    Some(w) => w.settle(world, &run.fx, run.life.top().id, units),
                    None => world,
                };
                run.root = root;
                return run.advance(dt_ms, world, parent.as_ref(), trail.as_ref(), units.view());
            }
            e.wait_ms -= dt_ms;
            if e.wait_ms > 0.0 {
                return true;
            }
            match (loader.get(&e.play.path), world) {
                (Some(Slot::Ready(fx)), Some(world)) => {
                    let mut run = Run::new(fx.clone(), &e.play, e.seed);
                    run.root = root;
                    let (parent, trail) = (parent(fx), trail_of(fx));
                    let world = match &mut e.world {
                        Some(w) => w.settle(world, fx, run.life.top().id, units),
                        None => world,
                    };
                    let alive = run.advance(0.0, world, parent.as_ref(), trail.as_ref(), units.view());
                    e.run = Some(run);
                    alive
                }
                (Some(Slot::Failed) | None, _) => false,
                _ => {
                    e.waited_ms += dt_ms;
                    e.waited_ms < MAX_WAIT_MS
                }
            }
        });
        let runs = || self.effects.iter().filter_map(|e| Some((e, e.run.as_ref()?)));
        // **PROVISIONAL**: one on an item the unit holds colours that item alone, which is left out here.
        let mut overlays: HashMap<u32, StateValue> = HashMap::new();
        for (e, r) in runs().filter(|(e, _)| e.world.is_none() && e.play.item_slot == 0) {
            if let Some(over) = r.fx.overlay(&r.layers) {
                let under = overlays.entry(e.play.unit).or_insert(StateValue::DEFAULT);
                *under = under.under(&over);
            }
        }
        let particles = runs().flat_map(|(_, r)| r.fx.draws(&r.sims, &r.layers, r.tint)).collect();
        let meshes = runs()
            .filter(|(_, r)| (r.fx.has_body() || r.fx.model().glows_on_holder()) && !r.skin.is_empty())
            .map(|(e, r)| EffectMeshDraw { outline: None,
                id: e.id,
                path: e.play.path.clone(),
                fx: r.fx.clone(),
                world: r.world,
                skin: r.skin.clone(),
                states: r.fx.submesh_states(&r.layers, r.tint, if e.world.is_none() { r.root } else { r.fx.own_root(&r.layers) }),
                skins: if e.world.is_none() { r.fx.held_skin_values(&r.layers) } else { r.fx.skin_values(&r.layers) },
                lights: r.fx.lights(&r.layers, r.root, r.world, &r.skin),
            })
            .collect();
        let glows = runs().filter(|(e, r)| e.world.is_none() && !r.skin.is_empty()).filter_map(|(e, r)| {
            let skins = r.fx.holder_skin_values(&r.layers, e.play.item_slot != 0)?;
            Some(UnitGlow { unit: e.play.unit, effect: e.id, skins })
        });
        self.glows = glows.collect();
        self.overlays = overlays;
        (particles, meshes)
    }
}

/// `particleDiffuseColor`'s `0xAARRGGBB` as the instance's tint (R, G, B, A) / 255 (`FUN_14071cc50`). The particle
/// draw uses it only with a non-zero alpha, and (1, 1, 1, 0) otherwise (`FUN_140315e90`, spec `particles.md` §9.3).
pub(crate) fn tint(argb: u32) -> [f32; 4] {
    let [b, g, r, a] = argb.to_le_bytes();
    if a == 0 {
        return crate::scene::NO_TINT;
    }
    [r, g, b, a].map(|c| f32::from(c) / 255.0)
}

/// What the effects ask of the units, as the scene last posed them.
pub trait FxUnits {
    /// Attachment point `id` (`ModelAttachment`) of `unit` in world space, or with an `item` slot (`ItemSlot`) and side
    /// of the item model it holds there; `None` for a unit not drawn, without that item model, or a model without
    /// that point.
    fn attachment(&self, unit: u32, id: u16, item: (u16, u8)) -> Option<Mat4>;
    /// The path of the model `unit` holds in `item` slot and side, and the geoset keys turned on in it; `None` for a
    /// unit not drawn or one that holds none there.
    fn item_model(&self, _unit: u32, _item: (u16, u8)) -> Option<(Arc<str>, Arc<[u16]>)> {
        None
    }
    /// Where `unit` stands (unit `+0x1230`).
    fn position(&self, unit: u32) -> Option<Vec3>;
    /// How far an attach mode stands an effect off `unit`'s point: its hit radius times its size
    /// (`FUN_14071cfe0`; [`crate::entities::Entities::reach`]).
    fn reach(&self, unit: u32) -> f32;
    /// `unit`'s size (unit `+0x12c4`).
    fn size(&self, _unit: u32) -> f32 {
        1.0
    }
    /// The turn and place of `unit` in the world (unit `+0x11b0`), which a place on a platform is relative to.
    fn frame(&self, _unit: u32) -> Option<Mat4> {
        None
    }
    /// The camera, which some bones of the effect models face; `None` leaves those as posed.
    fn view(&self) -> Option<View> {
        None
    }
    /// The normal of the ground under `at`, straight up where there is none.
    fn ground_normal(&self, _at: Vec3) -> Vec3 {
        Vec3::Y
    }
    /// `unit`'s model's mesh as last posed, for the emitters that spawn on the mesh of the model they are attached to;
    /// `None` for a unit not drawn.
    fn mesh(&self, unit: u32) -> Option<UnitMesh>;
    /// The render state of `unit`'s model at attachment point `id`'s bone, which an effect held there builds its own
    /// on (`FUN_140305b60`, [`StateValue::DEFAULT`]), or with an `item` slot and side, of the item model held there;
    /// `None` for a unit not drawn or a point it lacks.
    fn state(&self, unit: u32, id: u16, item: (u16, u8)) -> Option<StateValue>;
}

/// A unit's model's mesh as the scene last posed it ([`MeshPose`]).
pub struct UnitMesh {
    pub mesh: Arc<SpawnMesh>,
    /// The skinning matrices, to the model's space.
    pub skin: Vec<Mat4>,
    /// The model's place in the world.
    pub world: Mat4,
}

/// The effect model's place in the world (`FUN_14071cfe0`), `None` while its unit's point is not there.
///
/// The client sets the model's matrix relative to the attachment point. By default it is the point itself, turned
/// by the effect's rotation and sized by its scale. With [`ModelPlay::face_target`] it stands at the point's
/// position facing the cast's target instead, and with an attach mode at the point's position moved by the unit's
/// reach toward or away from the other unit's point, facing that point with [`ModelPlay::aim`]; such a frame is
/// built in the world and brought into the point's by its inverse (`FUN_1401afc20`). Without
/// [`ModelPlay::unit_scale`] the point's scale is divided out, so the model keeps its own size; with it, a world
/// frame is scaled by the unit's size about the point. The offset is then added in the point's frame, so along its
/// axes and by the unit's size, or with [`ModelPlay::offset_local`] along the model's own turned and scaled axes.
fn place(units: &impl FxUnits, play: &ModelPlay) -> Option<Mat4> {
    let point = units.attachment(play.unit, play.attachment, (play.item_slot, play.item_side))?;
    Some(place_at(point, frame(units, play, point), play))
}

/// The weapon-trail points of the model `play` is on, in the world (§6.2 of `spec/rules/particles.md`).
fn trail(units: &impl FxUnits, play: &ModelPlay) -> Trail {
    let at = |id| units.attachment(play.unit, id, (play.item_slot, play.item_side)).map(|m| m.w_axis.truncate());
    Trail { points: TRAIL_POINTS.map(at), center: at(TRAIL_CENTER) }
}

/// The world frame [`place`] puts the model in instead of its point, `None` to keep the point.
fn frame(units: &impl FxUnits, play: &ModelPlay, point: Mat4) -> Option<Mat4> {
    let at = point.w_axis.truncate();
    match play.attach {
        // Stage flag 0x400 (record `[0x3a]`) with the cast's target (`cast + 0x158`).
        Attach::Point => facing(at, units.position(play.target).filter(|_| play.face_target && play.target != 0)?),
        Attach::Toward | Attach::Away => {
            let other = units.attachment(play.other, play.other_attachment, (0, 0)).filter(|_| play.other != 0)?;
            let other = other.w_axis.truncate();
            let step = (at - other).normalize_or_zero() * units.reach(play.unit);
            let at = if play.attach == Attach::Toward { at - step } else { at + step };
            let aimed = facing(at, other).filter(|_| play.aim);
            Some(aimed.unwrap_or_else(|| Mat4::from_translation(at)))
        }
    }
}

/// A frame at `at` with its +Z toward `toward` and its +X level, `None` when `toward` is straight above or below.
pub(crate) fn facing(at: Vec3, toward: Vec3) -> Option<Mat4> {
    let d = toward - at;
    if d.x.abs() <= 1e-5 && d.z.abs() <= 1e-5 {
        return None;
    }
    let z = d.normalize();
    let x = Vec3::Y.cross(z).normalize();
    let y = z.cross(x);
    Some(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), at.extend(1.0)))
}

/// A row's own three rotations: about Z, then X, then Y, in the model's own axes (`0x14071d84a..0x14071da35`, and
/// `0x14071ea73` for one put in the world).
fn own_turn(play: &ModelPlay) -> Quat {
    let [x, y, z] = play.rotation.map(f32::to_radians);
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

/// [`place`] at attachment point `point`, in `frame` when there is one.
fn place_at(point: Mat4, frame: Option<Mat4>, play: &ModelPlay) -> Mat4 {
    let rotation = own_turn(play);
    let scale = if play.scale > 0.0 { play.scale } else { 1.0 };
    let own = Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, Vec3::ZERO);
    let size = point.x_axis.truncate().length();
    let mut world = match frame {
        None if play.unit_scale || size <= 0.0 => point * own,
        None => point * Mat4::from_scale(Vec3::splat(1.0 / size)) * own,
        Some(frame) if play.unit_scale => {
            let at = point.w_axis.truncate();
            Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size)) * Mat4::from_translation(-at) * frame * own
        }
        Some(frame) => frame * own,
    };
    let offset = Vec3::from(play.offset);
    let offset = if play.offset_local { world.transform_vector3(offset) } else { point.transform_vector3(offset) };
    world.w_axis += offset.extend(0.0);
    world
}

/// A world model's place in the world (`FUN_14071e3f0`), its slope aside.
///
/// It starts as its unit's attachment point, turned with [`ModelPlay::aim`] to face the other unit's point, or where the
/// other unit stands when its model lacks that point; or as [`WorldPlace::frame`], whose position alone a platform
/// carries. It is then sized by the other unit's size, scaled and turned; without [`ModelPlay::unit_scale`] the size it
/// had before its own scale is divided out. The offset is along its own turned axes, at their size with
/// [`ModelPlay::offset_local`] and in metres without. At a unit's point an attach mode last moves it by the unit's reach
/// toward or away from the other unit's point.
///
/// **PROVISIONAL**: `VisualEffect.flags` 0x20's turn, which one row on a telegraph asks for, is not applied.
fn place_world(units: &impl FxUnits, play: &ModelPlay, place: &WorldPlace) -> Mat4 {
    let point = units.attachment(play.unit, play.attachment, (0, 0)).filter(|_| place.anchored);
    let other = units.position(play.other).filter(|_| play.other != 0);
    let other_point = || {
        let point = units.attachment(play.other, play.other_attachment, (0, 0)).filter(|_| play.other != 0);
        point.map(|m| m.w_axis.truncate())
    };
    let mut size = 1.0;
    let mut world = match point {
        Some(point) => {
            size = point.x_axis.truncate().length();
            let toward = other.filter(|_| play.aim).map(|at| other_point().unwrap_or(at));
            let aimed = toward.and_then(|to| facing(point.w_axis.truncate(), to));
            aimed.map_or(point, |m| m * Mat4::from_scale(Vec3::splat(size)))
        }
        None => {
            let mut frame = place.frame;
            if let Some(platform) = units.frame(place.platform).filter(|_| place.platform != 0) {
                frame.w_axis = platform * frame.w_axis;
            }
            frame
        }
    };
    if other.is_some() {
        let other_size = units.size(play.other);
        world *= Mat4::from_scale(Vec3::splat(other_size));
        size = world.x_axis.truncate().length();
    }
    let own_size = if play.unit_scale || size <= 0.0 { 1.0 } else { 1.0 / size };
    world *= Mat4::from_scale_rotation_translation(
        Vec3::splat(play.scale * own_size),
        own_turn(play),
        Vec3::ZERO,
    );
    let unit = if play.offset_local { 1.0 } else { world.x_axis.truncate().length_recip() };
    if unit.is_finite() {
        world.w_axis += (world.transform_vector3(Vec3::from(play.offset)) * unit).extend(0.0);
    }
    if let (true, Attach::Toward | Attach::Away, Some(from)) = (place.anchored, play.attach, other_point()) {
        let unit_size = units.size(play.unit);
        let reach = units.reach(play.unit) / if play.unit_scale || unit_size <= 0.0 { 1.0 } else { unit_size };
        let step = (world.w_axis.truncate() - from).normalize_or_zero() * reach;
        world.w_axis += if play.attach == Attach::Toward { -step } else { step }.extend(0.0);
    }
    world
}

/// `world` stood on the slope of the ground under it as its sequence's `ground_align` asks (`FUN_14071f500`): 2 keeps
/// its side axis and tilts the rest, 3 stands it square on the ground, its facing kept as near as it goes. Any other
/// leaves it upright.
fn on_slope(world: Mat4, ground_align: u16, normal: impl Fn(Vec3) -> Vec3) -> Mat4 {
    if !matches!(ground_align, 2 | 3) {
        return world;
    }
    let n = normal(world.w_axis.truncate());
    let [x, y, z] = [world.x_axis, world.y_axis, world.z_axis].map(|a| a.truncate());
    let (side, up) = if ground_align == 2 {
        let side = x.normalize_or_zero();
        (side, (n - n.dot(side) * side).normalize_or_zero())
    } else {
        (n.cross(z).normalize_or_zero(), n)
    };
    let ahead = side.cross(up);
    Mat4::from_cols(
        (side * x.length()).extend(0.0),
        (up * y.length()).extend(0.0),
        (ahead * z.length()).extend(0.0),
        world.w_axis,
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A model with a two-second sequence 150, and a birth and death of half a second when `birth`.
    struct Model {
        birth: bool,
        /// Every sequence's blend time, ms.
        blend: u32,
        /// Whether sequence 150 loops.
        loops: bool,
    }

    impl Windows for Model {
        fn window(&self, id: u16) -> Option<(u32, u32)> {
            match id {
                SEQ_STAND => Some((1000, 3000)),
                SEQ_BIRTH if self.birth => Some((5000, 5500)),
                SEQ_DEATH if self.birth => Some((6000, 6500)),
                _ => None,
            }
        }
        fn fallback(&self) -> (u32, u32) {
            (0, 100)
        }
        fn blend_ms(&self, _: u16) -> u32 {
            self.blend
        }
        fn loops(&self, id: u16) -> bool {
            self.loops && id == SEQ_STAND
        }
    }

    #[test]
    fn a_once_effect_plays_its_sequence_once() {
        let m = Model { birth: false, blend: 0, loops: false };
        let mut life = Life::new(&play(Some(0)), &m);
        assert_eq!(life.advance(500.0, &m), Some(1500));
        assert_eq!(life.advance(1600.0, &m), None);
    }

    #[test]
    fn a_timed_effect_repeats_until_its_time() {
        let m = Model { birth: false, blend: 0, loops: false };
        let mut life = Life::new(&play(Some(5000)), &m);
        // Each replay starts from the tick its end comes on.
        assert_eq!(life.advance(2500.0, &m), Some(1000));
        assert_eq!(life.advance(2000.0, &m), Some(1000));
        assert_eq!(life.advance(600.0, &m), None);
    }

    #[test]
    fn a_new_sequence_fades_in_over_the_one_before() {
        let m = Model { birth: true, blend: 200, loops: false };
        let mut life = Life::new(&play(None), &m);
        assert_eq!(life.advance(100.0, &m), Some(5100));
        assert_eq!(life.layers(), [(5100.0, 0.5)]);
        // The birth's end comes, and the sequence starts fading in over it, held at its end.
        assert_eq!(life.advance(500.0, &m), Some(1000));
        assert_eq!(life.layers(), [(5500.0, 1.0), (1000.0, 0.0)]);
        assert_eq!(life.advance(100.0, &m), Some(1100));
        assert_eq!(life.layers(), [(5500.0, 1.0), (1100.0, 0.5)]);
        // Fully in, it is all that is left.
        assert_eq!(life.advance(100.0, &m), Some(1200));
        assert_eq!(life.layers(), [(1200.0, 1.0)]);
        // Played again at its end, a new layer fades in over it as well.
        assert_eq!(life.advance(1800.0, &m), Some(1000));
        assert_eq!(life.layers(), [(3000.0, 1.0), (1000.0, 0.0)]);
        assert_eq!(life.advance(200.0, &m), Some(1200));
        assert_eq!(life.layers(), [(1200.0, 1.0)]);
        // The death fades in over it.
        assert!(life.end(&m));
        assert_eq!(life.advance(50.0, &m), Some(6050));
        assert_eq!(life.layers(), [(1250.0, 1.0), (6050.0, 0.25)]);
    }

    #[test]
    fn a_sequence_on_top_plays_on_until_its_end() {
        let m = Model { birth: false, blend: 200, loops: true };
        let mut life = Life::new(&play(None), &m);
        assert_eq!(life.advance(1000.0, &m), Some(2000));
        // Played again before its end: nothing changes.
        life.start(SEQ_STAND, Phase::Main, &m);
        assert_eq!(life.layers(), [(2000.0, 1.0)]);
        // At its end the replay fades in over it, and a looping one wraps under it.
        assert_eq!(life.advance(1000.0, &m), Some(1000));
        assert_eq!(life.advance(100.0, &m), Some(1100));
        assert_eq!(life.layers(), [(1100.0, 1.0), (1100.0, 0.5)]);
        // A sequence of no length ends when it has faded in.
        let none = Playing { window: (10, 10), ..life.playing[1].clone() };
        assert_eq!((none.end_ms(), none.time()), (200.0, 10.0));
    }

    #[test]
    fn past_four_sequences_the_weakest_share_goes() {
        let m = Model { birth: false, blend: 100, loops: false };
        let mut life = Life::new(&play(None), &m);
        let layer = |id, age_ms| Playing {
            id,
            window: (0, 100),
            loops: false,
            clock_ms: 0.0,
            age_ms,
            blend_ms: 100.0,
            ended: false,
        };
        // Weights 1, 0.2, 0.5 and 0.9: shares 0.04, 0.01, 0.05 and 0.9 from the oldest.
        life.playing = vec![layer(10, 100.0), layer(11, 20.0), layer(12, 50.0), layer(13, 90.0)];
        life.start(14, Phase::Main, &m);
        assert_eq!(life.playing.iter().map(|p| p.id).collect::<Vec<_>>(), [10, 12, 13, 14]);
        // On a tie the oldest goes.
        life.playing.iter_mut().for_each(|p| p.age_ms = 0.0);
        life.start(15, Phase::Main, &m);
        assert_eq!(life.playing.iter().map(|p| p.id).collect::<Vec<_>>(), [12, 13, 14, 15]);
    }

    #[test]
    fn a_kept_effect_is_born_and_dies_with_its_cast() {
        let m = Model { birth: true, blend: 0, loops: false };
        let mut life = Life::new(&play(None), &m);
        assert_eq!(life.advance(100.0, &m), Some(5100));
        // The birth gives way to the sequence, again and again.
        assert_eq!(life.advance(500.0, &m), Some(1000));
        assert_eq!(life.advance(2100.0, &m), Some(1000));
        assert!(life.end(&m));
        assert_eq!(life.advance(100.0, &m), Some(6100));
        assert_eq!(life.advance(500.0, &m), None);
        // So does a sequence the table names, unless its flags say not to.
        assert!(Life::new(&ModelPlay { sequence: SEQ_STAND, ..play(None) }, &m).birth);
        let mut plain = Life::new(&ModelPlay { birth: false, ..play(None) }, &m);
        assert_eq!(plain.advance(100.0, &m), Some(1100));
        assert!(!plain.end(&m));
    }

    /// A crowd-control state's effects: one that lasts with it, one of its own time, one still to start.
    #[test]
    fn what_ends_leaves_a_timed_effect_and_what_is_cut_does_not() {
        for (command, left) in [(EffectCommand::Stop { cast: 1 }, 2), (EffectCommand::Cut { cast: 1 }, 1)] {
            let mut fx = SpellEffects { loader: FxLoader::idle(), effects: Vec::new(), plays: 0, overlays: HashMap::new(), glows: Vec::new() };
            fx.add(1, play(None), 0.0, 0, None);
            fx.add(1, play(Some(5000)), 0.0, 0, None);
            fx.add(2, play(Some(5000)), 0.0, 0, None);
            fx.apply(vec![command], |_, _| None);
            assert_eq!(fx.effects.len(), left);
        }
    }

    pub(crate) fn play(duration_ms: Option<u32>) -> ModelPlay {
        ModelPlay {
            unit: 1,
            path: "fx.m3".into(),
            attachment: 180,
            item_slot: 0,
            item_side: 0,
            sequence: 0,
            birth: true,
            delay_ms: 0,
            event: 0,
            duration_ms,
            scale: 2.0,
            rotation: [0.0, 90.0, 0.0],
            unit_scale: false,
            offset: [0.0; 3],
            offset_local: false,
            attach: Attach::Point,
            aim: false,
            face_target: false,
            other: 0,
            other_attachment: 0,
            target: 0,
            tint: 0,
        }
    }

    /// Unit 1 with point 180 at (1, 2, 3) at size 3, unit 2 standing at (1, 0, 10) with point 5 a metre up, and a
    /// reach of 2.
    struct Two;

    impl FxUnits for Two {
        fn attachment(&self, unit: u32, id: u16, _: (u16, u8)) -> Option<Mat4> {
            match (unit, id) {
                (1, 180) => Some(Mat4::from_scale_rotation_translation(
                    Vec3::splat(3.0),
                    Quat::IDENTITY,
                    Vec3::new(1.0, 2.0, 3.0),
                )),
                (2, 5) => Some(Mat4::from_translation(Vec3::new(1.0, 1.0, 10.0))),
                _ => None,
            }
        }
        fn position(&self, unit: u32) -> Option<Vec3> {
            (unit == 2).then_some(Vec3::new(1.0, 0.0, 10.0))
        }
        fn reach(&self, _: u32) -> f32 {
            2.0
        }
        fn size(&self, unit: u32) -> f32 {
            if unit == 2 { 4.0 } else { 2.0 }
        }
        fn frame(&self, unit: u32) -> Option<Mat4> {
            let turned = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
            (unit == 5).then(|| Mat4::from_translation(Vec3::new(100.0, 0.0, 0.0)) * turned)
        }
        fn mesh(&self, _: u32) -> Option<UnitMesh> {
            None
        }
        fn state(&self, _: u32, _: u16, _: (u16, u8)) -> Option<StateValue> {
            None
        }
    }

    fn at(m: Mat4) -> Vec3 {
        m.w_axis.truncate()
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn an_effect_drops_the_units_size_unless_asked() {
        let point = Two.attachment(1, 180, (0, 0)).unwrap();
        let placed = place_at(point, None, &play(None));
        assert!((placed.x_axis.truncate().length() - 2.0).abs() < 1e-5);
        assert!((placed.w_axis.truncate() - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
        // Turned 90° about Y: its +x points along −z.
        assert!((placed.x_axis.truncate().normalize() - Vec3::NEG_Z).length() < 1e-5);
        let kept = place_at(point, None, &ModelPlay { unit_scale: true, ..play(None) });
        assert!((kept.x_axis.truncate().length() - 6.0).abs() < 1e-4);
    }

    #[test]
    fn the_offset_is_along_the_point_or_the_models_axes() {
        // Along the point's +x, at its size of 3.
        let world = place(&Two, &ModelPlay { offset: [1.0, 0.0, 0.0], ..play(None) }).unwrap();
        assert!(close(at(world), Vec3::new(4.0, 2.0, 3.0)));
        // Along the model's +x, turned to −z and scaled by 2, the unit's size divided out.
        let local = place(&Two, &ModelPlay { offset: [1.0, 0.0, 0.0], offset_local: true, ..play(None) }).unwrap();
        assert!(close(at(local), Vec3::new(1.0, 2.0, 1.0)));
    }

    #[test]
    fn an_attach_mode_stands_off_toward_or_away_from_the_other_point() {
        let mode = |attach, aim| ModelPlay {
            attach,
            aim,
            other: 2,
            other_attachment: 5,
            rotation: [0.0; 3],
            scale: 1.0,
            ..play(None)
        };
        // From (1, 2, 3) toward (1, 1, 10), 2 along the way.
        let dir = (Vec3::new(1.0, 1.0, 10.0) - Vec3::new(1.0, 2.0, 3.0)).normalize();
        let toward = place(&Two, &mode(Attach::Toward, false)).unwrap();
        assert!(close(at(toward), Vec3::new(1.0, 2.0, 3.0) + dir * 2.0));
        // Not turned with the point, nor sized by it.
        assert!(close(toward.x_axis.truncate(), Vec3::X));
        let away = place(&Two, &mode(Attach::Away, true)).unwrap();
        assert!(close(at(away), Vec3::new(1.0, 2.0, 3.0) - dir * 2.0));
        // Aimed: its +Z at the other point, its +X level.
        let to_other = (Vec3::new(1.0, 1.0, 10.0) - at(away)).normalize();
        assert!(close(away.z_axis.truncate(), to_other));
        assert!(away.x_axis.y.abs() < 1e-5);
        // Without the other unit's point, it stays at its own.
        let lost = place(&Two, &ModelPlay { other_attachment: 6, ..mode(Attach::Toward, false) }).unwrap();
        assert!(close(at(lost), Vec3::new(1.0, 2.0, 3.0)));
    }

    #[test]
    fn a_turn_to_the_target_faces_where_it_stands() {
        let play = ModelPlay { face_target: true, target: 2, rotation: [0.0; 3], scale: 1.0, ..play(None) };
        let placed = place(&Two, &play).unwrap();
        let d = Vec3::new(1.0, 0.0, 10.0) - Vec3::new(1.0, 2.0, 3.0);
        assert!(close(placed.z_axis.truncate(), d.normalize()));
        assert!(close(at(placed), Vec3::new(1.0, 2.0, 3.0)));
        // With the unit's size, scaled by it about the point.
        let sized = place(&Two, &ModelPlay { unit_scale: true, ..play }).unwrap();
        assert!((sized.z_axis.truncate().length() - 3.0).abs() < 1e-4);
        assert!(close(at(sized), Vec3::new(1.0, 2.0, 3.0)));
    }

    /// Put at (7, 8, 9), or with `anchored` at the unit's point.
    fn put(anchored: bool, platform: u32) -> WorldPlace {
        WorldPlace { anchored, frame: Mat4::from_translation(Vec3::new(7.0, 8.0, 9.0)), platform }
    }

    #[test]
    fn a_world_model_takes_its_size_from_the_point_and_the_other_unit() {
        let plain = ModelPlay { rotation: [0.0; 3], ..play(None) };
        let size = |m: Mat4| m.x_axis.truncate().length();
        // Its own size of 2, whatever the point's.
        let own = place_world(&Two, &plain, &put(true, 0));
        assert!(close(at(own), Vec3::new(1.0, 2.0, 3.0)) && (size(own) - 2.0).abs() < 1e-5);
        let own = place_world(&Two, &ModelPlay { other: 2, ..plain.clone() }, &put(true, 0));
        assert!((size(own) - 2.0).abs() < 1e-5);
        // Otherwise the point's 3 and the other unit's 4 come in.
        let sized = ModelPlay { unit_scale: true, ..plain.clone() };
        assert!((size(place_world(&Two, &sized, &put(true, 0))) - 6.0).abs() < 1e-4);
        let sized = ModelPlay { other: 2, ..sized };
        assert!((size(place_world(&Two, &sized, &put(true, 0))) - 24.0).abs() < 1e-3);
        let there = place_world(&Two, &sized, &put(false, 0));
        assert!(close(at(there), Vec3::new(7.0, 8.0, 9.0)) && (size(there) - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_world_model_turns_about_z_then_x_then_y() {
        let turned = ModelPlay { rotation: [90.0, 90.0, 0.0], scale: 1.0, ..play(None) };
        let m = place_world(&Two, &turned, &put(false, 0));
        // +y goes to +z about X, then to +x about Y.
        assert!(close(m.y_axis.truncate(), Vec3::X));
        assert!(close(m.x_axis.truncate(), Vec3::NEG_Z));
        // The offset is along those axes, in metres unless it is the model's own.
        let offset = ModelPlay { offset: [0.0, 3.0, 0.0], scale: 2.0, ..turned };
        assert!(close(at(place_world(&Two, &offset, &put(false, 0))), Vec3::new(10.0, 8.0, 9.0)));
        let local = ModelPlay { offset_local: true, ..offset };
        assert!(close(at(place_world(&Two, &local, &put(false, 0))), Vec3::new(13.0, 8.0, 9.0)));
    }

    #[test]
    fn an_effect_at_its_point_turns_about_z_then_x_then_y() {
        let turned = ModelPlay { rotation: [90.0, 90.0, 0.0], scale: 1.0, offset: [0.0; 3], ..play(None) };
        let m = place_at(Mat4::IDENTITY, None, &turned);
        assert!(close(m.y_axis.truncate(), Vec3::X) && close(m.x_axis.truncate(), Vec3::NEG_Z));
        // +x goes to +y about Z and on to +z about X.
        let m = place_at(Mat4::IDENTITY, None, &ModelPlay { rotation: [90.0, 0.0, 90.0], ..turned });
        assert!(close(m.x_axis.truncate(), Vec3::Z) && close(m.y_axis.truncate(), Vec3::NEG_X));
    }

    #[test]
    fn a_world_model_faces_and_stands_off_the_other_unit() {
        let aimed = ModelPlay { aim: true, other: 2, other_attachment: 5, rotation: [0.0; 3], ..play(None) };
        let p = Vec3::new(1.0, 2.0, 3.0);
        let z = place_world(&Two, &aimed, &put(true, 0)).z_axis.truncate().normalize();
        assert!(close(z, (Vec3::new(1.0, 1.0, 10.0) - p).normalize()));
        // A model without that point is faced where it stands.
        let z = place_world(&Two, &ModelPlay { other_attachment: 6, ..aimed.clone() }, &put(true, 0)).z_axis;
        assert!(close(z.truncate().normalize(), (Vec3::new(1.0, 0.0, 10.0) - p).normalize()));
        // The reach of 2 has the unit's size of 2 in it, left out of a model of its own size.
        let dir = (p - Vec3::new(1.0, 1.0, 10.0)).normalize();
        let toward = ModelPlay { attach: Attach::Toward, ..aimed };
        assert!(close(at(place_world(&Two, &toward, &put(true, 0))), p - dir));
        let away = ModelPlay { attach: Attach::Away, unit_scale: true, ..toward };
        assert!(close(at(place_world(&Two, &away, &put(true, 0))), p + dir * 2.0));
    }

    #[test]
    fn a_world_model_stays_where_it_was_put() {
        /// [`Two`] with unit 1's point at `.0`.
        struct Moved(Option<Vec3>);
        impl FxUnits for Moved {
            fn attachment(&self, unit: u32, _: u16, _: (u16, u8)) -> Option<Mat4> {
                self.0.filter(|_| unit == 1).map(Mat4::from_translation)
            }
            fn position(&self, _: u32) -> Option<Vec3> {
                None
            }
            fn reach(&self, _: u32) -> f32 {
                0.0
            }
            fn mesh(&self, _: u32) -> Option<UnitMesh> {
                None
            }
            fn state(&self, _: u32, _: u16, _: (u16, u8)) -> Option<StateValue> {
                None
            }
        }
        let play = play(None);
        let new = |anchored, platform| World { place: put(anchored, platform), found: false, placed: None };
        // Without the point it waits; once it had it, a unit gone leaves the cast's place.
        let mut w = new(true, 0);
        assert!(w.place(&Moved(None), &play).is_none());
        let start = w.place(&Moved(Some(Vec3::X)), &play).unwrap();
        assert!(close(at(start), Vec3::X));
        assert!(close(at(w.place(&Moved(None), &play).unwrap()), Vec3::new(7.0, 8.0, 9.0)));
        // Started, it follows nothing.
        w.placed = Some(start);
        assert!(close(at(w.place(&Moved(Some(Vec3::Z)), &play).unwrap()), Vec3::X));
        // A platform carries it, turned a quarter: (7, 8, 9) is at (109, 8, −7).
        let mut w = new(false, 5);
        w.placed = Some(start);
        assert!(close(at(w.place(&Two, &play).unwrap()), Vec3::new(109.0, 8.0, -7.0)));
    }

    #[test]
    fn a_world_model_stands_on_the_slope() {
        // Ground rising 1 in 1 toward −z.
        let n = Vec3::new(0.0, 1.0, 1.0).normalize();
        let world = Mat4::from_rotation_y(0.5) * Mat4::from_scale(Vec3::splat(2.0));
        assert_eq!(on_slope(world, 1, |_| n), world);
        let square = on_slope(world, 3, |_| n);
        assert!(close(square.y_axis.truncate(), n * 2.0));
        assert!(square.z_axis.truncate().dot(world.z_axis.truncate()) > 0.0);
        let tilted = on_slope(world, 2, |_| n);
        assert!(close(tilted.x_axis.truncate(), world.x_axis.truncate()));
        assert!(tilted.y_axis.truncate().dot(n) > world.y_axis.truncate().dot(n));
        for m in [square, tilted] {
            assert!((m.determinant() - 8.0).abs() < 1e-3);
        }
    }

    #[test]
    fn the_tint_is_argb() {
        assert_eq!(tint(0xFF80_0000), [128.0 / 255.0, 0.0, 0.0, 1.0]);
        assert_eq!(tint(0x00FF_FFFF), [1.0, 1.0, 1.0, 0.0]);
        // No colour: the particles keep theirs, not black.
        assert_eq!(tint(0), [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(tint(0x0012_3456), [1.0, 1.0, 1.0, 0.0]);
    }
}
