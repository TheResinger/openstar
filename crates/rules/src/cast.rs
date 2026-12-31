//! A cast's duration and whether it shows a cast bar, as the client decides them when a cast starts
//! (`spec/protocol/0x07FF-SpellStart.md`, `_COMBAT.md` step 3).
//!
//! The client builds a spell descriptor from `Spell4` and its `Spell4Base` row (`FUN_140568540`) and reads it in
//! `FUN_14053d1f0` (cast creation: the duration at `cast + 0x50`) and `FUN_1407a1820` (whether the caster's cast bar,
//! `unit + 0x1600`, names the cast). The descriptor fields used here, with the columns `FUN_140568540` copies them
//! from:
//!
//! | descriptor | column |
//! |---|---|
//! | `+0x18` | `Spell4Base.castMethod` (`Spell4Base + 0x50`) |
//! | `+0x1c` | `Spell4.castTime` (`Spell4 + 0x1c`) |
//! | `+0x2c` | `Spell4Base.castBarType` (`Spell4Base + 0x60`) |
//! | `+0x184` | `Spell4.thresholdTime` (`Spell4 + 0xc8`) |
//!
//! The spell's channel record (spell info `+ 0x50`: initial delay, max time, pulse time) comes from
//! `Spell4.channelInitialDelay` / `channelMaxTime` / `channelPulseTime`.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `Spell4Base.castMethod` values `FUN_1407a1820` tells apart.
pub mod method {
    pub const NORMAL: u32 = 0;
    pub const CHANNELED: u32 = 1;
    pub const PRESS_HOLD: u32 = 2;
    pub const CHARGE_RELEASE: u32 = 7;
    pub const MULTIPHASE: u32 = 8;
    /// An aura: it lasts for the spell's `spellDuration`, like the field of the Medic's *Nullifier*.
    pub const AURA: u32 = 10;
}

