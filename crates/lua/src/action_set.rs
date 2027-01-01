//! `ActionSetLib` (preloaded, opener `0x140758630`): the local player's action sets.
//!
//! The four action sets (`world + 0xAC0`, 48 slots each, one per spec) come from 0x019D ActionSet
//! ([`crate::ability`]). So far `GetCurrentActionSet`, `IsSlotUnlocked` and `RequestActionSetChanges`.
//!
//! `IsSlotUnlocked(slot)` (`FUN_140758020`) answers a `CodeEnumLimitedActionSetResult`: `InvalidUnit` (23) with no
//! player, `InvalidSlot` (24) for a slot past the slot-prerequisite list, `Ok` (1) for a slot with no
//! prerequisite or one the player passes, else `SlotUnlockPrereqFalse` (2). The list (`DAT_140c659c0 + 8`, built
//! by `FUN_1404aaba0`) has one entry per `ActionSlotPrereq.tbl` row (at most 12), each row setting entry
//! `slotIndex` to its `prerequisiteIdUnlock`.
//!
//! `RequestActionSetChanges(tSlots)` (`FUN_1407580e0`) always answers `{ eResult = n }`: `InvalidUnit` (23) with no
//! player, `InvalidActionSetTable` (25) unless the argument is a table of 12 values, `UpdateSpellInProgress` (38)
//! when `FUN_1403bb8d0` holds, `PlayerIsDead` (27) for a dead player, then the local check `FUN_1404aacb0`
//! (`UnknownClassId` (4) for a class outside 1..=22, `InCombat` (30), `InvalidActionSetSize` (22), `InvalidSlot`
//! (24) for a slot whose tier-1 spell is on the wrong bar: slots 0..=7 take only `ClassAbility` spells, 8..=11 only
//! others), `InCombat` (30) for the controlled unit (`world + 0x6490`), and else `Ok` (1) after queueing 0x00B1
//! RequestActionSetChanges (`FUN_1403bb480`: the slots, the current spec, the staged tiers and the AMPs, see
//! [`crate::ability`]) and clearing the pending AMPs. The staged tiers are kept.
//!
//! **PROVISIONAL**:
//! - `RequestActionSetChanges` reads the table's pairs (`FUN_1400fa090` / `FUN_1400fcba0`, `next`-style) and takes
//!   the values in integer-key order; a value that is not a number counts as 0. `FUN_1403bb8d0` is taken as false,
//!   and the zone restriction `FUN_1403a11c0` (`RestrictedInPVP`, 28: `DAT_140c65b98 + 0x108` / `+0x114` against
//!   the zone's flags 0x40 / 0x4) as passed.
//! - A shortcut's spell (`+0x114`) is known only for the ability shortcuts: types 4 and 13 (`Spell4Base` id, its
//!   tier-1 spell, `FUN_1405c79c0`) and 6 (`Spell4` id, `FUN_1405c7620`). Other types answer 0 here.
//! - The player's override spells (`FUN_1405a5b90`) are not applied.

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// `Spell4SpellTypes` `ClassAbility`: the only type slots 0..=7 show, and the one slots 8..=11 do not.
const CLASS_ABILITY: u32 = 5;
/// The slots `GetCurrentActionSet` lists.
const LISTED_SLOTS: u8 = 12;

/// `CodeEnumLimitedActionSetResult` values `IsSlotUnlocked` and `RequestActionSetChanges` answer.
const OK: u32 = 1;
const SLOT_PREREQ_FALSE: u32 = 2;
const UNKNOWN_CLASS_ID: u32 = 4;
const INVALID_ACTION_SET_SIZE: u32 = 22;
const INVALID_UNIT: u32 = 23;
const INVALID_SLOT: u32 = 24;
const INVALID_ACTION_SET_TABLE: u32 = 25;
const PLAYER_IS_DEAD: u32 = 27;
const IN_COMBAT: u32 = 30;
/// The slots 0x00B1 commits.
const COMMITTED_SLOTS: usize = 12;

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
        // FUN_1407580e0.
        t.set(
            "RequestActionSetChanges",
            lua.create_function(|lua, slots: Value| {
                let result = units(lua).map_or(INVALID_UNIT, |u| request_action_set_changes(&u, &slots));
                let t = lua.create_table()?;
                t.set("eResult", result)?;
                Ok(t)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "ActionSetLib")?;
        Ok(t)
    }
}

/// A Lua value read as an integer (`FUN_1400fc140`): 0 for anything but a number or a numeric string.
fn slot_value(v: &Value) -> u32 {
    match v {
        Value::Integer(n) => *n as u32,
        Value::Number(n) => *n as i64 as u32,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64 as u32),
        _ => 0,
    }
}

