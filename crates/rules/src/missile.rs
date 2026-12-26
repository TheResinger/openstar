//! The client's missiles (`CSpellMissile`), as `spec/rules/spell-visuals-and-beams.md` §6 specifies them: the
//! `Spell4ClientMissile.tbl` rows a spell launches (§6.1, `FUN_140568540`), which of them a cast's start or go
//! launches and between which units (§6.2, `FUN_140546060`, `FUN_1405458e0`, `FUN_140545760`), and the flight's
//! numbers (§6.5–6.7, `FUN_14061fdb0`, `FUN_14061b900`): its speed, arc, scale and trajectory pose weight, what a beam
//! plays when ([`beam_sequence`]) and the ring a unit's revolvers go round it in ([`Ring`], §6.9). Where the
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
/// The point of an anchor the fx model rides instead, when the anchor has it (§6.5).
pub const ANCHOR_FX_POINT: u16 = 21;
/// The bones of a beam's model that are put at its source and its target, by id (`FUN_14061f640`).
pub const BEAM_ENDS: [u16; 2] = [60, 61];
/// The geoset keys a missile's models show while it flies (`FUN_14061fdb0`).
pub const FLYING_KEYS: std::ops::RangeInclusive<u16> = 61..=64;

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
    /// The birth anchor turns as the origin unit does (`FUN_14061b900`, phase 0).
    pub const BIRTH_FACES_AS_UNIT: u32 = 0x200;
    /// Fly to a point ahead of the origin unit.
    pub const AHEAD: u32 = 0x400;
    /// Only the local player's own missiles.
    pub const LOCAL_ONLY: u32 = 0x800;
    /// One missile per telegraph of the cast.
    pub const PER_TELEGRAPH: u32 = 0x1000;
    /// `birthDuration` is the cast time.
    pub const BIRTH_IS_CAST_TIME: u32 = 0x2000;
    /// The birth anchor stands in the origin bone's frame instead of facing the target.
    pub const BIRTH_ON_BONE: u32 = 0x4000;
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

/// A `MissileRevolverTrack.tbl` row: the ring a revolver goes round a unit in.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Track {
    pub id: u32,
    /// In hit radii of the unit.
    pub radius: f32,
    /// Turns a second.
    pub speed: f32,
    /// What each revolver more on the ring multiplies its speed and the revolvers' size by.
    pub speed_multiplier: f32,
    pub scale_multiplier: f32,
    /// `modelAttachmentIdHeight`: the unit's point the ring is round.
    pub attachment: u16,
}

/// What a revolver launches at the unit it goes round, over and over (`FUN_140623d40`).
#[derive(Debug, Clone, PartialEq)]
pub struct Nested {
    pub row: Arc<MissileRow>,
    /// `revolverNestedMissileInitDelay` and `...SubDelay`.
    pub first_ms: u32,
    pub every_ms: u32,
    /// `revolverMissileImpactAssetPath`: the model shown on the unit when one of them ends.
    pub impact: Arc<str>,
}

