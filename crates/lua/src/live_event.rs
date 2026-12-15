//! `LiveEventsLib` (preloaded, `FUN_1406f3ad0`): the live events the server has started, so far only the
//! bonus list.
//!
//! The client keeps the started events in a map at `DAT_140c65988 + 0xd8`, by id. No message that fills it is
//! specified yet, so Openstar has none: `GetBonusLiveEventList` answers as the client does with that map empty.
//!
//! Not yet: the live event messages, the `LiveEvent` object (`FUN_1406b91f0`), `GetVisibleLiveEventList`,
//! `GetActiveLiveEvents` and `GetLiveEvent`.

use mlua::{Lua, Table};

use crate::module::ApiModule;

/// `LiveEventsLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct LiveEventsLib;

impl ApiModule for LiveEventsLib {
    fn name(&self) -> &'static str {
        "LiveEventsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_1406f37f0`: a list of the started events whose `LiveEvent.tbl` row has flag 0x20, each as a
        // `LiveEvent` object; empty with no started event.
        t.set("GetBonusLiveEventList", lua.create_function(|lua, ()| lua.create_table())?)?;
        crate::catalog::set_library_constants(lua, &t, "LiveEventsLib")?;
        Ok(t)
    }
}