/// What the cast rules read of one `Spell4` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpellCast {
    pub cast_method: u32,
    pub cast_bar_type: u32,
    pub cast_time_ms: u32,
    pub threshold_time_ms: u32,
    pub channel_initial_delay_ms: u32,
    pub channel_max_time_ms: u32,
    pub channel_pulse_time_ms: u32,
    /// `Spell4Base.localizedTextIdName`, the cast bar's name.
    pub name_text_id: u32,
    /// `Spell4.spellCoolDownId00..02`: the cooldown groups (`SpellCoolDown.tbl`) the spell shares, 0 for none.
    /// `Spell:GetCooldownRemaining` (`FUN_1405ea720`) reads them in order and stops at the first 0.
    pub cooldown_ids: [u32; 3],
    /// `Spell4.spellCoolDown`, the spell's own cooldown in ms (the first word of the spell's cooldown record,
    /// `spell + 0x38`, whose next three are [`Self::cooldown_ids`]; `FUN_1407a1120`, `spec/rules/spell-tooltips.md`).
    pub cooldown_ms: u32,
    /// `Spell4.spell4TagId00..04` (descriptor `+0x198`). The client keeps a tag only when `Spell4Tag.tbl` has its
    /// row; build 16042 has 11 rows, covering every tag `Spell4.tbl` uses (`CodeEnumSpellTag` 1..=11), so they are
    /// taken as they are.
    pub tags: [u32; 5],
    /// `Spell4.spell4BaseIdBaseSpell` (descriptor `+0x04`, `Spell:GetBaseSpellId`).
    pub base_id: u32,
    /// `Spell4.tierIndex` (descriptor `+0x08`, a byte, `Spell:GetTier`).
    pub tier: u8,
    /// `Spell4Base.school` (descriptor `+0xf4`, `Spell:GetSchool`).
    pub school: u32,
    /// `Spell4Base.spellClass` (descriptor `+0xf8`, `Spell:GetClass`): `Spell.CodeEnumSpellClass`, which also
    /// sorts a buff for dispels ([`crate::buff`]).
    pub spell_class: u32,
    /// `Spell4.spellDuration` in ms (descriptor `+0x20`): how long a cast of method 10 keeps its buffs.
    pub spell_duration_ms: u32,
    /// `Spell4.uiFlags`, which `FUN_140568540` scatters into descriptor `+0x10c` / `+0x108` ([`crate::buff`]).
    pub ui_flags: u32,
    /// `Spell4.propertyFlags` (descriptor `+0x108`, bit by bit).
    pub property_flags: u32,
    /// `Spell4TargetMechanics.flags & 1` of the base spell's `spell4TargetMechanicId` (descriptor `+0x10c` bit
    /// 0x4000000, `Spell:IsBeneficial`).
    pub beneficial: bool,
    /// `Spell4.localizedTextIdCasterIconSpellText`, `...PrimaryTargetIconSpellText` and
    /// `...SecondaryTargetIconSpellText` (the spell record `+0x24 / +0x28 / +0x2c`, `FUN_14055e180`): a buff's
    /// tooltip on the caster, the cast's target and anyone else.
    pub icon_text_ids: [u32; 3],
    /// `Spell4.abilityPointCost` (descriptor `+0x18c`): the tier points this tier costs, which `FUN_1403ba550`
    /// copies into the Ability Book record's cost per tier (`AbilityBook.GetAbilitiesList`'s `nTierPointCost`).
    pub ability_point_cost: u32,
    /// `Spell4.trainingCost` (descriptor `+0x190`, `nTrainingCost`).
    pub training_cost: u32,
    /// `Spell4.localizedTextIdLASTier`, spell text record `+0x34` (`FUN_14055e180`; `strTierBonusDescription`).
    pub las_tier_text_id: u32,
    /// `Spell4.localizedTextIdActionBarTooltip`, spell text record `+0x20` (`FUN_14055e180`;
    /// `strAbilityDescription`, `Spell:GetTooltips().strLASTooltip`).
    pub description_text_id: u32,
    /// `Spell4.prerequisiteIdCasterCast` (`+0x16c`): what a tooltip says of an item spell its user cannot cast.
    pub caster_prerequisite: u32,
    /// `Spell4.spell4IdPetSwitch` (`+0x194`): the spell the ability casts instead while the pet this one summoned lives
    /// (`FUN_1405a4b80`; 0 for none).
    pub pet_switch: u32,
    /// `Spell4Base.localizedTextIdLASTierPoint`, spell text record `+0x38` (`FUN_14055e180`;
    /// `strAbilityPerTierPointDescription`).
    pub las_tier_point_text_id: u32,
    /// `Spell4.tooltipCastTime` in ms, spell text record `+0x48` (`Spell:GetCastTimeOverride`).
    pub tooltip_cast_time_ms: u32,
    /// `Spell4.localizedTextIdTooltipCastInfo` / `localizedTextIdTooltipCostInfo`, spell text record `+0x4c` /
    /// `+0x50` (`Spell:GetCastInfoString` / `GetCostInfoString`).
    pub cast_info_text_id: u32,
    pub cost_info_text_id: u32,
    /// `Spell4.targetMinRange` / `targetMaxRange` (descriptor `+0x6c` / `+0x70`).
    pub min_range: f32,
    pub max_range: f32,
    /// `Spell4.spell4ConditionsIdCaster` (descriptor `+0x130`): the caster's states it asks for
    /// ([`SpellCasts::caster_conditions`]), 0 for none.
    pub caster_conditions_id: u32,
    /// `Spell4.innateCostType0/1` and `innateCost0/1` (descriptor `+0xa8..+0xb4`): (vital, cost).
    pub innate_costs: [(u32, u32); 2],
    /// `Spell4.casterInnateRequirement0/1`, `casterInnateRequirementValue0/1` and `casterInnateRequirementEval0/1`
    /// (the caster-innate record, spell `+0x40`): (vital, value, eval).
    pub innate_requirements: [(u32, u32, u32); 2],
    /// `Spell4TargetMechanics.targetType` of the base spell's `spell4TargetMechanicId` (descriptor `+0x7c`).
    pub target_type: u32,
    /// `Spell4Base.creature2IdPositionalAoe` (descriptor `+0x9c`).
    pub positional_aoe: u32,
    /// `Spell4Base.telegraphFlagsEnum` (spell text record `+0x6c`): how its telegraphs take their caster
    /// ([`crate::telegraph::BY_ROW`], [`crate::telegraph::SHOWN_BY_CLASS`]).
    pub telegraph_flags: u32,
    /// `Spell4.abilityChargeCount`, `abilityRechargeTime` (ms) and `abilityRechargeCount`: the charge record
    /// (`spellMgr + 0x5b8`). **PROVISIONAL**: that record's builder was not traced; the mapping follows the
    /// columns' order and `spec/protocol/0x0914-AbilityCharges.md`.
    pub charges: [u32; 3],
    /// `Spell4Base.spell4SpellTypesIdSpellType` (descriptor `+0xfc`, from the base row's `+0x40` in
    /// `FUN_140568540`): `Spell4SpellTypes.tbl`, where 5 is `ClassAbility`.
    pub spell_type: u32,
    /// `Spell4.globalCooldownEnum` (descriptor `+0x24`, `FUN_140568540`). `FUN_1405e7490` reads 0 and 2 as a spell
    /// the global cooldown holds back.
    pub global_cooldown: u32,
    /// `Spell4.spellCoolDownIdGlobal` (descriptor `+0x28`): the `SpellCoolDown.tbl` row of the global cooldown a cast
    /// starts ([`crate::global_cooldown`]), 0 for none.
    pub global_cooldown_id: u32,
}

/// `Spell4Tag` ids whose spells cooldown reduction shortens (`FUN_1404823c0`).
pub const COOLDOWN_REDUCTION_TAGS: [u32; 3] = [1, 2, 7];

