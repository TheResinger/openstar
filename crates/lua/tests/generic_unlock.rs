//! The generic unlock manager (`DAT_140c65910`): `GameLib.GetUnlocksForType` (`FUN_140708fd0`), 0x0981..0x0985 and
//! `GameLib.ConfirmPartialUnlock` (`FUN_140708960`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::generic_unlock::{GenericUnlockEntryRow, GenericUnlockSetRow, GenericUnlocks, RESULT_TEXTS};
use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountGenericUnlockAdded, AccountGenericUnlockSnapshot, AnyMessage, CharacterGenericUnlockAdded,
    CharacterGenericUnlockList, GenericUnlockResult, ItemAdd, ItemLocation, ItemRecord,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, ItemData, ItemLib, LuaRuntime, UnitState, Units};

fn entry(id: u32, unlock_type: i32, unlock_object: u32) -> GenericUnlockEntryRow {
    GenericUnlockEntryRow {
        id,
        description: format!("Unlock {id}"),
        sprite_icon: format!("Icon{id}"),
        sprite_preview: format!("Preview{id}"),
        unlock_type,
        unlock_object,
    }
}

fn set(id: u32, scope: u32, a: u32, b: u32) -> GenericUnlockSetRow {
    GenericUnlockSetRow { id, scope, entries: [a, 0, b, 0, 0, 0] }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // Type 3 holds objects 1 (entry 10) and 0 (entry 11); entry 13 repeats type 3 object 1 and is dropped.
    let entries = vec![entry(10, 3, 1), entry(11, 3, 0), entry(12, 5, 1), entry(13, 3, 1)];
    let sets = vec![set(100, 0, 10, 11), set(101, 1, 10, 12), set(102, 0, 999, 0)];
    let items = HashMap::from([(500, 100), (501, 101), (502, 102)]);
    let texts = RESULT_TEXTS.iter().zip(["Already", "Granted", "Invalid"]).map(|(&id, s)| (id, s.to_string()));
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_ui_texts(texts.collect())
            .with_generic_unlocks(GenericUnlocks::new(entries, sets, items)),
    );
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    for (guid, item_id) in [(1, 500), (2, 501), (3, 502), (4, 503)] {
        let location = ItemLocation { location: 0, slot: guid as u32 };
        let item = ItemRecord { item_guid: guid, item_id, location, ..ItemRecord::default() };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(ItemData::default()));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(ItemLib).unwrap();
    install_ingame_globals(rt.lua()).unwrap();
    rt.eval(
        "t",
        "GameLib = require 'GameLib' Item = require 'Item' Log = {} Obj = {} \
         function Obj:OnFloater(unit, text) Log[#Log + 1] = tostring(unit ~= nil) .. ':' .. text end \
         Apollo.RegisterEventHandler('GenericFloater', 'OnFloater', Obj)",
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

const LIST: &str = "local l = GameLib.GetUnlocksForType(...) if l == nil then return 'nil' end local out = {} \
    for _, e in ipairs(l) do out[#out + 1] = table.concat({e.eGenericUnlockType, e.strUnlockName, \
      tostring(e.bUnlocked), tostring(e.bAccountUnlocked), tostring(e.bCharacterUnlocked), e.strIconSprite, \
      e.strPreviewSprite}, ',') end \
    return table.concat(out, ' | ')";

fn list(rt: &LuaRuntime, unlock_type: i32) -> String {
    eval(rt, &format!("return (function(...) {LIST} end)({unlock_type})"))
}

#[test]
fn unlocks_by_type_in_object_order() {
    let (rt, units) = runtime();
    assert_eq!(list(&rt, 7), r#"String("nil")"#);
    assert_eq!(
        list(&rt, 3),
        r#"String("3,Unlock 11,false,false,false,Icon11,Preview11 | 3,Unlock 10,false,false,false,Icon10,Preview10")"#
    );
    // 0x0981 / 0x0982 set `+0x08`, which the native names bAccountUnlocked; 0x0983 / 0x0984 set `+0x04`
    // (bCharacterUnlocked). Unknown ids are ignored.
    units.apply(&AnyMessage::CharacterGenericUnlockList(CharacterGenericUnlockList { entry_ids: vec![11, 77] }));
    units.apply(&AnyMessage::AccountGenericUnlockAdded(AccountGenericUnlockAdded { entry_ids: vec![10] }));
    assert_eq!(
        list(&rt, 3),
        r#"String("3,Unlock 11,true,true,false,Icon11,Preview11 | 3,Unlock 10,true,false,true,Icon10,Preview10")"#
    );
    // The account snapshot replaces the `+0x04` flags.
    units.apply(&AnyMessage::AccountGenericUnlockSnapshot(AccountGenericUnlockSnapshot { entry_ids: vec![12] }));
    units.apply(&AnyMessage::CharacterGenericUnlockAdded(CharacterGenericUnlockAdded { entry_id: 10 }));
    assert_eq!(
        list(&rt, 3),
        r#"String("3,Unlock 11,true,true,false,Icon11,Preview11 | 3,Unlock 10,true,true,false,Icon10,Preview10")"#
    );
    assert_eq!(list(&rt, 5), r#"String("5,Unlock 12,true,false,true,Icon12,Preview12")"#);
}

#[test]
fn the_result_message_shows_a_floater_on_the_player() {
    let (rt, units) = runtime();
    for result_code in [0, 1, 2, 3] {
        units.apply(&AnyMessage::GenericUnlockResult(GenericUnlockResult { result_code }));
    }
    assert_eq!(log(&rt), r#"String("true:Already true:Granted true:Invalid")"#);
}

#[test]
fn confirm_partial_unlock_sends_or_answers() {
    let (rt, units) = runtime();
    let confirm = |slot: u32| {
        eval(&rt, &format!("GameLib.ConfirmPartialUnlock(Item.GetItemFromInventoryLoc({slot}))"));
        let sent = units.drain_requests().into_iter().filter_map(|r| match r {
            ClientRequest::ConfirmPartialUnlock(m) => Some(m.item_location.slot),
            _ => None,
        });
        (sent.collect::<Vec<_>>(), log(&rt))
    };
    let none = || r#"String("")"#.to_string();
    // Nothing held: the request goes out.
    assert_eq!(confirm(1), (vec![1], none()));
    // Every entry held at the set's scope: already acquired.
    units.apply(&AnyMessage::CharacterGenericUnlockList(CharacterGenericUnlockList { entry_ids: vec![10, 11] }));
    assert_eq!(confirm(1), (vec![], r#"String("true:Already")"#.to_string()));
    // Scope 1 counts any holding; entry 12 is not held yet.
    assert_eq!(confirm(2), (vec![2], none()));
    units.apply(&AnyMessage::AccountGenericUnlockAdded(AccountGenericUnlockAdded { entry_ids: vec![12] }));
    assert_eq!(confirm(2), (vec![], r#"String("true:Already")"#.to_string()));
    // A set with no known entries, an item with no set: invalid. No item: nothing.
    assert_eq!(confirm(3), (vec![], r#"String("true:Invalid")"#.to_string()));
    assert_eq!(confirm(4), (vec![], r#"String("true:Invalid")"#.to_string()));
    assert_eq!(confirm(9), (vec![], none()));
}
