//! The in-game store's environment (`FUN_140434a00`, world `+0x7fe0`): its own Lua state and window tree beside the
//! in-game ones, built with the world, where the protected `Storefront` and `AccountInventory` addons run
//! (`spec/rules/store-ui.md`). The window's state, its requests and its events are kept in [`Units`]; the host owns
//! the Lua state and carries the requests out with [`carry_out`].
//!
//! In game, `GameLib.OpenStore`, `GameLib.OpenAccountInventory` and `StorefrontLib.OpenLink` open it. Their events
//! (`OpenStore`, `AccountInventoryWindowShow`, `OpenSignature`) fire on the store's UI manager only, so no in-game
//! handler sees them. They are queued as [`StoreRequest`]s.
//!
//! Besides the in-game libraries the state has a longer `StorefrontLib` (42 natives, `0x140b69c60`), a longer
//! `AccountItemLib` (`0x140b69660`) and seven globals of its own ([`install_globals`]). [`mark`] tells the libraries
//! which state they are built for.
//!
//! **PROVISIONAL**: the state here has every in-game library and global, more than the client registers. Purchases,
//! gifts, claims and the web links are not built: their natives raise errors naming them.

use std::cell::{Cell, RefCell};

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{StoreCatalogHeader, StoreCategoryEntry, StorefrontCatalogRequest, StorefrontHistoryRequest};

use crate::catalog::{set_constants, unimplemented, Const};
use crate::host::{host, CVar};
use crate::money::Money;
use crate::runtime::LuaRuntime;
use crate::ui_event::{EventArg, UiEvent};
use crate::unit::{units, ClientRequest, Units};

/// The store's strata, in the order `FUN_140434a00` creates them.
pub const STORE_STRATA: &[&str] = &["StoreDialogs", "DefaultStratum"];

/// The store's addons, in the order `FUN_140434a00` adds them.
pub const STORE_ADDONS: &[&str] =
    &["UI/Util", "UI/ProtectedAddons/Storefront", "UI/ProtectedAddons/AccountInventory", "UI/ToolTips"];

/// The console variable behind the "We've updated the In-Game Store!" notice.
const SHOW_UPDATES_CVAR: &str = "ui.store.showUpdatesDialog";

/// `StorefrontLib.kSignatureGoodsCategoryId` and `kProtobucksCategoryId` (`FUN_1404f2860`).
const SIGNATURE_GOODS_CATEGORY: i64 = 214;
const PROTOBUCKS_CATEGORY: i64 = 216;

/// The category the tree hangs from (`FUN_1404eae60`; 51 on the test realms, whose flag is not modelled).
const ROOT_CATEGORY: u32 = 26;

/// `GameFormula.tbl` 1275: the mannequins' creatures (`FUN_1404ef6d0`).
const MANNEQUIN_FORMULA: u32 = 0x4fb;
/// `GameFormula.tbl` 1320: `dataint0` is the featured category (`FUN_1404f1a30`; `dataint01` on the test realms).
const FEATURED_FORMULA: u32 = 0x528;

/// What opens or closes the store from the in-game environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreRequest {
    /// `GameLib.OpenStore` (`FUN_1403fa490`): `OpenStore`.
    Open,
    /// `GameLib.OpenAccountInventory` (`FUN_1407086c0`): `OpenStore`, then `AccountInventoryWindowShow`.
    OpenAccountInventory,
    /// `StorefrontLib.OpenLink(Signature)` (`FUN_1403fa610`): `OpenStore`, then `OpenSignature`.
    OpenSignature,
    /// `GameLib.OpenFortunes` (`FUN_1403fa280`), which leaves an open store.
    Close,
}

/// The store window as the client keeps it at world `+0x7fe0`.
#[derive(Debug, Default)]
pub struct StoreUi {
    /// The environment exists (`world + 0x7fe0` and its `+0x18`); without one its events are dropped.
    built: Cell<bool>,
    /// The screen's state (`+0x28`): 3 open, 4 closed.
    open: Cell<bool>,
    /// A screen lies above it (the `+0x20` chain has one not in state 4).
    covered: Cell<bool>,
    requests: RefCell<Vec<StoreRequest>>,
    events: RefCell<Vec<UiEvent>>,
}

