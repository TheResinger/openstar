//! Combat formulas against the values `spec/rules/combat-formulas.md` works out for build 16042.
//!
//! The `GameFormula.tbl` rows below are copied from the build's table (checked with `tbldump`). The test at the end
//! reads the real tables when `WS_TBL_DIR` points at extracted `.tbl` files, and is skipped otherwise.

use openstar_rules::combat::{self, DamageType, DrState, PvpCurve, RatingCurve, Stat};
use openstar_rules::spell::{self, EffectDef};
use openstar_rules::unit::{kind, prop};
use openstar_rules::{CombatUnit, FormulaRow, Formulas, UnitProperties};

fn row(ints: [u32; 2], floats: [f32; 5]) -> FormulaRow {
    FormulaRow { ints: [ints[0], ints[1], 0, 0, 0], floats }
}

/// The build's rows the tests use.
fn formulas() -> Formulas {
    Formulas::from_rows([
        (712, row([0, 0], [70.0, 100.0, 1.0, 1.0, 0.0])),
        (1146, row([0, 0], [0.35, 0.25, 0.1, 0.0, 0.0])),
        (1147, row([0, 0], [0.5, 0.15, 0.0, 0.0, 0.0])),
        (1148, row([0, 0], [1.1, 1.45, 0.75, 1.0, 0.0])),
        (1230, row([0, 100], [50.0, 0.003, 30.0, 5000.0, 0.0])),
        (1234, row([0, 75], [50.0, 0.008, 0.0, 7250.0, 0.0])),
        (1238, row([0, 100], [1.0, 0.8, 100.0, 500.0, 0.0])),
        (1239, row([0, 100], [1.0, 0.8, 100.0, 500.0, 0.0])),
        (1244, row([100, 600], [50.0, 0.0028, 130.0, 5000.0, 0.05])),
        (1266, row([0, 0], [0.25, 0.25, 0.0, 0.0, 0.0])),
        (1274, row([0, 40], [50.0, 0.005, 25.0, 3500.0, 0.0])),
        (2380, row([0, 75], [50.0, 0.01, 0.0, 5000.0, 0.0])),
    ])
}

struct Unit {
    props: UnitProperties,
    level: u32,
    kind: u32,
}

impl Unit {
    fn new(level: u32, kind: u32) -> Unit {
        let mut props = UnitProperties::zeroed();
        // DamageDealtMultiplier defaults (`UnitProperty2.defaultValue` 1.0 for 140..143).
        for id in 140..144 {
            props.set(id, 1.0);
        }
        Unit { props, level, kind }
    }
    fn with(mut self, id: u32, v: f32) -> Unit {
        self.props.set(id, v);
        self
    }
}

impl CombatUnit for Unit {
    fn prop(&self, id: u32) -> f32 {
        self.props.get(id)
    }
    fn level(&self) -> u32 {
        self.level
    }
    fn unit_kind(&self) -> u32 {
        self.kind
    }
}

fn close(a: f32, b: f32, eps: f32) {
    assert!((a - b).abs() <= eps, "{a} != {b} (±{eps})");
}

#[test]
fn rating_curve_matches_spec_table() {
    let f = formulas();
    // §2: Strikethrough 3% / 15% at 1000 / 5000 rating, level 50 (linear: soft cap at 10,000).
    let st = RatingCurve::from_formulas(&f, 1230);
    close(st.fraction(50, 1000.0, 0.0), 0.03, 1e-6);
    close(st.fraction(50, 5000.0, 0.0), 0.15, 1e-6);
    // Mitigation: the cosine falloff starts at the first point; 7.86% / 32.06%.
    let mit = RatingCurve::from_formulas(&f, 1234);
    close(mit.fraction(50, 1000.0, 0.0), 0.0786, 5e-5);
    close(mit.fraction(50, 5000.0, 0.0), 0.3206, 5e-5);
    // Toughness: 9.66% / 35.36%.
    let tough = RatingCurve::from_formulas(&f, 2380);
    close(tough.fraction(50, 1000.0, 0.0), 0.0966, 5e-5);
    close(tough.fraction(50, 5000.0, 0.0), 0.3536, 5e-5);
    // Vigor's floor is 100%: 102.8% / 114%.
    let vigor = RatingCurve::from_formulas(&f, 1244);
    close(vigor.fraction(50, 1000.0, 0.0), 1.028, 1e-5);
    close(vigor.fraction(50, 5000.0, 0.0), 1.14, 1e-5);
    // The hard cap holds however much rating there is (mitigation caps at 75%).
    close(mit.fraction(50, 1.0e9, 0.7), 0.75, 1e-6);
    // Per-point value scales with level: half the level, twice the slope.
    close(st.fraction(25, 1000.0, 0.0), 0.06, 1e-6);
}

