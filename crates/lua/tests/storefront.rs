//! `StorefrontLib.IsLinkValid` without a store catalog (`Signature` is -1; the other links are `StoreLink.tbl` ids).

use openstar_lua::{LuaRuntime, StorefrontLib};

#[test]
fn only_signature_is_valid_without_a_catalog() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(StorefrontLib).unwrap();
    let got = rt
        .eval(
            "t",
            "local S = require 'StorefrontLib' \
             return S.IsLinkValid(-1), S.IsLinkValid(5)",
        )
        .unwrap();
    assert_eq!(format!("{got:?}"), "MultiValue([Boolean(true), Boolean(false)])");
}

/// 0x0987 StoreCatalogReady sets `IsStoreReady` (`FUN_1404eadb0`) and fires its events; 0x0989 marks the catalog
/// dirty and fires `StoreCatalogUpdated`.
#[test]
fn the_catalog_ready_message_makes_the_store_ready() {
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{AnyMessage, StoreCatalogReady, StoreCatalogUpdated};
    use openstar_lua::Units;

    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(StorefrontLib).unwrap();
    rt.eval(
        "t",
        "S = require 'StorefrontLib' seen = '' \
         H = {} \
         function H:Ready() seen = seen .. 'ready ' end \
         function H:Links() seen = seen .. 'links ' end \
         function H:Updated() seen = seen .. 'updated ' end \
         Apollo.RegisterEventHandler('StoreCatalogReady', 'Ready', H) \
         Apollo.RegisterEventHandler('StoreLinksRefresh', 'Links', H) \
         Apollo.RegisterEventHandler('StoreCatalogUpdated', 'Updated', H)",
    )
    .unwrap();
    let ready = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return S.IsStoreReady(), seen").unwrap());
    assert_eq!(ready(&rt), r#"MultiValue([Boolean(false), String("")])"#);
    assert!(units.apply(&AnyMessage::StoreCatalogReady(StoreCatalogReady {})));
    rt.fire_unit_events();
    assert_eq!(ready(&rt), r#"MultiValue([Boolean(true), String("ready links ")])"#);
    assert!(units.apply(&AnyMessage::StoreCatalogUpdated(StoreCatalogUpdated {})));
    rt.fire_unit_events();
    assert_eq!(ready(&rt), r#"MultiValue([Boolean(true), String("ready links updated ")])"#);
}
