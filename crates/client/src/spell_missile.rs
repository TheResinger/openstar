//! The spells' missiles (`CSpellMissile`, `spec/rules/spell-visuals-and-beams.md` §6): a projectile model that
//! rises over its birth anchor, flies to its target, straight, arced or along a trajectory anchor, and ends over its
//! death anchor. [`crate::cast_anim`] says what to launch ([`MissileCommand`], the rows and routes of
//! [`openstar_rules::missile`]); the models load on a worker thread ([`FxLoader`]) and play for their particles and
//! meshes as [`crate::spell_fx`]'s do, each frame following the units' points as the scene last posed them.
//!
//! A missile has a sound emitter of its own (`spec/rules/audio.md` §8.7): its birth and loop are posted on it when
//! it starts, its death where it hits, and its loop's stop when it ends ([`SpellMissiles::take_sounds`],
//! [`SpellMissiles::sound_places`]).
//!
//! Not built (**PROVISIONAL** or not traced): beams (type 1, and the `beamPath` of a type 2, `Art\Dev\BeamScale.m3`)
//! and revolvers (type 3) are not drawn, the type-0 missiles of `0x07F4.missiles[]`, the relaunch every `frequency`
//! ms, flag 0x80's turn under the birth anchor, flag 0x2000's birth over the cast time, flag
//! 0x20000's unit scale, the model switches 61..64, and the death anchor's exact turn (§6.6: here it faces from the
//! target back to the flight's start, rolled by its angle). A missile that is not drawn but has sounds is still flown, for them: its tip
//! goes from its start to its target as a projectile would, and a beam is heard from the point between its start and
//! its tip nearest the listener (**PROVISIONAL** for a revolver, whose circling is not traced).

use std::sync::Arc;

use glam::{EulerRot, Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::missile::{self, flags, MissileRow};
use openstar_vfs::FileSystem;

use crate::particles::{FxModel, FxSims, Layer, StateValue};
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

/// One end of a missile's flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Anchor {
    /// A unit, at its attachment point (`modelAttachmentIdCaster` / `...Target`), else where it stands.
    Unit(u32),
    /// Flag 0x400's point ahead of a unit, and the direction the missile flies in: along the ground the unit
    /// stands on (`FUN_14061a840`). The missile flies from where it starts in that direction, as far as the point
    /// is from there (`FUN_140621c30`).
    Along(Vec3, Vec3),
    /// A fixed point: a telegraph's place (flag 0x1000).
    Point(Vec3),
}

/// What a cast does with its missiles.
#[derive(Debug, Clone, PartialEq)]
pub enum MissileCommand {
    Launch {
        cast: u32,
        row: Arc<MissileRow>,
        from: Anchor,
        to: Anchor,
        /// The caster's animation event that adds to the delay (`modelEventIdDelayedBy`).
        event: Option<EventDelay>,
        seed: u16,
    },
    /// The cast ended (`FUN_14053e1b0`): its missiles that end with it end, the rest fly on.
    End { cast: u32 },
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