/// A `Spell4ClientMissile.tbl` row, the columns the client reads (§6.1).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MissileRow {
    pub id: u32,
    /// `missileType`: 0 one the server times, 1 a beam, 2 a projectile (and beam), 3 a revolver.
    pub kind: u32,
    /// `castStage`: 1 launched on SpellStart, 0 on SpellGo.
    pub stage: u32,
    /// `originUnitEnum`: 0 the caster, 1 the cast's target.
    pub origin: u32,
    pub target_flags: u32,
    pub model: Arc<str>,
    pub fx: Arc<str>,
    pub beam: Arc<str>,
    /// `beamSource` / `beamTarget`: whether that end of the beam is on the projectile, not on the unit.
    pub beam_on_projectile: [bool; 2],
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
    /// `itemSlotIdObj` / `objCostumeSide`: the projectile is the model the origin unit holds there; slot 0 for none.
    pub object: (u16, u8),
    pub nested: Option<Nested>,
    pub track: Option<Track>,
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

    /// Its projectile's model, `None` for a beam alone (a type 1's model is its beam) and for one that is a held item.
    pub fn projectile(&self) -> Option<&Arc<str>> {
        (self.kind != 1 && self.object.0 == 0 && !self.model.is_empty()).then_some(&self.model)
    }

    /// Whether there is a missile at all: one with neither a model nor a beam is not made (`FUN_14061a840`).
    pub fn is_made(&self) -> bool {
        self.projectile().is_some() || self.beam_model().is_some() || (self.kind != 1 && self.object.0 != 0)
    }

    /// Its beam's model.
    pub fn beam_model(&self) -> Option<&Arc<str>> {
        let beam = if self.kind == 1 { &self.model } else { &self.beam };
        (!beam.is_empty()).then_some(beam)
    }

    /// The time its beam ends after, or a revolver, ms: `duration`, unless 0 or −1 (`FUN_140623150`, §6.4). A
    /// projectile alone ignores it.
    pub fn timer_ms(&self) -> Option<u32> {
        let timed = self.kind == 3 || self.beam_model().is_some();
        (timed && !matches!(self.duration_ms, 0 | -1)).then_some(self.duration_ms as u32)
    }

    /// How often the launch is repeated and until when, ms from the first (`FUN_140546060`): with
    /// `0 < frequency < duration`, but never a type 1.
    pub fn relaunch(&self) -> Option<(u32, u32)> {
        let (every, until) = (self.frequency_ms, self.duration_ms as u32);
        (self.kind != 1 && 0 < every && every < until).then_some((every, until))
    }

    /// The row as a cast of `cast_ms` launches it: with flag 0x2000 its birth takes the cast's time (`FUN_1406008c0`).
    pub fn for_cast(self: &Arc<Self>, cast_ms: u32) -> Arc<MissileRow> {
        if self.flags & flags::BIRTH_IS_CAST_TIME == 0 {
            return self.clone();
        }
        Arc::new(MissileRow { birth_ms: cast_ms as f32, ..(**self).clone() })
    }

    /// The row as a revolver launches it: `FUN_140623d40` copies neither its flags nor its turn, sizes, arc, tints and
    /// sounds.
    fn as_nested(&self) -> MissileRow {
        let (model, beam) = if self.kind == 1 { ("".into(), &self.model) } else { (self.model.clone(), &self.beam) };
        MissileRow {
            kind: 2, model, beam: beam.clone(), flags: 0, rotation: [0.0; 3], scale: 0.0, end_scale: 0.0, parabola: 0.0, tint: 0, beam_tint: 0, item_slot: 0,
            item_side: 0, object: (0, 0), sounds: MissileSounds::default(), ..self.clone()
        }
    }

    /// Whether a `0x07F4.missiles[]` record launches it: one flying to the cast's target by flag 2, to another unit
    /// by flag 4, or whatever its flags when `forced` (`FUN_1405450f0`).
    pub fn sent_to(&self, to_cast_target: bool, forced: bool) -> bool {
        let flag = if to_cast_target { target_flags::CAST_TARGET } else { target_flags::OTHER_TARGETS };
        self.kind == 0 && (forced || self.target_flags & flag != 0)
    }

    /// Whether the cast's end ends it: flag 0x8, which types 1 and 3 always set (`FUN_140545d40`).
    pub fn cast_bound(&self) -> bool {
        self.flags & flags::CAST_BOUND != 0 || matches!(self.kind, 1 | 3)
    }

    /// Whether the cast's end ends it (`FUN_14053e1b0`, §6.10): cast-bound, a revolver, or a pure beam.
    pub fn ends_with_cast(&self) -> bool {
        let pure_beam = self.flies_as() == 2 && self.projectile().is_none() && self.object.0 == 0
            && self.beam_model().is_some() && matches!(self.duration_ms, 0 | -1);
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
    /// Type 0, launched by the records of `0x07F4.missiles[]` (descriptor `+0x38`). Their births take
    /// `Spell4.minMissileSpeed`, as ms, whatever the row says (`FUN_1405450f0` writes it over the row's
    /// `birthDuration`).
    sent: Vec<Arc<MissileRow>>,
    /// The row of the spell's first slot as the table has it, whatever its type (descriptor `+0x38` or `+0x54`).
    first: Option<Arc<MissileRow>>,
    /// `Spell4.missileSpeed`, m/s: what a server would time them by.
    missile_speed: f32,
    /// `Spell4.minMissileSpeed` (descriptor `+0xa4`).
    min_missile_speed: f32,
    /// The distance ahead of the origin unit a flag-0x400 missile flies to, `None` without an AoE-constraint row, when
    /// none is launched: **PROVISIONAL**, `Spell4AoeTargetConstraints.maxRange` (the client reads the float at `+4` of
    /// that row's cooked record, whose column was not traced, §6.2).
    ahead: Option<f32>,
}

