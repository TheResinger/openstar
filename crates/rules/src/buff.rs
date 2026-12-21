//! Buffs: which target of a cast gets a buff entry, how long it lasts and how the buff bars sort it
//! (`spec/rules/spell-effects.md` §4).
//!
//! A buff is not a message of its own: when a cast's target node is attached (`FUN_140717990`, from 0x07F4
//! SpellGo and 0x0818 SpellTargetAdded) the client gives the unit a buff entry (`CBuff`, 0x60 bytes, list
//! `unit + 0x15f0`) unless the spell hides it, and the node's effects set how long it lasts. The rules here are
//! the ones those functions read from the spell's descriptor (`FUN_140568540`) and its effects' records
//! (`FUN_140567950`).
//!
//! The descriptor flags come from `Spell4.uiFlags`, scattered: `FUN_140568540` copies its bits 2, 5, 6, 7 and 4 to
//! descriptor `+0x10c` bits 0..4, and `Spell4.propertyFlags` bit 13 to `+0x108` bit 0x10000000.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error, SpellCast};

/// `buff + 0x14`: the buff bar a buff is listed in (`Unit:GetBuffs`, `FUN_1404692d0`).
pub mod class {
    /// `arBeneficial`.
    pub const BENEFICIAL: u32 = 0x01;
    /// `arHarmful`.
    pub const HARMFUL: u32 = 0x02;
    /// `Spell4Base.spellClass` 36 `BuffDispellable`.
    pub const BUFF_DISPELLABLE: u32 = 0x04;
    /// 37 `BuffNonDispellable`.
    pub const BUFF_NON_DISPELLABLE: u32 = 0x08;
    /// 38 `DebuffDispellable`.
    pub const DEBUFF_DISPELLABLE: u32 = 0x10;
    /// 39 `DebuffNonDispellable`.
    pub const DEBUFF_NON_DISPELLABLE: u32 = 0x20;
    /// 14 `BuffNonDispelRightClickOk`.
    pub const BUFF_RIGHT_CLICK_OK: u32 = 0x40;
}

/// A duration that never runs out (`0xffffffff`).
pub const FOREVER: u32 = u32::MAX;

/// `Spell4.uiFlags` bits as `FUN_140568540` moves them to descriptor `+0x10c`.
mod ui {
    /// `+0x10c` bit 0: never a buff.
    pub const HIDDEN: u32 = 1 << 2;
    /// Bit 1: no buff on the caster.
    pub const NOT_ON_CASTER: u32 = 1 << 5;
    /// Bit 2: no buff on the cast's target.
    pub const NOT_ON_TARGET: u32 = 1 << 6;
    /// Bit 3: a buff only on the caster and the cast's target.
    pub const ONLY_CASTER_AND_TARGET: u32 = 1 << 7;
    /// Bit 4: the buff shows no time remaining (`FUN_140453ee0`).
    pub const NO_TIME_REMAINING: u32 = 1 << 4;
}

impl SpellCast {
    /// Whether a target node for `unit` gets no buff from its spell's flags (`FUN_140717990`): `caster` is the
    /// cast's caster (`cast + 0x154`), `target` the cast's target (`cast + 0x158`).
    pub fn hides_buff_on(&self, unit: u32, caster: u32, target: u32) -> bool {
        let f = self.ui_flags;
        f & ui::HIDDEN != 0
            || (f & ui::NOT_ON_CASTER != 0 && unit == caster)
            || (f & ui::NOT_ON_TARGET != 0 && unit == target)
            || (f & ui::ONLY_CASTER_AND_TARGET != 0 && unit != caster && unit != target)
    }

    /// Whether the spell's buffs report no time remaining (descriptor `+0x10c` bit 0x10, `FUN_140453ee0`).
    pub fn hides_buff_time(&self) -> bool {
        self.ui_flags & ui::NO_TIME_REMAINING != 0
    }

    /// Descriptor `+0x108` bit 0x10000000 (`Spell4.propertyFlags` bit 13): an effect's table duration counts from
    /// the cast, not from the end of its delay ([`effect_end_ms`]).
    pub fn effect_duration_includes_delay(&self) -> bool {
        self.property_flags & (1 << 13) != 0
    }

    /// `buff + 0x14` for a buff of this spell (`FUN_140717990`): beneficial (1) or harmful (2), with the dispel
    /// class of `Spell4Base.spellClass`.
    pub fn buff_class(&self) -> u32 {
        let side = if self.beneficial { class::BENEFICIAL } else { class::HARMFUL };
        side | match self.spell_class {
            14 => class::BUFF_RIGHT_CLICK_OK,
            36 => class::BUFF_DISPELLABLE,
            37 => class::BUFF_NON_DISPELLABLE,
            38 => class::DEBUFF_DISPELLABLE,
            39 => class::DEBUFF_NON_DISPELLABLE,
            _ => 0,
        }
    }

