//! `CREDDExchangeLib` (preloaded): the C.R.E.D.D. exchange, so far the request for its prices and the player's
//! orders.
//!
//! `RequestExchangeInfo` (`FUN_1407123c0`) sends the empty 0x0269 through `FUN_1403f4900(DAT_140c65898, 0x269, ..)`
//! unless the game mode (`*(int *)(DAT_140c635f0 + 0x1708)`, from `-gmode`) is not 0; Openstar is the West build
//! (mode 0), so it always sends (`spec/protocol/0x0269-RequestCREDDExchangeInfo.md`). It returns nothing.
//!
//! Not yet: the exchange's replies and the other natives.

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::unit::{units, ClientRequest};

/// `CREDDExchangeLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CreddExchangeLib;

impl ApiModule for CreddExchangeLib {
    fn name(&self) -> &'static str {
        "CREDDExchangeLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CREDDExchangeLib")?;
        t.set(
            "RequestExchangeInfo",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestCreddExchangeInfo(openstar_wire::RequestCREDDExchangeInfo {}));
                }
                Ok(())
            })?,
        )?;
        Ok(t)
    }
}
