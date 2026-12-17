//! `AccountItemLib.GetDailyLoginRewardsAvailable` (`FUN_1404e65a0`): the `DailyLoginReward.tbl` rows between the
//! claimed day and the login day 0x096E DailyLoginRewardState sets.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::daily_login::DailyLoginRewardRow;
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, DailyLoginRewardState};
use openstar_lua::{AccountItemLib, AccountItemRow, AccountItemTables, Item2Row, ItemData, LuaRuntime, Units};

const KEY: u32 = 8800;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let tables = AccountItemTables {
        items: HashMap::from([
            (100, AccountItemRow { account_currency: 9, account_currency_amount: 50, ..Default::default() }),
            (101, AccountItemRow { button_icon: "Icon_Boost".into(), ..Default::default() }),
            // The lockbox key GameFormula 0x932 names.
            (102, AccountItemRow { item_id: KEY, ..Default::default() }),
        ]),
        entitlements: HashMap::new(),
    };
    let row = |login_day, reward_type, reward_object, tier| DailyLoginRewardRow { login_day, reward_type, reward_object, tier };
    let rows = vec![
        row(1, 0, 100, 0),
        row(2, 0, 101, 1),
        // A row of another type and one naming no account item are skipped.
        row(3, 1, 100, 0),
        row(4, 0, 999, 0),
        row(5, 0, 100, 2),
        row(6, 0, 101, 0),
    ];
    let mut key = FormulaRow::default();
    key.ints[0] = 102;
    let units = Rc::new(
        Units::new(Formulas::from_rows([(0x932, key)]))
            .with_account_item_tables(tables)
            .with_daily_login_rewards(rows),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let items = [Item2Row { id: KEY, ..Item2Row::default() }];
    rt.attach_items(Rc::new(ItemData::from_rows(&items, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new())));
    rt.register(AccountItemLib { info: None }).unwrap();
    rt.eval("t", "AccountItemLib = require 'AccountItemLib'").unwrap();
    (rt, units)
}

fn available(rt: &LuaRuntime) -> String {
    listed(rt, "AccountItemLib.GetDailyLoginRewardsAvailable()")
}

fn listed(rt: &LuaRuntime, call: &str) -> String {
    let v = rt
        .eval(
            "t",
            &format!("local s = '' for _, r in ipairs({call}) do \
             s = s .. r.nLoginDay .. ':' .. r.eDailyLoginRewardType .. ':' .. r.eDailyLoginRewardTier .. ':' \
             .. tostring(r.bRewarded) .. ':' .. tostring(r.tReward.icon) .. ' ' end return s"),
        )
        .unwrap();
    format!("{v:?}")
}

