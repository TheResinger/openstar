//! Buffs from the spell messages (`FUN_140717990` and the node lifecycle) and `Unit:GetBuffs` / `Game.Spell`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::buff::FOREVER;
use openstar_lua::openstar_rules::{EffectTiming, EffectTimings, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterWorldUnit, SpellEffectDuration, SpellEffectInfo, SpellFinish, SpellGo, SpellStart,
    SpellTargetInfo, SpellTargetStackRemoved, SpellTargetStacks, SpellTargetValue, SpellTargetsRemoved,
};
use openstar_lua::{CombatEvent, LuaRuntime, Units};

const CASTER: u32 = 1;
const TARGET: u32 = 2;
const OTHER: u32 = 3;
/// A beneficial, dispellable buff whose effect lasts 10 s.
const SHIELD: u32 = 100;
/// A harmful debuff the server times.
const POISON: u32 = 200;
/// A spell hidden from the buff bars (`uiFlags` bit 2).
const HIDDEN: u32 = 300;
/// An instant hit: no duration anywhere, so no buff.
const STRIKE: u32 = 400;
const SHIELD_EFFECT: u32 = 1000;
const POISON_EFFECT: u32 = 2000;
const STRIKE_EFFECT: u32 = 4000;
const SHIELD_TEXT: u32 = 77;

fn store() -> Rc<Units> {
    let spells = SpellCasts::from_spells([
        (
            SHIELD,
            SpellCast { beneficial: true, spell_class: 36, icon_text_ids: [0, SHIELD_TEXT, 0], ..Default::default() },
        ),
        (POISON, SpellCast { spell_class: 38, ..Default::default() }),
        (HIDDEN, SpellCast { ui_flags: 1 << 2, ..Default::default() }),
        (STRIKE, SpellCast::default()),
    ]);
    let timings = EffectTimings::from_effects([
        (SHIELD_EFFECT, EffectTiming { duration_ms: 10_000, ..Default::default() }),
        (POISON_EFFECT, EffectTiming::default()),
        (STRIKE_EFFECT, EffectTiming::default()),
    ]);
    let texts = HashMap::from([(SHIELD_TEXT, "Absorbs damage.".to_string())]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_spells(spells)
            .with_effect_timings(timings)
            .with_spell_texts(texts),
    );
    for id in [CASTER, TARGET, OTHER] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units
}

fn start(casting_id: u32, spell4_id: u32, caster: u32) -> AnyMessage {
    AnyMessage::SpellStart(SpellStart {
        casting_id,
        spell4_id,
        root_spell4_id: spell4_id,
        caster_unit_id: caster,
        target_unit_id: TARGET,
        ..Default::default()
    })
}

fn effect(spell4_effect_id: u32, instance: u32, duration_ms: u32) -> SpellEffectInfo {
    SpellEffectInfo { spell4_effect_id, effect_instance_id: instance, duration_ms, ..Default::default() }
}

fn go(casting_id: u32, stacks: u16, effects: Vec<SpellEffectInfo>) -> AnyMessage {
    AnyMessage::SpellGo(SpellGo {
        casting_id,
        targets: vec![SpellTargetInfo { unit_id: TARGET, stack_count: stacks, effects, ..Default::default() }],
        ..Default::default()
    })
}

fn buff_events(units: &Units) -> Vec<CombatEvent> {
    units
        .drain_events()
        .into_iter()
        .filter(|e| {
            matches!(e, CombatEvent::BuffAdded { .. } | CombatEvent::BuffUpdated { .. } | CombatEvent::BuffRemoved { .. })
        })
        .collect()
}

