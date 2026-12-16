//! `MarketplaceLib` (preloaded): the commodity exchange and the auction house, so far the requests for the
//! player's own orders and auctions.
//!
//! `RequestOwnedItemAuctions` (`FUN_1407607f0`) sends the empty 0x03ED and `RequestOwnedCommodityOrders`
//! (`FUN_14075f110`) the empty 0x03EC, each through `FUN_1403f4900(DAT_140c65898, opcode, ..)`, and return
//! nothing (`spec/protocol/0x03ED-RequestOwnedItemAuctions.md`, `0x03EC-RequestOwnedCommodityOrders.md`).
//!
//! Not yet: the replies (0x064D OwnedItemAuctions and the commodity order list) and the other natives.

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::unit::{units, ClientRequest};

/// `MarketplaceLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MarketplaceLib;

impl ApiModule for MarketplaceLib {
    fn name(&self) -> &'static str {
        "MarketplaceLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MarketplaceLib")?;
        t.set(
            "RequestOwnedItemAuctions",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestOwnedItemAuctions(openstar_wire::RequestOwnedItemAuctions {}));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "RequestOwnedCommodityOrders",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestOwnedCommodityOrders(
                        openstar_wire::RequestOwnedCommodityOrders {},
                    ));
                }
                Ok(())
            })?,
        )?;
        Ok(t)
    }
}
