//! The client's missiles (`CSpellMissile`), as `spec/rules/spell-visuals-and-beams.md` §6 specifies them: the
//! `Spell4ClientMissile.tbl` rows a spell launches (§6.1, `FUN_140568540`), which of them a cast's start or go
//! launches and between which units (§6.2, `FUN_140546060`, `FUN_1405458e0`, `FUN_140545760`), and the flight's
//! numbers (§6.5–6.7, `FUN_14061fdb0`, `FUN_14061b900`): its speed, arc, scale and trajectory pose weight. Where the
//! models stand and what they play is the client's ([`crate`] has no vectors). The rows' sounds are
//! `spec/rules/audio.md` §8.7's.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// The sequences a missile's models play (`ModelSequence.tbl`).
pub const SEQ_STAND: u16 = 150;
pub const SEQ_WALK_BACKWARDS: u16 = 154;
pub const SEQ_DEATH: u16 = 165;
pub const SEQ_MISSILE_START: u16 = 546;
pub const SEQ_MISSILE_LOOP: u16 = 547;
pub const SEQ_BIRTH: u16 = 1334;
pub const SEQ_MISSILE_DEATH_BEGIN: u16 = 2016;
pub const SEQ_MISSILE_DEATH_LOOP: u16 = 2017;
pub const SEQ_MISSILE_DEATH_END: u16 = 2018;

/// The anchors' carry point: the projectile rides it (§6).
pub const ANCHOR_POINT: u16 = 67;
/// The projectile's point the fx model rides (§6.5).
pub const FX_POINT: u16 = 44;

/// `Spell4ClientMissile.flags` (§6.3).
pub mod flags {
    /// Ends with the cast (`0x07FE`) and holds `Missile_Death_Loop` until then.
    pub const CAST_BOUND: u32 = 0x8;
    /// With a trajectory anchor, stays on it to the target.
    pub const STAY_ON_TRAJECTORY: u32 = 0x10;
    /// The trajectory pose weight takes a second square root.
    pub const SOFT_POSE: u32 = 0x20;
    /// A flight never takes less than the console's minimum time.
    pub const MIN_FLIGHT_TIME: u32 = 0x40;
    /// Aim at the near side of the target unit.
    pub const NEAR_SIDE: u32 = 0x80;
    /// Aim at the far side of the target unit.
    pub const FAR_SIDE: u32 = 0x100;
    /// Fly to a point ahead of the origin unit.
    pub const AHEAD: u32 = 0x400;
    /// Only the local player's own missiles.
    pub const LOCAL_ONLY: u32 = 0x800;
    /// One missile per telegraph of the cast.
    pub const PER_TELEGRAPH: u32 = 0x1000;
    /// `birthDuration` is the cast time.
    pub const BIRTH_IS_CAST_TIME: u32 = 0x2000;
    /// The `duration` timer starts when the missile starts, not when it is made (`FUN_1406008c0` makes it the
    /// missile's flag 0x400).
    pub const TIMER_FROM_START: u32 = 0x10000;
    /// Scale by the origin unit's size.
    pub const UNIT_SCALE: u32 = 0x20000;
}

/// `Spell4ClientMissile.targetFlags`.
pub mod target_flags {
    pub const CASTER: u32 = 1;
    pub const CAST_TARGET: u32 = 2;
    pub const OTHER_TARGETS: u32 = 4;
}

/// The four sounds of a missile, `SoundEvent` ids, 0 for none (`spec/rules/audio.md` §8.7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissileSounds {
    /// `soundEventIdBirth`: posted on the missile's emitter on its first update (`FUN_14061b900`, missile `+0x418`).
    pub birth: u32,
    /// `soundEventIdLoopStart` / `LoopStop`: posted as a pair (`FUN_14061a840`, `+0x40c`, `+0x410`), the stop when
    /// the missile ends (`FUN_140622b70`).
    pub loop_start: u32,
    pub loop_stop: u32,
    /// `soundEventIdDeath`: posted where it hits (`FUN_14061b900`, `+0x414`).
    pub death: u32,
}

impl MissileSounds {
    pub fn is_silent(&self) -> bool {
        self.birth == 0 && self.loop_start == 0 && self.death == 0
    }
}

