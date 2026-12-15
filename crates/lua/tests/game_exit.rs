//! `GameLib.GetGameExitInfo` (`FUN_140701bd0`): the logout countdown and signature bonuses 0x0092 LogoutUpdate
//! starts and cancels.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, LogoutInfo, LogoutUpdate};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

const SHOW: &str = "local t = GameLib.GetGameExitInfo() local b = t.tSignatureBonuses \
    local c, a = '', '' \
    for k, m in pairs(b.tCurrencies) do c = c .. k .. '=' .. m:GetAmount() .. '/' .. m:GetMoneyType() .. ' ' end \
    for k, m in pairs(b.tAccountCurrencies) do a = a .. k .. '=' .. m:GetAmount() .. '/' .. m:GetAccountCurrencyType() .. ' ' end \
    return string.format('%.1f %d %s xp=%d ep=%d [%s] [%s]', t.fTimeRemaining, t.ePendingEvent, tostring(t.bConfirmed), b.nXp, b.nElderPoints, c, a)";

fn show(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", SHOW).unwrap())
}

#[test]
fn a_logout_update_starts_and_cancels_the_countdown() {
    let (rt, units) = runtime();
    assert_eq!(show(&rt), r#"MultiValue([String("0.0 0 false xp=0 ep=0 [] []")])"#);

    let mut info = LogoutInfo { unknown_0: 1500, unknown_4: 3, unknown_8: [0; 120], unknown_80: [0; 152] };
    // 250 credits (currency type 1) and 40 of account currency 6.
    info.unknown_8[8..16].copy_from_slice(&250u64.to_le_bytes());
    info.unknown_80[6 * 8..7 * 8].copy_from_slice(&40u64.to_le_bytes());
    units.set_clock(10_000);
    assert!(units.apply(&AnyMessage::LogoutUpdate(LogoutUpdate { time_remaining_ms: 30_000, cancel: false, info })));
    units.set_clock(12_500);
    assert_eq!(show(&rt), r#"MultiValue([String("27.5 1 false xp=1500 ep=3 [1=250/1 ] [6=40/6 ]")])"#);
    // Past the end the time stays at 0.
    units.set_clock(50_000);
    assert!(show(&rt).starts_with(r#"MultiValue([String("0.0 1 "#));

    // No time left with nothing requested locally cancels.
    units.apply(&AnyMessage::LogoutUpdate(LogoutUpdate { time_remaining_ms: 0, cancel: false, info: LogoutInfo::default() }));
    assert!(show(&rt).starts_with(r#"MultiValue([String("0.0 0 false "#));
}