impl SpellCast {
    /// `FUN_1404823c0`: whether `CooldownReductionModifier` applies, i.e. one of the spell's tags is 1, 2 or 7.
    pub fn cooldown_reducible(&self) -> bool {
        self.tags.iter().any(|t| COOLDOWN_REDUCTION_TAGS.contains(t))
    }

    /// `Spell:GetCooldownTime` (`FUN_1405ea630`) in ms, for a caster whose `CooldownReductionModifier` (property
    /// 136, `unit + 0xa04`) is `cdr`: the spell's cooldown, times `cdr` when [`Self::cooldown_reducible`] and
    /// truncated. The client then applies the caster's cooldown modifiers (`unit + 0x1610`, `FUN_14046a890`), the
    /// active effects of type 73 ([`crate::global_cooldown::CooldownModifier`]), which Openstar does not track.
    pub fn cooldown_time_ms(&self, cdr: f32) -> u32 {
        if self.cooldown_reducible() { (self.cooldown_ms as f32 * cdr) as u32 } else { self.cooldown_ms }
    }

    /// The channel record (spell info `+ 0x50`). `FUN_14055e180` builds it for a cast method of 1 (`Channeled`) or 3
    /// (`ChanneledField`). **PROVISIONAL**: this also asks for a channel pulse and maximum time, as the cast rules
    /// did before the builder was read.
    fn channel(&self) -> Option<(u32, u32, u32)> {
        (self.channel_max_time_ms != 0 && self.channel_pulse_time_ms != 0).then_some((
            self.channel_initial_delay_ms,
            self.channel_max_time_ms,
            self.channel_pulse_time_ms,
        ))
    }

    /// The cast's duration in ms (`cast + 0x50`, `FUN_14053d1f0`): the channel's maximum time for a channelled
    /// spell, else `castTime`. **PROVISIONAL**: a `Multiphase` spell with no `castTime` sums its stage durations
    /// (spell info `+ 0x58`), which are not read here.
    /// `Spell:GetChannelData`'s record (`FUN_14055e180`): (initial delay, maximum time, pulse time) in ms, for a
    /// cast method of 1 or 3 only.
    pub fn channel_record(&self) -> Option<(u32, u32, u32)> {
        matches!(self.cast_method, 1 | 3).then_some((
            self.channel_initial_delay_ms,
            self.channel_max_time_ms,
            self.channel_pulse_time_ms,
        ))
    }

    /// `FUN_1403b4ec0` (`Spell:IsSelfSpell`): a target type of 0, 2 or 7, or a `ChanneledField` spell with no
    /// positional AoE creature and a target type of 4 or 8.
    pub fn is_self(&self) -> bool {
        matches!(self.target_type, 0 | 2 | 7)
            || (self.cast_method == 3 && self.positional_aoe == 0 && matches!(self.target_type, 4 | 8))
    }

    pub fn duration_ms(&self) -> u32 {
        match self.channel() {
            Some((_, max, _)) => max,
            None => self.cast_time_ms,
        }
    }

    /// How many pulses a channelled cast executes (`cast + 0x1a0`, `FUN_14053d1f0`): `(max - delay + pulse) /
    /// pulse`, else 1.
    pub fn pulses(&self) -> u32 {
        match self.channel() {
            Some((delay, max, pulse)) => max.wrapping_sub(delay).wrapping_add(pulse) / pulse,
            None => 1,
        }
    }

    /// Whether the caster's cast bar shows the cast (`FUN_1407a1820`). For a channelled spell the client first
    /// compares cast `+ 0x68` with `+ 0x6c`; `+ 0x6c` is 0x07FF's `root_spell4_id`, and `+ 0x68` is taken here to be
    /// its `spell4_id` (**PROVISIONAL**: the params block's layout is inferred from the neighbouring fields).
    pub fn shows_cast_bar(&self, spell4_id: u32, root_spell4_id: u32) -> bool {
        match self.cast_method {
            method::NORMAL | 10 => self.cast_time_ms != 0 && self.cast_bar_type != 0,
            method::CHANNELED => {
                spell4_id == root_spell4_id || (self.channel().is_some() && self.cast_bar_type != 0)
            }
            method::PRESS_HOLD => true,
            3 | 9 => false,
            method::CHARGE_RELEASE => self.threshold_time_ms != 0 || self.cast_time_ms != 0,
            method::MULTIPHASE => self.cast_time_ms != 0 || self.cast_bar_type != 0,
            _ => self.cast_time_ms != 0,
        }
    }
}

/// What a 0x07F4 SpellGo does to the caster's cast bar (`FUN_14053e5a0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarOnGo {
    /// The caster's bar is cleared, whatever cast it shows.
    Clear,
    /// The bar is cleared if it shows this cast.
    ClearIfThis,
    /// The bar stays (it spans the cast's executions).
    Keep,
}