/// A `Spell4ClientMissile.tbl` row, the columns the client reads (§6.1).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MissileRow {
    pub id: u32,
    /// `missileType`: 1 a beam, 2 a projectile (and beam), 3 a revolver.
    pub kind: u32,
    /// `castStage`: 1 launched on SpellStart, 0 on SpellGo.
    pub stage: u32,
    /// `originUnitEnum`: 0 the caster, 1 the cast's target.
    pub origin: u32,
    pub target_flags: u32,
    pub model: Arc<str>,
    pub fx: Arc<str>,
    pub beam: Arc<str>,
    pub item_slot: u16,
    pub item_side: u8,
    pub attachment_caster: u16,
    pub attachment_target: u16,
    pub delay_ms: u32,
    /// `modelEventIdDelayedBy`.
    pub event: u32,
    pub flags: u32,
    pub duration_ms: i32,
    pub frequency_ms: u32,
    pub speed: f32,
    pub acceleration: f32,
    pub birth_anchor: Arc<str>,
    pub death_anchor: Arc<str>,
    pub trajectory_anchor: Arc<str>,
    pub birth_ms: f32,
    /// `birthAnchorAngleMin/Max`, `deathAnchorAngleMin/Max`, degrees.
    pub birth_angles: [f32; 2],
    pub death_angles: [f32; 2],
    /// `deathAnchorSpace`: 1 the death anchor rides the target's bone.
    pub death_space: u32,
    pub pose_blend_distance: f32,
    pub trajectory_speed: f32,
    pub parabola: f32,
    /// `rotateX/Y/Z`, degrees.
    pub rotation: [f32; 3],
    pub scale: f32,
    pub end_scale: f32,
    pub phase_flags: u32,
    /// `telegraphDamageIdAttach`: the one telegraph a flag-0x1000 missile is launched for, 0 for any.
    pub telegraph: u32,
    /// `beamDiffuseColor` / `missileDiffuseColor`, ARGB.
    pub beam_tint: u32,
    pub tint: u32,
    pub sounds: MissileSounds,
}

impl MissileRow {
    /// The kind it flies as: a type 1 is made a type 2 whose model is its beam (`FUN_14061a840`).
    pub fn flies_as(&self) -> u32 {
        if self.kind == 1 { 2 } else { self.kind }
    }

    /// Its projectile's model, `None` for a beam alone (a type 1's model is its beam).
    pub fn projectile(&self) -> Option<&Arc<str>> {
        (self.kind != 1 && !self.model.is_empty()).then_some(&self.model)
    }

    /// Its beam's model.
    pub fn beam_model(&self) -> Option<&Arc<str>> {
        let beam = if self.kind == 1 { &self.model } else { &self.beam };
        (!beam.is_empty()).then_some(beam)
    }

    /// Whether it has a beam: types 1 and 3, and a type 2 with a `beamPath` (`FUN_14061a840`).
    pub fn has_beam(&self) -> bool {
        self.kind != 2 || !self.beam.is_empty()
    }

    /// The time it ends after, ms: `duration` for one with a beam, unless 0 or −1 (`FUN_140623150`, §6.4). A
    /// projectile alone ignores it.
    pub fn timer_ms(&self) -> Option<u32> {
        (self.has_beam() && !matches!(self.duration_ms, 0 | -1)).then_some(self.duration_ms as u32)
    }

    /// Whether the cast's end ends it: flag 0x8, which types 1 and 3 always set (`FUN_140545d40`).
    pub fn cast_bound(&self) -> bool {
        self.flags & flags::CAST_BOUND != 0 || matches!(self.kind, 1 | 3)
    }

    /// Whether the cast's end ends it (`FUN_14053e1b0`, §6.10): cast-bound, a revolver, or a pure beam.
    pub fn ends_with_cast(&self) -> bool {
        let pure_beam =
            self.kind == 2 && self.model.is_empty() && !self.beam.is_empty() && matches!(self.duration_ms, 0 | -1);
        self.cast_bound() || self.kind == 3 || pure_beam
    }

