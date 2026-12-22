//! The store's own environment (`openstar_lua::store_ui`, `spec/rules/store-ui.md`) beside the in-game one, over the
//! same units.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountCurrencyUpdate, AnyMessage, RewardTrackEntry, RewardTrackEntryUpdate, StoreCatalogHeader, StoreCatalogReady,
    StoreCategoryEntry, StoreError, StoreVirtualCurrencyPackage,
};
use openstar_lua::reward_track::RewardTrackTables;
use openstar_lua::store_ui::{self, StoreRequest};
use openstar_lua::{
    AccountItemLib, ClientRequest, GameInfo, GameLib, LuaRuntime, RewardTrackLib, StorefrontLib, Units,
};

const LOG_EVENTS: &str = "Log = {} Obj = {} \
    for _, name in ipairs({ 'OpenStore', 'StoreClosed', 'AccountInventoryWindowShow', 'OpenSignature', 'ShowInventory', \
        'StoreCatalogReady', 'StoreLinksRefresh', 'StoreError', 'AccountCurrencyChanged', 'RewardTrackActive' }) do \
        Obj[name] = function(_, a) Log[#Log + 1] = type(a) == 'number' and name .. a or name end \
        Apollo.RegisterEventHandler(name, name, Obj) \
    end \
    function Take() local s = table.concat(Log, ',') Log = {} return s end";