    /// The text id of a buff's tooltip on `unit` (`buff + 0x18`, `FUN_140717990`): the caster text on the caster,
    /// the primary-target text on the cast's target, else the secondary-target text. A text that is empty falls
    /// through to the next; `has_text` says whether a text id names a non-empty string.
    pub fn buff_text_id(&self, unit: u32, caster: u32, target: u32, has_text: impl Fn(u32) -> bool) -> u32 {
        let [on_caster, on_target, other] = self.icon_text_ids;
        if unit == caster && has_text(on_caster) {
            return on_caster;
        }
        if unit == target && has_text(on_target) {
            return on_target;
        }
        other
    }

    /// The buff's duration for a target node whose effects last `node_ms` (`node + 0x48`), as `FUN_1407180c0`
    /// sets `buff + 0x24` at `now`: a cast of method 10 lasts until `Spell4.spellDuration` after it started
    /// (`cast_started_ms`, `cast + 0x194`), or the node's effects if they outlast that.
    pub fn buff_duration_ms(&self, node_ms: u32, cast_started_ms: u32, now: u32) -> u32 {
        if self.cast_method == 10 {
            let left = cast_started_ms.wrapping_add(self.spell_duration_ms).wrapping_sub(now);
            if left != 0 {
                return if node_ms != FOREVER && left < node_ms { node_ms } else { left };
            }
        }
        node_ms
    }
}

/// What the client reads of one `Spell4Effects` row: the effect record's `+0x38` / `+0x3c`, which `FUN_140567950`
/// copies from `durationTime` and `flags`, and its `effectType`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EffectTiming {
    /// `Spell4Effects.durationTime` in ms: the effect's own duration (the effect's `vtable + 0x48` reads it,
    /// `0x1405da950`). **PROVISIONAL**: some effect classes have their own `vtable + 0x48`, not read here.
    pub duration_ms: u32,
    /// `Spell4Effects.flags`: bit 1 (`& 2`) never runs out; bit 0 (`& 1`) is read by `FUN_140718120` for the
    /// node's start delay, which no rule here uses.
    pub flags: u32,
    /// `Spell4Effects.effectType` (`Spell.CodeEnumSpellEffectType`): which effect class handles it, e.g. 8 / 12 /
    /// 33 / 138 damage and 10 / 118 heals (`spell-effects.md`).
    pub effect_type: u32,
    /// `Spell4Effects.tickTime` in ms: how often a periodic effect ticks, 0 for one that does not.
    pub tick_ms: u32,
}

impl EffectTiming {
    /// `Spell4Effects.flags & 2`: the effect lasts until the server removes it.
    pub fn forever(&self) -> bool {
        self.flags & 2 != 0
    }
}

/// Every effect's [`EffectTiming`], by `Spell4Effects` id.
#[derive(Debug, Clone, Default)]
pub struct EffectTimings {
    effects: HashMap<u32, EffectTiming>,
}

impl EffectTimings {
    /// From a parsed `Spell4Effects.tbl`.
    pub fn from_tbl(tbl: &Tbl) -> Result<EffectTimings, Error> {
        let (id, duration, flags) = (column(tbl, "ID")?, column(tbl, "durationTime")?, column(tbl, "flags")?);
        let (kind, tick) = (column(tbl, "effectType")?, column(tbl, "tickTime")?);
        Ok(EffectTimings {
            effects: (0..tbl.row_count)
                .map(|r| {
                    let t = EffectTiming {
                        duration_ms: tbl.u32(r, duration),
                        flags: tbl.u32(r, flags),
                        effect_type: tbl.u32(r, kind),
                        tick_ms: tbl.u32(r, tick),
                    };
                    (tbl.u32(r, id), t)
                })
                .collect(),
        })
    }

    pub fn from_effects(effects: impl IntoIterator<Item = (u32, EffectTiming)>) -> EffectTimings {
        EffectTimings { effects: effects.into_iter().collect() }
    }

    /// The timing of effect `id`; an effect the table does not have reads as all zero.
    pub fn get(&self, id: u32) -> EffectTiming {
        self.effects.get(&id).copied().unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.effects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }
}

