//! The `Game.Spell` getters the spell tooltip reads (`ToolTips.lua` `GenerateSpellTooltipForm`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::cast::method;
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::{LuaRuntime, LuaSpell, LuaUnit, Units};

const BOLT: u32 = 100;
const CHARGE: u32 = 200;
const STAGE: u32 = 201;
const BEAM: u32 = 300;
const CAST_INFO: u32 = 9001;

fn runtime() -> LuaRuntime {
    let mut spells = SpellCasts::from_spells([
        (
            BOLT,
            SpellCast {
                cast_method: method::NORMAL,
                cast_time_ms: 1500,
                tooltip_cast_time_ms: 2500,
                cast_info_text_id: CAST_INFO,
                min_range: 2.0,
                max_range: 25.0,
                innate_costs: [(15, 100), (0, 5)],
                innate_requirements: [(3, 0, 1), (4, 30, 2)],
                target_type: 1,
                property_flags: 0x200 | 0x8000_0000,
                ui_flags: 0x800,
                charges: [3, 10_000, 1],
                ..Default::default()
            },
        ),
        (CHARGE, SpellCast { cast_method: method::CHARGE_RELEASE, threshold_time_ms: 999, ..Default::default() }),
        (STAGE, SpellCast { property_flags: 0x400_0000, target_type: 7, ..Default::default() }),
        (
            BEAM,
            SpellCast {
                cast_method: method::CHANNELED,
                channel_initial_delay_ms: 250,
                channel_max_time_ms: 3000,
                channel_pulse_time_ms: 500,
                ..Default::default()
            },
        ),
    ]);
    spells.set_thresholds(CHARGE, vec![(STAGE, 400), (BOLT, 600)]);
    spells.add_spell_level(5, BOLT, 12);
    spells.set_service_token_cost(BOLT, 40);
    let texts = HashMap::from([(CAST_INFO, "Instant".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_spell_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.update(7, |u| u.class_id = 5);
    units.set_player(Some(7));
    for (name, id) in [("bolt", BOLT), ("charge", CHARGE), ("beam", BEAM), ("unknown", 1)] {
        rt.lua().globals().set(name, LuaSpell(id)).unwrap();
    }
    rt.lua().globals().set("me", LuaUnit(7)).unwrap();
    rt
}

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    rt.eval("t", &format!("return {expr}")).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn times_ranges_and_texts() {
    let rt = runtime();
    assert_eq!(
        ask(&rt, "bolt:GetCastTime(), bolt:GetCastTimeOverride(), bolt:GetMinimumRange(), bolt:GetMaximumRange()"),
        "Number(1.5) Number(2.5) Integer(2) Integer(25)"
    );
    assert_eq!(ask(&rt, "bolt:GetCastInfoString(), bolt:GetCostInfoString()"), r#"String("Instant") String("")"#);
    // An unknown spell answers 0 for the numbers and the strings, nil for the tables.
    assert_eq!(
        ask(&rt, "unknown:GetCastTime(), unknown:GetCastInfoString(), unknown:GetTooltips(), unknown:IsSelfSpell()"),
        "Integer(0) Integer(0) Nil Boolean(false)"
    );
    // ChargeRelease sums its thresholds and reads the first threshold spell's flags.
    assert_eq!(
        ask(&rt, "charge:GetThresholdTime(), charge:IsFreeformTarget(), charge:IsSelfSpell(), bolt:GetThresholdTime()"),
        "Integer(1) Boolean(true) Boolean(true) Integer(0)"
    );
    assert_eq!(ask(&rt, "bolt:GetTooltips().strLASTooltip"), r#"String("")"#);
}

#[test]
fn costs_channels_and_flags() {
    let rt = runtime();
    // The type-0 cost is skipped.
    assert_eq!(ask(&rt, "#bolt:GetCasterInnateCosts(), bolt:GetCasterInnateCosts()[1].eVital"), "Integer(1) Integer(15)");
    assert_eq!(
        ask(&rt, "#bolt:GetCasterInnateRequirements(), bolt:GetCasterInnateRequirements()[1].nValue"),
        "Integer(1) Integer(30)"
    );
    assert_eq!(ask(&rt, "bolt:GetChannelData(), beam:GetChannelData().fMaxTime"), "Nil Integer(3)");
    assert_eq!(
        ask(&rt, "bolt:IsMovingInterrupted(), bolt:ShouldHideCooldownInTooltip(), bolt:IsSelfSpell(), beam:IsMovingInterrupted()"),
        "Boolean(true) Boolean(true) Boolean(false) Boolean(false)"
    );
    assert_eq!(ask(&rt, "bolt:GetRequiredLevel(), beam:GetRequiredLevel()"), "Integer(12) Nil");
    assert_eq!(ask(&rt, "bolt:GetSpellServiceTokenCost():GetAmount(), beam:GetSpellServiceTokenCost()"), "Integer(40) Nil");
    assert_eq!(
        ask(&rt, "bolt:GetAbilityCharges().nChargesMax, bolt:GetAbilityCharges().nRechargeCount, beam:GetAbilityCharges()"),
        "Integer(3) Integer(1) Nil"
    );
}
