//! `StorefrontLib` (preloaded, `FUN_1404f25a0`): so far the store-link check, without a store catalog
//! (`spec/protocol/_STORE.md`).
//!
//! The store manager (`DAT_140c65908`) resolves its links (`FUN_14044d450`: every `StoreLink.tbl` row to a live
//! category or offer) only when the catalog has arrived, after 0x0987 StoreCatalogReady; the client asks for the
//! catalog (0x082D) when the store is opened. Openstar keeps no catalog, so it answers as the client does before
//! one arrives.
//!
//! Not yet: the catalog, offers, categories, purchases and the other natives.

use mlua::{Lua, Table};

use crate::module::ApiModule;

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
        crate::catalog::set_library_constants(lua, &t, "StorefrontLib")?;
        Ok(t)
    }
}
