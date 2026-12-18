//! `GameLib` over the unit store and the session info.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, PlayerControlState, RegisterUnitCreature, RegisterUnitEntries88, RegisterUnitEntries88Body,
    RegisterUnitEntries88Tag0, RegisterUnitKindBody, RegisterWorldUnit, TargetUnitChanged,
};
use openstar_lua::{stat, ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
const MOB: u32 = 2;

fn register(id: u32, level: u32, scaled: u32) -> AnyMessage {
    let stat = |stat, value_0| RegisterUnitEntries88 {
        stat,
        body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0 }),
    };
    AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
        unit_id: id,
        kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
        entries_88: vec![stat(stat::LEVEL, level), stat(stat::SCALED_LEVEL, scaled)],
        ..Default::default()
    })
}

fn runtime(with_player: bool) -> (LuaRuntime, Rc<Units>, Rc<GameInfo>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    if with_player {
        units.apply(&register(PLAYER, 10, 6));
        units.set_player(Some(PLAYER));
    }
    units.apply(&register(MOB, 3, 0));
    let info = Rc::new(GameInfo::default());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units, info)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn player_units_and_target() {
    let (rt, units, _) = runtime(true);
    assert_eq!(
        eval(
            &rt,
            "local me = GameLib.GetPlayerUnit() \
             return me:GetLevel(), GameLib.GetControlledUnit() == me, GameLib.IsControlledUnit(me), \
             GameLib.GetUnitById(2) ~= nil, GameLib.GetUnitById(99) == nil, GameLib.GetPlayerLevel(), \
             GameLib.GetPlayerLevel(true), GameLib.GetPlayerLevel(false), select('#', GameLib.GetTargetUnit())"
        ),
        [
            "Integer(6)", "Boolean(true)", "Boolean(true)", "Boolean(true)", "Boolean(true)", "Integer(6)",
            "Integer(10)", "Integer(6)", "Integer(0)"
        ]
    );
    assert_eq!(
        eval(&rt, "return GameLib.SetTargetUnit(GameLib.GetUnitById(2)), GameLib.GetTargetUnit() == GameLib.GetUnitById(2)"),
        ["Boolean(true)", "Boolean(true)"]
    );
    eval(&rt, "GameLib.SetTargetUnit(nil)");
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::Target(TargetUnitChanged { target_unit_id: MOB }),
            ClientRequest::Target(TargetUnitChanged { target_unit_id: 0 }),
        ]
    );
}

#[test]
fn without_a_player() {
    let (rt, units, _) = runtime(false);
    assert_eq!(
        eval(&rt, "return GameLib.GetPlayerUnit(), GameLib.GetPlayerLevel(), GameLib.SetTargetUnit(nil)"),
        ["Nil", "Nil", "Nil"]
    );
    assert!(units.drain_requests().is_empty());
}

#[test]
fn death_state_and_enums() {
    let (rt, units, _) = runtime(true);
    units.set_clock(1_000);
    units.apply(&AnyMessage::PlayerControlState(PlayerControlState {
        unit_id: PLAYER,
        unknown_4: 30,
        delay_8_ms: 2_500,
        control_flag: 1,
        unknown_10: 0x03,
        unknown_14: 0,
        delay_18_ms: 0,
        delay_1c_ms: 600_000,
    }));
    units.set_clock(1_500);
    assert_eq!(
        eval(
            &rt,
            "local d = GameLib.GetPlayerDeathState() \
             return d.bIsDead, d.fDeathPenalty, d.bWakeHere, d.bHolocrypt, d.bExitInstance, \
             d.monRezCost:GetAmount(), d.monRezServiceTokenCost:GetMoneyType(), \
             GameLib.RezType.Holocrypt, GameLib.CodeEnumAddonSaveLevel.Character, GameLib.GetGameTime()"
        ),
        [
            "Boolean(true)", "Integer(2)", "Boolean(true)", "Boolean(true)", "Boolean(false)", "Integer(30)",
            "Integer(15)", "Integer(2)", "Integer(4)", "Number(1.5)"
        ]
    );
}

#[test]
fn session_info() {
    let (rt, _, info) = runtime(true);
    assert_eq!(eval(&rt, "return GameLib.IsCharacterLoaded(), GameLib.GetPlayerCharacterName(), GameLib.GetRealmName()"), [
        "Boolean(false)",
        "String(\"\")",
        "Nil"
    ]);
    info.loaded.set(true);
    *info.character_name.borrow_mut() = "Stab".into();
    *info.realm_name.borrow_mut() = Some("Bezgelor".into());
    info.world_id.set(990);
    assert_eq!(
        eval(&rt, "return GameLib.IsCharacterLoaded(), GameLib.GetPlayerCharacterName(), GameLib.GetRealmName(), GameLib.GetCurrentWorldId()"),
        ["Boolean(true)", "String(\"Stab\")", "String(\"Bezgelor\")", "Integer(990)"]
    );
}

#[test]
fn the_frame_rate_is_the_hosts() {
    let units = std::rc::Rc::new(openstar_lua::Units::new(openstar_lua::openstar_rules::Formulas::from_rows([])));
    let mut rt = openstar_lua::LuaRuntime::new().unwrap();
    rt.attach_units(std::rc::Rc::clone(&units));
    rt.register(openstar_lua::GameLib::new(std::rc::Rc::new(openstar_lua::GameInfo::default()))).unwrap();
    let fps = |rt: &openstar_lua::LuaRuntime| format!("{:?}", rt.eval("t", "return require('GameLib').GetFrameRate()").unwrap());
    assert_eq!(fps(&rt), "MultiValue([Integer(0)])");
    units.set_frame_rate(59.5);
    assert_eq!(fps(&rt), "MultiValue([Number(59.5)])");
}

#[test]
fn unit_id_and_affiliation() {
    let (rt, _, _) = runtime(true);
    assert_eq!(
        eval(&rt, "local u = GameLib.GetUnitById(2) return u:GetId(), u:GetAffiliationName()"),
        ["Integer(2)", "Nil"]
    );
}