/// Every spell's missiles, by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellMissiles {
    spells: HashMap<u32, SpellRows>,
    /// Every row by its own id, for what launches one with no spell.
    rows: HashMap<u32, Arc<MissileRow>>,
}

impl SpellMissiles {
    /// Read `Spell4.tbl`, `Spell4ClientMissile.tbl`, `Spell4AoeTargetConstraints.tbl` and `MissileRevolverTrack.tbl`.
    pub fn from_tbls(spell4: &Tbl, missile: &Tbl, constraints: &Tbl, tracks: &Tbl) -> Result<SpellMissiles, Error> {
        let rows = read_rows(missile, &read_tracks(tracks)?)?;
        let m = |i: usize| column(spell4, ["spell4ClientMissileId00", "spell4ClientMissileId01", "spell4ClientMissileId02",
            "spell4ClientMissileId03", "spell4ClientMissileId04", "spell4ClientMissileId05"][i]);
        let ids = [m(0)?, m(1)?, m(2)?, m(3)?, m(4)?, m(5)?];
        let (id, constraint) = (column(spell4, "ID")?, column(spell4, "spell4AoeTargetConstraintsId")?);
        let (constraint_id, range) = (column(constraints, "ID")?, column(constraints, "maxRange")?);
        let ranges: HashMap<u32, f32> =
            (0..constraints.row_count).map(|r| (constraints.u32(r, constraint_id), constraints.f32(r, range))).collect();
        let (speed, least_speed) = (column(spell4, "missileSpeed")?, column(spell4, "minMissileSpeed")?);
        let mut spells = HashMap::new();
        for r in 0..spell4.row_count {
            // FUN_140568540: the type-0 rows go to the descriptor's other list (§6.2.1).
            let all = ids.iter().filter_map(|&c| rows.get(&spell4.u32(r, c))).cloned();
            let (sent, launched): (Vec<_>, Vec<_>) = all.partition(|row| row.kind == 0);
            if sent.is_empty() && launched.is_empty() {
                continue;
            }
            let min_missile_speed = spell4.u32(r, least_speed) as f32;
            let sent = sent.iter().map(|row| Arc::new(MissileRow { birth_ms: min_missile_speed, ..(**row).clone() })).collect();
            let first = rows.get(&spell4.u32(r, ids[0])).cloned();
            let ahead = ranges.get(&spell4.u32(r, constraint)).copied();
            let missile_speed = spell4.u32(r, speed) as f32;
            spells.insert(spell4.u32(r, id), SpellRows { launched, sent, first, missile_speed, min_missile_speed, ahead });
        }
        Ok(SpellMissiles { spells, rows })
    }

    /// Built from rows, for tests: `(Spell4 id, its rows, its distance ahead)`.
    pub fn from_rows(rows: impl IntoIterator<Item = (u32, Vec<MissileRow>, f32)>) -> SpellMissiles {
        let spells = rows
            .into_iter()
            .map(|(id, rows, ahead)| {
                let rows: Vec<_> = rows.into_iter().map(Arc::new).collect();
                let first = rows.first().cloned();
                let (sent, launched) = rows.into_iter().partition(|r| r.kind == 0);
                (id, SpellRows { launched, sent, first, missile_speed: 0.0, min_missile_speed: 0.0, ahead: Some(ahead) })
            })
            .collect();
        SpellMissiles { spells, rows: HashMap::new() }
    }