/// `FUN_1407580e0`'s result past the store: see the module docs.
fn request_action_set_changes(u: &Units, slots: &Value) -> u32 {
    let Some(player) = u.player() else { return INVALID_UNIT };
    let mut pairs: Vec<(Option<i64>, u32)> = match slots {
        Value::Table(t) => t
            .clone()
            .pairs::<Value, Value>()
            .filter_map(Result::ok)
            .map(|(k, v)| (k.as_i64(), slot_value(&v)))
            .collect(),
        _ => Vec::new(),
    };
    if pairs.len() != COMMITTED_SLOTS {
        return INVALID_ACTION_SET_TABLE;
    }
    pairs.sort_by_key(|&(k, _)| k.unwrap_or(i64::MAX));
    let slots: Vec<u32> = pairs.into_iter().map(|(_, v)| v).collect();
    // FUN_1403bb8d0 (`UpdateSpellInProgress`, 38): **PROVISIONAL**, taken as false.
    let Some(unit) = u.get(player) else { return PLAYER_IS_DEAD };
    if unit.dead {
        return PLAYER_IS_DEAD;
    }
    let result = validate_action_set(u, &slots, unit.class_id, unit.in_combat);
    if result != OK {
        return result;
    }
    if u.controlled_unit().and_then(|c| u.get(c).map(|c| c.in_combat)).unwrap_or(false) {
        return IN_COMBAT;
    }
    // FUN_1403a11c0 (`RestrictedInPVP`, 28): **PROVISIONAL**, taken as passed.
    u.request_action_set_changes(slots);
    OK
}

/// `FUN_1404aacb0`: the local check of a set for the player's class.
fn validate_action_set(u: &Units, slots: &[u32], class_id: u32, in_combat: bool) -> u32 {
    if !(1..=22).contains(&class_id) {
        return UNKNOWN_CLASS_ID;
    }
    if in_combat {
        return IN_COMBAT;
    }
    if slots.len() != COMMITTED_SLOTS {
        return INVALID_ACTION_SET_SIZE;
    }
    for (i, &base_id) in slots.iter().enumerate() {
        // The player's spell for the slot's tier-1 Spell4 (override spells not modelled); none is not checked.
        let Some(spell) = u.spells.spell4_for(base_id, 1).and_then(|id| u.spells.get(id)) else { continue };
        let class_ability = spell.spell_type == CLASS_ABILITY;
        if (i < 8) != class_ability {
            return INVALID_SLOT;
        }
    }
    OK
}

/// FUN_1403c1ea0 then `+0x118`: the base spell id of the shortcut in `slot` of set `spec`, if the slot shows it.
/// Slots 0..=7 keep only class abilities, 8..=11 only other spells; later slots are not filtered.
pub(crate) fn slot_base_id(u: &Units, spec: u8, slot: u8) -> Option<u32> {
    let (kind, object_id) = u.action_set_slot(spec, slot)?;
    let spell4_id = match kind {
        _ if u.action_set_builtin(spec, slot).is_some() => u.builtin_spell(object_id as i32)?,
        4 | 13 => u.spells.spell4_for(object_id, 1)?,
        6 => object_id,
        _ => return None,
    };
    let spell = u.spells.get(spell4_id)?;
    slot_shows(slot, Some(spell.spell_type)).then_some(spell.base_id)
}

/// `FUN_1403c1ea0`'s filter: whether `slot` shows a shortcut whose spell is of type `spell_type`, `None` without a spell.
fn slot_shows(slot: u8, spell_type: Option<u32>) -> bool {
    match slot {
        0..=7 => spell_type == Some(CLASS_ABILITY),
        8..=11 => spell_type.is_some_and(|t| t != CLASS_ABILITY),
        _ => true,
    }
}

impl Units {
    /// The built-in (type 3, `DAT_140c89d80[id]`) in `slot` of action set `spec`. The worn gadget's ability is one too
    /// (`crate::ability`).
    pub(crate) fn action_set_builtin(&self, spec: u8, slot: u8) -> Option<i32> {
        let (kind, id) = self.action_set_slot(spec, slot)?;
        i32::try_from(id).ok().filter(|_| u32::from(kind) == crate::pet::GAME_COMMAND)
    }

    /// Whether the action set's `slot` shows built-in `id` as last refreshed: slot 8 the gadget only while one is worn.
    pub(crate) fn builtin_fits(&self, slot: u8, id: i32) -> bool {
        let spell = self.builtin_spell(id).and_then(|s| self.spells.get(s));
        slot_shows(slot, spell.map(|s| s.spell_type))
    }

    /// The spell of built-in `id` (`+0x114`): the one bound to it, or its item's.
    fn builtin_spell(&self, id: i32) -> Option<u32> {
        let shown = self.gc_bar(id)?;
        shown.spell4_id.or(shown.item.and_then(|i| i.spell4_id))
    }
}
