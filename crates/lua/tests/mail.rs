//! The inbox 0x05A3 MailList fills and 0x05A7 MailRemoved empties, and `MailSystemLib.GetInbox` /
//! `IsThereUnreadMail` / `MailSystem:GetIdStr` over it.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, MailEntry, MailList, MailRemoved};
use openstar_lua::{LuaRuntime, MailSystemLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MailSystemLib).unwrap();
    rt.eval("t", "MailSystemLib = require 'MailSystemLib'").unwrap();
    (rt, units)
}

fn mail(id: u64, flags: u32) -> MailEntry {
    MailEntry { mail_id: id, flags, ..Default::default() }
}

const SHOW: &str = "local s = '' for _, m in ipairs(MailSystemLib.GetInbox()) do s = s .. m:GetIdStr() .. ' ' end \
    return s, MailSystemLib.IsThereUnreadMail()";

fn show(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", SHOW).unwrap())
}

#[test]
fn inbox_follows_the_messages() {
    let (rt, units) = runtime();
    assert_eq!(show(&rt), r#"MultiValue([String(""), Boolean(false)])"#);

    // Kept newest id first; read mails (flag 0x02) are not unread.
    assert!(units.apply(&AnyMessage::MailList(MailList { is_new: false, mails: vec![mail(5, 0x02), mail(9, 0x02)] })));
    assert_eq!(show(&rt), r#"MultiValue([String("9 5 "), Boolean(false)])"#);

    // An id already there is not replaced; a new unread one is inserted in order.
    assert!(units.apply(&AnyMessage::MailList(MailList { is_new: true, mails: vec![mail(5, 0), mail(7, 0)] })));
    assert_eq!(show(&rt), r#"MultiValue([String("9 7 5 "), Boolean(true)])"#);

    assert!(units.apply(&AnyMessage::MailRemoved(MailRemoved { mail_id: 7 })));
    assert_eq!(show(&rt), r#"MultiValue([String("9 5 "), Boolean(false)])"#);
}

#[test]
fn mail_objects_keep_their_id() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::MailList(MailList { is_new: false, mails: vec![mail(12345678901, 0)] }));
    let code = "local m = MailSystemLib.GetInbox()[1] return MailSystemLib.is(m), MailSystemLib.is({}), m:GetIdStr()";
    assert_eq!(
        format!("{:?}", rt.eval("t", code).unwrap()),
        r#"MultiValue([Boolean(true), Boolean(false), String("12345678901")])"#
    );
    // The object still names the mail after it is gone.
    rt.eval("t", "Kept = MailSystemLib.GetInbox()[1]").unwrap();
    units.apply(&AnyMessage::MailRemoved(MailRemoved { mail_id: 12345678901 }));
    assert_eq!(format!("{:?}", rt.eval("t", "return Kept:GetIdStr()").unwrap()), r#"MultiValue([String("12345678901")])"#);
}

mod costs {
    //! `MailSystemLib.AtMailbox` and `GetSendCost`.

    use std::rc::Rc;

    use openstar_lua::openstar_rules::{FormulaRow, Formulas};
    use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord};
    use openstar_lua::{LuaRuntime, MailSystemLib, UnitState, Units};

    fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
        let units = Rc::new(Units::new(formulas));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(MailSystemLib).unwrap();
        rt.eval("t", "MailSystemLib = require 'MailSystemLib'").unwrap();
        (rt, units)
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        let v = rt.eval("t", code).unwrap();
        v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    }

    fn add_item(units: &Units, guid: u64, location: u16, slot: u32) {
        let location = ItemLocation { location, slot };
        let item = ItemRecord { item_guid: guid, item_id: 1, location, ..Default::default() };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    }

    #[test]
    fn at_mailbox_needs_a_mailbox_in_range() {
        let range = FormulaRow { floats: [20.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
        let (rt, units) = runtime(Formulas::from_rows([(237, range)]));
        let at = |rt: &LuaRuntime| eval(rt, "return MailSystemLib.AtMailbox()");
        units.insert(1, UnitState { kind: 20, ..Default::default() });
        units.set_player(Some(1));
        units.insert(50, UnitState { kind: 12, ..Default::default() });
        units.insert(51, UnitState { kind: 10, ..Default::default() });
        assert_eq!(at(&rt), "Boolean(false)");

        units.set_nearest_mailbox(Some((50, 19.5)));
        assert_eq!(at(&rt), "Boolean(true)");
        units.set_nearest_mailbox(Some((50, 20.5)));
        assert_eq!(at(&rt), "Boolean(false)");
        // Not a mailbox, or not known.
        units.set_nearest_mailbox(Some((51, 1.0)));
        assert_eq!(at(&rt), "Boolean(false)");
        units.set_nearest_mailbox(Some((52, 1.0)));
        assert_eq!(at(&rt), "Boolean(false)");

        // Without the row the range is 50.
        let (rt, units) = runtime(Formulas::from_rows([]));
        units.insert(1, UnitState { kind: 20, ..Default::default() });
        units.set_player(Some(1));
        units.insert(50, UnitState { kind: 12, ..Default::default() });
        units.set_nearest_mailbox(Some((50, 49.0)));
        assert_eq!(at(&rt), "Boolean(true)");
    }

    #[test]
    fn send_cost_by_row_and_items() {
        let row = |base: u32, per_item: u32| FormulaRow { ints: [base, per_item, 0, 0, 0], ..Default::default() };
        let rows = [(860, row(30, 0)), (861, row(100, 10)), (862, row(200, 20)), (863, row(300, 30))];
        let (rt, units) = runtime(Formulas::from_rows(rows));
        add_item(&units, 1, 1, 3);
        add_item(&units, 2, 1, 4);
        add_item(&units, 3, 0, 2);
        let cost = |rt: &LuaRuntime, args: &str| {
            eval(rt, &format!("local m = MailSystemLib.GetSendCost({args}) return m:GetAmount(), m:GetMoneyType()"))
        };
        // No attachments: row 860, whatever the speed.
        assert_eq!(cost(&rt, "1"), "Integer(30) Integer(1)");
        assert_eq!(cost(&rt, "2, {}"), "Integer(30) Integer(1)");
        // Inventory ids 0x103, 0x104 (location 1) and 0x002 (location 0, slot 2).
        assert_eq!(cost(&rt, "0, { 0x103, 0x104, 0x002 }"), "Integer(130) Integer(1)");
        assert_eq!(cost(&rt, "1, { 0x103 }"), "Integer(220) Integer(1)");
        assert_eq!(cost(&rt, "2, { 0x103, 0x104 }"), "Integer(360) Integer(1)");
        // An id with no item there picks the attachment row but adds nothing; location 0 slot 0x1f and up is
        // skipped, so only the empty table's row applies.
        assert_eq!(cost(&rt, "0, { 0x109 }"), "Integer(100) Integer(1)");
        assert_eq!(cost(&rt, "0, { 0x1f, 0x20 }"), "Integer(30) Integer(1)");
        // At most ten are read.
        let eleven = ["0x103"; 11].join(", ");
        assert_eq!(cost(&rt, &format!("0, {{ {eleven} }}")), "Integer(200) Integer(1)");

        // Without the rows: 50 and 50 per item.
        let (rt, units) = runtime(Formulas::from_rows([]));
        add_item(&units, 1, 1, 3);
        assert_eq!(cost(&rt, "0, { 0x103 }"), "Integer(100) Integer(1)");
    }
}

mod mark_read {
    //! `MailSystemLib.MarkMultipleMessagesAsRead` (`FUN_1406b5a40` -> `FUN_14062b0b0`).

    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{AnyMessage, MailEntry, MailList};
    use openstar_lua::{ClientRequest, EventArg, LuaRuntime, MailSystemLib, Units};

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(MailSystemLib).unwrap();
        rt.eval("t", "MailSystemLib = require 'MailSystemLib'").unwrap();
        let mails = [(30, 0), (20, 0x02), (12345678901, 0)]
            .map(|(mail_id, flags)| MailEntry { mail_id, flags, ..Default::default() })
            .to_vec();
        units.apply(&AnyMessage::MailList(MailList { is_new: false, mails }));
        (rt, units)
    }

    fn sent(units: &Units) -> Vec<Vec<u64>> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::MailMarkRead(m) => m.mail_ids,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn fired(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
        units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
    }

    #[test]
    fn unread_mails_are_marked_once() {
        let (rt, units) = runtime();
        // The inbox is newest first: 12345678901, 30, 20. Each is listed twice; 20 is read already.
        rt.eval("t", "local m = MailSystemLib.GetInbox() \
            MailSystemLib.MarkMultipleMessagesAsRead({ m[2], m[3], m[1], m[2], 'x', m[1] })")
            .unwrap();
        assert_eq!(sent(&units), [vec![30, 12345678901]]);
        assert_eq!(fired(&units), [
            ("MailRead", vec![EventArg::Str("30".into())]),
            ("MailRead", vec![EventArg::Str("12345678901".into())]),
        ]);
        assert!(units.inbox().mails().iter().all(|m| m.flags & 0x02 != 0));
        assert_eq!(format!("{:?}", rt.eval("t", "return MailSystemLib.IsThereUnreadMail()").unwrap()),
            "MultiValue([Boolean(false)])");

        // All read now, or no mail: nothing is sent and nothing fires.
        rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead(MailSystemLib.GetInbox())").unwrap();
        rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead({})").unwrap();
        assert!(sent(&units).is_empty());
        assert!(fired(&units).is_empty());
    }

    #[test]
    fn the_rate_limit_answers_mail_busy() {
        let (rt, units) = runtime();
        units.set_clock(100_000);
        // 51 calls in one 1000 ms window pass (the first opens it), the 52nd is dropped with `MailResult(64)`.
        for _ in 0..51 {
            rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead({})").unwrap();
        }
        assert!(fired(&units).is_empty());
        rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead(MailSystemLib.GetInbox())").unwrap();
        assert_eq!(fired(&units), [("MailResult", vec![EventArg::Int(64)])]);
        assert!(sent(&units).is_empty());
        assert!(units.inbox().mails().iter().any(|m| m.flags & 0x02 == 0));

        // Past the reset span the limit opens again.
        units.set_clock(200_000);
        rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead(MailSystemLib.GetInbox())").unwrap();
        assert_eq!(sent(&units), [vec![12345678901, 30]]);
    }
}

#[test]
fn character_limits_are_the_clients_constants() {
    let (rt, _units) = runtime();
    let r = rt
        .eval(
            "t",
            "return MailSystemLib.GetSubjectCharacterLimit(), MailSystemLib.GetRealmCharacterLimit(), \
             MailSystemLib.GetNameCharacterLimit(), MailSystemLib.GetMessageCharacterLimit()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(49), Integer(50), Integer(32), Integer(499)])");
}

/// `TakeAllAttachmentsFromMultipleMessages` (`FUN_1406b56f0` → `FUN_14062aa70`): 0x0125 behind the rate limit and
/// the level check.
mod take_all {
    use super::*;
    use openstar_lua::ui_event::EventArg;
    use openstar_lua::{ClientRequest, UnitState};

    const PLAYER: u32 = 1;
    const TAKE: &str = "MailSystemLib.TakeAllAttachmentsFromMultipleMessages(MailSystemLib.GetInbox())";

    fn mail(id: u64, expiry_days: f32) -> MailEntry {
        MailEntry { mail_id: id, expiry_days, ..Default::default() }
    }

    fn fired(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
        units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
    }

    fn taken(units: &Units) -> Vec<(Vec<u64>, u32)> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::MailTakeAll(m) => (m.mail_ids, m.mailbox_unit_id),
                other => panic!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn take_all_needs_the_level_and_names_the_mailbox() {
        let (rt, units) = runtime();
        units.apply(&AnyMessage::MailList(MailList {
            is_new: false,
            mails: vec![mail(5, 3.0), mail(6, 30.0), mail(7, 10.0)],
        }));
        let _ = units.drain_ui_events();
        units.set_nearest_mailbox(Some((42, 3.0)));
        // No player (level 0) is below GameFormula 2361's level (3 without the row): Mail_LevelRequirement.
        rt.eval("t", TAKE).unwrap();
        assert!(taken(&units).is_empty());
        assert_eq!(fired(&units), [("MailResult", vec![EventArg::Int(161)])]);

        units.insert(PLAYER, UnitState { level: 10, ..Default::default() });
        units.set_player(Some(PLAYER));
        // Each listed mail once, latest expiry first, with the nearest mailbox.
        rt.eval("t", "local m = MailSystemLib.GetInbox() \
            MailSystemLib.TakeAllAttachmentsFromMultipleMessages({ m[1], m[2], m[3], m[1], 'x' })")
            .unwrap();
        assert_eq!(taken(&units), [(vec![6, 7, 5], 42)]);
        assert!(fired(&units).is_empty());

        // No mailbox: 0. No mail listed: nothing is sent.
        units.set_nearest_mailbox(None);
        rt.eval("t", "MailSystemLib.TakeAllAttachmentsFromMultipleMessages({ MailSystemLib.GetInbox()[3] })").unwrap();
        rt.eval("t", "MailSystemLib.TakeAllAttachmentsFromMultipleMessages({})").unwrap();
        assert_eq!(taken(&units), [(vec![5], 0)]);
    }

    #[test]
    fn take_all_shares_the_rate_limit() {
        let (rt, units) = runtime();
        units.insert(PLAYER, UnitState { level: 10, ..Default::default() });
        units.set_player(Some(PLAYER));
        units.apply(&AnyMessage::MailList(MailList { is_new: false, mails: vec![mail(5, 1.0)] }));
        let _ = units.drain_ui_events();
        units.set_clock(100_000);
        for _ in 0..51 {
            rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead({})").unwrap();
        }
        rt.eval("t", TAKE).unwrap();
        assert!(taken(&units).is_empty());
        assert_eq!(fired(&units), [("MailResult", vec![EventArg::Int(64)])]);
        units.set_clock(200_000);
        rt.eval("t", TAKE).unwrap();
        assert_eq!(taken(&units), [(vec![5], 0)]);
    }
}

#[test]
fn attachment_max_count_is_the_clients_constant() {
    let (rt, _units) = runtime();
    let r = rt.eval("t", "return MailSystemLib.GetAttachmentMaxCount()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(10)])");
}

/// `DeleteMultipleMessages` (`FUN_1406b53a0` → `FUN_14062ad80`): 0x011E behind the rate limit.
mod delete {
    use super::*;
    use openstar_lua::ui_event::EventArg;
    use openstar_lua::ClientRequest;

    fn fired(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
        units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
    }

    fn deleted(units: &Units) -> Vec<Vec<u64>> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::MailDelete(m) => m.mail_ids,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn with_mails() -> (LuaRuntime, Rc<Units>) {
        let (rt, units) = runtime();
        units.apply(&AnyMessage::MailList(MailList { is_new: false, mails: vec![mail(5, 0), mail(6, 0), mail(7, 0)] }));
        let _ = units.drain_ui_events();
        (rt, units)
    }

    #[test]
    fn listed_mails_are_deleted_once_in_order() {
        let (rt, units) = with_mails();
        // The inbox is 7, 6, 5. Each listed once, in list order; a mail no longer in the inbox is left out.
        rt.eval("t", "Gone = MailSystemLib.GetInbox()[1]").unwrap();
        units.apply(&AnyMessage::MailRemoved(MailRemoved { mail_id: 7 }));
        rt.eval("t", "local m = MailSystemLib.GetInbox() \
            MailSystemLib.DeleteMultipleMessages({ m[2], Gone, m[1], m[2] })")
            .unwrap();
        assert_eq!(deleted(&units), [vec![5, 6]]);
        assert!(fired(&units).is_empty());
        // The inbox waits for 0x05A7.
        assert_eq!(units.inbox().mails().len(), 2);

        // Only mails no longer there: nothing is sent.
        rt.eval("t", "MailSystemLib.DeleteMultipleMessages({ Gone })").unwrap();
        assert!(deleted(&units).is_empty());
    }

    #[test]
    fn a_value_that_is_not_a_mail_aborts_the_call() {
        let (rt, units) = with_mails();
        units.set_clock(100_000);
        for list in ["{ MailSystemLib.GetInbox()[1], 'x' }", "{ 1 }", "{}", "'x'", "nil"] {
            rt.eval("t", &format!("MailSystemLib.DeleteMultipleMessages({list})")).unwrap();
        }
        assert!(deleted(&units).is_empty());
        assert!(fired(&units).is_empty());
        // None of those took from the rate limit: 51 deletes still pass in the window.
        for _ in 0..51 {
            rt.eval("t", "MailSystemLib.DeleteMultipleMessages({ MailSystemLib.GetInbox()[1] })").unwrap();
        }
        assert_eq!(deleted(&units).len(), 51);
        assert!(fired(&units).is_empty());
    }

    #[test]
    fn the_rate_limit_answers_mail_busy() {
        let (rt, units) = with_mails();
        units.set_clock(100_000);
        // The limit is shared with the other mail requests.
        for _ in 0..51 {
            rt.eval("t", "MailSystemLib.MarkMultipleMessagesAsRead({})").unwrap();
        }
        let _ = units.drain_requests();
        rt.eval("t", "MailSystemLib.DeleteMultipleMessages(MailSystemLib.GetInbox())").unwrap();
        assert!(deleted(&units).is_empty());
        assert_eq!(fired(&units), [("MailResult", vec![EventArg::Int(64)])]);

        units.set_clock(200_000);
        rt.eval("t", "MailSystemLib.DeleteMultipleMessages(MailSystemLib.GetInbox())").unwrap();
        assert_eq!(deleted(&units), [vec![7, 6, 5]]);
    }
}

/// `GetItemFromInventoryId` (`FUN_1406b46d0`): the item at `location << 8 | slot`.
mod inventory_item {
    use super::*;
    use openstar_lua::openstar_wire::{ItemAdd, ItemLocation, ItemRecord};

    fn add_item(units: &Units, guid: u64, item_id: u32, location: u16, slot: u32) {
        let location = ItemLocation { location, slot };
        let item = ItemRecord { item_guid: guid, item_id, location, ..Default::default() };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    }

    fn get(rt: &LuaRuntime, args: &str) -> String {
        let code = format!(
            "local function f(...) local i = ... return select('#', ...), i and i:GetItemId() or tostring(i) end \
             return f(MailSystemLib.GetItemFromInventoryId({args}))"
        );
        format!("{:?}", rt.eval("t", &code).unwrap())
    }

    #[test]
    fn items_by_inventory_id() {
        let (rt, units) = runtime();
        add_item(&units, 1, 111, 1, 3);
        add_item(&units, 2, 222, 0, 2);
        add_item(&units, 3, 333, 3, 1);
        // Location 1 slot 3, location 0 slot 2.
        assert_eq!(get(&rt, "0x103"), "MultiValue([Integer(1), Integer(111)])");
        assert_eq!(get(&rt, "2"), "MultiValue([Integer(1), Integer(222)])");
        // Nothing there, or a location the lookup does not search: nil.
        assert_eq!(get(&rt, "0x109"), r#"MultiValue([Integer(1), String("nil")])"#);
        assert_eq!(get(&rt, "0x301"), r#"MultiValue([Integer(1), String("nil")])"#);
        // A string or other value reads as id 0 (location 0, slot 0).
        assert_eq!(get(&rt, "'x'"), r#"MultiValue([Integer(1), String("nil")])"#);
        // No argument, -1 (0xffffffff), or location 0 with slot 0x1f and up: nothing is returned.
        assert_eq!(get(&rt, ""), r#"MultiValue([Integer(0), String("nil")])"#);
        assert_eq!(get(&rt, "nil"), r#"MultiValue([Integer(0), String("nil")])"#);
        assert_eq!(get(&rt, "-1"), r#"MultiValue([Integer(0), String("nil")])"#);
        assert_eq!(get(&rt, "0x1f"), r#"MultiValue([Integer(0), String("nil")])"#);
    }
}