/// Which UI managers an event the client fires in the world goes to.
enum Route {
    /// The in-game one (`world + 0x7340`).
    InGame,
    /// The store's one only (`*(world + 0x7fe0) + 0x60`).
    Store,
    /// Both, under the store's name for it.
    Both(&'static str),
    /// Both, the store's only while it is open.
    WhileOpen,
}

fn route(event: &str) -> Route {
    match event {
        "StoreCatalogReady" | "StoreCatalogUpdated" | "StoreError" => Route::Store,
        "AccountPendingItemsUpdate" => Route::Both("AccountPendingItemsUpdate"),
        "AccountItemUpdate" => Route::Both("AccountItemUpdate"),
        "AccountInventoryUpdate" => Route::Both("AccountInventoryUpdate"),
        "AccountCurrencyChanged" => Route::Both("AccountCurrencyChanged"),
        "PremiumTierChanged" => Route::Both("PremiumTierChanged"),
        // FUN_1403d202d tells the store of a character's entitlement with the account's event (FUN_1404356b0).
        "AccountEntitlementUpdate" | "CharacterEntitlementUpdate" => Route::Both("AccountEntitlementUpdate"),
        // FUN_1404d13a0 / FUN_140435810.
        "RewardTrackUpdated" | "RewardTrackActive" => Route::WhileOpen,
        _ => Route::InGame,
    }
}

impl Units {
    /// Whether the store window is open (`+0x28` is not 4).
    pub fn store_is_open(&self) -> bool {
        self.store_ui.open.get()
    }

    /// `StorefrontLib.IsStoreReady`: the catalog has arrived.
    pub fn store_ready(&self) -> bool {
        self.store.get().ready
    }

    /// Tells the store whether another screen lies over it, for `IsStoreOpen`.
    pub fn set_store_covered(&self, covered: bool) {
        self.store_ui.covered.set(covered);
    }

    /// The store's environment was built, or is gone: a new one starts closed, with nothing queued.
    pub fn set_store_built(&self, built: bool) {
        self.store_ui.built.set(built);
        self.store_ui.open.set(false);
        self.store_ui.events.borrow_mut().clear();
    }

    /// Asks the host to open or close the store.
    pub fn request_store(&self, request: StoreRequest) {
        self.store_ui.requests.borrow_mut().push(request);
    }

    /// What was asked since the last call, oldest first.
    pub fn take_store_requests(&self) -> Vec<StoreRequest> {
        std::mem::take(&mut *self.store_ui.requests.borrow_mut())
    }

    /// Takes the events queued for the store's environment, oldest first.
    pub fn drain_store_events(&self) -> Vec<UiEvent> {
        std::mem::take(&mut *self.store_ui.events.borrow_mut())
    }

    /// Hands `event` to the store's environment if the client fires it there; returns whether the in-game one gets it.
    pub(crate) fn queue_store_event(&self, event: &UiEvent) -> bool {
        let (name, in_game) = match route(event.name) {
            Route::InGame => return true,
            Route::Store => (event.name, false),
            Route::Both(name) => (name, true),
            Route::WhileOpen if !self.store_is_open() => return true,
            Route::WhileOpen => (event.name, true),
        };
        if self.store_ui.built.get() {
            self.store_ui.events.borrow_mut().push(UiEvent { name, ..event.clone() });
        }
        in_game
    }

