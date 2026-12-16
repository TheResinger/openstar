//! `CostumesLib` (preloaded): the costume slot natives the character window reads, the active slot and its
//! cooldown, and the Holo-Wardrobe's unlocked items.
//!
//! - `GetCostumeIndex` (`0x1407632c0`): the active slot `world + 0xa40` plus 1, so 0 for none. 0x025E
//!   CharacterInitialize sets it from `+0xd8` (`spec/protocol/0x025E-CharacterInitialize.md`).
//! - `GetCostumeCount` (`0x140763220`): the character's reward property `CostumeSlots` (11, object 0) from 0x092C,
//!   when it is an integer, else 0 (`crate::reward_property`).
//! - `GetCostumeMaxCount([nTier])` (`FUN_140763130`): the static property `CostumeSlots` at that tier (the highest
//!   when omitted, and clamped to it), counting entitlements (`FUN_140436d70`), when it is an integer, else 0.
//! - `SetCostumeIndex(nIndex)` (`FUN_140763300` -> `FUN_1403b8dc0(nIndex - 1)`): the result code, `0` when it
//!   took: `1` the slot is already active, `2` above slot 12, `3` the player is in combat (`unit + 0x2ac`), `4` the
//!   slot is not below `CostumeSlots` (object 0, an integer, else 0), `5` the 15 s cooldown (`world + 0xa48`) still
//!   runs. On success the slot becomes active at once, 0x0256 SetActiveCostumeIndex is sent
//!   (`spec/protocol/0x0256-SetActiveCostumeIndex.md`) and the cooldown starts; when it ends the client fires
//!   `CostumeCooldownComplete` (`0x1403b8ee0`) with no arguments. Index 0 (none) passes the slot checks.
//! - `GetCostumeCooldownTimeRemaining()` (`FUN_140763390`): the cooldown's time left in seconds (ms * 0.001 as a
//!   float), 0 with none running.
//! - `GetUnlockItemCount()` (`FUN_140763690`): `{ nCurrent, nMax }`, the unlocked items in the 7 buckets and
//!   `GameFormula` 0x4b3 `dataint0` (1000 without the row) plus the count of entitlement 0x24 (`FUN_1403d2140`).
//! - `GetUnlockedSlotItems(eSlot, bShowUnusable)` (`FUN_140763490`): the `Game.ItemData` of the unlocked items of
//!   the slot's bucket (`ItemSlot` 1..6, or 20 for the weapon), in id order, leaving out those `FUN_14041f750`
//!   rejects ([`wardrobe_error`]) with 6 or 0x1f, and unless `bShowUnusable` with 0x84, 0x29 or 0x90.
//!
//! The unlocked items (`world + 0x568`) are 7 sorted, duplicate-free lists of `Item2` ids, one per costume slot:
//! `ItemSlot` 1..6 are buckets 0..5 and 20 (the weapon) is 6. 0x025A CostumeUnlockedItemsSnapshot
//! (`FUN_1403cbd10`) replaces them, dropping ids without an `Item2` row or a costume slot; 0x0259
//! CostumeItemUnlockSingleResult (`FUN_1403cbdf0`) and 0x0258 CostumeItemUnlockBatchResult (`FUN_1403cc000`) apply
//! a result per id: 0 adds it, 4 removes it, both only for an id with a costume slot (otherwise nothing fires); 0,
//! 1, 2, 3, 6 and 7 fire `CostumeUnlockResult(itemData, eResult)`, 4, 5, 8 and 9 `CostumeForgetResult`, each only for
//! an id with an `Item2` row (`FUN_140431520` / `FUN_140431570`). The `Item2` slots come from the item data
//! ([`Units::set_costume_items`]); without it nothing is kept.
//!
//! **PROVISIONAL**: the slot before 0x025E is taken as none (-1); `SetCostumeIndex` without a number argument
//! takes 0 (`FUN_1400f26a0`'s default); `wardrobe_error` inherits `item::use_error`'s provisional parts (the
//! required faction, error 0x84, passes). Not yet: `GetCostume` (`FUN_1407633f0`, the `Game.Costume` object over
//! the 12 costume records 0x00D9 CostumeList / 0x00D8 CostumeUpdate keep at `world + 0x578`), the mannequin and
//! the costume save natives.

