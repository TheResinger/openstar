//! The animations and sounds a spell plays on its caster and targets (`spec/rules/spell-animation.md`,
//! `spec/rules/audio.md` §8).
//!
//! `Spell4.spell4VisualGroupId` names a `Spell4VisualGroup`, whose `Spell4Visual` rows say when (a stage of the
//! cast) and on whom (`targetTypeFlags`) each `VisualEffect` plays. The effects of `visualType` 0, a model sequence
//! played on the unit itself, 2, one that moves the player's camera (`camera.md` §8), 5, an effect model held at one
//! of the unit's attachment points (§5), and 6, an effect model put in the world (§6), are kept here, and the sounds of
//! every type: beams and the other types are not.
//!
//! - [`SpellVisuals::start`]: 0x07FF SpellStart / 0x07FD SpellStartOwn (`FUN_140540c10`).
//! - [`SpellVisuals::go`]: 0x07F4 SpellGo (`FUN_140541130`).
//! - [`SpellVisuals::effect_on`]: a `VisualEffect` played by itself, not by a cast (`FUN_1405787d0`).
//! - [`SequenceRemap`]: the sequence a unit plays for one asked for, by its movement mode and weapon
//!   (`FUN_1401db470`).
//! - [`BonePriorities`]: which of several sequences playing at once moves each bone (`ModelBonePriority.tbl`,
//!   `FUN_1402eb270`).
//!
//! A row or effect with a `prerequisiteId` plays when the unit it is about has it (`FUN_140543630`, [`Passes`]).
//!
//! **PROVISIONAL**: the finish stages (3 and 6) and 0x0818's added targets play nothing. Of the rows that play at the cast's position
//! (`targetTypeFlags` 8) only the world models do, and of those at its telegraphs (0x10) nothing.

use std::collections::HashMap;
use std::sync::Arc;

use openstar_tables::format::Tbl;

use crate::{cast::method, column, Error, SpellCast};

/// `VisualEffect.flags`: the effect lasts until its cast ends it.
const EFFECT_PERSISTENT: u32 = 0x4;
/// `VisualEffect.flags`: the channel the sequence plays on is forced to the locally controlled one / kept off it.
const EFFECT_OWN_CHANNEL: u32 = 0x400;
const EFFECT_NOT_OWN_CHANNEL: u32 = 0x800;
/// `VisualEffect.flags`: the sequences are played as they are, not by the unit's weapon and mode.
const EFFECT_NO_REMAP: u32 = 0x1000;
/// `VisualEffect.flags`: the birth is sped up to end with the cast's bar.
const EFFECT_FIT_CAST: u32 = 0x80;
/// `VisualEffect.flags`: the effects on a unit with the same stop event sound one at a time.
const EFFECT_SOUND_SHARED: u32 = 0x2000;
/// `Spell4Visual.soundEventType00..05`: the sound is the impact table's / only the local player hears their own.
const SOUND_IMPACT: u32 = 0x1;
const SOUND_LOCAL_ONLY: u32 = 0x2;
/// `Spell4Visual.stageFlags`: a stage 2 row left out of the ordinary hits, and of the critical ones (`0x14056318f` and
/// `0x140563258`, where the group's rows are sorted into its lists).
const STAGE_ONLY_CRITICAL: u32 = 0x1;
const STAGE_NOT_CRITICAL: u32 = 0x2;
/// `Spell4Visual.stageFlags`: the target row plays on the cast's target whether or not it was hit. A world model is
/// put at the position the cast recorded for its unit ([`WorldAt::Recorded`]).
const STAGE_ALWAYS_ON_TARGET: u32 = 0x200;
/// `Spell4Visual.stageFlags`: the row waits for the spell's missile to reach its unit (`FUN_140543460`, [`Arrival`]).
const STAGE_ON_ARRIVAL: u32 = 0x10;
/// `Spell4Visual.stageFlags`: only for the local player's casts.
const STAGE_LOCAL_ONLY: u32 = 0x4000;
/// `Spell4Visual.stageFlags`: an effect model's offset is along the model's own axes, not the attachment point's
/// (`FUN_14054eb60`, record `[0xd]`; `FUN_14071cfe0`).
const STAGE_OFFSET_LOCAL: u32 = 0x2000;
/// `Spell4Visual.stageFlags`: an effect model's attach modes (record `+0xec`, `FUN_140543630`): stood off its point
/// toward the other unit's point (0x20, which wins) or away from it (0x40).
const STAGE_ATTACH_TOWARD: u32 = 0x20;
const STAGE_ATTACH_AWAY: u32 = 0x40;
/// `Spell4Visual.stageFlags`: with an attach mode, the model turns to face the other unit's point (record `[0x39]`).
const STAGE_AIM: u32 = 0x80;
/// `Spell4Visual.stageFlags`: without one, the model turns to face the cast's target (record `[0x3a]`).
const STAGE_FACE_TARGET: u32 = 0x400;

/// The stages of a cast, as `FUN_140542e20` counts them.
const STAGE_START: u32 = 1;
const STAGE_GO: u32 = 2;
const STAGE_GO_CRITICAL: u32 = 4;

/// `Default_Wound_R2L` and `Default_Wound_L2R`, which become the wound for the attacker's side ([`wound`]).
pub const SEQ_WOUND_R2L: u16 = 1472;
pub const SEQ_WOUND_L2R: u16 = 1473;

/// `VisualEffect.visualType`: a sequence on the unit, an effect model on one of its attachment points.
const TYPE_SEQUENCE: u32 = 0;
/// `VisualEffect.visualType`: a sequence of the camera's model.
const TYPE_CAMERA: u32 = 2;
const TYPE_MODEL: u32 = 5;
/// `VisualEffect.visualType`: an effect model put in the world.
const TYPE_WORLD_MODEL: u32 = 6;
/// `VisualEffect.flags`: an effect model plays no birth and death around its sequence though it carries both
/// (record `[0x10]`, `FUN_14071c4e0`).
const EFFECT_NO_BIRTH: u32 = 0x40;
/// `VisualEffect.flags`: the effect model keeps its own size whatever the size of the unit it is attached to; without
/// it, it takes the unit's (`FUN_14054eb60`, record `[0xe]`; `FUN_14071cfe0`).
const EFFECT_OWN_SIZE: u32 = 0x10;

/// A `VisualEffect` row of type 0.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct SequenceEffect {
    start_delay_ms: u32,
    /// `duration`, -1 for one the cast ends.
    duration_ms: i32,
    /// `modelSequenceIdTarget00..02`: the birth, the loop and the death.
    sequences: [u16; 3],
    /// `modelSequencePriority`, for one played by itself; a cast's have the spell's.
    priority: u32,
    flags: u32,
}

/// A `VisualEffect` row of type 2 (`FUN_1405787d0`, case 2 → `FUN_1405767d0`).
///
/// Left out are its `data00` to `data02`, how slowly the camera's angles ease meanwhile and how long that takes to come
/// and go (`0x14071b480`), which no row has, and its `modelSequencePriority` among those that ask for it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CameraEffect {
    start_delay_ms: u32,
    duration_ms: i32,
    /// `modelSequenceIdTarget00`.
    sequence: u16,
    /// `data03` and `data04`.
    range: [f32; 2],
    flags: u32,
}

/// A `VisualEffect` row of type 5 (`FUN_140543630` → `FUN_140578460` → `FUN_140576bf0`) or 6 (→ `FUN_140576e50`).
#[derive(Debug, Clone, PartialEq)]
struct ModelEffect {
    start_delay_ms: u32,
    duration_ms: i32,
    path: Arc<str>,
    attachment: u16,
    /// `modelItemSlot`, `modelItemCostumeSide`.
    item_slot: u16,
    item_side: u8,
    /// `modelSequenceIdTarget00`, 0 for none.
    sequence: u16,
    scale: f32,
    rotation: [f32; 3],
    /// `particleDiffuseColor`, `0xAARRGGBB`.
    tint: u32,
    flags: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum Effect {
    Sequence(SequenceEffect),
    Camera(CameraEffect),
    Model(ModelEffect),
    /// Type 6.
    World(ModelEffect),
}

impl Effect {
    fn start_delay_ms(&self) -> u32 {
        match self {
            Effect::Sequence(e) => e.start_delay_ms,
            Effect::Camera(e) => e.start_delay_ms,
            Effect::Model(e) | Effect::World(e) => e.start_delay_ms,
        }
    }
}

/// The event of one of an effect's sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundSource {
    /// A `SoundEvent` id.
    Event(u32),
    /// The [`ImpactSounds`](crate::unit_sound::ImpactSounds) entry for what hits and what is hit (`SoundImpactDescription` ids). 0 is for the caster's
    /// own and the target's own.
    Impact { origin: u32, target: u32 },
}

/// One of an effect's sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundCue {
    pub source: SoundSource,
    /// How long after the effect starts it plays.
    pub offset_ms: u32,
    /// Only heard when the local player is the caster.
    pub local_only: bool,
}

/// The sounds of a `VisualEffect` (`FUN_140719510`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectSounds {
    /// `soundEventId00..05`.
    pub cues: Vec<SoundCue>,
    /// `soundEventIdStop`, posted when the effect ends, 0 for none.
    pub stop: u32,
    /// One play at a time for each unit and stop event: the next waiting takes over.
    pub shared: bool,
}

/// A `VisualEffect` row of any type as its sounds see it: its times and its sounds.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SoundEffect {
    pub(crate) start_delay_ms: u32,
    /// `duration`, `None` until the cast ends it.
    pub(crate) duration_ms: Option<u32>,
    pub(crate) sounds: Option<Arc<EffectSounds>>,
}

/// The sounds a `Spell4Visual` row or a primary effect plays, with the times of the effect they are played for.
#[derive(Debug, Clone, PartialEq)]
struct RowSounds {
    start_delay_ms: u32,
    duration_ms: Option<u32>,
    sounds: Arc<EffectSounds>,
}

/// A `Spell4Visual` row with such an effect, or with sounds.
#[derive(Debug, Clone, PartialEq)]
struct VisualRow {
    on: u32,
    stage: u32,
    stage_flags: u32,
    /// `modelEventIdDelay`: the moment of the caster's animation it waits for.
    event: u32,
    pre_delay_ms: u32,
    phases: u32,
    /// `modelOffsetX/Y/Z` and `modelScale`, for an effect model (`FUN_1405620a0`).
    offset: [f32; 3],
    scale: f32,
    /// `modelAttachmentIdCaster`: the other unit's point an attach mode works from.
    other_attachment: u16,
    effect: Option<Effect>,
    sounds: Option<RowSounds>,
    gates: Gates,
}