#[test]
fn stats_read_rating_and_base_slots() {
    let f = formulas();
    let u = Unit::new(50, kind::PLAYER).with(prop::VIGOR_RATING, 1000.0);
    close(Stat::Vigor.fraction(&f, &u), 1.028, 1e-5);
    let u = Unit::new(50, kind::PLAYER).with(prop::STRIKETHROUGH_RATING, 1000.0).with(prop::BASE_STRIKETHROUGH, 0.05);
    close(Stat::Strikethrough.fraction(&f, &u), 0.08, 1e-6);
    let u = Unit::new(50, kind::PLAYER).with(prop::ARMOR, 600.0).with(prop::RESIST_MAGIC, 400.0);
    close(combat::mitigation(&f, &u, DamageType::Magic), 0.0786, 5e-5);
    close(combat::mitigation(&f, &u, DamageType::Physical), combat::mitigation(&f, &Unit::new(50, 0).with(prop::ARMOR, 600.0), DamageType::Physical), 0.0);
}

#[test]
fn power_and_softcap() {
    let f = formulas();
    let u = Unit::new(50, kind::NON_PLAYER).with(prop::ASSAULT_RATING, 4000.0).with(prop::SUPPORT_RATING, 800.0);
    close(combat::assault_power(&f, &u), 1000.0, 0.0);
    close(combat::support_power(&f, &u), 200.0, 0.0);
    // §3.2: 50 × 70 + 100.
    close(combat::power_softcap(&f, &u), 3600.0, 0.0);
}

#[test]
fn pvp_multipliers_span_the_spec_ranges() {
    let f = formulas();
    let none = Unit::new(50, kind::PLAYER);
    close(combat::pvp_damage_dealt(&f, &none, PvpCurve::Zero), 0.75, 1e-6);
    close(combat::pvp_damage_dealt(&f, &none, PvpCurve::One), 0.95, 1e-6);
    close(combat::pvp_healing_dealt(&f, &none, PvpCurve::Zero), 0.475, 1e-6);
    close(combat::pvp_healing_dealt(&f, &none, PvpCurve::One), 0.85, 1e-6);
    close(combat::pvp_damage_taken(&f, &none, PvpCurve::Zero), 0.75, 1e-6);
    close(combat::pvp_damage_taken(&f, &none, PvpCurve::One), 0.95, 1e-6);

    // 1000 rating at level 50: 16% (§2).
    let rated = Unit::new(50, kind::PLAYER).with(prop::PVP_OFFENSE_RATING, 1000.0).with(prop::PVP_DEFENSE_RATING, 1000.0);
    close(combat::pvp_rating(&f, &rated, false), 0.16, 1e-6);
    close(combat::pvp_damage_dealt(&f, &rated, PvpCurve::Zero), 0.75 + 0.35 * 0.16, 1e-6);
    close(combat::pvp_healing_dealt(&f, &rated, PvpCurve::One), 0.85 + 0.15 * 0.16, 1e-6);
    close(combat::pvp_damage_taken(&f, &rated, PvpCurve::One), 0.95 - 0.5 * 0.16, 1e-6);

    // Full rating reaches the maxima.
    let maxed = Unit::new(50, kind::PLAYER).with(prop::PVP_OFFENSE_RATING, 1.0e9).with(prop::PVP_DEFENSE_RATING, 1.0e9);
    close(combat::pvp_damage_dealt(&f, &maxed, PvpCurve::One), 1.45, 1e-6);
    close(combat::pvp_healing_dealt(&f, &maxed, PvpCurve::Zero), 0.725, 1e-6);
    close(combat::pvp_damage_taken(&f, &maxed, PvpCurve::Zero), 0.40, 1e-6);
}