use std::collections::{BTreeSet, HashMap};

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, SetActiveCostumeIndex};

use crate::item::{ItemData, ItemDef, LuaItem};
use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `RewardProperty.tbl` 11, `CostumeSlots`.
pub const COSTUME_SLOTS: u32 = 11;
/// `FUN_1403b8dc0`'s cooldown between costume changes (`0x3a98`).
pub const COSTUME_COOLDOWN_MS: u32 = 15_000;
/// `GameFormula.tbl` row whose `dataint0` is the base number of unlockable items (`FUN_140763690`).
const UNLOCK_LIMIT_FORMULA: u32 = 0x4b3;
/// `FUN_140763690`'s limit without that row.
const UNLOCK_LIMIT_DEFAULT: u32 = 1000;
/// The entitlement that raises the unlock limit (`FUN_1403d2140(world, 0x24)`).
const UNLOCK_LIMIT_ENTITLEMENT: u32 = 0x24;
/// The unlocked items' buckets.
const BUCKETS: usize = 7;
/// An `Item2` row with no costume slot.
const NO_BUCKET: u8 = u8::MAX;

/// The bucket of an `ItemSlot`: 1..6 are 0..5, 20 (the weapon) is 6.
fn bucket_of_slot(slot: u32) -> Option<usize> {
    match slot {
        1..=6 => Some(slot as usize - 1),
        20 => Some(6),
        _ => None,
    }
}

/// The Holo-Wardrobe's state: the unlocked items (`world + 0x568`), the change cooldown (`world + 0xa48`) and the
/// `Item2` rows' buckets the messages are sorted by.
#[derive(Debug, Default)]
pub struct Wardrobe {
    unlocked: [BTreeSet<u32>; BUCKETS],
    /// The client clock when the cooldown started.
    cooldown_start: Option<u32>,
    /// Every `Item2` row's bucket ([`NO_BUCKET`] for none).
    buckets: HashMap<u32, u8>,
}

impl Units {
    /// Takes the `Item2` rows' costume slots from `data` (their `+0x17c` `ItemSlot`).
    pub fn set_costume_items(&self, data: &ItemData) {
        let buckets = data
            .items
            .iter()
            .map(|(&id, def)| (id, bucket_of_slot(def.item_slot).map_or(NO_BUCKET, |b| b as u8)))
            .collect();
        self.wardrobe.borrow_mut().buckets = buckets;
    }

    /// The unlocked items in `bucket`, in id order.
    fn unlocked_items(&self, bucket: usize) -> Vec<u32> {
        self.wardrobe.borrow().unlocked[bucket].iter().copied().collect()
    }

    /// `nCurrent` of `GetUnlockItemCount`: every bucket's items.
    pub fn costume_unlock_count(&self) -> usize {
        self.wardrobe.borrow().unlocked.iter().map(BTreeSet::len).sum()
    }

    /// `nMax` of `GetUnlockItemCount`.
    pub fn costume_unlock_limit(&self) -> u32 {
        let base = self.formulas().int(UNLOCK_LIMIT_FORMULA, 0, UNLOCK_LIMIT_DEFAULT);
        base.wrapping_add(self.entitlement_count(UNLOCK_LIMIT_ENTITLEMENT))
    }

    /// `FUN_1403b8dc0`: makes slot `index` (0-based, -1 for none) active and answers the result code (module docs).
    pub fn set_costume_index(&self, index: i32) -> u32 {
        if index == self.costume_index.get() {
            return 1;
        }
        // `0 < index` and `index >= 12`.
        if index >= 12 {
            return 2;
        }
        if self.player().and_then(|p| self.get(p)).is_some_and(|u| u.in_combat) {
            return 3;
        }
        if index >= self.reward_property_int(COSTUME_SLOTS, 0) as i32 {
            return 4;
        }
        if self.wardrobe.borrow().cooldown_start.is_some() {
            return 5;
        }
        self.costume_index.set(index);
        self.push_request(ClientRequest::SetCostumeIndex(SetActiveCostumeIndex { costume_index: index }));
        self.wardrobe.borrow_mut().cooldown_start = Some(self.clock());
        0
    }