/// The `Prerequisite.tbl` rows an effect asks for (`FUN_140543630`), 0 for none: `VisualEffect.prerequisiteId` of the unit
/// it plays on, `Spell4Visual.prerequisiteId` of the unit it works from (of the first for a spell on oneself).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Gates {
    unit: u32,
    other: u32,
}

/// Whether a unit (0 for none) has a prerequisite.
pub type Passes<'a> = dyn Fn(u32, u32) -> bool + 'a;

/// How many ms the cast's missile takes to a unit from another, 0 for none (`FUN_140543460`): the unit a row plays on and
/// the one it works from, either 0 for none.
pub type Arrival<'a> = dyn Fn(u32, u32) -> u32 + 'a;

impl Gates {
    fn open(self, passes: &Passes, unit: u32, other: u32) -> bool {
        (self.unit == 0 || passes(unit, self.unit)) && (self.other == 0 || passes(other, self.other))
    }
}

/// One sequence effect to play on a unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequencePlay {
    pub unit: u32,
    /// The birth, the loop and the death, 0 for none.
    pub sequences: [u16; 3],
    pub delay_ms: u32,
    /// A `ModelEvent` id whose time in the caster's own animation ([`SpellVisuals::event_sequence`]) adds to the
    /// delay, 0 for none.
    pub event: u32,
    /// How long it plays, `None` until its cast ends it.
    pub duration_ms: Option<u32>,
    /// On the unit's own action channel (4) rather than the one others' spells use (5).
    pub own_channel: bool,
    /// Which play wins a channel, the higher first.
    pub priority: u32,
    /// Whether the sequences go through [`SequenceRemap`].
    pub remap: bool,
    /// Whether the birth plays fast enough to fit in the cast's duration.
    pub fit_cast: bool,
}

/// One effect on the player's camera, a sequence of its model (`FUN_1405767d0`, `spec/rules/camera.md` §8).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPlay {
    pub unit: u32,
    pub sequence: u16,
    pub delay_ms: u32,
    /// As [`SequencePlay::event`] and [`SequencePlay::duration_ms`].
    pub event: u32,
    pub duration_ms: Option<u32>,
    /// `data03` and `data04`: how far from [`unit`](Self::unit) the player may be, from the one and nearer than the
    /// other. Without the other it is for the camera of that unit's own player.
    pub range: [f32; 2],
}

impl CameraPlay {
    /// Whether it moves the camera of a player, `own` if its unit is theirs, else `distance` metres from that unit.
    pub fn reaches(&self, own: bool, distance: Option<f32>) -> bool {
        let [near, far] = self.range;
        if far <= 1e-5 { own } else { distance.is_some_and(|d| near <= d && d < far) }
    }
}

/// One effect model to hold at a unit's attachment point (`FUN_140576bf0`, spec §5).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPlay {
    pub unit: u32,
    /// `modelAssetPath`, as the table writes it.
    pub path: Arc<str>,
    /// `modelAttachmentId`: the `ModelAttachment` id of the unit's point.
    pub attachment: u16,
    /// `modelItemSlot` (`+0xd4`): the `ItemSlot` whose item model holds the point instead of the unit's own model,
    /// 0 for none (`FUN_14071ccd0`; spec `spell-animation.md` §5).
    pub item_slot: u16,
    /// `modelItemCostumeSide` (`+0xd8`): which of the slot's item models, 0 the right hand's, 1 the left's.
    pub item_side: u8,
    /// `modelSequenceIdTarget00`: the model's sequence, 0 for `Default_Stand` (150) (`FUN_14071c0b0`).
    pub sequence: u16,
    /// Whether the model plays its birth and death (1334 and 165) around it when it carries both: without
    /// [`EFFECT_NO_BIRTH`] (`FUN_14071c4e0`).
    pub birth: bool,
    pub delay_ms: u32,
    /// As [`SequencePlay::event`].
    pub event: u32,
    /// How long it plays: `Some(0)` its sequence once, `None` until its cast ends.
    pub duration_ms: Option<u32>,
    /// The `VisualEffect` row's `modelScale` times the `Spell4Visual` row's (`FUN_1405620a0`).
    pub scale: f32,
    /// `modelRotationX/Y/Z`, degrees: `FUN_1405620a0` turns them into radians.
    pub rotation: [f32; 3],
    /// Whether it takes the unit's size: without [`EFFECT_OWN_SIZE`].
    pub unit_scale: bool,
    /// The `Spell4Visual` row's `modelOffsetX/Y/Z`, added to the model's place.
    pub offset: [f32; 3],
    /// Whether [`offset`](Self::offset) is along the model's own turned and scaled axes ([`STAGE_OFFSET_LOCAL`])
    /// rather than the attachment point's.
    pub offset_local: bool,
    /// How the model stands at its point (`stageFlags` 0x20 / 0x40).
    pub attach: Attach,
    /// With an attach mode, whether it faces the other unit's point ([`STAGE_AIM`]); without one, whether it faces
    /// the cast's target ([`STAGE_FACE_TARGET`]).
    pub aim: bool,
    pub face_target: bool,
    /// The other unit (`FUN_140543630`'s seventh argument): the caster, for what plays on a target; 0 for what
    /// plays on the caster.
    pub other: u32,
    /// `modelAttachmentIdCaster`: the other unit's point.
    pub other_attachment: u16,
    /// The cast's target (`cast + 0x158`).
    pub target: u32,
    /// `particleDiffuseColor`, `0xAARRGGBB`: with a zero alpha byte the particles keep their colours, else they
    /// are drawn grey and tinted (`FUN_14071cc50`; spec `particles.md` §9.3).
    pub tint: u32,
}

/// One effect model to put in the world (`FUN_140576e50`, spec §6): placed once, it stays there whatever its unit does.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldModelPlay {
    /// What it plays, and on whom.
    pub model: ModelPlay,
    pub at: WorldAt,
}

/// Where a world model is put (`FUN_140543630`, case 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldAt {
    /// At its unit's attachment point, as it stands when the effect starts.
    Point,
    /// At the position the cast started with, turned by the cast's yaw.
    Cast,
    /// At that position, turned as its unit stands: the target of a spell cast at a place.
    CastAsUnit,
    /// At the position the cast recorded for its unit (`SpellPositionA`, `cast + 0x350`); with none it plays nothing.
    Recorded,
}

/// How an effect model stands at its unit's point (`FUN_14071cfe0`, record `+0xec`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Attach {
    /// At the point, turned with it.
    #[default]
    Point,
    /// At the point's position, moved by the unit's reach toward the other unit's point (1) or away from it (2), and
    /// not turned with the point.
    Toward,
    Away,
}

/// An effect's sounds to play on a unit.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundPlay {
    pub unit: u32,
    pub sounds: Arc<EffectSounds>,
    /// [`SequencePlay::delay_ms`], [`SequencePlay::event`] and [`SequencePlay::duration_ms`].
    pub delay_ms: u32,
    pub event: u32,
    pub duration_ms: Option<u32>,
}

/// What a cast plays on one unit.
#[derive(Debug, Clone, PartialEq)]
pub enum VisualPlay {
    Sequence(SequencePlay),
    Camera(CameraPlay),
    Model(ModelPlay),
    World(WorldModelPlay),
    Sound(SoundPlay),
}

/// A cast as its visuals see it.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisualCast {
    pub spell4_id: u32,
    pub caster: u32,
    pub target: u32,
    /// How many SpellGos it has had, the one being played included (`cast + 0x190`).
    pub executions: u32,
    /// Whether the caster is the local player.
    pub local: bool,
    /// `cast + 0x348`: the `Spell4VisualGroup` it shows, where that is not the spell's own (a creature's
    /// `spell4VisualGroupIdActivateSpell`, `FUN_14053d1f0`); 0 for the spell's.
    pub visual_group: u32,
}

/// One target of a SpellGo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitTarget {
    pub unit: u32,
    pub flags: u8,
    /// `Spell4HitResults`: 1 a critical hit.
    pub hit_kind: u8,
}

#[derive(Debug, Clone, Default)]
struct VisualGroup {
    primary: Option<Effect>,
    primary_sounds: Option<RowSounds>,
    primary_gate: u32,
    rows: Vec<VisualRow>,
}

/// The tables [`SpellVisuals::from_tbls`] reads.
pub struct SpellVisualTables<'a> {
    pub spell4: &'a Tbl,
    pub spell4_base: &'a Tbl,
    pub visual_group: &'a Tbl,
    pub visual: &'a Tbl,
    pub effect: &'a Tbl,
}

/// Every spell's sequence and model effects and sounds, by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellVisuals {
    groups: HashMap<u32, VisualGroup>,
    /// `Spell4` id → (group, `modelSequencePriorityCaster`, `modelSequencePriorityTarget`). The group is not
    /// there when it plays no sequence, model or sound.
    spells: HashMap<u32, (u32, u32, u32)>,
    /// The `VisualEffect` rows by id, for those played by themselves ([`SpellVisuals::effect_on`]).
    effects: HashMap<u32, Effect>,
    sound_effects: HashMap<u32, SoundEffect>,
    /// The `prerequisiteId` of those with one.
    prerequisites: HashMap<u32, u32>,
}

/// The `VisualEffect` rows with a `prerequisiteId`, and that.
fn read_gates(e: &Tbl) -> Result<HashMap<u32, u32>, Error> {
    let (id, prerequisite) = (column(e, "ID")?, column(e, "prerequisiteId")?);
    Ok((0..e.row_count).map(|r| (e.u32(r, id), e.u32(r, prerequisite))).filter(|gate| gate.1 != 0).collect())
}

/// Every `VisualEffect` row's times and sounds by its id. **PROVISIONAL**: but for those with a `prerequisiteId`.
pub(crate) fn read_effects(e: &Tbl) -> Result<HashMap<u32, SoundEffect>, Error> {
    let (mut effects, gates) = (read_all_effects(e)?, read_gates(e)?);
    effects.retain(|id, _| !gates.contains_key(id));
    Ok(effects)
}

fn read_all_effects(e: &Tbl) -> Result<HashMap<u32, SoundEffect>, Error> {
    let (id, delay, duration, flags) =
        (column(e, "ID")?, column(e, "startDelay")?, column(e, "duration")?, column(e, "flags")?);
    let sounds = [0, 1, 2, 3, 4, 5]
        .map(|i| (e.column_index(&format!("soundEventId{i:02}")), e.column_index(&format!("soundEventOffset{i:02}"))));
    let sound_stop = e.column_index("soundEventIdStop");
    let effects = (0..e.row_count)
        .map(|r| {
            let flags = e.u32(r, flags);
            let uint = |c: Option<usize>| c.map_or(0, |c| e.u32(r, c));
            let cue = |event, offset| SoundCue {
                source: SoundSource::Event(uint(event)),
                offset_ms: uint(offset),
                local_only: false,
            };
            // All six are kept, the row's `soundEventType00..05` being about them by their place.
            let mut cues: Vec<SoundCue> = sounds.iter().map(|&(event, offset)| cue(event, offset)).collect();
            while cues.last().is_some_and(|c| c.source == SoundSource::Event(0)) {
                cues.pop();
            }
            let sounds = EffectSounds { cues, stop: uint(sound_stop), shared: flags & EFFECT_SOUND_SHARED != 0 };
            let duration = e.u32(r, duration);
            let effect = SoundEffect {
                start_delay_ms: e.u32(r, delay),
                duration_ms: (flags & EFFECT_PERSISTENT == 0 && duration != u32::MAX).then_some(duration),
                sounds: (!sounds.cues.is_empty() || sounds.stop != 0).then(|| Arc::new(sounds)),
            };
            (e.u32(r, id), effect)
        })
        .collect();
    Ok(effects)
}