    /// Advance by `dt_ms`; whether its end came now.
    fn advance(&mut self, dt_ms: f32) -> bool {
        self.clock_ms += dt_ms * self.speed;
        if !self.ended && self.clock_ms >= self.length() as f32 {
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
    /// Stopped: no more spawns, its mesh no longer drawn (`FUN_14061a140`).
    stopped: bool,
}

impl Part {
    fn new(fx: Arc<FxModel>, seq: Seq, seed: u64, tint: [f32; 4]) -> Part {
        let sims = fx.sims(seed);
        Part { fx, sims, seq, over: None, tint, world: Mat4::IDENTITY, skin: Vec::new(), bones: Vec::new(), stopped: false }
    }

    fn has(&self, id: u16) -> bool {
        self.fx.window(id).is_some()
    }

    fn play(&mut self, id: u16, speed: f32) {
        self.seq = Seq::new(&self.fx, id, speed);
    }

    fn layers(&self) -> Vec<Layer> {
        let mut layers = vec![(self.seq.time(), 1.0)];
        if let Some((s, w)) = &self.over {
            layers.push((s.time(), *w));
        }
        layers
    }

    /// Advance its sequences by `dt_ms` and pose its bones; whether its sequence's end came now.
    fn step(&mut self, dt_ms: f32) -> bool {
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
        self.world = world;
        let layers = self.layers();
        self.skin = self.fx.advance(&mut self.sims, dt_ms, &layers, world, None, None, view);
    }

    fn stop(&mut self) {
        self.stopped = true;
        for (_, sim) in &mut self.sims {
            sim.stop();
        }
    }

    /// Stopped and its last particle gone.
    fn finished(&self) -> bool {
        self.stopped && self.fx.is_over(&self.sims)
    }
}

/// Where a missile is (`+0x2a0`, and before and after).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Before its delay is up and its models are loaded.
    Waiting,
    /// Over its birth anchor.
    Birth,
    Flight,
    /// Arrived, over its death anchor or held at its aim.
    Arrived,
    /// Its models stopped, waiting for their particles to go.
    Dying,
}

struct Missile {
    id: u64,
    /// The cast it is linked to, until the cast ends.
    cast: Option<u32>,
    row: Arc<MissileRow>,
    /// Whether its models are drawn: a type 2 with a projectile. One that is not is flown for its sounds alone.
    drawn: bool,
    from: Anchor,
    to: Anchor,
    seed: u64,
    /// What is left of its `duration`, for one with a beam (`FUN_140623150`).
    timer_ms: Option<f32>,
    /// Its sounds started, and its loop stopped.
    voiced: bool,
    silenced: bool,
    /// What its sounds ask for, until [`SpellMissiles::tick`] takes it.
    sounds: Vec<UnitSoundCommand>,
    wait_ms: f32,
    waited_ms: f32,
    phase: Phase,
    projectile: Option<Part>,
    fx: Option<Part>,
    birth: Option<Part>,
    death: Option<Part>,
    trajectory: Option<Part>,
    /// The flight's start (`+0x150`), its target (`+0x160`) and the point it flies to (`+0x170`).
    start: Vec3,
    target: Vec3,
    aim: Vec3,
    /// Where it is (`+0x1b0`) and where it was drawn the two frames before (`+0x1c0`, `+0x1d0`).
    pos: Vec3,
    drawn_at: [Vec3; 2],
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
    /// The death anchor's frame relative to the target's bone, when it rides it (`deathAnchorSpace` 1).
    on_bone: Option<Mat4>,
    /// The projectile's frame relative to the anchor point it rides once arrived.
    riding: Option<Mat4>,
}

/// The missiles in flight.
pub struct SpellMissiles {
    loader: FxLoader,
    missiles: Vec<Missile>,
    launched: u64,
    /// The emitters of the missiles that are gone, where they were last heard from and how long they stay, ms.
    lingering: Vec<(u32, Vec3, f32)>,
    sounds: Vec<UnitSoundCommand>,
}

impl SpellMissiles {
    pub fn new(fs: Arc<FileSystem>) -> SpellMissiles {
        SpellMissiles::with_loader(FxLoader::new(fs, "spell-missiles"))
    }

    fn with_loader(loader: FxLoader) -> SpellMissiles {
        SpellMissiles { loader, missiles: Vec::new(), launched: 0, lingering: Vec::new(), sounds: Vec::new() }
    }

    /// Forget every missile (a world change); the models stay loaded.
    pub fn clear(&mut self) {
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
                MissileCommand::Launch { cast, row, from, to, event, seed } => {
                    let drawn = row.projectile().is_some() && row.flies_as() == 2;
                    if !drawn {
                        log::debug!("missile {}: type {} with no projectile is not drawn", row.id, row.kind);
                        if row.sounds.is_silent() {
                            continue;
                        }
                    }
                    let models = [row.projectile(), Some(&row.fx), Some(&row.birth_anchor), Some(&row.death_anchor),
                        Some(&row.trajectory_anchor)];
                    for path in models.into_iter().flatten().filter(|p| drawn && !p.is_empty()) {
                        self.loader.request(path);
                    }
                    let delay = row.delay_ms as f32 + event.as_ref().and_then(|e| event_ms(e, seed)).unwrap_or(0.0);
                    self.launched += 1;
                    let seed = (u64::from(seed) << 32) ^ self.launched.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let mut missile = Missile::new(self.launched, cast, row, from, to, seed, delay);
                    missile.drawn = drawn;
                    self.missiles.push(missile);
                }
                MissileCommand::End { cast } => {
                    for m in self.missiles.iter_mut().filter(|m| m.cast == Some(cast)) {
                        m.cast = None;
                        if m.row.ends_with_cast() {
                            m.die();
                        }
                    }
                }
            }
        }
    }

    /// Advance every missile by `dt` seconds with the units as `units` has them, and return their particles and
    /// meshes to draw.
    pub fn tick(&mut self, dt: f32, units: &impl FxUnits) -> (Vec<FxDraw>, Vec<EffectMeshDraw>) {
        self.loader.poll();
        let dt_ms = (dt * 1000.0).max(0.0);
        let (loader, sounds, lingering) = (&self.loader, &mut self.sounds, &mut self.lingering);
        lingering.retain_mut(|(missile, _, left)| {
            *left -= dt_ms;
            if *left <= 0.0 {
                sounds.push(UnitSoundCommand::MissileGone { missile: *missile });
            }
            *left > 0.0
        });
        self.missiles.retain_mut(|m| {
            let stays = m.tick(dt_ms, units, loader);
            sounds.append(&mut m.sounds);
            if !stays && m.voiced {
                // Heard last from where it was, whoever listens.
                lingering.push((m.emitter(), m.heard_from(m.pos), EMITTER_LINGER_MS));
            }
            stays
        });
        let mut particles = Vec::new();
        let mut meshes = Vec::new();
        for m in &self.missiles {
            for (k, part) in m.parts() {
                let layers = part.layers();
                let scale = part.world.row(0).truncate().length();
                particles.extend(part.fx.draws(&part.sims, &layers, scale, part.tint));
                if !part.stopped && part.fx.has_mesh() && !part.skin.is_empty() {
                    meshes.push(EffectMeshDraw {
                        id: ID_BASE | (m.id << 3) | k,
                        path: m.path(k).clone(),
                        fx: part.fx.clone(),
                        world: part.world,
                        skin: part.skin.clone(),
                        states: part.fx.submesh_states(&layers, part.tint, StateValue::DEFAULT),
                        skins: part.fx.skin_values(&layers),
                    });
                }
            }
        }
        (particles, meshes)
    }
}

