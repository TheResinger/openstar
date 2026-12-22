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
//! The costume records: 0x00D9 CostumeList (`FUN_1403cc270`) and 0x00D8 CostumeUpdate (`FUN_1403cc360`) store each
//! `CostumeRecord` by scope, 0 into the 12 character costumes (`world + 0x578`, stride 0x48), 1 into the 5
//! mannequins (`world + 0x8d8`); neither fires an event. 0x0257 CostumeSaveResult (`0x1403eddd2`) fires
//! `CostumeSaveResult(scope, index, result)`.
//!
//! - `GetCostume(nIndex)` (`FUN_1407633f0`): nil above 12; else `idx = nIndex - 1`, and below `CostumeSlots` (a
//!   signed compare, so `GetCostume(0)` is the costume of index -1, the equipped items alone, which the stock
//!   `Costumes` addon shows as `knEquipmentCostumeIndex`) a [`Costume`] built by `FUN_1407402b0(L, idx, 0, 0)`.
//! - `Game.Costume` (methods `0x140c5f200`, the object `FUN_14073f5c0` fills): the record's items and mask as a
//!   working copy, and each slot's three `DyeColorRamp` ids as a baseline (from the equipped items' dye words, then
//!   the record's) and a working copy. A packed dye word with bit 31 has three 10-bit `rampIndex`es, turned into
//!   row ids through `FUN_14073ffc0`'s hash of the rows with `componentMapEnum` 1. The slot argument is `eSlot`
//!   1..6 or 20 (buckets 0..6); any other is invalid. `GetId` (`FUN_140740430`) is the index plus 1;
//!   `GetSlotItem` / `GetSlotItemIcon` / `IsSlotVisible` / `GetSlotDyes` read the working copy; `SetSlotItem`
//!   (`FUN_140740a40`) takes an inventory id first (`v >> 8`, `v & 0xff`), else a non-negative item id, else
//!   clears the slot, and needs the item's `ItemSlot` to be `eSlot` and the item unlocked; `SetSlotVisible`,
//!   `SetSlotDyes`, `HasChanges`, `DiscardChanges`, `GetCostOfChanges` (`FUN_14073faf0`, the dye cost
//!   `FUN_14070c8c0`) and `SaveChanges` (`FUN_140740f60`, 0x0255 when the change is free) as their docs say.
//!   `Costume.is` (`0x14073f300`) is [`CostumeLib`].
//!
//! **PROVISIONAL**: the slot before 0x025E is taken as none (-1); `SetCostumeIndex` and `GetCostume` without a
//! number argument take 0 (`FUN_1400f26a0`'s default); `wardrobe_error` inherits `item::use_error`'s provisional
//! parts (the required faction, error 0x84, passes); the parts of `Game.Costume` marked so below.
//!
//! `GetActiveMannequinCostume` (`0x140763b90`) is nil unless a housing mannequin is being dressed
//! (`DAT_140c4df28`, whose costume index at `+0x64` is not 0xffff); then it pushes that mannequin's costume
//! (`FUN_1407402b0(L, index, 1, mannequin + 0x58)`). Only the housing code sets the mannequin
//! (`0x1403a78c8`), and housing decor is not built, so it is always nil here. Not yet: the paid save through the
//! `ActionConfirmButton` (`FUN_14051fe90`).

use std::collections::{BTreeSet, HashMap};

