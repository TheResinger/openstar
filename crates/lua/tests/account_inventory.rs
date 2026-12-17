//! The account's pending items (0x0979, 0x0976, 0x0977, 0x097D) and `AccountItemLib.GetPendingAccountItemGroups`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountItemAdd, AccountItemList, AccountItemRecord, AccountItemRemove, AccountPendingItemAdd,
    AccountPendingItemGroupRemove, AccountPendingItemRecord, AccountPendingItemsClear,
    AccountPendingItemsList, AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::wall_clock::{CivilTime, WallClock};
use openstar_lua::{
    AccountItemLib, AccountItemRow, AccountItemTables, EntitlementRow, GameInfo, GameLib, LuaRuntime, Units,
};

const PLAYER: u32 = 0x10;
const NOW: u64 = 133_000_000_000_000_000;

#[derive(Debug)]
struct FixedClock;

impl WallClock for FixedClock {
    fn local_now(&self) -> CivilTime {
        CivilTime::default()
    }
    fn utc_now(&self) -> u64 {
        NOW
    }
    fn format_time(&self, _: &CivilTime) -> Option<String> {
        None
    }
}

fn tables() -> AccountItemTables {
    let currency = AccountItemRow { account_currency: 9, account_currency_amount: 500, button_icon: "Icon_A".into(), ..Default::default() };
    let entitlement = AccountItemRow { entitlement_id: 7, entitlement_count: 2, flags: 1, ..Default::default() };
    let event = AccountItemRow { instant_event: 3, button_icon: "Icon_E".into(), ..Default::default() };
    let boost = AccountItemRow { flags: 2, prerequisite_id: 4, button_icon: "Icon_X".into(), ..Default::default() };
    AccountItemTables {
        items: HashMap::from([(100, currency), (101, entitlement), (102, event), (103, boost)]),
        entitlements: HashMap::from([(
            7,
            EntitlementRow {
                max_count: 5,
                name: "Bank Slot".into(),
                description: "One more".into(),
                button_icon: "Icon_B".into(),
                ..Default::default()
            },
        )]),
    }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_account_item_tables(tables()));
    let info = Rc::new(GameInfo::default());
    *info.wall_clock.borrow_mut() = Some(Rc::new(FixedClock));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AccountItemLib { info: Some(info) }).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn record(guid: u64, item: u32, group: &str) -> AccountPendingItemRecord {
    AccountPendingItemRecord { guid, account_item_id: item, group_id: group.into(), ..Default::default() }
}

fn player(units: &Units) {
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(PLAYER));
}

#[test]
fn pending_groups() {
    let (rt, units) = runtime();
    let get = "local g = AccountItemLib.GetPendingAccountItemGroups() ";
    assert_eq!(eval(&rt, &format!("require 'AccountItemLib' {get} return #g")), ["Integer(0)"]);

    // Before the world: kept, no events.
    let list = AccountPendingItemsList { items: vec![record(1, 100, "A"), record(2, 101, "B"), record(3, 101, "A")] };
    assert!(units.apply_pregame(&AnyMessage::AccountPendingItemsList(list)));
    assert!(units.drain_ui_events().is_empty());
    assert_eq!(
        eval(&rt, &format!("{get} return #g, g[1].index, #g[1].items, g[2].index, #g[2].items, g[1].icon")),
        ["Integer(2)", "Integer(1)", "Integer(2)", "Integer(2)", "Integer(1)", "String(\"Icon_A\")"]
    );
    let item = "local a = g[1].items[1] local b = g[1].items[2] ";
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{get} {item} return a.accountCurrency.accountCurrencyEnum, a.accountCurrency.monCurrency:GetAmount(), \
                 b.entitlement.name, b.entitlement.count, b.entitlement.maxCount, a.bIsNew, g[1].canClaim, g[1].canGift"
            )
        ),
        ["Integer(9)", "Integer(500)", "String(\"Bank Slot\")", "Integer(2)", "Integer(5)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );

    // In the world: 0x0976 adds a new, returnable item to a new group, with its deadline.
    player(&units);
    let _ = units.drain_ui_events();
    let gift = AccountPendingItemRecord { can_return_flag: 1, gift_return_deadline_filetime: NOW + 90 * 10_000_000, ..record(4, 102, "C") };
    assert!(units.apply(&AnyMessage::AccountPendingItemAdd(AccountPendingItemAdd { item: gift })));
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["AccountPendingItemsUpdate", "AccountItemUpdate"]);
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{get} local c = g[3] return c.canReturn, c.canGift, c.giftReturnTimeRemaining, c.items[1].bIsNew, \
                 c.items[1].instantEvent.eventEnum, g[2].giftReturnTimeRemaining"
            )
        ),
        ["Boolean(true)", "Boolean(false)", "Integer(90)", "Boolean(true)", "Integer(3)", "Nil"]
    );

    // A self-purchase in the world can be gifted; one with `flags & 1` cannot.
    assert_eq!(eval(&rt, &format!("{get} return g[1].canGift, g[2].canGift")), ["Boolean(false)", "Boolean(false)"]);
    let own = AccountPendingItemsList { items: vec![record(5, 100, "D")] };
    assert!(units.apply(&AnyMessage::AccountPendingItemsList(own)));
    assert_eq!(eval(&rt, &format!("{get} return #g, g[1].canGift, g[1].canReturn")), ["Integer(1)", "Boolean(true)", "Boolean(false)"]);

    let remove = AccountPendingItemGroupRemove { group_id: "D".into(), unknown_claimed_flag: true };
    assert!(units.apply(&AnyMessage::AccountPendingItemGroupRemove(remove)));
    assert_eq!(eval(&rt, &format!("{get} return #g")), ["Integer(0)"]);
    assert!(units.apply(&AnyMessage::AccountPendingItemAdd(AccountPendingItemAdd { item: record(6, 100, "E") })));
    assert!(units.apply(&AnyMessage::AccountPendingItemsClear(AccountPendingItemsClear {})));
    assert_eq!(eval(&rt, &format!("{get} return #g")), ["Integer(0)"]);
}