    /// `FUN_14044db80` / `StorefrontLib.RequestCatalog` (`FUN_1404eae10`): the store is not ready until the answer
    /// (0x0988, 0x098B, 0x0987, or 0x098A) comes. The language is the string table's id: en-US, 1.
    pub fn request_store_catalog(&self) {
        let flags = self.store.get();
        self.store.set(crate::storefront::StoreFlags { ready: false, ..flags });
        self.push_request(ClientRequest::StorefrontCatalog(StorefrontCatalogRequest { language_id: 1 }));
    }
}

/// The marker of the store's Lua state.
struct StoreState;

/// Marks `rt` as the store's state. Call before registering its libraries.
pub fn mark(rt: &LuaRuntime) {
    rt.lua().set_app_data(StoreState);
}

/// Whether `lua` is the store's state.
pub(crate) fn is_store(lua: &Lua) -> bool {
    lua.app_data_ref::<StoreState>().is_some()
}

fn fire(lua: &Lua, event: &str) {
    host(lua).fire(lua, event, &MultiValue::new());
}

/// Closes the store (`CloseStore`, `FUN_1404361b0`): state 4, then `StoreClosed` in its environment
/// (`FUN_1404351e0`). Nothing when it is closed already.
fn close(lua: &Lua, u: &Units) {
    if u.store_ui.open.replace(false) {
        fire(lua, "StoreClosed");
    }
}

/// Carries `request` out in the store's environment `rt`. The state is open before `OpenStore` fires
/// (`FUN_1403fa490`).
pub fn carry_out(rt: &LuaRuntime, request: StoreRequest) {
    let lua = rt.lua();
    let Some(u) = units(lua) else { return };
    let then = match request {
        StoreRequest::Close => return close(lua, &u),
        StoreRequest::Open => None,
        StoreRequest::OpenAccountInventory => Some("AccountInventoryWindowShow"),
        StoreRequest::OpenSignature => Some("OpenSignature"),
    };
    u.store_ui.open.set(true);
    fire(lua, "OpenStore");
    if let Some(event) = then {
        fire(lua, event);
    }
}

/// The globals `FUN_140434a00` gives the state besides `String_GetWeaselString` and `Event_FireGenericEvent`, which
/// it shares with the in-game one: `CloseStore`, `IsStoreOpen`, and the three that close the store and then open an
/// in-game window. Call after the in-game globals.
pub fn install_globals(rt: &LuaRuntime) -> mlua::Result<()> {
    let lua = rt.lua();
    let g = lua.globals();
    // 0x1404361b0.
    g.raw_set(
        "CloseStore",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                close(lua, &u);
            }
            Ok(())
        })?,
    )?;
    // 0x1404361d0: open, with every screen above it closed.
    g.raw_set(
        "IsStoreOpen",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.store_is_open() && !u.store_ui.covered.get())))?,
    )?;
    // 0x140435870 / 0x1404358c0: close, then fire the event in the in-game environment.
    for (name, event) in [("OpenAccountInventory", "AccountInventoryWindowShow"), ("OpenInventory", "ShowInventory")] {
        g.raw_set(
            name,
            lua.create_function(move |lua, ()| {
                if let Some(u) = units(lua) {
                    close(lua, &u);
                    u.fire(event, vec![]);
                }
                Ok(())
            })?,
        )?;
    }
    // 0x140435910: close, then FUN_1403fa280, whose Fortunes screen is not built.
    g.raw_set(
        "OpenFortunes",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                close(lua, &u);
            }
            Ok(())
        })?,
    )
}

use Const::{Int, Table as Enum};

