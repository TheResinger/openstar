//! Server unit messages applied to the unit store, and what the Lua `Unit` vitals then return.

use std::rc::Rc;

use openstar_lua::openstar_rules::unit::{kind, prop};
use openstar_lua::openstar_rules::{CombatUnit, Formulas, UnitProperties};
use openstar_lua::openstar_wire::{
    AnyMessage, PlayerHealth, RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0,
    RegisterUnitEntries88Tag1, RegisterUnitEntriesA8, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
    UnitCombatState, UnitDeathState, UnitDestroy, UnitHealth, UnitProperties as UnitPropertiesMsg, UnitPropertyValue,
    UnitStatFloat, UnitStatInteger, UnitStatMax,
};
use openstar_lua::{stat, LuaRuntime, Units};

fn int(stat: u8, v: u32) -> RegisterUnitEntries88 {
    RegisterUnitEntries88 { stat, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: v }) }
}

fn float(stat: u8, v: f32) -> RegisterUnitEntries88 {
    RegisterUnitEntries88 {
        stat,
        body: RegisterUnitEntries88Body::Tag1(RegisterUnitEntries88Tag1 { value_0: v.to_bits() }),
    }
}

fn property(property: u8, value: f32) -> RegisterUnitEntriesA8 {
    RegisterUnitEntriesA8 { property, base: value, value }
}

