//! Rating curves, secondary stats, Assault/Support Power, the power softcap and the PvP multipliers
//! (`spec/rules/combat-formulas.md` §1–3, §5).
//!
//! Every function mirrors a client function named in its doc comment, read from the decompilation of
//! WildStar64.exe build 16042 (and its assembly where the decompiler lost a return value). Math is `f32` as in the
//! client.

use crate::formula::Formulas;
use crate::unit::{prop, CombatUnit};

/// A rating curve: the `GameFormula.tbl` columns `FUN_140453b60` takes (§1.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RatingCurve {
    /// The percentage at zero rating: `dataint0` (as a float), or `datafloat04` for Focus recovery.
    pub min_pct: f32,
    /// `dataint01`: the cap on the total, in percent.
    pub hard_cap: u32,
    /// `datafloat0`: the level `per_point` is quoted at.
    pub ref_level: f32,
    /// `datafloat01`: percent per rating point at `ref_level`.
    pub per_point: f32,
    /// `datafloat02`: the percentage from rating where the cosine falloff begins.
    pub soft_cap: f32,
    /// `datafloat03`: the rating scale inside the cosine.
    pub dr_scale: f32,
}

/// What a stat helper reads when its `GameFormula` row is missing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveFallback {
    pub min_pct: u32,
    pub hard_cap: u32,
    pub ref_level: f32,
    pub per_point: f32,
    pub soft_cap: f32,
    pub dr_scale: f32,
}

impl CurveFallback {
    /// The secondary-stat helpers' fallbacks (`FUN_140463700`, `FUN_140464240`, `FUN_1404611b0`, ...): every float
    /// 0.5, both ints 1.
    pub const SECONDARY: CurveFallback =
        CurveFallback { min_pct: 1, hard_cap: 1, ref_level: 0.5, per_point: 0.5, soft_cap: 0.5, dr_scale: 0.5 };
    /// The Prime stat helpers' (`FUN_140465160`, `FUN_140465500`, `FUN_1404658a0`).
    pub const PRIME: CurveFallback =
        CurveFallback { min_pct: 0, hard_cap: 1, ref_level: 0.5, per_point: 1.0, soft_cap: 100.0, dr_scale: 0.0 };
}

/// The diminishing-returns state the `Unit` stat methods report (`Unit.CodeEnumDiminishingReturnState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrState {
    Linear = 0,
    SoftCap = 1,
    HardCap = 2,
}

fn falloff(over: f32, dr_scale: f32) -> f32 {
    ((over / (over + dr_scale)) * std::f32::consts::PI * 0.5).cos()
}

impl RatingCurve {
    /// Row `id`'s curve, or `fallback` where the row is missing.
    pub fn from_formulas_or(f: &Formulas, id: u32, fallback: CurveFallback) -> RatingCurve {
        RatingCurve {
            min_pct: f.int(id, 0, fallback.min_pct) as f32,
            hard_cap: f.int(id, 1, fallback.hard_cap),
            ref_level: f.float(id, 0, fallback.ref_level),
            per_point: f.float(id, 1, fallback.per_point),
            soft_cap: f.float(id, 2, fallback.soft_cap),
            dr_scale: f.float(id, 3, fallback.dr_scale),
        }
    }

    /// Row `id`'s curve with the secondary-stat fallbacks.
    pub fn from_formulas(f: &Formulas, id: u32) -> RatingCurve {
        Self::from_formulas_or(f, id, CurveFallback::SECONDARY)
    }

    fn per_point_at(&self, level: u32) -> f32 {
        (self.ref_level / level as f32) * self.per_point
    }

    /// The percentage `rating` gives at `level`, before the base and the cap: linear below the soft cap, then each
    /// further point is worth `cos(Δ / (Δ + dr_scale) · π/2)` of a point.
    pub fn percent(&self, level: u32, rating: f32) -> f32 {
        let per_point = self.per_point_at(level);
        let soft_rating = (self.soft_cap - self.min_pct) / per_point;
        if soft_rating <= rating {
            let over = rating - soft_rating;
            falloff(over, self.dr_scale) * over * per_point + self.soft_cap
        } else {
            per_point * rating + self.min_pct
        }
    }