/// The constants `FUN_1404f2860` sets on the store's `StorefrontLib`; `CodeEnumStoreLink` is the in-game library's.
const CONSTANTS: &[(&str, Const)] = &[
    ("kSignatureGoodsCategoryId", Int(SIGNATURE_GOODS_CATEGORY)),
    ("kProtobucksCategoryId", Int(PROTOBUCKS_CATEGORY)),
    (
        "CodeEnumClaimItemState",
        Enum(&[("CanClaim", Int(0)), ("CharacterMaxed", Int(1)), ("AccountMaxed", Int(2)), ("AccountMaxedWithPending", Int(3))]),
    ),
    // 0x140c33cb0.
    (
        "CodeEnumStoreDisplayInfoDisplayType",
        Enum(&[
            ("None", Int(0)),
            ("Creature", Int(1)),
            ("Decor", Int(2)),
            ("Mannequin", Int(3)),
            ("Mount", Int(4)),
            ("CustomMannequin", Int(5)),
        ]),
    ),
    // 0x140c31960.
    (
        "CodeEnumBannerLocation",
        Enum(&[("RotatingBannerLocation", Int(0)), ("UpperRightBannerLocation", Int(1)), ("LowerRightBannerLocation", Int(2))]),
    ),
    (
        "BannerPageType",
        Enum(&[
            ("Product", Int(0)),
            ("SearchTerm", Int(1)),
            ("Category", Int(2)),
            ("BrowserLink", Int(3)),
            ("OfferGroup", Int(4)),
            ("Signature", Int(6)),
        ]),
    ),
    ("CodeEnumRealCurrency", Enum(&[("USD", Int(0)), ("GBP", Int(1)), ("EUR", Int(2))])),
    (
        "CodeEnumStoreDisplayFlag",
        Enum(&[("New", Int(1)), ("Recommended", Int(2)), ("Popular", Int(4)), ("LimitedTime", Int(8))]),
    ),
    ("CodeEnumStoreDiscountType", Enum(&[("None", Int(0)), ("Fixed", Int(1)), ("Percentage", Int(2))])),
    // 0x140c36bf0.
    (
        "CodeEnumStoreError",
        Enum(&[
            ("CatalogUnavailable", Int(0)),
            ("StoreDisabled", Int(1)),
            ("InvalidOffer", Int(2)),
            ("InvalidPrice", Int(3)),
            ("GenericFail", Int(4)),
            ("PurchasePending", Int(5)),
            ("PgWs_CartFraudFailure", Int(6)),
            ("PgWs_CartPaymentFailure", Int(7)),
            ("PgWs_InvalidCCExpirationDate", Int(8)),
            ("PgWs_InvalidCreditCardNumber", Int(9)),
            ("PgWs_CreditCardExpired", Int(10)),
            ("PgWs_CreditCardDeclined", Int(11)),
            ("PgWs_CreditFloorExceeded", Int(12)),
            ("PgWs_InventoryStatusFailure", Int(13)),
            ("PgWs_PaymentPostAuthFailure", Int(14)),
            ("PgWs_SubmitCartFailed", Int(15)),
            ("PurchaseVelocityLimit", Int(16)),
            ("MissingItemEntitlement", Int(17)),
            ("IneligibleGiftRecipient", Int(18)),
            ("CannotUseOffer", Int(19)),
            ("MissingEntitlement", Int(20)),
            ("CannotGiftOffer", Int(21)),
        ]),
    ),
    (
        "CodeEnumModelSequence",
        Enum(&[
            ("APState0Idle", Int(1118)),
            ("APState1Idle", Int(1120)),
            ("APState2Idle", Int(1122)),
            ("PistolsReady", Int(326)),
            ("ClawsReady", Int(1155)),
            ("HeavyGunReady", Int(7183)),
            ("TwoHReady", Int(86)),
            ("EsperReady", Int(1397)),
            ("ShockPaddlesReady", Int(1318)),
            ("PistolsStand", Int(452)),
            ("ClawsStand", Int(1151)),
            ("TwoHGunStand", Int(707)),
            ("TwoHStand", Int(94)),
            ("DefaultStand", Int(150)),
            ("ShockPaddlesStand", Int(1322)),
            ("DefaultStartScreenLoop01", Int(5612)),
            ("DefaultExileStartScreenLoop01", Int(7724)),
            ("DefaultDominionStartScreenLoop01", Int(7723)),
        ]),
    ),
    // 0x140c318a0.
    ("CodeEnumPurchaseResultDisplayType", Enum(&[("Default", Int(0)), ("VIPSubscription", Int(1)), ("NothingToClaim", Int(2))])),
    ("CodeEnumStoreItemType", Enum(&[("GameItem", Int(0)), ("Subscription", Int(1))])),
    ("CodeEnumEntitlementScope", Enum(&[("None", Int(0)), ("Character", Int(1)), ("Account", Int(2))])),
    (
        "CodeEnumLegalLink",
        Enum(&[("ToS", Int(0)), ("PrivacyPolicy", Int(1)), ("LegalNotice", Int(2)), ("PrivacyRights", Int(3)), ("Cookies", Int(4))]),
    ),
];

/// The store's `StorefrontLib` natives not built, with their client addresses.
const UNBUILT: &[(&str, u64)] = &[
    ("PurchaseOffer", 0x1404f1150),
    ("PurchaseVirtualCurrencyPackage", 0x1404f1470),
    ("CompleteOrderVirtualCurrencyPackage", 0x1404f1550),
    ("RedirectToAccountSettings", 0x1404f18f0),
    ("RedirectToSignatureOffer", 0x1404f1900),
    ("RedirectToLegalLink", 0x1404f1930),
    ("GetLinkInfo", 0x1404f1730),
];