    pub fn row(&self, id: u32) -> Option<&Arc<MissileRow>> {
        self.rows.get(&id)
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

    /// The rows a `0x07F4.missiles[]` record of a cast of `spell4_id` may launch in phase `phase` (`FUN_1405450f0`; no
    /// `castStage` is asked for): those [`MissileRow::sent_to`] says.
    pub fn sent(&self, spell4_id: u32, phase: i32) -> Vec<Arc<MissileRow>> {
        let rows = self.spells.get(&spell4_id).map_or(&[][..], |s| &s.sent);
        rows.iter().filter(|r| r.in_phase(phase)).cloned().collect()
    }

    /// `Spell4.missileSpeed` of `spell4_id`, m/s, 0 without one: the client does not fly by it, but it tells how long
    /// a record of `0x07F4.missiles[]` would be given for a distance.
    pub fn missile_speed(&self, spell4_id: u32) -> f32 {
        self.spells.get(&spell4_id).map_or(0.0, |s| s.missile_speed)
    }

    /// How long what `spell4_id` launches takes over `distance` metres, as the impacts reckon with it (`FUN_140543460`): by
    /// the speed and the delays of the missile in the spell's first slot, whatever its type, and 0 without one. With
    /// `distance` `None`, for a unit there is not, only the delays count, and two units in one place take none.
    ///
    /// The client adds the spell's `minMissileSpeed` to the milliseconds as it is.
    pub fn arrival_ms(&self, spell4_id: u32, distance: Option<f32>) -> u32 {
        const SAME_PLACE: f32 = 1e-5;
        let Some((spell, row)) = self.spells.get(&spell4_id).and_then(|s| Some((s, s.first.as_ref()?))) else { return 0 };
        let flight = match distance {
            Some(d) if d < SAME_PLACE => return 0,
            Some(d) if row.speed as u32 != 0 => d / row.speed * 1000.0 + spell.min_missile_speed,
            _ => 0.0,
        };
        let birth = if row.stage == 0 { row.birth_ms } else { 0.0 };
        row.delay_ms + birth as u32 + flight as u32
    }

    /// How far ahead of the origin unit a flag-0x400 missile of `spell4_id` flies (**PROVISIONAL**, §6.2), `None` when the
    /// spell has no AoE-constraint row and launches none (`FUN_1405458e0`).
    pub fn ahead(&self, spell4_id: u32) -> Option<f32> {
        self.spells.get(&spell4_id)?.ahead
    }
}

fn read_tracks(t: &Tbl) -> Result<HashMap<u32, Track>, Error> {
    let c = |name| column(t, name);
    let (id, radius, speed) = (c("ID")?, c("radius")?, c("speed")?);
    let (faster, larger, attachment) = (c("speedMultiplier")?, c("scaleMultiplier")?, c("modelAttachmentIdHeight")?);
    let track = |r| Track {
        id: t.u32(r, id),
        radius: t.f32(r, radius),
        speed: t.f32(r, speed),
        speed_multiplier: t.f32(r, faster),
        scale_multiplier: t.f32(r, larger),
        attachment: t.u32(r, attachment) as u16,
    };
    Ok((0..t.row_count).map(track).map(|t| (t.id, t)).collect())
}

fn read_rows(t: &Tbl, tracks: &HashMap<u32, Track>) -> Result<HashMap<u32, Arc<MissileRow>>, Error> {
    let c = |name| column(t, name);
    let (id, kind, stage, origin, target_flags) =
        (c("ID")?, c("missileType")?, c("castStage")?, c("originUnitEnum")?, c("targetFlags")?);
    let (model, fx, beam) = (c("modelPath")?, c("fxPath")?, c("beamPath")?);
    let beam_on = [c("beamSource")?, c("beamTarget")?];
    let (item_slot, item_side) = (c("itemSlot")?, c("costumeSide")?);
    let (object_slot, object_side) = (c("itemSlotIdObj")?, c("objCostumeSide")?);
    let (first, every, nested) = (c("revolverNestedMissileInitDelay")?, c("revolverNestedMissileSubDelay")?,
        c("spell4ClientMissileIdNested")?);
    let (impact, track) = (c("revolverMissileImpactAssetPath")?, c("missileRevolverTrackId")?);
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
    let mut rows: HashMap<u32, Arc<MissileRow>> = (0..t.row_count)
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
                beam_on_projectile: beam_on.map(|col| t.u32(r, col) != 0),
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
                object: (t.u32(r, object_slot) as u16, t.u32(r, object_side) as u8),
                nested: None,
                track: tracks.get(&t.u32(r, track)).copied(),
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
        .collect();
    // A nested missile launches none of its own: only a type 3's row is asked for them, and none is nested in one.
    for r in 0..t.row_count {
        let Some(row) = rows.get(&t.u32(r, nested)).filter(|_| t.u32(r, kind) == 3).cloned() else { continue };
        let row = Arc::new(row.as_nested());
        let nested = Nested { row, first_ms: t.u32(r, first), every_ms: t.u32(r, every), impact: path(r, impact) };
        if let Some(revolver) = rows.get_mut(&t.u32(r, id)) {
            Arc::make_mut(revolver).nested = Some(nested);
        }
    }
    Ok(rows)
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

/// How far a missile moves this frame: `(speed + acc × t) × dt`, `t` the time in flight at its end (§6.7).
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
/// `sqrt(min(d_start² / D², d_target² / D², 1))`, a second root with flag 0x20 (`FUN_140624cc0`); 0 with a `D` of 0,
/// whose `1 / D²` the client keeps as 0 (`FUN_1406008c0`).
pub fn pose_weight(d_start2: f32, d_target2: f32, blend_distance: f32, soft: bool) -> f32 {
    let inv = inverse_square(blend_distance);
    let w = (d_start2 * inv).min(d_target2 * inv).min(1.0).sqrt();
    if soft { w.sqrt() } else { w }
}

/// Where a beam is in its sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeamStep {
    /// It starts (`FUN_14061fdb0`).
    Start,
    /// The missile reached its target, or its time is up while a projectile still flies (`FUN_14061b900`,
    /// `FUN_140623150`).
    Arrived,
    /// The cast ended (`FUN_140624200`).
    CastEnded,
    /// The sequence it played came to its end (`FUN_140624ab0`, `FUN_140624b60`, `FUN_140624c10`, `140624a90`).
    Played(u16),
}

/// The sequence a beam plays at `step`, of those its model `has` (`FUN_1406257a0`): its start once, then its stand
/// over and over; `Missile_Death_Begin` and then `Missile_Death_Loop` until its cast is `ending`; and
/// `Missile_Death_End`. `None`: it is over. After a start, an arrival or the cast's end only the beam goes; after a
/// sequence the whole missile does.
pub fn beam_sequence(step: BeamStep, ending: bool, has: impl Fn(u16) -> bool) -> Option<u16> {
    let order = [SEQ_MISSILE_START, SEQ_STAND, SEQ_MISSILE_DEATH_BEGIN, SEQ_MISSILE_DEATH_LOOP, SEQ_MISSILE_DEATH_END];
    let from = match step {
        BeamStep::Start => 0,
        BeamStep::Played(SEQ_MISSILE_START | SEQ_STAND) => 1,
        BeamStep::Arrived => 2,
        BeamStep::Played(SEQ_MISSILE_DEATH_BEGIN) => 3,
        BeamStep::Played(SEQ_MISSILE_DEATH_LOOP) if !ending => 3,
        BeamStep::CastEnded | BeamStep::Played(SEQ_MISSILE_DEATH_LOOP) => 4,
        BeamStep::Played(_) => return None,
    };
    order[from..].iter().copied().find(|&id| has(id))
}

/// How fast a revolver moves to its place among the others on its ring, radians a second (`DAT_140c4e6b0`), and the
/// ring's revolvers to their size, a second (`DAT_140c478e0`). The client has one for each graphics setting, all alike.
const RING_TURN: f32 = 4.0;
const RING_GROW: f32 = 1.0;

/// The ring the revolvers of one [`Track`] go round one unit in (unit `+0x16b8`, `FUN_14046bec0`).
#[derive(Debug, Clone, PartialEq)]
pub struct Ring {
    track: Track,
    /// How many are on it (`+0x08`), and how far it has turned (`+0x0c`), in turns.
    count: u32,
    turned: f32,
    /// Turns a second (`+0x10`).
    speed: f32,
    /// Their size and the size they grow to (`+0x14`, `+0x18`).
    scale: f32,
    scale_to: f32,
}

impl Ring {
    pub fn new(track: Track) -> Ring {
        Ring { track, count: 0, turned: 0.0, speed: track.speed, scale: 1.0, scale_to: 1.0 }
    }