/// How long an effect lasts from its arrival (`effect + 0xbc`, `FUN_1405d6880`): the server's `duration_ms` when
/// it sent one; else the table duration after the delay, or the longer of the two when
/// [`SpellCast::effect_duration_includes_delay`]; [`FOREVER`] for an effect that never runs out.
pub fn effect_end_ms(spell: &SpellCast, timing: EffectTiming, delay_ms: u32, duration_ms: u32) -> u32 {
    if timing.forever() {
        return FOREVER;
    }
    if duration_ms != 0 {
        return duration_ms;
    }
    if spell.effect_duration_includes_delay() {
        delay_ms.max(timing.duration_ms)
    } else {
        delay_ms.wrapping_add(timing.duration_ms)
    }
}

/// A buff's time remaining in ms at `now` (`FUN_140453ee0`): 0 for a spell that hides it, a buff that never runs
/// out, or one past its end; else its duration less the time since it started.
pub fn time_remaining_ms(spell: Option<&SpellCast>, started_ms: u32, duration_ms: u32, now: u32) -> u32 {
    if spell.is_some_and(SpellCast::hides_buff_time) || duration_ms == FOREVER {
        return 0;
    }
    let elapsed = now.wrapping_sub(started_ms) as i32;
    if elapsed.wrapping_sub(duration_ms as i32) > 0 { 0 } else { (duration_ms as i32).wrapping_sub(elapsed) as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_flags_hide_buffs_as_the_descriptor_bits_do() {
        let (caster, target, other) = (1, 2, 3);
        let s = |ui_flags| SpellCast { ui_flags, ..Default::default() };
        assert!(!s(0).hides_buff_on(other, caster, target));
        assert!(s(1 << 2).hides_buff_on(caster, caster, target));
        // Sprint (uiFlags 6) has bit 2 set: never a buff.
        assert!(s(6).hides_buff_on(target, caster, target));
        assert!(s(1 << 5).hides_buff_on(caster, caster, target));
        assert!(!s(1 << 5).hides_buff_on(target, caster, target));
        assert!(s(1 << 6).hides_buff_on(target, caster, target));
        assert!(s(1 << 7).hides_buff_on(other, caster, target));
        assert!(!s(1 << 7).hides_buff_on(caster, caster, target));
        assert!(s(1 << 4).hides_buff_time());
    }

    #[test]
    fn buff_class_combines_side_and_dispel_class() {
        let s = SpellCast { beneficial: true, spell_class: 36, ..Default::default() };
        assert_eq!(s.buff_class(), class::BENEFICIAL | class::BUFF_DISPELLABLE);
        let s = SpellCast { beneficial: false, spell_class: 39, ..Default::default() };
        assert_eq!(s.buff_class(), class::HARMFUL | class::DEBUFF_NON_DISPELLABLE);
        assert_eq!(SpellCast::default().buff_class(), class::HARMFUL);
    }

    #[test]
    fn effect_end_prefers_the_server_then_the_table() {
        let s = SpellCast::default();
        let t = EffectTiming { duration_ms: 5000, ..Default::default() };
        assert_eq!(effect_end_ms(&s, t, 500, 0), 5500);
        assert_eq!(effect_end_ms(&s, t, 500, 3000), 3000);
        let overlapping = SpellCast { property_flags: 1 << 13, ..Default::default() };
        assert_eq!(effect_end_ms(&overlapping, t, 500, 0), 5000);
        assert_eq!(effect_end_ms(&s, EffectTiming { flags: 2, ..Default::default() }, 0, 3000), FOREVER);
    }

    #[test]
    fn time_remaining_counts_down_to_zero() {
        assert_eq!(time_remaining_ms(None, 1000, 4000, 2500), 2500);
        assert_eq!(time_remaining_ms(None, 1000, 4000, 5000), 0);
        assert_eq!(time_remaining_ms(None, 1000, 4000, 6000), 0);
        assert_eq!(time_remaining_ms(None, 1000, FOREVER, 2000), 0);
        let hidden = SpellCast { ui_flags: 1 << 4, ..Default::default() };
        assert_eq!(time_remaining_ms(Some(&hidden), 1000, 4000, 2500), 0);
    }

    #[test]
    fn method_10_casts_keep_their_buffs_for_the_spell_duration() {
        let s = SpellCast { cast_method: 10, spell_duration_ms: 10_000, ..Default::default() };
        assert_eq!(s.buff_duration_ms(2000, 1000, 3000), 8000);
        assert_eq!(s.buff_duration_ms(9000, 1000, 3000), 9000);
        assert_eq!(s.buff_duration_ms(FOREVER, 1000, 3000), 8000);
        assert_eq!(SpellCast::default().buff_duration_ms(2000, 1000, 3000), 2000);
    }
}
