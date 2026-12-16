//! `ContractsLib` (preloaded): the contract board's natives.
//!
//! - `GetMaxActiveContracts` (`FUN_140762f10`) is the integer reward property 37 (`0x25`, object 0) in the world's
//!   reward property tree (`world + 0x1c00`, [0x092C](../../../spec/protocol/0x092C-RewardProperties.md)); 0 when it
//!   is absent or not an integer (value type 1).
//! - `GetActiveContracts` (`FUN_140762ac0`) and `GetPeriodicContracts` (`FUN_140762620`) return
//!   `{ [1] = {...}, [2] = {...} }`, one list per `ContractType` (`Pvp` 1, `Pve` 2), of contract objects from the
//!   contract manager (`DAT_140c65b80` for the active ones, `DAT_140c65930` for the periodic ones).
//!   **PROVISIONAL**: nothing fills the contract state here yet, so both lists are empty.
//! - `IsAtContractBoard` (`FUN_140762ed0`) is the station map's entry `0x55` (`FUN_1405a4850`, see `crafting`).

use mlua::{Lua, Table};

use crate::module::ApiModule;
use crate::unit::units;

/// `ContractsLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct ContractsLib;

/// `FUN_140762f10`'s `RewardProperty`.
const MAX_ACTIVE_CONTRACTS: u32 = 0x25;
/// The station map's key for a contract board (`FUN_140762ed0`).
const STATION_CONTRACT_BOARD: i32 = 0x55;

/// The per-type lists (`ContractType` 1 and 2), each empty (module docs).
fn per_type_lists(lua: &Lua) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for ty in 1..=2 {
        t.set(ty, lua.create_table()?)?;
    }
    Ok(t)
}

impl ApiModule for ContractsLib {
    fn name(&self) -> &'static str {
        "ContractsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "ContractsLib")?;
        t.set(
            "GetMaxActiveContracts",
            lua.create_function(|lua, _: mlua::MultiValue| {
                Ok(units(lua).map_or(0, |u| u.reward_property_int(MAX_ACTIVE_CONTRACTS, 0)))
            })?,
        )?;
        t.set(
            "GetActiveContracts",
            lua.create_function(|lua, _: mlua::MultiValue| per_type_lists(lua))?,
        )?;
        t.set(
            "GetPeriodicContracts",
            lua.create_function(|lua, _: mlua::MultiValue| per_type_lists(lua))?,
        )?;
        t.set(
            "IsAtContractBoard",
            lua.create_function(|_, _: mlua::MultiValue| Ok(crate::crafting::at_station(STATION_CONTRACT_BOARD)))?,
        )?;
        Ok(t)
    }
}