    /// One more revolver on it (`FUN_14046bfe0`).
    pub fn add(&mut self) {
        self.count += 1;
        self.scale_to *= self.track.scale_multiplier;
        self.speed *= self.track.speed_multiplier;
    }

    /// One less (`FUN_14046c1b0`).
    pub fn remove(&mut self) {
        let undo = |v: f32, by: f32| if by == 0.0 { v } else { v / by };
        self.count = self.count.saturating_sub(1);
        self.scale_to = undo(self.scale_to, self.track.scale_multiplier);
        self.speed = undo(self.speed, self.track.speed_multiplier);
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Turn it by `dt` seconds (`FUN_140469650`).
    pub fn step(&mut self, dt: f32) {
        self.turned += self.speed * dt;
        self.scale = approach(self.scale, self.scale_to, RING_GROW * dt);
    }

    /// The angle the one `index` places after the newest goes to among them, radians.
    pub fn place(&self, index: u32) -> f32 {
        if self.count == 0 { 0.0 } else { index as f32 * 2.0 * PI / self.count as f32 }
    }

    /// How far the whole ring has turned, radians.
    pub fn angle(&self) -> f32 {
        self.turned * 2.0 * PI
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }
}

/// `angle`, a revolver's own on its ring, moved toward `to` for `dt` seconds (`FUN_14061b900`, missile `+0x5cc`).
pub fn ring_turn(angle: f32, to: f32, dt: f32) -> f32 {
    approach(angle, to, RING_TURN * dt)
}

/// `v` moved toward `to` by at most `by`.
fn approach(v: f32, to: f32, by: f32) -> f32 {
    v + (to - v).clamp(-by, by)
}

/// Whether a missile so far from the ends of its flight is near its target, where it leaves its trajectory anchor unless
/// flag 0x10 keeps it there (`FUN_140624cc0`, missile `+0x2b4`): within `D` of it and nearer it than its start.
pub fn leaves_trajectory(d_start2: f32, d_target2: f32, blend_distance: f32) -> bool {
    let inv = inverse_square(blend_distance);
    d_start2 * inv > d_target2 * inv && d_target2 * inv < 1.0
}

/// `trajPoseFullBlendDistance` as the missile keeps it: `1 / D²`, 0 for none.
fn inverse_square(distance: f32) -> f32 {
    if distance == 0.0 { 0.0 } else { 1.0 / (distance * distance) }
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
        assert_eq!((beam.beam_model().is_some(), beam.timer_ms()), (true, None));
        assert_eq!(MissileRow { duration_ms: 1500, ..beam.clone() }.timer_ms(), Some(1500));
        assert_eq!(MissileRow { duration_ms: 1500, ..row(2, 0) }.timer_ms(), None);
        assert_eq!(MissileRow { duration_ms: 1500, ..row(3, 0) }.timer_ms(), Some(1500));
        // The server's own has none without a beam either.
        assert_eq!(MissileRow { duration_ms: 1500, ..row(0, 0) }.timer_ms(), None);
        let typed = MissileRow { beam: "b".into(), ..row(1, 0) };
        assert_eq!((typed.flies_as(), typed.projectile(), typed.beam_model().map(|b| &**b)), (2, None, Some("m")));
    }

