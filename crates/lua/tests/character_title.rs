//! The player's titles from 0x018B / 0x018A / 0x0189, `CharacterTitle` and the `Game.CharacterTitle` object.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, CharacterTitleChange, CharacterTitleEntry, CharacterTitleList, UnitTitleUpdate};
use openstar_lua::{CharacterTitleLib, ClientRequest, LuaRuntime, TitleRow, UnitState, Units};

fn row(category: u32, title: &str, lifetime_seconds: u32, flags: u32, schedule: u32) -> TitleRow {
    TitleRow { category, name: String::new(), title: title.into(), lifetime_seconds, flags, schedule }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let rows = HashMap::from([
        (1, row(1, "$n(self) the Bold", 0, 0, 0)),
        // Lasts 10 s; listed only while usable.
        (2, row(1, "Brief", 10, 4, 0)),
        // Scheduled: usable only with the second bit.
        (3, row(2, "Seasonal", 0, 4, 7)),
        // Its category has no row.
        (4, row(9, "Lost", 0, 0, 0)),
    ]);
    let categories = HashMap::from([(1, "Deeds".to_string()), (2, "Events".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_titles(rows, categories));
    units.insert(1, UnitState { kind: 20, name: "Ana".into(), ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CharacterTitleLib).unwrap();
    rt.eval(
        "t",
        "T = require 'CharacterTitle' Log = {} Obj = {} \
         for _, e in ipairs({'PlayerTitleUpdate', 'PlayerTitleChange', 'UnitTitleChanged'}) do \
           Obj['On' .. e] = function() Log[#Log + 1] = e end Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ' ') Log = {} return s")
}

const LIST: &str = "local s = {} for _, t in ipairs(T.GetAvailableTitles()) do \
    s[#s + 1] = t:GetTitle() .. '/' .. t:GetCategory() .. '/' .. tostring(T.CanUseTitle(t)) end return table.concat(s, ';')";

fn entry(title_id: u16, flag_04: bool, revoked: bool, lifetime_remaining_ms: u32) -> CharacterTitleEntry {
    CharacterTitleEntry { title_id, flag_04, revoked, lifetime_remaining_ms }
}

#[test]
fn the_list_shows_usable_titles_and_those_without_flag_4() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return #T.GetAvailableTitles()"), "Integer(0)");
    units.set_clock(1000);
    let list = vec![entry(1, false, false, 0), entry(2, false, false, 5000), entry(3, false, false, 0), entry(4, false, false, 0)];
    units.apply(&AnyMessage::CharacterTitleList(CharacterTitleList { titles: list }));
    assert_eq!(log(&rt), r#"String("PlayerTitleUpdate")"#);
    // Title 3 is scheduled without the second bit, and title 4 has no category.
    assert_eq!(eval(&rt, LIST), r#"String("Ana the Bold/Deeds/true;Brief/Deeds/true")"#);
    // Title 2's lifetime runs out.
    units.set_clock(6000);
    assert_eq!(eval(&rt, LIST), r#"String("Ana the Bold/Deeds/true")"#);
    // A revoke leaves title 1 listed (no flag 4) but unusable.
    units.apply(&AnyMessage::CharacterTitleChange(CharacterTitleChange { title_id: 1, alt_alert_text: false, revoked: true }));
    assert_eq!(eval(&rt, LIST), r#"String("Ana the Bold/Deeds/false")"#);
    // A grant writes the entry afresh.
    units.apply(&AnyMessage::CharacterTitleChange(CharacterTitleChange { title_id: 1, alt_alert_text: false, revoked: false }));
    assert_eq!(eval(&rt, LIST), r#"String("Ana the Bold/Deeds/true")"#);
    // The scheduled title with its second bit.
    units.apply(&AnyMessage::CharacterTitleList(CharacterTitleList { titles: vec![entry(3, false, true, 0)] }));
    assert_eq!(eval(&rt, LIST), r#"String("Seasonal/Events/true")"#);
}

#[test]
fn setting_and_reading_the_active_title() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::CharacterTitleList(CharacterTitleList { titles: vec![entry(1, false, false, 0)] }));
    log(&rt);
    eval(&rt, "local t = T.GetAvailableTitles()[1] T.SetTitle(t) T.SetTitle(nil)");
    let sent: Vec<u16> = units
        .drain_requests()
        .into_iter()
        .filter_map(|r| match r {
            ClientRequest::SetCharacterTitle(m) => Some(m.title_id),
            _ => None,
        })
        .collect();
    assert_eq!(sent, vec![1, 0]);
    let active = "return T.IsActiveTitle(T.GetAvailableTitles()[1])";
    assert_eq!(eval(&rt, active), "Boolean(false)");
    units.apply(&AnyMessage::UnitTitleUpdate(UnitTitleUpdate { unit_id: 1, title_id: 1 }));
    assert_eq!(log(&rt), r#"String("PlayerTitleChange")"#);
    assert_eq!(eval(&rt, active), "Boolean(true)");
    assert_eq!(eval(&rt, "local a = T.GetAvailableTitles() return a[1] == T.GetAvailableTitles()[1], T.is(a[1]), T.is(1)"), "Boolean(true) Boolean(true) Boolean(false)");
    units.insert(2, UnitState { kind: 20, ..Default::default() });
    units.apply(&AnyMessage::UnitTitleUpdate(UnitTitleUpdate { unit_id: 2, title_id: 3 }));
    assert_eq!(log(&rt), r#"String("UnitTitleChanged")"#);
}

#[test]
fn a_units_title_text_uses_the_name_format_with_the_unit() {
    use openstar_lua::{GameInfo, GameLib};
    let rows = HashMap::from([(5, TitleRow { category: 1, name: "$n(self) of Thayd".into(), ..Default::default() })]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_titles(rows, HashMap::new()));
    units.insert(1, UnitState { kind: 20, name: "Ana".into(), ..Default::default() });
    units.insert(2, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib' P = GameLib.GetPlayerUnit() U2 = GameLib.GetUnitById(2)").unwrap();
    let read = "return P:GetTitle(), P:GetTitleOrName()";
    assert_eq!(eval(&rt, read), r#"Nil String("Ana")"#);
    units.apply(&AnyMessage::UnitTitleUpdate(UnitTitleUpdate { unit_id: 1, title_id: 5 }));
    assert_eq!(eval(&rt, read), r#"String("Ana of Thayd") String("Ana of Thayd")"#);
    // A title without a row has empty text.
    units.apply(&AnyMessage::UnitTitleUpdate(UnitTitleUpdate { unit_id: 1, title_id: 9 }));
    assert_eq!(eval(&rt, read), r#"String("") String("")"#);
    // An unnamed unit does not take the title.
    units.apply(&AnyMessage::UnitTitleUpdate(UnitTitleUpdate { unit_id: 2, title_id: 5 }));
    assert_eq!(eval(&rt, "return U2:GetTitle(), U2:GetTitleOrName()"), r#"Nil String("")"#);
}
