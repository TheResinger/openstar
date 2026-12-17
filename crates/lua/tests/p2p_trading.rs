//! The player-to-player trade at `world + 0x6718`: 0x018E / 0x0195 / 0x0198 and 0x0196's flags, and the
//! `P2PTrading` natives that act on it (`InitiateTrade`, `AcceptInvite`, `AddItem`, `RemoveItem`, `SetMoney`,
//! `UnCommit`, the getters) and `Units::commit_trade`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemLocation, ItemRecord, P2PTradeAddItem, P2PTradeInitiate, P2PTradeInvite,
    P2PTradeItemAdded, P2PTradeItemRemoved, P2PTradeMoneyChange, P2PTradeRemoveItem, P2PTradeResult,
    P2PTradeSetMoney, PlayerCounterUpdate, RewardProperties, RewardPropertyEntry,
};
use openstar_lua::{ClientRequest, Item2Row, ItemData, LuaRuntime, LuaUnit, P2PTradingLib, UnitState, Units};

const PLAYER: u32 = 1;
const OTHER: u32 = 2;
const SWORD: u32 = 300;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    for id in [PLAYER, OTHER] {
        units.insert(id, UnitState { kind: 20, ..Default::default() });
    }
    units.set_player(Some(PLAYER));
    let trading = RewardPropertyEntry { property_id: 14, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![trading] }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let rows = [Item2Row { id: SWORD, ..Default::default() }];
    let items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    rt.attach_items(Rc::new(items));
    rt.register(P2PTradingLib).unwrap();
    rt.eval("t", "P2PTrading = require 'P2PTrading'").unwrap();
    rt.lua().globals().set("other", LuaUnit(OTHER)).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn result(units: &Units, code: u8) {
    assert!(units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: code, cancel_trade: false })));
}

fn added(units: &Units, slot: u32, owner: u32, unique: u64) {
    let m = P2PTradeItemAdded {
        trade_slot_id: slot,
        owner_unit_id: owner,
        item_id: SWORD,
        item_unique_id: unique,
        quantity: 3,
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::P2PTradeItemAdded(m)));
}

fn money(units: &Units, unit_id: u32, amount: u64) {
    assert!(units.apply(&AnyMessage::P2PTradeMoneyChange(P2PTradeMoneyChange { unit_id, amount })));
}

fn give_item(units: &Units, guid: u64, bag: u16, slot: u32, flags: u8) {
    let location = ItemLocation { location: bag, slot };
    let item = ItemRecord { item_guid: guid, item_id: SWORD, location, flags, ..Default::default() };
    units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 0 }));
}

/// The player starts a trade with OTHER and OTHER accepts.
fn open_trade(rt: &LuaRuntime, units: &Units) {
    assert_eq!(eval(rt, "return P2PTrading.InitiateTrade(other)"), "Integer(0)");
    result(units, 3);
    units.drain_requests();
    units.drain_ui_events();
}

/// `AmICommitted()`, `IsPartnerCommitted()`.
fn committed(rt: &LuaRuntime) -> String {
    eval(rt, "return P2PTrading.AmICommitted(), P2PTrading.IsPartnerCommitted()")
}

fn changes(units: &Units) -> usize {
    units.drain_ui_events().iter().filter(|e| e.name == "P2PTradeChange").count()
}

#[test]
fn initiate_trade_sends_0x0192_and_opens_the_trade() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.InitiateTrade(nil)"), "Integer(3)");
    assert!(units.drain_requests().is_empty());
    assert_eq!(eval(&rt, "return P2PTrading.InitiateTrade(other)"), "Integer(0)");
    let sent = units.drain_requests();
    assert!(
        matches!(sent.as_slice(), [ClientRequest::InitiateTrade(P2PTradeInitiate { target_unit_id: OTHER })]),
        "{sent:?}"
    );
    let t = units.trade().unwrap();
    assert_eq!((t.initiator, t.target, t.accepted), (PLAYER, OTHER, false));
    // A second one: 4 (already trading), nothing sent.
    assert_eq!(eval(&rt, "return P2PTrading.InitiateTrade(other)"), "Integer(4)");
    assert!(units.drain_requests().is_empty());
}

#[test]
fn initiate_trade_needs_the_trading_right() {
    let (rt, units) = runtime();
    let none = RewardPropertyEntry { property_id: 14, object_id: 0, value_type: 1, value: 0, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![none] }));
    assert_eq!(eval(&rt, "return P2PTrading.InitiateTrade(other)"), "Integer(19)");
    assert!(units.trade().is_none());
}

