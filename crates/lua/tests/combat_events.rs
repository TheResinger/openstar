//! The Apollo events the client fires for the combat messages (`crate::ui_event`, `crate::combat_log`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{EffectTiming, EffectTimings, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AnyMessage, CombatLog, CombatLogBody, CombatLogDamage, CombatLogHeal, CombatLogSpellHeader, CombatLogStealth,
    DamageDescription, RegisterWorldUnit, SpellCastResult, SpellEffectBody, SpellEffectInfo, SpellGo, SpellStart,
    SpellTargetInfo, UnitCombatState,
};
use openstar_lua::{CastResultRow, EventArg, LuaRuntime, UiEvent, Units};

const PLAYER: u32 = 1;
const MOB: u32 = 2;
const OTHER_MOB: u32 = 3;
const OTHER_PLAYER: u32 = 4;
const BOLT: u32 = 100;
const MEND: u32 = 200;
const BOLT_EFFECT: u32 = 1000;
const MEND_EFFECT: u32 = 2000;
const BOLT_NAME: u32 = 55;
const PLAYER_KIND: u32 = 20;
/// `Prerequisite.tbl` 903, an Esper's Spectral Form's.
const IN_COMBAT: u32 = 903;

fn store() -> Rc<Units> {
    let spells = SpellCasts::from_spells([
        (BOLT, SpellCast { name_text_id: BOLT_NAME, caster_prerequisite: IN_COMBAT, ..Default::default() }),
        (MEND, SpellCast::default()),
    ]);
    let timings = EffectTimings::from_effects([
        (BOLT_EFFECT, EffectTiming { effect_type: 8, ..Default::default() }),
        (MEND_EFFECT, EffectTiming { effect_type: 10, ..Default::default() }),
    ]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_spells(spells)
            .with_effect_timings(timings)
            .with_spell_texts(HashMap::from([(BOLT_NAME, "Bolt".to_string())]))
            .with_cast_results(HashMap::from([
                (2, CastResultRow { message_type: 49, text: "Moving".into() }),
                (20, CastResultRow { message_type: 49, text: "Out of range".into() }),
                (50, CastResultRow { message_type: 48, text: "Not enough Resources".into() }),
                (151, CastResultRow { message_type: 49, text: "Prerequisites not met".into() }),
                (177, CastResultRow { message_type: 48, text: "Not enough Resources".into() }),
            ]))
            .with_prerequisite_failure_texts(HashMap::from([(IN_COMBAT, "You must be in combat".into())]))
            // The player's class (0 here) names its eighth resource's alert and not its first.
            .with_resource_alerts(HashMap::from([(0, {
                let mut alerts: [String; 8] = Default::default();
                alerts[7] = "Dash is not ready".into();
                alerts
            })])),
    );
    for id in [PLAYER, MOB, OTHER_MOB, OTHER_PLAYER] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    for id in [PLAYER, OTHER_PLAYER] {
        units.update(id, |u| u.kind = PLAYER_KIND);
    }
    units.set_player(Some(PLAYER));
    units.drain_ui_events();
    units
}

fn log(body: CombatLogBody) -> AnyMessage {
    AnyMessage::CombatLog(CombatLog { body })
}

fn header(caster: u32, target: u32, result: u8) -> CombatLogSpellHeader {
    CombatLogSpellHeader { caster_unit_id: caster, target_unit_id: target, spell_id: BOLT, combat_result: result }
}

fn damage(caster: u32, target: u32, result: u8) -> CombatLogDamage {
    CombatLogDamage { damage: 120, overkill: 5, header: header(caster, target, result), ..Default::default() }
}

fn names(events: &[UiEvent]) -> Vec<&'static str> {
    events.iter().map(|e| e.name).collect()
}

fn table(e: &UiEvent) -> &EventArg {
    &e.args[0]
}

#[test]
fn combat_log_damage_keeps_the_header_only_between_creatures() {
    let units = store();
    units.apply(&log(CombatLogBody::Damage(damage(MOB, OTHER_MOB, 1))));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["CombatLogDamage"]);
    let t = table(&ev[0]);
    assert_eq!(t.get("eCombatResult"), Some(&EventArg::Int(1)));
    assert_eq!(t.get("splCallingSpell"), Some(&EventArg::Spell(BOLT)));
    assert_eq!(t.get("nDamageAmount"), Some(&EventArg::Int(120)));
    assert_eq!(t.get("nOverkill"), Some(&EventArg::Int(5)));
    assert_eq!(t.get("unitCaster"), Some(&EventArg::Unit(MOB)));

    // With a player involved the event keeps spell 0 and result 8 (FUN_1403c3190 case 3).
    units.apply(&log(CombatLogBody::Damage(damage(MOB, PLAYER, 1))));
    let ev = units.drain_ui_events();
    let t = table(&ev[0]);
    assert_eq!(t.get("eCombatResult"), Some(&EventArg::Int(8)));
    assert_eq!(t.get("splCallingSpell"), Some(&EventArg::Nil));
}