impl SoundEffect {
    fn row_sounds(&self) -> Option<RowSounds> {
        let sounds = self.sounds.clone()?;
        Some(RowSounds { start_delay_ms: self.start_delay_ms, duration_ms: self.duration_ms, sounds })
    }
}

impl SpellVisuals {
    pub fn from_tbls(t: SpellVisualTables) -> Result<SpellVisuals, Error> {
        let e = t.effect;
        let gates = read_gates(e)?;
        let sound_effects = read_all_effects(e)?;
        let (id, kind, delay, duration, flags) = (
            column(e, "ID")?,
            column(e, "visualType")?,
            column(e, "startDelay")?,
            column(e, "duration")?,
            column(e, "flags")?,
        );
        let targets = [
            column(e, "modelSequenceIdTarget00")?,
            column(e, "modelSequenceIdTarget01")?,
            column(e, "modelSequenceIdTarget02")?,
        ];
        let sequence_priority = e.column_index("modelSequencePriority");
        let range = [e.column_index("data03"), e.column_index("data04")];
        let (path, attachment, scale) =
            (column(e, "modelAssetPath")?, column(e, "modelAttachmentId")?, column(e, "modelScale")?);
        let rotation = [column(e, "modelRotationX")?, column(e, "modelRotationY")?, column(e, "modelRotationZ")?];
        let tint = column(e, "particleDiffuseColor")?;
        let (item_slot, item_side) = (column(e, "modelItemSlot")?, column(e, "modelItemCostumeSide")?);
        let effects: HashMap<u32, Effect> = (0..e.row_count)
            .filter_map(|r| {
                let effect = match e.u32(r, kind) {
                    TYPE_SEQUENCE => Effect::Sequence(SequenceEffect {
                        start_delay_ms: e.u32(r, delay),
                        duration_ms: e.u32(r, duration) as i32,
                        sequences: targets.map(|c| e.u32(r, c) as u16),
                        priority: sequence_priority.map_or(0, |c| e.u32(r, c)),
                        flags: e.u32(r, flags),
                    }),
                    TYPE_CAMERA => Effect::Camera(CameraEffect {
                        start_delay_ms: e.u32(r, delay),
                        duration_ms: e.u32(r, duration) as i32,
                        sequence: e.u32(r, targets[0]) as u16,
                        range: range.map(|c| c.map_or(0.0, |c| e.f32(r, c))),
                        flags: e.u32(r, flags),
                    }),
                    kind @ (TYPE_MODEL | TYPE_WORLD_MODEL) => {
                        let model = ModelEffect {
                            start_delay_ms: e.u32(r, delay),
                            duration_ms: e.u32(r, duration) as i32,
                            path: e.str(r, path).into(),
                            attachment: e.u32(r, attachment) as u16,
                            item_slot: e.u32(r, item_slot) as u16,
                            item_side: e.u32(r, item_side) as u8,
                            sequence: e.u32(r, targets[0]) as u16,
                            scale: e.f32(r, scale),
                            rotation: rotation.map(|c| e.f32(r, c)),
                            tint: e.u32(r, tint),
                            flags: e.u32(r, flags),
                        };
                        if kind == TYPE_MODEL { Effect::Model(model) } else { Effect::World(model) }
                    }
                    _ => return None,
                };
                Some((e.u32(r, id), effect))
            })
            .filter(|(_, effect)| match effect {
                Effect::Sequence(s) => s.sequences != [0; 3],
                Effect::Camera(c) => c.sequence != 0,
                // `FUN_14071c0b0` gives up on a model with no path.
                Effect::Model(m) | Effect::World(m) => !m.path.is_empty(),
            })
            .collect();

        let v = t.visual;
        let id = column(v, "ID")?;
        let (on, stage, stage_flags) =
            (column(v, "targetTypeFlags")?, column(v, "stageType")?, column(v, "stageFlags")?);
        let (effect_id, event) = (column(v, "visualEffectId")?, column(v, "modelEventIdDelay")?);
        let (pre_delay, phases) = (column(v, "preDelayTimeMs")?, column(v, "phaseFlags")?);
        let prerequisite = column(v, "prerequisiteId")?;
        let offset = [column(v, "modelOffsetX")?, column(v, "modelOffsetY")?, column(v, "modelOffsetZ")?];
        let scale = column(v, "modelScale")?;
        let other_attachment = column(v, "modelAttachmentIdCaster")?;
        let effect_sound = v.column_index("visualEffectIdSound");
        let numbered = |name: &str| [0, 1, 2, 3, 4, 5].map(|i| v.column_index(&format!("{name}{i:02}")));
        let types = numbered("soundEventType");
        let (origins, hit) = (numbered("soundImpactDescriptionIdOrigin"), numbered("soundImpactDescriptionIdTarget"));
        let rows: HashMap<u32, VisualRow> = (0..v.row_count)
            .filter_map(|r| {
                let uint = |c: Option<usize>| c.map_or(0, |c| v.u32(r, c));
                // `FUN_14054eb60`: the sounds are another effect's when the row names one, played with the times of
                // the row's own effect where it has one.
                let sound_effect = sound_effects.get(&uint(effect_sound));
                let mut sounds = sound_effects.get(&v.u32(r, effect_id)).or(sound_effect).cloned().unwrap_or_default();
                if let Some(other) = sound_effect {
                    sounds.sounds = other.sounds.clone();
                }
                let kinds = types.map(uint);
                let (origins, hit) = (origins.map(uint), hit.map(uint));
                if kinds != [0; 6] {
                    let mut own = sounds.sounds.as_deref().cloned().unwrap_or_default();
                    for (i, kind) in kinds.into_iter().enumerate().filter(|(_, kind)| *kind != 0) {
                        while own.cues.len() <= i {
                            let source = SoundSource::Event(0);
                            own.cues.push(SoundCue { source, offset_ms: 0, local_only: false });
                        }
                        let cue = &mut own.cues[i];
                        cue.local_only = kind & SOUND_LOCAL_ONLY != 0;
                        if kind & SOUND_IMPACT != 0 {
                            cue.source = SoundSource::Impact { origin: origins[i], target: hit[i] };
                        }
                    }
                    sounds.sounds = Some(Arc::new(own));
                }
                let sounds = sounds.row_sounds();
                let effect = effects.get(&v.u32(r, effect_id)).cloned();
                if effect.is_none() && sounds.is_none() {
                    return None;
                }
                let row = VisualRow {
                    on: v.u32(r, on),
                    stage: v.u32(r, stage),
                    stage_flags: v.u32(r, stage_flags),
                    event: v.u32(r, event),
                    pre_delay_ms: v.u32(r, pre_delay),
                    phases: v.u32(r, phases),
                    offset: offset.map(|c| v.f32(r, c)),
                    scale: v.f32(r, scale),
                    other_attachment: v.u32(r, other_attachment) as u16,
                    gates: Gates {
                        // A row with only another effect's sounds has that effect's.
                        unit: [v.u32(r, effect_id), uint(effect_sound)]
                            .into_iter()
                            .find(|id| sound_effects.contains_key(id))
                            .and_then(|id| gates.get(&id).copied())
                            .unwrap_or(0),
                        other: v.u32(r, prerequisite),
                    },
                    effect,
                    sounds,
                };
                Some((v.u32(r, id), row))
            })
            .collect();

        let g = t.visual_group;
        let (id, primary) = (column(g, "ID")?, column(g, "visualEffectIdPrimaryCaster")?);
        let visuals: Vec<usize> =
            (0..36).filter_map(|i| g.column_index(&format!("spell4VisualIdVisual{i:02}"))).collect();
        let groups: HashMap<u32, VisualGroup> = (0..g.row_count)
            .map(|r| {
                let group = VisualGroup {
                    primary: effects.get(&g.u32(r, primary)).cloned(),
                    primary_sounds: sound_effects.get(&g.u32(r, primary)).and_then(SoundEffect::row_sounds),
                    primary_gate: gates.get(&g.u32(r, primary)).copied().unwrap_or(0),
                    rows: visuals.iter().filter_map(|&c| rows.get(&g.u32(r, c)).cloned()).collect(),
                };
                (g.u32(r, id), group)
            })
            .filter(|(_, group)| group.primary.is_some() || group.primary_sounds.is_some() || !group.rows.is_empty())
            .collect();

        let b = t.spell4_base;
        let (id, on_caster, on_target) = (
            column(b, "ID")?,
            column(b, "modelSequencePriorityCaster")?,
            column(b, "modelSequencePriorityTarget")?,
        );
        let priorities: HashMap<u32, (u32, u32)> =
            (0..b.row_count).map(|r| (b.u32(r, id), (b.u32(r, on_caster), b.u32(r, on_target)))).collect();
        let s = t.spell4;
        let (id, base, group) =
            (column(s, "ID")?, column(s, "spell4BaseIdBaseSpell")?, column(s, "spell4VisualGroupId")?);
        let spells = (0..s.row_count)
            .map(|r| {
                let (caster, target) = priorities.get(&s.u32(r, base)).copied().unwrap_or_default();
                (s.u32(r, id), (s.u32(r, group), caster, target))
            })
            .collect();
        Ok(SpellVisuals { groups, spells, effects, sound_effects, prerequisites: gates })
    }

