//! `CraftingLib` (preloaded): so far the universal Master Craftsman schematics the player owns.
//!
//! The static tradeskill database (`DAT_140c65b90`, built by `FUN_1405bcf90`) keeps at `+0xB0` the
//! `TradeskillSchematic2.tbl` rows with `flags & 0x04` (one-use) by their `item2IdMaterial00`, when that is not 0.
//! The loader leaves out any schematic whose `item2IdOutput` or `item2IdOutputCrit` costs a currency other than
//! Credits from a vendor (`Item2.tbl` `currencyAmount0 != 0 && currencyTypeId0 != 1`, or the same for `..1`;
//! `spec/rules/tradeskills.md` §1.1).
//!
//! - `GetUniversalSchematicsOwned()` (`FUN_140598d90`): a list of the `Game.ItemData` of every item in the
//!   inventory, the bank and the shared realm bank (world `+0xb8`, `+0xd0`, `+0xe8`, `FUN_1403d6710`, in that
//!   order) whose item id keys a schematic list there holding a schematic of `tier` 0 (`+0x1c`): the universal
//!   schematics.
//!
//! Not yet: the other natives.

use std::collections::BTreeSet;

use mlua::{Lua, Table};

use crate::item::{LuaItem, INVENTORY_LOCATION};
use crate::module::ApiModule;
use crate::unit::{units, Units};

/// Location 2, the character bank (world `+0xd0`, `spec/protocol/_BANK.md` §3.1).
const BANK_LOCATION: u16 = 2;

/// Location 10, the shared realm bank (world `+0xe8`).
const REALM_BANK_LOCATION: u16 = 10;

/// What `CraftingLib` reads of the static tradeskill database.
#[derive(Debug, Clone, Default)]
pub struct CraftingTables {
    /// The `item2IdMaterial00` of the one-use schematics (`+0xB0`) with a `tier` 0 schematic among them.
    pub universal_materials: BTreeSet<u32>,
}

impl Units {
    /// Sets the tradeskill data `CraftingLib` reads.
    pub fn with_crafting_tables(mut self, tables: CraftingTables) -> Units {
        self.crafting_tables = tables;
        self
    }
}

/// `CraftingLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CraftingLib;

impl ApiModule for CraftingLib {
    fn name(&self) -> &'static str {
        "CraftingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CraftingLib")?;
        t.set(
            "GetUniversalSchematicsOwned",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                let items = u.items();
                for location in [INVENTORY_LOCATION, BANK_LOCATION, REALM_BANK_LOCATION] {
                    for i in items.iter().filter(|i| i.location == location) {
                        if u.crafting_tables.universal_materials.contains(&i.item_id) {
                            list.raw_push(LuaItem::Instance(i.guid))?;
                        }
                    }
                }
                Ok(list)
            })?,
        )?;
        Ok(t)
    }
}
