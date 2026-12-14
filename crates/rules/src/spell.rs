//! A `Spell4Effects` row's magnitude as the client's tooltip evaluator computes it
//! (`spec/rules/combat-formulas.md` §4; `FUN_140565600` with `FUN_140566d40` and `FUN_140566ad0`).
//!
//! Each effect row has four `(parameterType, parameterValue)` pairs. Group A types (primary stats, Grit,
//! Assault/Support Power) are summed over the caster and rounded to an integer; Group B types (vitals, level, item
//! budget) are summed as a float. The client then applies the effect's own scalar and flat amount, the level power
//! softcap for units that are not players, and the caster's `DamageDealtMultiplier`.
//!
//! This is the client's tooltip number, including its quirk of keeping only the low 16 bits of the Group A sum. The
//! damage a hit actually does is the server's to decide and arrives in `SpellEffectDamageList` (0x07F8).

use openstar_tables::format::Tbl;

use crate::combat::{assault_power, support_power, FORMULA_POWER_SOFTCAP};
use crate::formula::Formulas;
use crate::unit::{kind, prop, CombatUnit, PROPERTY_COUNT};
use crate::{column, Error};

/// `Spell4Effects.parameterType` values (§4.1; tooltip labels from the client's table at `0x140b0b580`).
pub mod parameter {
    pub const NONE: u32 = 0;
    /// "Brutality": `prop[0]` Strength.
    pub const BRUTALITY: u32 = 1;
    /// "Finesse": `prop[1]` Dexterity.
    pub const FINESSE: u32 = 2;
    /// "Tech": `prop[2]` Technology.
    pub const TECH: u32 = 3;
    /// "Moxie": `prop[3]` Magic.
    pub const MOXIE: u32 = 4;
    /// "Insight": `prop[4]` Wisdom.
    pub const INSIGHT: u32 = 5;
    pub const TARGET_MAX_HEALTH: u32 = 7;
    pub const CASTER_MAX_HEALTH: u32 = 8;
    pub const PER_LEVEL: u32 = 10;
    /// "Grit": `prop[40]` Stamina.
    pub const GRIT: u32 = 11;
    pub const ASSAULT_POWER: u32 = 12;
    pub const SUPPORT_POWER: u32 = 13;
    pub const CASTER_SHIELD: u32 = 14;
    pub const TARGET_SHIELD: u32 = 15;
    pub const CASTER_MAX_SHIELD: u32 = 16;
    pub const TARGET_MAX_SHIELD: u32 = 17;
    pub const ITEM_BUDGET: u32 = 18;
    pub const TARGET_HEALTH: u32 = 19;
    pub const TARGET_MISSING_HEALTH: u32 = 21;
    pub const TARGET_MISSING_SHIELD: u32 = 22;
    pub const CASTER_HEALTH: u32 = 23;
    pub const CASTER_MISSING_HEALTH: u32 = 25;
    pub const CASTER_MISSING_SHIELD: u32 = 26;

    /// Whether `t` is a Group A input: 1..=5 or 11..=13 (the count loop in `FUN_140565600`).
    pub fn is_group_a(t: u32) -> bool {
        (1..=5).contains(&t) || (11..=13).contains(&t)
    }
}

/// `Spell4Effects.effectType` values whose `dataBits` carry a scalar and flat amount (§4.2).
pub mod effect {
    pub const TRANSFERENCE: u32 = 5;
    pub const DAMAGE: u32 = 8;
    pub const HEAL: u32 = 10;
    pub const DISTANCE_DEPENDENT_DAMAGE: u32 = 12;
    pub const DISTRIBUTED_DAMAGE: u32 = 33;
    pub const HEAL_SHIELDS: u32 = 118;
    pub const DAMAGE_SHIELDS: u32 = 138;
}

/// The columns of a `Spell4Effects.tbl` row the magnitude reads.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EffectDef {
    pub id: u32,
    pub spell_id: u32,
    pub effect_type: u32,
    pub damage_type: u32,
    /// `dataBits00..03`; their meaning depends on `effect_type`.
    pub data_bits: [u32; 4],
    pub parameter_types: [u32; 4],
    pub parameter_values: [f32; 4],
}

