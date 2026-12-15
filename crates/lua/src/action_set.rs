//! `ActionSetLib` (preloaded, opener `0x140758630`): the local player's action sets.
//!
//! The four action sets (`world + 0xAC0`, 48 slots each, one per spec) come from 0x019D ActionSet
//! ([`crate::ability`]). So far `GetCurrentActionSet` and `IsSlotUnlocked`.
//!
//! `IsSlotUnlocked(slot)` (`FUN_140758020`) answers a `CodeEnumLimitedActionSetResult`: `InvalidUnit` (23) with no
//! player, `InvalidSlot` (24) for a slot past the slot-prerequisite list, `Ok` (1) for a slot with no
//! prerequisite or one the player passes, else `SlotUnlockPrereqFalse` (2). The list (`DAT_140c659c0 + 8`, built
//! by `FUN_1404aaba0`) has one entry per `ActionSlotPrereq.tbl` row (at most 12), each row setting entry
//! `slotIndex` to its `prerequisiteIdUnlock`.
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

/// `CodeEnumLimitedActionSetResult` values `IsSlotUnlocked` answers.
const OK: u32 = 1;
const SLOT_PREREQ_FALSE: u32 = 2;
const INVALID_UNIT: u32 = 23;
const INVALID_SLOT: u32 = 24;

impl Units {
    /// Sets the slot-prerequisite list from `ActionSlotPrereq.tbl`'s `(slotIndex, prerequisiteIdUnlock)` rows
    /// (`FUN_1404aaba0`): as many entries as rows, each row setting the entry at its slot when that is in range.
    pub fn with_action_slot_prerequisites(mut self, rows: &[(u32, u32)]) -> Units {
        let mut list = vec![0; rows.len()];
        for &(slot, prerequisite) in rows {
            if let Some(e) = list.get_mut(slot as usize) {
                *e = prerequisite;
            }
        }
        self.action_slot_prerequisites = list;
        self
    }
}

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
        t.set(
            "IsSlotUnlocked",
            lua.create_function(|lua, slot: Option<f64>| {
                let Some((u, player)) = units(lua).and_then(|u| u.player().map(|p| (u, p))) else {
                    return Ok(INVALID_UNIT);
                };
                let slot = slot.unwrap_or(0.0) as i64;
                let Some(&prerequisite) = usize::try_from(slot).ok().and_then(|s| u.action_slot_prerequisites.get(s))
                else {
                    return Ok(INVALID_SLOT);
                };
                // DAT_140c659a0 vtable `+0x18`. **PROVISIONAL**: a prerequisite the checker here cannot evaluate
                // counts as failed.
                if prerequisite == 0 || u.check_prerequisite(player, prerequisite) == Some(true) {
                    Ok(OK)
                } else {
                    Ok(SLOT_PREREQ_FALSE)
                }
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
