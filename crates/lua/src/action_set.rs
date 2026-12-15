//! `ActionSetLib` (preloaded, opener `0x140758630`): the local player's action sets.
//!
//! The four action sets (`world + 0xAC0`, 48 slots each, one per spec) come from 0x019D ActionSet
//! ([`crate::ability`]). So far `GetCurrentActionSet`.
//!
//! **PROVISIONAL**:
//! - A shortcut's spell (`+0x114`) is known only for the ability shortcuts: types 4 and 13 (`Spell4Base` id, its
//!   tier-1 spell, `FUN_1405c79c0`) and 6 (`Spell4` id, `FUN_1405c7620`). Other types answer 0 here.
//! - A type 4 ability that `FUN_1403c1780` resolves to a built-in `GCBar` shortcut (its vtable `+0x70` is `0x1b`)
//!   is not detected; the player's override spells (`FUN_1405a5b90`) are not applied.

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// `Spell4SpellTypes` `ClassAbility`: the only type slots 0..=7 show, and the one slots 8..=11 do not.
const CLASS_ABILITY: u32 = 5;
/// The slots `GetCurrentActionSet` lists.
const LISTED_SLOTS: u8 = 12;

/// `ActionSetLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct ActionSetLib;

impl ApiModule for ActionSetLib {
    fn name(&self) -> &'static str {
        "ActionSetLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_140758510: nil with no player, else slots 0..=11 of the current spec's set, each the slot's base
        // spell id (`+0x118`) or 0 (FUN_1403c1ea0).
        t.set(
            "GetCurrentActionSet",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else {
                    return Ok(Value::Nil);
                };
                let spec = u.current_spec();
                let list = lua.create_table()?;
                for slot in 0..LISTED_SLOTS {
                    list.raw_push(slot_base_id(&u, spec, slot).unwrap_or(0))?;
                }
                Ok(Value::Table(list))
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "ActionSetLib")?;
        Ok(t)
    }
}

/// FUN_1403c1ea0 then `+0x118`: the base spell id of the shortcut in `slot` of set `spec`, if the slot shows it.
/// Slots 0..=7 keep only class abilities, 8..=11 only other spells; later slots are not filtered.
fn slot_base_id(u: &Units, spec: u8, slot: u8) -> Option<u32> {
    let (kind, object_id) = u.action_set_slot(spec, slot)?;
    let spell4_id = match kind {
        4 | 13 => u.spells.spell4_for(object_id, 1)?,
        6 => object_id,
        _ => return None,
    };
    let spell = u.spells.get(spell4_id)?;
    let shown = match slot {
        0..=7 => spell.spell_type == CLASS_ABILITY,
        8..=11 => spell.spell_type != CLASS_ABILITY,
        _ => true,
    };
    shown.then_some(spell.base_id)
}
