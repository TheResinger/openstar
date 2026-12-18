//! The generic unlock manager (`DAT_140c65910`), `GameLib.GetUnlocksForType` and `GameLib.ConfirmPartialUnlock`.
//! The write-up is `spec/rules/generic-unlocks.md`.
//!
//! **Static data** (`FUN_140451e20` -> `FUN_140452300`). For every `GenericUnlockEntry.tbl` row, in table order,
//! the manager keeps an entry under its `genericUnlockTypeEnum` (`+0x18`, an outer map with signed keys) and its
//! `unlockObject` (`+0x1c`, an inner map with unsigned keys): `{ ID, 0, 0 }`. A second row with the same pair is
//! reported (`FUN_1401971e0`) and dropped; the first stays.
//!
//! **Flags.** An entry's value is `{ ID (+0x00), +0x04, +0x08 }`. The messages, dispatched by `FUN_140014f10` ->
//! `FUN_140452670` before and in the world, find the entry through the row's type and object (creating one with
//! ID 0 when the pair has none, `FUN_140453190` / `FUN_1404532a0`):
//! - 0x0981 CharacterGenericUnlockList (`FUN_140452d90`) and 0x0982 CharacterGenericUnlockAdded set `+0x08`;
//! - 0x0983 AccountGenericUnlockAdded (`FUN_140453040`) sets `+0x04`;
//! - 0x0984 AccountGenericUnlockSnapshot (`FUN_140452e40`) clears `+0x04` everywhere, then sets it for each id;
//! - an id without a `GenericUnlockEntry` row is skipped.
//!
//! **`GetUnlocksForType(eType)`** (`FUN_140708fd0`): the argument must be a number (`FUN_140056d60`); nil when the
//! manager has no entries of that type (`FUN_140452850`). Otherwise a sequence, in `unlockObject` order, of
//! (`FUN_140451eb0`, an empty table when the entry's `GenericUnlockEntry` row is missing):
//! `{ eGenericUnlockType, bUnlocked = +0x04 or +0x08, bAccountUnlocked = +0x08, bCharacterUnlocked = +0x04,
//! strIconSprite = spriteIcon, strPreviewSprite = spritePreview, strUnlockName = localizedTextIdDescription }`.
//! The labels are as the client writes them: the flag the "Account" messages set is the one it calls
//! `bCharacterUnlocked`, and the other way round (`FUN_140451eb0` at `0x140452029` / `0x1404520f9`).
//!
//! **`ConfirmPartialUnlock(itemData)`** (`FUN_140708960`): for a `Game.ItemData` naming one of the player's items
//! (`FUN_140417660`), its location (vtable `+0x20`) goes to `FUN_1404528b0(mgr, location, 1)`:
//! 1. the item at that location (`FUN_1403ac780` over the world's containers 0, 1, 2, 10, 5, 8, 9), its item
//!    record's `+0x1d8` (`Item2.tbl` `genericUnlockSetId`, copied there by `FUN_1404445d0`) and that
//!    `GenericUnlockSet.tbl` row; missing any, the result is 2;
//! 2. for each nonzero `genericUnlockEntryId00..05` whose row and manager entry exist: `total` + 1; `held` + 1
//!    when `+0x04` or `+0x08` is set; `matched` + 1 when `genericUnlockScopeEnum` is 0 and `+0x08` is set, or is 1
//!    and `+0x04` is set;
//! 3. `total == 0`: 2. `held == total` and (`matched == held` or the scope is 1): 0. Otherwise (the confirmation
//!    skips the partial check, result 3) it sends 0x0400 ConfirmPartialUnlockRequest with the location: 4.
//!
//! `FUN_140452a30(result)` then, in the world, fires `GenericFloater(unitPlayer, strText)` for 0 ("This unlock
//! has already been acquired.", 0xBA77B), 1 ("Unlock Granted!", 0xBA787) and 2 ("This unlock is invalid.",
//! 0xBA77C); 3 would fire `ConfirmPartialUnlock(itemData)`; 4 does nothing. 0x0985 GenericUnlockResult goes
//! through the same function with no item.
//!
//! **PROVISIONAL**: the item's record is taken to be its own `Item2` row's (`FUN_1404445d0` reads a template
//! item's, `flags & 0x4000`, from another row); the item instance's record pointer (`item + 0x40`) is taken to be
//! the one `FUN_1404445d0` builds.

use std::collections::BTreeMap;
use std::collections::HashMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, ConfirmPartialUnlockRequest, ItemLocation};

use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// The texts `FUN_140452a30` shows for results 0, 1 and 2.
pub const RESULT_TEXTS: [u32; 3] = [0xba77b, 0xba787, 0xba77c];

/// The containers `FUN_1403ac780` looks in.
const ITEM_LOCATIONS: [u16; 7] = [0, 1, 2, 10, 5, 8, 9];

