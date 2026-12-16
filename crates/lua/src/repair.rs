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

use crate::item::{data, needs_repair, repair_cost, ItemDef, DURABILITY_FORMULA};
use crate::unit::units;

/// The item locations the repair natives look in (world `+0xa0`, `+0xb8`, `+0x118`, `+0x130`).
const REPAIR_LOCATIONS: [u16; 4] = [0, 1, 8, 9];

/// For each of the player's items in [`REPAIR_LOCATIONS`] that needs a repair, its definition, maximum durability
/// and the fraction left.
fn damaged(lua: &Lua) -> Vec<(ItemDef, i32, f32)> {
    let Some(u) = units(lua) else { return Vec::new() };
    let d = data(lua);
    u.items()
        .into_iter()
        .filter(|i| REPAIR_LOCATIONS.contains(&i.location))
        .filter_map(|i| {
            let def = d.items.get(&i.item_id)?;
            let max = def.max_durability(d.durability_bonus);
            needs_repair(max, i.durability).then(|| (def.clone(), max, i.durability))
        })
        .collect()
}

/// Adds the repair natives to `GameLib`.
pub(crate) fn add_repair_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("CanRepairAll", lua.create_function(|lua, ()| Ok(!damaged(lua).is_empty()))?)?;
    t.set(
        "GetRepairAllCost",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(0.0) };
            let f = u.formulas();
            let factor = f.float(DURABILITY_FORMULA, 3, 0.0);
            let total = damaged(lua)
                .iter()
                .fold(0u32, |sum, (def, max, left)| {
                    sum.wrapping_add(repair_cost(*max, *left, def.base_value(f), factor) as u32)
                });
            Ok(f64::from(total))
        })?,
    )?;
    Ok(())
}