impl SpellCast {
    /// [`BarOnGo`] for a cast of this spell with this `parent_spell4_id` (cast `+ 0x70`): a spell with a cast time
    /// and a bar type, cast method not 1..=3 or 7..=8 and no parent clears the bar outright; otherwise the bar is
    /// cleared when it shows this cast, unless the spell has a channel record or is cast method 2, 7 or 8.
    pub fn bar_on_go(&self, parent_spell4_id: u32) -> BarOnGo {
        let m = self.cast_method;
        if self.cast_bar_type != 0
            && self.cast_time_ms != 0
            && !(1..=3).contains(&m)
            && !(7..=8).contains(&m)
            && parent_spell4_id == 0
        {
            BarOnGo::Clear
        } else if self.channel().is_none() && !matches!(m, 2 | 7 | 8) {
            BarOnGo::ClearIfThis
        } else {
            BarOnGo::Keep
        }
    }
}

/// What [`SpellCasts::from_tbls`] reads of a `Spell4Base` row.
struct BaseRow {
    cast_method: u32,
    cast_bar_type: u32,
    name_text_id: u32,
    school: u32,
    spell_class: u32,
    beneficial: bool,
    las_tier_point_text_id: u32,
    spell_type: u32,
    target_type: u32,
    positional_aoe: u32,
    telegraph_flags: u32,
}

/// Every spell's [`SpellCast`], by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellCasts {
    spells: HashMap<u32, SpellCast>,
    /// `Spell4` id by (`spell4BaseIdBaseSpell`, `tierIndex`).
    tiers: HashMap<(u32, u32), u32>,
    /// `Spell4Base.icon` by base spell id, where it is not empty.
    icons: HashMap<u32, String>,
    /// `Spell4Thresholds` rows by `spell4IdParent` (`FUN_140561340`, `spellMgr + 0x788`), sorted by `orderIndex`:
    /// (`spell4IdToCast`, `thresholdDuration` in ms).
    thresholds: HashMap<u32, Vec<(u32, u32)>>,
    /// `SpellLevel` rows by `classId` (`FUN_140560b20`, `spellMgr + 0x58 + class * 0x10`), in table order:
    /// (`spell4Id`, `characterLevel`, `prerequisiteId`).
    spell_levels: HashMap<u32, Vec<(u32, u32, u32)>>,
    /// The character level each spell tier needs, by `tierIndex` (spell manager `+0x4f0`).
    tier_levels: [u32; 11],
    /// `Spell4ServiceTokenCost.serviceTokenCost` by `spell4Id` (`FUN_1405a4d90`, the first row).
    service_token_costs: HashMap<u32, u32>,
    /// `Spell4Conditions` rows: (`conditionMask`, `conditionValue`).
    conditions: HashMap<u32, (u32, u32)>,
    /// What else each spell asks for, and the prompts of its button.
    pub cast_rules: crate::cast_rules::CastRuleTable,
    /// `SpellCoolDown.cooldownTime` in ms by row ([`crate::global_cooldown`]).
    pub(crate) cooldown_rows: HashMap<u32, u32>,
}

