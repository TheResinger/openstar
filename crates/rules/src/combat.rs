//! Rating curves, secondary stats, Assault/Support Power, the power softcap and the PvP multipliers
//! (`spec/rules/combat-formulas.md` §1–3, §5).
//!
//! Every function mirrors a client function named in its doc comment; their decompilations were checked against the
//! spec (WildStar64.exe build 16042). Math is `f32` as in the client.

use crate::formula::Formulas;
use crate::unit::{prop, CombatUnit};

/// A rating curve: the `GameFormula.tbl` columns `FUN_140453b60` takes (§1.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RatingCurve {
    /// `dataint0`: the percentage at zero rating.
    pub min_pct: u32,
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

impl RatingCurve {
    /// Row `id`'s curve. Missing rows fall back as the stat helpers do (`FUN_140463700`, `FUN_140464240`,
    /// `FUN_1404611b0`, `FUN_140464a80`): every float 0.5, both ints 1.
    pub fn from_formulas(f: &Formulas, id: u32) -> RatingCurve {
        RatingCurve {
            min_pct: f.int(id, 0, 1),
            hard_cap: f.int(id, 1, 1),
            ref_level: f.float(id, 0, 0.5),
            per_point: f.float(id, 1, 0.5),
            soft_cap: f.float(id, 2, 0.5),
            dr_scale: f.float(id, 3, 0.5),
        }
    }

    /// The fraction `rating` points plus `base` give at `level` (`FUN_140453b60`). Linear below the soft cap, then
    /// each further point is worth `cos(Δ / (Δ + dr_scale) · π/2)` of a point; the sum with `base` is capped at
    /// `hard_cap` percent.
    pub fn fraction(&self, level: u32, rating: f32, base: f32) -> f32 {
        let per_point = (self.ref_level / level as f32) * self.per_point;
        let soft_rating = (self.soft_cap - self.min_pct as f32) / per_point;
        let pct = if soft_rating <= rating {
            let over = rating - soft_rating;
            let falloff = ((over / (over + self.dr_scale)) * std::f32::consts::PI * 0.5).cos();
            falloff * over * per_point + self.soft_cap
        } else {
            per_point * rating + self.min_pct as f32
        };
        let total = pct * 0.01 + base;
        let cap = self.hard_cap as f32 * 0.01;
        if total <= cap {
            total
        } else {
            cap
        }
    }
}

