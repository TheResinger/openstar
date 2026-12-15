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
    /// `spell + 0x38`, whose next three are [`Self::cooldown_ids`]). **PROVISIONAL**: where that record is built
    /// was not traced; the layout is read from how `FUN_1405ea630` and `FUN_1405ea720` use it.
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
    /// Spell text record `+0x34`, taken to be `Spell4.localizedTextIdLASTier` (`strTierBonusDescription`).
    /// **PROVISIONAL**: matched by meaning; the record's builder was not traced.
    pub las_tier_text_id: u32,
    /// Spell text record `+0x20` (`FUN_140564760`, `strAbilityDescription`), taken to be
    /// `Spell4.localizedTextIdActionBarTooltip`. **PROVISIONAL**, as [`Self::las_tier_text_id`].
    pub description_text_id: u32,
    /// Spell text record `+0x38`, taken to be `Spell4Base.localizedTextIdLASTierPoint`
    /// (`strAbilityPerTierPointDescription`). **PROVISIONAL**, as [`Self::las_tier_text_id`].
    pub las_tier_point_text_id: u32,
    /// `Spell4Base.spell4SpellTypesIdSpellType` (descriptor `+0xfc`, from the base row's `+0x40` in
    /// `FUN_140568540`): `Spell4SpellTypes.tbl`, where 5 is `ClassAbility`.
    pub spell_type: u32,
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
    /// truncated. The client then applies the caster's cooldown modifiers (`unit + 0x1610`, `FUN_14046a890`),
    /// which Openstar does not track: what fills that list is not known.
    pub fn cooldown_time_ms(&self, cdr: f32) -> u32 {
        if self.cooldown_reducible() { (self.cooldown_ms as f32 * cdr) as u32 } else { self.cooldown_ms }
    }

    /// The channel record (spell info `+ 0x50`). **PROVISIONAL**: when the client builds it was not traced; this
    /// takes a spell with a channel pulse and maximum time as having one.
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
}

/// Every spell's [`SpellCast`], by `Spell4` id.
#[derive(Debug, Clone, Default)]
pub struct SpellCasts {
    spells: HashMap<u32, SpellCast>,
    /// `Spell4` id by (`spell4BaseIdBaseSpell`, `tierIndex`).
    tiers: HashMap<(u32, u32), u32>,
    /// `Spell4Base.icon` by base spell id, where it is not empty.
    icons: HashMap<u32, String>,
}

impl SpellCasts {
    /// From parsed `Spell4.tbl`, `Spell4Base.tbl` and `Spell4TargetMechanics.tbl`. A spell whose base row is
    /// missing is left out, as `FUN_140568540` leaves its descriptor empty. **PROVISIONAL**: `FUN_140568540` also
    /// leaves it empty when the base's hit result, target angle, valid target or target mechanic row is missing;
    /// only a missing target mechanic is checked here (it reads as not beneficial).
    pub fn from_tbls(spell4: &Tbl, base: &Tbl, mechanics: &Tbl) -> Result<SpellCasts, Error> {
        let m_id = column(mechanics, "ID")?;
        let m_flags = column(mechanics, "flags")?;
        let mechanic_flags: HashMap<u32, u32> =
            (0..mechanics.row_count).map(|r| (mechanics.u32(r, m_id), mechanics.u32(r, m_flags))).collect();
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
                    beneficial: mechanic_flags.get(&base.u32(r, b_mechanic)).is_some_and(|f| f & 1 != 0),
                    las_tier_point_text_id: base.u32(r, b_tier_point),
                    spell_type: base.u32(r, b_type),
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
        let icon_texts = [
            column(spell4, "localizedTextIdCasterIconSpellText")?,
            column(spell4, "localizedTextIdPrimaryTargetIconSpellText")?,
            column(spell4, "localizedTextIdSecondaryTargetIconSpellText")?,
        ];
        let point_cost = column(spell4, "abilityPointCost")?;
        let training_cost = column(spell4, "trainingCost")?;
        let las_tier = column(spell4, "localizedTextIdLASTier")?;
        let tooltip = column(spell4, "localizedTextIdActionBarTooltip")?;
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
                    beneficial: b.beneficial,
                    icon_text_ids: icon_texts.map(|c| spell4.u32(r, c)),
                    ability_point_cost: spell4.u32(r, point_cost),
                    training_cost: spell4.u32(r, training_cost),
                    las_tier_text_id: spell4.u32(r, las_tier),
                    description_text_id: spell4.u32(r, tooltip),
                    las_tier_point_text_id: b.las_tier_point_text_id,
                    spell_type: b.spell_type,
                },
            );
        }
        Ok(SpellCasts { spells, tiers, icons })
    }

    pub fn from_spells(spells: impl IntoIterator<Item = (u32, SpellCast)>) -> SpellCasts {
        SpellCasts { spells: spells.into_iter().collect(), tiers: HashMap::new(), icons: HashMap::new() }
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
                    [s.name_text_id, s.las_tier_text_id, s.description_text_id, s.las_tier_point_text_id]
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