#[test]
fn dr_state_counts_the_base_in_its_threshold() {
    let f = formulas();
    let st = RatingCurve::from_formulas(&f, 1230);
    // Soft cap at 30%: 10,000 rating with no base.
    assert_eq!(st.dr_state(50, 9999.0, 0.0), DrState::Linear);
    assert_eq!(st.dr_state(50, 10000.0, 0.0), DrState::SoftCap);
    // A 5% base moves the threshold down by 5% worth of rating (to 8,333.3), though the value's does not move.
    assert_eq!(st.dr_state(50, 8400.0, 0.05), DrState::SoftCap);
    // Mitigation's soft cap is 0: any rating is past it, and the falloff passes the 75% cap eventually.
    let mit = RatingCurve::from_formulas(&f, 1234);
    assert_eq!(mit.dr_state(50, 1.0, 0.0), DrState::SoftCap);
    assert_eq!(mit.dr_state(50, 1.0e7, 0.0), DrState::HardCap);
    // A curve whose cap sits under its soft cap reports HardCap from the soft cap on.
    let low = RatingCurve { hard_cap: 20, ..st };
    assert_eq!(low.dr_state(50, 10000.0, 0.0), DrState::HardCap);
}

#[test]
fn intensity_and_strikethrough_special_cases() {
    let f = formulas();
    let nothing = Unit::new(50, kind::PLAYER);
    // No rating and no base: Intensity is 0 (not the curve's 0 + base).
    assert_eq!(Stat::Intensity.fraction(&f, &nothing), 0.0);
    assert_eq!(Stat::Intensity.dr_state(&f, &nothing), DrState::Linear);
    // Strikethrough never goes negative.
    let neg = Unit::new(50, kind::PLAYER).with(prop::BASE_STRIKETHROUGH, -0.5);
    assert_eq!(Stat::Strikethrough.fraction(&f, &neg), 0.0);
}

#[test]
fn cc_duration_modifier() {
    let f = formulas();
    // prop[165] 1.0 and 1000 rating at level 50: 0.005% per point → 5% off.
    let u = Unit::new(50, kind::PLAYER).with(prop::CC_DURATION_MODIFIER, 1.0).with(prop::CC_RESILIENCE_RATING, 1000.0);
    close(combat::cc_duration_modifier(&f, &u), 0.95, 1e-6);
    assert_eq!(combat::cc_duration_dr_state(&f, &u), DrState::Linear);
    // The rating's percentage caps at 40: never below 0.60 from rating alone.
    let max = Unit::new(50, kind::PLAYER).with(prop::CC_DURATION_MODIFIER, 1.0).with(prop::CC_RESILIENCE_RATING, 1.0e9);
    close(combat::cc_duration_modifier(&f, &max), 0.60, 1e-6);
    assert_eq!(combat::cc_duration_dr_state(&f, &max), DrState::HardCap);
    // Clamped to 0..=2.
    let big = Unit::new(50, kind::PLAYER).with(prop::CC_DURATION_MODIFIER, 5.0);
    close(combat::cc_duration_modifier(&f, &big), 2.0, 0.0);
}

#[test]
fn focus_regen_scales_by_pool_and_tick() {
    let f = Formulas::from_rows([
        (88, row([500, 0], [0.0; 5])),
        (1237, row([0, 100], [50.0, 0.0002, 1.5, 2000.0, 0.0])),
    ]);
    // No rating, base 1% of the pool per second: 1000 focus → 0.5 s × 10 = 5 per tick.
    let u = Unit::new(50, kind::PLAYER).with(prop::MAX_FOCUS, 1000.0).with(prop::BASE_FOCUS_RECOVERY, 0.01);
    close(combat::focus_regen(&f, &u), 5.0, 1e-5);
}

/// Thunder Call's damage row (`Spell4Effects` 87203, spell 39633): Damage, magic, scalar 1.0, `4.0 × Assault Power`.
fn thunder_call() -> EffectDef {
    EffectDef {
        id: 87203,
        spell_id: 39633,
        effect_type: spell::effect::DAMAGE,
        damage_type: 3,
        data_bits: [1.0f32.to_bits(), 0, 0, 0],
        parameter_types: [spell::parameter::ASSAULT_POWER, 0, 0, 0],
        parameter_values: [4.0, 0.0, 0.0, 0.0],
    }
}