    #[test]
    fn only_what_has_a_model_or_a_beam_is_made() {
        let empty = MissileRow { model: "".into(), ..row(2, 0) };
        assert!(!empty.is_made() && row(1, 0).is_made() && row(3, 0).is_made());
        assert!(MissileRow { beam: "b".into(), ..empty.clone() }.is_made());
        // A type 1's beam is its model.
        assert!(!MissileRow { kind: 1, beam: "b".into(), ..empty.clone() }.is_made());
        let held = MissileRow { object: (20, 0), ..empty };
        assert!(held.is_made() && held.projectile().is_none());
    }

    #[test]
    fn a_launch_is_repeated_until_its_time_is_up() {
        let every = |kind, frequency_ms, duration_ms| MissileRow { frequency_ms, duration_ms, ..row(kind, 0) }.relaunch();
        assert_eq!(every(2, 166, 8000), Some((166, 8000)));
        assert_eq!(every(2, 500, -1), Some((500, u32::MAX)));
        assert_eq!((every(2, 500, 500), every(2, 0, 500), every(1, 166, 8000)), (None, None, None));
    }

    #[test]
    fn a_birth_may_take_the_cast() {
        let plain = Arc::new(MissileRow { birth_ms: 100.0, ..row(2, 1) });
        assert_eq!(plain.for_cast(1500).birth_ms, 100.0);
        let long = Arc::new(MissileRow { flags: flags::BIRTH_IS_CAST_TIME, ..(*plain).clone() });
        assert_eq!(long.for_cast(1500).birth_ms, 1500.0);
    }

    #[test]
    fn the_servers_records_launch_the_type_0_rows() {
        let phased = MissileRow { phase_flags: 0b10, ..row(0, 1) };
        let m = SpellMissiles::from_rows([(7, vec![row(2, 0), row(0, 0), phased], 0.0)]);
        assert_eq!((m.sent(7, 0).len(), m.sent(7, 1).len(), m.sent(8, 0).len()), (1, 2, 0));
        assert_eq!(m.launches(7, CastStage::Go, 1).len(), 1);
        let to_target = row(0, 0);
        assert!(to_target.sent_to(true, false) && !to_target.sent_to(false, false) && to_target.sent_to(false, true));
        let to_others = MissileRow { target_flags: target_flags::OTHER_TARGETS, ..row(0, 0) };
        assert!(!to_others.sent_to(true, false) && to_others.sent_to(false, false));
        assert!(!row(2, 0).sent_to(true, true));
    }

