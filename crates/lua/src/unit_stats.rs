//! The `Unit` stat methods, as their Lua bindings compute them (`Unit` methods `0x14064a8b0..0x14064f980`, read from
//! the decompilation of WildStar64.exe build 16042).
//!
//! Three shapes, one per binding family:
//! - `GetX` (`GetCritChance`, ...): `{ nAmount = value × 100, eDRState = state }`.
//! - `GetXRating`: a single property, which for about half the stats is the curve's *base* slot, not its rating slot
//!   (`GetCritRating` returns `prop[102]`); each entry below names the slot its binding reads.
//! - `GetXRatingPercent`: `(value - base) × 100`, the share of the value that comes from rating.
//!
//! Values are computed in `f32` and handed to Lua as numbers, as the client does (`(double)(f * 100.0f)`).

use openstar_rules::combat::{self, DamageType, PvpCurve, Stat};
use openstar_rules::unit::prop;
use openstar_rules::{CombatUnit, Formulas};

use crate::unit::UnitState;

/// A method returning a number.
pub(crate) type NumberFn = fn(&Formulas, &UnitState) -> f64;
/// A method returning `{ nAmount, eDRState }`.
pub(crate) type AmountFn = fn(&Formulas, &UnitState) -> (f64, u32);
/// A method returning a boolean.
pub(crate) type BoolFn = fn(&Formulas, &UnitState) -> bool;

fn pc(x: f32) -> f64 {
    (x * 100.0) as f64
}

fn amount(s: Stat, f: &Formulas, u: &UnitState) -> (f64, u32) {
    (pc(s.fraction(f, u)), s.dr_state(f, u) as u32)
}

fn rating_percent(s: Stat, f: &Formulas, u: &UnitState) -> f64 {
    pc(s.fraction(f, u) - u.prop(s.base_prop()))
}

fn mitigation(t: DamageType, f: &Formulas, u: &UnitState) -> (f64, u32) {
    (pc(combat::mitigation(f, u, t)), combat::mitigation_dr_state(f, u, t) as u32)
}

/// `((mitigation - type base) - prop[103]) × 100` (`0x14064dc30` and its Tech/Magic twins).
fn mitigation_percent(t: DamageType, base: u32, f: &Formulas, u: &UnitState) -> f64 {
    pc((combat::mitigation(f, u, t) - u.prop(base)) - u.prop(prop::BASE_MITIGATION))
}

/// `focus_regen × (1000 / dataint0)` with the client's integer division (`0x14064a8b0`, `0x14064abb0`).
fn focus_per_second(f: &Formulas, u: &UnitState) -> f32 {
    let ticks = 1000u32.checked_div(combat::focus_tick_ms(f)).unwrap_or(0);
    combat::focus_regen(f, u) * ticks as f32
}

pub(crate) const AMOUNTS: &[(&str, AmountFn)] = &[
    // 0x14064a8b0: 0 for a unit without a focus pool.
    ("GetFocusRegenInCombat", |f, u| {
        let pool = u.prop(prop::MAX_FOCUS);
        let v = if pool <= 0.0 { 0.0 } else { pc(focus_per_second(f, u) / pool) };
        (v, combat::focus_regen_dr_state(f, u) as u32)
    }),
    ("GetMultiHitChance", |f, u| amount(Stat::MultiHitChance, f, u)),
    ("GetMultiHitAmount", |f, u| amount(Stat::MultiHitSeverity, f, u)),
    ("GetCriticalMitigation", |f, u| amount(Stat::CritMitigation, f, u)),
    ("GetIntensity", |f, u| amount(Stat::Intensity, f, u)),
    // 0x14064b820: the bonus over 100%.
    ("GetVigor", |f, u| {
        ((Stat::Vigor.fraction(f, u) * 100.0 - 100.0) as f64, Stat::Vigor.dr_state(f, u) as u32)
    }),
    ("GetGlanceAmount", |f, u| amount(Stat::GlanceMitigation, f, u)),
    ("GetGlanceChance", |f, u| amount(Stat::GlanceChance, f, u)),
    ("GetArmorPierce", |f, u| amount(Stat::ArmorPierce, f, u)),
    ("GetDamageReflectAmount", |f, u| amount(Stat::ReflectAmount, f, u)),
    ("GetDamageReflectChance", |f, u| amount(Stat::ReflectChance, f, u)),
    ("GetStrikethroughChance", |f, u| amount(Stat::Strikethrough, f, u)),
    ("GetCritChance", |f, u| amount(Stat::CritChance, f, u)),
    ("GetCritSeverity", |f, u| amount(Stat::CritSeverity, f, u)),
    ("GetDeflectChance", |f, u| amount(Stat::DeflectChance, f, u)),
    ("GetDeflectCritChance", |f, u| amount(Stat::DeflectCritChance, f, u)),
    ("GetPhysicalMitigation", |f, u| mitigation(DamageType::Physical, f, u)),
    ("GetTechMitigation", |f, u| mitigation(DamageType::Tech, f, u)),
    ("GetMagicMitigation", |f, u| mitigation(DamageType::Magic, f, u)),
    ("GetPvPDefensePercent", |f, u| {
        (pc(combat::pvp_rating(f, u, true)), combat::pvp_rating_dr_state(f, u, true) as u32)
    }),
    ("GetPvPOffensePercent", |f, u| {
        (pc(combat::pvp_rating(f, u, false)), combat::pvp_rating_dr_state(f, u, false) as u32)
    }),
    ("GetTenacity", |f, u| amount(Stat::Tenacity, f, u)),
    ("GetHope", |f, u| amount(Stat::Hope, f, u)),
    ("GetToughness", |f, u| amount(Stat::Toughness, f, u)),
    ("GetLifesteal", |f, u| amount(Stat::Lifesteal, f, u)),
    ("GetCCDurationModifier", |f, u| {
        (pc(combat::cc_duration_modifier(f, u)), combat::cc_duration_dr_state(f, u) as u32)
    }),
];