/// The rating-converted stats, with their `GameFormula.tbl` row and `UnitProperty2` rating/base slots (§2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
    Strikethrough,
    CritChance,
    CritSeverity,
    Lifesteal,
    DeflectChance,
    DeflectCritChance,
    FocusRecovery,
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
    pub const ALL: [Stat; 20] = [
        Stat::Strikethrough,
        Stat::CritChance,
        Stat::CritSeverity,
        Stat::Lifesteal,
        Stat::DeflectChance,
        Stat::DeflectCritChance,
        Stat::FocusRecovery,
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

    /// `(GameFormula id, rating property, base property)`, from the spec's §2 table (the client helper that reads
    /// each is listed there; `FUN_140463700` Crit Chance and `FUN_1404611b0` Vigor were checked).
    pub fn slots(self) -> (u32, u32, u32) {
        use prop::*;
        match self {
            Stat::Strikethrough => (1230, STRIKETHROUGH_RATING, BASE_STRIKETHROUGH),
            Stat::CritChance => (1231, CRIT_RATING, BASE_CRIT),
            Stat::CritSeverity => (1232, CRIT_SEVERITY_RATING, CRIT_SEVERITY_MULTIPLIER),
            Stat::Lifesteal => (1233, LIFESTEAL_RATING, BASE_LIFESTEAL),
            Stat::DeflectChance => (1235, DEFLECT_RATING, BASE_DEFLECT),
            Stat::DeflectCritChance => (1236, DEFLECT_CRIT_RATING, BASE_DEFLECT_CRIT),
            Stat::FocusRecovery => (1237, FOCUS_RECOVERY_RATING, BASE_FOCUS_RECOVERY),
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

    /// The unit's value of this stat as a fraction (Crit Severity 1.5 = 150%; Vigor 1.0 = no bonus).
    pub fn fraction(self, f: &Formulas, unit: &dyn CombatUnit) -> f32 {
        let (id, rating, base) = self.slots();
        RatingCurve::from_formulas(f, id).fraction(unit.effective_level(), unit.prop(rating), unit.prop(base))
    }
}

/// `GameFormula` row of the Armor/Resist mitigation curve.
pub const FORMULA_MITIGATION: u32 = 1234;
/// `GameFormula` row of the CC Resilience curve.
pub const FORMULA_CC_RESILIENCE: u32 = 1274;
/// `GameFormula` rows of the PvP Offense and Defense curves.
pub const FORMULA_PVP_OFFENSE: u32 = 1238;
pub const FORMULA_PVP_DEFENSE: u32 = 1239;
/// `GameFormula` row of the Assault/Support Power conversion.
pub const FORMULA_POWER: u32 = 1266;
/// `GameFormula` row of the level power softcap.
pub const FORMULA_POWER_SOFTCAP: u32 = 712;
/// `GameFormula` rows of the PvP multipliers: open-world slopes, instanced slopes, maxima.
pub const FORMULA_PVP_WORLD: u32 = 1146;
pub const FORMULA_PVP_INSTANCED: u32 = 1147;
pub const FORMULA_PVP_MAX: u32 = 1148;

/// The damage types `Spell4Effects.damageType` names (`DamageDealtMultiplier` order, §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DamageType {
    Spell = 0,
    Physical = 1,
    Tech = 2,
    Magic = 3,
}

/// Mitigation against `damage_type` as a fraction, never negative (`FUN_140464240` over `GameFormula` 1234; the
/// callers pass rating and base). The slot sums, Armor + the type's Resist and the shared + the type's base, are
/// the spec's §2 table (Physical: 42 + 26, 103 + 144; Tech: + 27, 145; Magic: + 28, 146); the callers that sum
/// them were not re-checked. Spell damage has no Resist slot in that table: **PROVISIONAL** Armor alone.
pub fn mitigation(f: &Formulas, unit: &dyn CombatUnit, damage_type: DamageType) -> f32 {
    let (resist, base) = match damage_type {
        DamageType::Physical => (Some(prop::RESIST_PHYSICAL), Some(prop::BASE_MITIGATION_PHYSICAL)),
        DamageType::Tech => (Some(prop::RESIST_TECH), Some(prop::BASE_MITIGATION_TECH)),
        DamageType::Magic => (Some(prop::RESIST_MAGIC), Some(prop::BASE_MITIGATION_MAGIC)),
        DamageType::Spell => (None, None),
    };
    let rating = unit.prop(prop::ARMOR) + resist.map_or(0.0, |p| unit.prop(p));
    let base = unit.prop(prop::BASE_MITIGATION) + base.map_or(0.0, |p| unit.prop(p));
    let v = RatingCurve::from_formulas(f, FORMULA_MITIGATION).fraction(unit.effective_level(), rating, base);
    if 0.0 <= v {
        v
    } else {
        0.0
    }
}

/// CC Resilience as a fraction (`FUN_140466000` over `GameFormula` 1274, rating `prop[64]`). The decompilation of
/// that helper loses its return value; the spec (§2 notes) gives the base as `1 - prop[165]`
/// (`CCDurationModifier`). **PROVISIONAL** until the return path is read from the disassembly.
pub fn cc_resilience(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    let base = 1.0 - unit.prop(prop::CC_DURATION_MODIFIER);
    RatingCurve::from_formulas(f, FORMULA_CC_RESILIENCE).fraction(
        unit.effective_level(),
        unit.prop(prop::CC_RESILIENCE_RATING),
        base,
    )
}

/// Assault Power: `prop[35] × GameFormula[1266].datafloat0` (`FUN_140462930`; 0.25 without the row).
pub fn assault_power(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.prop(prop::ASSAULT_RATING) * f.float(FORMULA_POWER, 0, 0.25)
}

/// Support Power: `prop[36] × GameFormula[1266].datafloat01` (`FUN_140462980`; spec §3.1).
pub fn support_power(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.prop(prop::SUPPORT_RATING) * f.float(FORMULA_POWER, 1, 0.25)
}

/// The level power softcap `level × 70 + 100` (`FUN_1404629d0`, `Unit:GetPlayerPowerSoftcap`; `GameFormula[712]`
/// `datafloat0`/`datafloat01`).
pub fn power_softcap(f: &Formulas, unit: &dyn CombatUnit) -> f32 {
    unit.effective_level() as f32 * f.float(FORMULA_POWER_SOFTCAP, 0, 70.0) + f.float(FORMULA_POWER_SOFTCAP, 1, 100.0)
}

/// Whether a PvP multiplier is for instanced PvP (battleground, arena, warplot) or the open world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PvpMode {
    World,
    Instanced,
}