    #[test]
    fn a_beam_plays_what_it_has() {
        use BeamStep::*;
        let all = |_| true;
        assert_eq!(beam_sequence(Start, false, all), Some(546));
        assert_eq!(beam_sequence(Played(546), false, all), Some(150));
        assert_eq!(beam_sequence(Played(150), false, all), Some(150));
        assert_eq!(beam_sequence(Arrived, false, all), Some(2016));
        assert_eq!(beam_sequence(Played(2016), false, all), Some(2017));
        assert_eq!(beam_sequence(Played(2017), false, all), Some(2017));
        assert_eq!(beam_sequence(Played(2017), true, all), Some(2018));
        assert_eq!(beam_sequence(CastEnded, true, all), Some(2018));
        assert_eq!(beam_sequence(Played(2018), true, all), None);
        // Most have but a stand.
        let stand = |id| id == 150;
        assert_eq!(beam_sequence(Start, false, stand), Some(150));
        assert_eq!(beam_sequence(Played(150), false, stand), Some(150));
        assert_eq!((beam_sequence(Arrived, false, stand), beam_sequence(CastEnded, true, stand)), (None, None));
    }

    #[test]
    fn revolvers_spread_over_their_ring() {
        let track = Track { radius: 2.0, speed: 0.25, speed_multiplier: 2.0, scale_multiplier: 0.5, ..Track::default() };
        let mut ring = Ring::new(track);
        ring.add();
        assert_eq!(ring.place(0), 0.0);
        ring.add();
        assert_eq!(ring.place(1), PI);
        // Twice as fast for each, and half the size, which takes its time.
        ring.step(0.5);
        assert_eq!((ring.angle(), ring.scale()), (PI, 0.5));
        ring.remove();
        ring.step(0.25);
        assert_eq!((ring.angle(), ring.scale()), (1.25 * PI, 0.5));
        ring.remove();
        assert!(ring.is_empty());
        assert_eq!(ring_turn(0.0, PI, 0.5), 2.0);
        assert_eq!(ring_turn(3.0, 2.5, 0.5), 2.5);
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
        assert_eq!(pose_weight(1e6, 1e6, 0.0, false), 0.0);
        assert!(leaves_trajectory(900.0, 300.0, 20.0) && !leaves_trajectory(900.0, 500.0, 20.0));
        assert!(!leaves_trajectory(100.0, 300.0, 20.0) && !leaves_trajectory(900.0, 300.0, 0.0));
        assert!((pose_weight(100.0, 400.0, 20.0, true) - 0.5f32.sqrt()).abs() < 1e-6);
        let r = MissileRow { kind: 2, birth_angles: [0.0, 90.0], ..Default::default() };
        assert!((r.angles([1.0, 0.0]).0 - PI / 2.0).abs() < 1e-6);
        assert_eq!(r.motion(), (0.0, 5.0));
        assert_eq!(r.scales(), (1.0, 1.0));
    }

    #[test]
    fn what_a_missile_brings_waits_for_it_to_arrive() {
        // Telekinetic Strike's first sword: 125 m/s, launched on the go, its birth 1 ms.
        let sword = MissileRow { birth_ms: 1.0, speed: 125.0, ..row(2, 0) };
        let late = MissileRow { delay_ms: 40, stage: 0, ..sword.clone() };
        let spells = SpellMissiles::from_rows([(1, vec![late], 0.0), (2, vec![], 0.0)]);
        assert_eq!(spells.arrival_ms(1, Some(10.0)), 40 + 1 + 80);
        assert_eq!(spells.arrival_ms(1, None), 41, "a unit there is not");
        assert_eq!(spells.arrival_ms(1, Some(0.0)), 0);
        assert_eq!((spells.arrival_ms(2, Some(9.0)), spells.arrival_ms(3, Some(9.0))), (0, 0), "no missile");
        // One launched as the cast starts does not wait for its birth.
        let early = SpellMissiles::from_rows([(1, vec![MissileRow { stage: 1, ..sword }], 0.0)]);
        assert_eq!(early.arrival_ms(1, Some(10.0)), 80);
    }
}