fn bound(guid: u64, item: u32) -> AccountItemRecord {
    AccountItemRecord { guid, account_item_id: item, ..Default::default() }
}

#[test]
fn account_items() {
    let (rt, units) = runtime();
    let get = "require 'AccountItemLib' local a = AccountItemLib.GetAccountItems() ";
    let list = AccountItemList { items: vec![bound(1, 100), bound(2, 103), bound(3, 102), bound(2, 103)] };
    assert!(units.apply_pregame(&AnyMessage::AccountItemList(list)));
    // Counted in the wallet: one item of account currency 9.
    assert_eq!(units.wallet().account_currency(9), 1);
    // Outside the world: nothing.
    assert_eq!(eval(&rt, &format!("{get} return #a")), ["Integer(0)"]);

    player(&units);
    // The currency item is left out; `index` keeps each item's place, a duplicate guid was ignored.
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{get} return #a, a[1].index, a[1].multiRedeem, a[1].canClaim, a[1].prereqId, a[1].icon, a[1].cooldown, \
                 a[1].bIsNew, a[2].index, a[2].instantEvent.eventEnum, a[2].canClaim"
            )
        ),
        [
            "Integer(2)", "Integer(2)", "Boolean(true)", "Boolean(true)", "Integer(4)", "String(\"Icon_X\")", "Integer(0)",
            "Boolean(false)", "Integer(3)", "Integer(3)", "Boolean(false)"
        ]
    );

    let _ = units.drain_ui_events();
    assert!(units.apply(&AnyMessage::AccountItemAdd(AccountItemAdd { item: bound(4, 101) })));
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["AccountInventoryUpdate", "AccountItemUpdate"]);
    assert_eq!(
        eval(&rt, &format!("{get} return #a, a[3].bIsNew, a[3].entitlement.maxCount, a[3].canClaim")),
        ["Integer(3)", "Boolean(true)", "Integer(5)", "Boolean(true)"]
    );

    assert!(units.apply(&AnyMessage::AccountItemRemove(AccountItemRemove { guid: 1 })));
    assert_eq!(units.wallet().account_currency(9), 0);
    assert_eq!(eval(&rt, &format!("{get} return #a, a[1].index")), ["Integer(3)", "Integer(1)"]);
}

#[test]
fn open_account_inventory_fires_the_store_and_window_events() {
    let (mut rt, _units) = runtime();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let setup = "require 'GameLib' Log = {} \
                 Obj = { Store = function() Log[#Log + 1] = 'store' end, \
                         Show = function() Log[#Log + 1] = 'show' end } \
                 Apollo.RegisterEventHandler('OpenStore', 'Store', Obj) \
                 Apollo.RegisterEventHandler('AccountInventoryWindowShow', 'Show', Obj)";
    rt.eval("t", setup).unwrap();
    let get = "local n = select('#', GameLib.OpenAccountInventory()) return n, table.concat(Log, ',')";
    let out = rt.eval("t", get).unwrap();
    let out: Vec<String> = out.iter().map(|v| format!("{v:?}")).collect();
    assert_eq!(out, ["Integer(0)", "String(\"store,show\")"]);

    // The stock AccountInventory addon calls it again from the window event: the recursion stops at the host's
    // dispatch depth instead of overflowing the stack.
    rt.eval("t", "Log = {} Obj.Show = function() Log[#Log + 1] = 'show' GameLib.OpenAccountInventory() end").unwrap();
    let n = rt.eval("t", "GameLib.OpenAccountInventory() return #Log > 1 and #Log < 100").unwrap();
    assert_eq!(format!("{:?}", n.front()), "Some(Boolean(true))");
}

#[test]
fn open_store_fires_the_store_event_in_the_world_only() {
    let setup = "require 'GameLib' Log = {} \
                 Obj = { Store = function(self, ...) Log[#Log + 1] = 'store' .. select('#', ...) end } \
                 Apollo.RegisterEventHandler('OpenStore', 'Store', Obj)";
    let get = "local n = select('#', GameLib.OpenStore()) return n, table.concat(Log, ',')";
    let (mut rt, _units) = runtime();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", setup).unwrap();
    let out: Vec<String> = rt.eval("t", get).unwrap().iter().map(|v| format!("{v:?}")).collect();
    assert_eq!(out, ["Integer(0)", "String(\"store0\")"]);

    // No world (no store attached): nothing fires.
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", setup).unwrap();
    let out: Vec<String> = rt.eval("t", get).unwrap().iter().map(|v| format!("{v:?}")).collect();
    assert_eq!(out, ["Integer(0)", "String(\"\")"]);
}