/// A player unit 0x10 with 900 / 1000 health, level 20, 100 focus, max shield 400.
fn register_player(units: &Units) {
    let m = RegisterWorldUnit {
        unit_id: 0x10,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        entries_88: vec![int(stat::HEALTH, 900), int(stat::LEVEL, 20), float(stat::FOCUS, 100.0), int(stat::SHIELD, 50)],
        entries_a8: vec![property(prop::BASE_HEALTH as u8, 1000.0), property(prop::SHIELD_CAPACITY_MAX as u8, 400.0)],
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
}

fn store() -> Rc<Units> {
    let mut defaults = UnitProperties::zeroed();
    defaults.set(prop::MAX_FOCUS, 1000.0);
    Rc::new(Units::with_defaults(Formulas::from_rows([]), defaults))
}

#[test]
fn register_world_unit_sets_kind_stats_and_properties() {
    let units = store();
    register_player(&units);
    let u = units.get(0x10).unwrap();
    assert_eq!(u.kind, kind::PLAYER);
    assert_eq!((u.health, u.max_health()), (900, 1000));
    assert_eq!((u.shield, u.max_shield()), (50, 400));
    assert_eq!(u.level, 20);
    assert_eq!(u.focus, 100.0);
    // A property the server did not send keeps its default.
    assert_eq!(u.props.get(prop::MAX_FOCUS), 1000.0);
}

#[test]
fn integer_stats_read_zero_from_a_float_body() {
    // FUN_140458140 reads an integer stat's value only from tags 0 and 2.
    let units = store();
    let m = RegisterWorldUnit { unit_id: 1, entries_88: vec![float(stat::HEALTH, 5.0)], ..Default::default() };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    assert_eq!(units.get(1).unwrap().health, 0);
}

#[test]
fn health_messages_split_by_player() {
    let units = store();
    register_player(&units);
    units.set_player(Some(0x10));
    // UnitHealth is for other units only.
    units.apply(&AnyMessage::UnitHealth(UnitHealth { unit_id: 0x10, health: 1, dead_at_zero: false }));
    assert_eq!(units.get(0x10).unwrap().health, 900);
    units.apply(&AnyMessage::PlayerHealth(PlayerHealth { unit_id: 0x10, health: 700, flags: 0 }));
    assert_eq!(units.get(0x10).unwrap().health, 700);

    units.set_player(None);
    units.apply(&AnyMessage::UnitHealth(UnitHealth { unit_id: 0x10, health: 0, dead_at_zero: true }));
    let u = units.get(0x10).unwrap();
    assert_eq!(u.health, 0);
    assert!(u.dead);
}

#[test]
fn stat_messages_follow_the_shared_handler() {
    let units = store();
    register_player(&units);
    let int = |stat, value| AnyMessage::UnitStatInteger(UnitStatInteger { unit_id: 0x10, stat, value });
    let flt = |stat, value| AnyMessage::UnitStatFloat(UnitStatFloat { unit_id: 0x10, stat, value });

    units.apply(&int(stat::SHIELD, 300));
    units.apply(&flt(stat::FOCUS, 42.5));
    units.apply(&flt(3, 7.0));
    assert_eq!(units.get(0x10).unwrap().shield, 300);
    assert_eq!(units.get(0x10).unwrap().focus, 42.5);
    assert_eq!(units.get(0x10).unwrap().resources[1], 7.0);
    // The integer message passes 0.0 as the float: focus through it is zeroed.
    units.apply(&int(stat::FOCUS, 99));
    assert_eq!(units.get(0x10).unwrap().focus, 0.0);

    // Interrupt armor clamps to threshold + bonus, and is left alone for an unbreakable unit.
    units.update(0x10, |u| u.props.set(prop::INTERRUPT_ARMOR_THRESHOLD, 2.0));
    units.apply(&AnyMessage::UnitStatMax(UnitStatMax {
        unit_id: 0x10,
        stat: stat::INTERRUPT_ARMOR,
        base_value: 1.0,
        value: 1.0,
    }));
    units.apply(&int(stat::INTERRUPT_ARMOR, 9));
    assert_eq!(units.get(0x10).unwrap().interrupt_armor, 3);
    units.update(0x10, |u| u.props.set(prop::INTERRUPT_ARMOR_THRESHOLD, -1.0));
    units.apply(&int(stat::INTERRUPT_ARMOR, 1));
    assert_eq!(units.get(0x10).unwrap().interrupt_armor, 3);
}

#[test]
fn the_server_says_whether_a_weapon_is_sheathed() {
    let units = store();
    register_player(&units);
    let sheathed = || units.get(0x10).map(|u| (u.sheathed, u.sheathed_told)).unwrap();
    assert_eq!(sheathed(), (None, 0));
    let told = |value| AnyMessage::UnitStatInteger(UnitStatInteger { unit_id: 0x10, stat: stat::SHEATHED, value });
    units.apply(&told(1));
    units.apply(&told(1));
    assert_eq!(sheathed(), (Some(true), 2));
    units.apply(&told(0));
    assert_eq!(sheathed(), (Some(false), 3));
    let m = RegisterWorldUnit { unit_id: 1, entries_88: vec![int(stat::SHEATHED, 1)], ..Default::default() };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    assert_eq!(units.get(1).unwrap().sheathed, Some(true));
}

#[test]
fn properties_update_and_destroy() {
    let units = store();
    register_player(&units);
    units.apply(&AnyMessage::UnitProperties(UnitPropertiesMsg {
        unit_id: 0x10,
        properties: vec![
            UnitPropertyValue { property: prop::BASE_HEALTH as u8, base_value: 2000.0, value: 2500.0 },
            UnitPropertyValue { property: 250, base_value: 0.0, value: 1.0 },
            UnitPropertyValue { property: prop::ARMOR as u8, base_value: 0.0, value: 9.0 },
        ],
    }));
    let u = units.get(0x10).unwrap();
    assert_eq!(u.max_health(), 2500);
    // An id past the table stops the rest of the list, as FUN_1403da360 does.
    assert_eq!(u.props.get(prop::ARMOR), 0.0);
    drop(u);

    units.apply(&AnyMessage::UnitCombatState(UnitCombatState { unit_id: 0x10, in_combat: true }));
    assert!(units.get(0x10).unwrap().in_combat);
    units.apply(&AnyMessage::UnitDestroy(UnitDestroy { unit_id: 0x10, unknown_4: false }));
    assert!(units.get(0x10).is_none());
    // Messages for unknown units are taken and ignored.
    assert!(units.apply(&AnyMessage::UnitHealth(UnitHealth { unit_id: 0x10, health: 1, dead_at_zero: false })));
}

#[test]
fn immortal_kinds_never_die() {
    let units = store();
    // Kind 1 (Chest) is in the client's mask; kind 0 (NonPlayer) is not.
    for (id, body) in [(1, RegisterUnitKindBody::Chest(Default::default())), (2, RegisterUnitKindBody::default())] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: id,
            kind_body_08: body,
            ..Default::default()
        }));
        units.apply(&AnyMessage::UnitDeathState(UnitDeathState { unit_id: id, dead: true, ..Default::default() }));
    }
    assert!(!units.get(1).unwrap().dead);
    assert!(units.get(2).unwrap().dead);
}