/// The in-game environment, the store's, and the units they share.
fn environments() -> (LuaRuntime, LuaRuntime, Rc<Units>) {
    let mut tables = RewardTrackTables::default();
    tables.add_track(9, 2, &[800]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_reward_track_tables(tables));
    let info = Rc::new(GameInfo::default());
    *info.character_names.borrow_mut() = vec!["Ann".into(), "Bo".into()];
    let build = |store: bool| {
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        if store {
            store_ui::mark(&rt);
        }
        rt.register(StorefrontLib).unwrap();
        rt.register(AccountItemLib { info: Some(Rc::clone(&info)) }).unwrap();
        rt.register(GameLib::new(Rc::clone(&info))).unwrap();
        rt.register(RewardTrackLib).unwrap();
        if store {
            store_ui::install_globals(&rt).unwrap();
        }
        rt.eval("t", "S = require 'StorefrontLib' A = require 'AccountItemLib' require 'GameLib'").unwrap();
        rt.eval("t", LOG_EVENTS).unwrap();
        rt
    };
    let (game, store) = (build(false), build(true));
    units.set_store_built(true);
    (game, store, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn category(id: u32, parent: u32, priority: u32, name: &str) -> StoreCategoryEntry {
    StoreCategoryEntry { name: name.into(), category_id: id, parent_id: parent, priority, displayable: true, ..Default::default() }
}

#[test]
fn a_request_opens_the_store_in_its_own_environment() {
    let (game, store, units) = environments();
    eval(&game, "GameLib.OpenAccountInventory()");
    assert_eq!(units.take_store_requests(), [StoreRequest::OpenAccountInventory]);
    assert_eq!(eval(&store, "return IsStoreOpen()"), "Boolean(false)");
    store_ui::carry_out(&store, StoreRequest::OpenAccountInventory);
    assert!(units.store_is_open());
    assert_eq!(eval(&store, "return Take()"), r#"String("OpenStore,AccountInventoryWindowShow")"#);
    assert_eq!(eval(&game, "return Take()"), r#"String("")"#);

    // Under another screen it is open, but `IsStoreOpen` says no.
    units.set_store_covered(true);
    assert_eq!(eval(&store, "return IsStoreOpen()"), "Boolean(false)");
    units.set_store_covered(false);
    assert_eq!(eval(&store, "return IsStoreOpen()"), "Boolean(true)");

    // Closing fires `StoreClosed` once.
    assert_eq!(eval(&store, "CloseStore() CloseStore() return Take(), IsStoreOpen()"), r#"String("StoreClosed") Boolean(false)"#);
    store_ui::carry_out(&store, StoreRequest::OpenSignature);
    assert_eq!(eval(&store, "return Take()"), r#"String("OpenStore,OpenSignature")"#);
}

#[test]
fn the_store_leaves_for_the_ingame_inventory() {
    let (game, store, units) = environments();
    store_ui::carry_out(&store, StoreRequest::Open);
    eval(&store, "Take() OpenInventory()");
    assert_eq!(eval(&store, "return Take()"), r#"String("StoreClosed")"#);
    game.fire_unit_events();
    assert_eq!(eval(&game, "return Take()"), r#"String("ShowInventory")"#);
    assert!(!units.store_is_open());

    // `GameLib.OpenFortunes` closes an open store.
    eval(&game, "GameLib.OpenFortunes()");
    assert_eq!(units.take_store_requests(), []);
    store_ui::carry_out(&store, StoreRequest::Open);
    eval(&game, "GameLib.OpenFortunes()");
    assert_eq!(units.take_store_requests(), [StoreRequest::Close]);
}

#[test]
fn each_event_goes_to_the_environments_the_client_fires_it_in() {
    let (game, store, units) = environments();
    let take = || {
        game.fire_unit_events();
        store.fire_store_events();
        (eval(&game, "return Take()"), eval(&store, "return Take()"))
    };
    let pair = |a: &str, b: &str| (format!("String({a:?})"), format!("String({b:?})"));

    assert!(units.apply(&AnyMessage::StoreCatalogReady(StoreCatalogReady {})));
    assert_eq!(take(), pair("StoreLinksRefresh", "StoreCatalogReady"));
    assert!(units.apply(&AnyMessage::StoreError(StoreError { error_code: 1 })));
    assert_eq!(take(), pair("", "StoreError1"));

    // A balance that did not change fires nothing.
    let update = AnyMessage::AccountCurrencyUpdate(AccountCurrencyUpdate { currency_type: 9, total: 69, ..Default::default() });
    assert!(units.apply(&update));
    // Throttled: it goes out after its interval.
    assert_eq!(take(), pair("", ""));
    units.set_clock(units.clock() + 200);
    assert_eq!(take(), pair("AccountCurrencyChanged", "AccountCurrencyChanged"));
    assert_eq!(eval(&store, "return S.GetBalance(9):GetAmount()"), "Integer(69)");
    assert!(units.apply(&update));
    units.set_clock(units.clock() + 200);
    assert_eq!(take(), pair("", ""));

    // The reward tracks' only while the store is open.
    let track = || {
        let entry = RewardTrackEntry { reward_track_id: 9, is_active: true, ..Default::default() };
        units.apply(&AnyMessage::RewardTrackEntryUpdate(RewardTrackEntryUpdate { track: entry }));
    };
    track();
    assert_eq!(take(), pair("RewardTrackActive2", ""));
    store_ui::carry_out(&store, StoreRequest::Open);
    eval(&store, "Take()");
    track();
    assert_eq!(take(), pair("RewardTrackActive2", "RewardTrackActive2"));

    // Without the environment its events are dropped.
    units.set_store_built(false);
    assert!(units.apply(&AnyMessage::StoreError(StoreError { error_code: 1 })));
    assert!(units.drain_store_events().is_empty());
}

#[test]
fn the_category_tree_comes_from_the_catalog_header() {
    let (_, store, units) = environments();
    assert_eq!(eval(&store, "return #S.GetCategoryTree(), S.GetOfferGroupsForCategory(76)"), "Integer(0) Nil");
    let header = StoreCatalogHeader {
        categories: vec![
            category(76, 0, 0, "Featured"),
            category(100, 26, 2, "Mounts"),
            category(101, 26, 1, "Bundles"),
            category(110, 100, 0, "Hoverboards"),
        ],
        real_currency: 2,
        packages: vec![StoreVirtualCurrencyPackage { package_id: 5, currency_amount: 400, real_price: 4.5, name: "Bag".into(), ..Default::default() }],
    };
    assert!(units.apply(&AnyMessage::StoreCatalogHeader(header)));
    assert_eq!(
        eval(
            &store,
            "local t = S.GetCategoryTree() \
             return #t, t[1].strName, t[2].strName, #t[1].tGroups, t[2].tGroups[1].nId, #S.GetOfferGroupsForCategory(76)"
        ),
        r#"Integer(2) String("Bundles") String("Mounts") Integer(0) Integer(110) Integer(0)"#
    );
    assert_eq!(
        eval(&store, "local p = S.GetVirtualCurrencyPackages()[1] return p.nPackageId, p.strPackageName, p.eRealCurrency, p.nPrice, p.nCount"),
        r#"Integer(5) String("Bag") Integer(2) Number(4.5) Integer(400)"#
    );
    assert_eq!(eval(&store, "return S.GetRealCurrency()"), "Integer(2)");
}

#[test]
fn the_store_asks_for_its_catalog_and_history() {
    let (_, store, units) = environments();
    assert!(units.apply(&AnyMessage::StoreCatalogReady(StoreCatalogReady {})));
    assert_eq!(eval(&store, "local was = S.IsStoreReady() S.RequestCatalog() return was, S.IsStoreReady()"), "Boolean(true) Boolean(false)");
    eval(&store, "S.RequestHistory()");
    let requests = units.drain_requests();
    assert!(matches!(&requests[..], [ClientRequest::StorefrontCatalog(m), ClientRequest::StorefrontHistory(_)] if m.language_id == 1));
}

#[test]
fn only_the_store_has_the_longer_libraries() {
    let (game, store, _) = environments();
    let get = "return S.PurchaseOffer ~= nil, S.CodeEnumStoreError ~= nil, A.ClaimPendingItemGroup ~= nil, CloseStore ~= nil";
    assert_eq!(eval(&game, get), "Boolean(false) Boolean(false) Boolean(false) Boolean(false)");
    assert_eq!(eval(&store, get), "Boolean(true) Boolean(true) Boolean(true) Boolean(true)");
    assert_eq!(eval(&store, "return S.CodeEnumStoreError.StoreDisabled, S.kSignatureGoodsCategoryId"), "Integer(1) Integer(214)");
    assert_eq!(eval(&store, "return table.concat(A.GetCharacterNames(), ',')"), r#"String("Ann,Bo")"#);
    // The notice shows until it is marked as seen.
    assert_eq!(
        eval(&store, "local was = S.ShouldShowStoreUiUpdateMessage() S.MarkStoreUiUpdateMessageSeen() return was, S.ShouldShowStoreUiUpdateMessage()"),
        "Boolean(true) Boolean(false)"
    );
    assert!(store.eval("t", "S.PurchaseOffer(1)").is_err());
}
