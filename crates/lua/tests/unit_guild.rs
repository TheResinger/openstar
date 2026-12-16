//! A unit's guild tag from 0x04AE UnitGuildNameplateChanged, `Unit:GetGuildName` and `Unit:GetGuildType`.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, UnitGuildNameplateChanged, WString};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn changed(unit_id: u32, name: &str, guild_type: u8) -> AnyMessage {
    AnyMessage::UnitGuildNameplateChanged(UnitGuildNameplateChanged { unit_id, guild_name: WString::from(name), guild_type })
}

#[test]
fn the_guild_tag_follows_0x04ae() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(1, UnitState { kind: 20, name: "Ana".into(), ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "GameLib = require 'GameLib' P = GameLib.GetPlayerUnit() Log = {} Obj = {} \
         function Obj:OnChanged(u) Log[#Log + 1] = u:GetName() end \
         Apollo.RegisterEventHandler('UnitGuildNameplateChanged', 'OnChanged', Obj)",
    )
    .unwrap();
    let read = "return P:GetGuildName(), P:GetGuildType()";
    assert_eq!(eval(&rt, read), "Nil Nil");
    units.apply(&changed(1, "Dominion Elite", 1));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, read), r#"String("Dominion Elite") Integer(1)"#);
    assert_eq!(eval(&rt, "return table.concat(Log, ' ')"), r#"String("Ana")"#);
    // An empty name clears the tag; a type of 0 reads as nil.
    units.apply(&changed(1, "", 0));
    assert_eq!(eval(&rt, read), "Nil Nil");
    // A missing unit changes nothing and raises no event.
    units.apply(&changed(7, "Ghosts", 2));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return #Log"), "Integer(2)");
}