#[test]
fn a_cast_with_a_lasting_effect_gives_its_target_a_buff() {
    let units = store();
    units.set_clock(1000);
    units.apply(&start(7, SHIELD, CASTER));
    units.apply(&go(7, 1, vec![effect(SHIELD_EFFECT, 1, 0)]));
    let buffs = units.buffs(TARGET);
    assert_eq!(buffs.len(), 1);
    let b = &buffs[0];
    assert_eq!((b.id, b.spell4_id, b.caster, b.count), (1, SHIELD, CASTER, 1));
    assert_eq!((b.started_ms, b.duration_ms), (1000, 10_000));
    assert_eq!(b.text_id, SHIELD_TEXT, "the primary-target text on the cast's target");
    assert_eq!(buff_events(&units), vec![CombatEvent::BuffAdded { unit: TARGET, buff_id: 1, spell4_id: SHIELD }]);
    units.set_clock(4000);
    assert_eq!(units.buff_time_remaining_ms(&units.buffs(TARGET)[0]), 7000);
}

#[test]
fn hidden_and_instant_spells_give_no_buff() {
    let units = store();
    units.apply(&start(7, HIDDEN, CASTER));
    units.apply(&go(7, 1, vec![effect(SHIELD_EFFECT, 1, 0)]));
    units.apply(&start(8, STRIKE, CASTER));
    units.apply(&go(8, 1, vec![effect(STRIKE_EFFECT, 2, 0)]));
    assert!(units.buffs(TARGET).is_empty());
}

#[test]
fn the_same_spell_from_the_same_caster_stacks_onto_one_buff() {
    let units = store();
    units.apply(&start(7, POISON, CASTER));
    units.apply(&go(7, 1, vec![effect(POISON_EFFECT, 1, 5000)]));
    units.apply(&start(8, POISON, CASTER));
    units.apply(&go(8, 2, vec![effect(POISON_EFFECT, 2, 5000)]));
    // Another caster's poison is its own buff, listed first.
    units.apply(&start(9, POISON, OTHER));
    units.apply(&go(9, 1, vec![effect(POISON_EFFECT, 3, 5000)]));
    let buffs = units.buffs(TARGET);
    assert_eq!(buffs.len(), 2);
    assert_eq!((buffs[0].caster, buffs[0].count), (OTHER, 1));
    assert_eq!((buffs[1].caster, buffs[1].count, buffs[1].casting_ids.clone()), (CASTER, 3, vec![7, 8]));
    // The first cast's node goes: the buff stays with the second.
    units.drain_events();
    units.apply(&AnyMessage::SpellFinish(SpellFinish { casting_id: 7 }));
    assert_eq!(units.buffs(TARGET).len(), 2);
    assert!(buff_events(&units).is_empty());
    // The last node goes with it.
    units.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved {
        casting_id: 8,
        unit_ids: vec![TARGET],
    }));
    let buffs = units.buffs(TARGET);
    assert_eq!(buffs.len(), 1);
    assert_eq!(buffs[0].caster, OTHER);
    assert_eq!(buff_events(&units), vec![CombatEvent::BuffRemoved { unit: TARGET, buff_id: 1, spell4_id: POISON }]);
}

#[test]
fn stack_messages_change_the_count_and_drop_an_empty_buff() {
    let units = store();
    units.apply(&start(7, POISON, CASTER));
    units.apply(&go(7, 2, vec![effect(POISON_EFFECT, 1, 5000)]));
    units.drain_events();
    units.apply(&AnyMessage::SpellTargetStacks(SpellTargetStacks {
        entries: vec![SpellTargetValue { casting_id: 7, target_unit_id: TARGET, value: 5 }],
    }));
    assert_eq!(units.buffs(TARGET)[0].count, 5);
    units.apply(&AnyMessage::SpellTargetStackRemoved(SpellTargetStackRemoved {
        casting_id: 7,
        target_unit_id: TARGET,
    }));
    assert_eq!(units.buffs(TARGET)[0].count, 4);
    units.apply(&AnyMessage::SpellTargetStacks(SpellTargetStacks {
        entries: vec![SpellTargetValue { casting_id: 7, target_unit_id: TARGET, value: 0 }],
    }));
    assert!(units.buffs(TARGET).is_empty());
    assert_eq!(
        buff_events(&units),
        vec![
            CombatEvent::BuffUpdated { unit: TARGET, buff_id: 1, count: 5 },
            CombatEvent::BuffUpdated { unit: TARGET, buff_id: 1, count: 4 },
            CombatEvent::BuffRemoved { unit: TARGET, buff_id: 1, spell4_id: POISON },
        ]
    );
}