#[test]
fn creature_tooltip_is_softcapped() {
    let f = formulas();
    // §3.2: a creature with 4,605.49 Assault Power. X = 18,422 > S = 3,600 × 4 = 14,400 → 17,909.
    let boss = Unit::new(50, kind::NON_PLAYER).with(prop::ASSAULT_RATING, 4605.49 * 4.0);
    assert_eq!(spell::group_a(&f, Some(&boss), &thunder_call()), 18422);
    let v = spell::tooltip_magnitude(&f, Some(&boss), None, 0.0, &thunder_call());
    close(v, 17909.6, 1.0);
}

#[test]
fn player_tooltip_is_not_softcapped_but_wraps_at_16_bits() {
    let f = formulas();
    let player = Unit::new(50, kind::PLAYER).with(prop::ASSAULT_RATING, 4605.49 * 4.0);
    close(spell::tooltip_magnitude(&f, Some(&player), None, 0.0, &thunder_call()), 18422.0, 0.0);

    // §4.2: Torrent's `5.0 Magic + 5.0 AP` = 46,055 shows as 46,055 − 65,536 on the client.
    let torrent = EffectDef {
        parameter_types: [spell::parameter::MOXIE, spell::parameter::ASSAULT_POWER, 0, 0],
        parameter_values: [5.0, 5.0, 0.0, 0.0],
        ..thunder_call()
    };
    let caster = Unit::new(50, kind::PLAYER).with(prop::MAGIC, 4605.49).with(prop::ASSAULT_RATING, 4605.49 * 4.0);
    assert_eq!(spell::group_a(&f, Some(&caster), &torrent), 46055);
    close(spell::tooltip_magnitude(&f, Some(&caster), None, 0.0, &torrent), (46055 - 65536) as f32, 0.0);
}

#[test]
fn damage_multiplier_and_group_b() {
    let f = formulas();
    // A heal of 10 per level plus a flat 100, scaled by 2.0, at level 20, with a 1.5 Spell DamageDealtMultiplier.
    let heal = EffectDef {
        effect_type: spell::effect::HEAL,
        damage_type: 0,
        data_bits: [2.0f32.to_bits(), 100, 0, 0],
        parameter_types: [spell::parameter::PER_LEVEL, 0, 0, 0],
        parameter_values: [10.0, 0.0, 0.0, 0.0],
        ..EffectDef::default()
    };
    let p = Unit::new(20, kind::PLAYER).with(prop::DAMAGE_DEALT_MULTIPLIER_SPELL, 1.5);
    close(spell::tooltip_magnitude(&f, Some(&p), None, 0.0, &heal), 1.5 * (100.0 + 200.0) * 2.0, 0.0);
    // Heals floor the multiplier at 1; damage floors it at 0.
    let weak = Unit::new(20, kind::PLAYER).with(prop::DAMAGE_DEALT_MULTIPLIER_SPELL, 0.5);
    close(spell::tooltip_magnitude(&f, Some(&weak), None, 0.0, &heal), 600.0, 0.0);
    let dmg = EffectDef { effect_type: spell::effect::DAMAGE, ..heal };
    close(spell::tooltip_magnitude(&f, Some(&weak), None, 0.0, &dmg), 300.0, 0.0);
    // No caster: multiplier 1 and no Group A or caster-side Group B.
    close(spell::tooltip_magnitude(&f, None, None, 0.0, &heal), 200.0, 0.0);
}

/// Real tables: the build's `GameFormula` rows equal the ones above, and Thunder Call's row evaluates as §3.2 says.
#[test]
fn real_tables() {
    let Ok(dir) = std::env::var("WS_TBL_DIR") else { return };
    let dir = std::path::Path::new(&dir);
    let Ok(gf) = openstar_tables::format::Tbl::open(dir.join("GameFormula.tbl")) else { return };
    let real = Formulas::from_tbl(&gf).expect("GameFormula columns");
    let ours = formulas();
    for id in [712, 1146, 1147, 1148, 1230, 1234, 1238, 1239, 1244, 1266, 2380] {
        let (a, b) = (real.row(id).expect("row"), ours.row(id).unwrap());
        assert_eq!(&a.ints[..2], &b.ints[..2], "GameFormula {id} ints");
        assert_eq!(a.floats, b.floats, "GameFormula {id} floats");
    }
    let Ok(fx) = openstar_tables::format::Tbl::open(dir.join("Spell4Effects.tbl")) else { return };
    let effects = EffectDef::all_from_tbl(&fx).expect("Spell4Effects columns");
    let row = effects.iter().find(|e| e.id == 87203).expect("row 87203");
    assert_eq!(*row, thunder_call());
}