#[test]
fn the_unclaimed_days_up_to_the_login_day_are_available() {
    let (rt, units) = runtime();
    assert_eq!(available(&rt), r#"MultiValue([String("")])"#);
    units.set_clock(1_000);
    let m = DailyLoginRewardState { login_days: 5, claimed_days: 1, rollover_ms: 60_000, ..Default::default() };
    assert!(units.apply(&AnyMessage::DailyLoginRewardState(m)));
    assert_eq!(available(&rt), r#"MultiValue([String("2:0:1:false:Icon_Boost 5:0:2:false: ")])"#);
    assert_eq!(format!("{:?}", rt.eval("t", "return AccountItemLib.GetLoginDays()").unwrap()), "MultiValue([Integer(5)])");
    // The rollover adds day 6.
    units.set_clock(61_000);
    assert_eq!(format!("{:?}", rt.eval("t", "return AccountItemLib.GetLoginDays()").unwrap()), "MultiValue([Integer(6)])");
    assert_eq!(available(&rt), r#"MultiValue([String("2:0:1:false:Icon_Boost 5:0:2:false: 6:0:0:false:Icon_Boost ")])"#);
}

#[test]
fn the_rewards_of_a_day_range_are_listed_claimed_or_not() {
    let (rt, units) = runtime();
    let m = DailyLoginRewardState { login_days: 5, claimed_days: 2, rollover_ms: 60_000, ..Default::default() };
    units.apply(&AnyMessage::DailyLoginRewardState(m));
    assert_eq!(
        listed(&rt, "AccountItemLib.GetDailyLoginRewards(nil, 5)"),
        r#"MultiValue([String("1:0:0:true: 2:0:1:true:Icon_Boost 5:0:2:false: ")])"#
    );
    // With no arguments, every row (`nTo` defaults to -1, read unsigned).
    assert_eq!(
        listed(&rt, "AccountItemLib.GetDailyLoginRewards()"),
        r#"MultiValue([String("1:0:0:true: 2:0:1:true:Icon_Boost 5:0:2:false: 6:0:0:false:Icon_Boost ")])"#
    );
    assert_eq!(listed(&rt, "AccountItemLib.GetDailyLoginRewards(5, 6)"), r#"MultiValue([String("5:0:2:false: 6:0:0:false:Icon_Boost ")])"#);
}

#[test]
fn the_lockbox_key_counts_down_from_0x096e_and_the_update_event_fires() {
    let (rt, units) = runtime();
    rt.eval(
        "t",
        "Log = {} Obj = {} function Obj:On(t) Log[#Log + 1] = t.nLoginDaysTotal .. '/' .. t.nRewardsAvailable .. '/' \
         .. t.itemKey:GetItemId() .. '/' .. t.ePremiumKeyStatus .. '/' .. t.fSecondsUntilNextKey end \
         Apollo.RegisterEventHandler('DailyLoginUpdate', 'On', Obj)",
    )
    .unwrap();
    units.set_clock(5_000);
    // 1.5 days to the key: 129 600 s.
    let m = DailyLoginRewardState {
        login_days: 2,
        claimed_days: 0,
        rollover_ms: 60_000,
        days_until_key: 1.5,
        premium_key_status: 2,
        ..Default::default()
    };
    units.apply(&AnyMessage::DailyLoginRewardState(m));
    rt.fire_unit_events();
    let log = rt.eval("t", "return table.concat(Log, ' ')").unwrap();
    assert_eq!(format!("{log:?}"), r#"MultiValue([String("2/2/8800/2/129600")])"#);

    units.set_clock(6_000);
    let v = rt
        .eval(
            "t",
            "local t = AccountItemLib.GetPremiumLockboxKeyInfo() \
             return t.itemKey:GetItemId(), t.ePremiumKeyStatus, t.fSecondsUntilNextKey",
        )
        .unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(8800), Integer(2), Integer(129599)])");
}

#[test]
fn claiming_sends_only_with_something_to_claim() {
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    let claim = |rt: &LuaRuntime| rt.eval("t", "AccountItemLib.RequestDailyLoginRewards()").unwrap();
    // Nothing available and no key: nothing is sent.
    claim(&rt);
    assert!(units.drain_requests().is_empty());
    let m = DailyLoginRewardState { login_days: 2, claimed_days: 1, rollover_ms: 60_000, ..Default::default() };
    units.apply(&AnyMessage::DailyLoginRewardState(m));
    claim(&rt);
    assert!(matches!(units.drain_requests()[..], [ClientRequest::ClaimDailyLoginRewards(_)]));
    // All claimed, but the key status is 4.
    let m = DailyLoginRewardState { login_days: 2, claimed_days: 2, premium_key_status: 4, rollover_ms: 60_000, ..Default::default() };
    units.apply(&AnyMessage::DailyLoginRewardState(m));
    claim(&rt);
    assert!(matches!(units.drain_requests()[..], [ClientRequest::ClaimDailyLoginRewards(_)]));
    rt.eval("t", "AccountItemLib.RequestPremiumLockboxKey()").unwrap();
    assert!(matches!(units.drain_requests()[..], [ClientRequest::ClaimPremiumLockboxKey(_)]));
}
