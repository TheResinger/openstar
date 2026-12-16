//! The player's macros (`world + 0x7350`) and `MacrosLib.GetMacrosList`.
//!
//! The client keeps its macros in a tree by id, read from and saved to the local `LocalMacros.xml`; no message
//! carries them. `GetMacrosList()` (`FUN_140746ce0`) lists, through `FUN_140778290`, the global macros (`+0x04`)
//! and those whose character name (`+0x50`) is the player's (`world + 0x88`), in id order, each as
//! `{ nId, strName, strSprite, bIsGlobal, arCommands }` (`FUN_1407469d0`; `arCommands` from `+0x68`).
//!
//! **PROVISIONAL**: `LocalMacros.xml` is not read yet, so the host gives no macros and the list is the empty one of
//! a character without the file. The order of `strName` and `strSprite` in the entry is not traced.
//!
//! Not yet: the other natives (creating, saving and running macros, the icon list).

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// One macro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Macro {
    /// `+0x00`.
    pub id: u32,
    /// `+0x04`: shown to every character.
    pub global: bool,
    /// `+0x50`: the character the macro belongs to, when not global.
    pub character: String,
    pub name: String,
    pub sprite: String,
    /// `+0x68`: the command lines.
    pub commands: Vec<String>,
}

impl Units {
    /// Sets the macros the host read.
    pub fn with_macros(mut self, mut macros: Vec<Macro>) -> Units {
        macros.sort_by_key(|m| m.id);
        self.macros = macros;
        self
    }

    /// The macros `GetMacrosList` shows `character` (`FUN_140778290`), in id order.
    pub fn macros_for(&self, character: &str) -> Vec<&Macro> {
        self.macros.iter().filter(|m| m.global || m.character == character).collect()
    }
}

/// `MacrosLib` (preloaded, `FUN_140747770`).
pub struct MacrosLib;

impl ApiModule for MacrosLib {
    fn name(&self) -> &'static str {
        "MacrosLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MacrosLib")?;
        // FUN_140746ce0.
        t.set(
            "GetMacrosList",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                let character =
                    crate::gamelib::game_info(lua).map(|i| i.character_name.borrow().clone()).unwrap_or_default();
                for m in u.macros_for(&character) {
                    let e = lua.create_table()?;
                    e.set("nId", m.id)?;
                    e.set("strName", m.name.as_str())?;
                    e.set("strSprite", m.sprite.as_str())?;
                    e.set("bIsGlobal", m.global)?;
                    e.set("arCommands", lua.create_sequence_from(m.commands.iter().map(String::as_str))?)?;
                    list.raw_push(e)?;
                }
                Ok(list)
            })?,
        )?;
        Ok(t)
    }
}