/// A frame at `at` whose +Z runs along `back` (the client's look-at, `FUN_14061f3d0`, which its missiles call
/// with +Z pointing back the way they came, so a model's −Z leads), its +X level; unturned when `back` is
/// vertical or nothing.
fn look(at: Vec3, back: Vec3) -> Mat4 {
    crate::spell_fx::facing(at, at + back).unwrap_or_else(|| Mat4::from_translation(at))
}

impl Missile {
    fn new(id: u64, cast: u32, row: Arc<MissileRow>, from: Anchor, to: Anchor, seed: u64, delay: f32) -> Missile {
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
        Missile {
            id,
            cast: Some(cast),
            // FUN_14061a840: the timer runs from when the missile is made, unless from its start.
            timer_ms: row.timer_ms().filter(|_| row.flags & flags::TIMER_FROM_START == 0).map(|d| d as f32 + delay
                - row.delay_ms as f32),
            row,
            drawn: true,
            from,
            to,
            seed,
            voiced: false,
            silenced: false,
            sounds: Vec::new(),
            wait_ms: delay,
            waited_ms: 0.0,
            phase: Phase::Waiting,
            projectile: None,
            fx: None,
            birth: None,
            death: None,
            trajectory: None,
            start: Vec3::ZERO,
            target: Vec3::ZERO,
            aim: Vec3::ZERO,
            pos: Vec3::ZERO,
            drawn_at: [Vec3::ZERO; 2],
            t: 0.0,
            speed: 0.0,
            acceleration: 0.0,
            peak: 0.0,
            flight_s: 0.0,
            scale,
            per_metre: 0.0,
            birth_angle,
            death_angle,
            on_bone: None,
            riding: None,
        }
    }

    /// Its models playing, with their draw keys.
    fn parts(&self) -> impl Iterator<Item = (u64, &Part)> {
        [&self.projectile, &self.fx, &self.birth, &self.death, &self.trajectory]
            .into_iter()
            .enumerate()
            .filter_map(|(k, p)| Some((k as u64, p.as_ref()?)))
    }

    fn parts_mut(&mut self) -> impl Iterator<Item = &mut Part> {
        [&mut self.projectile, &mut self.fx, &mut self.birth, &mut self.death, &mut self.trajectory]
            .into_iter()
            .flatten()
    }

    fn path(&self, k: u64) -> &Arc<str> {
        let r = &self.row;
        [&r.model, &r.fx, &r.birth_anchor, &r.death_anchor, &r.trajectory_anchor][k as usize]
    }

    /// Its sound emitter's number.
    fn emitter(&self) -> u32 {
        self.id as u32
    }

    /// Where its emitter is for a listener at `ear` (`FUN_14061b900`): where its model is, or with only a beam, the
    /// point of the beam, from its start to its tip, nearest the listener.
    fn heard_from(&self, ear: Vec3) -> Vec3 {
        if let Some(p) = &self.projectile {
            return p.world.w_axis.truncate();
        }
        if !self.row.has_beam() {
            return self.pos;
        }
        let along = self.pos - self.start;
        let length2 = along.length_squared();
        if length2 <= f32::EPSILON { self.start } else { self.start + along * ((ear - self.start).dot(along) / length2).clamp(0.0, 1.0) }
    }

