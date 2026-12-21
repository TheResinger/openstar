//! The effect models spells hold at the units' attachment points (`VisualEffect` type 5,
//! `spec/rules/spell-animation.md` §5), played for their particles. [`crate::cast_anim`] says what to play
//! ([`EffectCommand`]); the models load on a worker thread, and each frame every effect follows its unit's point as
//! the scene last posed it ([`crate::scene::Scene::unit_attachment`]).
//!
//! An effect's life (`FUN_14071c4e0`, `FUN_14071c730`, `FUN_14071c2e0`):
//! - it plays its sequence (`modelSequenceIdTarget00`, else `Default_Stand`), or, when the table names none and the
//!   model carries both, its birth (1334) and then the sequence;
//! - while it lasts (until its cast ends, or for its `duration`), the sequence starts again each time it ends; with
//!   a duration of 0 it plays once;
//! - at its end it is gone with its particles, or plays its death (165) first when it played a birth.
//!
//! Its particles are tinted by `particleDiffuseColor` ([`tint`]). Where it stands is [`place`]'s.
//!
//! **PROVISIONAL**: an effect whose unit is not drawn yet waits for it (the client queues it on the unit until its
//! model loads, `FUN_140578460`), here for at most [`MAX_WAIT_MS`]; the turn of `VisualEffect.flags` 0x20 and the
//! weapon points' offset (attachments 84, 85 and 187) are not applied; the rotation's order is X, Y, Z.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use glam::{EulerRot, Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::spell_visual::{Attach, ModelPlay};
use openstar_vfs::FileSystem;

use crate::cast_anim::EffectCommand;
use crate::particles::{FxModel, FxSims};
use crate::scene::{EventDelay, ParticleDraw};

/// `Default_Stand`, played when the table names no sequence (`FUN_14071c0b0`).
const SEQ_STAND: u16 = 150;
/// The birth and death an effect model plays around its sequence when it carries both (`FUN_14071c4e0`).
const SEQ_BIRTH: u16 = 1334;
const SEQ_DEATH: u16 = 165;
/// How long an effect waits for its unit to be drawn, ms (**PROVISIONAL**).
const MAX_WAIT_MS: f32 = 10_000.0;

enum Slot {
    Loading,
    Ready(Arc<FxModel>),
    Failed,
}

/// Where an effect is in its birth, sequence and death (`obj + 0x148`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Birth,
    Main,
    Death,
}

/// The windows (ms) of a model's sequences by id, and the window played for one it lacks.
trait Windows {
    fn window(&self, id: u16) -> Option<(u32, u32)>;
    fn fallback(&self) -> (u32, u32);
}

impl Windows for FxModel {
    fn window(&self, id: u16) -> Option<(u32, u32)> {
        FxModel::window(self, id)
    }
    fn fallback(&self) -> (u32, u32) {
        self.first_window()
    }
}

/// Where a started effect is in its sequences.
#[derive(Debug, Clone, PartialEq)]
struct Life {
    /// The sequence it repeats.
    sequence: u16,
    /// Whether it plays a birth and a death.
    birth: bool,
    phase: Phase,
    /// The playing sequence's window, ms.
    window: (u32, u32),
    clock_ms: f32,
    /// Whether the sequence starts again when it ends (`obj + 0x140`).
    keep: bool,
    /// Time left until a timed effect ends, ms.
    timer_ms: Option<f32>,
}

impl Life {
    fn new(play: &ModelPlay, m: &dyn Windows) -> Life {
        let sequence = if play.sequence != 0 { play.sequence } else { SEQ_STAND };
        let birth = play.sequence == 0 && m.window(SEQ_BIRTH).is_some() && m.window(SEQ_DEATH).is_some();
        let birth_ms = if birth { m.window(SEQ_BIRTH).map_or(0, |(a, b)| b - a) } else { 0 };
        // The timer is set for the time past the birth; an effect with none past it keeps nothing.
        let (keep, timer_ms) = match play.duration_ms {
            None => (true, None),
            Some(d) if i64::from(d) - i64::from(birth_ms) >= 1 => (true, Some(d as f32)),
            Some(_) => (false, None),
        };
        let (phase, first) = if birth { (Phase::Birth, SEQ_BIRTH) } else { (Phase::Main, sequence) };
        let window = m.window(first).unwrap_or_else(|| m.fallback());
        Life { sequence, birth, phase, window, clock_ms: 0.0, keep, timer_ms }
    }