impl SpellCasts {
    /// From parsed `Spell4.tbl`, `Spell4Base.tbl` and `Spell4TargetMechanics.tbl`. A spell whose base row is
    /// missing is left out, as `FUN_140568540` leaves its descriptor empty. **PROVISIONAL**: `FUN_140568540` also
    /// leaves it empty when the base's hit result, target angle, valid target or target mechanic row is missing;
    /// only a missing target mechanic is checked here (it reads as not beneficial).
    pub fn from_tbls(spell4: &Tbl, base: &Tbl, mechanics: &Tbl) -> Result<SpellCasts, Error> {
        let m_id = column(mechanics, "ID")?;
        let m_flags = column(mechanics, "flags")?;
        let m_type = column(mechanics, "targetType")?;
        let mechanic_rows: HashMap<u32, (u32, u32)> = (0..mechanics.row_count)
            .map(|r| (mechanics.u32(r, m_id), (mechanics.u32(r, m_flags), mechanics.u32(r, m_type))))
            .collect();
        let b_id = column(base, "ID")?;
        let b_method = column(base, "castMethod")?;
        let b_bar = column(base, "castBarType")?;
        let b_name = column(base, "localizedTextIdName")?;
        let b_mechanic = column(base, "spell4TargetMechanicId")?;
        let b_school = column(base, "school")?;
        let b_class = column(base, "spellClass")?;
        let b_icon = column(base, "icon")?;
        let b_tier_point = column(base, "localizedTextIdLASTierPoint")?;
        let b_type = column(base, "spell4SpellTypesIdSpellType")?;
        let b_aoe = column(base, "creature2IdPositionalAoe")?;
        let b_telegraph = column(base, "telegraphFlagsEnum")?;
        let mut icons = HashMap::new();
        let bases: HashMap<u32, BaseRow> = (0..base.row_count)
            .map(|r| {
                let icon = base.str(r, b_icon);
                if !icon.is_empty() {
                    icons.insert(base.u32(r, b_id), icon);
                }
                let row = BaseRow {
                    cast_method: base.u32(r, b_method),
                    cast_bar_type: base.u32(r, b_bar),
                    name_text_id: base.u32(r, b_name),
                    school: base.u32(r, b_school),
                    spell_class: base.u32(r, b_class),
                    beneficial: mechanic_rows.get(&base.u32(r, b_mechanic)).is_some_and(|(f, _)| f & 1 != 0),
                    las_tier_point_text_id: base.u32(r, b_tier_point),
                    spell_type: base.u32(r, b_type),
                    target_type: mechanic_rows.get(&base.u32(r, b_mechanic)).map_or(0, |&(_, t)| t),
                    positional_aoe: base.u32(r, b_aoe),
                    telegraph_flags: base.u32(r, b_telegraph),
                };
                (base.u32(r, b_id), row)
            })
            .collect();
        let id = column(spell4, "ID")?;
        let base_id = column(spell4, "spell4BaseIdBaseSpell")?;
        let cast_time = column(spell4, "castTime")?;
        let threshold = column(spell4, "thresholdTime")?;
        let delay = column(spell4, "channelInitialDelay")?;
        let max = column(spell4, "channelMaxTime")?;
        let pulse = column(spell4, "channelPulseTime")?;
        let tier = column(spell4, "tierIndex")?;
        let cooldown_ms = column(spell4, "spellCoolDown")?;
        let tag_cols = [
            column(spell4, "spell4TagId00")?,
            column(spell4, "spell4TagId01")?,
            column(spell4, "spell4TagId02")?,
            column(spell4, "spell4TagId03")?,
            column(spell4, "spell4TagId04")?,
        ];
        let cooldown = [
            column(spell4, "spellCoolDownId00")?,
            column(spell4, "spellCoolDownId01")?,
            column(spell4, "spellCoolDownId02")?,
        ];
        let duration = column(spell4, "spellDuration")?;
        let ui_flags = column(spell4, "uiFlags")?;
        let property_flags = column(spell4, "propertyFlags")?;
        let global_cooldown = column(spell4, "globalCooldownEnum")?;
        let global_cooldown_id = column(spell4, "spellCoolDownIdGlobal")?;
        let icon_texts = [
            column(spell4, "localizedTextIdCasterIconSpellText")?,
            column(spell4, "localizedTextIdPrimaryTargetIconSpellText")?,
            column(spell4, "localizedTextIdSecondaryTargetIconSpellText")?,
        ];
        let point_cost = column(spell4, "abilityPointCost")?;
        let training_cost = column(spell4, "trainingCost")?;
        let las_tier = column(spell4, "localizedTextIdLASTier")?;
        let tooltip = column(spell4, "localizedTextIdActionBarTooltip")?;
        let caster_prerequisite = spell4.column_index("prerequisiteIdCasterCast");
        let pet_switch = spell4.column_index("spell4IdPetSwitch");
        let tooltip_cast_time = column(spell4, "tooltipCastTime")?;
        let cast_info = column(spell4, "localizedTextIdTooltipCastInfo")?;
        let cost_info = column(spell4, "localizedTextIdTooltipCostInfo")?;
        let min_range = column(spell4, "targetMinRange")?;
        let max_range = column(spell4, "targetMaxRange")?;
        let costs = [
            (column(spell4, "innateCostType0")?, column(spell4, "innateCost0")?),
            (column(spell4, "innateCostType1")?, column(spell4, "innateCost1")?),
        ];
        let requirements = [
            (
                column(spell4, "casterInnateRequirement0")?,
                column(spell4, "casterInnateRequirementValue0")?,
                column(spell4, "casterInnateRequirementEval0")?,
            ),
            (
                column(spell4, "casterInnateRequirement1")?,
                column(spell4, "casterInnateRequirementValue1")?,
                column(spell4, "casterInnateRequirementEval1")?,
            ),
        ];
        let charges = [
            column(spell4, "abilityChargeCount")?,
            column(spell4, "abilityRechargeTime")?,
            column(spell4, "abilityRechargeCount")?,
        ];
        let mut spells = HashMap::with_capacity(spell4.row_count);
        let mut tiers = HashMap::with_capacity(spell4.row_count);
        for r in 0..spell4.row_count {
            tiers.insert((spell4.u32(r, base_id), spell4.u32(r, tier)), spell4.u32(r, id));
            let Some(b) = bases.get(&spell4.u32(r, base_id)) else {
                continue;
            };
            spells.insert(
                spell4.u32(r, id),
                SpellCast {
                    cast_method: b.cast_method,
                    cast_bar_type: b.cast_bar_type,
                    cast_time_ms: spell4.u32(r, cast_time),
                    threshold_time_ms: spell4.u32(r, threshold),
                    channel_initial_delay_ms: spell4.u32(r, delay),
                    channel_max_time_ms: spell4.u32(r, max),
                    channel_pulse_time_ms: spell4.u32(r, pulse),
                    name_text_id: b.name_text_id,
                    cooldown_ids: cooldown.map(|c| spell4.u32(r, c)),
                    cooldown_ms: spell4.u32(r, cooldown_ms),
                    tags: tag_cols.map(|c| spell4.u32(r, c)),
                    base_id: spell4.u32(r, base_id),
                    tier: spell4.u32(r, tier) as u8,
                    school: b.school,
                    spell_class: b.spell_class,
                    spell_duration_ms: spell4.u32(r, duration),
                    ui_flags: spell4.u32(r, ui_flags),
                    property_flags: spell4.u32(r, property_flags),
                    global_cooldown: spell4.u32(r, global_cooldown),
                    global_cooldown_id: spell4.u32(r, global_cooldown_id),
                    beneficial: b.beneficial,
                    icon_text_ids: icon_texts.map(|c| spell4.u32(r, c)),
                    ability_point_cost: spell4.u32(r, point_cost),
                    training_cost: spell4.u32(r, training_cost),
                    las_tier_text_id: spell4.u32(r, las_tier),
                    description_text_id: spell4.u32(r, tooltip),
                    caster_prerequisite: caster_prerequisite.map_or(0, |c| spell4.u32(r, c)),
                    pet_switch: pet_switch.map_or(0, |c| spell4.u32(r, c)),
                    las_tier_point_text_id: b.las_tier_point_text_id,
                    spell_type: b.spell_type,
                    tooltip_cast_time_ms: spell4.u32(r, tooltip_cast_time),
                    cast_info_text_id: spell4.u32(r, cast_info),
                    cost_info_text_id: spell4.u32(r, cost_info),
                    min_range: spell4.f32(r, min_range),
                    max_range: spell4.f32(r, max_range),
                    // `read_caster_conditions` has it.
                    caster_conditions_id: 0,
                    innate_costs: costs.map(|(t, c)| (spell4.u32(r, t), spell4.u32(r, c))),
                    innate_requirements: requirements
                        .map(|(v, n, e)| (spell4.u32(r, v), spell4.u32(r, n), spell4.u32(r, e))),
                    target_type: b.target_type,
                    positional_aoe: b.positional_aoe,
                    telegraph_flags: b.telegraph_flags,
                    charges: charges.map(|c| spell4.u32(r, c)),
                },
            );
        }
        Ok(SpellCasts { spells, tiers, icons, ..Default::default() })
    }