    /// The fraction `rating` points plus `base` give at `level`, capped at `hard_cap` percent (`FUN_140453b60`).
    pub fn fraction(&self, level: u32, rating: f32, base: f32) -> f32 {
        let total = self.percent(level, rating) * 0.01 + base;
        let cap = self.hard_cap as f32 * 0.01;
        if total <= cap {
            total
        } else {
            cap
        }
    }

    /// The diminishing-returns state (`FUN_140453c50`). Its soft-cap threshold counts the base
    /// (`(soft_cap - min_pct - 100·base) / per_point`), unlike [`fraction`](Self::fraction)'s, and its hard-cap test
    /// compares the rating's percentage alone with `hard_cap`; so near the caps the state can disagree with the
    /// value, as it does in the client.
    pub fn dr_state(&self, level: u32, rating: f32, base: f32) -> DrState {
        let per_point = self.per_point_at(level);
        let threshold = (self.soft_cap - self.min_pct - 100.0 * base) / per_point;
        if threshold <= rating {
            let over = rating - threshold;
            let pct = falloff(over, self.dr_scale) * over * per_point + self.soft_cap;
            if (self.hard_cap as f32) < pct {
                DrState::HardCap
            } else {
                DrState::SoftCap
            }
        } else {
            DrState::Linear
        }
    }
}

/// The rating-converted stats with a helper of their own (§2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
    Strikethrough,
    CritChance,
    CritSeverity,
    Lifesteal,
    DeflectChance,
    DeflectCritChance,
    MultiHitChance,
    ReflectChance,
    CritMitigation,
    Intensity,
    Vigor,
    GlanceChance,
    ArmorPierce,
    MultiHitSeverity,
    GlanceMitigation,
    ReflectAmount,
    Tenacity,
    Hope,
    Toughness,
}

impl Stat {
    pub const ALL: [Stat; 19] = [
        Stat::Strikethrough,
        Stat::CritChance,
        Stat::CritSeverity,
        Stat::Lifesteal,
        Stat::DeflectChance,
        Stat::DeflectCritChance,
        Stat::MultiHitChance,
        Stat::ReflectChance,
        Stat::CritMitigation,
        Stat::Intensity,
        Stat::Vigor,
        Stat::GlanceChance,
        Stat::ArmorPierce,
        Stat::MultiHitSeverity,
        Stat::GlanceMitigation,
        Stat::ReflectAmount,
        Stat::Tenacity,
        Stat::Hope,
        Stat::Toughness,
    ];

