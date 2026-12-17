//! `GameLib`'s level caps, teleport spells, base faction and class names (`player_info`), `GetMoneyTradeLimit`
//! (`FUN_1406f7d60`) and `GetNavPoint` (`FUN_1407053b0`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::map_zone::{MapZoneRow, MapZones};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AccountEntitlementUpdate, AnyMessage, CharacterInitialize, PlayerCounterUpdate, RewardProperties,
    RewardPropertyEntry,
};
use openstar_lua::player_info::ClassNames;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

fn row(int0: u32) -> FormulaRow {
    FormulaRow { ints: [int0, 0, 0, 0, 0], ..Default::default() }
}

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let code = format!("local GameLib = require('GameLib') {code}");
    rt.eval("t", &code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn level_caps_and_teleport_spells() {
    let formulas = Formulas::from_rows([(145, row(50)), (1098, row(20)), (1111, row(22_000)), (1112, row(22_001))]);
    let (rt, units) = runtime(Units::new(formulas));
    let caps = "return GameLib.GetLevelCap(), GameLib.GetUnlockedLevelCap()";
    assert_eq!(eval(&rt, caps), "Integer(50) Integer(20)");
    // Entitlement 10 unlocks the full cap.
    let unlock = AccountEntitlementUpdate { entitlement_id: 10, count: 1 };
    assert!(units.apply(&AnyMessage::AccountEntitlementUpdate(unlock)));
    assert_eq!(eval(&rt, caps), "Integer(50) Integer(50)");
    // A `Game.Spell` whatever the id (`GetId` answers only for a spell the store knows).
    let spells = "return type(GameLib.GetTeleportIlliumSpell()), type(GameLib.GetTeleportThaydSpell())";
    assert_eq!(eval(&rt, spells), r#"String("userdata") String("userdata")"#);

    // Without the rows: 50 and 1.
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, caps), "Integer(50) Integer(1)");
}

#[test]
fn base_faction_and_class_names() {
    let mut texts = HashMap::new();
    texts.insert(100, "Warrior".to_string());
    texts.insert(101, "Warrior (f)".to_string());
    texts.insert(openstar_lua::player_info::UNKNOWN_CLASS_TEXT, "Unknown".to_string());
    let names = HashMap::from([(1, ClassNames { name: 100, female: 101 }), (2, ClassNames { name: 200, female: 0 })]);
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])).with_ui_texts(texts).with_class_names(names));

    assert_eq!(eval(&rt, "return GameLib.GetPlayerBaseFaction()"), "Nil");
    units.insert(1, UnitState { initial_faction: 167, ..Default::default() });
    units.set_player(Some(1));
    assert_eq!(eval(&rt, "return GameLib.GetPlayerBaseFaction()"), "Integer(167)");

    let names = "return GameLib.GetClassName(1), GameLib.GetClassName(1, 1), GameLib.GetClassName(9), \
                 GameLib.GetClassName(2)";
    assert_eq!(eval(&rt, names), r#"String("Warrior") String("Warrior (f)") String("Unknown") Nil"#);
}

#[test]
fn money_trade_limit_needs_reward_property_20() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    let limit = "local m = GameLib.GetMoneyTradeLimit() if m == nil then return 'nil' end \
                 return m:GetAmount(), m:GetMoneyType()";
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { unknown_88: 5000, ..Default::default() }));
    assert_eq!(eval(&rt, limit), r#"String("nil")"#);
    let entry = RewardPropertyEntry { property_id: 20, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] }));
    assert_eq!(eval(&rt, limit), "Integer(5000) Integer(1)");
    // 0x0919 type 30 updates it.
    units.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type: 30, value: 250, ..Default::default() }));
    assert_eq!(eval(&rt, limit), "Integer(250) Integer(1)");
}

#[test]
fn the_nav_point() {
    let zone = |id, name: &str, flags| MapZoneRow { id, name: name.into(), flags, ..Default::default() };
    let zones = MapZones::new(vec![zone(7, "Algoroc", 0), zone(8, "Hidden", 1)], HashMap::new(), HashMap::new());
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])).with_map_zones(zones));
    units.set_player(Some(1));
    assert_eq!(eval(&rt, "return GameLib.GetNavPoint()"), "Nil");
    let read = "local n = GameLib.GetNavPoint() \
                return n.tPosition.x, n.tPosition.y, n.tPosition.z, n.nMapZoneId, n.strZoneName";
    eval(&rt, "GameLib.SetNavPoint({x = 1, y = 2, z = 3}, 7)");
    assert_eq!(eval(&rt, read), r#"Integer(1) Integer(2) Integer(3) Integer(7) String("Algoroc")"#);
    eval(&rt, "GameLib.SetNavPoint({x = 4, y = 5, z = 6}, 8)");
    assert_eq!(eval(&rt, read), "Integer(4) Integer(5) Integer(6) Integer(8) Nil");
    eval(&rt, "GameLib.ClearNavPoint()");
    assert_eq!(eval(&rt, "return GameLib.GetNavPoint()"), "Nil");
}

#[test]
fn get_spell_wraps_any_id_but_zero() {
    use openstar_lua::openstar_rules::{SpellCast, SpellCasts};
    let spells = SpellCasts::from_spells([(4321, SpellCast { spell_class: 36, ..Default::default() })]);
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])).with_spells(spells));
    // FUN_1406f8880: nothing at all for 0.
    assert_eq!(eval(&rt, "return select('#', GameLib.GetSpell(0))"), "Integer(0)");
    let read = "local s = GameLib.GetSpell(4321) return s:GetId(), s:GetClass()";
    assert_eq!(eval(&rt, read), "Integer(4321) Integer(36)");
    // An id the tables lack is still a `Game.Spell`, whose getters answer nil.
    assert_eq!(eval(&rt, "local s = GameLib.GetSpell(99) return type(s), s:GetId()"), r#"String("userdata") Nil"#);
    assert_eq!(eval(&rt, "return GameLib.GetSpell(4321) == GameLib.GetSpell(4321.7)"), "Boolean(true)");
}