    /// Die (`FUN_140622b70`): every model stops, and it goes once their particles have. Its loop's stop is posted.
    fn die(&mut self) {
        log::debug!("missile {} (row {}): dies from {:?}", self.id, self.row.id, self.phase);
        let sounds = self.row.sounds;
        if self.voiced && !self.silenced && sounds.loop_start != 0 && sounds.loop_stop != 0 {
            self.sounds.push(UnitSoundCommand::MissilePost { missile: self.emitter(), event: sounds.loop_stop });
        }
        self.silenced = true;
        if self.phase == Phase::Waiting {
            self.phase = Phase::Dying;
        }
        if self.phase != Phase::Dying {
            self.phase = Phase::Dying;
            self.parts_mut().for_each(Part::stop);
        }
    }

    /// Where one end is: a unit's point `attachment` (on the item model of `item`), else where it stands.
    fn end(units: &impl FxUnits, anchor: Anchor, attachment: u16, item: (u16, u8)) -> Option<Vec3> {
        match anchor {
            Anchor::Along(p, _) | Anchor::Point(p) => Some(p),
            Anchor::Unit(u) => {
                let point = units.attachment(u, attachment, item).map(|m| m.w_axis.truncate());
                point.or_else(|| units.position(u))
            }
        }
    }

    /// The target as it stands now (`FUN_140621c30`): moved by its unit's reach toward or away from the start with
    /// flags 0x80 / 0x100; held where it was when its unit is gone.
    fn update_target(&mut self, units: &impl FxUnits) {
        let Some(target) = Self::end(units, self.to, self.row.attachment_target, (0, 0)) else { return };
        let reach = match self.to {
            Anchor::Unit(u) if self.row.flags & (flags::NEAR_SIDE | flags::FAR_SIDE) != 0 => units.reach(u),
            _ => 0.0,
        };
        if let Anchor::Along(_, along) = self.to {
            self.target = self.start + along * (target - self.start).length();
            return;
        }
        let dir = (target - self.start).normalize_or_zero();
        self.target = match self.row.flags {
            f if f & flags::NEAR_SIDE != 0 => target - dir * reach,
            f if f & flags::FAR_SIDE != 0 => target + dir * reach,
            _ => target,
        };
    }