    /// `(GameFormula id, rating property, base property)`, as each helper reads them (value helper / DR helper):
    /// Strikethrough `FUN_140462ef0`/`FUN_140463120`, Crit `FUN_140463700`/`FUN_1404638e0`, Crit Severity
    /// `FUN_140463e80`/`FUN_140464060`, Lifesteal `FUN_140465c40`/`FUN_140465e20`, Deflect `FUN_140463340`/
    /// `FUN_140463520`, Deflect Crit `FUN_140463ac0`/`FUN_140463ca0`, Multi-Hit `FUN_140460670`/`FUN_140460850`,
    /// Reflect Chance `FUN_140462570`/`FUN_140462750`, Crit Mitigation `FUN_140460df0`/`FUN_140460fd0`, Intensity
    /// `FUN_140462af0`/`FUN_140462cf0`, Vigor `FUN_1404611b0`/`FUN_1404613d0`, Glance `FUN_140461a30`/`FUN_140461c10`,
    /// Armor Pierce `FUN_140461df0`/`FUN_140461fd0`, Multi-Hit Severity `FUN_140460a30`/`FUN_140460c10`, Glance
    /// Mitigation `FUN_1404615f0`/`FUN_140461810`, Reflect Amount `FUN_1404621b0`/`FUN_140462390`, Tenacity
    /// `FUN_140465160`/`FUN_140465330`, Hope `FUN_140465500`/`FUN_1404656d0`, Toughness `FUN_1404658a0`/
    /// `FUN_140465a70`. **PROVISIONAL** for the DR helpers not decompiled (all but Multi-Hit, Vigor, Strikethrough,
    /// Crit, Tenacity, Intensity): taken to read the same slots as their value helper, as the others do.
    pub fn slots(self) -> (u32, u32, u32) {
        use prop::*;
        match self {
            Stat::Strikethrough => (1230, STRIKETHROUGH_RATING, BASE_STRIKETHROUGH),
            Stat::CritChance => (1231, CRIT_RATING, BASE_CRIT),
            Stat::CritSeverity => (1232, CRIT_SEVERITY_RATING, CRIT_SEVERITY_MULTIPLIER),
            Stat::Lifesteal => (1233, LIFESTEAL_RATING, BASE_LIFESTEAL),
            Stat::DeflectChance => (1235, DEFLECT_RATING, BASE_DEFLECT),
            Stat::DeflectCritChance => (1236, DEFLECT_CRIT_RATING, BASE_DEFLECT_CRIT),
            Stat::MultiHitChance => (1240, MULTI_HIT_RATING, BASE_MULTI_HIT),
            Stat::ReflectChance => (1241, REFLECT_CHANCE_RATING, BASE_REFLECT_CHANCE),
            Stat::CritMitigation => (1242, CRIT_MITIGATION_RATING, BASE_CRIT_MITIGATION),
            Stat::Intensity => (1243, INTENSITY_RATING, BASE_INTENSITY),
            Stat::Vigor => (1244, VIGOR_RATING, BASE_VIGOR),
            Stat::GlanceChance => (1245, GLANCE_RATING, BASE_GLANCE),
            Stat::ArmorPierce => (1269, ARMOR_PIERCE_RATING, BASE_ARMOR_PIERCE),
            Stat::MultiHitSeverity => (1270, MULTI_HIT_SEVERITY_RATING, BASE_MULTI_HIT_SEVERITY),
            Stat::GlanceMitigation => (1271, GLANCE_MITIGATION_RATING, BASE_GLANCE_MITIGATION),
            Stat::ReflectAmount => (1272, REFLECT_AMOUNT_RATING, BASE_REFLECT_AMOUNT),
            Stat::Tenacity => (2378, TENACITY_RATING, BASE_TENACITY),
            Stat::Hope => (2379, HOPE_RATING, BASE_HOPE),
            Stat::Toughness => (2380, TOUGHNESS_RATING, BASE_TOUGHNESS),
        }
    }

    pub fn rating_prop(self) -> u32 {
        self.slots().1
    }

    pub fn base_prop(self) -> u32 {
        self.slots().2
    }

    /// The curve, with the helper's own fallbacks.
    pub fn curve(self, f: &Formulas) -> RatingCurve {
        let fallback = match self {
            Stat::Tenacity | Stat::Hope | Stat::Toughness => CurveFallback::PRIME,
            _ => CurveFallback::SECONDARY,
        };
        RatingCurve::from_formulas_or(f, self.slots().0, fallback)
    }

    /// Intensity's helpers answer 0 outright for a unit with neither rating nor base (`FUN_140462af0`,
    /// `FUN_140462cf0`).
    fn is_unset(self, unit: &dyn CombatUnit) -> bool {
        self == Stat::Intensity && unit.prop(self.rating_prop()) == 0.0 && unit.prop(self.base_prop()) == 0.0
    }

    /// The unit's value of this stat as a fraction (Crit Severity 1.5 = 150%; Vigor 1.0 = no bonus). Strikethrough
    /// is clamped at 0 (`FUN_140462ef0`).
    pub fn fraction(self, f: &Formulas, unit: &dyn CombatUnit) -> f32 {
        if self.is_unset(unit) {
            return 0.0;
        }
        let v = self.curve(f).fraction(unit.effective_level(), unit.prop(self.rating_prop()), unit.prop(self.base_prop()));
        if self == Stat::Strikethrough && v < 0.0 {
            0.0
        } else {
            v
        }
    }

    /// The diminishing-returns state of this stat.
    pub fn dr_state(self, f: &Formulas, unit: &dyn CombatUnit) -> DrState {
        if self.is_unset(unit) {
            return DrState::Linear;
        }
        self.curve(f).dr_state(unit.effective_level(), unit.prop(self.rating_prop()), unit.prop(self.base_prop()))
    }
}