/// A `GenericUnlockEntry.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericUnlockEntryRow {
    pub id: u32,
    /// `localizedTextIdDescription` (`+0x04`), as text.
    pub description: String,
    /// `spriteIcon` (`+0x08`).
    pub sprite_icon: String,
    /// `spritePreview` (`+0x10`).
    pub sprite_preview: String,
    /// `genericUnlockTypeEnum` (`+0x18`).
    pub unlock_type: i32,
    /// `unlockObject` (`+0x1c`).
    pub unlock_object: u32,
}

/// A `GenericUnlockSet.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GenericUnlockSetRow {
    pub id: u32,
    /// `genericUnlockScopeEnum` (`+0x04`).
    pub scope: u32,
    /// `genericUnlockEntryId00..05` (`+0x08..+0x1c`).
    pub entries: [u32; 6],
}

/// A manager entry's value: `{ ID, +0x04, +0x08 }`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnlockFlags {
    /// The `GenericUnlockEntry` id (0 for an entry a message created).
    pub entry: u32,
    /// `+0x04`: set by 0x0983 / 0x0984.
    pub flag4: bool,
    /// `+0x08`: set by 0x0981 / 0x0982.
    pub flag8: bool,
}

/// The manager and the tables it reads.
#[derive(Debug, Clone, Default)]
pub struct GenericUnlocks {
    /// `GenericUnlockEntry.tbl` by `ID`.
    pub entries: HashMap<u32, GenericUnlockEntryRow>,
    /// `GenericUnlockSet.tbl` by `ID`.
    pub sets: HashMap<u32, GenericUnlockSetRow>,
    /// `Item2.tbl` `genericUnlockSetId` by `ID`, for the rows that have one.
    pub item_sets: HashMap<u32, u32>,
    /// The manager: type -> object -> value.
    pub map: BTreeMap<i32, BTreeMap<u32, UnlockFlags>>,
}

impl GenericUnlocks {
    /// The tables, with the manager built from the entries in table order (`FUN_140452300`).
    pub fn new(
        entries: Vec<GenericUnlockEntryRow>,
        sets: Vec<GenericUnlockSetRow>,
        item_sets: HashMap<u32, u32>,
    ) -> GenericUnlocks {
        let mut map: BTreeMap<i32, BTreeMap<u32, UnlockFlags>> = BTreeMap::new();
        for e in &entries {
            let inner = map.entry(e.unlock_type).or_default();
            if let Some(old) = inner.get(&e.unlock_object) {
                log::warn!(
                    "GenericUnlockEntry {} has the type and object of {} (type {}, object {}); kept the first",
                    e.id,
                    old.entry,
                    e.unlock_type,
                    e.unlock_object
                );
                continue;
            }
            inner.insert(e.unlock_object, UnlockFlags { entry: e.id, ..Default::default() });
        }
        GenericUnlocks {
            entries: entries.into_iter().map(|e| (e.id, e)).collect(),
            sets: sets.into_iter().map(|s| (s.id, s)).collect(),
            item_sets,
            map,
        }
    }

    /// `FUN_140453190` + `FUN_1404532a0`: the entry of a row's type and object, created when absent.
    fn entry_mut(&mut self, id: u32) -> Option<&mut UnlockFlags> {
        let row = self.entries.get(&id)?;
        let (t, o) = (row.unlock_type, row.unlock_object);
        Some(self.map.entry(t).or_default().entry(o).or_default())
    }

    /// `FUN_1404530f0`: the entry of a type and object, if the manager has one.
    pub fn get(&self, unlock_type: i32, object: u32) -> Option<UnlockFlags> {
        self.map.get(&unlock_type)?.get(&object).copied()
    }

    /// The flags of a `GenericUnlockEntry` id, through its row's type and object.
    pub fn flags_of(&self, id: u32) -> Option<UnlockFlags> {
        let row = self.entries.get(&id)?;
        self.get(row.unlock_type, row.unlock_object)
    }

    /// `FUN_1404528b0`'s count over a set (module docs, steps 2-3) without the send: the result, or `None` when
    /// it would send the request.
    fn partial_result(&self, set: u32) -> Option<u32> {
        let Some(row) = self.sets.get(&set) else { return Some(2) };
        let (mut total, mut held, mut matched) = (0u32, 0u32, 0u32);
        for &e in row.entries.iter().filter(|&&e| e != 0) {
            let Some(f) = self.flags_of(e) else { continue };
            total += 1;
            if f.flag8 || f.flag4 {
                held += 1;
            }
            if (row.scope == 0 && f.flag8) || (row.scope == 1 && f.flag4) {
                matched += 1;
            }
        }
        if total == 0 {
            return Some(2);
        }
        if held == total && (held == matched || row.scope == 1) {
            return Some(0);
        }
        None
    }
}

impl Units {
    /// The in-world messages of the taxi nodes, the zone exploration and the generic unlocks. Returns whether the
    /// message was one of them.
    pub(crate) fn apply_unlocks(&self, msg: &AnyMessage) -> bool {
        self.apply_taxi_unlocks(msg) || self.apply_zone_exploration(msg) || self.apply_generic_unlock(msg, true)
    }