impl EffectDef {
    /// Every row of a parsed `Spell4Effects.tbl`.
    pub fn all_from_tbl(tbl: &Tbl) -> Result<Vec<EffectDef>, Error> {
        let c = |n| column(tbl, n);
        let (id, spell, ty, dmg) = (c("ID")?, c("spellId")?, c("effectType")?, c("damageType")?);
        let bits = [c("dataBits00")?, c("dataBits01")?, c("dataBits02")?, c("dataBits03")?];
        let types = [c("parameterType00")?, c("parameterType01")?, c("parameterType02")?, c("parameterType03")?];
        let values = [c("parameterValue00")?, c("parameterValue01")?, c("parameterValue02")?, c("parameterValue03")?];
        Ok((0..tbl.row_count)
            .map(|r| EffectDef {
                id: tbl.u32(r, id),
                spell_id: tbl.u32(r, spell),
                effect_type: tbl.u32(r, ty),
                damage_type: tbl.u32(r, dmg),
                data_bits: bits.map(|b| tbl.u32(r, b)),
                parameter_types: types.map(|t| tbl.u32(r, t)),
                parameter_values: values.map(|v| tbl.f32(r, v)),
            })
            .collect())
    }

    /// `(scalar, flat)`: Transference reads `dataBits02` as f32 and `dataBits03`; the damage/heal/shield types read
    /// `dataBits00` as f32 and `dataBits01`; others are `(1.0, 0)` (`FUN_140565600`).
    pub fn scalar_and_flat(&self) -> (f32, u32) {
        match self.effect_type {
            effect::TRANSFERENCE => (f32::from_bits(self.data_bits[2]), self.data_bits[3]),
            effect::DAMAGE
            | effect::HEAL
            | effect::DISTANCE_DEPENDENT_DAMAGE
            | effect::DISTRIBUTED_DAMAGE
            | effect::HEAL_SHIELDS
            | effect::DAMAGE_SHIELDS => (f32::from_bits(self.data_bits[0]), self.data_bits[1]),
            _ => (1.0, 0),
        }
    }

    fn pairs(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        self.parameter_types.iter().copied().zip(self.parameter_values.iter().copied())
    }
}

/// The Group A sum, rounded half away from zero to an integer (`FUN_140566d40`); 0 without a caster.
pub fn group_a(f: &Formulas, caster: Option<&dyn CombatUnit>, e: &EffectDef) -> i32 {
    let Some(c) = caster else { return 0 };
    let stat = |id: u32| if id < PROPERTY_COUNT { c.prop(id) } else { 0.0 };
    let mut sum = 0.0f32;
    for (t, v) in e.pairs() {
        let x = match t {
            parameter::BRUTALITY..=parameter::INSIGHT => stat(prop::STRENGTH + (t - parameter::BRUTALITY)),
            parameter::GRIT => stat(prop::STAMINA),
            parameter::ASSAULT_POWER => assault_power(f, c),
            parameter::SUPPORT_POWER => support_power(f, c),
            _ => continue,
        };
        sum += x * v;
    }
    let rounded = if 0.0 <= sum { sum + 0.5 } else { sum - 0.5 };
    rounded as i32
}

/// The Group B sum (`FUN_140566ad0`). Vitals are the client's unsigned integers, so a negative "missing" amount
/// wraps as it does there. `item_budget` is the value the caller passes for parameter type 18.
pub fn group_b(
    caster: Option<&dyn CombatUnit>,
    target: Option<&dyn CombatUnit>,
    item_budget: f32,
    e: &EffectDef,
) -> f32 {
    use parameter::*;
    let mut sum = 0.0f32;
    for (t, v) in e.pairs() {
        let x: Option<u32> = match t {
            TARGET_MAX_HEALTH => target.map(|u| u.max_health()),
            CASTER_MAX_HEALTH => caster.map(|u| u.max_health()),
            PER_LEVEL => caster.map(|u| u.effective_level()),
            CASTER_SHIELD => caster.map(|u| u.shield()),
            TARGET_SHIELD => target.map(|u| u.shield()),
            CASTER_MAX_SHIELD => caster.map(|u| u.max_shield()),
            TARGET_MAX_SHIELD => target.map(|u| u.max_shield()),
            ITEM_BUDGET => {
                sum += item_budget * v;
                None
            }
            TARGET_HEALTH => target.map(|u| u.health()),
            TARGET_MISSING_HEALTH => target.map(|u| u.max_health().wrapping_sub(u.health())),
            TARGET_MISSING_SHIELD => target.map(|u| u.max_shield().wrapping_sub(u.shield())),
            CASTER_HEALTH => caster.map(|u| u.health()),
            CASTER_MISSING_HEALTH => caster.map(|u| u.max_health().wrapping_sub(u.health())),
            CASTER_MISSING_SHIELD => caster.map(|u| u.max_shield().wrapping_sub(u.shield())),
            _ => None,
        };
        if let Some(x) = x {
            sum += x as f32 * v;
        }
    }
    sum
}