/// `GameFormula` rows the helpers below read.
pub const FORMULA_FOCUS_TICK: u32 = 88;
pub const FORMULA_MITIGATION: u32 = 1234;
pub const FORMULA_FOCUS_RECOVERY: u32 = 1237;
pub const FORMULA_PVP_OFFENSE: u32 = 1238;
pub const FORMULA_PVP_DEFENSE: u32 = 1239;
pub const FORMULA_POWER: u32 = 1266;
pub const FORMULA_FOCUS_COST: u32 = 1267;
pub const FORMULA_CC_DURATION: u32 = 1274;
pub const FORMULA_POWER_SOFTCAP: u32 = 712;
/// The PvP multipliers: curve 0 slopes, curve 1 slopes, maxima.
pub const FORMULA_PVP_0: u32 = 1146;
pub const FORMULA_PVP_1: u32 = 1147;
pub const FORMULA_PVP_MAX: u32 = 1148;

/// The damage types `Spell4Effects.damageType` names (`DamageDealtMultiplier` order, §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DamageType {
    Spell = 0,
    Physical = 1,
    Tech = 2,
    Magic = 3,
}

/// `(rating, base)` the mitigation against `damage_type` is computed from: Armor + the type's Resist, and the shared
/// base + the type's (the `Get*Mitigation` bindings, e.g. `0x14064d9b0`: `prop[42] + prop[26]`,
/// `prop[103] + prop[144]`). Spell damage has no Resist slot: **PROVISIONAL** Armor alone.
pub fn mitigation_inputs(unit: &dyn CombatUnit, damage_type: DamageType) -> (f32, f32) {
    let (resist, base) = match damage_type {
        DamageType::Physical => (Some(prop::RESIST_PHYSICAL), Some(prop::BASE_MITIGATION_PHYSICAL)),
        DamageType::Tech => (Some(prop::RESIST_TECH), Some(prop::BASE_MITIGATION_TECH)),
        DamageType::Magic => (Some(prop::RESIST_MAGIC), Some(prop::BASE_MITIGATION_MAGIC)),
        DamageType::Spell => (None, None),
    };
    let rating = unit.prop(prop::ARMOR) + resist.map_or(0.0, |p| unit.prop(p));
    let base = base.map_or(0.0, |p| unit.prop(p)) + unit.prop(prop::BASE_MITIGATION);
    (rating, base)
}

/// Mitigation against `damage_type` as a fraction, never negative (`FUN_140464240` over `GameFormula` 1234).
pub fn mitigation(f: &Formulas, unit: &dyn CombatUnit, damage_type: DamageType) -> f32 {
    let (rating, base) = mitigation_inputs(unit, damage_type);
    let v = RatingCurve::from_formulas(f, FORMULA_MITIGATION).fraction(unit.effective_level(), rating, base);
    if 0.0 <= v {
        v
    } else {
        0.0
    }
}

/// Mitigation's diminishing-returns state; its helper passes base 0 (`FUN_140464430`).
pub fn mitigation_dr_state(f: &Formulas, unit: &dyn CombatUnit, damage_type: DamageType) -> DrState {
    let (rating, _) = mitigation_inputs(unit, damage_type);
    RatingCurve::from_formulas(f, FORMULA_MITIGATION).dr_state(unit.effective_level(), rating, 0.0)
}

/// The CC duration modifier (`FUN_140466000`, read from its assembly): `prop[165]` (`CCDurationModifier`) less the
/// CC Resilience rating's percentage over `GameFormula` 1274 (rating `prop[64]`, no base, the percentage capped at
/// `dataint01`), clamped to `0..=2`. 1.0 is full duration.
pub fn cc_duration_modifier(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    let curve = RatingCurve::from_formulas(f, FORMULA_CC_DURATION);
    let pct = curve.percent(unit.effective_level(), unit.prop(prop::CC_RESILIENCE_RATING));
    let cap = curve.hard_cap as f32;
    let pct = if pct <= cap { pct } else { cap };
    (unit.prop(prop::CC_DURATION_MODIFIER) - 0.01 * pct).clamp(0.0, 2.0)
}

/// The CC duration modifier's state (`FUN_140466260`): HardCap at or below `1 - dataint01 %`, SoftCap at or below
/// `1 - datafloat02 %`, else Linear. It compares against a literal 1.0, not `prop[165]`.
pub fn cc_duration_dr_state(f: &Formulas, unit: &dyn CombatUnit) -> DrState {
    let curve = RatingCurve::from_formulas(f, FORMULA_CC_DURATION);
    let x = cc_duration_modifier(f, unit);
    if x <= 1.0 - 0.01 * curve.hard_cap as f32 {
        DrState::HardCap
    } else if x <= 1.0 - 0.01 * curve.soft_cap {
        DrState::SoftCap
    } else {
        DrState::Linear
    }
}