    /// The cooldown's time left in ms, 0 with none running.
    pub fn costume_cooldown_left(&self) -> u32 {
        self.wardrobe.borrow().cooldown_start.map_or(0, |start| {
            COSTUME_COOLDOWN_MS.saturating_sub(self.clock().wrapping_sub(start))
        })
    }

    /// Ends the cooldown once the clock passes it, firing `CostumeCooldownComplete`.
    pub(crate) fn expire_costume_cooldown(&self) {
        let due = self.wardrobe.borrow().cooldown_start.is_some() && self.costume_cooldown_left() == 0;
        if due {
            self.wardrobe.borrow_mut().cooldown_start = None;
            self.fire("CostumeCooldownComplete", vec![]);
        }
    }

    /// One id's unlock or forget result (`FUN_1403cbdf0`, and `FUN_1403cc000` per id).
    fn costume_unlock_result(&self, item: u32, result: u32) {
        let bucket = self.wardrobe.borrow().buckets.get(&item).copied();
        let Some(bucket) = bucket else { return };
        let event = match result {
            0 | 4 => {
                if bucket == NO_BUCKET {
                    return;
                }
                let mut w = self.wardrobe.borrow_mut();
                let list = &mut w.unlocked[usize::from(bucket)];
                if result == 0 {
                    list.insert(item);
                } else {
                    list.remove(&item);
                }
                if result == 0 { "CostumeUnlockResult" } else { "CostumeForgetResult" }
            }
            1 | 2 | 3 | 6 | 7 => "CostumeUnlockResult",
            5 | 8 | 9 => "CostumeForgetResult",
            _ => return,
        };
        self.fire(event, vec![EventArg::Item(item), EventArg::Int(i64::from(result))]);
    }

    /// Applies `msg` if it is 0x025A, 0x0259 or 0x0258 (or a friendship message); returns whether it was.
    pub(crate) fn apply_costume(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::CostumeUnlockedItemsSnapshot(m) => {
                let mut w = self.wardrobe.borrow_mut();
                let Wardrobe { unlocked, buckets, .. } = &mut *w;
                unlocked.iter_mut().for_each(BTreeSet::clear);
                for id in &m.item_ids {
                    if let Some(&b) = buckets.get(id).filter(|&&b| b != NO_BUCKET) {
                        unlocked[usize::from(b)].insert(*id);
                    }
                }
            }
            AnyMessage::CostumeItemUnlockSingleResult(m) => self.costume_unlock_result(m.item_id, m.result),
            AnyMessage::CostumeItemUnlockBatchResult(m) => {
                for &id in &m.item_ids {
                    self.costume_unlock_result(id, m.result);
                }
            }
            other => return self.apply_friendship(other),
        }
        true
    }
}

/// `FUN_14041f750`: whether the Holo-Wardrobe can show `def` on the local player. 0 when it can, 0x1f when it is not
/// equippable gear of a costume slot, else `FUN_1403b4710`'s error ([`crate::item::use_error`]) with 0x2a (too low
/// a level) and, but for weapons, 0x29 (no proficiency) taken as 0; a weapon of an item with `Item2.flags` 0x4000
/// also needs its category's proficiency (`FUN_1403ca2b0`), else 0x29.
pub(crate) fn wardrobe_error(u: &Units, data: &ItemData, def: &ItemDef) -> u32 {
    let error = if !def.is_equippable() {
        0x1f
    } else {
        match crate::item::use_error(u, data, def) {
            0x29 if def.item_slot != 20 => 0,
            0x2a => 0,
            e => e,
        }
    };
    if bucket_of_slot(def.item_slot).is_none() {
        return 0x1f;
    }
    if error == 6 || def.flags & 0x4000 == 0 {
        return error;
    }
    if def.item_slot == 20 {
        // FUN_1403ca2b0: a missing row or an empty mask passes.
        let mask = data.proficiencies.get(&def.proficiency).copied().unwrap_or(0);
        if mask != 0 && u.item_proficiencies() & mask == 0 {
            return 0x29;
        }
    }
    0
}

