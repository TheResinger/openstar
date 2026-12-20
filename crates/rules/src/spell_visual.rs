//! The animations and sounds a spell plays on its caster and targets (`spec/rules/spell-animation.md`,
//! `spec/rules/audio.md` §8).
//!
//! `Spell4.spell4VisualGroupId` names a `Spell4VisualGroup`, whose `Spell4Visual` rows say when (a stage of the
//! cast) and on whom (`targetTypeFlags`) each `VisualEffect` plays. Kept here are the sequences of the effects of
//! `visualType` 0, played on the unit itself, and the sounds of every type: models, beams and the others are not.
//!
//! - [`SpellVisuals::start`]: 0x07FF SpellStart / 0x07FD SpellStartOwn (`FUN_140540c10`).
//! - [`SpellVisuals::go`]: 0x07F4 SpellGo (`FUN_140541130`).
//! - [`SequenceRemap`]: the sequence a unit plays for one asked for, by its movement mode and weapon
//!   (`FUN_1401db470`).
//! - [`BonePriorities`]: which of several sequences playing at once moves each bone (`ModelBonePriority.tbl`,
//!   `FUN_1402eb270`).
//!
//! **PROVISIONAL**: a row or effect with a `prerequisiteId` is left out (the client tests it, `FUN_140543630`);
//! the finish stages (3 and 6) and 0x0818's added targets play nothing.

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
/// `Spell4Visual.stageFlags`: a stage 2 row left out of the ordinary hits, and of the critical ones.
const STAGE_NOT_CRITICAL: u32 = 0x1;
const STAGE_ONLY_CRITICAL: u32 = 0x2;
/// `Spell4Visual.stageFlags`: the target row plays on the cast's target whether or not it was hit.
const STAGE_ALWAYS_ON_TARGET: u32 = 0x200;
/// `Spell4Visual.stageFlags`: only for the local player's casts.
const STAGE_LOCAL_ONLY: u32 = 0x4000;

/// The stages of a cast, as `FUN_140542e20` counts them.
const STAGE_START: u32 = 1;
const STAGE_GO: u32 = 2;
const STAGE_GO_CRITICAL: u32 = 4;

/// `Default_Wound_R2L` and `Default_Wound_L2R`, which become the wound for the attacker's side ([`wound`]).
pub const SEQ_WOUND_R2L: u16 = 1472;
pub const SEQ_WOUND_L2R: u16 = 1473;

/// A `VisualEffect` row of type 0.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct SequenceEffect {
    /// `modelSequenceIdTarget00..02`: the birth, the loop and the death.
    sequences: [u16; 3],
    flags: u32,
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

/// What an effect has to play.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Effect {
    pub(crate) start_delay_ms: u32,
    /// `duration`, `None` until the cast ends it.
    pub(crate) duration_ms: Option<u32>,
    sequence: Option<SequenceEffect>,
    pub(crate) sounds: Option<Arc<EffectSounds>>,
}

/// A `Spell4Visual` row.
#[derive(Debug, Clone, PartialEq)]
struct VisualRow {
    on: u32,
    stage: u32,
    stage_flags: u32,
    /// `modelEventIdDelay`: the moment of the caster's animation it waits for.
    event: u32,
    pre_delay_ms: u32,
    phases: u32,
    effect: Effect,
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

/// What a stage of a cast plays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plays {
    pub sequences: Vec<SequencePlay>,
    pub sounds: Vec<SoundPlay>,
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

/// Every spell's sequences and sounds, by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellVisuals {
    groups: HashMap<u32, VisualGroup>,
    /// `Spell4` id → (group, `modelSequencePriorityCaster`, `modelSequencePriorityTarget`), for the spells whose
    /// group plays a sequence or a sound.
    spells: HashMap<u32, (u32, u32, u32)>,
}