    /// Whether it launches in phase `phase` (`cast + 0x1b0`, the `0x07F4.phase`; −1 before any): `phaseFlags`
    /// `0xFFFFFFFF` or its bit set (`FUN_1405458e0`).
    pub fn in_phase(&self, phase: i32) -> bool {
        self.phase_flags == u32::MAX || (self.phase_flags >> (phase as u32 & 31)) & 1 != 0
    }

    /// `scale` and `endScale`, both 1 when both are 0 (`FUN_14061a840`).
    pub fn scales(&self) -> (f32, f32) {
        if self.scale == 0.0 && self.end_scale == 0.0 { (1.0, 1.0) } else { (self.scale, self.end_scale) }
    }

    /// Its birth and death angles, radians, for draws `r` in `[0, 1)` (`FUN_1406008c0`).
    pub fn angles(&self, r: [f32; 2]) -> (f32, f32) {
        let pick = |[lo, hi]: [f32; 2], r: f32| (lo + (hi - lo) * r) * PI / 180.0;
        (pick(self.birth_angles, r[0]), pick(self.death_angles, r[1]))
    }

    /// The speed and acceleration it flies with, before the minimum flight time: a type 2 never decelerates, and
    /// one given neither accelerates at 5 m/s² (`FUN_14061a840`).
    pub fn motion(&self) -> (f32, f32) {
        if self.flies_as() != 2 {
            return (self.speed, self.acceleration);
        }
        let acc = self.acceleration.max(0.0);
        if self.speed == 0.0 && acc == 0.0 { (0.0, 5.0) } else { (self.speed, acc) }
    }
}

/// When a cast launches a row (`castStage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastStage {
    Go = 0,
    Start = 1,
}

#[derive(Debug, Clone, Default)]
struct SpellRows {
    /// Types 1..3, launched on start and go (descriptor `+0x54`).
    launched: Vec<Arc<MissileRow>>,
    /// The distance ahead of the origin unit a flag-0x400 missile flies to, `None` without an AoE-constraint row, when
    /// none is launched: **PROVISIONAL**, `Spell4AoeTargetConstraints.maxRange` (the client reads the float at `+4` of
    /// that row's cooked record, whose column was not traced, §6.2).
    ahead: Option<f32>,
}

/// Every spell's missiles, by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellMissiles {
    spells: HashMap<u32, SpellRows>,
}

impl SpellMissiles {
    /// Read `Spell4.tbl`, `Spell4ClientMissile.tbl` and `Spell4AoeTargetConstraints.tbl`.
    pub fn from_tbls(spell4: &Tbl, missile: &Tbl, constraints: &Tbl) -> Result<SpellMissiles, Error> {
        let rows = read_rows(missile)?;
        let m = |i: usize| column(spell4, ["spell4ClientMissileId00", "spell4ClientMissileId01", "spell4ClientMissileId02",
            "spell4ClientMissileId03", "spell4ClientMissileId04", "spell4ClientMissileId05"][i]);
        let ids = [m(0)?, m(1)?, m(2)?, m(3)?, m(4)?, m(5)?];
        let (id, constraint) = (column(spell4, "ID")?, column(spell4, "spell4AoeTargetConstraintsId")?);
        let (constraint_id, range) = (column(constraints, "ID")?, column(constraints, "maxRange")?);
        let ranges: HashMap<u32, f32> =
            (0..constraints.row_count).map(|r| (constraints.u32(r, constraint_id), constraints.f32(r, range))).collect();
        let mut spells = HashMap::new();
        for r in 0..spell4.row_count {
            // FUN_140568540: the type-0 rows go to the descriptor's other list (§6.2.1, not launched here).
            let launched: Vec<Arc<MissileRow>> = ids
                .iter()
                .filter_map(|&c| rows.get(&spell4.u32(r, c)))
                .filter(|row| row.kind != 0)
                .cloned()
                .collect();
            if launched.is_empty() {
                continue;
            }
            let ahead = ranges.get(&spell4.u32(r, constraint)).copied();
            spells.insert(spell4.u32(r, id), SpellRows { launched, ahead });
        }
        Ok(SpellMissiles { spells })
    }