#[test]
fn combat_log_gates_follow_the_options_and_the_local_player() {
    let units = store();
    units.set_combat_log_filter(0x4);
    units.apply(&log(CombatLogBody::Damage(damage(MOB, PLAYER, 2))));
    assert!(units.drain_ui_events().is_empty(), "cmbtlog.disableDamage");
    // DamageShields has no gate.
    units.apply(&log(CombatLogBody::DamageShields(damage(MOB, PLAYER, 2))));
    assert_eq!(names(&units.drain_ui_events()), ["CombatLogDamageShields"]);
    units.set_combat_log_filter(0);

    // A kind without an option bit passes only for the local player's own unit.
    let stealth = |unit_id| log(CombatLogBody::Stealth(CombatLogStealth { unit_id, exiting: true }));
    units.apply(&stealth(OTHER_PLAYER));
    assert!(units.drain_ui_events().is_empty());
    units.apply(&stealth(PLAYER));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["CombatLogStealth"]);
    assert_eq!(table(&ev[0]).get("bExiting"), Some(&EventArg::Bool(true)));

    // No local player, no combat log.
    units.set_player(None);
    units.apply(&stealth(PLAYER));
    assert!(units.drain_ui_events().is_empty());
}

#[test]
fn multi_hits_and_heals_fire_their_floaters_for_the_player() {
    let units = store();
    units.apply(&log(CombatLogBody::MultiHit(damage(PLAYER, MOB, 2))));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["CombatLogMultiHit", "FloaterMultiHit"]);
    assert_eq!(table(&ev[0]).get("nOverKill"), Some(&EventArg::Int(5)), "kind 6 spells it nOverKill");
    assert_eq!(table(&ev[0]).get("eEffectType"), None);
    units.apply(&log(CombatLogBody::MultiHit(damage(MOB, OTHER_MOB, 2))));
    assert_eq!(names(&units.drain_ui_events()), ["CombatLogMultiHit"]);

    let heal = |result| CombatLogHeal {
        heal: 40,
        absorption: 7,
        header: header(PLAYER, PLAYER, result),
        ..Default::default()
    };
    units.apply(&log(CombatLogBody::Heal(heal(2))));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["CombatLogHeal"]);
    assert_eq!(table(&ev[0]).get("nAbsorption"), Some(&EventArg::Int(0)), "kind 12 drops the absorption");
    units.apply(&log(CombatLogBody::Heal(heal(0))));
    assert!(units.drain_ui_events().is_empty(), "result 0 (Avoid) is silent");
}