#[test]
fn accept_invite_needs_someone_elses_trade() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.AcceptInvite()"), "Boolean(false)");
    // The player's own trade: false.
    eval(&rt, "return P2PTrading.InitiateTrade(other)");
    units.drain_requests();
    assert_eq!(eval(&rt, "return P2PTrading.AcceptInvite()"), "Boolean(false)");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: 2, cancel_trade: true }));

    units.apply(&AnyMessage::P2PTradeInvite(P2PTradeInvite { initiator_unit_id: OTHER }));
    assert_eq!(eval(&rt, "return P2PTrading.AcceptInvite()"), "Boolean(true)");
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::AcceptTrade(_)]));
    // 0x0196 result 3 marks it accepted.
    assert!(!units.trade().unwrap().accepted);
    result(&units, 3);
    assert!(units.trade().unwrap().accepted);
}

#[test]
fn an_item_before_acceptance_is_ignored() {
    let (rt, units) = runtime();
    eval(&rt, "return P2PTrading.InitiateTrade(other)");
    units.drain_ui_events();
    added(&units, 1, OTHER, 77);
    assert!(units.trade().unwrap().items.is_empty());
    // P2PTradeChange still fires: a trade exists.
    assert_eq!(changes(&units), 1);
    assert_eq!(eval(&rt, "return #P2PTrading.GetTradeItems()"), "Integer(0)");
}

#[test]
fn items_added_and_removed_after_acceptance() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return #P2PTrading.GetTradeItems()"), "Integer(0)");
    open_trade(&rt, &units);
    added(&units, 1, PLAYER, 10);
    added(&units, 2, OTHER, 20);
    added(&units, 3, OTHER, 30);
    assert_eq!(changes(&units), 3);
    rt.eval("t", "T = P2PTrading.GetTradeItems()").unwrap();
    assert_eq!(eval(&rt, "return #T, T[1].nId, T[1].bIsMine, T[2].bIsMine, T[1].bIsMoney"),
        "Integer(3) Integer(1) Boolean(true) Boolean(false) Boolean(false)");
    assert_eq!(eval(&rt, "return T[2].nQuantity, T[2].nItemId, T[2].itemTrading:GetItemId()"),
        "Integer(3) Integer(300) Integer(300)");

    assert!(units.apply(&AnyMessage::P2PTradeItemRemoved(P2PTradeItemRemoved { item_unique_id: 20 })));
    let ids: Vec<u64> = units.trade().unwrap().items.iter().map(|e| e.item_unique_id).collect();
    assert_eq!(ids, [10, 30]);
    // An unknown id changes nothing but still fires.
    units.drain_ui_events();
    assert!(units.apply(&AnyMessage::P2PTradeItemRemoved(P2PTradeItemRemoved { item_unique_id: 99 })));
    assert_eq!(units.trade().unwrap().items.len(), 2);
    assert_eq!(changes(&units), 1);
}

#[test]
fn a_change_clears_the_commit_flags_until_both_are_committed() {
    let (rt, units) = runtime();
    open_trade(&rt, &units);
    result(&units, 6);
    assert_eq!(committed(&rt), "Boolean(true) Boolean(false)");
    added(&units, 1, OTHER, 20);
    assert_eq!(committed(&rt), "Boolean(false) Boolean(false)");

    // Both committed: changes are dropped and the flags stay.
    result(&units, 6);
    result(&units, 8);
    added(&units, 2, OTHER, 30);
    money(&units, OTHER, 500);
    let t = units.trade().unwrap();
    assert_eq!((t.items.len(), t.target_money, t.initiator_committed, t.target_committed), (1, 0, true, true));
    // Uncommit codes clear them.
    result(&units, 7);
    result(&units, 9);
    assert_eq!(committed(&rt), "Boolean(false) Boolean(false)");
    // A money change naming neither side still clears the flags.
    result(&units, 8);
    money(&units, 99, 5);
    assert!(!units.trade().unwrap().target_committed);
}

#[test]
fn money_by_side() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.GetMyTradeMoney():GetAmount()"), "Integer(0)");
    open_trade(&rt, &units);
    money(&units, PLAYER, 150);
    money(&units, OTHER, 2500);
    assert_eq!(changes(&units), 2);
    assert_eq!(
        eval(&rt, "return P2PTrading.GetMyTradeMoney():GetAmount(), P2PTrading.GetPartnerTradeMoney():GetAmount()"),
        "Integer(150) Integer(2500)"
    );
}

#[test]
fn money_and_commit_flags_from_the_invitees_side() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::P2PTradeInvite(P2PTradeInvite { initiator_unit_id: OTHER }));
    result(&units, 3);
    money(&units, OTHER, 700);
    // The initiator is the partner here.
    assert_eq!(eval(&rt, "return P2PTrading.GetPartnerTradeMoney():GetAmount()"), "Integer(700)");
    assert_eq!(eval(&rt, "return P2PTrading.GetMyTradeMoney():GetAmount()"), "Integer(0)");
    // The invite made the player the target, so the player's own side is recorded too.
    money(&units, PLAYER, 300);
    assert_eq!(eval(&rt, "return P2PTrading.GetMyTradeMoney():GetAmount()"), "Integer(300)");
    result(&units, 6);
    assert_eq!(committed(&rt), "Boolean(false) Boolean(true)");
    result(&units, 8);
    assert_eq!(committed(&rt), "Boolean(true) Boolean(true)");
}