/// `FUN_1400f26a0`: a number argument floored to an integer, `default` when it is nil or absent.
pub(crate) fn int_arg(lua: &Lua, v: Value, default: i32, native: &str) -> mlua::Result<i32> {
    if v.is_nil() {
        return Ok(default);
    }
    match lua.coerce_number(v)? {
        Some(n) => Ok(n.floor() as i64 as i32),
        None => Err(mlua::Error::runtime(format!("bad argument #1 to '{native}' (number expected)"))),
    }
}

/// `CostumesLib`.
pub struct CostumesLib;

impl ApiModule for CostumesLib {
    fn name(&self) -> &'static str {
        "CostumesLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CostumesLib")?;
        t.set(
            "GetCostumeIndex",
            lua.create_function(|lua, ()| {
                let index = units(lua).map_or(-1, |u| u.costume_index.get());
                Ok(i64::from(index) + 1)
            })?,
        )?;
        t.set(
            "GetCostumeCount",
            lua.create_function(|lua, ()| {
                Ok(units(lua).map_or(0, |u| u.reward_property_int(COSTUME_SLOTS, 0)))
            })?,
        )?;
        t.set(
            "GetCostumeMaxCount",
            lua.create_function(|lua, tier: Value| {
                let max = crate::account_item::PREMIUM_TIER_MAX;
                // FUN_140763130: a number argument (`FUN_140056d60`, unsigned) when given, clamped to the highest.
                let tier = match tier {
                    Value::Integer(n) => n as u32,
                    Value::Number(n) => n as i64 as u32,
                    _ => max,
                };
                let value = units(lua)
                    .and_then(|u| u.static_reward_property(tier, COSTUME_SLOTS, 0, true))
                    .map_or(0, |(kind, v)| if kind == 1 { v } else { 0 });
                Ok(value)
            })?,
        )?;
        // FUN_140763300: the result code of `FUN_1403b8dc0(nIndex - 1)`; nothing outside the world.
        t.set(
            "SetCostumeIndex",
            lua.create_function(|lua, index: Value| {
                let index = int_arg(lua, index, 0, "SetCostumeIndex")?;
                Ok(units(lua).map(|u| u.set_costume_index(index.wrapping_sub(1))))
            })?,
        )?;
        // FUN_140763390: the cooldown's time left in seconds.
        t.set(
            "GetCostumeCooldownTimeRemaining",
            lua.create_function(|lua, ()| {
                let ms = units(lua).map_or(0, |u| u.costume_cooldown_left());
                Ok(f64::from(ms as f32 * 0.001))
            })?,
        )?;
        // FUN_140763690: `{ nCurrent, nMax }`.
        t.set(
            "GetUnlockItemCount",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                let (current, max) = units(lua)
                    .map_or((0, UNLOCK_LIMIT_DEFAULT), |u| (u.costume_unlock_count(), u.costume_unlock_limit()));
                t.set("nCurrent", current)?;
                t.set("nMax", max)?;
                Ok(t)
            })?,
        )?;
        // FUN_140763490: the slot's unlocked items the wardrobe can show (module docs).
        t.set(
            "GetUnlockedSlotItems",
            lua.create_function(|lua, (slot, show_unusable): (i64, Value)| {
                let list = lua.create_table()?;
                let show_unusable = !matches!(show_unusable, Value::Nil | Value::Boolean(false));
                let (Some(u), Some(bucket)) = (units(lua), u32::try_from(slot).ok().and_then(bucket_of_slot)) else {
                    return Ok(list);
                };
                let data = crate::item::data(lua);
                for id in u.unlocked_items(bucket) {
                    let Some(def) = data.items.get(&id) else { continue };
                    let error = wardrobe_error(&u, &data, def);
                    if error == 6 || error == 0x1f || (!show_unusable && matches!(error, 0x84 | 0x29 | 0x90)) {
                        continue;
                    }
                    list.raw_push(lua.create_userdata(LuaItem::Data(id))?)?;
                }
                Ok(list)
            })?,
        )?;
        Ok(t)
    }
}
