//! The spells' missiles (`CSpellMissile`, `spec/rules/spell-visuals-and-beams.md` §6): a projectile model that
//! rises over its birth anchor, flies to its target, straight, arced or along a trajectory anchor, and ends over its
//! death anchor; a beam between two units or a unit and the projectile; and a revolver, which goes round a unit and
//! launches missiles at it. [`crate::cast_anim`] says what to launch ([`MissileCommand`], the rows and routes of
//! [`openstar_rules::missile`]); the models load on a worker thread ([`FxLoader`]) and play for their particles and
//! meshes as [`crate::spell_fx`]'s do, each frame following the units' points as the scene last posed them.
//!
//! A missile has a sound emitter of its own (`spec/rules/audio.md` §8.7): its birth and loop are posted on it when
//! it starts, its death where it hits, and its loop's stop when it ends ([`SpellMissiles::take_sounds`],
//! [`SpellMissiles::sound_places`]).
//!
//! **PROVISIONAL**: a cast-bound missile that has arrived with no death anchor plays its death sequences once and
//! holds; the client goes through its arrival again each frame. Not built: the effects the client shows where a missile's
//! path meets the ground (`FUN_140622fd0`), the dyes of a held item's model, and hiding what flies from or to the
//! figure of a player who looks through its eyes.

use std::collections::HashMap;
use std::sync::Arc;

use glam::{EulerRot, Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::missile::{self, flags, BeamStep, MissileRow, Ring};
use openstar_vfs::FileSystem;

use crate::particles::{global_start, FxModel, FxSims, Layers, StateValue};
use crate::scene::{EffectMeshDraw, EventDelay, FxDraw, View, NO_TINT};
use crate::spell_fx::{FxLoader, FxUnits, Slot};
use crate::unit_sound::UnitSoundCommand;

/// How long a missile waits for its models and units, ms (as [`crate::spell_fx`]'s effects, **PROVISIONAL**).
const MAX_WAIT_MS: f32 = 10_000.0;
/// The effect-mesh ids missiles draw under, apart from the spell effects' (which count up from 1).
const ID_BASE: u64 = 1 << 62;
/// How long a missile's sound emitter stays once the missile is gone, for what it still plays. **PROVISIONAL**: the
/// client releases it with the missile (`+0x658`); what that does to its sounds is not traced.
const EMITTER_LINGER_MS: f32 = 5000.0;
/// The reasons a cast ends for (`Spell4CastResult.tbl`) that leave its missiles be, and that end them all
/// (`FUN_14053e1b0`).
const SPELL_MAX_CHANNEL: u32 = 7;
const CASTER_MOVEMENT: u32 = 0x22;

/// One end of a missile's flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Anchor {
    /// A unit, at its attachment point (`modelAttachmentIdCaster` / `...Target`), else where it stands.
    Unit(u32),
    /// Flag 0x400's point ahead of a unit, and the direction the missile flies in: along the ground the unit
    /// stands on (`FUN_14061a840`). The missile flies from where it starts in that direction, as far as the point
    /// is from there (`FUN_140621c30`).
    Along(Along),
    /// A fixed point: a telegraph's place (flag 0x1000), or that of a unit the client does not know.
    Point(Vec3),
    /// The revolver that launched it, by its number.
    Revolver(u64),
}

/// See [`Anchor::Along`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Along {
    pub point: Vec3,
    pub direction: Vec3,
    /// The unit and the normal of the ground under it at the launch (missile `+0x210`): the direction is taken again
    /// as the unit faces when a birth is over (`FUN_140622a40`).
    pub unit: u32,
    pub normal: Vec3,
}

/// A missile to launch.
#[derive(Debug, Clone, PartialEq)]
pub struct Launch {
    pub cast: u32,
    pub row: Arc<MissileRow>,
    pub from: Anchor,
    pub to: Anchor,
    /// The caster's animation event that adds to the delay (`modelEventIdDelayedBy`).
    pub event: Option<EventDelay>,
    /// How long one the server times takes from its start to its target, ms (type 0).
    pub flight_ms: Option<u32>,
    pub seed: u16,
    /// The colour of the outline its projectile carries, a drop's ([`EffectMeshDraw::outline`]).
    pub outline: Option<[f32; 3]>,
}

/// What a cast does with its missiles.
#[derive(Debug, Clone, PartialEq)]
pub enum MissileCommand {
    Launch(Launch),
    /// The cast ended for `reason` (`FUN_14053e1b0`): its missiles that end with it end, the rest fly on.
    End { cast: u32, reason: u32 },
}

/// A sequence a missile model plays, at a speed.
#[derive(Debug, Clone, PartialEq)]
struct Seq {
    id: u16,
    window: (u32, u32),
    loops: bool,
    /// How far into it, ms of the model's time.
    clock_ms: f32,
    speed: f32,
    /// Whether its end has come (once, looping or not, as [`crate::spell_fx`]'s layers).
    ended: bool,
}

impl Seq {
    fn new(fx: &FxModel, id: u16, speed: f32) -> Seq {
        let window = fx.window(id).unwrap_or_else(|| fx.first_window());
        Seq { id, window, loops: fx.loops(id), clock_ms: 0.0, speed, ended: false }
    }

    fn length(&self) -> u32 {
        self.window.1 - self.window.0
    }

    /// Advance by `dt_ms`; whether its end came now. One played at no speed never ends (`FUN_1402f80c0`).
    fn advance(&mut self, dt_ms: f32) -> bool {
        self.clock_ms += dt_ms * self.speed;
        if !self.ended && self.speed > 0.0 && self.clock_ms >= self.length() as f32 {
            self.ended = true;
            return true;
        }
        false
    }

    /// Its model time: past its end a looping sequence wraps, any other holds its last frame.
    fn time(&self) -> f32 {
        let (t, n) = (self.clock_ms.max(0.0), self.length() as f32);
        self.window.0 as f32 + if self.loops && n > 0.0 && t > n { t % n } else { t.min(n) }
    }
}

/// The sequence speed that stretches `id` over `ms` (`len / birthDuration`, `FUN_14061fdb0`).
fn speed_over(fx: &FxModel, id: u16, ms: f32) -> f32 {
    let len = fx.window(id).map_or(0, |(a, b)| b - a) as f32;
    if ms > 1e-5 && len > 0.0 { len / ms } else { 1.0 }
}

/// One of a missile's models playing.
struct Part {
    path: Arc<str>,
    fx: Arc<FxModel>,
    sims: FxSims,
    seq: Seq,
    /// A sequence over it and its weight (the trajectory anchor's `Default_WalkBackwards`).
    over: Option<(Seq, f32)>,
    tint: [f32; 4],
    world: Mat4,
    skin: Vec<Mat4>,
    /// Its bones posed as last advanced, for its points.
    bones: Vec<Mat4>,
    /// The geoset keys turned on, besides those on by themselves, and whether [`missile::FLYING_KEYS`] are
    /// (`None`: left as the model has them).
    keys: Arc<[u16]>,
    flying: Option<bool>,
    /// Stopped: no more spawns, its mesh no longer drawn (`FUN_14061a140`).
    stopped: bool,
    /// [`Launch::outline`].
    outline: Option<[f32; 3]>,
    /// How far its model's global sequences are ([`FxModel::layers`]).
    global_ms: f32,
}

impl Part {
    fn new((path, fx): (Arc<str>, Arc<FxModel>), seq: Seq, seed: u64, tint: [f32; 4]) -> Part {
        let sims = fx.sims(seed);
        Part {
            path, fx, sims, seq, over: None, tint, world: Mat4::IDENTITY, skin: Vec::new(), bones: Vec::new(),
            keys: [].into(), flying: None, stopped: false, outline: None,
            global_ms: global_start(seed),
        }
    }

    fn has(&self, id: u16) -> bool {
        self.fx.window(id).is_some()
    }

    fn play(&mut self, id: u16) {
        self.seq = Seq::new(&self.fx, id, 1.0);
    }

    fn layers(&self) -> Layers {
        let mut layers = vec![(self.seq.time(), 1.0)];
        if let Some((s, w)) = &self.over {
            layers.push((s.time(), *w));
        }
        self.fx.layers(layers, self.global_ms)
    }

    /// Advance its sequences by `dt_ms` and pose its bones; whether its sequence's end came now.
    fn step(&mut self, dt_ms: f32) -> bool {
        self.global_ms += dt_ms;
        let ended = self.seq.advance(dt_ms);
        if let Some((s, _)) = &mut self.over {
            s.advance(dt_ms);
        }
        self.bones = self.fx.bones(&self.layers());
        ended
    }

    /// Its point `id` in the world, where it was last placed.
    fn point(&self, id: u16) -> Option<Mat4> {
        Some(self.world * self.fx.point(&self.bones, id)?)
    }

    /// Run its emitters by `dt_ms` with the model at `world`.
    fn place(&mut self, dt_ms: f32, world: Mat4, view: Option<View>) {
        self.place_held(dt_ms, world, &[], view);
    }

    /// [`Part::place`] with the bones `held` where that says.
    fn place_held(&mut self, dt_ms: f32, world: Mat4, held: &[(u16, Mat4)], view: Option<View>) {
        self.world = world;
        let layers = self.layers();
        self.skin = self.fx.advance_held(&mut self.sims, dt_ms, &layers, world, held, view);
    }

    /// Spawn no more.
    fn quiet(&mut self) {
        for (_, sim) in &mut self.sims {
            sim.stop();
        }
    }

    fn stop(&mut self) {
        self.stopped = true;
        self.quiet();
    }

    /// Stopped and its last particle gone.
    fn finished(&self) -> bool {
        self.stopped && self.fx.is_over(&self.sims)
    }

    /// Whether geoset key `key`, `on` by itself or not, is on (the instance's `+0x410` bits, vtable `+0x2d8`).
    fn shows(&self, key: u16, on: bool) -> bool {
        match self.flying {
            Some(flying) if missile::FLYING_KEYS.contains(&key) => flying,
            _ => on || self.keys.contains(&key),
        }
    }