use mlua::{Lua, MetaMethod, Table, UserData, UserDataMethods, Value};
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
    /// The 12 character costume records (`world + 0x578`, stride 0x48).
    costumes: [CostumeRecord; COSTUME_RECORDS],
    /// The 5 mannequin costume records (`world + 0x8d8`).
    mannequins: [CostumeRecord; MANNEQUIN_RECORDS],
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

    /// Whether the Holo-Wardrobe has `item` unlocked.
    pub(crate) fn costume_item_unlocked(&self, item: u32) -> bool {
        self.wardrobe.borrow().unlocked.iter().any(|bucket| bucket.contains(&item))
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

    /// Applies `msg` if it is 0x025A, 0x0259, 0x0258, 0x00D9, 0x00D8 or 0x0257 (or a friendship message); returns
    /// whether it was.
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
            AnyMessage::CostumeList(m) => {
                for r in &m.costumes {
                    self.store_costume_record(r);
                }
            }
            AnyMessage::CostumeUpdate(m) => self.store_costume_record(&m.costume),
            // 0x1403eddd2: `CostumeSaveResult(scope, index, result)`, the scope before the index.
            AnyMessage::CostumeSaveResult(m) => self.fire(
                "CostumeSaveResult",
                vec![
                    EventArg::Int(i64::from(m.costume_scope)),
                    EventArg::Int(i64::from(m.costume_index)),
                    EventArg::Int(i64::from(m.result)),
                ],
            ),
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

/// The character costume records (`world + 0x578`).
pub const COSTUME_RECORDS: usize = 12;
/// The mannequin costume records (`world + 0x8d8`).
pub const MANNEQUIN_RECORDS: usize = 5;
/// A costume's slots: `ItemSlot` 1..6 and 20, as the buckets.
pub const COSTUME_SLOTS_PER_COSTUME: usize = 7;
/// A packed dye word's flag: its three 10-bit ramp indices are set.
const DYED: u32 = 0x8000_0000;
/// `GameFormula` row of the per-channel dye cost (`FUN_14070c8c0`): `dataint0..04` the channels' base cost,
/// `datafloat0..02` the level curve.
pub const DYE_COST_FORMULA: u32 = 0x25a;
/// `GameFormula` row of the per-slot dye cost multipliers (`FUN_14070c8c0`): `datafloat0` for `ItemSlot` 1 and 2,
/// `datafloat02` for 3 and 4, `datafloat01` for 5 and 6.
pub const DYE_SLOT_FORMULA: u32 = 0x52e;
/// `GameFormula` row whose `dataint0` is the Service Token price of any paid change (`FUN_14073faf0`).
pub const DYE_TOKEN_FORMULA: u32 = 0x498;
/// The account currency `GetCostOfChanges(true)` is in (`+0x10` = `0x900000000`): Service Tokens.
const SERVICE_TOKENS: i32 = 9;

/// One saved costume (`world + 0x578 + index * 0x48`): the record 0x00D9 / 0x00D8 carry
/// (`spec/protocol/_STRUCTS.md` `CostumeRecord`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CostumeRecord {
    /// `+0x00..+0x18`: the slots' `Item2` ids, 0 for none.
    pub items: [u32; COSTUME_SLOTS_PER_COSTUME],
    /// `+0x1c..+0x34`: the slots' packed dye words.
    pub dyes: [u32; COSTUME_SLOTS_PER_COSTUME],
    /// `+0x38`: the visibility mask, bit per slot.
    pub mask: u32,
}

/// A `DyeColorRamp.tbl` row as `Game.Costume` reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DyeRampRow {
    /// `localizedTextIdName`'s string (`GetSlotDyes`' `strName`).
    pub name: String,
    /// `rampIndex` (`+0x0c`).
    pub ramp_index: u32,
    /// `costMultiplier` (`+0x10`).
    pub cost_multiplier: f32,
    /// `componentMapEnum` (`+0x14`).
    pub component_map: u32,
    /// `flags` (`+0x04`): `GameLib.GetKnownDyes` lists only rows with bit 2.
    pub flags: u32,
    /// `prerequisiteId` (`+0x18`): 0 for none.
    pub prerequisite: u32,
}

/// The rows `Game.Costume` reads: `DyeColorRamp.tbl` by `ID` and `ItemDisplay.dyeChannelFlags` (`+0xf8`) by `ID`.
#[derive(Debug, Clone, Default)]
pub struct CostumeTables {
    pub(crate) ramps: HashMap<u32, DyeRampRow>,
    /// `FUN_14073ffc0`'s hash: the rows with `componentMapEnum` 1, by `rampIndex`.
    by_ramp_index: HashMap<u32, u32>,
    pub(crate) display_dye_channels: HashMap<u32, u32>,
}

