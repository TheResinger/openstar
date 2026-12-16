//! The mount and potion shortcuts (`world + 0x7f6c` / `+ 0x7f70`): `GameLib.SetShortcutMount` / `GetShortcutMount`
//! and `GameLib.SetShortcutPotion` / `GetShortcutPotion`.
//!
//! - `SetShortcutMount(nSpellId)` (`FUN_1407056b0` -> `FUN_1403a9cd0`) is true when it stores the id. That needs
//!   a non-zero id, a spell for it (the player's copy at `world + 0x7d18`, else the spell manager's), a tag 5
//!   (`Mount`) among its `spell4TagId00..04`, and a non-zero tier for its base spell in the Ability Book for the
//!   current spec (`FUN_1403bb170`). Otherwise it is false and the shortcut stays as it was.
//! - `SetShortcutPotion(nItemId)` (`FUN_140705730`) stores the id when the inventory (location 1, the container at
//!   `world + 0xb8`) holds the item (`FUN_1403ac840` with flag 2, which adds the stack counts of the items with
//!   that id, each counting at least 1), and returns true; otherwise false.
//! - `GetShortcutMount()` (`0x140705700`) and `GetShortcutPotion()` (`0x1407057b0`) give the stored ids, 0 until
//!   one is set. Nothing else writes them; the action bar's shortcut buttons (`FUN_14077fc00`, `FUN_14077fce0`) read
//!   them.
//!
//! **PROVISIONAL**: the player's own spell copies are not modelled, so the static spell is used.
//! The potion count's flag 2 also adds an item's virtual count (`FUN_1403ac840`: item def `+0x1c8` indexing the
//! inventory's counts at `+0xa8`), which is not modelled.

use mlua::{Lua, Table};

use crate::unit::units;

/// `Spell.CodeEnumSpellTag.Mount`.
const TAG_MOUNT: u32 = 5;

/// Adds the shortcut natives to `GameLib`.
pub(crate) fn add_shortcut_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "SetShortcutMount",
        lua.create_function(|lua, id: Option<f64>| {
            let id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(false) };
            let Some(spell) = u.spells.get(id).filter(|_| id != 0) else { return Ok(false) };
            if !spell.tags.contains(&TAG_MOUNT) || !crate::ability_book::known_in_current_spec(&u, spell.base_id) {
                return Ok(false);
            }
            u.shortcut_mount.set(id);
            Ok(true)
        })?,
    )?;
    t.set("GetShortcutMount", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.shortcut_mount.get())))?)?;
    t.set(
        "SetShortcutPotion",
        lua.create_function(|lua, id: Option<f64>| {
            let id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(false) };
            let items = u.items().into_iter();
            let held = items.filter(|i| i.location == crate::item::INVENTORY_LOCATION && i.item_id == id);
            if held.map(|i| i.stack_count.max(1)).sum::<u32>() == 0 {
                return Ok(false);
            }
            u.shortcut_potion.set(id);
            Ok(true)
        })?,
    )?;
    t.set(
        "GetShortcutPotion",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.shortcut_potion.get())))?,
    )?;
    Ok(())
}