    fn draw(&self, id: u64, particles: &mut Vec<FxDraw>, meshes: &mut Vec<EffectMeshDraw>) {
        let layers = self.layers();
        particles.extend(self.fx.draws(&self.sims, &layers, self.tint));
        if self.stopped || !self.fx.has_body() || self.skin.is_empty() {
            return;
        }
        let model = self.fx.model();
        let mut states = self.fx.submesh_states(&layers, self.tint, self.fx.own_root(&layers));
        for (state, s) in states.iter_mut().zip(&model.submeshes) {
            let key = model.geoset_key(s.geoset_id);
            if key.is_some_and(|k| !self.shows(k, model.geoset_default_on(s.geoset_id))) {
                *state = None;
            }
        }
        meshes.push(EffectMeshDraw {
            outline: self.outline,
            id, path: self.path.clone(), fx: self.fx.clone(), world: self.world, skin: self.skin.clone(), states,
            skins: self.fx.skin_values(&layers),
            lights: self.fx.lights(&layers, StateValue::DEFAULT, self.world, &self.skin),
        });
    }
}

/// Where a missile is (`+0x2a0`, and before and after).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Before its delay is up and its models are loaded.
    Waiting,
    /// Over its birth anchor.
    Birth,
    /// In flight, or for a revolver on its ring.
    Flight,
    /// Arrived, over its death anchor or held at its aim.
    Arrived,
    /// Its models stopped, waiting for their particles to go.
    Dying,
}

/// A revolver's place on its ring this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RingPlace {
    /// How far the ring has turned, and where on it the revolver goes, radians.
    turned: f32,
    to: f32,
    scale: f32,
}

/// What a missile reads each frame.
struct Frame<'a, U> {
    units: &'a U,
    loader: &'a FxLoader,
    /// Where the revolvers are.
    revolvers: &'a HashMap<u64, Vec3>,
    ring: RingPlace,
}

/// The model shown on a revolver's unit where one of its missiles ended (`FUN_140623670`).
struct Impact {
    id: u64,
    waited_ms: f32,
    part: Option<Part>,
}

struct Missile {
    id: u64,
    outline: Option<[f32; 3]>,
    /// The cast it is linked to, until the cast ends.
    cast: Option<u32>,
    row: Arc<MissileRow>,
    from: Anchor,
    to: Anchor,
    seed: u64,
    /// The held item's model its projectile is (`itemSlotIdObj`), once asked for, and its geoset keys.
    object: Option<(Arc<str>, Arc<[u16]>)>,
    /// What is left of its `duration` (`FUN_140623150`).
    timer_ms: Option<f32>,
    /// What is left of the flight of one the server times, s (type 0, `+0x254`).
    left_s: Option<f32>,
    /// Its sounds started, and its loop stopped.
    voiced: bool,
    silenced: bool,
    /// What its sounds ask for, until [`SpellMissiles::tick`] takes it.
    sounds: Vec<UnitSoundCommand>,
    wait_ms: f32,
    waited_ms: f32,
    phase: Phase,
    /// Its cast ended it, or a revolver's time is up: it plays its last sequences (`+0x2ac`).
    ending: bool,
    /// To be let go at once, whatever its models still have (`+0x2bc`).
    gone: bool,
    projectile: Option<Part>,
    fx: Option<Part>,
    birth: Option<Part>,
    death: Option<Part>,
    trajectory: Option<Part>,
    beam: Option<Part>,
    /// Where the beam's source and target are (`+0x190`, `+0x1a0`).
    ends: [Mat4; 2],
    /// Where it was launched from (`+0x310`) and where that is now (`+0x150`), its target (`+0x160`) and the point it
    /// flies to (`+0x170`).
    launched_at: Vec3,
    origin: Vec3,
    target: Vec3,
    aim: Vec3,
    /// Flag 0x400's direction (`+0x1e0`).
    along: Vec3,
    /// Where it is (`+0x1b0`) and where it was drawn the two frames before (`+0x1c0`, `+0x1d0`).
    pos: Vec3,
    drawn_at: [Vec3; 2],
    /// How high the arc lifted it then (`+0x224`, `+0x220`).
    lifts: [f32; 2],
    /// Seconds in flight (`+0x250`).
    t: f32,
    speed: f32,
    acceleration: f32,
    /// The arc's peak (`+0x22c`) and the flight's time to the target, for its shape.
    peak: f32,
    flight_s: f32,
    scale: f32,
    per_metre: f32,
    birth_angle: f32,
    death_angle: f32,
    /// The death anchor's turn (`+0x280`), and the flight's direction it was last turned with (`+0x270`).
    death_turn: Quat,
    death_dir: Vec3,
    /// Off its trajectory anchor, near the target (`+0x2b4`).
    detached: bool,
    /// The death anchor's frame relative to the target's bone, when it rides it (`deathAnchorSpace` 1).
    on_bone: Option<Mat4>,
    /// The projectile's frame relative to the anchor point it rides once arrived.
    riding: Option<Mat4>,
    /// A revolver's angle among the others on its ring (`+0x5cc`), and whether it is on it.
    ring_angle: f32,
    on_ring: bool,
    /// The time to a revolver's next missile, ms, and whether one is due.
    nested_ms: Option<f32>,
    nests: bool,
    impacts: Vec<Impact>,
    /// The revolver that launched it.
    parent: Option<u64>,
}

/// A ring of revolvers round a unit, and which are on it, the newest first (`FUN_14046bfe0`).
struct RingOf {
    ring: Ring,
    revolvers: Vec<u64>,
}

/// The missiles in flight.
pub struct SpellMissiles {
    loader: FxLoader,
    missiles: Vec<Missile>,
    launched: u64,
    /// By the unit gone round and the `MissileRevolverTrack` id.
    rings: HashMap<(u32, u32), RingOf>,
    /// The emitters of the missiles that are gone, where they were last heard from and how long they stay, ms.
    lingering: Vec<(u32, Vec3, f32)>,
    sounds: Vec<UnitSoundCommand>,
}

impl SpellMissiles {
    pub fn new(fs: Arc<FileSystem>) -> SpellMissiles {
        SpellMissiles::with_loader(FxLoader::new(fs, "spell-missiles"))
    }

    fn with_loader(loader: FxLoader) -> SpellMissiles {
        let (missiles, rings) = (Vec::new(), HashMap::new());
        SpellMissiles { loader, missiles, launched: 0, rings, lingering: Vec::new(), sounds: Vec::new() }
    }

    /// Forget every missile (a world change); the models stay loaded.
    pub fn clear(&mut self) {
        self.rings.clear();
        let voiced = self.missiles.drain(..).filter(|m| m.voiced).map(|m| m.emitter());
        let gone = voiced.chain(self.lingering.drain(..).map(|(id, ..)| id));
        self.sounds.extend(gone.map(|missile| UnitSoundCommand::MissileGone { missile }));
    }

    /// What the missiles' sounds ask of the sound system since the last call.
    pub fn take_sounds(&mut self) -> Vec<UnitSoundCommand> {
        std::mem::take(&mut self.sounds)
    }

    /// Where each missile's emitter is, heard from `ear` (`FUN_14061b900`): where the missile's model is, or with only
    /// a beam, the point of the beam nearest the listener.
    pub fn sound_places(&self, ear: Vec3) -> Vec<(u32, [f32; 3])> {
        let flying = self.missiles.iter().filter(|m| m.voiced).map(|m| (m.emitter(), m.heard_from(ear).to_array()));
        flying.chain(self.lingering.iter().map(|&(id, at, _)| (id, at.to_array()))).collect()
    }

    /// Take what the casts did; `event_ms` is when a caster's animation event falls, ms.
    pub fn apply(&mut self, commands: Vec<MissileCommand>, event_ms: impl Fn(&EventDelay, u16) -> Option<f32>) {
        for command in commands {
            match command {
                MissileCommand::Launch(launch) => {
                    let event_ms = launch.event.as_ref().and_then(|e| event_ms(e, launch.seed)).unwrap_or(0.0);
                    self.launch(launch, event_ms, None);
                }
                MissileCommand::End { reason: SPELL_MAX_CHANNEL, .. } => {}
                MissileCommand::End { cast, reason } => {
                    for m in self.missiles.iter_mut().filter(|m| m.cast == Some(cast)) {
                        m.cast = None;
                        if m.row.ends_with_cast() || reason == CASTER_MOVEMENT {
                            m.end();
                        }
                    }
                }
            }
        }
    }

    fn launch(&mut self, launch: Launch, event_ms: f32, parent: Option<u64>) {
        let row = &launch.row;
        if !row.is_made() {
            // `FUN_14061a840` fails: not even its sounds play.
            log::debug!("missile {}: type {} with neither a model nor a beam", row.id, row.kind);
            return;
        }
        let nested = row.nested.as_ref();
        let models = [row.projectile(), row.beam_model(), Some(&row.fx), Some(&row.birth_anchor),
            Some(&row.death_anchor), Some(&row.trajectory_anchor), nested.map(|n| &n.impact)];
        for path in models.into_iter().flatten().filter(|p| !p.is_empty()) {
            self.loader.request(path);
        }
        self.launched += 1;
        let seed = (u64::from(launch.seed) << 32) ^ self.launched.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut missile = Missile::new(self.launched, launch, seed, event_ms);
        missile.parent = parent;
        self.missiles.push(missile);
    }