impl CostumeTables {
    /// From the `DyeColorRamp` rows by id and `ItemDisplay.dyeChannelFlags` by id. A later row of the same ramp
    /// index replaces an earlier one (**PROVISIONAL**: the hash's insert on a duplicate key is not traced).
    pub fn new(ramps: HashMap<u32, DyeRampRow>, display_dye_channels: HashMap<u32, u32>) -> CostumeTables {
        let mut ids: Vec<u32> = ramps.keys().copied().collect();
        ids.sort_unstable();
        let by_ramp_index =
            ids.iter().filter(|id| ramps[id].component_map == 1).map(|&id| (ramps[&id].ramp_index, id)).collect();
        CostumeTables { ramps, by_ramp_index, display_dye_channels }
    }

    /// A packed dye word's three channels as `DyeColorRamp` ids: each 10-bit ramp index through the hash, 0 for an
    /// index of 0 or one the hash lacks (**PROVISIONAL**: the client's miss value).
    fn unpack(&self, word: u32) -> [u32; 3] {
        [0, 10, 20].map(|shift| match word >> shift & 0x3ff {
            0 => 0,
            index => self.by_ramp_index.get(&index).copied().unwrap_or(0),
        })
    }

    /// Three `DyeColorRamp` ids as a packed dye word (bit 31 and the rows' ramp indices), 0 for no dye at all.
    pub(crate) fn pack(&self, ids: [u32; 3]) -> u32 {
        if ids == [0; 3] {
            return 0;
        }
        let index = |id: u32| self.ramps.get(&id).map_or(0, |r| r.ramp_index & 0x3ff);
        DYED | index(ids[0]) | index(ids[1]) << 10 | index(ids[2]) << 20
    }
}

impl Units {
    /// Sets `DyeColorRamp.tbl` and the `ItemDisplay` dye channels.
    pub fn with_costume_tables(mut self, tables: CostumeTables) -> Units {
        self.costume_tables = tables;
        self
    }

    /// `FUN_1403cc270` / `FUN_1403cc360`: stores a record by scope, scope 0 into the 12 costumes, 1 into the 5
    /// mannequins; another scope or an index out of range is dropped.
    fn store_costume_record(&self, r: &openstar_wire::CostumeRecord) {
        let record = CostumeRecord { items: r.slot_item_ids, dyes: r.slot_dyes_packed, mask: r.slot_visibility_mask };
        let Ok(index) = usize::try_from(r.costume_index) else { return };
        let mut w = self.wardrobe.borrow_mut();
        let slot = match r.costume_scope {
            0 => w.costumes.get_mut(index),
            1 => w.mannequins.get_mut(index),
            _ => None,
        };
        if let Some(slot) = slot {
            *slot = record;
        }
    }

    /// `FUN_1407402b0`'s record: type 0 the costumes, type 1 the mannequins. **PROVISIONAL**: a record the server
    /// has not sent reads as zeroes.
    pub fn costume_record(&self, index: i32, kind: u32) -> Option<CostumeRecord> {
        let index = usize::try_from(index).ok()?;
        let w = self.wardrobe.borrow();
        match kind {
            0 => w.costumes.get(index).copied(),
            1 => w.mannequins.get(index).copied(),
            _ => None,
        }
    }

    /// `FUN_1407402b0(L, index, kind, extra)`: the costume over that record; none without a record unless the
    /// index is -1 (the costume of the equipped items alone).
    pub fn costume(&self, data: &ItemData, index: i32, kind: u32, extra: u64) -> Option<Costume> {
        if index != -1 && self.costume_record(index, kind).is_none() {
            return None;
        }
        let mut c = Costume { index, kind, extra, ..Costume::default() };
        self.fill_costume(data, &mut c);
        Some(c)
    }