    /// Built from rows, for tests: `(Spell4 id, its rows, its distance ahead)`.
    pub fn from_rows(rows: impl IntoIterator<Item = (u32, Vec<MissileRow>, f32)>) -> SpellMissiles {
        let spells = rows
            .into_iter()
            .map(|(id, rows, ahead)| {
                let launched = rows.into_iter().filter(|r| r.kind != 0).map(Arc::new).collect();
                (id, SpellRows { launched, ahead: Some(ahead) })
            })
            .collect();
        SpellMissiles { spells }
    }

    pub fn len(&self) -> usize {
        self.spells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spells.is_empty()
    }

    /// The rows a cast of `spell4_id` launches at `stage` in phase `phase` (`FUN_140546060`, `FUN_1405458e0`).
    pub fn launches(&self, spell4_id: u32, stage: CastStage, phase: i32) -> Vec<Arc<MissileRow>> {
        let Some(s) = self.spells.get(&spell4_id) else { return Vec::new() };
        s.launched
            .iter()
            .filter(|r| r.stage == stage as u32 && (1..=3).contains(&r.kind) && r.in_phase(phase))
            .cloned()
            .collect()
    }

    /// How far ahead of the origin unit a flag-0x400 missile of `spell4_id` flies (**PROVISIONAL**, §6.2), `None` when the
    /// spell has no AoE-constraint row and launches none (`FUN_1405458e0`).
    pub fn ahead(&self, spell4_id: u32) -> Option<f32> {
        self.spells.get(&spell4_id)?.ahead
    }
}

fn read_rows(t: &Tbl) -> Result<HashMap<u32, Arc<MissileRow>>, Error> {
    let c = |name| column(t, name);
    let (id, kind, stage, origin, target_flags) =
        (c("ID")?, c("missileType")?, c("castStage")?, c("originUnitEnum")?, c("targetFlags")?);
    let (model, fx, beam) = (c("modelPath")?, c("fxPath")?, c("beamPath")?);
    let (item_slot, item_side) = (c("itemSlot")?, c("costumeSide")?);
    let (att_caster, att_target) = (c("modelAttachmentIdCaster")?, c("modelAttachmentIdTarget")?);
    let (delay, event, flag, duration, frequency) =
        (c("clientDelay")?, c("modelEventIdDelayedBy")?, c("flags")?, c("duration")?, c("frequency")?);
    let (speed, acc) = (c("speedMps")?, c("accMpss")?);
    let (birth, death, traj) = (c("birthAnchorPath")?, c("deathAnchorPath")?, c("trajAnchorPath")?);
    let birth_ms = c("birthDuration")?;
    let birth_angles = [c("birthAnchorAngleMin")?, c("birthAnchorAngleMax")?];
    let death_angles = [c("deathAnchorAngleMin")?, c("deathAnchorAngleMax")?];
    let death_space = c("deathAnchorSpace")?;
    let (blend, traj_speed, parabola) =
        (c("trajPoseFullBlendDistance")?, c("trajAnchorPlaySpeed")?, c("parabolaHeightScale")?);
    let rotation = [c("rotateX")?, c("rotateY")?, c("rotateZ")?];
    let (scale, end_scale, phase) = (c("scale")?, c("endScale")?, c("phaseFlags")?);
    let telegraph = c("telegraphDamageIdAttach")?;
    let (beam_tint, tint) = (c("beamDiffuseColor")?, c("missileDiffuseColor")?);
    let sounds =
        [c("soundEventIdBirth")?, c("soundEventIdLoopStart")?, c("soundEventIdLoopStop")?, c("soundEventIdDeath")?];
    let path = |r: usize, col: usize| -> Arc<str> { t.str(r, col).into() };
    Ok((0..t.row_count)
        .map(|r| {
            let row = MissileRow {
                id: t.u32(r, id),
                kind: t.u32(r, kind),
                stage: t.u32(r, stage),
                origin: t.u32(r, origin),
                target_flags: t.u32(r, target_flags),
                model: path(r, model),
                fx: path(r, fx),
                beam: path(r, beam),
                item_slot: t.u32(r, item_slot) as u16,
                item_side: t.u32(r, item_side) as u8,
                attachment_caster: t.u32(r, att_caster) as u16,
                attachment_target: t.u32(r, att_target) as u16,
                delay_ms: t.u32(r, delay),
                event: t.u32(r, event),
                flags: t.u32(r, flag),
                duration_ms: t.u32(r, duration) as i32,
                frequency_ms: t.u32(r, frequency),
                // A UInt column, kept as one and converted where used (`FUN_14061a840`).
                speed: t.u32(r, speed) as f32,
                acceleration: t.f32(r, acc),
                birth_anchor: path(r, birth),
                death_anchor: path(r, death),
                trajectory_anchor: path(r, traj),
                birth_ms: t.f32(r, birth_ms),
                birth_angles: birth_angles.map(|col| t.f32(r, col)),
                death_angles: death_angles.map(|col| t.f32(r, col)),
                death_space: t.u32(r, death_space),
                pose_blend_distance: t.f32(r, blend),
                trajectory_speed: t.f32(r, traj_speed),
                parabola: t.f32(r, parabola),
                rotation: rotation.map(|col| t.f32(r, col)),
                scale: t.f32(r, scale),
                end_scale: t.f32(r, end_scale),
                phase_flags: t.u32(r, phase),
                telegraph: t.u32(r, telegraph),
                beam_tint: t.u32(r, beam_tint),
                tint: t.u32(r, tint),
                sounds: MissileSounds {
                    birth: t.u32(r, sounds[0]),
                    loop_start: t.u32(r, sounds[1]),
                    loop_stop: t.u32(r, sounds[2]),
                    death: t.u32(r, sounds[3]),
                },
            };
            (row.id, Arc::new(row))
        })
        .collect())
}