    /// Advance every missile by `dt` seconds with the units as `units` has them, and return their particles and
    /// meshes to draw.
    pub fn tick(&mut self, dt: f32, units: &impl FxUnits) -> (Vec<FxDraw>, Vec<EffectMeshDraw>) {
        // A held item's model is known once its unit is.
        for m in self.missiles.iter_mut().filter(|m| m.row.object.0 != 0 && m.object.is_none()) {
            let Anchor::Unit(unit) = m.from else { continue };
            m.object = units.item_model(unit, m.row.object);
            if let Some((path, _)) = &m.object {
                self.loader.request(path);
            }
        }
        self.loader.poll();
        let dt_ms = (dt * 1000.0).max(0.0);
        for r in self.rings.values_mut() {
            r.ring.step(dt.max(0.0));
        }
        let (loader, sounds, lingering, rings) = (&self.loader, &mut self.sounds, &mut self.lingering, &mut self.rings);
        lingering.retain_mut(|(missile, _, left)| {
            *left -= dt_ms;
            if *left <= 0.0 {
                sounds.push(UnitSoundCommand::MissileGone { missile: *missile });
            }
            *left > 0.0
        });
        let at = |m: &Missile| (m.id, m.projectile.as_ref().map_or(m.pos, |p| p.world.w_axis.truncate()));
        let revolvers: HashMap<u64, Vec3> = self.missiles.iter().filter(|m| m.row.kind == 3).map(at).collect();
        // The revolvers whose missiles ended this frame, and those launching one.
        let (mut hit, mut nests) = (Vec::new(), Vec::new());
        self.missiles.retain_mut(|m| {
            let key = m.ring_key();
            let ring = key.and_then(|k| rings.get(&k)).map(|r| RingPlace {
                turned: r.ring.angle(),
                to: r.ring.place(r.revolvers.iter().position(|&id| id == m.id).unwrap_or(0) as u32),
                scale: r.ring.scale(),
            });
            let ring = ring.unwrap_or(RingPlace { turned: 0.0, to: 0.0, scale: 1.0 });
            let was_alive = m.phase != Phase::Dying;
            let stays = m.tick(dt_ms, &Frame { units, loader, revolvers: &revolvers, ring }) && !m.gone;
            let alive = stays && m.phase != Phase::Dying;
            sounds.append(&mut m.sounds);
            if let Some((key, track)) = key.zip(m.row.track) {
                if alive && m.phase == Phase::Flight && !m.on_ring {
                    let of = rings.entry(key).or_insert_with(|| RingOf { ring: Ring::new(track), revolvers: Vec::new() });
                    of.ring.add();
                    of.revolvers.insert(0, m.id);
                    m.on_ring = true;
                } else if !alive && m.on_ring {
                    m.on_ring = false;
                    if let Some(of) = rings.get_mut(&key) {
                        of.ring.remove();
                        of.revolvers.retain(|&id| id != m.id);
                    }
                }
            }
            if std::mem::take(&mut m.nests) {
                nests.push(m.id);
            }
            if let Some(parent) = m.parent.filter(|_| was_alive && !alive) {
                hit.push(parent);
            }
            if !stays && m.voiced {
                m.silence();
                sounds.append(&mut m.sounds);
                // Heard last from where it was, whoever listens.
                lingering.push((m.emitter(), m.heard_from(m.pos), EMITTER_LINGER_MS));
            }
            stays
        });
        rings.retain(|_, r| !r.ring.is_empty());
        for parent in hit {
            self.launched += 1;
            let shown = |m: &&mut Missile| m.id == parent && !m.ending && m.phase == Phase::Flight;
            let has = |m: &Missile| m.row.nested.as_ref().is_some_and(|n| !n.impact.is_empty());
            if let Some(m) = self.missiles.iter_mut().find(shown).filter(|m| has(m)) {
                m.impacts.push(Impact { id: self.launched, waited_ms: 0.0, part: None });
            }
        }
        for id in nests {
            let launch = self.missiles.iter().find(|m| m.id == id).and_then(Missile::nested_launch);
            if let Some(launch) = launch {
                self.launch(launch, 0.0, Some(id));
            }
        }
        // A revolver that is over ends what it launched (`140623610`).
        let over = |m: &Missile| m.row.kind == 3 && m.phase == Phase::Dying;
        let over: Vec<u64> = self.missiles.iter().filter(|m| over(m)).map(|m| m.id).collect();
        if !over.is_empty() {
            for m in self.missiles.iter_mut().filter(|m| m.parent.is_some_and(|p| over.contains(&p))) {
                m.parent = None;
                m.end();
            }
        }
        let (mut particles, mut meshes) = (Vec::new(), Vec::new());
        for m in &self.missiles {
            for (k, part) in m.parts() {
                part.draw(ID_BASE | (m.id << 3) | k, &mut particles, &mut meshes);
            }
            for i in &m.impacts {
                if let Some(part) = &i.part {
                    part.draw(ID_BASE | (i.id << 3), &mut particles, &mut meshes);
                }
            }
        }
        (particles, meshes)
    }
}

/// A frame at `at` whose +Z runs along `back` (the client's look-at, `FUN_14061f3d0`, which its missiles call
/// with +Z pointing back the way they came, so a model's −Z leads), its +X level, or its +Y along X when `back` is
/// vertical; unturned when it is nothing.
fn look(at: Vec3, back: Vec3) -> Mat4 {
    let z = back.normalize_or_zero();
    if z == Vec3::ZERO {
        return Mat4::from_translation(at);
    }
    let level = z.x.abs() > 1e-5 || z.z.abs() > 1e-5;
    let x = if level { Vec3::Y.cross(z).normalize() } else { Vec3::X.cross(z) };
    let y = if level { z.cross(x) } else { Vec3::X };
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), at.extend(1.0))
}

