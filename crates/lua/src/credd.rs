//! `CREDDExchangeLib` (preloaded): the C.R.E.D.D. exchange, so far the request for its prices and the player's
//! orders.
//!
//! `RequestExchangeInfo` (`FUN_1407123c0`) sends the empty 0x0269 through `FUN_1403f4900(DAT_140c65898, 0x269, ..)`
//! unless the game mode (`*(int *)(DAT_140c635f0 + 0x1708)`, from `-gmode`) is not 0; Openstar is the West build
//! (mode 0), so it always sends (`spec/protocol/0x0269-RequestCREDDExchangeInfo.md`). It returns nothing.
//!
//! `GetCREDDHistory` (`FUN_140712490`) sends the empty 0x03E7 (`spec/protocol/0x03E7-RequestCREDDHistory.md`), in mode 0
//! too, when the exchange manager's send limit allows it: the constructor (`FUN_140003970`) gives it 1000 ms windows
//! of 5 sends, reset after 5000 ms, begun 5000 ms before the clock (a window begun within the reset time keeps the
//! count, so a burst of 5 is followed by one a second). The limit is made here on the first call, which
//! behaves the same as one made earlier: either way the first call starts a new window. It returns nothing.
//!
//! Not yet: the exchange's replies and the other natives (`CancelOrder` needs the `Game.CREDDExchangeOrder` objects).

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::reward_rotation::SendLimit;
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
        t.set(
            "GetCREDDHistory",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    let now = u.clock();
                    let mut limit = u.credd_history_limit.get().unwrap_or_else(|| SendLimit::with(now, 5000, 5, 1000));
                    let allowed = limit.allow(now);
                    u.credd_history_limit.set(Some(limit));
                    if allowed {
                        u.push_request(ClientRequest::RequestCreddHistory(openstar_wire::RequestCREDDHistory {}));
                    }
                }
                Ok(())
            })?,
        )?;
        Ok(t)
    }
}
