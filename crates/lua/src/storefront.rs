//! `StorefrontLib` (preloaded, `FUN_1404f25a0`): so far the store-link check, without a store catalog
//! (`spec/protocol/_STORE.md`).
//!
//! The store manager (`DAT_140c65908`) resolves its links (`FUN_14044d450`: every `StoreLink.tbl` row to a live
//! category or offer) only when the catalog has arrived, after 0x0987 StoreCatalogReady; the client asks for the
//! catalog (0x082D) when the store is opened. Openstar keeps no catalog, so it answers as the client does before
//! one arrives.
//!
//! The manager's ready flag (`+0x04`, `StorefrontLib.IsStoreReady`, `FUN_1404eadb0`) is set by 0x0987
//! StoreCatalogReady (`spec/protocol/0x0987-StoreCatalogReady.md`), which also clears the dirty flag (`+0x00`) and
//! fires `StoreCatalogReady` and `StoreLinksRefresh`; 0x0989 StoreCatalogUpdated sets the dirty flag and fires
//! `StoreCatalogUpdated`. The client clears the ready flag when it asks for the catalog (0x082D, at the realm
//! handshake and from `RequestCatalog`); Openstar never asks, so the flag stays false unless the server sends
//! 0x0987 unasked.
//!
//! Not yet: the catalog, offers, categories, purchases and the other natives.

use std::cell::Cell;

use mlua::{Lua, Table};
use openstar_wire::AnyMessage;

use crate::module::ApiModule;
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
    /// Applies `msg` if it is 0x0987 or 0x0989 (or a friendship message); returns whether it was.
    pub(crate) fn apply_storefront(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::StoreCatalogReady(_) => {
                self.store.set(StoreFlags { dirty: false, ready: true });
                self.fire("StoreCatalogReady", vec![]);
                self.fire("StoreLinksRefresh", vec![]);
            }
            AnyMessage::StoreCatalogUpdated(_) => {
                self.store.set(StoreFlags { dirty: true, ..self.store.get() });
                self.fire("StoreCatalogUpdated", vec![]);
            }
            other => return self.apply_friendship(other),
        }
        true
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
        crate::catalog::set_library_constants(lua, &t, "StorefrontLib")?;
        Ok(t)
    }
}
