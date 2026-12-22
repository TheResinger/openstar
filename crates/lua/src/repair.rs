//! `GameLib.CanRepairAll` (`FUN_1406f8d90`) and `GameLib.GetRepairAllCost` (`FUN_1406f8e80`): the local player's
//! damaged items and what repairing them costs.
//!
//! Both gather the items of four of the containers at world `+0xa0` (`FUN_1403d6710` on `+0xa0`, `+0xb8`, `+0x118`
//! and `+0x130`, which `FUN_1403ac780` gives locations 0 equipped, 1 inventory, 8 and 9) and test each with
//! `FUN_140569f10` ([`needs_repair`]). `CanRepairAll` is whether any needs a repair; `GetRepairAllCost` sums their
//! `FUN_1403b54a0` costs ([`repair_cost`]: `GameFormula` 559 `datafloat03` of the item's base value for each part of
//! its durability lost) in 32 bits, as a number.
//!
//! **PROVISIONAL**: an item's level is its `Item2.powerLevel` (see [`ItemDef::base_value`]).

use mlua::{Lua, Table};

use crate::item::{data, needs_repair, repair_cost, ItemData, ItemDef, ItemInstance, DURABILITY_FORMULA};
use crate::unit::{units, Units};

/// The item locations the repair natives look in (world `+0xa0`, `+0xb8`, `+0x118`, `+0x130`).
const REPAIR_LOCATIONS: [u16; 4] = [0, 1, 8, 9];

/// One of the player's items that needs a repair, and what that costs in copper.
pub(crate) struct Damaged {
    pub instance: ItemInstance,
    pub cost: u64,
}

/// `FUN_1403b54a0` for one of the player's items.
pub(crate) fn cost(u: &Units, d: &ItemData, def: &ItemDef, i: &ItemInstance) -> u64 {
    let (f, max) = (u.formulas(), def.max_durability(d.durability_bonus));
    repair_cost(max, i.durability, def.base_value(f), f.float(DURABILITY_FORMULA, 3, 0.0))
}

/// The player's items in [`REPAIR_LOCATIONS`] that need a repair.
pub(crate) fn damaged(lua: &Lua) -> Vec<Damaged> {
    let Some(u) = units(lua) else { return Vec::new() };
    let d = data(lua);
    u.items()
        .into_iter()
        .filter(|i| REPAIR_LOCATIONS.contains(&i.location))
        .filter_map(|instance| {
            let def = d.items.get(&instance.item_id)?;
            needs_repair(def.max_durability(d.durability_bonus), instance.durability)
                .then(|| Damaged { cost: cost(&u, &d, def, &instance), instance })
        })
        .collect()
}

/// Adds the repair natives to `GameLib`.
pub(crate) fn add_repair_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("CanRepairAll", lua.create_function(|lua, ()| Ok(!damaged(lua).is_empty()))?)?;
    t.set(
        "GetRepairAllCost",
        lua.create_function(|lua, ()| {
            let total = damaged(lua).iter().fold(0u32, |sum, d| sum.wrapping_add(d.cost as u32));
            Ok(f64::from(total))
        })?,
    )?;
    Ok(())
}