fn cast_hitting(casting_id: u32, spell4_id: u32, effect: u32, caster: u32, target: u32, result: u8) -> [AnyMessage; 2] {
    let d = DamageDescription {
        adjusted_damage: 300,
        shield_absorbed_amount: 20,
        absorbed_amount: 10,
        combat_result: result,
        damage_type: 3,
        ..Default::default()
    };
    [
        AnyMessage::SpellStart(SpellStart {
            casting_id,
            spell4_id,
            root_spell4_id: spell4_id,
            caster_unit_id: caster,
            target_unit_id: target,
            ..Default::default()
        }),
        AnyMessage::SpellGo(SpellGo {
            casting_id,
            targets: vec![SpellTargetInfo {
                unit_id: target,
                effects: vec![SpellEffectInfo {
                    spell4_effect_id: effect,
                    effect_instance_id: casting_id,
                    body: SpellEffectBody::Damage(d),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }),
    ]
}

#[test]
fn damage_and_healing_numbers_for_the_player() {
    let units = store();
    for m in cast_hitting(7, BOLT, BOLT_EFFECT, MOB, PLAYER, 1) {
        units.apply(&m);
    }
    let ev: Vec<_> = units.drain_ui_events().into_iter().filter(|e| e.name == "DamageOrHealingDone").collect();
    assert_eq!(ev.len(), 1);
    assert_eq!(
        ev[0].args,
        vec![
            EventArg::Unit(MOB),
            EventArg::Unit(PLAYER),
            EventArg::Int(3),
            EventArg::Int(300),
            EventArg::Int(20),
            EventArg::Int(10),
            EventArg::Bool(true),
            EventArg::Str("Bolt".into()),
        ]
    );
    // A heal effect (10) reports damage type 4.
    for m in cast_hitting(8, MEND, MEND_EFFECT, PLAYER, PLAYER, 2) {
        units.apply(&m);
    }
    let ev: Vec<_> = units.drain_ui_events().into_iter().filter(|e| e.name == "DamageOrHealingDone").collect();
    assert_eq!(ev[0].args[2], EventArg::Int(4));
    assert_eq!(ev[0].args[6], EventArg::Bool(false));
    // Not the player's fight, or avoided: no number.
    for m in cast_hitting(9, BOLT, BOLT_EFFECT, MOB, OTHER_MOB, 2).into_iter().chain(cast_hitting(
        10,
        BOLT,
        BOLT_EFFECT,
        MOB,
        PLAYER,
        0,
    )) {
        units.apply(&m);
    }
    assert!(units.drain_ui_events().iter().all(|e| e.name != "DamageOrHealingDone"));
}

/// FUN_140563dc0: a damage or heal effect makes its own combat-log entry, spell and result included.
#[test]
fn damage_and_heal_effects_write_the_combat_log() {
    let units = store();
    for m in cast_hitting(7, BOLT, BOLT_EFFECT, MOB, PLAYER, 1) {
        units.apply(&m);
    }
    let ev: Vec<_> = units.drain_ui_events().into_iter().filter(|e| e.name.starts_with("CombatLog")).collect();
    assert_eq!(names(&ev), ["CombatLogDamage"]);
    let t = table(&ev[0]);
    assert_eq!(t.get("unitCaster"), Some(&EventArg::Unit(MOB)));
    assert_eq!(t.get("unitTarget"), Some(&EventArg::Unit(PLAYER)));
    assert_eq!(t.get("eCombatResult"), Some(&EventArg::Int(1)));
    assert_eq!(t.get("splCallingSpell"), Some(&EventArg::Spell(BOLT)));
    assert_eq!(t.get("nDamageAmount"), Some(&EventArg::Int(300)));
    assert_eq!(t.get("nShield"), Some(&EventArg::Int(20)));
    assert_eq!(t.get("nAbsorption"), Some(&EventArg::Int(10)));
    assert_eq!(t.get("eEffectType"), Some(&EventArg::Int(8)));

    // A heal effect writes `CombatLogHeal`.
    for m in cast_hitting(8, MEND, MEND_EFFECT, PLAYER, PLAYER, 2) {
        units.apply(&m);
    }
    let ev: Vec<_> = units.drain_ui_events().into_iter().filter(|e| e.name.starts_with("CombatLog")).collect();
    assert_eq!(names(&ev), ["CombatLogHeal"]);
    assert_eq!(table(&ev[0]).get("nHealAmount"), Some(&EventArg::Int(300)));

    // Between two creatures, or avoided: nothing.
    for m in cast_hitting(9, BOLT, BOLT_EFFECT, MOB, OTHER_MOB, 2)
        .into_iter()
        .chain(cast_hitting(10, BOLT, BOLT_EFFECT, MOB, PLAYER, 0))
    {
        units.apply(&m);
    }
    assert!(units.drain_ui_events().iter().all(|e| !e.name.starts_with("CombatLog")));
}

#[test]
fn a_cost_the_caster_cannot_pay_is_told_in_the_class_s_words_where_it_has_them() {
    let units = store();
    let refuse = |reason| AnyMessage::SpellCastResult(SpellCastResult { client_cast_id: 1, spell4_id: BOLT, reason });
    let said = |reason| {
        units.apply(&refuse(reason));
        let ev = units.drain_ui_events();
        assert_eq!(names(&ev), ["SpellCastFailed"]);
        ev[0].args[4].clone()
    };
    assert_eq!(said(177), EventArg::Str("Dash is not ready".into()));
    assert_eq!(said(50), EventArg::Str("Not enough Resources".into()));
    // A prerequisite in its own words (real-client capture of 2026-12-26).
    assert_eq!(said(151), EventArg::Str("You must be in combat".into()));
}

#[test]
fn a_refused_cast_fires_spell_cast_failed_unless_the_reason_is_quiet() {
    let units = store();
    let refuse = |reason| AnyMessage::SpellCastResult(SpellCastResult { client_cast_id: 1, spell4_id: BOLT, reason });
    units.apply(&refuse(20));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["SpellCastFailed"]);
    assert_eq!(
        ev[0].args,
        vec![
            EventArg::Int(49),
            EventArg::Int(20),
            EventArg::Unit(PLAYER),
            EventArg::Unit(PLAYER),
            EventArg::Str("Out of range".into()),
            EventArg::Str("Bolt".into()),
        ]
    );
    units.apply(&refuse(2));
    assert!(units.drain_ui_events().is_empty(), "MovingToCast is quiet");
}

#[test]
fn entering_combat() {
    let units = store();
    units.apply(&AnyMessage::UnitCombatState(UnitCombatState { unit_id: PLAYER, in_combat: true }));
    let ev = units.drain_ui_events();
    assert_eq!(names(&ev), ["UnitEnteredCombat", "EnteredCombat"]);
    assert_eq!(ev[0].args, vec![EventArg::Unit(PLAYER), EventArg::Bool(true)]);
    units.apply(&AnyMessage::UnitCombatState(UnitCombatState { unit_id: MOB, in_combat: false }));
    assert_eq!(names(&units.drain_ui_events()), ["UnitEnteredCombat"]);
}

#[test]
fn lua_handlers_get_the_combat_log_table() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.lua()
        .load(
            r#"Got = {}
               function OnDamage(t) Got.amount = t.nDamageAmount; Got.target = t.unitTarget:IsValid() end
               function OnCombat(unit, b) Got.combat = b end
               Apollo.RegisterEventHandler("CombatLogDamage", "OnDamage")
               Apollo.RegisterEventHandler("UnitEnteredCombat", "OnCombat")"#,
        )
        .exec()
        .unwrap();
    units.apply(&log(CombatLogBody::Damage(damage(MOB, PLAYER, 2))));
    units.apply(&AnyMessage::UnitCombatState(UnitCombatState { unit_id: PLAYER, in_combat: true }));
    assert_eq!(rt.fire_unit_events(), 3);
    let got = |k: &str| rt.lua().load(format!("return Got.{k}")).eval::<mlua::Value>().unwrap();
    assert!(
        matches!(got("amount"), mlua::Value::Integer(120))
            || matches!(got("amount"), mlua::Value::Number(n) if n == 120.0)
    );
    assert!(matches!(got("target"), mlua::Value::Boolean(true)));
    assert!(matches!(got("combat"), mlua::Value::Boolean(true)));
}

#[test]
fn buff_events_wait_for_a_buff_window_unless_the_unit_is_in_the_group() {
    let spells = SpellCasts::from_spells([(BOLT, SpellCast::default())]);
    let timings =
        EffectTimings::from_effects([(BOLT_EFFECT, EffectTiming { duration_ms: 5000, ..Default::default() })]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_effect_timings(timings));
    for id in [PLAYER, MOB, OTHER_PLAYER] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units.set_player(Some(PLAYER));
    for id in [PLAYER, OTHER_PLAYER] {
        units.update(id, |u| u.group_id = 9);
    }
    let buff_on = |casting_id, target| {
        units.apply(&AnyMessage::SpellStart(SpellStart {
            casting_id,
            spell4_id: BOLT,
            root_spell4_id: BOLT,
            caster_unit_id: PLAYER,
            target_unit_id: target,
            ..Default::default()
        }));
        units.apply(&AnyMessage::SpellGo(SpellGo {
            casting_id,
            targets: vec![SpellTargetInfo {
                unit_id: target,
                stack_count: 1,
                effects: vec![SpellEffectInfo {
                    spell4_effect_id: BOLT_EFFECT,
                    effect_instance_id: casting_id,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }));
        units.drain_ui_events().into_iter().filter(|e| e.name == "BuffAdded").collect::<Vec<_>>()
    };
    let ev = buff_on(7, OTHER_PLAYER);
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].buff_window_unit, None, "a group member's buffs always fire");
    assert_eq!(ev[0].args[0], EventArg::Unit(OTHER_PLAYER));
    assert_eq!(ev[0].args[1].get("idBuff"), Some(&EventArg::Int(1)));
    let ev = buff_on(8, MOB);
    assert_eq!(ev[0].buff_window_unit, Some(MOB));

    // Fired through the runtime: without a window showing the mob, only the group member's event goes out.
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    for (casting_id, target) in [(9, MOB), (10, OTHER_PLAYER)] {
        units.apply(&AnyMessage::SpellStart(SpellStart {
            casting_id,
            spell4_id: BOLT,
            root_spell4_id: BOLT,
            caster_unit_id: MOB,
            target_unit_id: target,
            ..Default::default()
        }));
        units.apply(&AnyMessage::SpellGo(SpellGo {
            casting_id,
            targets: vec![SpellTargetInfo {
                unit_id: target,
                stack_count: 1,
                effects: vec![SpellEffectInfo {
                    spell4_effect_id: BOLT_EFFECT,
                    effect_instance_id: casting_id,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }));
    }
    assert_eq!(rt.fire_unit_events(), 1);
}