/// The PvP Offense (`defense = false`) or Defense rating fraction (`FUN_140464a80`: `GameFormula` 1238/1239 over
/// `prop[48]`/`prop[49]`, base 0).
pub fn pvp_rating(f: &Formulas, unit: &dyn CombatUnit, defense: bool) -> f32 {
    let (id, rating) = if defense {
        (FORMULA_PVP_DEFENSE, prop::PVP_DEFENSE_RATING)
    } else {
        (FORMULA_PVP_OFFENSE, prop::PVP_OFFENSE_RATING)
    };
    RatingCurve::from_formulas(f, id).fraction(unit.effective_level(), unit.prop(rating), 0.0)
}

/// `(maximum, slope)` of the damage curves: `GameFormula[1148]` column 0/1 and `[1146]`/`[1147]` column 0.
fn pvp_damage_curve(f: &Formulas, mode: PvpMode) -> (f32, f32) {
    match mode {
        PvpMode::World => (f.float(FORMULA_PVP_MAX, 0, 1.0), f.float(FORMULA_PVP_WORLD, 0, 0.35)),
        PvpMode::Instanced => (f.float(FORMULA_PVP_MAX, 1, 1.0), f.float(FORMULA_PVP_INSTANCED, 0, 0.35)),
    }
}

/// Outgoing PvP damage multiplier: `(max - slope) + slope × offense + prop[166]` (`FUN_140464600`). With the
/// build's table: world 0.75..1.10, instanced 0.95..1.45.
pub fn pvp_damage_dealt(f: &Formulas, unit: &dyn CombatUnit, mode: PvpMode) -> f32 {
    let (max, slope) = pvp_damage_curve(f, mode);
    let r = pvp_rating(f, unit, false);
    ((max - slope) + slope * r) + unit.prop(prop::PVP_OFFENSE_BONUS)
}

/// Outgoing PvP healing multiplier: `(max - slope) - (offset - offense) × slope + prop[166]` (`FUN_140464750`;
/// world: max `[1148]` col 2, slope `[1146]` col 1, offset `[1146]` col 2; instanced: `[1148]` col 3, `[1147]`
/// cols 1 and 2). With the build's table: world 0.475..0.725, instanced 0.85..1.00.
pub fn pvp_healing_dealt(f: &Formulas, unit: &dyn CombatUnit, mode: PvpMode) -> f32 {
    let (max, slope, offset) = match mode {
        PvpMode::World => (
            f.float(FORMULA_PVP_MAX, 2, 1.0),
            f.float(FORMULA_PVP_WORLD, 1, 0.35),
            f.float(FORMULA_PVP_WORLD, 2, 0.0),
        ),
        PvpMode::Instanced => (
            f.float(FORMULA_PVP_MAX, 3, 1.0),
            f.float(FORMULA_PVP_INSTANCED, 1, 0.35),
            f.float(FORMULA_PVP_INSTANCED, 2, 0.0),
        ),
    };
    let r = pvp_rating(f, unit, false);
    ((max - slope) - (offset - r) * slope) + unit.prop(prop::PVP_OFFENSE_BONUS)
}

/// PvP damage-taken multiplier: `(max - slope) - slope × defense - prop[167]` (`FUN_140464930`, the damage
/// curve's constants). With the build's table: world 0.75..0.40, instanced 0.95..0.45.
pub fn pvp_damage_taken(f: &Formulas, unit: &dyn CombatUnit, mode: PvpMode) -> f32 {
    let (max, slope) = pvp_damage_curve(f, mode);
    let r = pvp_rating(f, unit, true);
    ((max - slope) - slope * r) - unit.prop(prop::PVP_DEFENSE_BONUS)
}

/// Whether the character sheet shows PvP stats: base level 50 or more (`Unit:ShouldDisplayPvPStats`,
/// `FUN_14064eb20`: `unit + 0x38 > 49`; spec §5).
pub fn should_display_pvp_stats(unit: &dyn CombatUnit) -> bool {
    unit.level() > 49
}