    /// How many spells play a sequence, a model or a sound.
    pub fn len(&self) -> usize {
        self.spells.values().filter(|s| self.groups.contains_key(&s.0)).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn group(&self, cast: &VisualCast) -> Option<&VisualGroup> {
        let group = match cast.visual_group {
            0 => self.spells.get(&cast.spell4_id)?.0,
            own => own,
        };
        self.groups.get(&group)
    }

    /// The caster's sequence whose events time the cast's other visuals: the last of the primary effect's
    /// (`cast + 0x58`).
    pub fn event_sequence(&self, cast: &VisualCast) -> Option<u16> {
        let Some(Effect::Sequence(primary)) = &self.group(cast)?.primary else { return None };
        primary.sequences.into_iter().rev().find(|&id| id != 0)
    }

    /// Adds what `row`, or the primary effect, plays on `unit` (`FUN_140543630`): its effect and its sounds.
    fn add(
        &self,
        plays: &mut Vec<VisualPlay>,
        cast: &VisualCast,
        (effect, sounds): (Option<&Effect>, Option<&RowSounds>),
        units: (u32, u32),
        stage: u32,
        row: Option<&VisualRow>,
    ) {
        if let Some(effect) = effect {
            plays.push(self.play(cast, effect, units, stage, row));
        }
        if let Some(s) = sounds {
            plays.push(VisualPlay::Sound(SoundPlay {
                unit: units.0,
                sounds: s.sounds.clone(),
                delay_ms: s.start_delay_ms + row.map_or(0, |r| r.pre_delay_ms),
                event: row.map_or(0, |r| r.event),
                duration_ms: s.duration_ms,
            }));
        }
    }

    /// `VisualEffect.prerequisiteId` of row `id`, `None` for none.
    pub fn effect_prerequisite(&self, id: u32) -> Option<u32> {
        self.prerequisites.get(&id).copied()
    }

    /// What `VisualEffect` `id` plays on `unit` when it is started by itself, not by a cast (`FUN_140578770` ->
    /// `FUN_1405787d0`, for a crowd-control state's): a sequence at the row's own `modelSequencePriority`, a model at
    /// its point with no offset, a move of the camera, or none for the other types, and its sounds. `controlled`: the unit is moved by
    /// this client, not by the server (unit `+0xd58` 0). Nothing for an id with no row, or with a `prerequisiteId` that
    /// `passes` does not let through (`FUN_140543630`).
    ///
    /// **PROVISIONAL**: the types that are not 0, 2 or 5 play their sounds only.
    pub fn effect_on(&self, id: u32, unit: u32, controlled: bool, passes: impl Fn(u32) -> bool) -> Vec<VisualPlay> {
        let mut plays = Vec::new();
        if self.prerequisites.get(&id).is_some_and(|&prerequisite| !passes(prerequisite)) {
            return plays;
        }
        let cast = VisualCast::default();
        match self.effects.get(&id) {
            Some(Effect::Sequence(e)) => plays.push(VisualPlay::Sequence(SequencePlay {
                own_channel: e.flags & EFFECT_OWN_CHANNEL != 0 || (!controlled && e.flags & EFFECT_NOT_OWN_CHANNEL == 0),
                priority: e.priority,
                // There is no cast whose bar the birth could fit.
                fit_cast: false,
                ..self.sequence_play(&cast, e, unit, 0, e.start_delay_ms, 0)
            })),
            Some(effect @ (Effect::Model(_) | Effect::Camera(_))) => {
                plays.push(self.play(&cast, effect, (unit, 0), 0, None));
            }
            _ => {}
        }
        let sounds = self.sound_effects.get(&id).and_then(SoundEffect::row_sounds);
        self.add(&mut plays, &cast, (None, sounds.as_ref()), (unit, 0), 0, None);
        plays
    }

    /// What the `Spell4VisualGroup` `group` plays on `unit` for as long as it is there: the group a creature carries
    /// (`Creature2.spell4VisualGroupIdAttached`, `def + 0x168`, which `FUN_140469eb0` puts among the unit's), such as the
    /// light over a hologram. `controlled` as for [`effect_on`](Self::effect_on).
    ///
    /// **PROVISIONAL**: every row plays, whatever its stage and targets: what `FUN_140575dd0` asks of them was not read.
    pub fn attached(&self, group: u32, unit: u32, controlled: bool, passes: &Passes) -> Vec<VisualPlay> {
        let mut plays = Vec::new();
        let Some(group) = self.groups.get(&group) else { return plays };
        let cast = VisualCast { caster: unit, target: unit, local: controlled, ..VisualCast::default() };
        for row in group.rows.iter().filter(|r| r.gates.open(passes, unit, unit)) {
            self.add(&mut plays, &cast, (row.effect.as_ref(), row.sounds.as_ref()), (unit, 0), 0, Some(row));
        }
        plays
    }

    /// The model `VisualEffect` `id` puts at a place when it is started by itself on no unit (`FUN_1405787d0`), `None` for
    /// one with no model.
    pub fn effect_at(&self, id: u32) -> Option<ModelPlay> {
        // **PROVISIONAL**: one with a prerequisite, which no unit is there to have, plays nothing.
        let effect = self.effects.get(&id).filter(|_| !self.prerequisites.contains_key(&id))?;
        let effect = Some(effect).filter(|e| !matches!(e, Effect::Sequence(_)))?;
        match self.play(&VisualCast::default(), effect, (0, 0), 0, None) {
            VisualPlay::Model(model) | VisualPlay::World(WorldModelPlay { model, .. }) => Some(model),
            _ => None,
        }
    }

    /// Adds `row`'s world model, on no unit; its sounds and any other effect need one.
    fn add_world(&self, plays: &mut Vec<VisualPlay>, cast: &VisualCast, row: &VisualRow, stage: u32) {
        if let Some(effect @ Effect::World(_)) = &row.effect {
            plays.push(self.play(cast, effect, (0, cast.caster), stage, Some(row)));
        }
    }

    /// The play of `effect` on `unit` (`FUN_140543630`); `other` is the other unit an effect model's attach mode
    /// works from.
    fn play(
        &self,
        cast: &VisualCast,
        effect: &Effect,
        (unit, other): (u32, u32),
        stage: u32,
        row: Option<&VisualRow>,
    ) -> VisualPlay {
        let delay_ms = effect.start_delay_ms() + row.map_or(0, |r| r.pre_delay_ms);
        let event = row.map_or(0, |r| r.event);
        let flags = row.map_or(0, |r| r.stage_flags);
        match effect {
            Effect::Sequence(e) => VisualPlay::Sequence(self.sequence_play(cast, e, unit, stage, delay_ms, event)),
            Effect::Camera(e) => VisualPlay::Camera(CameraPlay {
                unit,
                sequence: e.sequence,
                delay_ms,
                event,
                duration_ms: (e.flags & EFFECT_PERSISTENT == 0 && e.duration_ms != -1).then_some(e.duration_ms as u32),
                range: e.range,
            }),
            Effect::World(e) => VisualPlay::World(WorldModelPlay {
                // Case 6 reads no item slot: the point is the unit's own model's.
                model: ModelPlay {
                    item_slot: 0,
                    item_side: 0,
                    ..model_play(cast, e, (unit, other), (delay_ms, event), row)
                },
                at: if flags & STAGE_ALWAYS_ON_TARGET != 0 { WorldAt::Recorded } else { WorldAt::Point },
            }),
            Effect::Model(e) => VisualPlay::Model(model_play(cast, e, (unit, other), (delay_ms, event), row)),
        }
    }

    /// A type 0 effect's play.
    fn sequence_play(
        &self,
        cast: &VisualCast,
        effect: &SequenceEffect,
        unit: u32,
        stage: u32,
        delay_ms: u32,
        event: u32,
    ) -> SequencePlay {
        let on_caster = unit == cast.caster;
        let (_, caster_priority, target_priority) = self.spells.get(&cast.spell4_id).copied().unwrap_or_default();
        let priority = if on_caster { caster_priority } else { target_priority };
        // `FUN_140542e20`.
        let by_stage = [1, 1, 1, 0, 2, 2, 0, 0, 1, 3].get(stage as usize).copied().unwrap_or(0);
        SequencePlay {
            unit,
            sequences: effect.sequences,
            delay_ms,
            event,
            duration_ms: (effect.flags & EFFECT_PERSISTENT == 0 && effect.duration_ms != -1)
                .then_some(effect.duration_ms as u32),
            // The client also asks the packet's `unknown_48` or local control of the caster; every caster's own
            // sequences are taken to play on its own channel (**PROVISIONAL**).
            own_channel: effect.flags & EFFECT_OWN_CHANNEL != 0
                || (on_caster && effect.flags & EFFECT_NOT_OWN_CHANNEL == 0),
            priority: on_caster as u32 + (by_stage + priority * 3) * 2,
            remap: effect.flags & EFFECT_NO_REMAP == 0,
            fit_cast: effect.flags & EFFECT_FIT_CAST != 0,
        }
    }

    /// What a cast plays when it starts (`FUN_140540c10`): the primary effect on the caster, then the stage 1 rows
    /// on the caster and on the cast's target, which is the caster for a self spell.
    pub fn start(&self, spell: &SpellCast, cast: &VisualCast, passes: &Passes, arrival: &Arrival) -> Vec<VisualPlay> {
        let Some(group) = self.group(cast) else { return Vec::new() };
        let mut plays = Vec::new();
        if group.primary_gate == 0 || passes(cast.caster, group.primary_gate) {
            let primary = (group.primary.as_ref(), group.primary_sounds.as_ref());
            self.add(&mut plays, cast, primary, (cast.caster, 0), STAGE_START, None);
        }
        let target = if spell.is_self() { cast.caster } else { cast.target };
        for row in group.rows.iter().filter(|r| r.stage == STAGE_START && r.shown(cast)) {
            // What plays on the target works from the caster (`FUN_140540c10`).
            for (bit, unit, other) in [(1, cast.caster, 0), (2, target, cast.caster)] {
                if row.on & bit != 0 && unit != 0 && row.open(spell, passes, unit, other) {
                    let from = plays.len();
                    self.add(&mut plays, cast, row.plays(), (unit, other), STAGE_START, Some(row));
                    row.wait(&mut plays[from..], arrival, unit, other);
                    if bit == 2 {
                        put_at_cast(spell, &mut plays[from..]);
                    }
                }
            }
        }
        plays
    }

    /// Whether a SpellGo ends the sequences its cast keeps going (`FUN_140541130`): not for a channelled, a
    /// `ChanneledField` or a `Multiphase` spell.
    pub fn go_ends_loops(spell: &SpellCast) -> bool {
        spell.channel_record().is_none() && spell.cast_method != method::MULTIPHASE
    }

    /// What a SpellGo of `phase` plays (`FUN_140541130`): the stage 2 rows on the caster, on the cast's target and
    /// on each target hit, the critical ones on a critical hit.
    /// The caster's and the cast's target's rows are the critical ones when that target was hit critically
    /// (`0x14053edad`). A channel's last pulse, which ends it, plays nothing. Every other plays its rows again, so a
    /// field laid for a time lies in as many copies as pulses went off in that time, each where its SpellGo says.
    pub fn go(
        &self,
        spell: &SpellCast,
        cast: &VisualCast,
        phase: u8,
        targets: &[HitTarget],
        passes: &Passes,
        arrival: &Arrival,
    ) -> Vec<VisualPlay> {
        let Some(group) = self.group(cast) else { return Vec::new() };
        let multiphase = spell.cast_method == method::MULTIPHASE;
        let pulses = spell.pulses();
        if !multiphase && pulses > 1 && cast.executions >= pulses {
            return Vec::new();
        }
        let phase = if multiphase { 1u32.checked_shl(phase.into()).unwrap_or(0) } else { 1 };
        let rows: Vec<&VisualRow> =
            group.rows.iter().filter(|r| r.stage == STAGE_GO && r.phases & phase != 0 && r.shown(cast)).collect();
        // With no critical rows at all, a critical hit plays the ordinary ones.
        let has_critical = rows.iter().any(|r| r.stage_flags & STAGE_NOT_CRITICAL == 0);
        let stage_of = |critical: bool| if critical && has_critical { STAGE_GO_CRITICAL } else { STAGE_GO };
        let in_stage = |r: &VisualRow, stage: u32| {
            let left_out = if stage == STAGE_GO { STAGE_ONLY_CRITICAL } else { STAGE_NOT_CRITICAL };
            r.stage_flags & left_out == 0
        };
        let hit = targets.iter().find(|t| t.unit == cast.target);
        let stage = stage_of(hit.is_some_and(|t| t.hit_kind == 1));
        let at_target = spell.cast_method == 3 || at_position(spell);
        let mut plays = Vec::new();
        for row in rows.iter().filter(|r| in_stage(r, stage)) {
            if row.on & 1 != 0 && row.open(spell, passes, cast.caster, 0) {
                let from = plays.len();
                self.add(&mut plays, cast, row.plays(), (cast.caster, 0), stage, Some(row));
                row.wait(&mut plays[from..], arrival, cast.caster, 0);
            }
            if row.on & 2 != 0 {
                let unit = if spell.is_self() {
                    cast.caster
                } else if at_target || row.stage_flags & STAGE_ALWAYS_ON_TARGET != 0 || hit.is_some() {
                    cast.target
                } else {
                    0
                };
                let from = plays.len();
                if !row.open(spell, passes, unit, cast.caster) {
                    // Nothing of it.
                } else if unit != 0 {
                    self.add(&mut plays, cast, row.plays(), (unit, cast.caster), stage, Some(row));
                } else if at_position(spell) {
                    self.add_world(&mut plays, cast, row, stage);
                }
                put_at_cast(spell, &mut plays[from..]);
                row.wait(&mut plays[from..], arrival, unit, cast.caster);
            }
            // The cast's position (`param_2` 3), with the caster as both units (`0x1405423ae`): a world model stands
            // there, and what plays on a unit does so on the caster (the first of Fissure's cubes, `Spell4` 41844).
            if row.on & 8 != 0 && row.open(spell, passes, cast.caster, cast.caster) {
                let from = plays.len();
                if matches!(row.effect, Some(Effect::World(_))) {
                    self.add_world(&mut plays, cast, row, stage);
                } else {
                    self.add(&mut plays, cast, row.plays(), (cast.caster, cast.caster), stage, Some(row));
                }
                row.wait(&mut plays[from..], arrival, cast.caster, cast.caster);
                for play in &mut plays[from..] {
                    if let VisualPlay::World(w) = play {
                        w.at = WorldAt::Cast;
                    }
                }
            }
        }
        for t in targets.iter().filter(|t| t.flags & 4 != 0) {
            let stage = stage_of(t.hit_kind == 1);
            let open = |r: &VisualRow| r.open(spell, passes, t.unit, cast.caster);
            for row in rows.iter().filter(|r| r.on & 4 != 0 && in_stage(r, stage) && open(r)) {
                let from = plays.len();
                self.add(&mut plays, cast, row.plays(), (t.unit, cast.caster), stage, Some(row));
                row.wait(&mut plays[from..], arrival, t.unit, cast.caster);
            }
        }
        plays
    }
}

impl VisualRow {
    fn plays(&self) -> (Option<&Effect>, Option<&RowSounds>) {
        (self.effect.as_ref(), self.sounds.as_ref())
    }

