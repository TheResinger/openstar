//! The chat manager's emote commands (`DAT_140c658a0`) and `ChatSystemLib` (preloaded): so far `GetEmotes`.
//!
//! The manager's setup (`FUN_1404050c0`) walks `Emotes.tbl` in row order. For each row it reads the text of
//! `localizedTextIdCommand` (row `+0x40`) with `FUN_14034bdd0`, which never returns null (an id with no text gives
//! the empty string `DAT_140b7b704`), pushes a copy onto the vector at `+0x38` and registers it as a slash command
//! handled by `FUN_140405e90`. It also registers an alternate spelling (`+0x48`) and the row's
//! `universalCommand00/01` strings (`+0x60` / `+0x68`) as commands, which nothing here reads yet.
//!
//! `GetEmotes` (`FUN_1407312b0`) returns the `+0x38` vector as a Lua sequence, so it holds one entry per row,
//! empty strings included: the `ChatLog` addon skips the empty ones itself.

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::unit::{units, Units};

impl Units {
    /// The emote commands, one per `Emotes.tbl` row in row order (`localizedTextIdCommand`'s text, empty when it
    /// has none).
    pub fn with_emotes(mut self, emotes: Vec<String>) -> Units {
        self.emotes = emotes;
        self
    }
}

fn emotes(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        for e in &u.emotes {
            out.push(e.as_str())?;
        }
    }
    Ok(out)
}

/// `ChatSystemLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct ChatSystemLib;

impl ApiModule for ChatSystemLib {
    fn name(&self) -> &'static str {
        "ChatSystemLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "ChatSystemLib")?;
        t.set("GetEmotes", lua.create_function(|lua, ()| emotes(lua))?)?;
        Ok(t)
    }
}
