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
//! - `IsAtCraftingStation()` / `IsAtEngravingStation()` (`FUN_14059b270` / `FUN_14059b2b0`): whether the game's
//!   station map (game `+0x66c8`, `std::map<int, int>`, created empty by `FUN_1403e1400`) holds a non-zero value
//!   for key 0x2c / 0x4f (`FUN_1405a4850`). Its only writer, `FUN_1404824c0`, is called from a unit's frame update
//!   (`FUN_14045a640`) for the five station components a unit may carry (flag bytes at `+0x2574`, `+0x318c`,
//!   `+0x2f4c`, `+0x30fc`, `+0x2bec`, each with a range at `+0xc` past it, 5 when not positive) once the player is
//!   in range (`FUN_1403ad690`). **PROVISIONAL**: no unit in the store carries those components yet, so the map
//!   stays empty and both are false.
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
        // FUN_14059b270 / FUN_14059b2b0: the station map's entries for 0x2c and 0x4f; it is never filled here.
        t.set("IsAtCraftingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_CRAFTING)))?)?;
        t.set("IsAtEngravingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_ENGRAVING)))?)?;
        Ok(t)
    }
}

/// The station map's key for a crafting station (`FUN_14059b270`, `FUN_1403a0d80`).
const STATION_CRAFTING: i32 = 0x2c;
/// The station map's key for an engraving (runecrafting) station (`FUN_14059b2b0`).
const STATION_ENGRAVING: i32 = 0x4f;

/// `FUN_1405a4850`: whether the station map holds a non-zero value for `key`. **PROVISIONAL**: the units' station
/// components that fill it are not modelled, so it holds nothing.
pub(crate) fn at_station(_key: i32) -> bool {
    false
}