    pub fn from_spells(spells: impl IntoIterator<Item = (u32, SpellCast)>) -> SpellCasts {
        SpellCasts { spells: spells.into_iter().collect(), ..Default::default() }
    }

    /// Reads `Spell4Thresholds.tbl` (`FUN_140561340`): each parent's rows, sorted by `orderIndex`.
    pub fn read_thresholds(&mut self, tbl: &Tbl) -> Result<(), Error> {
        let parent = column(tbl, "spell4IdParent")?;
        let to_cast = column(tbl, "spell4IdToCast")?;
        let order = column(tbl, "orderIndex")?;
        let duration = column(tbl, "thresholdDuration")?;
        let mut by_parent: HashMap<u32, Vec<(u32, u32, u32)>> = HashMap::new();
        for r in 0..tbl.row_count {
            by_parent.entry(tbl.u32(r, parent)).or_default().push((
                tbl.u32(r, order),
                tbl.u32(r, to_cast),
                tbl.u32(r, duration),
            ));
        }
        self.thresholds = by_parent
            .into_iter()
            .map(|(p, mut rows)| {
                rows.sort_by_key(|&(o, _, _)| o);
                (p, rows.into_iter().map(|(_, c, d)| (c, d)).collect())
            })
            .collect();
        Ok(())
    }

    /// Sets `parent`'s thresholds, in order: (`spell4IdToCast`, `thresholdDuration` ms).
    pub fn set_thresholds(&mut self, parent: u32, rows: Vec<(u32, u32)>) {
        self.thresholds.insert(parent, rows);
    }

    /// `parent`'s `Spell4Thresholds` rows in `orderIndex` order.
    pub fn thresholds(&self, parent: u32) -> &[(u32, u32)] {
        self.thresholds.get(&parent).map_or(&[], Vec::as_slice)
    }

    /// Reads `SpellLevel.tbl` as `FUN_140560b20` keeps it: rows with `classId < 23` and `characterLevel < 100`
    /// whose spell is known, in table order.
    pub fn read_spell_levels(&mut self, tbl: &Tbl) -> Result<(), Error> {
        let class = column(tbl, "classId")?;
        let level = column(tbl, "characterLevel")?;
        let spell = column(tbl, "spell4Id")?;
        let prerequisite = column(tbl, "prerequisiteId")?;
        for r in 0..tbl.row_count {
            let (c, l, s) = (tbl.u32(r, class), tbl.u32(r, level), tbl.u32(r, spell));
            if c < 23 && l < 100 && self.spells.contains_key(&s) {
                self.spell_levels.entry(c).or_default().push((s, l, tbl.u32(r, prerequisite)));
            }
        }
        Ok(())
    }