    fn own(&self) -> Mat4 {
        let [x, y, z] = self.row.rotation.map(f32::to_radians);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.scale), Quat::from_euler(EulerRot::XYZ, x, y, z), Vec3::ZERO)
    }

    /// `false`: it is gone.
    fn tick(&mut self, dt_ms: f32, units: &impl FxUnits, loader: &FxLoader) -> bool {
        if let Some(left) = &mut self.timer_ms {
            *left -= dt_ms;
            if *left <= 0.0 {
                // FUN_140623150: its time is up.
                self.timer_ms = None;
                self.die();
            }
        }
        match self.phase {
            Phase::Waiting => {
                self.wait_ms -= dt_ms;
                if self.wait_ms > 0.0 {
                    return true;
                }
                match self.start(units, loader) {
                    Some(true) => {}
                    Some(false) => return false,
                    None => {
                        self.waited_ms += dt_ms;
                        return self.waited_ms < MAX_WAIT_MS;
                    }
                }
                self.advance(0.0, units);
                true
            }
            Phase::Dying => {
                for p in self.parts_mut() {
                    let world = p.world;
                    p.step(dt_ms);
                    p.place(dt_ms, world, units.view());
                }
                !self.parts().all(|(_, p)| p.finished())
            }
            _ => {
                self.advance(dt_ms, units);
                true
            }
        }
    }

    /// Start once every model has loaded (`FUN_140622e60` -> `FUN_14061fdb0`): `None` while waiting, `Some(false)`
    /// when it cannot (no projectile, or its unit gone).
    fn start(&mut self, units: &impl FxUnits, loader: &FxLoader) -> Option<bool> {
        let row = self.row.clone();
        let drawn = self.drawn;
        let model = |path: &str| -> Result<Option<Arc<FxModel>>, ()> {
            match (path.is_empty() || !drawn, loader.get(path)) {
                (true, _) | (false, Some(Slot::Failed) | None) => Ok(None),
                (false, Some(Slot::Ready(fx))) => Ok(Some(fx.clone())),
                (false, Some(Slot::Loading)) => Err(()),
            }
        };
        let (Ok(projectile), Ok(fx), Ok(birth), Ok(death), Ok(trajectory)) = (
            model(row.projectile().map_or("", |p| p)),
            model(&row.fx),
            model(&row.birth_anchor),
            model(&row.death_anchor),
            model(&row.trajectory_anchor),
        ) else {
            return None;
        };
        if drawn && projectile.is_none() {
            return Some(false);
        }
        let item = (row.item_slot, row.item_side);
        let start = Self::end(units, self.from, row.attachment_caster, item)?;
        self.start = start;
        self.update_target(units);
        if matches!(self.to, Anchor::Unit(u) if units.position(u).is_none()) {
            return None;
        }
        let distance = (self.target - self.start).length();
        let (scale, end_scale) = row.scales();
        self.per_metre = missile::scale_per_metre(scale, end_scale, distance);
        let (speed, acceleration) = row.motion();
        self.speed = if row.flags & flags::MIN_FLIGHT_TIME != 0 { missile::floored_speed(speed, distance) } else { speed };
        self.acceleration = acceleration;

        // The birth anchor is used with a birth time, its stand and its carry point.
        let birth = birth.filter(|b| row.birth_ms > 1e-5 && b.window(missile::SEQ_STAND).is_some()
            && b.has_point(missile::ANCHOR_POINT));
        let (pseed, tint) = (self.seed, crate::spell_fx::tint(row.tint));
        let first = |fx: &FxModel, stretch: bool| {
            if birth.is_some() && fx.window(missile::SEQ_MISSILE_START).is_some() {
                let speed = if stretch { speed_over(fx, missile::SEQ_MISSILE_START, row.birth_ms) } else { 1.0 };
                Seq::new(fx, missile::SEQ_MISSILE_START, speed)
            } else if fx.window(missile::SEQ_MISSILE_LOOP).is_some() {
                Seq::new(fx, missile::SEQ_MISSILE_LOOP, 1.0)
            } else {
                Seq::new(fx, missile::SEQ_STAND, 1.0)
            }
        };
        self.projectile = projectile.map(|p| Part::new(p.clone(), first(&p, true), pseed, tint));
        self.fx = fx.map(|fx| Part::new(fx.clone(), first(&fx, false), pseed ^ 1, NO_TINT));
        self.death = death.filter(|d| d.window(missile::SEQ_STAND).is_some() && d.has_point(missile::ANCHOR_POINT))
            .map(|d| Part::new(d.clone(), Seq::new(&d, missile::SEQ_STAND, 1.0), pseed ^ 3, NO_TINT));
        self.trajectory = trajectory.filter(|t| t.has_point(missile::ANCHOR_POINT)).map(|t| {
            let speed = if row.trajectory_speed > 0.0 { row.trajectory_speed } else { 1.0 };
            let mut part = Part::new(t.clone(), Seq::new(&t, missile::SEQ_STAND, speed), pseed ^ 4, NO_TINT);
            part.seq.loops = true;
            if t.window(missile::SEQ_WALK_BACKWARDS).is_some() {
                part.over = Some((Seq::new(&t, missile::SEQ_WALK_BACKWARDS, speed), 0.0));
            }
            part
        });
        self.pos = self.start;
        self.drawn_at = [self.start; 2];
        if row.flags & flags::TIMER_FROM_START != 0 {
            self.timer_ms = row.timer_ms().map(|d| d as f32);
        }
        // Its birth, and its loop's start (`FUN_14061b900`, `FUN_14061a840`); they are not culled.
        self.voiced = true;
        let emitter = self.emitter();
        let posts = [row.sounds.birth, row.sounds.loop_start].into_iter().filter(|&e| e != 0);
        self.sounds.extend(posts.map(|event| UnitSoundCommand::MissilePost { missile: emitter, event }));
        match birth {
            Some(b) => {
                let speed = speed_over(&b, missile::SEQ_STAND, row.birth_ms);
                self.birth = Some(Part::new(b.clone(), Seq::new(&b, missile::SEQ_STAND, speed), pseed ^ 2, NO_TINT));
                self.phase = Phase::Birth;
            }
            None => self.fly(units),
        }
        Some(true)
    }

    /// The flight starts (`FUN_140625410`).
    fn fly(&mut self, units: &impl FxUnits) {
        log::debug!("missile {} (row {}): flies {:.1} m at {:.0} m/s", self.id, self.row.id,
            (self.target - self.start).length(), self.speed);
        self.phase = Phase::Flight;
        self.t = 0.0;
        self.pos = self.start;
        self.drawn_at = [self.start; 2];
        self.update_target(units);
        self.aim = self.target;
        self.place_death(0.0, units.view());
        self.peak = (self.start - self.aim).length() * self.row.parabola;
        self.flight_s = if self.speed > 0.0 { (self.target - self.start).length() / self.speed } else { 0.0 };
    }

    /// The death anchor at the target, facing the flight's start and rolled by its angle (`FUN_140622590`,
    /// `FUN_140621f70`, **PROVISIONAL** turn), and the aim at its carry point. Its sequence waits at its first frame
    /// until the missile arrives (`FUN_14061b900` starts it there): it is the way the projectile goes on from the
    /// target, 70 m up and away for *Mind Burst*'s bird, and one that ran in flight would lead the missile after it.
    fn place_death(&mut self, dt_ms: f32, view: Option<View>) {
        let back = (self.start - self.target).normalize_or_zero();
        let frame = look(self.target, back) * Mat4::from_rotation_z(self.death_angle);
        if let Some(d) = &mut self.death {
            d.step(0.0);
            d.place(dt_ms, frame, view);
            if let Some(p) = d.point(missile::ANCHOR_POINT) {
                self.aim = p.w_axis.truncate();
            }
        }
    }

    fn advance(&mut self, dt_ms: f32, units: &impl FxUnits) {
        let dt = dt_ms / 1000.0;
        let own = self.own();
        match self.phase {
            Phase::Birth => {
                self.update_target(units);
                let back = (self.start - self.target).normalize_or_zero();
                let frame = look(self.start, back) * Mat4::from_rotation_z(self.birth_angle);
                let Some(birth) = &mut self.birth else { return };
                let ended = birth.step(dt_ms);
                birth.place(dt_ms, frame, units.view());
                let point = birth.point(missile::ANCHOR_POINT).unwrap_or(frame);
                self.place_projectile(dt_ms, point * own, units.view());
                if ended {
                    // FUN_1406246f0: the flight starts from the anchor's carry point.
                    self.start = point.w_axis.truncate();
                    if let Some(b) = &mut self.birth {
                        b.stop();
                    }
                    self.fly(units);
                }
            }
            Phase::Flight => {
                let step = missile::step_length(self.speed, self.acceleration, self.t, dt);
                self.t += dt;
                self.update_target(units);
                self.place_death(dt_ms, units.view());
                let to_aim = self.aim - self.pos;
                // One flown for its sounds alone that does not move is there at once.
                let still = !self.drawn && self.speed <= 0.0 && self.acceleration <= 0.0;
                let arrived = still || to_aim.length_squared() <= step * step;
                self.pos = if arrived { self.aim } else { self.pos + to_aim.normalize_or_zero() * step };
                let (_, end_scale) = self.row.scales();
                self.scale = missile::scale_at(self.scale, end_scale, self.per_metre, (self.aim - self.pos).length());
                let own = self.own();
                let world = match &mut self.trajectory {
                    Some(traj) => {
                        // FUN_140624cc0: the anchor at the missile, facing back, its backward pose weighed by the
                        // distance from either end.
                        let w = missile::pose_weight(
                            (self.pos - self.start).length_squared(),
                            (self.pos - self.target).length_squared(),
                            self.row.pose_blend_distance,
                            self.row.flags & flags::SOFT_POSE != 0,
                        );
                        if let Some((_, weight)) = &mut traj.over {
                            *weight = w;
                        }
                        let frame = look(self.pos, (self.pos - self.aim).normalize_or_zero())
                            * Mat4::from_rotation_z(self.birth_angle);
                        traj.step(dt_ms);
                        traj.place(dt_ms, frame, units.view());
                        traj.point(missile::ANCHOR_POINT).unwrap_or(frame) * own
                    }
                    None => {
                        let lift = if self.peak > 0.0 { missile::arc_lift(self.t, self.flight_s, self.peak) } else { 0.0 };
                        let at = self.pos + Vec3::Y * lift;
                        let back = if self.peak > 0.0 { self.drawn_at[1] - at } else { self.pos - self.aim };
                        let back = if back.length_squared() > 1e-10 { back.normalize() } else { self.start - self.aim };
                        self.drawn_at = [at, self.drawn_at[0]];
                        look(at, back.normalize_or_zero()) * own
                    }
                };
                self.place_projectile(dt_ms, world, units.view());
                if arrived {
                    self.arrive(units);
                }
            }
            Phase::Arrived => {
                // The death anchor rides the target's bone (deathAnchorSpace 1) or holds where it was.
                let bone = units_point(units, self.to, self.row.attachment_target);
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
                    d.place(dt_ms, world, units.view());
                    point = d.point(missile::ANCHOR_POINT);
                }
                let held = self.projectile.as_ref().map_or(Mat4::IDENTITY, |p| p.world);
                let world = match (point, self.riding) {
                    (Some(p), Some(local)) => p * local,
                    _ => held,
                };
                if self.place_arrived(dt_ms, world, units.view()) {
                    self.die();
                }
            }
            Phase::Waiting | Phase::Dying => {}
        }
    }

    /// Place the projectile and its fx model at `world` and run them by `dt_ms`.
    fn place_projectile(&mut self, dt_ms: f32, world: Mat4, view: Option<View>) {
        if let Some(p) = &mut self.projectile {
            if p.step(dt_ms) {
                // **PROVISIONAL** (FUN_140622cd0 not traced): Missile_Start runs on into Missile_Loop.
                if p.seq.id == missile::SEQ_MISSILE_START && p.has(missile::SEQ_MISSILE_LOOP) {
                    p.play(missile::SEQ_MISSILE_LOOP, 1.0);
                }
            }
            p.place(dt_ms, world, view);
        }
        let carry = self.projectile.as_ref().and_then(|p| p.point(missile::FX_POINT)).unwrap_or(world);
        if let Some(fx) = &mut self.fx {
            if fx.step(dt_ms) && fx.seq.id == missile::SEQ_MISSILE_START && fx.has(missile::SEQ_MISSILE_LOOP) {
                fx.play(missile::SEQ_MISSILE_LOOP, 1.0);
            }
            fx.place(dt_ms, carry, view);
        }
    }

    /// The projectile and fx model held after arrival, their death sequences running (`FUN_1406248a0`); `true`
    /// when the missile dies.
    fn place_arrived(&mut self, dt_ms: f32, world: Mat4, view: Option<View>) -> bool {
        let cast_bound = self.row.cast_bound() && self.cast.is_some();
        let mut die = false;
        for (k, part) in [&mut self.projectile, &mut self.fx].into_iter().enumerate() {
            let Some(p) = part else { continue };
            if p.step(dt_ms) {
                match p.seq.id {
                    missile::SEQ_MISSILE_DEATH_BEGIN if cast_bound && p.has(missile::SEQ_MISSILE_DEATH_LOOP) => {
                        p.play(missile::SEQ_MISSILE_DEATH_LOOP, 1.0);
                    }
                    missile::SEQ_MISSILE_DEATH_BEGIN if p.has(missile::SEQ_MISSILE_DEATH_END) => {
                        p.play(missile::SEQ_MISSILE_DEATH_END, 1.0);
                    }
                    missile::SEQ_MISSILE_DEATH_BEGIN | missile::SEQ_MISSILE_DEATH_END => die |= k == 0,
                    _ => {}
                }
            }
            p.place(dt_ms, world, view);
        }
        // The fx model rides the projectile's point.
        let carry = self.projectile.as_ref().and_then(|p| p.point(missile::FX_POINT)).unwrap_or(world);
        if let Some(fx) = &mut self.fx {
            fx.world = carry;
        }
        die
    }

    /// Arrival (`FUN_14061b900`): the death sequences start, and the missile settles on its death anchor, or dies
    /// at once without one unless it is cast-bound.
    fn arrive(&mut self, units: &impl FxUnits) {
        log::debug!("missile {} (row {}): arrives after {:.2} s", self.id, self.row.id, self.t);
        let cast_bound = self.row.cast_bound() && self.cast.is_some();
        if self.row.sounds.death != 0 {
            // FUN_14061b900: on the emitter of the unit hit, else on its own where it is.
            let event = self.row.sounds.death;
            self.sounds.push(match self.to {
                Anchor::Unit(unit) => UnitSoundCommand::Post { unit, event, culled: false },
                Anchor::Along(..) | Anchor::Point(_) => UnitSoundCommand::MissilePost { missile: self.emitter(), event },
            });
        }
        // A beam stays until its time is up or its cast ends (§6.10).
        let beam_stays = self.row.has_beam() && (self.timer_ms.is_some() || (self.row.ends_with_cast() && self.cast.is_some()));
        for p in [&mut self.projectile, &mut self.fx].into_iter().flatten() {
            if p.has(missile::SEQ_MISSILE_DEATH_BEGIN) {
                p.play(missile::SEQ_MISSILE_DEATH_BEGIN, 1.0);
            } else if !cast_bound || p.has(missile::SEQ_MISSILE_DEATH_LOOP) {
                if p.has(missile::SEQ_MISSILE_DEATH_LOOP) {
                    p.play(missile::SEQ_MISSILE_DEATH_LOOP, 1.0);
                    p.seq.loops = true;
                } else {
                    // Nothing to play: it stops and fades (vtable +0x458).
                    p.stop();
                }
            } else if p.has(missile::SEQ_MISSILE_DEATH_END) {
                p.play(missile::SEQ_MISSILE_DEATH_END, 1.0);
            }
        }
        let projectile = self.projectile.as_ref().map_or(Mat4::IDENTITY, |p| p.world);
        match &mut self.death {
            Some(d) => {
                self.phase = Phase::Arrived;
                if self.row.death_space == 1 {
                    if let Some(bone) = units_point(units, self.to, self.row.attachment_target) {
                        self.on_bone = Some(bone.inverse() * d.world);
                    }
                }
                d.play(missile::SEQ_STAND, 1.0);
                d.bones = d.fx.bones(&d.layers());
                let point = d.point(missile::ANCHOR_POINT).unwrap_or(d.world);
                self.riding = Some(point.inverse() * projectile);
            }
            None if cast_bound || beam_stays => self.phase = Phase::Arrived,
            None => self.die(),
        }
    }
}