    /// `FUN_14073f5c0`: rebuilds `c` from the equipped items' dyes and its record.
    fn fill_costume(&self, data: &ItemData, c: &mut Costume) {
        c.mask = u32::MAX;
        c.items = [0; COSTUME_SLOTS_PER_COSTUME];
        c.baseline = [[0; 3]; COSTUME_SLOTS_PER_COSTUME];
        let tables = &self.costume_tables;
        // FUN_1403d6710(world + 0xa0): the equipped items.
        for item in self.items().iter().filter(|i| i.location == crate::item::EQUIPPED_LOCATION) {
            let Some(bucket) = data.items.get(&item.item_id).and_then(|d| bucket_of_slot(d.item_slot)) else {
                continue;
            };
            if item.dyes & DYED != 0 {
                c.baseline[bucket] = tables.unpack(item.dyes);
            }
        }
        if let Some(r) = self.costume_record(c.index, c.kind) {
            c.items = r.items;
            c.mask = r.mask;
            for i in 0..COSTUME_SLOTS_PER_COSTUME {
                if r.items[i] != 0 {
                    c.baseline[i] = [0; 3];
                }
                if r.dyes[i] & DYED != 0 {
                    c.baseline[i] = tables.unpack(r.dyes[i]);
                }
            }
        }
        c.dyes = c.baseline;
        c.changed = false;
    }

    /// `FUN_14073fa10`: whether `c` differs from its record (mask, items) or its baseline dyes. With no record only
    /// the costume of index -1 compares, and only its dyes.
    fn costume_has_changes(&self, c: &Costume) -> bool {
        match self.costume_record(c.index, c.kind) {
            Some(r) => r.mask != c.mask || r.items != c.items || c.dyes != c.baseline,
            None => c.index == -1 && c.dyes != c.baseline,
        }
    }

    /// `FUN_14070c8c0`: one channel's dye cost on `def`, none when the channel's base cost is 0 or the item is not
    /// of `ItemSlot` 1..6. `base * slot * ramp * a^((level + b) / c)` as an `f32`, rounded up, at least 1.
    /// **PROVISIONAL**: the level is the player unit's `+0x38` (taken as its level, 0 without a player), and
    /// `FUN_1408fbfc0` is taken as `powf`.
    pub(crate) fn dye_cost(&self, def: &ItemDef, channel: usize, ramp_multiplier: f32) -> Option<u64> {
        let f = self.formulas();
        let base = f.int(DYE_COST_FORMULA, channel, 0);
        if base == 0 {
            return None;
        }
        let slot = match def.item_slot {
            1 | 2 => f.float(DYE_SLOT_FORMULA, 0, 0.0),
            3 | 4 => f.float(DYE_SLOT_FORMULA, 2, 0.0),
            5 | 6 => f.float(DYE_SLOT_FORMULA, 1, 0.0),
            _ => return None,
        };
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        let curve = |col| f.float(DYE_COST_FORMULA, col, 0.0);
        let (a, b, c) = (curve(0), curve(1), curve(2));
        let x = (level as f32 + b) / c;
        let v = a.powf(x) * slot * ramp_multiplier * base as f32;
        let mut n = v as i64;
        if v > 0.0 && n as f32 != v {
            n += 1;
        }
        Some(n.max(1) as u64)
    }

