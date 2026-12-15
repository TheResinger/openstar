//! `ChatSystemLib.GetEmotes` (`FUN_1407312b0`): the chat manager's emote commands, one per `Emotes.tbl` row.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{ChatSystemLib, LuaRuntime, Units};

fn runtime(emotes: &[&str]) -> LuaRuntime {
    let units = Units::new(Formulas::from_rows([])).with_emotes(emotes.iter().map(|s| s.to_string()).collect());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(units));
    rt.register(ChatSystemLib).unwrap();
    rt.eval("t", "ChatSystemLib = require 'ChatSystemLib'").unwrap();
    rt
}

const SHOW: &str = "local t = ChatSystemLib.GetEmotes() local s = #t .. ':' \
    for i, e in ipairs(t) do s = s .. '[' .. e .. ']' end return s";

#[test]
fn emotes_list_every_row_in_order() {
    // A row whose command has no text still has its (empty) entry.
    let rt = runtime(&["wave", "", "dance"]);
    assert_eq!(format!("{:?}", rt.eval("t", SHOW).unwrap()), r#"MultiValue([String("3:[wave][][dance]")])"#);
}

#[test]
fn emotes_are_empty_without_the_table() {
    let rt = runtime(&[]);
    assert_eq!(format!("{:?}", rt.eval("t", SHOW).unwrap()), r#"MultiValue([String("0:")])"#);
}