/// A unit's point `id` in the world, `None` for a point or a unit not drawn.
fn units_point(units: &impl FxUnits, anchor: Anchor, id: u16) -> Option<Mat4> {
    match anchor {
        Anchor::Unit(u) => units.attachment(u, id, (0, 0)),
        Anchor::Along(..) | Anchor::Point(_) => None,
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
        // Straight down: unturned.
        assert_eq!(look(Vec3::ZERO, Vec3::NEG_Y), Mat4::IDENTITY);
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

    /// A missile of `row` launched by cast 5 from unit 1 to unit 2.
    fn launched(row: MissileRow) -> SpellMissiles {
        let mut m = SpellMissiles::with_loader(FxLoader::idle());
        let launch = MissileCommand::Launch {
            cast: 5, row: Arc::new(row), from: Anchor::Unit(1), to: Anchor::Unit(2), event: None, seed: 0,
        };
        m.apply(vec![launch], |_, _| None);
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
        // No model: it is not drawn, and flown for its sounds.
        let sounds = MissileSounds { birth: 11, loop_start: 12, loop_stop: 13, death: 14 };
        let mut m = launched(MissileRow { kind: 2, delay_ms: 100, speed: 20.0, sounds, ..MissileRow::default() });
        assert!(sounds_after(&mut m, 0.099).is_empty(), "not before its delay");
        assert!(m.sound_places(Vec3::ZERO).is_empty());
        assert_eq!(sounds_after(&mut m, 0.002), [post(11), post(12)]);
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [0.0; 3])]);
        assert!(sounds_after(&mut m, 0.5).is_empty());
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [10.0, 0.0, 0.0])], "half way after half its flight");
        // 20 m at 20 m/s: it hits the target after a second, and its loop stops.
        let hit = UnitSoundCommand::Post { unit: 2, event: 14, culled: false };
        assert_eq!(sounds_after(&mut m, 0.5), [hit, post(13)]);
        // Its emitter stays where it ended for what it still plays.
        assert!(sounds_after(&mut m, 0.0).is_empty());
        assert_eq!(m.sound_places(Vec3::ZERO), [(1, [20.0, 0.0, 0.0])]);
        assert_eq!(sounds_after(&mut m, EMITTER_LINGER_MS / 1000.0), [UnitSoundCommand::MissileGone { missile: 1 }]);
        assert!(m.sound_places(Vec3::ZERO).is_empty());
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
            end_ms: 1000,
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
        // With no speed of its own its tip gains 5 m/s a second: 20 m take under 3 s. From then on a listener beside
        // its middle hears it there.
        let ear = Vec3::new(10.0, 1.0, 5.0);
        for _ in 0..40 {
            assert!(sounds_after(&mut m, 0.1).is_empty());
        }
        assert_eq!(m.sound_places(ear), [(1, [10.0, 0.0, 0.0])]);
        m.apply(vec![MissileCommand::End { cast: 4 }], |_, _| None);
        assert!(sounds_after(&mut m, 0.0).is_empty(), "another cast");
        m.apply(vec![MissileCommand::End { cast: 5 }], |_, _| None);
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
        // A silent one that is not drawn is not kept at all.
        let mut m = launched(MissileRow { kind: 1, model: "beam.m3".into(), ..MissileRow::default() });
        assert!(m.missiles.is_empty() && sounds_after(&mut m, 0.0).is_empty());
    }
}