    /// `FUN_14073faf0(c, out, tokens)`: the price of `c`'s changes, in credits, or with `tokens` in Service Tokens
    /// (`GameFormula` 0x498 `dataint0` for any non-zero credit price). 0 without changes. Each slot's item (the
    /// costume's, else the equipped item at `{0, slot}`) is charged for every channel whose dye differs from the
    /// baseline and that its `ItemDisplay.dyeChannelFlags` has. **PROVISIONAL**: the equipped item's slot is the
    /// costume slot index (so the weapon reads equipped slot 6), and a channel whose new dye has no
    /// `DyeColorRamp` row (a removed dye) or an item without an `ItemDisplay` row costs nothing.
    pub fn costume_cost(&self, data: &ItemData, c: &Costume, tokens: bool) -> crate::money::Money {
        let mut total = 0u64;
        if c.changed {
            for i in 0..COSTUME_SLOTS_PER_COSTUME {
                let def = data.items.get(&c.items[i]).or_else(|| {
                    let item = self.item_at(crate::item::EQUIPPED_LOCATION, i as u32)?;
                    data.items.get(&item.item_id)
                });
                let Some(def) = def else { continue };
                for ch in 0..3 {
                    if c.dyes[i][ch] == c.baseline[i][ch] {
                        continue;
                    }
                    let Some(ramp) = self.costume_tables.ramps.get(&c.dyes[i][ch]) else { continue };
                    let Some(&flags) = self.costume_tables.display_dye_channels.get(&def.item_display) else {
                        continue;
                    };
                    if flags & 1 << ch != 0 {
                        total += self.dye_cost(def, ch, ramp.cost_multiplier).unwrap_or(0);
                    }
                }
            }
        }
        if tokens {
            let price = if total != 0 { u64::from(self.formulas().int(DYE_TOKEN_FORMULA, 0, 0)) } else { 0 };
            crate::money::Money::account(SERVICE_TOKENS, price as i64)
        } else {
            crate::money::Money::credits(total as i64)
        }
    }
}

/// A `Game.Costume` (`FUN_14073f5c0`'s 0xe8-byte userdata): a working copy of one costume record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Costume {
    /// `+0x08`: the record index, -1 for the equipped items' costume.
    pub index: i32,
    /// `+0x0c`: 0 a character costume, 1 a mannequin.
    pub kind: u32,
    /// `+0x10`.
    pub extra: u64,
    /// `+0x18..+0x30`: the slots' items, the working copy.
    pub items: [u32; COSTUME_SLOTS_PER_COSTUME],
    /// `+0x34`: the visibility mask, the working copy.
    pub mask: u32,
    /// `+0x38..+0x88`: the slots' three `DyeColorRamp` ids as saved.
    pub baseline: [[u32; 3]; COSTUME_SLOTS_PER_COSTUME],
    /// `+0x8c..+0xdc`: the same, the working copy.
    pub dyes: [[u32; 3]; COSTUME_SLOTS_PER_COSTUME],
    /// `+0xe0`: `HasChanges`.
    pub changed: bool,
}

impl Costume {
    /// `FUN_14073f4c0`: the same costume, and either neither has changes or both have the same changes.
    fn same(&self, o: &Costume) -> bool {
        self.index == o.index
            && self.kind == o.kind
            && self.extra == o.extra
            && ((!self.changed && !o.changed)
                || (self.mask == o.mask && self.items == o.items && self.baseline == o.baseline && self.dyes == o.dyes))
    }
}

/// The methods' slot argument: `eSlot` 1..6 are 0..5, 20 is 6, anything else none.
fn slot_arg(v: &Value) -> Option<usize> {
    let n = match v {
        Value::Integer(n) => *n,
        Value::Number(n) => *n as i64,
        _ => return None,
    };
    u32::try_from(n).ok().and_then(bucket_of_slot)
}

/// `lua_tointeger`: a number (or numeric string) truncated, else 0.
pub(crate) fn to_integer(lua: &Lua, v: &Value) -> i64 {
    match v {
        Value::Integer(n) => *n,
        Value::Number(n) => *n as i64,
        Value::String(_) => lua.coerce_number(v.clone()).ok().flatten().map_or(0, |n| n as i64),
        _ => 0,
    }
}

fn costume_of(v: &Value) -> Option<Costume> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<Costume>().ok().map(|c| c.clone())
}

/// `FUN_140740710`'s entry for one dye: `nId`, and with a `DyeColorRamp` row `nRampIndex` and `strName`.
/// **PROVISIONAL**: the key set is read from the method's strings and the stock `Costumes` addon's use (`nId`,
/// `nRampIndex`), not traced field by field.
fn dye_entry(lua: &Lua, u: Option<&Units>, id: u32) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nId", id)?;
    if let Some(row) = u.and_then(|u| u.costume_tables.ramps.get(&id)) {
        t.set("nRampIndex", row.ramp_index)?;
        t.set("strName", row.name.as_str())?;
    }
    Ok(t)
}