/// Every `VisualEffect` row by its id. **PROVISIONAL**: but for those with a `prerequisiteId`.
pub(crate) fn read_effects(e: &Tbl) -> Result<HashMap<u32, Effect>, Error> {
    let (id, kind, delay, duration, flags, prerequisite) = (
        column(e, "ID")?,
        column(e, "visualType")?,
        column(e, "startDelay")?,
        column(e, "duration")?,
        column(e, "flags")?,
        column(e, "prerequisiteId")?,
    );
    let targets = [
        column(e, "modelSequenceIdTarget00")?,
        column(e, "modelSequenceIdTarget01")?,
        column(e, "modelSequenceIdTarget02")?,
    ];
    let sounds = [0, 1, 2, 3, 4, 5]
        .map(|i| (e.column_index(&format!("soundEventId{i:02}")), e.column_index(&format!("soundEventOffset{i:02}"))));
    let sound_stop = e.column_index("soundEventIdStop");
    let effects = (0..e.row_count)
        .filter(|&r| e.u32(r, prerequisite) == 0)
        .map(|r| {
            let flags = e.u32(r, flags);
            let sequence = SequenceEffect { sequences: targets.map(|c| e.u32(r, c) as u16), flags };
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
            let effect = Effect {
                start_delay_ms: e.u32(r, delay),
                duration_ms: (flags & EFFECT_PERSISTENT == 0 && duration != u32::MAX).then_some(duration),
                sequence: (e.u32(r, kind) == 0 && sequence.sequences != [0; 3]).then_some(sequence),
                sounds: (!sounds.cues.is_empty() || sounds.stop != 0).then(|| Arc::new(sounds)),
            };
            (e.u32(r, id), effect)
        })
        .collect();
    Ok(effects)
}