/// Where a missile ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Unit(u32),
    /// The point the origin unit faces at the spell's distance ahead (flag 0x400).
    Ahead(u32),
    /// The place the cast put a telegraph at (flag 0x1000), by its index in [`LaunchCast::telegraphs`].
    Telegraph(usize),
}

/// A telegraph the cast placed (`SpellPositionB`, `cast + 0x378`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelegraphPlace {
    /// Its `TelegraphDamage` row.
    pub id: u32,
    /// Matched against `targetFlags`.
    pub flags: u32,
    pub at: [f32; 3],
}

/// One missile a row launches: from where to where (`FUN_140545d40`'s origin and target).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub from: End,
    pub to: End,
}

/// The cast a row is launched for, as [`routes`] reads it.
#[derive(Debug, Clone, Copy, Default)]
pub struct LaunchCast<'a> {
    pub caster: u32,
    /// The cast's target (`cast + 0x158`), 0 for none.
    pub target: u32,
    /// The cast's target nodes (`cast + 0x48`).
    pub targets: &'a [u32],
    /// Where it put its telegraphs.
    pub telegraphs: &'a [TelegraphPlace],
    /// The local player.
    pub player: Option<u32>,
}

/// The missiles `row` launches for `cast` (`FUN_1405458e0`, `FUN_140545760`), those of units that exist (`exists`).
/// Flag 0x1000 launches one for each telegraph the cast placed whose flags match (**PROVISIONAL**: the telegraph's own
/// `phaseFlags`, which the client checks in a multi-phase cast, are not).
pub fn routes(row: &MissileRow, cast: &LaunchCast, exists: impl Fn(u32) -> bool) -> Vec<Route> {
    let mut out = Vec::new();
    let origin = match row.origin {
        0 => Some(cast.caster),
        1 => Some(cast.target),
        _ => None,
    }
    .filter(|&u| u != 0 && exists(u));
    let tf = row.target_flags;
    if row.flags & flags::PER_TELEGRAPH != 0 {
        let Some(origin) = origin else { return out };
        let wanted = |t: &TelegraphPlace| tf & t.flags != 0 && (row.telegraph == 0 || row.telegraph == t.id);
        let placed = cast.telegraphs.iter().enumerate().filter(|(_, t)| wanted(t));
        out.extend(placed.map(|(i, _)| Route { from: End::Unit(origin), to: End::Telegraph(i) }));
    } else if row.flags & flags::AHEAD != 0 {
        let Some(origin) = origin else { return out };
        if tf & target_flags::CASTER != 0 {
            // Flies back from the point to the origin unit.
            out.push(Route { from: End::Ahead(origin), to: End::Unit(origin) });
        } else {
            if row.flags & flags::MIN_FLIGHT_TIME != 0 {
                out = unit_targets(row, cast, origin, false, &exists);
                if !out.is_empty() {
                    return local_only(row, cast, out);
                }
            }
            out.push(Route { from: End::Unit(origin), to: End::Ahead(origin) });
        }
    } else if row.origin < 2 {
        let Some(origin) = origin else { return out };
        if tf & target_flags::CASTER != 0 && exists(cast.caster) {
            out.push(Route { from: End::Unit(origin), to: End::Unit(cast.caster) });
        }
        out.extend(unit_targets(row, cast, origin, true, &exists));
    } else {
        for &node in cast.targets.iter().filter(|&&n| n != cast.target && exists(n)) {
            if tf & target_flags::CASTER != 0 && exists(cast.caster) {
                out.push(Route { from: End::Unit(node), to: End::Unit(cast.caster) });
            }
            if tf & target_flags::CAST_TARGET != 0 && cast.target != 0 && exists(cast.target) {
                out.push(Route { from: End::Unit(node), to: End::Unit(cast.target) });
            }
        }
    }
    local_only(row, cast, out)
}