/// Focus recovery's curve: `GameFormula` 1237 with its minimum from `datafloat04` (0.5 without the row) instead of
/// `dataint0` (`FUN_1404539a0`, `FUN_140453a80`).
fn focus_recovery_curve(f: &Formulas) -> RatingCurve {
    RatingCurve { min_pct: f.float(FORMULA_FOCUS_RECOVERY, 4, 0.5), ..RatingCurve::from_formulas(f, FORMULA_FOCUS_RECOVERY) }
}

/// The focus tick length in ms, `GameFormula[88].dataint0`. **PROVISIONAL** fallback 500 (the one the Lua binding
/// uses; the helper's own was not read).
pub fn focus_tick_ms(f: &Formulas) -> u32 {
    f.int(FORMULA_FOCUS_TICK, 0, 500)
}

/// Focus regained per tick (`FUN_1404602f0`, read from its assembly): `dataint0 × 0.001 × (prop[5] × F)`, where
/// `F` is the recovery fraction over `GameFormula` 1237 (rating `prop[6]`, base `prop[107]`).
pub fn focus_regen(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    let frac = focus_recovery_curve(f).fraction(
        unit.effective_level(),
        unit.prop(prop::FOCUS_RECOVERY_RATING),
        unit.prop(prop::BASE_FOCUS_RECOVERY),
    );
    focus_tick_ms(f) as f32 * 0.001 * (unit.prop(prop::MAX_FOCUS) * frac)
}

/// Focus recovery's state (`FUN_1404604d0`). **PROVISIONAL**: its arguments are taken to be the value's
/// (rating `prop[6]`, base `prop[107]`); the stack arguments were not checked.
pub fn focus_regen_dr_state(f: &Formulas, unit: &dyn CombatUnit) -> DrState {
    focus_recovery_curve(f).dr_state(
        unit.effective_level(),
        unit.prop(prop::FOCUS_RECOVERY_RATING),
        unit.prop(prop::BASE_FOCUS_RECOVERY),
    )
}

/// The focus cost multiplier: Intensity × `GameFormula[1267].datafloat01` (0.5 without the row) + `prop[135]`
/// (`FUN_140462a90`).
pub fn focus_cost_modifier(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    Stat::Intensity.fraction(f, unit) * f.float(FORMULA_FOCUS_COST, 1, 0.5) + unit.prop(prop::FOCUS_COST_MODIFIER)
}

/// Assault Power: `prop[35] × GameFormula[1266].datafloat0` (`FUN_140462930`; 0.25 without the row).
pub fn assault_power(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.prop(prop::ASSAULT_RATING) * f.float(FORMULA_POWER, 0, 0.25)
}

/// Support Power: `prop[36] × GameFormula[1266].datafloat01` (`FUN_140462980`; 0.25 without the row).
pub fn support_power(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.prop(prop::SUPPORT_RATING) * f.float(FORMULA_POWER, 1, 0.25)
}

/// The level power softcap `level × 70 + 100` (`FUN_1404629d0`; `GameFormula[712]` `datafloat0`/`datafloat01`).
pub fn power_softcap(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.effective_level() as f32 * f.float(FORMULA_POWER_SOFTCAP, 0, 70.0) + f.float(FORMULA_POWER_SOFTCAP, 1, 100.0)
}

/// Which of the client's two PvP curves a multiplier uses: its helpers take 0 or 1 and read `GameFormula` 1146 or
/// 1147 (`FUN_140464600`, `FUN_140464750`, `FUN_140464930`). The spec calls curve 0 open-world and curve 1
/// instanced, but the Lua `...O` methods (`GetPvPDamageO`) pass 1 and the `...I` methods pass 0, so which is which
/// is **PROVISIONAL**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PvpCurve {
    Zero,
    One,
}

/// The PvP Offense (`defense = false`) or Defense rating fraction (`FUN_140464a80`: `GameFormula` 1238/1239 over
/// `prop[48]`/`prop[49]`, base 0).
pub fn pvp_rating(f: &Formulas, unit: &dyn CombatUnit, defense: bool) -> f32 {
    let (id, rating) = pvp_slots(defense);
    RatingCurve::from_formulas(f, id).fraction(unit.effective_level(), unit.prop(rating), 0.0)
}