/// The effect's magnitude as the client's tooltip shows it before display rounding (`FUN_140565600`).
///
/// 1. Group B and the effect's flat amount, times its scalar.
/// 2. Group A, keeping only its low 16 bits (`MOVSX` at `0x14056578e`): sums over 32,767 wrap negative. This is a
///    client display quirk, not how the server computes damage (§4.2).
/// 3. For a caster that is not a player or ghost: the Group A term above the softcap
///    `S = (level × 70 + 100) × |mean Group A coefficient|` is compressed to `(1 + (1 - e^-(X-S)/S) × f2) × S / f3`,
///    and both terms are divided by `f3` (`GameFormula[712]`; fallbacks 70, 100, 1, 2).
/// 4. Times the caster's `DamageDealtMultiplier` for the damage type (`prop[140 + damageType]`, 0 for out-of-range
///    ids, 1 without a caster), floored at 0 for Damage, Transference and DamageShields and at 1 otherwise.
pub fn tooltip_magnitude(
    f: &Formulas,
    caster: Option<&dyn CombatUnit>,
    target: Option<&dyn CombatUnit>,
    item_budget: f32,
    e: &EffectDef,
) -> f32 {
    let y = group_b(caster, target, item_budget, e);
    let a = group_a(f, caster, e) as i16;

    let mut count = 0u32;
    let mut coefficients = 0.0f32;
    for (t, v) in e.pairs() {
        if parameter::is_group_a(t) {
            count += 1;
            coefficients += v;
        }
    }

    let (scalar, flat) = e.scalar_and_flat();
    let mut other = (flat as f32 + y) * scalar;
    let mut power = a as f32;

    if let Some(c) = caster.filter(|c| c.unit_kind() != kind::PLAYER && c.unit_kind() != kind::GHOST) {
        let mean = if count == 0 { 0.0 } else { (coefficients / count as f32).abs() };
        let per_level = f.float(FORMULA_POWER_SOFTCAP, 0, 70.0);
        let base = f.float(FORMULA_POWER_SOFTCAP, 1, 100.0);
        let f2 = f.float(FORMULA_POWER_SOFTCAP, 2, 1.0);
        let f3 = f.float(FORMULA_POWER_SOFTCAP, 3, 2.0);
        let soft = (c.effective_level() as f32 * per_level + base) * mean;
        let div = |x: f32| if f3 == 0.0 { 0.0 } else { x / f3 };
        power = if power <= soft {
            div(power)
        } else {
            let k = if soft == 0.0 { 0.0 } else { -((power - soft) / soft) };
            ((1.0 - k.exp()) * f2 + 1.0) * div(soft)
        };
        other = div(other);
    }

    let floor = match e.effect_type {
        effect::DAMAGE | effect::TRANSFERENCE | effect::DAMAGE_SHIELDS => 0.0,
        _ => 1.0,
    };
    let multiplier = match caster {
        None => 1.0,
        Some(c) => {
            let id = e.damage_type.wrapping_add(prop::DAMAGE_DEALT_MULTIPLIER_SPELL);
            if id < PROPERTY_COUNT {
                c.prop(id)
            } else {
                0.0
            }
        }
    };
    let multiplier = if floor <= multiplier { multiplier } else { floor };
    multiplier * (power + other)
}
