//! `StorefrontLib` (preloaded, `FUN_1404f25a0`): the store-link check, the (empty) banners and the store manager's
//! state (`spec/protocol/_STORE.md`). The store's own environment has more of it ([`crate::store_ui`]).
//!
//! The store manager (`DAT_140c65908`) resolves its links (`FUN_14044d450`: every `StoreLink.tbl` row to a live
//! category or offer) only when the catalog has arrived, after 0x0987 StoreCatalogReady. Openstar keeps the
//! catalog's header (0x0988: categories, currency, packages) but not its offers (0x098B), and resolves no link.
//!
//! The manager's ready flag (`+0x04`, `StorefrontLib.IsStoreReady`, `FUN_1404eadb0`) is set by 0x0987
//! StoreCatalogReady (`spec/protocol/0x0987-StoreCatalogReady.md`), which also clears the dirty flag (`+0x00`) and
//! fires `StoreCatalogReady` in the store's environment and `StoreLinksRefresh` in the in-game one (`FUN_14044da90`);
//! 0x0989 StoreCatalogUpdated sets the dirty flag and fires `StoreCatalogUpdated`, and 0x098A fires `StoreError`,
//! both in the store's (`FUN_14044cea0`). The client clears the ready flag when it asks for the catalog (0x082D, at
//! the realm handshake and from `RequestCatalog`); Openstar asks as the store's environment is built, once in the
//! world.
//!
//! `StorefrontLib.OpenLink(link)` (`FUN_1404f16c0`) does nothing outside the world. In it, `FUN_1403fa610` opens
//! the store for `Signature` (-1): `FUN_1403fa490` switches to the store UI (its own Lua state at `world + 0x7fe0`,
//! running `ProtectedAddons/Storefront`), fires `OpenStore` there and logs the opening (`FUN_140400a20`), then
//! `OpenSignature` fires there too. Any other link opens only once the catalog has resolved it (`FUN_14044fac0`,
//! then `FUN_1403fa580`), which none is here, so it does nothing. The opening is a request to the host
//! ([`Units::take_store_requests`]) and no event reaches the in-game addons.
//!
//! **Banners**: the manager's banner list (`+0x178`) is filled only from the optional HTTP `data.json` the client
//! may fetch (`FUN_14044e4b0`, `spec/protocol/_STORE.md`), which Openstar does not fetch, so the list is empty.
//! - `GetBanners()` (`FUN_1404f0db0`) gives a table with one entry per banner that passes `FUN_1404ea830` (an
//!   availability check by banner type), so here an empty table. An entry (`FUN_1404ea950`) would hold
//!   `nStoreBannerId`, `strBannerAsset`, `eLocation`, `eBannerProductType`, `nBannerProduct` / `strBannerProduct`,
//!   `strTitle`, `strBody` and `nOrder`; none is built.
//! - `OpenStoreFromBannerLink(nBannerId)` (`FUN_1404f1650`): in the world only, argument 1 as an integer goes to
//!   `FUN_1403fa680`, which finds the banner with that id in the list and does nothing without one. With one it
//!   would leave the current UI (`FUN_1403fa490(world, 0)`), fire `OpenStoreFromBanner(id)` and open the banner's
//!   store link; with the empty list it never does. Returns nothing.
//!
//! Not yet: the offers, the links they resolve, and purchases.

use std::cell::Cell;

use mlua::{Lua, Table, Value};
use openstar_wire::AnyMessage;

use crate::module::ApiModule;
use crate::store_ui::StoreRequest;
use crate::unit::{units, Units};

/// The store manager's flags (`DAT_140c65908`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StoreFlags {
    /// `+0x00`: the catalog changed on the server since it arrived.
    pub dirty: bool,
    /// `+0x04`: the catalog has arrived.
    pub ready: bool,
}

impl Units {
    /// Applies `msg` if it is 0x0987 to 0x098A (or a costume or friendship message); returns whether it was.
    pub(crate) fn apply_storefront(&self, msg: &AnyMessage) -> bool {
        match msg {
            // FUN_14044c170: a new catalog replaces the old one, which its offers and 0x0987 then complete.
            AnyMessage::StoreCatalogHeader(m) => *self.store_catalog.borrow_mut() = m.clone(),
            AnyMessage::StoreError(m) => crate::store_ui::store_error(self, m.error_code),
            AnyMessage::StoreCatalogReady(_) => {
                self.store.set(StoreFlags { dirty: false, ready: true });
                self.fire("StoreCatalogReady", vec![]);
                self.fire("StoreLinksRefresh", vec![]);
            }
            AnyMessage::StoreCatalogUpdated(_) => {
                self.store.set(StoreFlags { dirty: true, ..self.store.get() });
                self.fire("StoreCatalogUpdated", vec![]);
            }
            other => return self.apply_costume(other),
        }
        true
    }
}

impl Units {
    /// `FUN_1403fa610`: what `StorefrontLib.OpenLink(link)` opens. `Signature` (-1) always opens the store
    /// (`FUN_1403fa490`); any other link only once the catalog has resolved it (`FUN_14044fac0` over the manager's
    /// `+0x78` list), which none is here, so it does nothing.
    pub fn open_store_link(&self, link: i32) {
        if link == SIGNATURE_LINK {
            self.request_store(StoreRequest::OpenSignature);
        }
    }
}

/// The store manager's flags, kept in [`Units`].
pub type StoreCell = Cell<StoreFlags>;

/// `StorefrontLib.CodeEnumStoreLink.Signature`, which the client always takes as valid.
pub const SIGNATURE_LINK: i32 = -1;

/// `StorefrontLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct StorefrontLib;

impl ApiModule for StorefrontLib {
    fn name(&self) -> &'static str {
        "StorefrontLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_1404f1560`: -1 (`Signature`) is valid (`0x1404f15da`); any other link is valid once the catalog
        // resolved it (`FUN_14044fac0`, a category or offer at `+0x0c` / `+0x18`), which without a catalog it never is.
        t.set("IsLinkValid", lua.create_function(|_, link: i32| Ok(link == SIGNATURE_LINK))?)?;
        // `FUN_1404eadb0`: the manager's ready flag (`+0x04`).
        t.set("IsStoreReady", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.store.get().ready)))?)?;
        // FUN_1404f16c0: in the world only, the link (a number floored, 0 when nil, `FUN_1400f26a0`) goes to
        // `FUN_1403fa610`, which opens the store's own Lua state (module docs); nothing reaches the in-game UI.
        t.set(
            "OpenLink",
            lua.create_function(|lua, link: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let link = match &link {
                    Value::Nil => 0,
                    other => match lua.coerce_number(other.clone())? {
                        Some(n) => n.floor() as i64 as i32,
                        None => return Err(mlua::Error::runtime("bad argument #1 to 'OpenLink' (number expected)")),
                    },
                };
                u.open_store_link(link);
                Ok(())
            })?,
        )?;
        // FUN_1404f0db0: one entry per banner `FUN_1404ea830` lets through; the list is empty (module docs).
        t.set("GetBanners", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_1404f1650: in the world only, argument 1 as an integer to `FUN_1403fa680`, which finds no banner in
        // the empty list and does nothing (module docs).
        t.set(
            "OpenStoreFromBannerLink",
            lua.create_function(|lua, id: Value| {
                if units(lua).is_some() {
                    let _banner_id = crate::chat::check_integer(&id, 1, "OpenStoreFromBannerLink")?;
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "StorefrontLib")?;
        if crate::store_ui::is_store(lua) {
            crate::store_ui::add_storefront_natives(lua, &t)?;
        }
        Ok(t)
    }
}