    /// Reads `Spell4TierRequirements.tbl` as the client keeps it (`0x140560d64`): `levelRequirement` by `tierIndex`, up to 10.
    pub fn read_tier_requirements(&mut self, tbl: &Tbl) -> Result<(), Error> {
        let (tier, level) = (column(tbl, "tierIndex")?, column(tbl, "levelRequirement")?);
        for r in 0..tbl.row_count {
            if let Some(l) = self.tier_levels.get_mut(tbl.u32(r, tier) as usize) {
                *l = tbl.u32(r, level);
            }
        }
        Ok(())
    }

    /// Sets the character level tier `tier` needs.
    pub fn set_tier_level(&mut self, tier: u8, level: u32) {
        if let Some(l) = self.tier_levels.get_mut(usize::from(tier)) {
            *l = level;
        }
    }

    /// The character level a spell of tier index `tier` needs: 0 for a tier with no row, and past 10 none is enough.
    pub fn tier_level(&self, tier: u8) -> u32 {
        self.tier_levels.get(usize::from(tier)).copied().unwrap_or(u32::MAX)
    }

    /// Adds a `SpellLevel` row with no prerequisite.
    pub fn add_spell_level(&mut self, class_id: u32, spell4_id: u32, level: u32) {
        self.add_spell_level_with_prerequisite(class_id, spell4_id, level, 0);
    }

    /// Adds a `SpellLevel` row.
    pub fn add_spell_level_with_prerequisite(&mut self, class_id: u32, spell4_id: u32, level: u32, prerequisite: u32) {
        self.spell_levels.entry(class_id).or_default().push((spell4_id, level, prerequisite));
    }

    /// `Spell:GetRequiredLevel` (`FUN_1405eb3c0`): the first `SpellLevel.characterLevel` of `class_id` for
    /// `spell4_id`.
    pub fn required_level(&self, class_id: u32, spell4_id: u32) -> Option<u32> {
        self.spell_level(class_id, spell4_id).map(|(l, _)| l)
    }

    /// `FUN_1407a1630(class, spell4)`: the first `SpellLevel` row of `class_id` for `spell4_id`, as
    /// (`characterLevel`, `prerequisiteId`) (entry `+0x08` and `+0x10`).
    pub fn spell_level(&self, class_id: u32, spell4_id: u32) -> Option<(u32, u32)> {
        self.spell_levels.get(&class_id)?.iter().find(|&&(s, _, _)| s == spell4_id).map(|&(_, l, p)| (l, p))
    }

    /// Reads `Spell4Conditions.tbl`, and which of its rows each spell's caster is held to from `Spell4.tbl`.
    pub fn read_caster_conditions(&mut self, spell4: &Tbl, conditions: &Tbl) -> Result<(), Error> {
        let (id, mask, value) =
            (column(conditions, "ID")?, column(conditions, "conditionMask")?, column(conditions, "conditionValue")?);
        self.conditions = (0..conditions.row_count)
            .map(|r| (conditions.u32(r, id), (conditions.u32(r, mask), conditions.u32(r, value))))
            .collect();
        let (id, caster) = (column(spell4, "ID")?, column(spell4, "spell4ConditionsIdCaster")?);
        for r in 0..spell4.row_count {
            if let Some(spell) = self.spells.get_mut(&spell4.u32(r, id)) {
                spell.caster_conditions_id = spell4.u32(r, caster);
            }
        }
        Ok(())
    }

    /// Adds a `Spell4Conditions` row (tests, tools).
    pub fn add_conditions(&mut self, id: u32, mask: u32, value: u32) {
        self.conditions.insert(id, (mask, value));
    }

    /// The states `spell`'s caster must be in or out of: `conditionMask`, the states looked at
    /// (`spec/rules/mounts-and-taxis.md` §3.2), and `conditionValue`, those they
    /// must be in. (0, 0) without a row.
    pub fn caster_conditions(&self, spell: &SpellCast) -> (u32, u32) {
        self.conditions.get(&spell.caster_conditions_id).copied().unwrap_or_default()
    }

    /// Reads `Spell4ServiceTokenCost.tbl`; the client's scan stops at the first row for a spell.
    pub fn read_service_token_costs(&mut self, tbl: &Tbl) -> Result<(), Error> {
        let spell = column(tbl, "spell4Id")?;
        let cost = column(tbl, "serviceTokenCost")?;
        for r in 0..tbl.row_count {
            self.service_token_costs.entry(tbl.u32(r, spell)).or_insert(tbl.u32(r, cost));
        }
        Ok(())
    }