#[test]
fn lua_vitals() {
    let units = store();
    register_player(&units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.lua().globals().set("u", rt.unit(0x10).unwrap()).unwrap();
    rt.lua().globals().set("gone", rt.unit(0x99).unwrap()).unwrap();
    let eval = |expr: &str| rt.eval("test", &format!("return {expr}")).unwrap().into_iter().next().unwrap();
    let num = |expr: &str| match eval(expr) {
        mlua::Value::Number(n) => n,
        mlua::Value::Integer(i) => i as f64,
        v => panic!("{expr} gave {v:?}"),
    };
    assert_eq!(num("u:GetHealth()"), 900.0);
    assert_eq!(num("u:GetMaxHealth()"), 1000.0);
    assert_eq!(num("u:GetShieldCapacity()"), 50.0);
    assert_eq!(num("u:GetShieldCapacityMax()"), 400.0);
    assert_eq!(num("u:GetFocus()"), 100.0);
    assert_eq!(num("u:GetMaxFocus()"), 1000.0);
    assert!(matches!(eval("u:IsInCombat()"), mlua::Value::Boolean(false)));
    // A gone unit: nil from the vitals, 0 / false from the ones the client defaults.
    assert!(matches!(eval("gone:GetHealth()"), mlua::Value::Nil));
    assert_eq!(num("gone:GetInterruptArmorValue()"), 0.0);
    assert!(matches!(eval("gone:IsDead()"), mlua::Value::Boolean(false)));
}

#[test]
fn lua_class_resources() {
    let units = store();
    let m = RegisterWorldUnit {
        unit_id: 0x10,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        entries_88: vec![float(2, 480.0), float(9, 150.5)],
        // ResourceMax_0 (property 9) and ResourceMax_7 (property 38).
        entries_a8: vec![property(9, 500.0), property(38, 200.0)],
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.lua().globals().set("u", rt.unit(0x10).unwrap()).unwrap();
    rt.lua().globals().set("gone", rt.unit(0x99).unwrap()).unwrap();
    let eval = |expr: &str| rt.eval("test", &format!("return {expr}")).unwrap().into_iter().next().unwrap();
    let int = |expr: &str| match eval(expr) {
        mlua::Value::Integer(i) => i,
        v => panic!("{expr} gave {v:?}"),
    };
    // Stats 2..9 are resources 0..7; values are truncated to integers.
    assert_eq!(int("u:GetResource(0)"), 480);
    assert_eq!(int("u:GetResource(7)"), 150);
    assert_eq!(int("u:GetResource(0.9)"), 480);
    assert_eq!(int("u:GetMaxResource(0)"), 500);
    assert_eq!(int("u:GetMaxResource(7)"), 200);
    assert_eq!(int("u:GetMinResource(0)"), 0);
    // Out of range, negative or missing indices read 0.
    assert_eq!(int("u:GetResource(11)"), 0);
    assert_eq!(int("u:GetResource(-1)"), 0);
    assert_eq!(int("u:GetResource()"), 0);
    assert_eq!(int("u:GetMaxResource(11)"), 0);
    assert!(matches!(eval("gone:GetResource(0)"), mlua::Value::Nil));
}