pub(crate) const NUMBERS: &[(&str, NumberFn)] = &[
    // 0x14064abb0: no guard for an empty focus pool, so 0 gives inf/NaN as in the client.
    ("GetFocusRegenRatingPercent", |f, u| {
        pc(focus_per_second(f, u) / u.prop(prop::MAX_FOCUS) - u.prop(prop::BASE_FOCUS_RECOVERY))
    }),
    ("GetFocusRegenNonCombat", |_, u| {
        (u.prop(prop::BASE_FOCUS_RECOVERY_OUT_OF_COMBAT) * u.prop(prop::MAX_FOCUS)) as f64
    }),
    // The `...Rating` getters, each with the slot its binding reads.
    ("GetMultiHitRating", |_, u| u.prop(prop::BASE_MULTI_HIT) as f64),
    ("GetMultiHitAmountRating", |_, u| u.prop(prop::BASE_MULTI_HIT_SEVERITY) as f64),
    ("GetCriticalMitigationRating", |_, u| u.prop(prop::CRIT_MITIGATION_RATING) as f64),
    ("GetIntensityRating", |_, u| u.prop(prop::INTENSITY_RATING) as f64),
    ("GetVigorRating", |_, u| u.prop(prop::BASE_VIGOR) as f64),
    ("GetGlanceAmountRating", |_, u| u.prop(prop::BASE_GLANCE_MITIGATION) as f64),
    ("GetGlanceRating", |_, u| u.prop(prop::BASE_GLANCE) as f64),
    ("GetArmorPierceRating", |_, u| u.prop(prop::BASE_ARMOR_PIERCE) as f64),
    ("GetDamageReflectAmountRating", |_, u| u.prop(prop::BASE_REFLECT_AMOUNT) as f64),
    ("GetDamageReflectRating", |_, u| u.prop(prop::BASE_REFLECT_CHANCE) as f64),
    ("GetStrikethroughRating", |_, u| u.prop(prop::BASE_STRIKETHROUGH) as f64),
    ("GetCritRating", |_, u| u.prop(prop::BASE_CRIT) as f64),
    ("GetCritSeverityRating", |_, u| u.prop(prop::CRIT_SEVERITY_MULTIPLIER) as f64),
    ("GetDeflectRating", |_, u| u.prop(prop::DEFLECT_RATING) as f64),
    ("GetDeflectCritRating", |_, u| u.prop(prop::BASE_DEFLECT_CRIT) as f64),
    ("GetPhysicalMitigationRating", |_, u| u.prop(prop::RESIST_PHYSICAL) as f64),
    ("GetTechMitigationRating", |_, u| u.prop(prop::RESIST_TECH) as f64),
    ("GetMagicMitigationRating", |_, u| u.prop(prop::RESIST_MAGIC) as f64),
    ("GetPvPDefenseRating", |_, u| u.prop(prop::PVP_DEFENSE_RATING) as f64),
    ("GetPvPOffenseRating", |_, u| u.prop(prop::PVP_OFFENSE_RATING) as f64),
    ("GetLifestealRating", |_, u| u.prop(prop::BASE_LIFESTEAL) as f64),
    ("GetAssaultRating", |_, u| u.prop(prop::ASSAULT_RATING) as f64),
    ("GetSupportRating", |_, u| u.prop(prop::SUPPORT_RATING) as f64),
    // The `...RatingPercent` getters.
    ("GetMultiHitRatingPercent", |f, u| rating_percent(Stat::MultiHitChance, f, u)),
    ("GetMultiHitAmountRatingPercent", |f, u| rating_percent(Stat::MultiHitSeverity, f, u)),
    ("GetCriticalMitigationRatingPercent", |f, u| rating_percent(Stat::CritMitigation, f, u)),
    ("GetIntensityRatingPercent", |f, u| rating_percent(Stat::Intensity, f, u)),
    ("GetVigorRatingPercent", |f, u| rating_percent(Stat::Vigor, f, u)),
    ("GetGlanceAmountRatingPercent", |f, u| rating_percent(Stat::GlanceMitigation, f, u)),
    ("GetGlanceRatingPercent", |f, u| rating_percent(Stat::GlanceChance, f, u)),
    ("GetArmorPierceRatingPercent", |f, u| rating_percent(Stat::ArmorPierce, f, u)),
    ("GetDamageReflectAmountRatingPercent", |f, u| rating_percent(Stat::ReflectAmount, f, u)),
    ("GetDamageReflectRatingPercent", |f, u| rating_percent(Stat::ReflectChance, f, u)),
    ("GetStrikethroughRatingPercent", |f, u| rating_percent(Stat::Strikethrough, f, u)),
    ("GetCritRatingPercent", |f, u| rating_percent(Stat::CritChance, f, u)),
    ("GetCritSeverityRatingPercent", |f, u| rating_percent(Stat::CritSeverity, f, u)),
    ("GetDeflectRatingPercent", |f, u| rating_percent(Stat::DeflectChance, f, u)),
    ("GetDeflectCritRatingPercent", |f, u| rating_percent(Stat::DeflectCritChance, f, u)),
    ("GetLifestealRatingPercent", |f, u| rating_percent(Stat::Lifesteal, f, u)),
    ("GetPhysicalMitigationRatingPercent", |f, u| {
        mitigation_percent(DamageType::Physical, prop::BASE_MITIGATION_PHYSICAL, f, u)
    }),
    ("GetTechMitigationRatingPercent", |f, u| mitigation_percent(DamageType::Tech, prop::BASE_MITIGATION_TECH, f, u)),
    ("GetMagicMitigationRatingPercent", |f, u| {
        mitigation_percent(DamageType::Magic, prop::BASE_MITIGATION_MAGIC, f, u)
    }),
    ("GetPvPDefenseRatingPercent", |f, u| pc(combat::pvp_rating(f, u, true) - u.prop(prop::PVP_DEFENSE_BONUS))),
    // 0x14064e410 subtracts the offense offset from the *defense* fraction; kept as the client has it.
    ("GetPvPOffenseRatingPercent", |f, u| pc(combat::pvp_rating(f, u, true) - u.prop(prop::PVP_OFFENSE_BONUS))),
    ("GetCCDurationRatingPercent", |f, u| pc(combat::cc_duration_modifier(f, u) - u.prop(prop::CC_DURATION_MODIFIER))),
    // Power.
    ("GetAssaultPower", |f, u| combat::assault_power(f, u) as f64),
    ("GetSupportPower", |f, u| combat::support_power(f, u) as f64),
    ("GetAssaultAndSupportPowerSoftcap", |f, u| combat::power_softcap(f, u) as f64),
    // PvP multipliers: `...O` passes curve 1, `...I` curve 0.
    ("GetPvPDamageO", |f, u| pc(combat::pvp_damage_dealt(f, u, PvpCurve::One))),
    ("GetPvPDamageI", |f, u| pc(combat::pvp_damage_dealt(f, u, PvpCurve::Zero))),
    ("GetPvPHealingO", |f, u| pc(combat::pvp_healing_dealt(f, u, PvpCurve::One))),
    ("GetPvPHealingI", |f, u| pc(combat::pvp_healing_dealt(f, u, PvpCurve::Zero))),
    ("GetPvPDefenseO", |f, u| pc(1.0 - combat::pvp_damage_taken(f, u, PvpCurve::One))),
    ("GetPvPDefenseI", |f, u| pc(1.0 - combat::pvp_damage_taken(f, u, PvpCurve::Zero))),
    // Plain properties and their scalings.
    ("GetHeroism", |_, u| u.prop(prop::HEROISM) as f64),
    ("GetMenace", |_, u| u.prop(prop::MENACE) as f64),
    // 0x14064c900 returns `CCDurationModifier` itself; the curve is only behind GetCCDurationModifier.
    ("GetCCResilience", |_, u| u.prop(prop::CC_DURATION_MODIFIER) as f64),
    ("GetCooldownReductionModifier", |_, u| pc(1.0 - u.prop(prop::COOLDOWN_REDUCTION_MODIFIER))),
    ("GetFocusCostModifier", |f, u| (combat::focus_cost_modifier(f, u) * 100.0 - 100.0) as f64),
    ("GetIgnoreShieldBase", |_, u| u.prop(prop::IGNORE_SHIELD_BASE) as f64),
    ("GetShieldRegenPct", |_, u| pc(u.prop(prop::SHIELD_REGEN_PCT))),
    ("GetShieldRebootTime", |_, u| (u.prop(prop::SHIELD_REBOOT_TIME) * 0.001) as f64),
    ("GetShieldTickTime", |_, u| (u.prop(prop::SHIELD_TICK_TIME) * 0.001) as f64),
    ("GetShieldMitigationPct", |_, u| pc(u.prop(prop::SHIELD_MITIGATION_MAX))),
    // 0x140653210: the effective level. PROVISIONAL: the binding also answers nil for a unit with flag 0x4 at
    // `+0x28`, which this state does not model.
    ("GetLevel", |_, u| u.effective_level() as f64),
];

pub(crate) const BOOLS: &[(&str, BoolFn)] = &[("IsHeroismUnlocked", |_, u| combat::is_heroism_unlocked(u))];