/// The PvP ratings' state (`FUN_140464de0`); unlike the value it counts `prop[166]` / `prop[167]` as the base.
pub fn pvp_rating_dr_state(f: &Formulas, unit: &dyn CombatUnit, defense: bool) -> DrState {
    let (id, rating) = pvp_slots(defense);
    let base = unit.prop(if defense { prop::PVP_DEFENSE_BONUS } else { prop::PVP_OFFENSE_BONUS });
    RatingCurve::from_formulas(f, id).dr_state(unit.effective_level(), unit.prop(rating), base)
}

fn pvp_slots(defense: bool) -> (u32, u32) {
    if defense {
        (FORMULA_PVP_DEFENSE, prop::PVP_DEFENSE_RATING)
    } else {
        (FORMULA_PVP_OFFENSE, prop::PVP_OFFENSE_RATING)
    }
}

/// `(maximum, slope)` of the damage curves: `GameFormula[1148]` column 0/1 and `[1146]`/`[1147]` column 0.
fn pvp_damage_curve(f: &Formulas, curve: PvpCurve) -> (f32, f32) {
    match curve {
        PvpCurve::Zero => (f.float(FORMULA_PVP_MAX, 0, 1.0), f.float(FORMULA_PVP_0, 0, 0.35)),
        PvpCurve::One => (f.float(FORMULA_PVP_MAX, 1, 1.0), f.float(FORMULA_PVP_1, 0, 0.35)),
    }
}

/// Outgoing PvP damage multiplier: `(max - slope) + slope × offense + prop[166]` (`FUN_140464600`). With the
/// build's table: curve 0 0.75..1.10, curve 1 0.95..1.45.
pub fn pvp_damage_dealt(f: &Formulas, unit: &dyn CombatUnit, curve: PvpCurve) -> f32 {
    let (max, slope) = pvp_damage_curve(f, curve);
    let r = pvp_rating(f, unit, false);
    ((max - slope) + slope * r) + unit.prop(prop::PVP_OFFENSE_BONUS)
}

/// Outgoing PvP healing multiplier: `(max - slope) - (offset - offense) × slope + prop[166]` (`FUN_140464750`;
/// curve 0: max `[1148]` col 2, slope `[1146]` col 1, offset `[1146]` col 2; curve 1: `[1148]` col 3, `[1147]`
/// cols 1 and 2). With the build's table: curve 0 0.475..0.725, curve 1 0.85..1.00.
pub fn pvp_healing_dealt(f: &Formulas, unit: &dyn CombatUnit, curve: PvpCurve) -> f32 {
    let (max, slope, offset) = match curve {
        PvpCurve::Zero => (f.float(FORMULA_PVP_MAX, 2, 1.0), f.float(FORMULA_PVP_0, 1, 0.35), f.float(FORMULA_PVP_0, 2, 0.0)),
        PvpCurve::One => (f.float(FORMULA_PVP_MAX, 3, 1.0), f.float(FORMULA_PVP_1, 1, 0.35), f.float(FORMULA_PVP_1, 2, 0.0)),
    };
    let r = pvp_rating(f, unit, false);
    ((max - slope) - (offset - r) * slope) + unit.prop(prop::PVP_OFFENSE_BONUS)
}

/// PvP damage-taken multiplier: `(max - slope) - slope × defense - prop[167]` (`FUN_140464930`, the damage curves'
/// constants). With the build's table: curve 0 0.75..0.40, curve 1 0.95..0.45.
pub fn pvp_damage_taken(f: &Formulas, unit: &dyn CombatUnit, curve: PvpCurve) -> f32 {
    let (max, slope) = pvp_damage_curve(f, curve);
    let r = pvp_rating(f, unit, true);
    ((max - slope) - slope * r) - unit.prop(prop::PVP_DEFENSE_BONUS)
}

/// Whether Heroism is unlocked: base level (not the scaled level) 50 or more (`Unit:IsHeroismUnlocked`,
/// `0x14064eb20`: `unit + 0x38 > 49`).
pub fn is_heroism_unlocked(unit: &dyn CombatUnit) -> bool {
    unit.level() > 49
}