    /// Whether the units have what its effect and it ask for, on `unit` from `other`.
    fn open(&self, spell: &SpellCast, passes: &Passes, unit: u32, other: u32) -> bool {
        self.gates.open(passes, unit, if spell.is_self() { unit } else { other })
    }

    /// Has `plays`, the row's on `unit` from `other`, wait for the missile if the row does.
    fn wait(&self, plays: &mut [VisualPlay], arrival: &Arrival, unit: u32, other: u32) {
        if self.stage_flags & STAGE_ON_ARRIVAL == 0 || plays.is_empty() {
            return;
        }
        let ms = arrival(unit, other);
        for play in plays {
            let delay = match play {
                VisualPlay::Sequence(p) => &mut p.delay_ms,
                VisualPlay::Camera(p) => &mut p.delay_ms,
                VisualPlay::Model(p) | VisualPlay::World(WorldModelPlay { model: p, .. }) => &mut p.delay_ms,
                VisualPlay::Sound(p) => &mut p.delay_ms,
            };
            *delay = delay.saturating_add(ms);
        }
    }

    fn shown(&self, cast: &VisualCast) -> bool {
        self.stage_flags & STAGE_LOCAL_ONLY == 0 || cast.local
    }
}

/// Whether a spell is cast at a place: its target type is 4, 7 or 8 (`FUN_140543630`, case 6; `FUN_140541130`).
fn at_position(spell: &SpellCast) -> bool {
    matches!(spell.target_type, 4 | 7 | 8)
}

/// The world models among `plays`, what one row plays on the cast's target, stand at the cast's position instead of the
/// target's point for a spell cast at a place (`FUN_140543630`, case 6: `param_2` 1 with such a target type).
fn put_at_cast(spell: &SpellCast, plays: &mut [VisualPlay]) {
    for play in plays.iter_mut().filter(|_| at_position(spell)) {
        if let VisualPlay::World(w) = play {
            if w.at == WorldAt::Point {
                w.at = WorldAt::CastAsUnit;
            }
        }
    }
}

/// The play of effect model `e` on `unit` (`FUN_14054e950`, `FUN_14054e9f0`): the duration is normalised by
/// `FUN_140719ef0`, -1 or the persistent flag keeping it until its cast ends. The merged visual (`FUN_1405620a0`)
/// multiplies the two scales and takes the offset from the `Spell4Visual` row; the primary effect has none.
fn model_play(
    cast: &VisualCast,
    e: &ModelEffect,
    (unit, other): (u32, u32),
    (delay_ms, event): (u32, u32),
    row: Option<&VisualRow>,
) -> ModelPlay {
    let flags = row.map_or(0, |r| r.stage_flags);
    ModelPlay {
        unit,
        path: e.path.clone(),
        attachment: e.attachment,
        item_slot: e.item_slot,
        item_side: e.item_side,
        sequence: e.sequence,
        birth: e.flags & EFFECT_NO_BIRTH == 0,
        delay_ms,
        event,
        duration_ms: (e.flags & EFFECT_PERSISTENT == 0 && e.duration_ms != -1).then_some(e.duration_ms as u32),
        scale: e.scale * row.map_or(1.0, |r| r.scale),
        rotation: e.rotation,
        unit_scale: e.flags & EFFECT_OWN_SIZE == 0,
        offset: row.map_or([0.0; 3], |r| r.offset),
        offset_local: flags & STAGE_OFFSET_LOCAL != 0,
        attach: if flags & STAGE_ATTACH_TOWARD != 0 {
            Attach::Toward
        } else if flags & STAGE_ATTACH_AWAY != 0 {
            Attach::Away
        } else {
            Attach::Point
        },
        aim: flags & STAGE_AIM != 0,
        face_target: flags & STAGE_FACE_TARGET != 0,
        other,
        other_attachment: row.map_or(0, |r| r.other_attachment),
        target: cast.target,
        tint: e.tint,
    }
}

/// The wound for an attacker's side (`FUN_14071acb0`), in place of [`SEQ_WOUND_R2L`] or [`SEQ_WOUND_L2R`]; any other
/// sequence is returned as it is. `to_attacker` is the unit vector to the attacker in the frame of the unit hit:
/// `side` to its right (`forward × up`) and `ahead` along its facing.
pub fn wound(sequence: u16, side: f32, ahead: f32) -> u16 {
    let i = if side > 0.5 {
        3
    } else if side < -0.5 {
        2
    } else {
        (ahead < 0.0) as usize
    };
    // `0x140c593e0` and `0x140c593d0`.
    match sequence {
        SEQ_WOUND_R2L => [1472, 1473, 1474, 1475][i],
        SEQ_WOUND_L2R => [1473, 1472, 1475, 1474][i],
        id => id,
    }
}

/// `ModelSequenceByWeapon`'s columns after `modelSequenceId`, in weapon class order from 1.
const WEAPON_COLUMNS: [&str; 10] = [
    "modelSequenceId1H",
    "modelSequenceId2H",
    "modelSequenceId2HL",
    "modelSequenceId2HGun",
    "modelSequenceIdPistols",
    "modelSequenceIdClaws",
    "modelSequenceIdShockPaddles",
    "modelSequenceIdEsper",
    "modelSequenceIdPsyblade",
    "modelSequenceIdHeavygun",
];

/// The sequence a unit plays for the one asked for, by how it moves and by the weapon it holds (`FUN_1401db470` over
/// `ModelSequenceByMode.tbl`, then `ModelSequenceByWeapon.tbl`).
///
/// **PROVISIONAL**: only swimming is asked for: what hovers and flies plays its sequences of the land, and the seat
/// postures, which come between the two, are applied by the vehicles alone.
#[derive(Debug, Clone, Default)]
pub struct SequenceRemap {
    by_weapon: HashMap<u16, [u16; 10]>,
    /// `modelSequenceIdSwim`, `modelSequenceIdHover` and `modelSequenceIdFly`, 0 for none.
    by_mode: HashMap<u16, [u16; 3]>,
}

impl SequenceRemap {
    pub fn from_tbl(by_weapon: &Tbl) -> Result<SequenceRemap, Error> {
        let id = column(by_weapon, "modelSequenceId")?;
        let mut columns = [0; 10];
        for (c, name) in columns.iter_mut().zip(WEAPON_COLUMNS) {
            *c = column(by_weapon, name)?;
        }
        let by_weapon = (0..by_weapon.row_count)
            .map(|r| (by_weapon.u32(r, id) as u16, columns.map(|c| by_weapon.u32(r, c) as u16)))
            .collect();
        Ok(SequenceRemap { by_weapon, by_mode: HashMap::new() })
    }