/// The children of `parent` by priority (`FUN_1404f44e0` with `LAB_140450ab0`, unsigned and ascending), out of the
/// manager's list, which is in id order (`FUN_14044c170`). **PROVISIONAL**: equal priorities stay in id order.
fn children(catalog: &StoreCatalogHeader, parent: u32) -> Vec<&StoreCategoryEntry> {
    let mut out: Vec<_> = catalog.categories.iter().filter(|c| c.parent_id == parent).collect();
    out.sort_by_key(|c| (c.priority, c.category_id));
    out
}

/// A category's table (`FUN_1404eae60`). No offer is kept, so `nOfferCount` is 0.
fn category_table(lua: &Lua, c: &StoreCategoryEntry) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nId", c.category_id)?;
    t.set("strName", c.name.to_string_lossy())?;
    t.set("strDescription", c.description.to_string_lossy())?;
    t.set("bDisplayable", c.displayable)?;
    t.set("nOfferCount", 0)?;
    Ok(t)
}

/// Adds what the store's `StorefrontLib` has over the in-game one (`FUN_1404f2860`). The offers (0x098B) are not
/// kept, so every category is empty and every offer unknown.
pub(crate) fn add_storefront_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    set_constants(lua, t, CONSTANTS)?;
    // 0x1404ead80: the realm's test flag (client `+0x16e8`, `+0x04` & 1). PROVISIONAL: not modelled.
    t.set("GetIsPTR", lua.create_function(|_, ()| Ok(false))?)?;
    // 0x1404eade0.
    t.set("IsStoreCatalogDirty", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.store.get().dirty)))?)?;
    // 0x1404eae10.
    t.set(
        "RequestCatalog",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.request_store_catalog();
            }
            Ok(())
        })?,
    )?;
    // 0x1404eae60: the root's children, each with its own as `tGroups`.
    t.set(
        "GetCategoryTree",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let catalog = u.store_catalog.borrow();
            for c in children(&catalog, ROOT_CATEGORY) {
                let row = category_table(lua, c)?;
                let groups = lua.create_table()?;
                for g in children(&catalog, c.category_id) {
                    groups.push(category_table(lua, g)?)?;
                }
                row.set("tGroups", groups)?;
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    // 0x1404ebe50: nil for a category the catalog does not have.
    t.set(
        "GetOfferGroupsForCategory",
        lua.create_function(|lua, (id, _sort, _filter): (Option<i64>, Value, Value)| {
            let known = units(lua).is_some_and(|u| {
                u.store_catalog.borrow().categories.iter().any(|c| Some(i64::from(c.category_id)) == id)
            });
            known.then(|| lua.create_table()).transpose()
        })?,
    )?;
    // 0x1404ec560 and 0x1404efb10 (0x098E is not kept).
    for name in ["GetOfferGroupsForSearchStr", "GetPurchaseHistory"] {
        t.set(name, lua.create_function(|lua, _: MultiValue| lua.create_table())?)?;
    }
    // 0x1404f04f0: 0x0988's packages.
    t.set(
        "GetVirtualCurrencyPackages",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let catalog = u.store_catalog.borrow();
            for p in &catalog.packages {
                let row = lua.create_table()?;
                row.set("nPackageId", p.package_id)?;
                row.set("strPackageName", p.name.to_string_lossy())?;
                row.set("eRealCurrency", catalog.real_currency)?;
                row.set("nPrice", p.real_price)?;
                row.set("nCount", p.currency_amount)?;
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    // Nil for an offer, group, link, flair or banner the store does not know: 0x1404ecf40, 0x1404ed920, 0x1404ee970,
    // 0x1404eeec0, 0x1404ef570, 0x1404f1ba0 and 0x1404f1e50 (no category 216). PROVISIONAL: `StoreDisplayInfo.tbl`
    // and the flair an item unlocks are not read, which only the offers' previews ask for.
    for name in [
        "GetOfferGroupInfo",
        "GetOfferInfo",
        "GetStoreTutorialOffer",
        "GetStoreDisplayInfo",
        "GetPetFlairUnlockedFromItem",
        "GetBannerById",
        "GetProtobucksOffers",
    ] {
        t.set(name, lua.create_function(|_, _: MultiValue| Ok(Value::Nil))?)?;
    }
    // Nothing to do: the banners' HTTP `data.json` (0x1404f1d30, 0x1404f1050), Steam (0x1404f1db0) and the
    // telemetry (0x1404f2300, 0x1404f2330, 0x1404f2360, 0x1404f2420, 0x1404f24b0).
    for name in [
        "RequestBanners",
        "OpenBannerBrowserLink",
        "RedirectToSteamNCoinPurchase",
        "TopupOpen",
        "TopupClosed",
        "BannerClicked",
        "CategoryClicked",
        "StoreSearched",
    ] {
        t.set(name, lua.create_function(|_, _: MultiValue| Ok(()))?)?;
    }
    // 0x1404ef6d0.
    t.set(
        "GetMannequins",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            for (i, name) in
                ["nFemaleMannequinCreatureId", "nMaleMannequinCreatureId", "nWeaponMannequinCreatureId"].into_iter().enumerate()
            {
                out.set(name, units(lua).map_or(0, |u| u.formulas().int(MANNEQUIN_FORMULA, i, 0)))?;
            }
            Ok(out)
        })?,
    )?;
    // 0x1404e5640, `AccountItemLib.GetAccountCurrency`'s native.
    t.set(
        "GetBalance",
        lua.create_function(|lua, currency: i32| {
            let amount = units(lua).map_or(0, |u| u.wallet().account_currency(currency));
            Ok(Money::account(currency, amount as i64))
        })?,
    )?;
    // 0x1404f1a30.
    t.set(
        "GetFeaturedCategoryId",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.formulas().int(FEATURED_FORMULA, 0, 0))))?,
    )?;
    // 0x1404f1d50.
    t.set(
        "RequestHistory",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.push_request(ClientRequest::StorefrontHistory(StorefrontHistoryRequest {}));
            }
            Ok(())
        })?,
    )?;
    // 0x1404f1d80.
    t.set("IsSteam", lua.create_function(|_, ()| Ok(false))?)?;
    // 0x1404f1de0 / 0x1404f1e20.
    t.set(
        "ShouldShowStoreUiUpdateMessage",
        lua.create_function(|lua, ()| {
            Ok(!matches!(host(lua).cvars.borrow().value(SHOW_UPDATES_CVAR), Some(CVar::Bool(false))))
        })?,
    )?;
    t.set(
        "MarkStoreUiUpdateMessageSeen",
        lua.create_function(|lua, ()| {
            host(lua).cvars.borrow_mut().set(SHOW_UPDATES_CVAR, CVar::Bool(false));
            Ok(())
        })?,
    )?;
    // 0x1404f22d0: 0x0988's `real_currency`.
    t.set(
        "GetRealCurrency",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.store_catalog.borrow().real_currency)))?,
    )?;
    for &(name, addr) in UNBUILT {
        t.set(name, unimplemented(lua, "StorefrontLib", name, addr)?)?;
    }
    Ok(())
}