impl Missile {
    fn new(id: u64, launch: Launch, seed: u64, event_ms: f32) -> Missile {
        let Launch { cast, row, from, to, flight_ms, outline, .. } = launch;
        let (scale, _) = row.scales();
        let mut rng = seed | 1;
        let mut draw = || {
            // xorshift: the client draws its angles from its own generator.
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 40) as f32 / (1u64 << 24) as f32
        };
        let (birth_angle, death_angle) = row.angles([draw(), draw()]);
        // FUN_14061a840: the timer runs from when the missile is made, unless from its start.
        let timer_ms = row.timer_ms().filter(|_| row.flags & flags::TIMER_FROM_START == 0).map(|d| d as f32);
        let along = if let Anchor::Along(a) = to { a.direction } else { Vec3::ZERO };
        Missile {
            id,
            cast: Some(cast),
            timer_ms,
            left_s: flight_ms.map(|ms| ms as f32 * 0.001),
            wait_ms: row.delay_ms as f32 + event_ms,
            row,
            from,
            to,
            seed,
            object: None,
            outline,
            voiced: false,
            silenced: false,
            sounds: Vec::new(),
            waited_ms: 0.0,
            phase: Phase::Waiting,
            ending: false,
            gone: false,
            projectile: None,
            fx: None,
            birth: None,
            death: None,
            trajectory: None,
            beam: None,
            ends: [Mat4::IDENTITY; 2],
            launched_at: Vec3::ZERO,
            origin: Vec3::ZERO,
            target: Vec3::ZERO,
            aim: Vec3::ZERO,
            along,
            pos: Vec3::ZERO,
            drawn_at: [Vec3::ZERO; 2],
            lifts: [0.0; 2],
            t: 0.0,
            speed: 0.0,
            acceleration: 0.0,
            peak: 0.0,
            flight_s: 0.0,
            scale,
            per_metre: 0.0,
            birth_angle,
            death_angle,
            death_turn: Quat::IDENTITY,
            death_dir: Vec3::ZERO,
            detached: false,
            on_bone: None,
            riding: None,
            ring_angle: 0.0,
            on_ring: false,
            nested_ms: None,
            nests: false,
            impacts: Vec::new(),
            parent: None,
        }
    }

    /// Its models playing, with their draw keys.
    fn parts(&self) -> impl Iterator<Item = (u64, &Part)> {
        [&self.projectile, &self.fx, &self.birth, &self.death, &self.trajectory, &self.beam]
            .into_iter()
            .enumerate()
            .filter_map(|(k, p)| Some((k as u64, p.as_ref()?)))
    }

    fn parts_mut(&mut self) -> impl Iterator<Item = &mut Part> {
        [&mut self.projectile, &mut self.fx, &mut self.birth, &mut self.death, &mut self.trajectory, &mut self.beam]
            .into_iter()
            .flatten()
    }

    /// Its sound emitter's number.
    fn emitter(&self) -> u32 {
        self.id as u32
    }

    /// Where its emitter is for a listener at `ear` (`FUN_14061b900`): where its model is, or with only a beam, the
    /// point of the beam, from its source to its target, nearest the listener.
    fn heard_from(&self, ear: Vec3) -> Vec3 {
        if let Some(p) = &self.projectile {
            return p.world.w_axis.truncate();
        }
        if self.row.beam_model().is_none() {
            return self.pos;
        }
        let [from, to] = self.ends.map(|m| m.w_axis.truncate());
        let along = to - from;
        let length2 = along.length_squared();
        if length2 <= f32::EPSILON { from } else { from + along * ((ear - from).dot(along) / length2).clamp(0.0, 1.0) }
    }

    /// The ring it goes round in: the unit it is round and its track.
    fn ring_key(&self) -> Option<(u32, u32)> {
        match self.to {
            Anchor::Unit(unit) if self.row.kind == 3 => Some((unit, self.row.track?.id)),
            _ => None,
        }
    }

    /// Post its loop's stop, once.
    fn silence(&mut self) {
        let sounds = self.row.sounds;
        if self.voiced && !self.silenced && sounds.loop_start != 0 && sounds.loop_stop != 0 {
            self.sounds.push(UnitSoundCommand::MissilePost { missile: self.emitter(), event: sounds.loop_stop });
        }
        self.silenced = true;
    }

    /// Die (`FUN_140622b70`): every model stops, and it goes once their particles have. Its loop's stop is posted.
    fn die(&mut self) {
        log::debug!("missile {} (row {}): dies from {:?}", self.id, self.row.id, self.phase);
        self.silence();
        self.gone |= self.phase == Phase::Waiting;
        self.phase = Phase::Dying;
        (self.timer_ms, self.nested_ms) = (None, None);
        for p in self.parts_mut() {
            p.flying = p.flying.map(|_| false);
            p.stop();
        }
        for i in &mut self.impacts {
            i.part.iter_mut().for_each(Part::stop);
        }
    }

    /// End with its cast (`FUN_140624200`): the last sequences of its models, if they have any, then its death. One
    /// with none is gone at once, but for the particles of one whose `duration` still ran.
    fn end(&mut self) {
        if self.ending || self.phase == Phase::Dying {
            return;
        }
        self.ending = true;
        if self.phase == Phase::Waiting {
            self.die();
            return;
        }
        if self.row.kind == 3 {
            self.play_death();
            return;
        }
        let mut waits = false;
        if let Some(p) = self.projectile.as_mut().filter(|p| p.has(missile::SEQ_MISSILE_DEATH_END)) {
            p.play(missile::SEQ_MISSILE_DEATH_END);
            waits = true;
        }
        waits |= self.beam_goes(BeamStep::CastEnded);
        if !waits {
            // A type 0 only when it has no projectile either.
            self.gone = self.timer_ms.is_none() && (self.row.kind != 0 || self.projectile.is_none());
            self.die();
        }
    }

    /// A revolver's end: `Default_Death`, or its death at once without one.
    fn play_death(&mut self) {
        self.ending = true;
        if !self.projectile.as_ref().is_some_and(|p| p.has(missile::SEQ_DEATH)) {
            self.die();
            return;
        }
        for p in [&mut self.projectile, &mut self.fx].into_iter().flatten().filter(|p| p.has(missile::SEQ_DEATH)) {
            p.play(missile::SEQ_DEATH);
        }
    }

    /// Its beam plays on from `step`, or is over; whether it still plays.
    fn beam_goes(&mut self, step: BeamStep) -> bool {
        let Some(beam) = &mut self.beam else { return false };
        let next = missile::beam_sequence(step, self.ending, |id| beam.has(id));
        match next {
            Some(id) => beam.play(id),
            None => self.beam = None,
        }
        next.is_some()
    }

    /// Its `duration` is over (`FUN_140623150`): a revolver plays its death, a beam alone is gone, and one with a
    /// projectile plays its last sequences while the projectile flies on.
    fn time_is_up(&mut self) {
        if self.row.kind == 3 {
            self.projectile.iter_mut().for_each(Part::quiet);
            self.play_death();
        } else if self.projectile.is_none() {
            self.die();
            self.gone = true;
        } else {
            self.beam_goes(BeamStep::Arrived);
        }
    }

    /// Where one end is: a unit's point `attachment` (on the item model of `item`), else where it stands.
    fn end_of<U: FxUnits>(f: &Frame<U>, anchor: Anchor, attachment: u16, item: (u16, u8)) -> Option<Vec3> {
        match anchor {
            Anchor::Along(a) => Some(a.point),
            Anchor::Point(p) => Some(p),
            Anchor::Revolver(id) => f.revolvers.get(&id).copied(),
            Anchor::Unit(u) => {
                let point = f.units.attachment(u, attachment, item).map(|m| m.w_axis.truncate());
                point.or_else(|| f.units.position(u))
            }
        }
    }

    /// The origin as it stands now (`FUN_140622800`); held where it was when its unit is gone.
    fn update_origin<U: FxUnits>(&mut self, f: &Frame<U>) {
        let item = (self.row.item_slot, self.row.item_side);
        self.origin = Self::end_of(f, self.from, self.row.attachment_caster, item).unwrap_or(self.origin);
    }

    /// The target as it stands now (`FUN_140621c30`): moved by its unit's reach toward or away from the origin with
    /// flags 0x80 / 0x100; held where it was when its unit is gone.
    fn update_target<U: FxUnits>(&mut self, f: &Frame<U>) {
        let Some(target) = Self::end_of(f, self.to, self.row.attachment_target, (0, 0)) else { return };
        if let Anchor::Along(_) = self.to {
            self.target = self.launched_at + self.along * (target - self.launched_at).length();
            return;
        }
        let reach = match self.to {
            Anchor::Unit(u) if self.row.flags & (flags::NEAR_SIDE | flags::FAR_SIDE) != 0 => f.units.reach(u),
            _ => 0.0,
        };
        let dir = (target - self.origin).normalize_or_zero();
        self.target = match self.row.flags {
            f if f & flags::NEAR_SIDE != 0 => target - dir * reach,
            f if f & flags::FAR_SIDE != 0 => target + dir * reach,
            _ => target,
        };
    }

    /// The projectile's own turn and size: about Z, then X, then Y (`FUN_14061a840`, missile `+0x90`).
    fn own(&self) -> Mat4 {
        let [x, y, z] = self.row.rotation.map(f32::to_radians);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.scale), Quat::from_euler(EulerRot::YXZ, y, x, z), Vec3::ZERO)
    }

    /// `false`: it is gone.
    fn tick<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) -> bool {
        if let Some(left) = &mut self.timer_ms {
            *left -= dt_ms;
            if *left <= 0.0 {
                self.timer_ms = None;
                self.time_is_up();
            }
        }
        match self.phase {
            Phase::Waiting => {
                self.wait_ms -= dt_ms;
                if self.wait_ms > 0.0 {
                    return true;
                }
                match self.start(f) {
                    Some(true) => {}
                    Some(false) => return false,
                    None => {
                        self.waited_ms += dt_ms;
                        return self.waited_ms < MAX_WAIT_MS;
                    }
                }
                self.advance(0.0, f);
            }
            Phase::Dying => {
                let [source, target] = missile::BEAM_ENDS;
                let held = [(source, self.ends[0]), (target, self.ends[1])];
                for p in self.parts_mut() {
                    let world = p.world;
                    p.step(dt_ms);
                    // Only a beam has bones to hold there.
                    p.place_held(dt_ms, world, &held, f.units.view());
                }
                self.advance_impacts(dt_ms, f);
                return !(self.parts().all(|(_, p)| p.finished()) && self.impacts.is_empty());
            }
            _ => self.advance(dt_ms, f),
        }
        true
    }

    /// Start once every model has loaded (`FUN_140622e60` -> `FUN_14061fdb0`): `None` while waiting, `Some(false)`
    /// when it cannot (nothing to show or sound).
    fn start<U: FxUnits>(&mut self, f: &Frame<U>) -> Option<bool> {
        let row = self.row.clone();
        let model = |path: &Arc<str>| -> Result<Option<(Arc<str>, Arc<FxModel>)>, ()> {
            match (path.is_empty(), f.loader.get(path)) {
                (true, _) | (false, Some(Slot::Failed) | None) => Ok(None),
                (false, Some(Slot::Ready(fx))) => Ok(Some((path.clone(), fx.clone()))),
                (false, Some(Slot::Loading)) => Err(()),
            }
        };
        let none: Arc<str> = "".into();
        let object = self.object.as_ref().map(|(path, _)| path);
        let (Ok(projectile), Ok(beam), Ok(fx), Ok(birth), Ok(death), Ok(trajectory)) = (
            model(row.projectile().or(object).unwrap_or(&none)),
            model(row.beam_model().unwrap_or(&none)),
            model(&row.fx),
            model(&row.birth_anchor),
            model(&row.death_anchor),
            model(&row.trajectory_anchor),
        ) else {
            return None;
        };
        if row.object.0 != 0 && self.object.is_none() {
            return Some(false);
        }
        if projectile.is_none() && beam.is_none() && row.sounds.is_silent() {
            return Some(false);
        }
        let item = (row.item_slot, row.item_side);
        self.origin = Self::end_of(f, self.from, row.attachment_caster, item)?;
        self.launched_at = self.origin;
        self.update_target(f);
        if matches!(self.to, Anchor::Unit(u) if f.units.position(u).is_none()) {
            return None;
        }
        if row.flags & flags::UNIT_SCALE != 0 {
            // FUN_1406008c0: times the size of the unit it comes from, and that size for none.
            let size = if let Anchor::Unit(u) = self.from { f.units.size(u) } else { 1.0 };
            let scaled = |s: f32| if s == 0.0 { size } else { s * size };
            let (scale, end_scale) = (scaled(row.scale), scaled(row.end_scale));
            self.row = Arc::new(MissileRow { scale, end_scale, ..(*row).clone() });
            self.scale = scale;
        }
        let distance = (self.target - self.origin).length();
        let (scale, end_scale) = self.row.scales();
        self.per_metre = missile::scale_per_metre(scale, end_scale, distance);
        let (speed, acceleration) = row.motion();
        self.speed = if row.flags & flags::MIN_FLIGHT_TIME != 0 { missile::floored_speed(speed, distance) } else { speed };
        self.acceleration = acceleration;

        // The birth anchor is used with a birth time, its stand and its carry point, but never by a revolver.
        let birth = birth.filter(|(_, b)| row.birth_ms > 1e-5 && b.window(missile::SEQ_STAND).is_some()
            && b.has_point(missile::ANCHOR_POINT) && row.kind != 3);
        let (seed, tint) = (self.seed, crate::spell_fx::tint(row.tint));
        let first = |fx: &FxModel, stretch: bool| {
            if row.kind == 3 {
                let id = if fx.window(missile::SEQ_BIRTH).is_some() { missile::SEQ_BIRTH } else { missile::SEQ_STAND };
                Seq::new(fx, id, 1.0)
            } else if birth.is_some() && fx.window(missile::SEQ_MISSILE_START).is_some() {
                let speed = if stretch { speed_over(fx, missile::SEQ_MISSILE_START, row.birth_ms) } else { 1.0 };
                Seq::new(fx, missile::SEQ_MISSILE_START, speed)
            } else if fx.window(missile::SEQ_MISSILE_LOOP).is_some() {
                Seq::new(fx, missile::SEQ_MISSILE_LOOP, 1.0)
            } else {
                Seq::new(fx, missile::SEQ_STAND, 1.0)
            }
        };
        self.projectile = projectile.map(|p| {
            let seq = first(&p.1, true);
            Part { flying: Some(true), outline: self.outline, ..Part::new(p, seq, seed, tint) }
        });
        if let (Some(p), Some((_, keys))) = (&mut self.projectile, &self.object) {
            p.keys = keys.clone();
        }
        self.fx = fx.map(|p| {
            let seq = first(&p.1, false);
            Part { flying: Some(true), ..Part::new(p, seq, seed ^ 1, NO_TINT) }
        });
        let anchor = |m: &(Arc<str>, Arc<FxModel>)| m.1.has_point(missile::ANCHOR_POINT);
        self.death = death.filter(|d| d.1.window(missile::SEQ_STAND).is_some() && anchor(d)).map(|d| {
            let seq = Seq::new(&d.1, missile::SEQ_STAND, 1.0);
            Part::new(d, seq, seed ^ 3, NO_TINT)
        });
        self.trajectory = trajectory.filter(anchor).map(|t| {
            let seq = Seq { loops: true, ..Seq::new(&t.1, missile::SEQ_STAND, row.trajectory_speed) };
            let over = t.1.window(missile::SEQ_WALK_BACKWARDS).is_some();
            let over = over.then(|| (Seq { loops: true, ..Seq::new(&t.1, missile::SEQ_WALK_BACKWARDS, 1.0) }, 0.0));
            Part { over, ..Part::new(t, seq, seed ^ 4, NO_TINT) }
        });
        self.beam = beam.map(|b| {
            let id = missile::beam_sequence(BeamStep::Start, false, |id| b.1.window(id).is_some());
            let seq = Seq::new(&b.1, id.unwrap_or(missile::SEQ_STAND), 1.0);
            Part::new(b, seq, seed ^ 5, crate::spell_fx::tint(row.beam_tint))
        });
        self.pos = self.origin;
        self.drawn_at = [self.origin; 2];
        self.ends = [self.origin, Self::end_of(f, self.to, row.attachment_target, (0, 0)).unwrap_or(self.target)]
            .map(Mat4::from_translation);
        if row.flags & flags::TIMER_FROM_START != 0 {
            self.timer_ms = row.timer_ms().map(|d| d as f32);
        }
        // Its birth, and its loop's start (`FUN_14061b900`, `FUN_14061a840`); they are not culled.
        self.voiced = true;
        let emitter = self.emitter();
        let posts = [row.sounds.birth, row.sounds.loop_start].into_iter().filter(|&e| e != 0);
        self.sounds.extend(posts.map(|event| UnitSoundCommand::MissilePost { missile: emitter, event }));
        match birth {
            _ if row.kind == 3 => {
                self.phase = Phase::Flight;
                self.nested_ms = row.nested.as_ref().map(|n| n.first_ms as f32);
            }
            Some(b) => {
                let speed = speed_over(&b.1, missile::SEQ_STAND, row.birth_ms);
                let seq = Seq::new(&b.1, missile::SEQ_STAND, speed);
                let mut b = Part::new(b, seq, seed ^ 2, NO_TINT);
                b.world = self.birth_frame(f);
                self.birth = Some(b);
                self.phase = Phase::Birth;
            }
            None => self.fly(f),
        }
        Some(true)
    }

    /// Where the birth anchor stands: at the origin facing the target, rolled by its angle, or with flag 0x4000 in the
    /// frame of the origin's bone at no size of its own. It stays so whatever the units do (`FUN_14061fdb0`).
    fn birth_frame<U: FxUnits>(&self, f: &Frame<U>) -> Mat4 {
        if self.row.flags & flags::BIRTH_ON_BONE != 0 {
            let item = (self.row.item_slot, self.row.item_side);
            let bone = units_point(f.units, self.from, self.row.attachment_caster, item);
            let bone = bone.unwrap_or(Mat4::from_translation(self.origin));
            let axis = |v: glam::Vec4| v.truncate().normalize_or_zero().extend(0.0);
            return Mat4::from_cols(axis(bone.x_axis), axis(bone.y_axis), axis(bone.z_axis), bone.w_axis);
        }
        look(self.origin, self.origin - self.target) * Mat4::from_rotation_z(self.birth_angle)
    }

    /// The flight starts (`FUN_140625410`), from where the missile is.
    fn fly<U: FxUnits>(&mut self, f: &Frame<U>) {
        self.phase = Phase::Flight;
        self.t = 0.0;
        self.drawn_at = [self.pos; 2];
        self.update_origin(f);
        self.update_target(f);
        self.aim = self.target;
        // FUN_140622590: the death anchor's turn, about its Z by its angle and then to face the origin.
        self.death_dir = (self.target - self.origin).normalize_or_zero();
        let facing = look(Vec3::ZERO, -self.death_dir) * Mat4::from_rotation_z(self.death_angle);
        self.death_turn = Quat::from_mat4(&facing);
        self.place_death(0.0, f.units.view());
        self.peak = (self.origin - self.aim).length() * self.row.parabola;
        self.flight_s = match self.left_s {
            Some(left) => left,
            None if self.speed > 0.0 => (self.target - self.launched_at).length() / self.speed,
            None => 0.0,
        };
        log::debug!("missile {} (row {}): flies {:.1} m, {:.2} s", self.id, self.row.id,
            (self.target - self.pos).length(), self.flight_s);
    }

    /// The death anchor at the target, turned as the flight turns, and the aim at its carry point (`FUN_140621f70`).
    /// The client starts its sequence again each time it places it, so that it stands at its first frame until the
    /// missile arrives: the sequence is the way the projectile goes on from the target, 70 m up and away for *Mind
    /// Burst*'s bird, and one that ran in flight would lead the missile after it. Once the missile is as near the target
    /// as the carry point is, the anchor stays where it is.
    fn place_death(&mut self, dt_ms: f32, view: Option<View>) {
        let near = (self.aim - self.target).length_squared();
        let Some(d) = &mut self.death else {
            self.aim = self.target;
            return;
        };
        let started = self.t > 0.0;
        if started && (self.target - self.pos).length_squared() <= near && !matches!(self.to, Anchor::Point(_)) {
            return;
        }
        let flown = self.pos - self.drawn_at[1];
        let now = if flown.length_squared() > 1e-10 { flown } else { self.target - self.origin }.normalize_or_zero();
        if started && now != Vec3::ZERO && self.death_dir != Vec3::ZERO {
            self.death_turn = (Quat::from_rotation_arc(self.death_dir, now) * self.death_turn).normalize();
            self.death_dir = now;
        }
        d.step(0.0);
        d.place(dt_ms, Mat4::from_rotation_translation(self.death_turn, self.target), view);
        if let Some(p) = d.point(missile::ANCHOR_POINT) {
            self.aim = p.w_axis.truncate();
        }
    }

    fn advance<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        let view = f.units.view();
        // One its cast ended stays where it is while it plays its end (`FUN_14061b900`).
        if self.ending && (self.row.kind == 3 || self.row.cast_bound()) {
            let held = self.projectile.as_ref().map(|p| p.world);
            self.place_projectile(dt_ms, held.unwrap_or(Mat4::from_translation(self.pos)), view);
            self.place_beam(dt_ms, view);
            self.advance_impacts(dt_ms, f);
            return;
        }
        match self.phase {
            _ if self.row.kind == 3 => self.revolve(dt_ms, f),
            Phase::Birth => self.rise(dt_ms, f),
            Phase::Flight => self.flight(dt_ms, f),
            Phase::Arrived => self.settle(dt_ms, f),
            Phase::Waiting | Phase::Dying => {}
        }
        if self.phase != Phase::Dying && self.row.beam_model().is_some() {
            self.find_ends(f);
            self.place_beam(dt_ms, view);
        }
    }

    /// Over its birth anchor.
    fn rise<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        if let Some(left) = &mut self.left_s {
            // One the server times has no more time for its birth than for the whole way.
            *left -= dt_ms / 1000.0;
            if *left <= 0.0 {
                self.die();
                return;
            }
        }
        let faces = self.row.flags & flags::BIRTH_FACES_AS_UNIT != 0;
        let facing = match self.from {
            Anchor::Unit(u) if faces => f.units.frame(u),
            _ => None,
        };
        // Flag 0x400: turned up or down as the ground it will follow goes.
        let pitch = match self.to {
            Anchor::Along(_) => Mat4::from_rotation_x(self.along.y.atan2(self.along.with_y(0.0).length())),
            _ => Mat4::IDENTITY,
        };
        let own = self.own() * pitch;
        let Some(birth) = &mut self.birth else { return };
        let frame = facing.map_or(birth.world, |unit| Mat4 { w_axis: birth.world.w_axis, ..unit });
        let ended = birth.step(dt_ms);
        birth.place(dt_ms, frame, f.units.view());
        let point = birth.point(missile::ANCHOR_POINT).unwrap_or(frame);
        self.pos = point.w_axis.truncate();
        self.place_projectile(dt_ms, point * own, f.units.view());
        if ended && self.phase == Phase::Birth {
            // FUN_1406246f0: the flight starts from the anchor's carry point, in the direction its unit faces now.
            if let Some(b) = &mut self.birth {
                b.stop();
            }
            if let Anchor::Along(a) = self.to {
                let right = f.units.frame(a.unit).map(|m| m.x_axis.truncate());
                self.along = right.map_or(self.along, |r| a.normal.cross(r).normalize_or(self.along));
            }
            self.fly(f);
        }
    }

    fn flight<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        let dt = dt_ms / 1000.0;
        let view = f.units.view();
        self.update_origin(f);
        self.update_target(f);
        self.place_death(dt_ms, view);
        let to_aim = self.aim - self.pos;
        let remaining = to_aim.length();
        let (arrived, by) = match &mut self.left_s {
            Some(left) => {
                // One the server times is there when its time is up, however the target moves.
                let now = *left;
                *left -= dt;
                (*left <= 0.0, to_aim * if now > 0.0 { dt / now } else { 1.0 })
            }
            None => {
                self.t += dt;
                let step = missile::step_length(self.speed, self.acceleration, self.t, dt);
                (to_aim.length_squared() <= step * step, to_aim.normalize_or_zero() * step)
            }
        };
        if self.left_s.is_some() {
            self.t += dt;
        }
        self.drawn_at = [self.pos, self.drawn_at[0]];
        self.pos = if arrived { self.aim } else { self.pos + by };
        let (_, end_scale) = self.row.scales();
        self.scale = missile::scale_at(self.scale, end_scale, self.per_metre, remaining);
        let own = self.own();
        let world = match &mut self.trajectory {
            Some(traj) if !self.detached => {
                // FUN_140624cc0: the anchor at the missile, facing back, its backward pose weighed by the
                // distance from either end.
                let ends = [self.origin, self.target].map(|e| (self.pos - e).length_squared());
                let (reach, flag) = (self.row.pose_blend_distance, self.row.flags);
                if let Some((_, weight)) = &mut traj.over {
                    *weight = missile::pose_weight(ends[0], ends[1], reach, flag & flags::SOFT_POSE != 0);
                }
                let back = self.drawn_at[1] - self.target;
                let back = if back.length_squared() > 1e-10 { back } else { self.origin - self.target };
                let frame = look(self.pos, back) * Mat4::from_rotation_z(self.birth_angle);
                traj.step(dt_ms);
                traj.place(dt_ms, frame, view);
                let point = traj.point(missile::ANCHOR_POINT).unwrap_or(frame);
                if flag & flags::STAY_ON_TRAJECTORY == 0 && missile::leaves_trajectory(ends[0], ends[1], reach) && !arrived {
                    self.detached = true;
                    self.pos = point.w_axis.truncate();
                }
                point * own
            }
            _ => {
                let lift = if self.peak > 0.0 { missile::arc_lift(self.t, self.flight_s, self.peak) } else { 0.0 };
                let was = self.drawn_at[1] + Vec3::Y * self.lifts[1];
                self.lifts = [lift, self.lifts[0]];
                let at = self.pos + Vec3::Y * lift;
                // From two frames before, with an arc or the server's time; else straight at the aim.
                let trails = self.peak > 0.0 || self.left_s.is_some();
                let back = if trails { was - at } else { self.pos - self.aim };
                let back = if back.length_squared() > 1e-10 { back } else { self.origin - self.aim };
                look(at, back) * own
            }
        };
        self.place_projectile(dt_ms, world, view);
        if arrived {
            self.arrive(f);
        }
    }

    /// Arrived: over its death anchor, or held at its aim.
    fn settle<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        let view = f.units.view();
        // The death anchor rides the target's bone (deathAnchorSpace 1) or holds where it was.
        let bone = units_point(f.units, self.to, self.row.attachment_target, (0, 0));
        let frame = match (self.on_bone, bone) {
            (Some(local), Some(bone)) => Some(bone * local),
            (Some(_), None) => {
                // The bone is lost: the missile dies (FUN_14061b900, phase 2).
                self.die();
                return;
            }
            _ => None,
        };
        let mut point = None;
        if let Some(d) = &mut self.death {
            let world = frame.unwrap_or(d.world);
            let ended = d.step(dt_ms);
            let die = ended && !self.projectile.as_ref().is_some_and(|p| p.has(missile::SEQ_MISSILE_DEATH_END));
            if die {
                // Its models stop where they were: the anchor's sequence loops (`Esper_Finisher_2.m3`'s does),
                // so past its end it stands at its start, and the projectile's particles would streak back
                // the whole way to the target.
                self.die();
                return;
            }
            d.place(dt_ms, world, view);
            point = d.point(missile::ANCHOR_POINT);
        } else {
            self.update_origin(f);
            self.update_target(f);
        }
        if let Some(p) = point {
            self.pos = p.w_axis.truncate();
        }
        let held = self.projectile.as_ref().map_or(Mat4::from_translation(self.pos), |p| p.world);
        let world = match (point, self.riding) {
            (Some(p), Some(local)) => p * local,
            _ => held,
        };
        self.place_projectile(dt_ms, world, view);
    }

    /// Place the projectile and its fx model at `world` and run them by `dt_ms`, on to their next sequences.
    fn place_projectile(&mut self, dt_ms: f32, world: Mat4, view: Option<View>) {
        let mut die = false;
        if let Some(p) = &mut self.projectile {
            if p.step(dt_ms) {
                die = next_sequence(p, &self.row, self.ending);
            }
            p.place(dt_ms, world, view);
        }
        if let Some(fx) = &mut self.fx {
            // It rides point 21 of the anchor that carries the missile, else the projectile's point 44 (`FUN_14061fdb0`).
            let anchor = match self.phase {
                Phase::Birth => self.birth.as_ref(),
                Phase::Flight if !self.detached => self.trajectory.as_ref(),
                Phase::Arrived if self.on_bone.is_none() => self.death.as_ref(),
                _ => None,
            };
            let carried = anchor.and_then(|a| a.point(missile::ANCHOR_FX_POINT));
            let carry = carried.or_else(|| self.projectile.as_ref()?.point(missile::FX_POINT)).unwrap_or(world);
            if fx.step(dt_ms) {
                next_sequence(fx, &self.row, self.ending);
            }
            fx.place(dt_ms, carry, view);
        }
        if die {
            self.die();
        }
    }

    /// Arrival (`FUN_14061b900`): the death sequences start, and the missile settles on its death anchor, or dies
    /// at once without one unless it is cast-bound.
    fn arrive<U: FxUnits>(&mut self, f: &Frame<U>) {
        log::debug!("missile {} (row {}): arrives after {:.2} s", self.id, self.row.id, self.t);
        let cast_bound = self.row.cast_bound();
        // FUN_14061b900: flag 0x40's models show their flying parts no longer.
        let lands = self.row.flags & flags::MIN_FLIGHT_TIME != 0;
        for p in [&mut self.projectile, &mut self.fx].into_iter().flatten() {
            if lands && p.flying.is_some() {
                p.flying = Some(false);
            }
            if p.has(missile::SEQ_MISSILE_DEATH_BEGIN) {
                p.play(missile::SEQ_MISSILE_DEATH_BEGIN);
            } else if p.has(missile::SEQ_MISSILE_DEATH_LOOP) {
                p.play(missile::SEQ_MISSILE_DEATH_LOOP);
                p.seq.loops = true;
            } else if !cast_bound {
                // Nothing to play: it stops and fades (vtable +0x458).
                p.stop();
            } else if p.has(missile::SEQ_MISSILE_DEATH_END) {
                p.play(missile::SEQ_MISSILE_DEATH_END);
            }
        }
        if let Some(beam) = self.beam.as_mut().filter(|_| self.row.duration_ms != -1) {
            if lands {
                beam.flying = Some(false);
            }
            // A cast-bound beam with nothing more to play stands on.
            let plays = missile::beam_sequence(BeamStep::Arrived, self.ending, |id| beam.has(id)).is_some();
            if plays || !cast_bound {
                self.beam_goes(BeamStep::Arrived);
            }
        }
        let projectile = self.projectile.as_ref().map_or(Mat4::IDENTITY, |p| p.world);
        match &mut self.death {
            Some(d) => {
                self.phase = Phase::Arrived;
                if self.row.death_space == 1 {
                    if let Some(bone) = units_point(f.units, self.to, self.row.attachment_target, (0, 0)) {
                        self.on_bone = Some(bone.inverse() * d.world);
                    }
                }
                if self.row.sounds.death != 0 {
                    // On the emitter of the unit whose bone it rides, else on its own where it is.
                    let event = self.row.sounds.death;
                    self.sounds.push(match self.to {
                        Anchor::Unit(unit) if self.on_bone.is_some() => {
                            UnitSoundCommand::Post { unit, event, culled: false }
                        }
                        _ => UnitSoundCommand::MissilePost { missile: self.id as u32, event },
                    });
                }
                d.play(missile::SEQ_STAND);
                d.bones = d.fx.bones(&d.layers());
                let point = d.point(missile::ANCHOR_POINT).unwrap_or(d.world);
                self.riding = Some(point.inverse() * projectile);
            }
            None if cast_bound => self.phase = Phase::Arrived,
            None => self.die(),
        }
    }

    /// Where the beam's ends are now (`FUN_14061f640`): each on its unit's attachment point, on the projectile with
    /// `beamSource` / `beamTarget`, or where the unit or the point is, facing along the beam.
    fn find_ends<U: FxUnits>(&mut self, f: &Frame<U>) {
        let row = &self.row;
        // On the projectile an end is where the anchor that carries it has its carry point.
        let carrier = match self.phase {
            Phase::Birth => self.birth.as_ref(),
            Phase::Flight if !self.detached => self.trajectory.as_ref(),
            Phase::Arrived => self.death.as_ref(),
            _ => None,
        };
        let tip = carrier.and_then(|c| c.point(missile::ANCHOR_POINT)).map_or(self.pos, |m| m.w_axis.truncate());
        let anchors = [(self.from, row.attachment_caster), (self.to, row.attachment_target)];
        let mut faces = [true; 2];
        for (i, (anchor, id)) in anchors.into_iter().enumerate() {
            if row.beam_on_projectile[i] && self.projectile.is_some() {
                self.ends[i] = look(tip, self.origin - self.target);
                faces[i] = false;
                continue;
            }
            // The body's point first, then that of the held item it may name.
            let item = if i == 0 { (row.item_slot, row.item_side) } else { (0, 0) };
            let point = units_point(f.units, anchor, id, (0, 0)).or_else(|| units_point(f.units, anchor, id, item));
            if let Some(point) = point {
                self.ends[i] = point;
                faces[i] = false;
            } else if let Some(at) = Self::end_of(f, anchor, id, (0, 0)) {
                self.ends[i] = Mat4::from_translation(at);
            }
        }
        let [from, to] = self.ends.map(|m| m.w_axis.truncate());
        for (i, at) in [from, to].into_iter().enumerate().filter(|&(i, _)| faces[i]) {
            self.ends[i] = look(at, from - to);
        }
    }

    /// Run the beam by `dt_ms` between its ends. Its model stands half way, at the size of the source, whatever its
    /// own bones do (`FUN_14061f640`).
    fn place_beam(&mut self, dt_ms: f32, view: Option<View>) {
        let Some(beam) = &mut self.beam else { return };
        if beam.step(dt_ms) {
            let played = BeamStep::Played(beam.seq.id);
            // One that loops wraps by itself.
            let loops = beam.seq.loops && missile::beam_sequence(played, self.ending, |id| beam.has(id)) == Some(beam.seq.id);
            if !loops && !self.beam_goes(played) {
                self.die();
                return;
            }
        }
        let Some(beam) = &mut self.beam else { return };
        let [from, to] = self.ends;
        let middle = (from.w_axis + to.w_axis).truncate() * 0.5;
        let size = from.x_axis.truncate().length();
        let world = Mat4::from_translation(middle) * Mat4::from_scale(Vec3::splat(size));
        let [source, target] = missile::BEAM_ENDS;
        beam.place_held(dt_ms, world, &[(source, from), (target, to)], view);
    }

    /// Go round its unit (`FUN_14061b900`, type 3): at the track's distance from the unit's point, in hit radii, on the
    /// place its ring has for it.
    fn revolve<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        let track = self.row.track.unwrap_or_default();
        self.t += dt_ms / 1000.0;
        let mut radius = 0.0;
        if let Some(at) = Self::end_of(f, self.to, track.attachment, (0, 0)) {
            self.target = at;
        }
        if let Anchor::Unit(u) = self.to {
            if f.units.position(u).is_none() {
                self.die();
                return;
            }
            let size = f.units.size(u);
            radius = track.radius * if size > 0.0 { f.units.reach(u) / size } else { f.units.reach(u) };
        }
        self.ring_angle = missile::ring_turn(self.ring_angle, f.ring.to, dt_ms / 1000.0);
        let angle = f.ring.turned + self.ring_angle;
        let world = Mat4::from_translation(self.target) * Mat4::from_rotation_y(angle)
            * Mat4::from_translation(Vec3::Z * radius) * Mat4::from_scale(Vec3::splat(f.ring.scale)) * self.own();
        self.pos = world.w_axis.truncate();
        self.place_projectile(dt_ms, world, f.units.view());
        if let Some(left) = self.nested_ms.as_mut().filter(|_| self.phase == Phase::Flight) {
            *left -= dt_ms;
            if *left <= 0.0 {
                *left = self.row.nested.as_ref().map_or(0.0, |n| n.every_ms as f32);
                self.nests = true;
            }
        }
        self.advance_impacts(dt_ms, f);
    }

    /// The missile a revolver launches at the unit it goes round (`FUN_140623d40`).
    fn nested_launch(&self) -> Option<Launch> {
        let row = self.row.nested.as_ref()?.row.clone();
        let (cast, seed) = (self.cast.unwrap_or(0), (self.seed >> 32) as u16);
        Some(Launch { cast, row, from: Anchor::Revolver(self.id), to: self.to, event: None, flight_ms: None, seed, outline: None })
    }

    /// Show the impacts of what it launched, at the point the nested missiles fly to, turned as it stands on its ring
    /// (`FUN_140623670`): each its model's stand, once.
    fn advance_impacts<U: FxUnits>(&mut self, dt_ms: f32, f: &Frame<U>) {
        if self.impacts.is_empty() {
            return;
        }
        let Some(nested) = self.row.nested.clone() else { return };
        let at = Self::end_of(f, self.to, nested.row.attachment_target, (0, 0)).unwrap_or(self.target);
        let world = Mat4::from_translation(at) * Mat4::from_rotation_y(f.ring.turned + self.ring_angle);
        let dying = self.phase == Phase::Dying;
        self.impacts.retain_mut(|i| {
            if i.part.is_none() {
                let Some(Slot::Ready(fx)) = f.loader.get(&nested.impact) else {
                    i.waited_ms += dt_ms;
                    return !dying && i.waited_ms < MAX_WAIT_MS;
                };
                let seq = Seq { loops: false, ..Seq::new(fx, missile::SEQ_STAND, 1.0) };
                i.part = Some(Part::new((nested.impact.clone(), fx.clone()), seq, i.id, NO_TINT));
            }
            let Some(part) = &mut i.part else { return false };
            if part.step(dt_ms) {
                part.stop();
            }
            part.place(dt_ms, world, f.units.view());
            !part.finished()
        });
    }
}

