//! `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand`.

use std::rc::Rc;

use openstar_lua::{GameInfo, GameLib, LuaRuntime};

#[test]
fn default_recall_command() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local G = require 'GameLib' local E = G.CodeEnumRecallCommand \
             local a = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(E.Thayd) local b = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(20) G.SetDefaultRecallCommand(-1) local c = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(E.Warplot) \
             return a == E.BindPoint, b, c, G.GetDefaultRecallCommand(), select('#', G.SetDefaultRecallCommand(18))",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Boolean(true), Integer(29), Integer(29), Integer(21), Integer(0)])"
    );
}

#[test]
fn bind_point_from_server() {
    use std::collections::HashMap;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{AnyMessage, BindPointSet};
    use openstar_lua::Units;

    let texts = HashMap::from([(openstar_lua::recall::BIND_POINT_TEXT, "$?b/$bindpoint/Unbound/;".to_string())]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_ui_texts(texts)
            .with_bind_points(HashMap::from([(7, "Thayd Transmat".to_string())])),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let ask = |rt: &LuaRuntime| {
        format!("{:?}", rt.eval("t", "local G = require 'GameLib' return G.HasBindPoint(), G.GetBindPoint()").unwrap())
    };
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(false), String("Unbound")])"#);
    units.apply(&AnyMessage::BindPointSet(BindPointSet { bind_point_id: 7 }));
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(true), String("Thayd Transmat")])"#);
    // An ID with no row is not a bind point.
    units.apply(&AnyMessage::BindPointSet(BindPointSet { bind_point_id: 9 }));
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(false), String("Unbound")])"#);
}

#[test]
fn stuck_cooldowns_of_the_recall_spells() {
    use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
    use openstar_lua::openstar_wire::{AnyMessage, SpellCooldown};
    use openstar_lua::{UnitState, Units};
    // RecallBind's spell comes from its formula row (500); the others fall back to their fixed spells.
    let row = FormulaRow { ints: [500, 0, 0, 0, 0], ..Default::default() };
    let spells = SpellCasts::from_spells([500, 0xcd61].map(|id| (id, SpellCast::default())));
    let units = Rc::new(Units::new(Formulas::from_rows([(0x3cb, row)])).with_spells(spells));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let dump = |rt: &LuaRuntime| {
        let v = rt
            .eval(
                "t",
                "local t = require('GameLib').GetStuckCooldowns() local out = {} \
                 for i = 1, 3 do out[i] = t[i].fCooldownPercent .. '/' .. t[i].fCooldownTime end \
                 return table.concat(out, ' ')",
            )
            .unwrap();
        format!("{:?}", v[0])
    };
    assert_eq!(dump(&rt), r#"String("0/0 0/0 0/0")"#);
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let cd = |spell4_id| SpellCooldown { r#type: 1, spell4_id, cooldown_id: spell4_id, duration_ms: 40_000 };
    units.apply(&AnyMessage::SpellCooldown(cd(500)));
    units.apply(&AnyMessage::SpellCooldown(cd(0xcd61)));
    units.set_clock(units.clock() + 10_000);
    // A quarter gone, 30 seconds left (in the client's float arithmetic).
    assert_eq!(dump(&rt), r#"String("0.25/30.000001907349 0/0 0.25/30.000001907349")"#);
}

#[test]
fn support_stuck_casts_the_recall_spell_and_sends_its_cast_id() {
    use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
    use openstar_lua::{UnitState, Units};
    // RecallBind's spell comes from its formula row (500); RecallHouse falls back to 49882; RecallDeath's fallback
    // (52577) has no Spell4 row here.
    let row = FormulaRow { ints: [500, 0, 0, 0, 0], ..Default::default() };
    let spells = SpellCasts::from_spells([(500, SpellCast::default()), (49882, SpellCast::default())]);
    let units = Rc::new(Units::new(Formulas::from_rows([(971, row)])).with_spells(spells));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let stuck = |rt: &LuaRuntime, action: &str| {
        let v = rt.eval("t", &format!("return select('#', require('GameLib').SupportStuck({action}))")).unwrap();
        assert_eq!(format!("{:?}", v[0]), "Integer(0)");
        units.drain_requests().iter().map(|r| format!("{r:?}")).collect::<Vec<_>>()
    };
    // No player: nothing.
    assert!(stuck(&rt, "1").is_empty());
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let sent = |action, id| format!("SupportStuck(SupportStuck {{ action: {action}, client_cast_id: {id} }})");
    assert_eq!(stuck(&rt, "GameLib.SupportStuckAction and GameLib.SupportStuckAction.RecallBind or 1"), [sent(1, 1)]);
    assert_eq!(stuck(&rt, "2"), [sent(2, 2)]);
    // No spell, or an action outside 1..3: nothing, and no cast id used.
    assert!(stuck(&rt, "3").is_empty());
    assert!(stuck(&rt, "0").is_empty());
    assert!(stuck(&rt, "4").is_empty());
    assert_eq!(stuck(&rt, "2"), [sent(2, 3)]);
    // luaL_checkinteger: a non-number raises.
    assert!(rt.eval("t", "require('GameLib').SupportStuck('x')").is_err());
}