    /// Adds the generic unlock tables.
    pub fn with_generic_unlocks(self, unlocks: GenericUnlocks) -> Units {
        *self.generic_unlocks.borrow_mut() = unlocks;
        self
    }

    /// The manager's entries of `unlock_type`, in object order (`FUN_140452850`); `None` when it has none.
    pub fn unlocks_of_type(&self, unlock_type: i32) -> Option<Vec<UnlockFlags>> {
        Some(self.generic_unlocks.borrow().map.get(&unlock_type)?.values().copied().collect())
    }

    /// 0x0981..0x0985 (`FUN_140452670`), before or in the world; `in_world` lets 0x0985 show its floater.
    /// Returns whether the message was one of them.
    pub(crate) fn apply_generic_unlock(&self, msg: &AnyMessage, in_world: bool) -> bool {
        let set = |ids: &[u32], account: bool| {
            let mut g = self.generic_unlocks.borrow_mut();
            for &id in ids {
                if let Some(f) = g.entry_mut(id) {
                    if account {
                        f.flag4 = true;
                    } else {
                        f.flag8 = true;
                    }
                }
            }
        };
        match msg {
            AnyMessage::CharacterGenericUnlockList(m) => set(&m.entry_ids, false),
            AnyMessage::CharacterGenericUnlockAdded(m) => set(&[u32::from(m.entry_id)], false),
            AnyMessage::AccountGenericUnlockAdded(m) => set(&m.entry_ids, true),
            AnyMessage::AccountGenericUnlockSnapshot(m) => {
                for f in self.generic_unlocks.borrow_mut().map.values_mut().flat_map(|m| m.values_mut()) {
                    f.flag4 = false;
                }
                set(&m.entry_ids, true);
            }
            AnyMessage::GenericUnlockResult(m) => {
                if in_world {
                    self.unlock_result_floater(u32::from(m.result_code));
                }
            }
            _ => return false,
        }
        true
    }

    /// `FUN_140452a30(result)` without an item: the floater for results 0..2 (module docs).
    fn unlock_result_floater(&self, result: u32) {
        let Some(&text) = RESULT_TEXTS.get(result as usize) else { return };
        let Some(player) = self.player() else { return };
        let text = self.ui_texts.get(&text).cloned().unwrap_or_default();
        self.fire("GenericFloater", vec![self.unit_arg(player), EventArg::Str(text)]);
    }

    /// `FUN_1404528b0(mgr, location, 1)` for the item at `location` / `slot` (module docs).
    fn confirm_partial_unlock(&self, location: u16, slot: u32) -> u32 {
        let item = if ITEM_LOCATIONS.contains(&location) { self.item_at(location, slot) } else { None };
        let Some(item) = item else { return 2 };
        let g = self.generic_unlocks.borrow();
        let set = g.item_sets.get(&item.item_id).copied().unwrap_or(0);
        if set == 0 {
            return 2;
        }
        if let Some(result) = g.partial_result(set) {
            return result;
        }
        self.push_request(ClientRequest::ConfirmPartialUnlock(ConfirmPartialUnlockRequest {
            item_location: ItemLocation { location, slot },
        }));
        4
    }
}

/// `FUN_140451eb0`: one entry's table, empty without its `GenericUnlockEntry` row.
pub(crate) fn unlock_table(lua: &Lua, g: &GenericUnlocks, f: &UnlockFlags) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let Some(row) = g.entries.get(&f.entry) else { return Ok(t) };
    t.set("eGenericUnlockType", row.unlock_type)?;
    t.set("bUnlocked", f.flag4 || f.flag8)?;
    t.set("bAccountUnlocked", f.flag8)?;
    t.set("bCharacterUnlocked", f.flag4)?;
    t.set("strIconSprite", row.sprite_icon.as_str())?;
    t.set("strPreviewSprite", row.sprite_preview.as_str())?;
    t.set("strUnlockName", row.description.as_str())?;
    Ok(t)
}

/// Adds `GetUnlocksForType` and `ConfirmPartialUnlock` to `GameLib`.
pub(crate) fn add_generic_unlock_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140708fd0.
    t.set(
        "GetUnlocksForType",
        lua.create_function(|lua, unlock_type: f64| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let g = u.generic_unlocks.borrow();
            let Some(inner) = g.map.get(&(unlock_type as i64 as i32)) else { return Ok(Value::Nil) };
            let out = lua.create_table()?;
            for f in inner.values() {
                out.raw_push(unlock_table(lua, &g, f)?)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    // FUN_140708960: nothing for anything but one of the player's items.
    t.set(
        "ConfirmPartialUnlock",
        lua.create_function(|lua, item: Value| {
            let Some(u) = units(lua) else { return Ok(()) };
            let Some(i) = crate::item::instance_of(lua, &item) else { return Ok(()) };
            let result = u.confirm_partial_unlock(i.location, i.slot);
            u.unlock_result_floater(result);
            Ok(())
        })?,
    )?;
    Ok(())
}