#[test]
fn add_item_checks() {
    let (rt, units) = runtime();
    give_item(&units, 1000, 0, 4, 0);
    // No trade: false.
    assert_eq!(eval(&rt, "return P2PTrading.AddItem(4)"), "Boolean(false)");
    open_trade(&rt, &units);
    // No item there: false.
    assert_eq!(eval(&rt, "return P2PTrading.AddItem(5)"), "Boolean(false)");
    assert_eq!(eval(&rt, "return P2PTrading.AddItem(4)"), "Boolean(true)");
    let sent = units.drain_requests();
    let add = P2PTradeAddItem { item_unique_id: 1000 };
    assert!(matches!(sent.as_slice(), [ClientRequest::AddTradeItem(m)] if *m == add), "{sent:?}");

    // Already offered (0xd): true, nothing sent.
    added(&units, 1, PLAYER, 1000);
    assert_eq!(units.add_trade_item(4), Some(0xd));
    assert_eq!(eval(&rt, "return P2PTrading.AddItem(4)"), "Boolean(true)");
    assert!(units.drain_requests().is_empty());

    // The partner's entries do not count towards the player's.
    give_item(&units, 2000, 1, 7, 0);
    added(&units, 2, OTHER, 2000);
    assert_eq!(units.add_trade_item(1 << 8 | 7), Some(0));
    units.drain_requests();

    // Eight of the player's own: 0x15.
    for i in 0..7 {
        added(&units, 10 + i, PLAYER, 100 + u64::from(i));
    }
    assert_eq!(units.add_trade_item(1 << 8 | 7), Some(0x15));
    assert!(units.drain_requests().is_empty());

    // A soulbound item (PROVISIONAL): 0x11.
    give_item(&units, 3000, 0, 9, 1);
    assert_eq!(units.add_trade_item(9), Some(0x11));
}

#[test]
fn remove_item_only_takes_the_players_own() {
    let (rt, units) = runtime();
    open_trade(&rt, &units);
    added(&units, 1, PLAYER, 10);
    added(&units, 2, OTHER, 20);
    assert_eq!(eval(&rt, "return P2PTrading.RemoveItem(2)"), "Boolean(false)");
    assert_eq!(eval(&rt, "return P2PTrading.RemoveItem(9)"), "Boolean(false)");
    assert!(units.drain_requests().is_empty());
    assert_eq!(eval(&rt, "return P2PTrading.RemoveItem(1)"), "Boolean(true)");
    let sent = units.drain_requests();
    let removed = P2PTradeRemoveItem { item_unique_id: 10 };
    assert!(matches!(sent.as_slice(), [ClientRequest::RemoveTradeItem(m)] if *m == removed), "{sent:?}");
}

#[test]
fn set_money_against_the_wallet() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(10)"), "Boolean(false)");
    units.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type: 0, value: 1000, ..Default::default() }));
    open_trade(&rt, &units);
    // More than the player holds: refused.
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(1001)"), "Boolean(false)");
    assert!(units.drain_requests().is_empty());
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(400)"), "Boolean(true)");
    let sent = units.drain_requests();
    let set = P2PTradeSetMoney { amount_copper: 400 };
    assert!(matches!(sent.as_slice(), [ClientRequest::SetTradeMoney(m)] if *m == set), "{sent:?}");
    // The current offer again: true, nothing sent.
    money(&units, PLAYER, 400);
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(400)"), "Boolean(true)");
    assert!(units.drain_requests().is_empty());

    // With the MoneyTradeLimit property set, the trade allowance (0x0919 type 30) caps it.
    let limit = RewardPropertyEntry { property_id: 20, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![limit] }));
    units.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type: 30, value: 300, ..Default::default() }));
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(350)"), "Boolean(false)");
    assert_eq!(eval(&rt, "return P2PTrading.SetMoney(300)"), "Boolean(true)");
}

#[test]
fn uncommit_and_commit_send_0x0190() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.UnCommit()"), "Boolean(false)");
    assert!(!units.commit_trade(true));
    assert!(units.drain_requests().is_empty());
    open_trade(&rt, &units);
    assert_eq!(eval(&rt, "return P2PTrading.UnCommit()"), "Boolean(true)");
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::CommitTrade(_)]));
    assert!(units.drain_ui_events().is_empty());
    assert!(units.commit_trade(true));
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::CommitTrade(_)]));
    let fired: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(fired, ["P2PTradeCommit"]);
}