    fn start(&mut self, id: u16, phase: Phase, m: &dyn Windows) {
        self.window = m.window(id).unwrap_or_else(|| m.fallback());
        self.phase = phase;
        self.clock_ms = 0.0;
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
    fn end(&mut self, m: &dyn Windows) -> bool {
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
    fn advance(&mut self, dt_ms: f32, m: &dyn Windows) -> Option<u32> {
        if let Some(t) = &mut self.timer_ms {
            *t -= dt_ms;
            if *t <= 0.0 && !self.end(m) {
                return None;
            }
        }
        self.clock_ms += dt_ms;
        let over = self.clock_ms - (self.window.1 - self.window.0) as f32;
        if over >= 0.0 {
            if !self.sequence_ended(m) {
                return None;
            }
            // The time past the end runs on in the next sequence.
            self.clock_ms = over.min((self.window.1 - self.window.0) as f32);
        }
        Some(self.window.0 + (self.clock_ms as u32).min(self.window.1 - self.window.0))
    }
}

/// A started effect.
struct Run {
    fx: Arc<FxModel>,
    sims: FxSims,
    life: Life,
    time_ms: u32,
    scale: f32,
    tint: [f32; 4],
}

impl Run {
    fn new(fx: Arc<FxModel>, play: &ModelPlay, seed: u64) -> Run {
        let life = Life::new(play, &*fx);
        let sims = fx.sims(seed);
        Run { time_ms: life.window.0, fx, sims, life, scale: 1.0, tint: tint(play.tint) }
    }

    fn end(&mut self) -> bool {
        self.life.end(&*self.fx)
    }

    /// Advance by `dt_ms` with the model at `world`. `false`: the effect is gone.
    fn advance(&mut self, dt_ms: f32, world: Mat4) -> bool {
        let Some(time_ms) = self.life.advance(dt_ms, &*self.fx) else { return false };
        self.time_ms = time_ms;
        self.scale = world.row(0).truncate().length();
        self.fx.advance(&mut self.sims, dt_ms, time_ms, world);
        true
    }
}

struct Effect {
    cast: u32,
    play: ModelPlay,
    seed: u64,
    /// Time left before it starts, ms.
    wait_ms: f32,
    /// How long it has waited past its delay for its model and unit, ms.
    waited_ms: f32,
    run: Option<Run>,
}

/// The effect models playing on the units.
pub struct SpellEffects {
    models: HashMap<Arc<str>, Slot>,
    requests: Option<Sender<Arc<str>>>,
    loaded: Receiver<(Arc<str>, Option<Arc<FxModel>>)>,
    effects: Vec<Effect>,
    plays: u64,
}

impl SpellEffects {
    /// Start the worker thread the models load on.
    pub fn new(fs: Arc<FileSystem>) -> SpellEffects {
        let (request_tx, request_rx) = mpsc::channel::<Arc<str>>();
        let (loaded_tx, loaded) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("spell-fx".into()).spawn(move || {
            for path in request_rx {
                let fx = FxModel::load(&fs, &path).map_err(|e| log::warn!("spell effect {path}: {e:#}")).ok();
                if loaded_tx.send((path, fx.map(Arc::new))).is_err() {
                    break;
                }
            }
        });
        let requests = match spawned {
            Ok(_) => Some(request_tx),
            Err(e) => {
                log::warn!("spell effects: no loader thread: {e}");
                None
            }
        };
        SpellEffects { models: HashMap::new(), requests, loaded, effects: Vec::new(), plays: 0 }
    }

    /// Forget every effect (a world change); the models stay loaded.
    pub fn clear(&mut self) {
        self.effects.clear();
    }

    /// Take what the casts did; `event_ms` is when a caster's animation event falls, ms.
    pub fn apply(&mut self, commands: Vec<EffectCommand>, event_ms: impl Fn(&EventDelay, u16) -> Option<f32>) {
        for command in commands {
            match command {
                EffectCommand::Play { cast, play, event, seed } => {
                    let delay = play.delay_ms as f32 + event.as_ref().and_then(|e| event_ms(e, seed)).unwrap_or(0.0);
                    if !self.models.contains_key(&play.path) {
                        let sent = self.requests.as_ref().is_some_and(|r| r.send(play.path.clone()).is_ok());
                        self.models.insert(play.path.clone(), if sent { Slot::Loading } else { Slot::Failed });
                    }
                    self.plays += 1;
                    let seed = (u64::from(seed) << 32) ^ self.plays.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    self.effects.push(Effect { cast, play, seed, wait_ms: delay, waited_ms: 0.0, run: None });
                }
                // Only those kept until their cast ends are linked to it (`cast + 0x218`, `FUN_14053ff40`).
                EffectCommand::Stop { cast } => self.effects.retain_mut(|e| {
                    if e.cast != cast || e.play.duration_ms.is_some() {
                        return true;
                    }
                    e.run.as_mut().is_some_and(Run::end)
                }),
            }
        }
    }

    /// Advance every effect by `dt` seconds, with the units as `units` has them, and return their particles to draw.
    pub fn tick(&mut self, dt: f32, units: &impl FxUnits) -> Vec<ParticleDraw> {
        while let Ok((path, fx)) = self.loaded.try_recv() {
            self.models.insert(path, fx.map_or(Slot::Failed, Slot::Ready));
        }
        let dt_ms = (dt * 1000.0).max(0.0);
        let models = &self.models;
        self.effects.retain_mut(|e| {
            let world = place(units, &e.play);
            if let Some(run) = &mut e.run {
                // The unit is gone, and its effects with it.
                let Some(world) = world else { return false };
                return run.advance(dt_ms, world);
            }
            e.wait_ms -= dt_ms;
            if e.wait_ms > 0.0 {
                return true;
            }
            match (models.get(&e.play.path), world) {
                (Some(Slot::Ready(fx)), Some(world)) => {
                    let mut run = Run::new(fx.clone(), &e.play, e.seed);
                    let alive = run.advance(0.0, world);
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
        let runs = self.effects.iter().filter_map(|e| e.run.as_ref());
        runs.flat_map(|r| r.fx.draws(&r.sims, r.time_ms, r.scale, r.tint)).collect()
    }
}

/// `particleDiffuseColor`'s `0xAARRGGBB` as the instance's tint (R, G, B, A) / 255 (`FUN_14071cc50`). The particle
/// draw uses it only with a non-zero alpha, and (1, 1, 1, 0) otherwise (`FUN_140315e90`, spec `particles.md` §9.3).
fn tint(argb: u32) -> [f32; 4] {
    let [b, g, r, a] = argb.to_le_bytes();
    if a == 0 {
        return crate::scene::NO_TINT;
    }
    [r, g, b, a].map(|c| f32::from(c) / 255.0)
}

/// What the effects ask of the units, as the scene last posed them.
pub trait FxUnits {
    /// Attachment point `id` (`ModelAttachment`) of `unit` in world space; `None` for a unit not drawn or a model
    /// without that point.
    fn attachment(&self, unit: u32, id: u16) -> Option<Mat4>;
    /// Where `unit` stands (unit `+0x1230`).
    fn position(&self, unit: u32) -> Option<Vec3>;
    /// How far an attach mode stands an effect off `unit`'s point: its hit radius times its size
    /// (`FUN_14071cfe0`; [`crate::entities::Entities::reach`]).
    fn reach(&self, unit: u32) -> f32;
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
    let point = units.attachment(play.unit, play.attachment)?;
    Some(place_at(point, frame(units, play, point), play))
}

/// The world frame [`place`] puts the model in instead of its point, `None` to keep the point.
fn frame(units: &impl FxUnits, play: &ModelPlay, point: Mat4) -> Option<Mat4> {
    let at = point.w_axis.truncate();
    match play.attach {
        // Stage flag 0x400 (record `[0x3a]`) with the cast's target (`cast + 0x158`).
        Attach::Point => facing(at, units.position(play.target).filter(|_| play.face_target && play.target != 0)?),
        Attach::Toward | Attach::Away => {
            let other = units.attachment(play.other, play.other_attachment).filter(|_| play.other != 0)?;
            let other = other.w_axis.truncate();
            let step = (at - other).normalize_or_zero() * units.reach(play.unit);
            let at = if play.attach == Attach::Toward { at - step } else { at + step };
            let aimed = facing(at, other).filter(|_| play.aim);
            Some(aimed.unwrap_or_else(|| Mat4::from_translation(at)))
        }
    }
}

/// A frame at `at` with its +Z toward `toward` and its +X level, `None` when `toward` is straight above or below.
fn facing(at: Vec3, toward: Vec3) -> Option<Mat4> {
    let d = toward - at;
    if d.x.abs() <= 1e-5 && d.z.abs() <= 1e-5 {
        return None;
    }
    let z = d.normalize();
    let x = Vec3::Y.cross(z).normalize();
    let y = z.cross(x);
    Some(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), at.extend(1.0)))
}

/// [`place`] at attachment point `point`, in `frame` when there is one.
fn place_at(point: Mat4, frame: Option<Mat4>, play: &ModelPlay) -> Mat4 {
    let [x, y, z] = play.rotation.map(f32::to_radians);
    let rotation = Quat::from_euler(EulerRot::XYZ, x, y, z);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A model with a two-second sequence 150, and a birth and death of half a second when `birth`.
    struct Model {
        birth: bool,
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
    }

    #[test]
    fn a_once_effect_plays_its_sequence_once() {
        let m = Model { birth: false };
        let mut life = Life::new(&play(Some(0)), &m);
        assert_eq!(life.advance(500.0, &m), Some(1500));
        assert_eq!(life.advance(1600.0, &m), None);
    }

    #[test]
    fn a_timed_effect_repeats_until_its_time() {
        let m = Model { birth: false };
        let mut life = Life::new(&play(Some(5000)), &m);
        assert_eq!(life.advance(2500.0, &m), Some(1500));
        assert_eq!(life.advance(2000.0, &m), Some(1500));
        assert_eq!(life.advance(600.0, &m), None);
    }

    #[test]
    fn a_kept_effect_is_born_and_dies_with_its_cast() {
        let m = Model { birth: true };
        let mut life = Life::new(&play(None), &m);
        assert_eq!(life.advance(100.0, &m), Some(5100));
        // The birth gives way to the sequence, again and again.
        assert_eq!(life.advance(500.0, &m), Some(1100));
        assert_eq!(life.advance(2100.0, &m), Some(1200));
        assert!(life.end(&m));
        assert_eq!(life.advance(100.0, &m), Some(6100));
        assert_eq!(life.advance(500.0, &m), None);
        // A sequence the table names is played without a birth.
        let named = Life::new(&ModelPlay { sequence: SEQ_STAND, ..play(None) }, &m);
        assert!(!named.birth);
        assert!(!named.clone().end(&m));
    }

    fn play(duration_ms: Option<u32>) -> ModelPlay {
        ModelPlay {
            unit: 1,
            path: "fx.m3".into(),
            attachment: 180,
            sequence: 0,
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
        fn attachment(&self, unit: u32, id: u16) -> Option<Mat4> {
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
    }

    fn at(m: Mat4) -> Vec3 {
        m.w_axis.truncate()
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn an_effect_drops_the_units_size_unless_asked() {
        let point = Two.attachment(1, 180).unwrap();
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

    #[test]
    fn the_tint_is_argb() {
        assert_eq!(tint(0xFF80_0000), [128.0 / 255.0, 0.0, 0.0, 1.0]);
        assert_eq!(tint(0x00FF_FFFF), [1.0, 1.0, 1.0, 0.0]);
        // No colour: the particles keep theirs, not black.
        assert_eq!(tint(0), [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(tint(0x0012_3456), [1.0, 1.0, 1.0, 0.0]);
    }
}