#[test]
fn an_effect_duration_restarts_the_buff_timer() {
    let units = store();
    units.set_clock(1000);
    units.apply(&start(7, POISON, CASTER));
    units.apply(&go(7, 1, vec![effect(POISON_EFFECT, 1, 5000)]));
    units.set_clock(4000);
    units.apply(&AnyMessage::SpellEffectDuration(SpellEffectDuration {
        casting_id: 7,
        effect_instance_id: 1,
        duration_ms: 6000,
        target_unit_id: TARGET,
    }));
    let b = &units.buffs(TARGET)[0];
    assert_eq!((b.started_ms, b.duration_ms), (4000, 6000));
}

#[test]
fn an_effect_that_never_ends_gives_a_buff_without_time_remaining() {
    let spells = SpellCasts::from_spells([(SHIELD, SpellCast { beneficial: true, ..Default::default() })]);
    let timings = EffectTimings::from_effects([(SHIELD_EFFECT, EffectTiming { flags: 2, ..Default::default() })]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_effect_timings(timings));
    for id in [CASTER, TARGET] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units.apply(&start(7, SHIELD, CASTER));
    units.apply(&go(7, 1, vec![effect(SHIELD_EFFECT, 1, 3000)]));
    let b = &units.buffs(TARGET)[0];
    assert_eq!(b.duration_ms, FOREVER);
    assert_eq!(units.buff_time_remaining_ms(b), 0);
}

#[test]
fn lua_get_buffs_and_spells() {
    let units = store();
    units.set_clock(1000);
    units.apply(&start(7, SHIELD, CASTER));
    units.apply(&go(7, 1, vec![effect(SHIELD_EFFECT, 1, 0)]));
    units.apply(&start(8, POISON, CASTER));
    units.apply(&go(8, 3, vec![effect(POISON_EFFECT, 2, 4000)]));
    units.set_clock(2000);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.lua().globals().set("u", rt.unit(TARGET).unwrap()).unwrap();
    let eval = |expr: &str| rt.eval("test", &format!("return {expr}")).unwrap().into_iter().next().unwrap();
    let num = |expr: &str| match eval(expr) {
        mlua::Value::Number(n) => n,
        mlua::Value::Integer(i) => i as f64,
        v => panic!("{expr} gave {v:?}"),
    };
    assert_eq!(num("#u:GetBuffs().arBeneficial"), 1.0);
    assert_eq!(num("#u:GetBuffs().arHarmful"), 1.0);
    assert_eq!(num("u:GetBuffs().arBeneficial[1].idBuff"), 1.0);
    assert_eq!(num("u:GetBuffs().arBeneficial[1].fTimeRemaining"), 9.0);
    assert_eq!(num("u:GetBuffs().arHarmful[1].nCount"), 3.0);
    assert_eq!(num("u:GetBuffs().arHarmful[1].fTimeRemaining"), 3.0);
    assert!(matches!(eval("u:GetBuffs().arBeneficial[1].strTooltip == 'Absorbs damage.'"), mlua::Value::Boolean(true)));
    assert!(matches!(eval("u:GetBuffs().arBeneficial[1].unitCaster:IsValid()"), mlua::Value::Boolean(true)));
    assert_eq!(num("u:GetBuffs().arBeneficial[1].splEffect:GetId()"), SHIELD as f64);
    assert_eq!(num("u:GetBuffs().arBeneficial[1].splEffect:GetClass()"), 36.0);
    assert!(matches!(eval("u:GetBuffs().arBeneficial[1].splEffect:IsBeneficial()"), mlua::Value::Boolean(true)));
    assert!(matches!(eval("u:GetBuffs().arHarmful[1].splEffect:IsBeneficial()"), mlua::Value::Boolean(false)));
    assert!(matches!(
        eval("u:GetBuffs().arBeneficial[1].splEffect == u:GetBuffs().arBeneficial[1].splEffect"),
        mlua::Value::Boolean(true)
    ));
}
