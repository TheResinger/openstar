//! `StorefrontLib.IsLinkValid` without a store catalog (`Signature` is -1; the other links are `StoreLink.tbl` ids).

use openstar_lua::store_ui::StoreRequest;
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

/// 0x0987 StoreCatalogReady sets `IsStoreReady` (`FUN_1404eadb0`) and fires `StoreLinksRefresh`; `StoreCatalogReady`
/// and 0x0989's `StoreCatalogUpdated` fire in the store's environment only.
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
    assert_eq!(ready(&rt), r#"MultiValue([Boolean(true), String("links ")])"#);
    assert!(units.apply(&AnyMessage::StoreCatalogUpdated(StoreCatalogUpdated {})));
    rt.fire_unit_events();
    assert_eq!(ready(&rt), r#"MultiValue([Boolean(true), String("links ")])"#);
}

/// `StorefrontLib.OpenLink` (`FUN_1404f16c0`) opens the store for `Signature` only, without a catalog, and fires
/// nothing in the in-game UI (the store's events go to its own Lua state).
#[test]
fn open_link_opens_the_store_for_signature_only() {
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::Units;

    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(StorefrontLib).unwrap();
    rt.eval("t", "S = require 'StorefrontLib' S.OpenLink(5) S.OpenLink()").unwrap();
    assert_eq!(units.take_store_requests(), []);
    rt.eval("t", "S.OpenLink(S.CodeEnumStoreLink and S.CodeEnumStoreLink.Signature or -1)").unwrap();
    assert_eq!(units.take_store_requests(), [StoreRequest::OpenSignature]);
    assert_eq!(units.take_store_requests(), []);
    assert_eq!(rt.fire_unit_events(), 0);
    assert!(rt.eval("t", "S.OpenLink('x')").is_err());
}

/// `GetBanners` (`FUN_1404f0db0`) lists no banner without the store's `data.json`, and `OpenStoreFromBannerLink`
/// (`FUN_1404f1650`) finds none to open.
#[test]
fn no_banners_without_the_store_data() {
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::Units;

    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(StorefrontLib).unwrap();
    rt.eval(
        "t",
        "S = require 'StorefrontLib' fired = false \
         H = { On = function() fired = true end } \
         Apollo.RegisterEventHandler('OpenStoreFromBanner', 'On', H)",
    )
    .unwrap();
    let got = rt.eval("t", "local b = S.GetBanners() S.OpenStoreFromBannerLink(3) return type(b), #b, fired").unwrap();
    rt.fire_unit_events();
    assert_eq!(format!("{got:?}"), r#"MultiValue([String("table"), Integer(0), Boolean(false)])"#);
    assert_eq!(units.take_store_requests(), []);
    assert!(rt.eval("t", "S.OpenStoreFromBannerLink({})").is_err());
}