/// `FUN_140545760`: the cast's target (flag 2; with `to_self` false, not when it is the origin itself) and its other
/// target nodes (flag 4), never the origin, the cast's target when flag 2 served it, or the caster
/// (**PROVISIONAL**: unless `Spell4Base` flag `0x20000000`, not read here).
fn unit_targets(row: &MissileRow, cast: &LaunchCast, origin: u32, to_self: bool, exists: &impl Fn(u32) -> bool) -> Vec<Route> {
    let mut out = Vec::new();
    let tf = row.target_flags;
    let tried = tf & target_flags::CAST_TARGET != 0 && (to_self || cast.target != origin);
    if tried && cast.target != 0 && exists(cast.target) {
        out.push(Route { from: End::Unit(origin), to: End::Unit(cast.target) });
    }
    if tf & target_flags::OTHER_TARGETS != 0 {
        let served = |n: u32| tried && n == cast.target;
        let others = cast.targets.iter().filter(|&&n| n != origin && !served(n) && n != cast.caster);
        for &n in others.filter(|&&n| exists(n)) {
            out.push(Route { from: End::Unit(origin), to: End::Unit(n) });
        }
    }
    out
}

/// Flag 0x800: only the missiles the local player sends or takes (`FUN_140545d40`).
fn local_only(row: &MissileRow, cast: &LaunchCast, mut out: Vec<Route>) -> Vec<Route> {
    if row.flags & flags::LOCAL_ONLY != 0 {
        let unit = |e: End| match e {
            End::Unit(u) | End::Ahead(u) => Some(u),
            End::Telegraph(_) => None,
        };
        out.retain(|r| cast.player.is_some_and(|p| unit(r.from) == Some(p) || unit(r.to) == Some(p)));
    }
    out
}

/// The minimum flight time, seconds: the console value `FUN_140200220(0x4ab)`'s default (§6.5).
pub const MIN_FLIGHT_S: f32 = 0.1;

/// The speed a flag-0x40 missile flies `distance` with: no flight shorter than [`MIN_FLIGHT_S`] (`FUN_14061a840`).
pub fn floored_speed(speed: f32, distance: f32) -> f32 {
    // Stored back as the whole metres per second of the UInt column (`FUN_14061a840`).
    if distance < speed * MIN_FLIGHT_S { (distance / MIN_FLIGHT_S).max(1.0).trunc() } else { speed }
}

/// How far a missile moves this frame: `(speed + acc × t) × dt`, `t` the time in flight before it (§6.7).
pub fn step_length(speed: f32, acceleration: f32, t: f32, dt: f32) -> f32 {
    (speed + acceleration * t) * dt
}

/// How high an arc lifts a missile `t` seconds into a flight of `flight` seconds, its peak `peak`: the parabola
/// `(1 − (1 − 2t')²) × peak` over `t' = t / flight` clamped to `[0, 1]` (§6.7).
pub fn arc_lift(t: f32, flight: f32, peak: f32) -> f32 {
    let u = if flight > 0.0 { (t / flight).clamp(0.0, 1.0) } else { 1.0 };
    let v = 1.0 - 2.0 * u;
    (1.0 - v * v) * peak
}