    /// Adds `ModelSequenceByMode.tbl`.
    pub fn with_modes(mut self, by_mode: &Tbl) -> Result<SequenceRemap, Error> {
        let id = column(by_mode, "modelSequenceId")?;
        let columns = [
            column(by_mode, "modelSequenceIdSwim")?,
            column(by_mode, "modelSequenceIdHover")?,
            column(by_mode, "modelSequenceIdFly")?,
        ];
        self.by_mode = (0..by_mode.row_count)
            .map(|r| (by_mode.u32(r, id) as u16, columns.map(|c| by_mode.u32(r, c) as u16)))
            .collect();
        Ok(self)
    }

    /// `sequence` for a unit in `mode` (`SetMode`: 0 land, 1 swim, 2 hover, 3 fly); one with no entry stays as it is.
    pub fn in_mode(&self, sequence: u16, mode: u32) -> u16 {
        let Some(column) = (mode as usize).checked_sub(1) else { return sequence };
        let found = self.by_mode.get(&sequence).and_then(|row| row.get(column)).copied();
        found.filter(|&id| id != 0).unwrap_or(sequence)
    }

    /// `sequence` for a unit in `mode` that holds a weapon of class `weapon`: the mode comes first.
    pub fn of(&self, sequence: u16, mode: u32, weapon: u32) -> u16 {
        self.resolve(self.in_mode(sequence, mode), weapon)
    }

    /// `sequence` for weapon class `weapon` (0 for none); one with no entry stays as it is.
    pub fn resolve(&self, sequence: u16, weapon: u32) -> u16 {
        let Some(column) = (weapon as usize).checked_sub(1) else { return sequence };
        let found = self.by_weapon.get(&sequence).and_then(|row| row.get(column)).copied();
        found.filter(|&id| id != 0).unwrap_or(sequence)
    }
}

/// The bone priority class (`ModelBoneSet`) of an action whose M3 sequence moves `region` (`FUN_14046c8e0`);
/// `exact` when the model carries the very sequence asked for, not a fallback.
pub fn action_class(region: u16, exact: bool) -> u32 {
    let (classes, other) = if exact {
        ([9, 3, 17, 19, 21, 22, 24, 26], 9)
    } else {
        ([13, 12, 18, 20, 21, 23, 25, 27], 13)
    };
    classes.get(region as usize).copied().unwrap_or(other)
}

/// The classes [`locomotion_class`] answers.
pub const LEGS_CLASSES: [u32; 3] = [1, 2, 43];

/// The class of a sequence the legs play (`FUN_14046cdc0`): 1 standing, 2 moving or in the air, 43 dashing or rolling.
pub fn locomotion_class(sequence: u16) -> u32 {
    use crate::locomotion::*;
    match sequence {
        SEQ_RUN | SEQ_WALK | SEQ_WALK_BACKWARDS | SEQ_SPRINT | SEQ_JUMP_START | SEQ_JUMP_LOOP
        | SEQ_DOUBLE_JUMP_START | SEQ_JUMP_LAND_RUN | SEQ_JUMP_LAND_SPRINT | SEQ_JUMP_LAND_BACKWARDS
        | SEQ_WALK_START | SEQ_RUN_START | SEQ_SPRINT_START | SEQ_STRAFE_LEFT | SEQ_STRAFE_RIGHT | SEQ_RUN_COMBAT
        | SEQ_SPRINT_COMBAT | SEQ_WALK_COMBAT | SEQ_WALK_BACKWARDS_COMBAT | SEQ_JUMP_LAND_RUN_COMBAT
        | SEQ_JUMP_LAND_BACKWARDS_COMBAT | SEQ_DASH_END_RUN | SEQ_DASH_END_RUN_COMBAT | SEQ_DASH_BACK_END_BACKWARDS
        | SEQ_DASH_BACK_END_BACKWARDS_COMBAT => 2,
        SEQ_DASH | SEQ_DASH_BACK | SEQ_ROLL | SEQ_ROLL_BACK => 43,
        _ => 1,
    }
}

/// `ModelBonePriority.tbl`: how strongly a class of sequence holds each part of a skeleton.
#[derive(Debug, Clone, Default)]
pub struct BonePriorities {
    /// (`BoneSetID`, `BoneID`) → `Priority`. Bone 0 is the rest of the skeleton.
    rows: HashMap<(u32, u32), i32>,
}

impl BonePriorities {
    pub fn from_tbl(t: &Tbl) -> Result<BonePriorities, Error> {
        let (bone, set, priority) = (column(t, "BoneID")?, column(t, "BoneSetID")?, column(t, "Priority")?);
        let rows = (0..t.row_count).map(|r| ((t.u32(r, set), t.u32(r, bone)), t.u32(r, priority) as i32)).collect();
        Ok(BonePriorities { rows })
    }

    /// From (`BoneSetID`, `BoneID`, `Priority`) rows.
    pub fn from_rows(rows: impl IntoIterator<Item = (u32, u32, i32)>) -> BonePriorities {
        BonePriorities { rows: rows.into_iter().map(|(set, bone, priority)| ((set, bone), priority)).collect() }
    }