/// The premium currency bought with real money (`FUN_1404e7c90`, 7 for the premium system 0, else 19).
const EXTERNAL_CURRENCY: u32 = 19;

/// Adds what the store's `AccountItemLib` has over the in-game one (`0x140b69660`).
pub(crate) fn add_account_item_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetExternalCurrency", lua.create_function(|_, ()| Ok(EXTERNAL_CURRENCY))?)?;
    // 0x1404e5460: a C.R.E.D.D. among the operations sent and not answered. None is sent here.
    t.set("IsRedeemCREDDInProgress", lua.create_function(|_, ()| Ok(false))?)?;
    for (name, addr) in [
        ("RedeemCREDD", 0x1404e5410),
        ("ClaimPendingItemGroup", 0x1404e5050),
        ("TakeAccountItem", 0x1404e50f0),
        ("GiftPendingItemGroupToCharacter", 0x1404e5190),
        ("GiftPendingItemGroupToAccount", 0x1404e52d0),
    ] {
        t.set(name, unimplemented(lua, "AccountItemLib", name, addr)?)?;
    }
    Ok(())
}

/// `StoreError(eError)` (0x098A, `FUN_14044cea0`).
pub(crate) fn store_error(u: &Units, code: u8) {
    u.fire("StoreError", vec![EventArg::Int(code.into())]);
}