impl SpellVisuals {
    pub fn from_tbls(t: SpellVisualTables) -> Result<SpellVisuals, Error> {
        let effects = read_effects(t.effect)?;
        let v = t.visual;
        let id = column(v, "ID")?;
        let (on, stage, stage_flags) =
            (column(v, "targetTypeFlags")?, column(v, "stageType")?, column(v, "stageFlags")?);
        let (effect, event) = (column(v, "visualEffectId")?, column(v, "modelEventIdDelay")?);
        let (pre_delay, phases) = (column(v, "preDelayTimeMs")?, column(v, "phaseFlags")?);
        let prerequisite = column(v, "prerequisiteId")?;
        let effect_sound = v.column_index("visualEffectIdSound");
        let numbered = |name: &str| [0, 1, 2, 3, 4, 5].map(|i| v.column_index(&format!("{name}{i:02}")));
        let types = numbered("soundEventType");
        let (origins, hit) = (numbered("soundImpactDescriptionIdOrigin"), numbered("soundImpactDescriptionIdTarget"));
        let rows: HashMap<u32, VisualRow> = (0..v.row_count)
            .filter(|&r| v.u32(r, prerequisite) == 0)
            .map(|r| {
                let uint = |c: Option<usize>| c.map_or(0, |c| v.u32(r, c));
                // `FUN_14054eb60`: the sounds are another effect's when the row names one.
                let sound_effect = effects.get(&uint(effect_sound));
                let mut effect = effects.get(&v.u32(r, effect)).or(sound_effect).cloned().unwrap_or_default();
                if let Some(other) = sound_effect {
                    effect.sounds = other.sounds.clone();
                }
                let kinds = types.map(uint);
                let (origins, hit) = (origins.map(uint), hit.map(uint));
                if kinds != [0; 6] {
                    let mut sounds = effect.sounds.as_deref().cloned().unwrap_or_default();
                    for (i, kind) in kinds.into_iter().enumerate().filter(|(_, kind)| *kind != 0) {
                        while sounds.cues.len() <= i {
                            let source = SoundSource::Event(0);
                            sounds.cues.push(SoundCue { source, offset_ms: 0, local_only: false });
                        }
                        let cue = &mut sounds.cues[i];
                        cue.local_only = kind & SOUND_LOCAL_ONLY != 0;
                        if kind & SOUND_IMPACT != 0 {
                            cue.source = SoundSource::Impact { origin: origins[i], target: hit[i] };
                        }
                    }
                    effect.sounds = Some(Arc::new(sounds));
                }
                let row = VisualRow {
                    on: v.u32(r, on),
                    stage: v.u32(r, stage),
                    stage_flags: v.u32(r, stage_flags),
                    event: v.u32(r, event),
                    pre_delay_ms: v.u32(r, pre_delay),
                    phases: v.u32(r, phases),
                    effect,
                };
                (v.u32(r, id), row)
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
                    rows: visuals.iter().filter_map(|&c| rows.get(&g.u32(r, c)).cloned()).collect(),
                };
                (g.u32(r, id), group)
            })
            .filter(|(_, group)| group.primary.iter().chain(group.rows.iter().map(|r| &r.effect)).any(Effect::plays))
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
            .filter(|&r| groups.contains_key(&s.u32(r, group)))
            .map(|r| {
                let (caster, target) = priorities.get(&s.u32(r, base)).copied().unwrap_or_default();
                (s.u32(r, id), (s.u32(r, group), caster, target))
            })
            .collect();
        Ok(SpellVisuals { groups, spells })
    }

    /// How many spells play a sequence or a sound.
    pub fn len(&self) -> usize {
        self.spells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spells.is_empty()
    }

    fn group(&self, spell4_id: u32) -> Option<&VisualGroup> {
        self.groups.get(&self.spells.get(&spell4_id)?.0)
    }

    /// The caster's sequence whose events time the cast's other visuals: the last of the primary effect's
    /// (`cast + 0x58`).
    pub fn event_sequence(&self, spell4_id: u32) -> Option<u16> {
        self.group(spell4_id)?.primary.as_ref()?.sequence?.sequences.into_iter().rev().find(|&id| id != 0)
    }

    /// Adds the play of `row`, or of the primary effect, on `unit` (`FUN_140543630`).
    fn play(&self, plays: &mut Plays, cast: &VisualCast, effect: &Effect, unit: u32, stage: u32, row: Option<&VisualRow>) {
        let delay_ms = effect.start_delay_ms + row.map_or(0, |r| r.pre_delay_ms);
        let event = row.map_or(0, |r| r.event);
        if let Some(sequence) = &effect.sequence {
            let play = self.sequence(cast, sequence, unit, stage);
            plays.sequences.push(SequencePlay { delay_ms, event, duration_ms: effect.duration_ms, ..play });
        }
        if let Some(sounds) = effect.sounds.clone() {
            plays.sounds.push(SoundPlay { unit, sounds, delay_ms, event, duration_ms: effect.duration_ms });
        }
    }

    /// The play of a sequence, but for its times.
    fn sequence(&self, cast: &VisualCast, effect: &SequenceEffect, unit: u32, stage: u32) -> SequencePlay {
        let on_caster = unit == cast.caster;
        let (_, caster_priority, target_priority) = self.spells.get(&cast.spell4_id).copied().unwrap_or_default();
        let priority = if on_caster { caster_priority } else { target_priority };
        // `FUN_140542e20`.
        let by_stage = [1, 1, 1, 0, 2, 2, 0, 0, 1, 3].get(stage as usize).copied().unwrap_or(0);
        SequencePlay {
            unit,
            sequences: effect.sequences,
            delay_ms: 0,
            event: 0,
            duration_ms: None,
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
    pub fn start(&self, spell: &SpellCast, cast: &VisualCast) -> Plays {
        let mut plays = Plays::default();
        let Some(group) = self.group(cast.spell4_id) else { return plays };
        if let Some(effect) = &group.primary {
            self.play(&mut plays, cast, effect, cast.caster, STAGE_START, None);
        }
        let target = if spell.is_self() { cast.caster } else { cast.target };
        for row in group.rows.iter().filter(|r| r.stage == STAGE_START && r.shown(cast)) {
            for (bit, unit) in [(1, cast.caster), (2, target)] {
                if row.on & bit != 0 && unit != 0 {
                    self.play(&mut plays, cast, &row.effect, unit, STAGE_START, Some(row));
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
    /// (`0x14053edad`). A channel's last pulse, which ends it, plays nothing.
    pub fn go(&self, spell: &SpellCast, cast: &VisualCast, phase: u8, targets: &[HitTarget]) -> Plays {
        let mut plays = Plays::default();
        let Some(group) = self.group(cast.spell4_id) else { return plays };
        let multiphase = spell.cast_method == method::MULTIPHASE;
        let pulses = spell.pulses();
        if !multiphase && pulses > 1 && cast.executions >= pulses {
            return plays;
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
        let at_target = spell.cast_method == 3 || matches!(spell.target_type, 4 | 7 | 8);
        for row in rows.iter().filter(|r| in_stage(r, stage)) {
            if row.on & 1 != 0 {
                self.play(&mut plays, cast, &row.effect, cast.caster, stage, Some(row));
            }
            if row.on & 2 != 0 {
                let unit = if spell.is_self() {
                    cast.caster
                } else if at_target || row.stage_flags & STAGE_ALWAYS_ON_TARGET != 0 || hit.is_some() {
                    cast.target
                } else {
                    0
                };
                if unit != 0 {
                    self.play(&mut plays, cast, &row.effect, unit, stage, Some(row));
                }
            }
        }
        for t in targets.iter().filter(|t| t.flags & 4 != 0) {
            let stage = stage_of(t.hit_kind == 1);
            for row in rows.iter().filter(|r| r.on & 4 != 0 && in_stage(r, stage)) {
                self.play(&mut plays, cast, &row.effect, t.unit, stage, Some(row));
            }
        }
        plays
    }
}

impl Effect {
    fn plays(&self) -> bool {
        self.sequence.is_some() || self.sounds.is_some()
    }
}

impl VisualRow {
    fn shown(&self, cast: &VisualCast) -> bool {
        self.stage_flags & STAGE_LOCAL_ONLY == 0 || cast.local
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

/// The sequence a unit plays for the one asked for, by the weapon it holds (`FUN_1401db470` over
/// `ModelSequenceByWeapon.tbl`).
///
/// **PROVISIONAL**: the seat postures and the swim, hover and fly modes (`ModelSequenceByMode.tbl`), which come
/// first, are not applied: no unit is drawn seated or in those modes yet.
#[derive(Debug, Clone, Default)]
pub struct SequenceRemap {
    by_weapon: HashMap<u16, [u16; 10]>,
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
        Ok(SequenceRemap { by_weapon })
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

/// The class of a sequence the legs play (`FUN_14046cdc0`): 1 standing, 2 moving or in the air.
pub fn locomotion_class(sequence: u16) -> u32 {
    use crate::locomotion::*;
    match sequence {
        SEQ_RUN | SEQ_WALK | SEQ_WALK_BACKWARDS | SEQ_SPRINT | SEQ_JUMP_START | SEQ_JUMP_LOOP
        | SEQ_DOUBLE_JUMP_START | SEQ_JUMP_LAND_RUN | SEQ_JUMP_LAND_SPRINT | SEQ_JUMP_LAND_BACKWARDS
        | SEQ_WALK_START | SEQ_RUN_START | SEQ_SPRINT_START | SEQ_STRAFE_LEFT | SEQ_STRAFE_RIGHT => 2,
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
        let model = Model {
            name: name.into(),
            columns: columns.iter().map(|n| (n.to_string(), ColType::U32, 0)).collect(),
            record_size: columns.len() * 4,
            cells: rows.iter().flat_map(|r| r.iter().map(|&v| Cell::W(v))).collect(),
        };
        Tbl::parse(model.to_bytes()).unwrap()
    }

    /// Spell 1: a looped cast (primary), a swing on the caster when it goes, a wound on each target as the swing
    /// lands, and a harder one on a critical hit.
    fn visuals() -> SpellVisuals {
        let effect = tbl(
            "VisualEffect",
            &[
                "ID", "visualType", "startDelay", "duration", "modelSequenceIdTarget00", "modelSequenceIdTarget01",
                "modelSequenceIdTarget02", "flags", "prerequisiteId", "soundEventId00", "soundEventOffset00",
                "soundEventId01", "soundEventOffset01", "soundEventIdStop",
            ],
            &[
                &[10, 0, 0, 0, 100, 101, 102, 4, 0, 500, 0, 0, 0, 501],
                &[11, 0, 50, 0, 110, 0, 0, 0, 0, 502, 0, 0, 0, 0],
                &[12, 0, 0, 0, 1472, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                &[13, 0, 0, 0, 1473, 0, 0, 0x1000, 0, 0, 0, 0, 0, 0],
                &[14, 7, 0, 300, 0, 0, 0, 0x2000, 0, 503, 10, 504, 20, 505],
                &[15, 0, 0, 0, 115, 0, 0, 0, 9, 506, 0, 0, 0, 0],
            ],
        );
        let visual = tbl(
            "Spell4Visual",
            &[
                "ID", "targetTypeFlags", "stageType", "stageFlags", "visualEffectId", "modelEventIdDelay",
                "preDelayTimeMs", "phaseFlags", "prerequisiteId", "visualEffectIdSound", "soundEventType00",
                "soundEventType01", "soundImpactDescriptionIdTarget00",
            ],
            &[
                &[20, 1, 2, 0, 11, 0, 25, 1, 0, 0, 0, 0, 0],
                &[21, 4, 2, 1, 12, 2, 0, 1, 0, 14, 1, 2, 60],
                &[22, 4, 2, 2, 13, 2, 0, 1, 0, 0, 1, 0, 0],
                &[23, 1, 2, 0, 14, 0, 0, 1, 0, 0, 0, 0, 0],
                &[24, 1, 1, 0, 15, 0, 0, 1, 0, 0, 0, 0, 0],
                &[25, 1, 2, 0x4000, 11, 0, 0, 2, 0, 0, 0, 0, 0],
            ],
        );
        let mut columns = vec!["ID".to_string(), "visualEffectIdPrimaryCaster".to_string()];
        columns.extend((0..6).map(|i| format!("spell4VisualIdVisual{i:02}")));
        let names: Vec<&str> = columns.iter().map(String::as_str).collect();
        SpellVisuals::from_tbls(SpellVisualTables {
            spell4: &tbl(
                "Spell4",
                &["ID", "spell4BaseIdBaseSpell", "spell4VisualGroupId"],
                &[&[1, 5, 30], &[2, 5, 0]],
            ),
            spell4_base: &tbl(
                "Spell4Base",
                &["ID", "modelSequencePriorityCaster", "modelSequencePriorityTarget"],
                &[&[5, 2, 0]],
            ),
            visual_group: &tbl("Spell4VisualGroup", &names, &[&[30, 10, 20, 21, 22, 23, 24, 25]]),
            visual: &visual,
            effect: &effect,
        })
        .unwrap()
    }

    const CAST: VisualCast = VisualCast { spell4_id: 1, caster: 7, target: 8, executions: 1, local: false };
    const AT_ENEMY: SpellCast = SpellCast { target_type: 1, ..DEFAULT };
    const DEFAULT: SpellCast = SpellCast {
        cast_method: 0, cast_bar_type: 0, cast_time_ms: 0, threshold_time_ms: 0, channel_initial_delay_ms: 0,
        channel_max_time_ms: 0, channel_pulse_time_ms: 0, name_text_id: 0, cooldown_ids: [0; 3], cooldown_ms: 0,
        tags: [0; 5], base_id: 0, tier: 0, school: 0, spell_class: 0, spell_duration_ms: 0, ui_flags: 0,
        property_flags: 0, beneficial: false, icon_text_ids: [0; 3], ability_point_cost: 0, training_cost: 0,
        las_tier_text_id: 0, description_text_id: 0, caster_prerequisite: 0, las_tier_point_text_id: 0,
        tooltip_cast_time_ms: 0, cast_info_text_id: 0, cost_info_text_id: 0, min_range: 0.0, max_range: 0.0,
        innate_costs: [(0, 0); 2], innate_requirements: [(0, 0, 0); 2], target_type: 0, positional_aoe: 0,
        charges: [0; 3], spell_type: 0, global_cooldown: 0,
    };

    #[test]
    fn a_cast_starts_with_its_primary_effect() {
        let v = visuals();
        assert_eq!(v.len(), 1);
        let plays = v.start(&AT_ENEMY, &CAST);
        // The stage 1 row's effect has a prerequisite and is left out.
        assert_eq!((plays.sequences.len(), plays.sounds.len()), (1, 1));
        assert_eq!((plays.sounds[0].sounds.stop, plays.sounds[0].duration_ms), (501, None));
        let p = plays.sequences[0];
        assert_eq!((p.unit, p.sequences, p.duration_ms, p.own_channel), (7, [100, 101, 102], None, true));
        // Caster, stage 1, priority 2: 1 + (1 + 2·3)·2.
        assert_eq!(p.priority, 15);
        assert_eq!(v.event_sequence(1), Some(102));
        assert_eq!(v.start(&AT_ENEMY, &VisualCast { spell4_id: 2, ..CAST }), Plays::default());
    }

    #[test]
    fn a_go_swings_and_wounds_by_the_hit() {
        let v = visuals();
        let hit = |unit, hit_kind| HitTarget { unit, flags: 4, hit_kind };
        let skipped = HitTarget { unit: 11, flags: 0, hit_kind: 0 };
        let plays = v.go(&AT_ENEMY, &CAST, 0, &[hit(9, 0), hit(10, 1), skipped]).sequences;
        let seen: Vec<_> = plays.iter().map(|p| (p.unit, p.sequences[0], p.event, p.delay_ms, p.remap)).collect();
        assert_eq!(seen, [(7, 110, 0, 75, true), (9, 1472, 2, 0, true), (10, 1473, 2, 0, false)]);
        assert_eq!(plays[1].duration_ms, Some(0));
        assert!(!plays[1].own_channel);
        // Stage 4 outranks stage 2 on a target.
        assert!(plays[2].priority > plays[1].priority);
    }

    #[test]
    fn a_go_sounds_on_who_it_hits() {
        let v = visuals();
        let hit = |unit, hit_kind| HitTarget { unit, flags: 4, hit_kind };
        let sounds = v.go(&AT_ENEMY, &CAST, 0, &[hit(9, 0), hit(10, 1)]).sounds;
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
        assert_eq!(v.go(&channel, &VisualCast { executions: 2, ..CAST }, 0, &[]).sequences.len(), 1);
        assert_eq!(v.go(&channel, &VisualCast { executions: 3, ..CAST }, 0, &[]), Plays::default());
        assert!(!SpellVisuals::go_ends_loops(&channel));
        assert!(SpellVisuals::go_ends_loops(&AT_ENEMY));
        // A later phase plays its own rows, this one only for the local player.
        let phased = SpellCast { cast_method: method::MULTIPHASE, target_type: 1, ..DEFAULT };
        assert_eq!(v.go(&phased, &CAST, 1, &[]), Plays::default());
        assert_eq!(v.go(&phased, &VisualCast { local: true, ..CAST }, 1, &[]).sequences.len(), 1);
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
    }
}