/// `p`, the projectile or the fx model of a missile of `row`, has come to its sequence's end: it goes on to the next
/// (`FUN_140622cd0`, `FUN_1406248a0`, for a revolver `FUN_140623460`). `true` when that ends a projectile's missile.
fn next_sequence(p: &mut Part, row: &MissileRow, ending: bool) -> bool {
    match p.seq.id {
        missile::SEQ_MISSILE_DEATH_BEGIN if row.cast_bound() && p.has(missile::SEQ_MISSILE_DEATH_LOOP) => {
            p.play(missile::SEQ_MISSILE_DEATH_LOOP);
            p.seq.loops = true;
        }
        missile::SEQ_MISSILE_DEATH_BEGIN if p.has(missile::SEQ_MISSILE_DEATH_END) => p.play(missile::SEQ_MISSILE_DEATH_END),
        missile::SEQ_MISSILE_DEATH_BEGIN | missile::SEQ_MISSILE_DEATH_END | missile::SEQ_DEATH => return true,
        missile::SEQ_MISSILE_DEATH_LOOP => {}
        _ if ending => {}
        missile::SEQ_BIRTH => p.play(missile::SEQ_STAND),
        id if row.kind != 3 && id != missile::SEQ_MISSILE_LOOP && p.has(missile::SEQ_MISSILE_LOOP) => {
            p.play(missile::SEQ_MISSILE_LOOP);
        }
        // Again and again: one that loops wraps by itself.
        id if !p.seq.loops => p.play(id),
        _ => {}
    }
    false
}