    /// Sets `spell4_id`'s service token cost.
    pub fn set_service_token_cost(&mut self, spell4_id: u32, cost: u32) {
        self.service_token_costs.insert(spell4_id, cost);
    }

    /// `FUN_1405a4d90`: `spell4_id`'s `Spell4ServiceTokenCost.serviceTokenCost`, 0 without a row.
    pub fn service_token_cost(&self, spell4_id: u32) -> u32 {
        self.service_token_costs.get(&spell4_id).copied().unwrap_or(0)
    }

    /// Sets the icon of base spell `base_id` (`Spell4Base.icon`).
    pub fn set_icon(&mut self, base_id: u32, icon: impl Into<String>) {
        self.icons.insert(base_id, icon.into());
    }

    /// `Spell4Base.icon` of `spell4_id`'s base spell (`FUN_1405645b0`), empty when it has none.
    pub fn icon(&self, spell4_id: u32) -> &str {
        self.get(spell4_id).and_then(|s| self.icons.get(&s.base_id)).map_or("", String::as_str)
    }

    /// Every text id the spells name (their names and buff tooltips), for the host to look up in `en-US.bin`.
    pub fn text_ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> =
            self.spells
                .values()
                .flat_map(|s| {
                    [
                        s.name_text_id,
                        s.las_tier_text_id,
                        s.description_text_id,
                        s.las_tier_point_text_id,
                        s.cast_info_text_id,
                        s.cost_info_text_id,
                    ]
                    .into_iter()
                        .chain(s.icon_text_ids)
                })
                .collect();
        ids.retain(|&id| id != 0);
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// Records that `spell4_id` is tier `tier` of ability `spell4_base_id`.
    pub fn add_tier(&mut self, spell4_base_id: u32, tier: u32, spell4_id: u32) {
        self.tiers.insert((spell4_base_id, tier), spell4_id);
    }

    /// The `Spell4` row of an ability at a tier: the row whose `spell4BaseIdBaseSpell` and `tierIndex` match.
    /// An ability not active in a spec (tier 0) resolves to its tier 1, as `FUN_1407a1440(base, 1)` does.
    pub fn spell4_for(&self, spell4_base_id: u32, tier: u8) -> Option<u32> {
        self.tiers.get(&(spell4_base_id, u32::from(tier.max(1)))).copied()
    }

    /// An ability's `Spell4` rows in tier order, from tier 1 up to the first missing tier (the per-ability list
    /// `FUN_1407a1500` returns). **PROVISIONAL**: the client builds that list from `Spell4.tbl` at load; that it
    /// has no gaps is assumed.
    pub fn tiers_of(&self, spell4_base_id: u32) -> Vec<u32> {
        (1..).map_while(|t| self.tiers.get(&(spell4_base_id, t)).copied()).collect()
    }

    pub fn get(&self, spell4_id: u32) -> Option<&SpellCast> {
        self.spells.get(&spell4_id)
    }

    pub fn len(&self) -> usize {
        self.spells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spells.is_empty()
    }
}

#[cfg(test)]
mod cooldown_tests {
    use super::*;

    #[test]
    fn cooldown_reduction_applies_to_tagged_spells_only() {
        let mut s = SpellCast { cooldown_ms: 24_000, tags: [2, 0, 0, 0, 0], ..Default::default() };
        assert!(s.cooldown_reducible());
        assert_eq!(s.cooldown_time_ms(0.85), 20_400);
        s.tags = [3, 5, 0, 0, 0];
        assert!(!s.cooldown_reducible());
        assert_eq!(s.cooldown_time_ms(0.85), 24_000);
        s.tags = [0, 0, 0, 0, 7];
        assert_eq!(s.cooldown_time_ms(1.0), 24_000);
    }
}

#[cfg(test)]
mod condition_tests {
    use super::*;
    use crate::spell_visual::tests::tbl;

    #[test]
    fn a_spell_has_the_conditions_its_row_names() {
        let spell = |id| (id, SpellCast::default());
        let mut spells = SpellCasts::from_spells([spell(1), spell(2), spell(3), spell(4), spell(5)]);
        let spell4 =
            tbl("Spell4", &["ID", "spell4ConditionsIdCaster"], &[&[1, 1], &[2, 13], &[3, 6], &[4, 0], &[5, 99], &[9, 1]]);
        // The shipped rows: 1 for the living, 13 for the dead, 6 either.
        let rows: &[&[u32]] = &[&[1, 225, 0], &[13, 225, 1], &[6, 224, 0]];
        spells
            .read_caster_conditions(&spell4, &tbl("Spell4Conditions", &["ID", "conditionMask", "conditionValue"], rows))
            .unwrap();
        let row = |id| spells.caster_conditions(spells.get(id).unwrap());
        assert_eq!([1, 2, 3, 4, 5].map(row), [(225, 0), (225, 1), (224, 0), (0, 0), (0, 0)]);
    }
}