impl UserData for Costume {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14073f250 -> FUN_14073f4c0.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(match (costume_of(&a), costume_of(&b)) {
                (Some(a), Some(b)) => a.same(&b),
                _ => false,
            })
        });
        // FUN_140740430.
        m.add_method("GetId", |_, c, ()| Ok(i64::from(c.index) + 1));
        // FUN_1407404a0: the working item's `Game.ItemData`; nil for an invalid slot or an empty one.
        m.add_method("GetSlotItem", |lua, c, slot: Value| {
            let Some(i) = slot_arg(&slot) else { return Ok(Value::Nil) };
            let id = c.items[i];
            if id == 0 || !crate::item::data(lua).items.contains_key(&id) {
                return Ok(Value::Nil);
            }
            Ok(Value::UserData(lua.create_userdata(LuaItem::Data(id))?))
        });
        // FUN_140740560: the working item's icon (`def + 0x1e8`).
        m.add_method("GetSlotItemIcon", |lua, c, slot: Value| {
            let Some(i) = slot_arg(&slot) else { return Ok(None) };
            Ok(crate::item::data(lua).items.get(&c.items[i]).map(|d| d.icon.clone()))
        });
        // FUN_140740660.
        m.add_method("IsSlotVisible", |_, c, slot: Value| Ok(slot_arg(&slot).is_some_and(|i| c.mask >> i & 1 != 0)));
        // FUN_140740710: the three working dyes.
        m.add_method("GetSlotDyes", |lua, c, slot: Value| {
            let Some(i) = slot_arg(&slot) else { return Ok(Value::Nil) };
            let u = units(lua);
            let list = lua.create_table()?;
            for &id in &c.dyes[i] {
                list.raw_push(dye_entry(lua, u.as_deref(), id)?)?;
            }
            Ok(Value::Table(list))
        });
        // FUN_140740a40 (module docs).
        m.add_method_mut("SetSlotItem", |lua, c, (slot, item): (Value, Value)| {
            let Some(i) = slot_arg(&slot) else { return Ok(false) };
            let Some(u) = units(lua) else { return Ok(false) };
            if c.index == -1 {
                return Ok(false);
            }
            let data = crate::item::data(lua);
            let v = to_integer(lua, &item);
            // FUN_1403ac780(world + 0xa0, {v >> 8, v & 0xff}), then FUN_140417b50(L, 3). **PROVISIONAL**:
            // FUN_140417b50 is taken as the item id of a number or `Game.ItemData`, and an id it finds no `Item2` row
            // for clears the slot as a negative one does.
            let at = u.item_at((v >> 8 & 0xff) as u16, (v & 0xff) as u32).map(|it| it.item_id);
            let id = at.or_else(|| if v >= 0 { crate::item::item_id_of(lua, &item) } else { None });
            let def = id.and_then(|id| data.items.get(&id));
            let id = match def {
                Some(def) => {
                    if def.item_slot as i64 != slot_number(&slot) {
                        return Ok(false);
                    }
                    // FUN_1403b91d0: the id among the slot's unlocked items.
                    if !u.wardrobe.borrow().unlocked[i].contains(&def.id) {
                        return Ok(false);
                    }
                    def.id
                }
                None => 0,
            };
            if c.items[i] != id {
                c.items[i] = id;
                c.dyes[i] = [0; 3];
            }
            c.changed = u.costume_has_changes(c);
            Ok(true)
        });
        // FUN_140740c00: true when the mask changed.
        m.add_method_mut("SetSlotVisible", |lua, c, (slot, visible): (Value, Value)| {
            let Some(i) = slot_arg(&slot) else { return Ok(false) };
            let before = c.mask;
            if matches!(visible, Value::Nil | Value::Boolean(false)) {
                c.mask &= !(1 << i);
            } else {
                c.mask |= 1 << i;
            }
            if let Some(u) = units(lua) {
                c.changed = u.costume_has_changes(c);
            }
            Ok(c.mask != before)
        });
        // FUN_140740d30: each dye at least 0.
        m.add_method_mut("SetSlotDyes", |lua, c, (slot, a, b, d): (Value, Value, Value, Value)| {
            let Some(i) = slot_arg(&slot) else { return Ok(false) };
            c.dyes[i] = [a, b, d].map(|v| to_integer(lua, &v).clamp(0, i64::from(u32::MAX)) as u32);
            if let Some(u) = units(lua) {
                c.changed = u.costume_has_changes(c);
            }
            Ok(true)
        });
        // FUN_140740e10.
        m.add_method("HasChanges", |_, c, ()| Ok(c.changed));
        // FUN_140740e80: rebuilt from the record; false for a costume with neither a record nor index -1.
        m.add_method_mut("DiscardChanges", |lua, c, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            if c.index != -1 && u.costume_record(c.index, c.kind).is_none() {
                return Ok(false);
            }
            u.fill_costume(&crate::item::data(lua), c);
            Ok(true)
        });
        // FUN_140741000 -> FUN_14073faf0.
        m.add_method("GetCostOfChanges", |lua, c, tokens: Value| {
            let tokens = !matches!(tokens, Value::Nil | Value::Boolean(false));
            Ok(match units(lua) {
                Some(u) => u.costume_cost(&crate::item::data(lua), c, tokens),
                None if tokens => crate::money::Money::account(SERVICE_TOKENS, 0),
                None => crate::money::Money::credits(0),
            })
        });
        // FUN_140740f60: free changes only; the paid path is the `ActionConfirmButton` (`FUN_14051fe90`), not
        // built here.
        m.add_method("SaveChanges", |lua, c, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            if !c.changed || u.costume_cost(&crate::item::data(lua), c, false).amount > 0 {
                return Ok(false);
            }
            u.push_request(ClientRequest::CostumeSave(save_request(c, false)));
            Ok(true)
        });
    }
}

