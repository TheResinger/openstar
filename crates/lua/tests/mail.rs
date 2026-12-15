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
