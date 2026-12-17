//! `GameLib`'s dye natives: the dyes the character knows and the price of dyeing items.
//!
//! **`GetKnownDyes()`** (`FUN_1406f8f90`): the generic unlock manager's (`DAT_140c65910`, [`crate::generic_unlock`])
//! entries of type 1, whose objects are `DyeColorRamp.tbl` ids, in object order. An entry counts when either flag is
//! set (`+0x28` / `+0x2c`, the account or the character unlock), its `DyeColorRamp` row exists with `flags & 2`, and
//! the row's `prerequisiteId` (`+0x18`) is 0 or passes for the player (the checker `DAT_140c659a0`, vtable `+0x18`).
//! Each gives `{ nId = ID, strName = localizedTextIdName's text, nRampIndex = rampIndex }` (keys `0x140b415d0`,
//! `0x140b415c0`, `0x140b415a8`), appended in order.
//!
//! **`GetDyeCost(items, nDye1, nDye2, nDye3)`** (`FUN_1406f96c0`): `items` is an item instance or a table of them
//! (the first six instances its traversal meets); anything else, or a table without an instance, raises "item
//! instance or table of item instances expected" on argument 1. Each dye is read as an integer
//! (`luaL_checkinteger`); a positive one needs a `DyeColorRamp` row (else "Bad dye color" on that argument), and
//! for each item whose `ItemDisplay.dyeChannelFlags` (`+0xf8`) has the channel's bit, the channel's cost on the
//! item (`FUN_14070c8c0`, [`Units::dye_cost`], with the row's `costMultiplier`) is added. The total is a
//! `Game.Money` of credits.
//!
//! **PROVISIONAL:** a prerequisite the checker here cannot evaluate (`crate::prerequisite`) fails; the table's
//! traversal order is Lua's `next` order as mlua gives it.

use mlua::{Lua, Table, Value};

use crate::item::ItemDef;
use crate::unit::{units, Units};

/// The generic unlock type whose objects are dyes.
const DYE_UNLOCK_TYPE: i32 = 1;
/// `DyeColorRamp.flags` bit the known list needs.
const LISTED_FLAG: u32 = 2;
/// The most items `GetDyeCost` prices.
const MAX_ITEMS: usize = 6;

/// `FUN_1406f8f90`'s list.
fn known_dyes(lua: &Lua, u: &Units) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let objects: Vec<u32> = u
        .generic_unlocks
        .borrow()
        .map
        .get(&DYE_UNLOCK_TYPE)
        .map(|m| m.iter().filter(|(_, f)| f.flag4 || f.flag8).map(|(&o, _)| o).collect())
        .unwrap_or_default();
    let player = u.player().unwrap_or(0);
    for id in objects {
        let Some(row) = u.costume_tables.ramps.get(&id) else { continue };
        if row.flags & LISTED_FLAG == 0 {
            continue;
        }
        if row.prerequisite != 0 && u.check_prerequisite(player, row.prerequisite) != Some(true) {
            continue;
        }
        let t = lua.create_table()?;
        t.set("nId", id)?;
        t.set("strName", row.name.as_str())?;
        t.set("nRampIndex", row.ramp_index)?;
        out.raw_push(t)?;
    }
    Ok(out)
}

/// An item instance argument's definition (`FUN_140417660` then the instance's record).
fn instance_def(lua: &Lua, v: &Value) -> Option<ItemDef> {
    let inst = crate::item::instance_of(lua, v)?;
    crate::item::data(lua).items.get(&inst.item_id).cloned()
}

/// `FUN_1406f96c0`.
fn dye_cost(lua: &Lua, args: mlua::MultiValue) -> mlua::Result<crate::money::Money> {
    let args: Vec<Value> = args.into_iter().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let mut defs = Vec::new();
    match arg(0) {
        Value::Table(t) => {
            for pair in t.pairs::<Value, Value>() {
                let (_, v) = pair?;
                if let Some(d) = instance_def(lua, &v) {
                    defs.push(d);
                    if defs.len() == MAX_ITEMS {
                        break;
                    }
                }
            }
        }
        v => defs.extend(instance_def(lua, &v)),
    }
    if defs.is_empty() {
        return Err(mlua::Error::runtime(
            "bad argument #1 to 'GetDyeCost' (item instance or table of item instances expected)",
        ));
    }
    let u = units(lua);
    let mut total = 0u64;
    for channel in 0..3 {
        let dye = crate::chat::check_integer(&arg(channel + 1), channel + 2, "GetDyeCost")?;
        if dye <= 0 {
            continue;
        }
        let ramp = u.as_ref().and_then(|u| u.costume_tables.ramps.get(&(dye as u32)).cloned());
        let Some(ramp) = ramp else {
            return Err(mlua::Error::runtime(format!(
                "bad argument #{} to 'GetDyeCost' (Bad dye color)",
                channel + 2
            )));
        };
        let Some(u) = u.as_ref() else { continue };
        for def in &defs {
            let flags = u.costume_tables.display_dye_channels.get(&def.item_display).copied().unwrap_or(0);
            if flags & 1 << channel != 0 {
                total += u.dye_cost(def, channel, ramp.cost_multiplier).unwrap_or(0);
            }
        }
    }
    Ok(crate::money::Money::credits(total as i64))
}

/// Adds `GetKnownDyes` and `GetDyeCost` to `GameLib`.
pub(crate) fn add_dye_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetKnownDyes",
        lua.create_function(|lua, ()| match units(lua) {
            Some(u) => known_dyes(lua, &u),
            None => lua.create_table(),
        })?,
    )?;
    t.set("GetDyeCost", lua.create_function(dye_cost)?)?;
    Ok(())
}