/// A unit's point `id` in the world, on the model it holds with `item`; `None` for a point or a unit not drawn.
fn units_point(units: &impl FxUnits, anchor: Anchor, id: u16, item: (u16, u8)) -> Option<Mat4> {
    match anchor {
        Anchor::Unit(u) => units.attachment(u, id, item),
        Anchor::Along(_) | Anchor::Point(_) | Anchor::Revolver(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_points_z_back() {
        let m = look(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0));
        assert!((m.z_axis.truncate() - Vec3::Z).length() < 1e-6);
        assert!((m.x_axis.truncate() - Vec3::X).length() < 1e-6);
        assert_eq!(m.w_axis.truncate(), Vec3::new(1.0, 2.0, 3.0));
        // Straight down: +Y along X, and still a turn.
        let m = look(Vec3::ZERO, Vec3::NEG_Y);
        assert_eq!((m.z_axis.truncate(), m.y_axis.truncate()), (Vec3::NEG_Y, Vec3::X));
        assert!((m.determinant() - 1.0).abs() < 1e-6);
        assert_eq!(look(Vec3::ZERO, Vec3::ZERO), Mat4::IDENTITY);
    }

    /// Units 1 and 2, 20 m apart, neither drawn.
    struct Two;

    impl FxUnits for Two {
        fn attachment(&self, _: u32, _: u16, _: (u16, u8)) -> Option<Mat4> {
            None
        }
        fn position(&self, unit: u32) -> Option<Vec3> {
            [None, Some(Vec3::ZERO), Some(Vec3::new(20.0, 0.0, 0.0))].get(unit as usize).copied().flatten()
        }
        fn reach(&self, _: u32) -> f32 {
            0.0
        }
        fn mesh(&self, _: u32) -> Option<crate::spell_fx::UnitMesh> {
            None
        }
        fn state(&self, _: u32, _: u16, _: (u16, u8)) -> Option<StateValue> {
            None
        }
    }

    fn launch(row: MissileRow) -> MissileCommand {
        MissileCommand::Launch(Launch { outline: None,
            cast: 5, row: Arc::new(row), from: Anchor::Unit(1), to: Anchor::Unit(2), event: None, flight_ms: None, seed: 0,
        })
    }

    fn end(cast: u32) -> MissileCommand {
        MissileCommand::End { cast, reason: 8 }
    }

    /// A missile of `row` launched by cast 5 from unit 1 to unit 2.
    fn launched(row: MissileRow) -> SpellMissiles {
        let mut m = SpellMissiles::with_loader(FxLoader::idle());
        m.apply(vec![launch(row)], |_, _| None);
        m
    }

    fn sounds_after(m: &mut SpellMissiles, dt: f32) -> Vec<UnitSoundCommand> {
        m.tick(dt, &Two);
        m.take_sounds()
    }

    fn post(event: u32) -> UnitSoundCommand {
        UnitSoundCommand::MissilePost { missile: 1, event }
    }

    #[test]
    fn a_bolt_sounds_as_it_leaves_flies_and_hits() {
        use missile::MissileSounds;
        // Its model does not load: it is not drawn, and flown for its sounds.
        let sounds = MissileSounds { birth: 11, loop_start: 12, loop_stop: 13, death: 14 };
        let row = MissileRow { kind: 2, model: "bolt.m3".into(), delay_ms: 100, speed: 20.0, sounds, ..MissileRow::default() };
        let mut m = launched(row.clone());
        assert!(sounds_after(&mut m, 0.099).is_empty(), "not before its delay");
        assert!(m.sound_places(Vec3::ZERO).is_empty());
        assert_eq!(sounds_after(&mut m, 0.002), [post(11), post(12)]);
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [0.0; 3])]);
        assert!(sounds_after(&mut m, 0.5).is_empty());
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [10.0, 0.0, 0.0])], "half way after half its flight");
        // 20 m at 20 m/s: it hits the target after a second, and its loop stops. Its death sounds only over an anchor.
        assert_eq!(sounds_after(&mut m, 0.5), [post(13)]);
        // Its emitter stays where it ended for what it still plays.
        assert!(sounds_after(&mut m, 0.0).is_empty());
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [20.0, 0.0, 0.0])]);
        assert_eq!(sounds_after(&mut m, EMITTER_LINGER_MS / 1000.0), [UnitSoundCommand::MissileGone { missile: 1 }]);
        assert!(m.sound_places(Vec3::ZERO).is_empty());

        let mut m = launched(MissileRow { delay_ms: 0, death_anchor: "exit.m3".into(), ..row });
        m.loader.insert("exit.m3", model(false));
        assert_eq!(sounds_after(&mut m, 0.0), [post(11), post(12)]);
        assert_eq!(sounds_after(&mut m, 1.1), [post(14)]);
    }

    /// A model whose point 67 stands at its origin in `Default_Stand` (0..1000 ms, looping), and with `leaves` has gone
    /// 80 m up and on by the sequence's end.
    fn model(leaves: bool) -> FxModel {
        use openstar_vfs::m3::{Animation, Attachment, Bone, Model};
        let mut bytes = vec![0u8; 0x630];
        bytes[..8].copy_from_slice(&[b'L', b'D', b'O', b'M', 100, 0, 0, 0]);
        let mut model = Model::parse(&bytes).unwrap();
        let end = if leaves { [0.0, 20.0, -80.0] } else { [0.0; 3] };
        Arc::make_mut(&mut model.bones).push(Bone {
            id: u16::MAX, name_hash: 0, parent: None, flags: 0, render_state: u16::MAX, scale: Vec::new(),
            scale_divisor: Vec::new(), translation: vec![(0, [0.0; 3]), (1000, end)], rotation: Vec::new(),
            bind: Mat4::IDENTITY.to_cols_array(), inverse_bind: Mat4::IDENTITY.to_cols_array(), bind_position: [0.0; 3],
        });
        model.attachments.push(Attachment { id: missile::ANCHOR_POINT, bone: 0 });
        model.animations.push(Animation {
            sequence_id: missile::SEQ_STAND, flags: 1, ground_align: 0, region: 0, weight: 0, blend_ms: 0, start_ms: 0,
            end_ms: 1000, ground_speed: 0.0, hours: (0, 0),
        });
        FxModel::bare(model)
    }

    /// As *Mind Burst*'s birds: 20 m at 40 m/s to a death anchor whose sequence carries them on.
    #[test]
    fn a_death_anchor_waits_for_the_missile_to_arrive() {
        let row = MissileRow {
            kind: 2, model: "bird.m3".into(), death_anchor: "exit.m3".into(), speed: 40.0, scale: 1.0, end_scale: 1.0,
            ..MissileRow::default()
        };
        let mut m = launched(row);
        m.loader.insert("bird.m3", model(false));
        m.loader.insert("exit.m3", model(true));
        m.tick(0.0, &Two);
        let tip = |m: &SpellMissiles| m.missiles[0].projectile.as_ref().unwrap().world.w_axis.truncate();
        for step in 1..=5 {
            m.tick(0.08, &Two);
            assert_eq!(m.missiles[0].phase, Phase::Flight);
            // Straight to the target, though the anchor's own path leaves it.
            assert!((tip(&m) - Vec3::new(3.2 * step as f32, 0.0, 0.0)).length() < 1e-3, "{}", tip(&m));
        }
        m.tick(0.2, &Two);
        assert_eq!(m.missiles[0].phase, Phase::Arrived);
        assert!((tip(&m) - Vec3::new(20.0, 0.0, 0.0)).length() < 1e-3);
        // From there it goes on along the anchor's path, ahead and up, and is gone at its end.
        m.tick(0.5, &Two);
        assert!((tip(&m) - Vec3::new(60.0, 10.0, 0.0)).length() < 1e-2, "{}", tip(&m));
        // A part of a millisecond moves it too.
        m.tick(0.0005, &Two);
        assert!((tip(&m) - Vec3::new(60.04, 10.01, 0.0)).length() < 1e-3, "{}", tip(&m));
        // The anchor's sequence loops: past its end the missile stops where it was, not back at the target.
        m.tick(0.6, &Two);
        assert!((tip(&m) - Vec3::new(60.04, 10.01, 0.0)).length() < 1e-3, "{}", tip(&m));
        m.tick(0.0, &Two);
        assert!(m.missiles.is_empty());
    }

    #[test]
    fn a_beam_is_heard_nearest_the_listener_until_its_cast_ends() {
        use missile::MissileSounds;
        let sounds = MissileSounds { loop_start: 12, loop_stop: 13, ..MissileSounds::default() };
        let mut m = launched(MissileRow { kind: 1, model: "beam.m3".into(), sounds, ..MissileRow::default() });
        assert_eq!(sounds_after(&mut m, 0.0), [post(12)]);
        // It is between its units from the start: a listener beside its middle hears it there, and still once its tip,
        // which gains 5 m/s a second, has made the 20 m.
        let ear = Vec3::new(10.0, 1.0, 5.0);
        assert_eq!(m.sound_places(ear), [(1, [10.0, 0.0, 0.0])]);
        for _ in 0..40 {
            assert!(sounds_after(&mut m, 0.1).is_empty());
        }
        assert_eq!(m.sound_places(ear), [(1, [10.0, 0.0, 0.0])]);
        m.apply(vec![end(4)], |_, _| None);
        assert!(sounds_after(&mut m, 0.0).is_empty(), "another cast");
        m.apply(vec![MissileCommand::End { cast: 5, reason: SPELL_MAX_CHANNEL }], |_, _| None);
        assert!(sounds_after(&mut m, 0.0).is_empty(), "for a reason that leaves it be");
        m.apply(vec![end(5)], |_, _| None);
        assert_eq!(sounds_after(&mut m, 0.0), [post(13)]);
    }

    #[test]
    fn a_beams_time_ends_it() {
        use missile::MissileSounds;
        let sounds = MissileSounds { loop_start: 12, loop_stop: 13, ..MissileSounds::default() };
        let row = MissileRow { kind: 2, beam: "beam.m3".into(), duration_ms: 1500, sounds, ..MissileRow::default() };
        let mut m = launched(row);
        assert_eq!(sounds_after(&mut m, 0.0), [post(12)]);
        assert!(sounds_after(&mut m, 1.4).is_empty());
        assert_eq!(sounds_after(&mut m, 0.2), [post(13)]);
        // One with neither a model nor a beam is not made, whatever it would sound like, and one with nothing loaded
        // and no sound is not kept.
        assert!(launched(MissileRow { kind: 2, sounds, ..MissileRow::default() }).missiles.is_empty());
        let mut m = launched(MissileRow { kind: 1, model: "beam.m3".into(), ..MissileRow::default() });
        assert!(sounds_after(&mut m, 0.0).is_empty() && m.missiles.is_empty());
    }

    /// A model that plays `sequences`, each of 1 s: the ones after one another on the timeline.
    fn playing(sequences: &[u16]) -> FxModel {
        let mut m = model(false).model().clone();
        m.animations = sequences.iter().enumerate().map(|(i, &sequence_id)| openstar_vfs::m3::Animation {
            sequence_id, start_ms: i as u32 * 1000, end_ms: i as u32 * 1000 + 1000, ..Default::default()
        }).collect();
        FxModel::bare(m)
    }

    fn beam(m: &SpellMissiles) -> Option<u16> {
        m.missiles.first()?.beam.as_ref().map(|b| b.seq.id)
    }

    #[test]
    fn a_beam_stands_between_its_units_until_its_cast_ends() {
        let mut m = launched(MissileRow { kind: 1, model: "beam.m3".into(), duration_ms: -1, ..MissileRow::default() });
        m.loader.insert("beam.m3", playing(&[150, 2018]));
        m.tick(0.0, &Two);
        assert_eq!(beam(&m), Some(150));
        let ends = |m: &SpellMissiles| m.missiles[0].ends.map(|e| e.w_axis.truncate());
        assert_eq!(ends(&m), [Vec3::ZERO, Vec3::new(20.0, 0.0, 0.0)]);
        // Both face along it, away from the target, and the model stands half way.
        assert!(m.missiles[0].ends.iter().all(|e| (e.z_axis.truncate() - Vec3::NEG_X).length() < 1e-6));
        assert_eq!(m.missiles[0].beam.as_ref().unwrap().world.w_axis.truncate(), Vec3::new(10.0, 0.0, 0.0));
        for _ in 0..60 {
            m.tick(0.1, &Two);
        }
        assert_eq!(beam(&m), Some(150), "its stand goes on, whatever its length");
        m.apply(vec![end(5)], |_, _| None);
        assert_eq!(beam(&m), Some(2018));
        m.tick(0.5, &Two);
        assert_eq!(beam(&m), Some(2018));
        m.tick(0.6, &Two);
        m.tick(0.0, &Two);
        assert!(m.missiles.is_empty());
    }

    #[test]
    fn a_beam_may_end_on_the_projectile() {
        let row = MissileRow {
            kind: 2, model: "hook.m3".into(), beam: "chain.m3".into(), beam_on_projectile: [false, true], speed: 20.0,
            ..MissileRow::default()
        };
        let mut m = launched(row);
        m.loader.insert("hook.m3", model(false));
        m.loader.insert("chain.m3", model(false));
        m.tick(0.0, &Two);
        m.tick(0.25, &Two);
        let ends = m.missiles[0].ends.map(|e| e.w_axis.truncate());
        assert!((ends[1] - Vec3::new(5.0, 0.0, 0.0)).length() < 1e-4 && ends[0] == Vec3::ZERO, "{ends:?}");
        // It dies as it arrives, its beam with it.
        m.tick(0.8, &Two);
        m.tick(0.0, &Two);
        assert!(m.missiles.is_empty());
    }

    #[test]
    fn one_the_server_times_arrives_when_it_says() {
        let row = MissileRow { model: "shot.m3".into(), speed: 1.0, ..MissileRow::default() };
        let mut m = SpellMissiles::with_loader(FxLoader::idle());
        let MissileCommand::Launch(launch) = launch(row) else { unreachable!() };
        m.apply(vec![MissileCommand::Launch(Launch { flight_ms: Some(400), ..launch })], |_, _| None);
        m.loader.insert("shot.m3", model(false));
        m.tick(0.0, &Two);
        m.tick(0.1, &Two);
        assert!((m.missiles[0].pos.x - 5.0).abs() < 1e-4);
        m.tick(0.2, &Two);
        assert!((m.missiles[0].pos.x - 15.0).abs() < 1e-4);
        m.tick(0.11, &Two);
        m.tick(0.0, &Two);
        assert!(m.missiles.is_empty());
    }

    #[test]
    fn a_projectile_plays_its_stand_again() {
        let mut m = launched(MissileRow { kind: 2, model: "bolt.m3".into(), speed: 1.0, ..MissileRow::default() });
        m.loader.insert("bolt.m3", playing(&[150]));
        for _ in 0..5 {
            m.tick(0.5, &Two);
        }
        let seq = &m.missiles[0].projectile.as_ref().unwrap().seq;
        assert!((seq.id, seq.ended) == (150, false) && seq.clock_ms < 1000.0);
    }

    #[test]
    fn revolvers_go_round_their_unit_and_shoot_at_it() {
        use missile::{Nested, Track};
        let track = Track { id: 9, radius: 2.0, speed: 0.25, speed_multiplier: 1.0, scale_multiplier: 1.0, attachment: 1 };
        let shot = MissileRow { kind: 2, model: "shot.m3".into(), speed: 1000.0, ..MissileRow::default() };
        let nested = Nested { row: Arc::new(shot), first_ms: 500, every_ms: 1000, impact: "hit.m3".into() };
        let row = MissileRow {
            kind: 3, model: "orb.m3".into(), duration_ms: 3000, track: Some(track), nested: Some(nested),
            ..MissileRow::default()
        };
        /// As [`Two`], each unit with a reach.
        struct Wide;
        impl FxUnits for Wide {
            fn attachment(&self, _: u32, _: u16, _: (u16, u8)) -> Option<Mat4> {
                None
            }
            fn position(&self, unit: u32) -> Option<Vec3> {
                Two.position(unit)
            }
            fn reach(&self, _: u32) -> f32 {
                0.5
            }
            fn mesh(&self, _: u32) -> Option<crate::spell_fx::UnitMesh> {
                None
            }
            fn state(&self, _: u32, _: u16, _: (u16, u8)) -> Option<StateValue> {
                None
            }
        }
        let mut m = launched(row.clone());
        for (path, sequences) in [("orb.m3", &[150, 165][..]), ("shot.m3", &[150]), ("hit.m3", &[150])] {
            m.loader.insert(path, playing(sequences));
        }
        let at = |m: &SpellMissiles, i: usize| m.missiles[i].pos - Vec3::new(20.0, 0.0, 0.0);
        m.tick(0.0, &Wide);
        assert!((at(&m, 0) - Vec3::Z).length() < 1e-4, "a metre behind it");
        // A second joins it and takes the first place; the other makes room, at 4 rad/s.
        m.apply(vec![launch(row)], |_, _| None);
        m.tick(0.0, &Wide);
        for _ in 0..40 {
            m.tick(0.025, &Wide);
        }
        // The ring has made a quarter turn in that second.
        assert!((at(&m, 0) + Vec3::X).length() < 1e-2 && (at(&m, 1) - Vec3::X).length() < 1e-2);
        // Each shot at its unit after half a second, which was hit at once.
        assert!(m.missiles[0].impacts.len() == 1 && m.missiles.iter().all(|x| x.row.kind == 3), "{}", m.missiles.len());
        // Their time up, they play their deaths where they are.
        for _ in 0..85 {
            m.tick(0.025, &Wide);
        }
        assert!(m.missiles.iter().all(|x| x.ending && x.projectile.as_ref().is_some_and(|p| p.seq.id == 165)));
        for _ in 0..60 {
            m.tick(0.025, &Wide);
        }
        assert!(m.missiles.is_empty() && m.rings.is_empty());
    }
}