/// The `eSlot` number itself, for comparing with an item's `ItemSlot`.
fn slot_number(v: &Value) -> i64 {
    match v {
        Value::Integer(n) => *n,
        Value::Number(n) => *n as i64,
        _ => -1,
    }
}

/// `FUN_14073fe40(c, tokens)`: 0x0255 from the working copy.
fn save_request(c: &Costume, tokens: bool) -> openstar_wire::CostumeSaveRequest {
    openstar_wire::CostumeSaveRequest {
        costume_index: c.index,
        costume_scope: (c.kind & 3) as u8,
        costume_guid_or_owner: c.extra,
        slots: std::array::from_fn(|i| openstar_wire::CostumeSlotEntry { item_id: c.items[i], dyes: c.dyes[i] }),
        slot_visibility_mask: c.mask,
        use_service_tokens: tokens,
    }
}

/// `Costume` (preloaded, `FUN_14073ffc0`): `is` alone.
pub struct CostumeLib;

impl ApiModule for CostumeLib {
    fn name(&self) -> &'static str {
        "Costume"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14073f300: whether the value is a `Game.Costume`.
        t.set("is", lua.create_function(|_, v: Value| Ok(costume_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "Costume")?;
        Ok(t)
    }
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
        // 0x140763b90: no housing mannequin is ever being dressed (see the module docs).
        t.set("GetActiveMannequinCostume", lua.create_function(|_, ()| Ok(Value::Nil))?)?;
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
        // FUN_1407633f0: nil above 12; else slot `nIndex - 1` below `CostumeSlots` (an integer, else 0; signed, so
        // 0 gives the equipped items' costume, index -1) as `FUN_1407402b0(L, idx, 0, 0)`.
        t.set(
            "GetCostume",
            lua.create_function(|lua, index: Value| {
                let index = int_arg(lua, index, 0, "GetCostume")?;
                let Some(u) = units(lua) else { return Ok(None) };
                if index > 12 {
                    return Ok(None);
                }
                let idx = index - 1;
                if idx >= u.reward_property_int(COSTUME_SLOTS, 0) as i32 {
                    return Ok(None);
                }
                Ok(u.costume(&crate::item::data(lua), idx, 0, 0))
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