    /// Each bone's priority for `class`, for a skeleton of (`ModelBone` id, parent) with parents before their
    /// children: a bone the class lists takes its row, any other its parent's, and a root the class's row for
    /// bone 0 (`FUN_14030dbb0`, `FUN_1402eb270`).
    pub fn for_skeleton(&self, class: u32, bones: impl IntoIterator<Item = (u32, Option<usize>)>) -> Vec<i32> {
        let root = self.rows.get(&(class, 0)).copied().unwrap_or(0);
        let mut out: Vec<i32> = Vec::new();
        for (id, parent) in bones {
            let own = (id != 0).then(|| self.rows.get(&(class, id)).copied()).flatten();
            let inherited = parent.and_then(|p| out.get(p).copied()).unwrap_or(root);
            out.push(own.unwrap_or(inherited));
        }
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use openstar_tables::format::{Cell, ColType, Model};

    use super::*;

    pub(crate) fn tbl(name: &str, columns: &[&str], rows: &[&[u32]]) -> Tbl {
        let columns: Vec<(&str, ColType)> = columns.iter().map(|&n| (n, ColType::U32)).collect();
        let rows: Vec<Vec<Cell>> = rows.iter().map(|r| r.iter().map(|&v| Cell::W(v)).collect()).collect();
        typed_tbl(name, &columns, &rows)
    }

    fn typed_tbl(name: &str, columns: &[(&str, ColType)], rows: &[Vec<Cell>]) -> Tbl {
        // Laid out as `Model::to_bytes` places the columns, 8-byte ones aligned.
        let mut size = 0;
        for (_, ty) in columns {
            size += ty.size() + if ty.size() == 8 && size % 8 != 0 { 4 } else { 0 };
        }
        let model = Model {
            name: name.into(),
            columns: columns.iter().map(|&(n, ty)| (n.to_string(), ty, 0)).collect(),
            record_size: size.next_multiple_of(8),
            cells: rows.iter().flatten().cloned().collect(),
        };
        Tbl::parse(model.to_bytes()).unwrap()
    }

    /// The sound plays of `plays`.
    fn sounds(plays: &[VisualPlay]) -> Vec<SoundPlay> {
        plays.iter().filter_map(|p| if let VisualPlay::Sound(p) = p { Some(p.clone()) } else { None }).collect()
    }

    /// The sequence plays of `plays`.
    fn sequences(plays: &[VisualPlay]) -> Vec<SequencePlay> {
        plays.iter().filter_map(|p| if let VisualPlay::Sequence(p) = p { Some(*p) } else { None }).collect()
    }

    /// Spell 1: a looped cast (primary), a swing on the caster when it goes, a wound on each target as the swing
    /// lands, and a harder one on a critical hit; and a shield model on its target from the start.
    fn visuals() -> SpellVisuals {
        let mut columns: Vec<(&str, ColType)> = [
            "ID", "visualType", "startDelay", "duration", "modelSequenceIdTarget00", "modelSequenceIdTarget01",
            "modelSequenceIdTarget02", "flags", "prerequisiteId", "modelAttachmentId", "particleDiffuseColor",
            "modelItemSlot", "modelItemCostumeSide",
        ]
        .iter()
        .map(|&n| (n, ColType::U32))
        .collect();
        columns.push(("modelAssetPath", ColType::Str));
        columns.extend(["modelScale", "modelRotationX", "modelRotationY", "modelRotationZ"].map(|n| (n, ColType::F32)));
        let sound_columns =
            ["soundEventId00", "soundEventOffset00", "soundEventId01", "soundEventOffset01", "soundEventIdStop"];
        columns.extend(sound_columns.map(|n| (n, ColType::U32)));
        columns.push(("modelSequencePriority", ColType::U32));
        // The effects' sounds: two events with their offsets, and the stop event.
        let sounds = |id: u32| match id {
            10 => [500, 0, 0, 0, 501],
            11 => [502, 0, 0, 0, 0],
            14 => [503, 10, 504, 20, 505],
            15 => [506, 0, 0, 0, 0],
            _ => [0; 5],
        };
        let row = |v: [u32; 13], path: &str, scale: f32, rotation: [f32; 3]| {
            let mut cells: Vec<Cell> = v.iter().map(|&v| Cell::W(v)).collect();
            cells.push(Cell::S(path.into()));
            cells.extend([scale, rotation[0], rotation[1], rotation[2]].map(|f| Cell::W(f.to_bits())));
            cells.extend(sounds(v[0]).map(Cell::W));
            cells.push(Cell::W(if v[0] == 10 { 100 } else { 0 }));
            cells
        };
        let sequence = |v: [u32; 9]| {
            let mut all = [0; 13];
            all[..9].copy_from_slice(&v);
            row(all, "", 0.0, [0.0; 3])
        };
        let effect = typed_tbl(
            "VisualEffect",
            &columns,
            &[
                sequence([10, 0, 0, 0, 100, 101, 102, 4, 0]),
                sequence([11, 0, 50, 0, 110, 0, 0, 0, 0]),
                sequence([12, 0, 0, 0, 1472, 0, 0, 0, 0]),
                sequence([13, 0, 0, 0, 1473, 0, 0, 0x1000, 0]),
                sequence([14, 7, 0, 300, 0, 0, 0, 0x2000, 0]),
                sequence([15, 0, 0, 0, 115, 0, 0, 0, 9]),
                row(
                    [16, 5, 0, 0, 150, 0, 0, 0x14, 0, 180, 0xFF00_FF00, 20, 1],
                    r"Art\FX\Shield.m3",
                    1.2,
                    [90.0, 0.0, 0.0],
                ),
                // A model with no path plays nothing.
                row([17, 5, 0, 0, 150, 0, 0, 0, 0, 180, 0, 0, 0], "", 1.0, [0.0; 3]),
                // A model put in the world, with no birth; the item slot is not read.
                row([18, 6, 166, 0, 0, 0, 0, 0x50, 0, 9, 0, 20, 1], r"Art\FX\Rock.m3", 1.0, [0.0; 3]),
                sequence([19, 2, 40, 333, 1240, 0, 0, 0, 0]),
                // One that lies there for three seconds.
                row([20, 6, 0, 3000, 0, 0, 0, 0x10, 0, 9, 0, 0, 0], r"Art\FX\Field.m3", 1.0, [0.0; 3]),
            ],
        );
        let mut columns: Vec<(&str, ColType)> = [
            "ID", "targetTypeFlags", "stageType", "stageFlags", "visualEffectId", "modelEventIdDelay",
            "preDelayTimeMs", "phaseFlags", "prerequisiteId", "modelAttachmentIdCaster",
        ]
        .iter()
        .map(|&n| (n, ColType::U32))
        .collect();
        columns.extend(["modelOffsetX", "modelOffsetY", "modelOffsetZ", "modelScale"].map(|n| (n, ColType::F32)));
        let sound_columns =
            ["visualEffectIdSound", "soundEventType00", "soundEventType01", "soundImpactDescriptionIdTarget00"];
        columns.extend(sound_columns.map(|n| (n, ColType::U32)));
        // The rows' sounds: the ordinary hit's are effect 14's, an impact for the first, the second for the player.
        let sounds = |id: u32| match id {
            21 => [14, 1, 2, 60],
            22 => [0, 1, 0, 0],
            _ => [0; 4],
        };
        let row = |v: [u32; 10], offset: [f32; 3], scale: f32| {
            let mut cells: Vec<Cell> = v.iter().map(|&v| Cell::W(v)).collect();
            cells.extend([offset[0], offset[1], offset[2], scale].map(|f| Cell::W(f.to_bits())));
            cells.extend(sounds(v[0]).map(Cell::W));
            cells
        };
        let plain = |v: [u32; 9]| {
            let mut all = [0; 10];
            all[..9].copy_from_slice(&v);
            row(all, [0.0; 3], 1.0)
        };
        let visual = typed_tbl(
            "Spell4Visual",
            &columns,
            &[
                plain([20, 1, 2, 0, 11, 0, 25, 1, 0]),
                plain([21, 4, 2, 2, 12, 2, 0, 1, 0]),
                plain([22, 4, 2, 1, 13, 2, 0, 1, 0]),
                plain([23, 1, 2, 0, 14, 0, 0, 1, 0]),
                plain([24, 1, 1, 0, 15, 0, 0, 1, 0]),
                plain([25, 1, 2, 0x4000, 11, 0, 0, 2, 0]),
                row([26, 2, 1, 0x20A0, 16, 0, 30, 1, 0, 2], [0.0, 0.5, 0.0], 2.0),
                plain([27, 2, 1, 0, 17, 0, 0, 1, 0]),
                plain([28, 2, 2, 0, 18, 0, 0, 1, 0]),
                plain([29, 4, 2, 0x200, 18, 0, 0, 1, 0]),
                plain([30, 8, 2, 0, 18, 0, 0, 1, 0]),
                plain([31, 1, 2, 0x200, 20, 0, 0, 1, 0]),
            ],
        );
        let mut columns = vec!["ID".to_string(), "visualEffectIdPrimaryCaster".to_string()];
        columns.extend((0..11).map(|i| format!("spell4VisualIdVisual{i:02}")));
        let names: Vec<&str> = columns.iter().map(String::as_str).collect();
        SpellVisuals::from_tbls(SpellVisualTables {
            spell4: &tbl(
                "Spell4",
                &["ID", "spell4BaseIdBaseSpell", "spell4VisualGroupId"],
                &[&[1, 5, 30], &[2, 5, 0], &[3, 5, 31]],
            ),
            spell4_base: &tbl(
                "Spell4Base",
                &["ID", "modelSequencePriorityCaster", "modelSequencePriorityTarget"],
                &[&[5, 2, 0]],
            ),
            visual_group: &tbl("Spell4VisualGroup", &names, &[
                &[30, 10, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30],
                &[31, 0, 31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ]),
            visual: &visual,
            effect: &effect,
        })
        .unwrap()
    }

    const CAST: VisualCast = VisualCast { spell4_id: 1, caster: 7, target: 8, executions: 1, local: false, visual_group: 0 };
    const NOBODY: fn(u32, u32) -> bool = |_, _| false;
    const AT_ONCE: fn(u32, u32) -> u32 = |_, _| 0;
    const AT_ENEMY: SpellCast = SpellCast { target_type: 1, ..DEFAULT };
    const DEFAULT: SpellCast = SpellCast {
        cast_method: 0, cast_bar_type: 0, cast_time_ms: 0, threshold_time_ms: 0, channel_initial_delay_ms: 0,
        channel_max_time_ms: 0, channel_pulse_time_ms: 0, name_text_id: 0, cooldown_ids: [0; 3], cooldown_ms: 0,
        tags: [0; 5], base_id: 0, tier: 0, school: 0, spell_class: 0, spell_duration_ms: 0, ui_flags: 0,
        property_flags: 0, beneficial: false, icon_text_ids: [0; 3], ability_point_cost: 0, training_cost: 0,
        las_tier_text_id: 0, description_text_id: 0, caster_prerequisite: 0, pet_switch: 0, las_tier_point_text_id: 0,
        tooltip_cast_time_ms: 0, cast_info_text_id: 0, cost_info_text_id: 0, min_range: 0.0, max_range: 0.0,
        caster_conditions_id: 0, innate_costs: [(0, 0); 2], innate_requirements: [(0, 0, 0); 2], target_type: 0, positional_aoe: 0, telegraph_flags: 0,
        charges: [0; 3], spell_type: 0, global_cooldown: 0, global_cooldown_id: 0,
    };

    #[test]
    fn a_cast_starts_with_its_primary_effect() {
        let v = visuals();
        assert_eq!(v.len(), 2);
        let all = v.start(&AT_ENEMY, &CAST, &NOBODY, &AT_ONCE);
        let plays = sequences(&all);
        // The stage 1 row's effect has a prerequisite, which nobody has.
        assert_eq!(plays.len(), 1);
        let heard = sounds(&all);
        assert_eq!(heard.len(), 1);
        assert_eq!((heard[0].sounds.stop, heard[0].duration_ms), (501, None));
        let p = plays[0];
        assert_eq!((p.unit, p.sequences, p.duration_ms, p.own_channel), (7, [100, 101, 102], None, true));
        // Caster, stage 1, priority 2: 1 + (1 + 2·3)·2.
        assert_eq!(p.priority, 15);
        assert_eq!(v.event_sequence(&CAST), Some(102));
        // The caster is asked for it, and then it plays.
        let gated = v.start(&AT_ENEMY, &CAST, &|unit, id| (unit, id) == (7, 9), &AT_ONCE);
        assert_eq!(sequences(&gated).iter().map(|p| p.sequences[0]).collect::<Vec<_>>(), [100, 115]);
        // A creature's own group goes before the spell's, for a spell without one too.
        let by_creature = VisualCast { spell4_id: 2, visual_group: 30, ..CAST };
        assert_eq!(v.start(&AT_ENEMY, &by_creature, &NOBODY, &AT_ONCE), v.start(&AT_ENEMY, &CAST, &NOBODY, &AT_ONCE));
        assert!(v.start(&AT_ENEMY, &VisualCast { spell4_id: 2, ..CAST }, &NOBODY, &AT_ONCE).is_empty());
        // The shield goes on the target and stays until the cast ends, at its own size and both rows' scales, the
        // visual row's offset along its own axes, stood off toward the caster's point 2 and facing it.
        let models: Vec<&ModelPlay> = all.iter().filter_map(|p| if let VisualPlay::Model(m) = p { Some(m) } else { None }).collect();
        let shield = ModelPlay {
            unit: 8,
            path: r"Art\FX\Shield.m3".into(),
            attachment: 180,
            item_slot: 20,
            item_side: 1,
            sequence: 150,
            birth: true,
            delay_ms: 30,
            event: 0,
            duration_ms: None,
            scale: 2.4,
            rotation: [90.0, 0.0, 0.0],
            unit_scale: false,
            offset: [0.0, 0.5, 0.0],
            offset_local: true,
            attach: Attach::Toward,
            aim: true,
            face_target: false,
            other: 7,
            other_attachment: 2,
            target: 8,
            tint: 0xFF00_FF00,
        };
        assert_eq!(models, [&shield]);
    }

    #[test]
    fn a_camera_effect_reaches_its_unit_or_a_range() {
        let play = |range| CameraPlay { unit: 7, sequence: 1240, delay_ms: 0, event: 0, duration_ms: None, range };
        assert!(play([0.0; 2]).reaches(true, None) && !play([0.0; 2]).reaches(false, Some(1.0)));
        let ring = play([30.0, 60.0]);
        assert_eq!([0.0, 30.0, 59.9, 60.0].map(|d| ring.reaches(d == 0.0, Some(d))), [false, true, true, false]);
    }

    #[test]
    fn an_effect_plays_by_itself() {
        let v = visuals();
        // Another unit's plays on its own channel, the controlled one's on the one others' spells use.
        for (controlled, own_channel) in [(false, true), (true, false)] {
            let plays = v.effect_on(10, 7, controlled, |_| false);
            let p = sequences(&plays)[0];
            assert_eq!((p.unit, p.sequences, p.duration_ms, p.priority), (7, [100, 101, 102], None, 100));
            assert_eq!((p.own_channel, p.delay_ms, p.event), (own_channel, 0, 0));
            assert_eq!(sounds(&plays)[0].sounds.stop, 501);
        }
        let plays = v.effect_on(16, 7, false, |_| false);
        let [VisualPlay::Model(m)] = &plays[..] else { panic!("{plays:?}") };
        assert_eq!((m.unit, m.attachment, m.scale, m.offset, m.attach), (7, 180, 1.2, [0.0; 3], Attach::Point));
        assert_eq!((m.duration_ms, m.other, m.target), (None, 0, 0));
        let range = [0.0; 2];
        let camera = CameraPlay { unit: 7, sequence: 1240, delay_ms: 40, event: 0, duration_ms: Some(333), range };
        assert_eq!(v.effect_on(19, 7, true, |_| false), [VisualPlay::Camera(camera)]);
        // A type that is only heard, one with a prerequisite, and no row at all.
        assert!(matches!(&v.effect_on(14, 7, false, |_| false)[..], [VisualPlay::Sound(_)]));
        assert!(v.effect_on(15, 7, false, |_| false).is_empty() && v.effect_on(99, 7, false, |_| true).is_empty());
        // Which plays for one who has it.
        assert!(!v.effect_on(15, 7, false, |id| id != 0).is_empty());
    }

    #[test]
    fn a_go_swings_and_wounds_by_the_hit() {
        let v = visuals();
        let hit = |unit, hit_kind| HitTarget { unit, flags: 4, hit_kind };
        let skipped = HitTarget { unit: 11, flags: 0, hit_kind: 0 };
        let plays = sequences(&v.go(&AT_ENEMY, &CAST, 0, &[hit(9, 0), hit(10, 1), skipped], &NOBODY, &AT_ONCE));
        let seen: Vec<_> = plays.iter().map(|p| (p.unit, p.sequences[0], p.event, p.delay_ms, p.remap)).collect();
        assert_eq!(seen, [(7, 110, 0, 75, true), (9, 1472, 2, 0, true), (10, 1473, 2, 0, false)]);
        assert_eq!(plays[1].duration_ms, Some(0));
        assert!(!plays[1].own_channel);
        // Stage 4 outranks stage 2 on a target.
        assert!(plays[2].priority > plays[1].priority);
    }

    #[test]
    fn a_go_puts_its_world_models() {
        let v = visuals();
        let hit = |unit| HitTarget { unit, flags: 4, hit_kind: 0 };
        let worlds = |spell: &SpellCast, cast: &VisualCast, targets: &[HitTarget]| -> Vec<WorldModelPlay> {
            let plays = v.go(spell, cast, 0, targets, &NOBODY, &AT_ONCE).into_iter();
            plays.filter_map(|p| if let VisualPlay::World(w) = p { Some(w) } else { None }).collect()
        };
        let seen = |w: &[WorldModelPlay]| w.iter().map(|w| (w.model.unit, w.at)).collect::<Vec<_>>();
        // On the target at its point, on each unit hit where the cast recorded it, and at the cast's position.
        let plays = worlds(&AT_ENEMY, &CAST, &[hit(8), hit(9)]);
        assert_eq!(seen(&plays), [
            (8, WorldAt::Point), (0, WorldAt::Cast), (8, WorldAt::Recorded), (9, WorldAt::Recorded),
        ]);
        let m = &plays[0].model;
        assert_eq!((&*m.path, m.attachment, m.item_slot, m.delay_ms), (r"Art\FX\Rock.m3", 9, 0, 166));
        assert_eq!((m.birth, m.unit_scale, m.other, m.duration_ms), (false, false, 7, Some(0)));
        // A target that was not hit gets none.
        assert_eq!(seen(&worlds(&AT_ENEMY, &CAST, &[])), [(0, WorldAt::Cast)]);
        // A spell cast at a place puts the target's there, with or without a target.
        let ground = SpellCast { target_type: 4, ..DEFAULT };
        assert_eq!(seen(&worlds(&ground, &CAST, &[])), [(8, WorldAt::CastAsUnit), (0, WorldAt::Cast)]);
        let nobody = VisualCast { target: 0, ..CAST };
        assert_eq!(seen(&worlds(&ground, &nobody, &[])), [(0, WorldAt::CastAsUnit), (0, WorldAt::Cast)]);
    }

    #[test]
    fn a_go_sounds_on_who_it_hits() {
        let v = visuals();
        let hit = |unit, hit_kind| HitTarget { unit, flags: 4, hit_kind };
        let sounds = sounds(&v.go(&AT_ENEMY, &CAST, 0, &[hit(9, 0), hit(10, 1)], &NOBODY, &AT_ONCE));
        let cue = |source, offset_ms, local_only| SoundCue { source, offset_ms, local_only };
        let event = SoundSource::Event;
        let seen: Vec<_> = sounds.iter().map(|p| (p.unit, p.delay_ms, p.event, p.sounds.cues.clone())).collect();
        assert_eq!(seen, [
            (7, 75, 0, vec![cue(event(502), 0, false)]),
            (7, 0, 0, vec![cue(event(503), 10, false), cue(event(504), 20, false)]),
            // The ordinary hit's sounds are another effect's: an impact for the first, the second for the player.
            (9, 0, 2, vec![
                cue(SoundSource::Impact { origin: 0, target: 60 }, 10, false),
                cue(event(504), 20, true),
            ]),
            (10, 0, 2, vec![cue(SoundSource::Impact { origin: 0, target: 0 }, 0, false)]),
        ]);
        // They end with the effect they are played for, not the one they come from.
        let ends: Vec<_> = sounds.iter().map(|p| (p.duration_ms, p.sounds.stop, p.sounds.shared)).collect();
        assert_eq!(ends, [(Some(0), 0, false), (Some(300), 505, true), (Some(0), 505, true), (Some(0), 0, false)]);
    }

    #[test]
    fn pulses_past_the_channel_play_nothing() {
        let channel = SpellCast {
            cast_method: 1, channel_max_time_ms: 2000, channel_pulse_time_ms: 1000, target_type: 1, ..DEFAULT
        };
        let v = visuals();
        assert_eq!(sequences(&v.go(&channel, &VisualCast { executions: 2, ..CAST }, 0, &[], &NOBODY, &AT_ONCE)).len(), 1);
        assert!(v.go(&channel, &VisualCast { executions: 3, ..CAST }, 0, &[], &NOBODY, &AT_ONCE).is_empty());
        assert!(!SpellVisuals::go_ends_loops(&channel));
        assert!(SpellVisuals::go_ends_loops(&AT_ENEMY));
        // A later phase plays its own rows, this one only for the local player.
        let phased = SpellCast { cast_method: method::MULTIPHASE, target_type: 1, ..DEFAULT };
        assert!(v.go(&phased, &CAST, 1, &[], &NOBODY, &AT_ONCE).is_empty());
        assert_eq!(sequences(&v.go(&phased, &VisualCast { local: true, ..CAST }, 1, &[], &NOBODY, &AT_ONCE)).len(), 1);
    }

    #[test]
    fn a_channel_lays_its_field_with_every_pulse_but_the_last() {
        let v = visuals();
        let channel = SpellCast { cast_method: 3, channel_max_time_ms: 3000, channel_pulse_time_ms: 500, ..DEFAULT };
        let fields = |executions| {
            let cast = VisualCast { spell4_id: 3, executions, ..CAST };
            let plays = v.go(&channel, &cast, 0, &[], &NOBODY, &AT_ONCE);
            plays.iter().filter(|p| matches!(p, VisualPlay::World(w) if w.at == WorldAt::Recorded)).count()
        };
        assert_eq!([1, 2, 6, 7].map(fields), [1, 1, 1, 0]);
    }

    #[test]
    fn wounds_follow_the_attackers_side() {
        assert_eq!(wound(SEQ_WOUND_R2L, 0.0, 1.0), 1472);
        assert_eq!(wound(SEQ_WOUND_R2L, 0.0, -1.0), 1473);
        assert_eq!(wound(SEQ_WOUND_L2R, 0.9, 0.1), 1474);
        assert_eq!(wound(SEQ_WOUND_L2R, -0.9, 0.1), 1475);
        assert_eq!(wound(150, 0.9, 0.1), 150);
    }

    #[test]
    fn weapons_swap_the_sequence() {
        let mut names = vec!["modelSequenceId"];
        names.extend(WEAPON_COLUMNS);
        let t = tbl("ModelSequenceByWeapon", &names, &[&[1473, 1496, 1483, 1477, 1487, 1491, 1508, 1504, 1500, 0, 7342]]);
        let r = SequenceRemap::from_tbl(&t).unwrap();
        assert_eq!([0, 1, 5, 9, 10, 11].map(|w| r.resolve(1473, w)), [1473, 1496, 1491, 1473, 7342, 1473]);
        assert_eq!(r.resolve(150, 1), 150);
    }

    #[test]
    fn the_upper_body_outranks_running_legs() {
        // Classes 2 (moving) and 3 (an upper body action), with the rows the game ships.
        let t = tbl("ModelBonePriority", &["BoneID", "BoneSetID", "Priority"], &[&[0, 2, 30], &[0, 3, 20], &[1, 3, 40]]);
        let p = BonePriorities::from_tbl(&t).unwrap();
        // Root, spine, hand (no id of its own), leg.
        let bones = [(128, None), (1, Some(0)), (0, Some(1)), (5, Some(0))];
        assert_eq!(p.for_skeleton(3, bones), [20, 40, 40, 20]);
        assert_eq!(p.for_skeleton(2, bones), [30; 4]);
        assert_eq!(p.for_skeleton(99, bones), [0; 4]);
        assert_eq!((action_class(1, true), action_class(0, true), action_class(9, false)), (3, 9, 13));
        assert_eq!((locomotion_class(150), locomotion_class(152)), (1, 2));
        assert_eq!((locomotion_class(151), locomotion_class(7669)), (1, 2));
    }

    #[test]
    fn a_row_at_the_casts_position_plays_on_the_caster_when_it_is_no_world_model() {
        let row = VisualRow {
            on: 8, stage: STAGE_GO, stage_flags: 0, event: 0, pre_delay_ms: 0, phases: 1, offset: [0.0, 0.8, 7.5],
            scale: 1.0, other_attachment: 0, sounds: None, gates: Gates::default(),
            effect: Some(Effect::Sequence(SequenceEffect { sequences: [110, 0, 0], ..Default::default() })),
        };
        let mut v = SpellVisuals::default();
        v.groups.insert(5, VisualGroup { rows: vec![row], ..Default::default() });
        let cast = VisualCast { visual_group: 5, ..CAST };
        let plays = sequences(&v.go(&AT_ENEMY, &cast, 0, &[], &NOBODY, &AT_ONCE));
        assert_eq!(plays.iter().map(|p| p.unit).collect::<Vec<_>>(), [CAST.caster]);
    }

    #[test]
    fn a_row_that_waits_for_the_missile_plays_on_each_unit_as_it_gets_there() {
        let row = |stage_flags| VisualRow {
            on: 4, stage: STAGE_GO, stage_flags, event: 0, pre_delay_ms: 200, phases: u32::MAX, offset: [0.0; 3], scale: 1.0,
            other_attachment: 0, sounds: None, gates: Gates::default(),
            effect: Some(Effect::Sequence(SequenceEffect { sequences: [110, 0, 0], ..Default::default() })),
        };
        let group = VisualGroup { rows: vec![row(STAGE_ON_ARRIVAL), row(0)], ..Default::default() };
        let mut v = SpellVisuals::default();
        v.groups.insert(5, group);
        let cast = VisualCast { visual_group: 5, ..CAST };
        let hit = |unit| HitTarget { unit, flags: 4, hit_kind: 0 };
        let flight = |unit, other| if other == 7 { unit } else { 0 };
        let plays = sequences(&v.go(&AT_ENEMY, &cast, 0, &[hit(40), hit(90)], &NOBODY, &flight));
        let delays: Vec<_> = plays.iter().map(|p| (p.unit, p.delay_ms)).collect();
        assert_eq!(delays, [(40, 240), (40, 200), (90, 290), (90, 200)]);
    }
}
