//! Spell messages applied to the unit store: the cast bar, target nodes, damage events and the Lua cast getters.

use std::rc::Rc;

use openstar_lua::openstar_rules::cast::method;
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AnyMessage, DamageDescription, RegisterWorldUnit, SpellCastResult, SpellEffectBody, SpellEffectDamageList,
    SpellEffectInfo, SpellFailed, SpellFinish, SpellGo, SpellStart, SpellStartOwn, SpellTargetInfo,
    SpellTargetResult, SpellTargetResults, SpellTargetStacks, SpellTargetValue, SpellTargetsRemoved,
};
use openstar_lua::{CastState, CombatEvent, LuaRuntime, Units};

const CASTER: u32 = 1;
const TARGET: u32 = 2;
/// A 2 s cast with a bar.
const BOLT: u32 = 100;
/// An instant spell.
const STRIKE: u32 = 200;
/// A 3 s channel pulsing every second.
const BEAM: u32 = 300;

fn store() -> Rc<Units> {
    let spells = SpellCasts::from_spells([
        (BOLT, SpellCast { cast_method: method::NORMAL, cast_bar_type: 1, cast_time_ms: 2000, ..Default::default() }),
        (STRIKE, SpellCast { cast_method: method::NORMAL, ..Default::default() }),
        (
            BEAM,
            SpellCast {
                cast_method: method::CHANNELED,
                cast_bar_type: 1,
                channel_max_time_ms: 3000,
                channel_pulse_time_ms: 1000,
                ..Default::default()
            },
        ),
    ]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    for id in [CASTER, TARGET] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units
}

fn start(casting_id: u32, spell4_id: u32) -> AnyMessage {
    AnyMessage::SpellStart(SpellStart {
        casting_id,
        spell4_id,
        root_spell4_id: spell4_id,
        caster_unit_id: CASTER,
        target_unit_id: TARGET,
        ..Default::default()
    })
}

fn hit(amount: u32) -> SpellEffectInfo {
    SpellEffectInfo {
        spell4_effect_id: 55,
        effect_instance_id: 9,
        body: SpellEffectBody::Damage(DamageDescription {
            raw_damage: amount,
            adjusted_damage: amount,
            combat_result: 2,
            damage_type: 1,
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn go(casting_id: u32, effects: Vec<SpellEffectInfo>) -> AnyMessage {
    AnyMessage::SpellGo(SpellGo {
        casting_id,
        targets: vec![SpellTargetInfo { unit_id: TARGET, stack_count: 1, hit_kind: 1, effects, ..Default::default() }],
        ..Default::default()
    })
}

#[test]
fn cast_rules() {
    let bolt = SpellCast { cast_method: method::NORMAL, cast_bar_type: 1, cast_time_ms: 2000, ..Default::default() };
    assert!(bolt.shows_cast_bar(BOLT, BOLT));
    assert_eq!(bolt.duration_ms(), 2000);
    // No bar type: no bar for a normal cast.
    assert!(!SpellCast { cast_bar_type: 0, ..bolt }.shows_cast_bar(BOLT, BOLT));
    let beam = SpellCast {
        cast_method: method::CHANNELED,
        channel_initial_delay_ms: 0,
        channel_max_time_ms: 3000,
        channel_pulse_time_ms: 1000,
        ..Default::default()
    };
    assert_eq!(beam.duration_ms(), 3000);
    assert_eq!(beam.pulses(), 4);
    // A channel whose root is itself shows its bar even without a bar type.
    assert!(beam.shows_cast_bar(BEAM, BEAM));
    assert!(!beam.shows_cast_bar(BEAM, 1));
    assert!(SpellCast { cast_method: method::PRESS_HOLD, ..Default::default() }.shows_cast_bar(1, 0));
    assert!(!SpellCast { cast_method: 3, cast_time_ms: 5, ..Default::default() }.shows_cast_bar(1, 0));
}

#[test]
fn cast_bar_follows_start_go_finish() {
    let units = store();
    units.set_clock(1000);
    units.apply(&start(7, BOLT));
    assert_eq!(units.get(CASTER).unwrap().casting_id, 7);
    let c = units.cast(7).unwrap();
    assert_eq!((c.duration_ms, c.started_ms, c.state), (2000, 1000, CastState::Casting));
    drop(c);

    units.apply(&go(7, vec![hit(120)]));
    assert_eq!(units.get(CASTER).unwrap().casting_id, 0);
    let c = units.cast(7).unwrap();
    assert_eq!((c.executions, c.state), (1, CastState::Executing));
    assert_eq!(c.targets[0].unit, TARGET);
    assert_eq!(c.targets[0].effects[0].instance_id, 9);
    drop(c);

    units.apply(&AnyMessage::SpellFinish(SpellFinish { casting_id: 7 }));
    assert!(units.cast(7).is_none());

    let events = units.drain_events();
    assert!(matches!(events[0], CombatEvent::CastStarted { casting_id: 7, shows_bar: true, .. }));
    match &events[1] {
        CombatEvent::Damage { caster, target, tick, damage, .. } => {
            assert_eq!((*caster, *target, *tick, damage.adjusted_damage), (CASTER, TARGET, false, 120));
        }
        e => panic!("{e:?}"),
    }
    assert!(units.drain_events().is_empty());
}

#[test]
fn instant_casts_show_no_bar_and_channels_keep_it() {
    let units = store();
    units.apply(&start(1, STRIKE));
    assert_eq!(units.get(CASTER).unwrap().casting_id, 0);

    units.apply(&start(2, BEAM));
    assert_eq!(units.get(CASTER).unwrap().casting_id, 2);
    // A channel's bar spans its pulses.
    units.apply(&go(2, vec![]));
    assert_eq!(units.get(CASTER).unwrap().casting_id, 2);
}

#[test]
fn ticks_need_the_effect_and_failures_stop_the_cast() {
    let units = store();
    units.apply(&start(3, BEAM));
    let tick = |effect| {
        AnyMessage::SpellEffectDamageList(SpellEffectDamageList {
            casting_id: 3,
            spell4_effect_id: effect,
            target_unit_id: TARGET,
            damages: vec![DamageDescription { adjusted_damage: 10, ..Default::default() }],
        })
    };
    // Before SpellGo there is no node: ignored.
    units.apply(&tick(55));
    units.apply(&go(3, vec![hit(0)]));
    units.drain_events();
    units.apply(&tick(56));
    units.apply(&tick(55));
    let events = units.drain_events();
    assert_eq!(events.len(), 1);
    assert!(matches!(events[0], CombatEvent::Damage { tick: true, .. }));

    units.apply(&AnyMessage::SpellTargetStacks(SpellTargetStacks {
        entries: vec![SpellTargetValue { casting_id: 3, target_unit_id: TARGET, value: 4 }],
    }));
    assert_eq!(units.cast(3).unwrap().targets[0].stacks, 4);

    units.apply(&AnyMessage::SpellTargetResults(SpellTargetResults {
        casting_id: 3,
        entries: vec![SpellTargetResult { unit_id: TARGET, result: 0, unknown_8: 0 }],
    }));
    assert!(matches!(units.drain_events()[0], CombatEvent::Missed { target: TARGET, .. }));

    units.apply(&AnyMessage::SpellFailed(SpellFailed { casting_id: 3, reason: 11, unknown_8: 0 }));
    let c = units.cast(3).unwrap();
    assert_eq!((c.state, c.result), (CastState::Finished, 11));
    assert!(c.targets.is_empty());
    drop(c);
    assert_eq!(units.get(CASTER).unwrap().casting_id, 0);
}

#[test]
fn removing_the_last_target_ends_a_normal_cast() {
    let units = store();
    units.apply(&start(4, STRIKE));
    units.apply(&go(4, vec![]));
    units.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved { casting_id: 4, unit_ids: vec![TARGET] }));
    assert!(units.cast(4).is_none());
    // A channel stays.
    units.apply(&start(5, BEAM));
    units.apply(&go(5, vec![]));
    units.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved { casting_id: 5, unit_ids: vec![TARGET] }));
    assert!(units.cast(5).is_some());
}

#[test]
fn own_casts_bind_to_the_pending_request() {
    let units = store();
    units.set_player(Some(CASTER));
    let own = |client_cast_id| {
        AnyMessage::SpellStartOwn(SpellStartOwn {
            client_cast_id,
            casting_id: 50 + client_cast_id,
            target_unit_id: TARGET,
            ..Default::default()
        })
    };
    // Unknown client cast id: ignored.
    units.apply(&own(1));
    assert!(units.cast(51).is_none());
    units.begin_own_cast(2, BOLT, TARGET);
    units.apply(&own(2));
    assert_eq!(units.cast(52).unwrap().spell4_id, BOLT);
    assert_eq!(units.get(CASTER).unwrap().casting_id, 52);

    units.begin_own_cast(3, BOLT, TARGET);
    units.apply(&AnyMessage::SpellCastResult(SpellCastResult { client_cast_id: 3, spell4_id: BOLT, reason: 14 }));
    units.apply(&own(3));
    assert!(units.cast(53).is_none());
    assert!(units.drain_events().iter().any(|e| matches!(e, CombatEvent::CastRefused { reason: 14, .. })));
}

#[test]
fn lua_cast_bar() {
    let units = store();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.lua().globals().set("u", rt.unit(CASTER).unwrap()).unwrap();
    let eval = |expr: &str| rt.eval("test", &format!("return {expr}")).unwrap().into_iter().next().unwrap();
    let num = |expr: &str| match eval(expr) {
        mlua::Value::Number(n) => n,
        mlua::Value::Integer(i) => i as f64,
        v => panic!("{expr} gave {v:?}"),
    };
    assert!(matches!(eval("u:IsCasting()"), mlua::Value::Boolean(false)));
    assert!(matches!(eval("u:ShouldShowCastBar()"), mlua::Value::Boolean(false)));
    assert_eq!(num("u:GetCastDuration()"), 0.0);
    units.set_clock(10_000);
    units.apply(&start(7, BOLT));
    units.set_clock(10_500);
    assert!(matches!(eval("u:IsCasting()"), mlua::Value::Boolean(true)));
    assert_eq!(num("u:GetCastDuration()"), 2000.0);
    assert_eq!(num("u:GetCastElapsed()"), 500.0);
    assert_eq!(num("u:GetCastTotalPercent()"), 25.0);
    assert!(matches!(eval("u:ShouldShowCastBar()"), mlua::Value::Boolean(true)));
    // Past the cast's end the bar hides, even before the server ends the cast (FUN_140469530).
    units.set_clock(12_000);
    assert!(matches!(eval("u:IsCasting()"), mlua::Value::Boolean(true)));
    assert!(matches!(eval("u:ShouldShowCastBar()"), mlua::Value::Boolean(false)));
}