/// The scale per metre from `scale` to `end_scale` over `distance` (`FUN_14061fdb0`).
pub fn scale_per_metre(scale: f32, end_scale: f32, distance: f32) -> f32 {
    if distance > 1e-5 { (end_scale - scale) / distance } else { 1e8 }
}

/// The scale `remaining` metres from the aim: `end_scale − remaining × per_metre`, moving only toward `end_scale`
/// from `last` (§6.7).
pub fn scale_at(last: f32, end_scale: f32, per_metre: f32, remaining: f32) -> f32 {
    let s = end_scale - remaining * per_metre;
    if per_metre >= 0.0 { s.clamp(last, end_scale.max(last)) } else { s.clamp(end_scale.min(last), last) }
}

/// The trajectory anchor's `Default_WalkBackwards` weight `d_start²`, `d_target²` metres from the ends:
/// `sqrt(min(d_start² / D², d_target² / D², 1))`, a second root with flag 0x20 (`FUN_140624cc0`).
pub fn pose_weight(d_start2: f32, d_target2: f32, blend_distance: f32, soft: bool) -> f32 {
    let inv = if blend_distance > 0.0 { 1.0 / (blend_distance * blend_distance) } else { f32::INFINITY };
    let w = (d_start2 * inv).min(d_target2 * inv).min(1.0).sqrt();
    if soft { w.sqrt() } else { w }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: u32, stage: u32) -> MissileRow {
        MissileRow { kind, stage, target_flags: 2, phase_flags: u32::MAX, model: "m".into(), ..Default::default() }
    }

    #[test]
    fn a_cast_launches_its_stage_and_phase() {
        let phased = MissileRow { phase_flags: 0b100, ..row(2, 0) };
        let m = SpellMissiles::from_rows([(7, vec![row(2, 1), row(0, 1), row(2, 0), phased], 0.0)]);
        assert_eq!(m.launches(7, CastStage::Start, -1).len(), 1);
        assert_eq!(m.launches(7, CastStage::Go, 0).len(), 1);
        assert_eq!(m.launches(7, CastStage::Go, 2).len(), 2);
        assert!(m.launches(8, CastStage::Go, 0).is_empty());
    }

    #[test]
    fn beams_and_revolvers_end_with_the_cast() {
        assert!(row(1, 0).cast_bound());
        assert!(!row(2, 0).ends_with_cast());
        let beam = MissileRow { model: "".into(), beam: "b".into(), duration_ms: -1, ..row(2, 0) };
        assert!(beam.ends_with_cast());
        // Only one with a beam has a timer, and not for a `duration` of 0 or −1.
        assert_eq!((beam.has_beam(), beam.timer_ms()), (true, None));
        assert_eq!(MissileRow { duration_ms: 1500, ..beam.clone() }.timer_ms(), Some(1500));
        assert_eq!(MissileRow { duration_ms: 1500, ..row(2, 0) }.timer_ms(), None);
        assert_eq!(MissileRow { duration_ms: 1500, ..row(3, 0) }.timer_ms(), Some(1500));
        let typed = MissileRow { beam: "".into(), ..row(1, 0) };
        assert_eq!((typed.flies_as(), typed.projectile(), typed.beam_model().map(|b| &**b)), (2, None, Some("m")));
    }

    #[test]
    fn one_missile_flies_to_each_telegraph_placed() {
        let place = |id, flags| TelegraphPlace { id, flags, at: [0.0; 3] };
        let telegraphs = [place(133, 2), place(125, 1), place(2169, 2)];
        let cast = LaunchCast { caster: 1, target: 1, telegraphs: &telegraphs, ..LaunchCast::default() };
        // As row 3998: with flag 0x400 too, still only to the telegraphs.
        let each = MissileRow { flags: flags::PER_TELEGRAPH | flags::AHEAD, ..row(2, 0) };
        let to = |r: &MissileRow, cast| routes(r, cast, |_| true).iter().map(|r| r.to).collect::<Vec<_>>();
        assert_eq!(to(&each, &cast), [End::Telegraph(0), End::Telegraph(2)]);
        assert_eq!(to(&MissileRow { telegraph: 2169, ..each.clone() }, &cast), [End::Telegraph(2)]);
        assert!(to(&each, &LaunchCast { telegraphs: &[], ..cast }).is_empty());
    }

    #[test]
    fn routes_follow_the_target_flags() {
        let all = |_| true;
        let cast = LaunchCast { caster: 1, target: 2, targets: &[2, 3, 1], telegraphs: &[], player: Some(1) };
        let to = |r: &[Route]| r.iter().map(|r| r.to).collect::<Vec<_>>();
        assert_eq!(to(&routes(&row(2, 1), &cast, all)), [End::Unit(2)]);
        let wide = MissileRow { target_flags: 1 | 4, ..row(2, 1) };
        // Without flag 2 the cast's target is one of flag 4's nodes.
        assert_eq!(to(&routes(&wide, &cast, all)), [End::Unit(1), End::Unit(2), End::Unit(3)]);
        let both = MissileRow { target_flags: 2 | 4, ..row(2, 1) };
        assert_eq!(to(&routes(&both, &cast, all)), [End::Unit(2), End::Unit(3)]);
        let ahead = MissileRow { flags: flags::AHEAD, ..row(2, 1) };
        assert_eq!(routes(&ahead, &cast, all), [Route { from: End::Unit(1), to: End::Ahead(1) }]);
        // Flag 0x40 tries the target first, but not the caster's own self as its target.
        let first = MissileRow { flags: flags::AHEAD | flags::MIN_FLIGHT_TIME, ..row(2, 1) };
        assert_eq!(to(&routes(&first, &cast, all)), [End::Unit(2)]);
        let on_self = LaunchCast { target: 1, ..cast };
        assert_eq!(to(&routes(&first, &on_self, all)), [End::Ahead(1)]);
        assert_eq!(to(&routes(&row(2, 1), &on_self, all)), [End::Unit(1)]);
        let from_target = MissileRow { origin: 1, target_flags: 1, ..row(2, 1) };
        assert_eq!(routes(&from_target, &cast, all), [Route { from: End::Unit(2), to: End::Unit(1) }]);
        // A target not in the world gets none.
        assert!(routes(&row(2, 1), &cast, |u| u != 2).is_empty());
        let others = LaunchCast { player: Some(9), ..cast };
        assert!(routes(&MissileRow { flags: flags::LOCAL_ONLY, ..row(2, 1) }, &others, all).is_empty());
    }

    #[test]
    fn flight_numbers() {
        assert_eq!(floored_speed(125.0, 5.0), 50.0);
        assert_eq!(floored_speed(125.0, 50.0), 125.0);
        assert_eq!(floored_speed(125.0, 0.01), 1.0);
        assert_eq!(step_length(10.0, 2.0, 1.0, 0.5), 6.0);
        assert_eq!(arc_lift(0.5, 1.0, 4.0), 4.0);
        assert_eq!(arc_lift(0.0, 1.0, 4.0), 0.0);
        assert_eq!(arc_lift(2.0, 1.0, 4.0), 0.0);
        assert!((arc_lift(0.25, 1.0, 4.0) - 3.0).abs() < 1e-6);
        let per = scale_per_metre(1.0, 2.0, 10.0);
        assert_eq!(scale_at(1.0, 2.0, per, 5.0), 1.5);
        // It never shrinks back.
        assert_eq!(scale_at(1.5, 2.0, per, 8.0), 1.5);
        assert_eq!(pose_weight(100.0, 400.0, 20.0, false), 0.5);
        assert_eq!(pose_weight(1e6, 1e6, 20.0, false), 1.0);
        assert!((pose_weight(100.0, 400.0, 20.0, true) - 0.5f32.sqrt()).abs() < 1e-6);
        let r = MissileRow { kind: 2, birth_angles: [0.0, 90.0], ..Default::default() };
        assert!((r.angles([1.0, 0.0]).0 - PI / 2.0).abs() < 1e-6);
        assert_eq!(r.motion(), (0.0, 5.0));
        assert_eq!(r.scales(), (1.0, 1.0));
    }
}
