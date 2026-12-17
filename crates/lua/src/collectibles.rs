//! `CollectiblesLib` (preloaded, opener `0x140768dd0`): so far `GetMountList` (`FUN_140766e20`), `GetVanityPetList`
//! (`FUN_140767e50`) and `HasPurchasedAllStorePets` (`FUN_140768b80`).
//! `PetCustomizationLib` (preloaded, opener `0x1406f3de0`): so far `CanCustomize` (`FUN_1406f3d40`),
//! `GetUnlockedPetFlairByType` (`FUN_1406f3b00`) and `GetCustomization` (`FUN_1406f3cc0`), with the
//! `Game.PetCustomization` and `Game.PetFlair` objects.
//!
//! The spell manager (`DAT_140c65b70`) keeps, from `Spell4.tbl` at load (`FUN_14055e180`), the list at `+0x7f0`:
//! `Spell4Base.ID` of every kept `Spell4` row whose `spell4TagId00..04` holds tag 5 (`Mount`), in row order, with
//! no de-duplication. `GetMountList` walks it and, per base id:
//! - `nSpellId` is its tier-1 `Spell4` row (`+0x618`); none, or no spell object, skips it;
//! - `bIsKnown` is the first record's tier in the Ability Book (`world + 0xAA8`, record `+8`) being non-zero; an
//!   unknown mount whose tags hold 11 is skipped;
//! - the first effect of `effectType` 36 gives `nPreviewCreatureId` (`dataBits03`, else `dataBits00`) and
//!   `nPreviewHoverboardItemDisplay` (`dataBits04`); `Creature2[dataBits00].unitVehicleId`'s `UnitVehicle` row gives
//!   `bIsHoverboard` (`vehicleTypeEnum == 4`) and, through `DAT_140c65a18` vtable `+0x28` (`FUN_1404ce430`),
//!   `bCanCustomize` (`flags & 0x4000` clear; false with no effect, creature or vehicle);
//! - `bIsRentalMount` is tag 9, `bCanUseOnSecondaryBars` `uiFlags` bit 0 clear, `strName` the base's name and
//!   `strDescription` the `Spell4.localizedTextIdActionBarTooltip` text (`FUN_140564760`);
//! - `custPetCustomization` is a `Game.PetCustomization` of `(bIsHoverboard + 1, nSpellId)` (`FUN_1406b7660`) and
//!   `splObject` the `Game.Spell` (`FUN_1403d3470`).
//!
//! **PROVISIONAL**:
//! - The load-time checks that drop a `Spell4` row (its referenced rows existing, `FUN_140568260`) are not
//!   applied; every tagged row with a base is listed.
//! - `strDescription` is the raw text: the client runs it through the Weasel formatter (`DAT_140c63648`) with no
//!   arguments, and `FUN_140564760`'s pet-switch and `world + 0x1588` overrides are not modelled.
//! - The player's own spell copies (`world + 0x7d18`) are not modelled; the static spell is used.
//! - An effect record counts only when its effect type's row has `flags & 1` (`FUN_140567950`); that check is
//!   not applied.
//!
//! The vanity pets: `FUN_14055e180` also keeps, at `+0x7e0`, the base ids of the `Spell4` rows tagged 10
//! (`VanityPet`). `GetVanityPetList` walks it as `GetMountList` walks the mounts (tier-1 spell, spell object, Ability
//! Book, tag 11 hiding an unknown pet) and gives `nId`, `nSpellId`, `strName`, `bIsKnown`, `bCanUseOnSecondaryBars`,
//! `strDescription` (raw, as for mounts), `nPreviewCreatureId` (the first `effectType` 137 effect's `dataBits00`,
//! else 0) and `splObject`. `HasPurchasedAllStorePets` walks the same list and is false at the first pet that is
//! unknown and tagged 11.
//!
//! The pet customization records (`world + 0x7e88`, `spec/protocol/_STRUCTS.md` `PetCustomizationRecord`): one per
//! `(pet type, pet id)`, a custom name (UTF-16, up to 31 units at `+0x08`) and four `PetFlair.tbl` slots (`u16` at
//! `+0x48`). 0x012E PetCustomizationSnapshot (`FUN_1403a8920`) fills them and 0x012F PetCustomizationUpdate
//! (`FUN_1403a8d60`) updates one through `FUN_1403a8810` (which creates a missing record empty), then fires
//! `PetCustomizationUpdated` with its `Game.PetCustomization`. `PlayerPathLib.GetScannerName` reads record (0, 0).
//! **PROVISIONAL**: a snapshot is taken to replace every record.
//!
//! The unlocked flair: `world + 0x7e68` maps a flair type to the `PetFlair.tbl` ids unlocked of it (in unlock order,
//! no duplicates) and `world + 0x7ea8` a flair id to its unlock count. 0x012E clears the counts (not the lists) and,
//! for each set bit of its 512-bit MSB-first bitmap, looks the bit up in the pet customization manager's map
//! (`DAT_140c65a18 + 0x10`: unlock bit index to row), adds the row's id to its type's list if absent and counts it.
//! 0x068D PetFlairUnlocked (`FUN_1403a8e10`) does the same for one id with a row, then fires
//! `PetFlairUnlocked(petFlair)`; 0x023B PetFlairCleared (`FUN_1403a96e0`) clears both and fires `PetFlairCleared`.
//! **PROVISIONAL**: the bit map is built from each row's `unlockBitIndex00` and its non-zero `unlockBitIndex01`; how
//! the manager fills it at load is not traced. The system chat line 0x068D prints (`0xb78d2`) is not modelled.
//!
//! `Game.PetFlair` (a `PetFlair.tbl` row): `GetId` (`FUN_1406b6560`), `GetName` (`FUN_1406b65e0`, the `spell4Id`
//! spell's name; **PROVISIONAL**: the decompiler hides which spell text is read, taken as the base name),
//! `GetFlairType` (`FUN_1406b6870`, 8 with no row), `GetTooltip` (`FUN_1406b6900`), `GetItemDisplay`
//! (`FUN_1406b69b0`), `GetUnlockCount` (`FUN_1406b6ac0`) and `__eq` (`FUN_1406b7b50`, same row id).
//! `Game.PetCustomization`: `GetPetType`, `GetObjectId`, `GetNumSlots`, `GetSlotFlair`, `CanSetFlairInSlot`,
//! `SetFlairInSlot` / `ClearFlairInSlot` (0x07ED, `FUN_1403a9940`), `GetPreviewAttachSlot` and `__eq`
//! (`FUN_1406b78e0`). **PROVISIONAL**: a scanbot's (type 0) flair rules are not modelled, so `CanSetFlairInSlot`
//! is false for it.
//!
//! `PetCustomizationLib.CanCustomize(ePetType, nSpellId)` gives nothing without a first argument or for type 3;
//! otherwise the pet customization manager's (`DAT_140c65a18`, vtable `0x140b68f98`) `+0x28`, `FUN_1404ce430`:
//! true for type 0; for types 1 and 2 (ground mount, hoverboard) and a spell id the spell manager knows, the
//! first `effectType` 36 effect's `dataBits00` creature, its `unitVehicleId` row and that row's `flags & 0x4000`
//! clear, false when any is missing; false for every other type. **PROVISIONAL**: only the tag-5 (`Mount`)
//! spells' effects are loaded, so another spell reads as having no mount effect.

use std::collections::{BTreeMap, HashMap};

use mlua::{IntoLuaMulti, Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{PetCustomizationSnapshot, PetCustomizationUpdate};

use crate::buff::LuaSpell;
use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `Spell.CodeEnumSpellTag`: a rental mount.
const TAG_RENTAL: u32 = 9;
/// A tag that hides the mount until it is known.
const TAG_HIDDEN_UNTIL_KNOWN: u32 = 11;
/// `UnitVehicle.vehicleTypeEnum` of a hoverboard.
const VEHICLE_HOVERBOARD: u32 = 4;
/// `UnitVehicle.flags` bit that rules out customization.
const VEHICLE_NO_CUSTOMIZE: u32 = 0x4000;

/// The first `effectType` 36 record of a spell: `dataBits00`, `dataBits03`, `dataBits04`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MountEffect {
    pub data0: u32,
    pub data3: u32,
    pub data4: u32,
}

/// The data `GetMountList` reads.
#[derive(Debug, Clone, Default)]
pub struct MountData {
    /// `mgr + 0x7f0`: base ids of the tag-5 `Spell4` rows, in row order.
    pub bases: Vec<u32>,
    /// The first `effectType` 36 effect by `Spell4` id, in `Spell4Effects.tbl` row order.
    pub effects: HashMap<u32, MountEffect>,
    /// `(vehicleTypeEnum, flags)` of each creature's `unitVehicleId` row, by `Creature2.ID`.
    pub vehicles: HashMap<u32, (u32, u32)>,
    /// `mgr + 0x7e0`: base ids of the tag-10 (`VanityPet`) `Spell4` rows, in row order.
    pub vanity_pets: Vec<u32>,
    /// The first `effectType` 137 effect's `dataBits00` by `Spell4` id (the pet's preview creature).
    pub pet_creatures: HashMap<u32, u32>,
}

/// `Game.PetCustomization` (`FUN_1406b7660`): `+8` the pet type (0 scanbot, 1 mount, 2 hoverboard), `+0xc` the
/// pet id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPetCustomization {
    pub pet_type: u32,
    pub pet_id: u32,
}

/// `Game.PetCustomization` methods not built here.
const CUSTOMIZATION_NOT_BUILT: &[(&str, u64)] = &[("GetSlotsByFlairType", 0x1406b7200)];

/// A slot argument: the integer, or `None` when it is missing or not a number.
fn slot_arg(v: &Value) -> Option<i64> {
    match v {
        Value::Integer(n) => Some(*n),
        Value::Number(n) => Some(*n as i64),
        _ => None,
    }
}

/// The flair id of a `Game.PetFlair` argument.
fn flair_arg(v: &Value) -> Option<u32> {
    match v {
        Value::UserData(ud) => ud.borrow::<LuaPetFlair>().ok().map(|f| f.0),
        _ => None,
    }
}

impl UserData for LuaPetCustomization {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x1406b6ce0 / 0x1406b6d60.
        m.add_method("GetPetType", |_, this, ()| Ok(this.pet_type));
        m.add_method("GetObjectId", |_, this, ()| Ok(this.pet_id));
        // 0x1406b6de0: a scanbot's `PathScientistScanBotProfile.socketCount`, 4 for a mount or hoverboard.
        m.add_method("GetNumSlots", |lua, this, ()| {
            Ok(match this.pet_type {
                0 => units(lua).and_then(|u| u.scanbot_profiles.get(&this.pet_id).map(|r| r.socket_count)).unwrap_or(0),
                1 | 2 => 4,
                _ => 0,
            })
        });
        // 0x1406b6e80: the record's flair in the slot (the record is created when missing).
        m.add_method("GetSlotFlair", |lua, this, slot: Value| {
            let Some(slot) = slot_arg(&slot).filter(|s| (0..4).contains(s)) else { return Ok(MultiValue::new()) };
            let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
            let id = u32::from(u.pet_customization(this.pet_type, this.pet_id).flair[slot as usize]);
            let flair = u.pet_flairs.rows.contains_key(&id).then_some(LuaPetFlair(id));
            flair.into_lua_multi(lua)
        });
        // 0x1406b6f30: FUN_1403a9770.
        m.add_method("CanSetFlairInSlot", |lua, this, (flair, slot): (Value, Value)| {
            let (Some(flair), Some(slot)) = (flair_arg(&flair), slot_arg(&slot)) else { return Ok(false) };
            Ok(units(lua).is_some_and(|u| u.can_set_flair(this.pet_type, this.pet_id, slot, flair)))
        });
        // 0x1406b7040 / 0x1406b7140: FUN_1403a9940.
        m.add_method("SetFlairInSlot", |lua, this, (flair, slot): (Value, Value)| {
            let (Some(flair), Some(slot)) = (flair_arg(&flair), slot_arg(&slot)) else { return Ok(false) };
            Ok(units(lua).is_some_and(|u| u.set_flair(this.pet_type, this.pet_id, slot, flair)))
        });
        m.add_method("ClearFlairInSlot", |lua, this, slot: Value| {
            let Some(slot) = slot_arg(&slot) else { return Ok(false) };
            Ok(units(lua).is_some_and(|u| u.set_flair(this.pet_type, this.pet_id, slot, 0)))
        });
        // 0x1406b7550: the visual slot a flair previews in (66..69 for a mount or hoverboard).
        m.add_method("GetPreviewAttachSlot", |_, this, slot: Value| {
            let Some(slot) = slot_arg(&slot).filter(|s| (0..4).contains(s)) else { return Ok(0) };
            Ok(match this.pet_type {
                1 | 2 => 0x42 + slot,
                0 if slot == 0 => 0x42,
                _ => 0,
            })
        });
        for &(name, addr) in CUSTOMIZATION_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("PetCustomization:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let get = |v: &Value| match v {
                Value::UserData(ud) => ud.borrow::<LuaPetCustomization>().ok().map(|c| *c),
                _ => None,
            };
            Ok(matches!((get(&a), get(&b)), (Some(a), Some(b)) if a == b))
        });
    }
}

/// A `PetFlair.tbl` row (`FUN_140224d00`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PetFlairRow {
    /// `unlockBitIndex00` / `unlockBitIndex01` (`+0x04`, `+0x08`).
    pub unlock_bits: [u32; 2],
    /// `type` (`+0x0c`), 0..7.
    pub kind: u32,
    /// `spell4Id` (`+0x10`).
    pub spell4_id: u32,
    /// `localizedTextIdTooltip` (`+0x14`), as text.
    pub tooltip: String,
    /// `itemDisplayId00` / `itemDisplayId01` (`+0x18`, `+0x1c`).
    pub item_displays: [u32; 2],
    /// `prerequisiteId` (`+0x20`).
    pub prerequisite: u32,
}

/// `PetFlair.tbl` by `ID`, and the unlock bit index map (`DAT_140c65a18 + 0x10`).
#[derive(Debug, Clone, Default)]
pub struct PetFlairs {
    pub rows: HashMap<u32, PetFlairRow>,
    /// Unlock bit index to row id.
    by_bit: HashMap<u32, u32>,
}

impl PetFlairs {
    /// The rows by `ID`, with the bit map from each row's `unlockBitIndex00` and non-zero `unlockBitIndex01`
    /// (**PROVISIONAL**).
    pub fn new(rows: HashMap<u32, PetFlairRow>) -> PetFlairs {
        let mut by_bit = HashMap::new();
        let mut ids: Vec<u32> = rows.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let [b0, b1] = rows[&id].unlock_bits;
            by_bit.entry(b0).or_insert(id);
            if b1 != 0 {
                by_bit.entry(b1).or_insert(id);
            }
        }
        PetFlairs { rows, by_bit }
    }
}

/// The unlocked flair (`world + 0x7e68`, `+0x7ea8`).
#[derive(Debug, Clone, Default)]
pub struct PetFlairUnlocks {
    /// Flair type to the unlocked ids, in unlock order.
    pub by_type: BTreeMap<u32, Vec<u32>>,
    /// Flair id to its unlock count.
    pub counts: BTreeMap<u32, u32>,
}

impl PetFlairUnlocks {
    fn unlock(&mut self, id: u32, kind: u32) {
        let list = self.by_type.entry(kind).or_default();
        if !list.contains(&id) {
            list.push(id);
        }
        *self.counts.entry(id).or_insert(0) += 1;
    }
}

/// `Game.PetFlair` over a `PetFlair.tbl` row id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPetFlair(pub u32);

/// `Game.PetFlair` methods not built here.
const FLAIR_NOT_BUILT: &[(&str, u64)] = &[("GetDescription", 0x1406b66c0), ("GetIconPath", 0x1406b67a0)];

impl UserData for LuaPetFlair {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        fn row<R>(lua: &Lua, id: u32, f: impl FnOnce(&Units, &PetFlairRow) -> R) -> Option<R> {
            let u = units(lua)?;
            let row = u.pet_flairs.rows.get(&id)?;
            Some(f(&u, row))
        }
        // FUN_1406b6560: the row's ID, 0 with no row.
        m.add_method("GetId", |lua, this, ()| Ok(row(lua, this.0, |_, _| this.0).unwrap_or(0)));
        // FUN_1406b65e0: the flair spell's name, "" without one.
        m.add_method("GetName", |lua, this, ()| {
            Ok(row(lua, this.0, |u, r| u.spells.get(r.spell4_id).map(|s| u.spell_text(s.name_text_id).to_string()))
                .flatten()
                .unwrap_or_default())
        });
        // FUN_1406b6870: `type`, 8 with no row.
        m.add_method("GetFlairType", |lua, this, ()| Ok(row(lua, this.0, |_, r| r.kind).unwrap_or(8)));
        // FUN_1406b6900: the tooltip text, nil with no row.
        m.add_method("GetTooltip", |lua, this, ()| Ok(row(lua, this.0, |_, r| r.tooltip.clone())));
        // FUN_1406b69b0: the item display a slot shows, by the flair type.
        m.add_method("GetItemDisplay", |lua, this, slot: Value| {
            let slot = slot_arg(&slot).unwrap_or(0);
            Ok(row(lua, this.0, |_, r| match (r.kind, slot) {
                (1 | 2 | 5, 0) | (3 | 6, 1) | (4 | 7, 2) => r.item_displays[0],
                (4 | 7, 3) => r.item_displays[1],
                _ => 0,
            })
            .unwrap_or(0))
        });
        // FUN_1406b6ac0 -> FUN_1403a9c40: the unlock count.
        m.add_method("GetUnlockCount", |lua, this, ()| {
            Ok(row(lua, this.0, |u, _| u.pet_flair_unlocks.borrow().counts.get(&this.0).copied().unwrap_or(0))
                .unwrap_or(0))
        });
        for &(name, addr) in FLAIR_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("PetFlair:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        // FUN_1406b7b50: the same row; false when either has none.
        m.add_meta_function(MetaMethod::Eq, |lua, (a, b): (Value, Value)| {
            let ok = match (flair_arg(&a), flair_arg(&b)) {
                (Some(a), Some(b)) => {
                    a == b && units(lua).is_some_and(|u| u.pet_flairs.rows.contains_key(&a))
                }
                _ => false,
            };
            Ok(ok)
        });
    }
}

/// A pet customization record (`world + 0x7e88`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PetCustomizationRecord {
    /// The custom name (`+0x08`), "" for none.
    pub name: String,
    /// The `PetFlair.tbl` IDs in slots 0..3 (`+0x48`), 0 for empty.
    pub flair: [u16; 4],
}

/// The records by `(pet type, pet id)`.
pub type PetCustomizations = BTreeMap<(u32, u32), PetCustomizationRecord>;

/// A wire record as the client stores it: the name cut to 31 UTF-16 units, each slot's low 16 bits.
fn stored(r: &openstar_wire::PetCustomizationRecord) -> ((u32, u32), PetCustomizationRecord) {
    let units = r.custom_name.units();
    let name = String::from_utf16_lossy(&units[..units.len().min(31)]);
    let flair = r.flair_slot_ids.map(|id| id as u16);
    ((u32::from(r.pet_type), r.pet_id), PetCustomizationRecord { name, flair })
}

impl Units {
    /// `FUN_1403a8810(world, type, id)`: the record, created empty when there is none.
    pub fn pet_customization(&self, pet_type: u32, pet_id: u32) -> PetCustomizationRecord {
        self.pet_customizations.borrow_mut().entry((pet_type, pet_id)).or_default().clone()
    }

    /// 0x012E (`FUN_1403a8920`): the unlocked flair bitmap, then the records.
    pub(crate) fn pet_customization_snapshot(&self, m: &PetCustomizationSnapshot) {
        {
            let mut unlocks = self.pet_flair_unlocks.borrow_mut();
            unlocks.counts.clear();
            for bit in 0..512u32 {
                if m.unlocked_flair_bitmap[(bit / 8) as usize] & (1 << (7 - bit % 8)) == 0 {
                    continue;
                }
                let Some(&id) = self.pet_flairs.by_bit.get(&bit) else { continue };
                if let Some(row) = self.pet_flairs.rows.get(&id) {
                    unlocks.unlock(id, row.kind);
                }
            }
        }
        *self.pet_customizations.borrow_mut() = m.customizations.iter().map(stored).collect();
    }

    /// 0x068D (`FUN_1403a8e10`): one more unlock of a flair with a row, then `PetFlairUnlocked(petFlair)`.
    pub(crate) fn pet_flair_unlocked(&self, id: u32) {
        let Some(row) = self.pet_flairs.rows.get(&id) else { return };
        self.pet_flair_unlocks.borrow_mut().unlock(id, row.kind);
        self.fire("PetFlairUnlocked", vec![EventArg::PetFlair(id)]);
    }

    /// 0x023B (`FUN_1403a96e0`): no flair unlocked, then `PetFlairCleared`.
    pub(crate) fn pet_flairs_cleared(&self) {
        *self.pet_flair_unlocks.borrow_mut() = PetFlairUnlocks::default();
        self.fire("PetFlairCleared", Vec::new());
    }

    /// `FUN_1403a99d0`: the flair has a row, is in its type's unlocked list, and its prerequisite (if any) passes
    /// for the player.
    fn flair_unlocked(&self, id: u32) -> bool {
        let Some(row) = self.pet_flairs.rows.get(&id) else { return false };
        let listed = self.pet_flair_unlocks.borrow().by_type.get(&row.kind).is_some_and(|l| l.contains(&id));
        listed
            && (row.prerequisite == 0
                || self.player().is_some_and(|p| self.check_prerequisite(p, row.prerequisite) == Some(true)))
    }

    /// `FUN_1403a9770`: whether `flair` (0 to clear) can go in the pet's `slot`.
    pub fn can_set_flair(&self, pet_type: u32, pet_id: u32, slot: i64, flair: u32) -> bool {
        if flair != 0 && !self.flair_unlocked(flair) {
            return false;
        }
        // DAT_140c65a18 vtable +0x28 (`CanCustomize`).
        let customizable = match pet_type {
            0 => true,
            1 | 2 => self.mount_customizable(pet_id),
            _ => false,
        };
        // A scanbot's rules are not modelled (PROVISIONAL); other types take no flair.
        if !customizable || !matches!(pet_type, 1 | 2) {
            return false;
        }
        let Some(row) = self.pet_flairs.rows.get(&flair) else { return flair == 0 };
        match row.kind {
            2 | 5 => slot == 0,
            3 | 6 => slot == 1,
            4 | 7 if slot == 2 || slot == 3 => {
                let record = self.pet_customization(pet_type, pet_id);
                let other = u32::from(record.flair[if slot == 2 { 3 } else { 2 }]);
                other != flair || self.pet_flair_unlocks.borrow().counts.get(&flair).copied().unwrap_or(0) > 1
            }
            _ => false,
        }
    }

    /// `FUN_1403a9940`: queues 0x07ED when the flair can go in the slot.
    fn set_flair(&self, pet_type: u32, pet_id: u32, slot: i64, flair: u32) -> bool {
        if !self.can_set_flair(pet_type, pet_id, slot, flair) {
            return false;
        }
        self.push_request(ClientRequest::PetSetFlairInSlot(openstar_wire::PetSetFlairInSlot {
            pet_type: pet_type as u8,
            pet_id,
            flair_slot_index: slot as u16,
            flair_id: flair as u16,
        }));
        true
    }

    /// 0x012F (`FUN_1403a8d60`): the record's new name and slots, then `PetCustomizationUpdated(custPet)`.
    pub(crate) fn pet_customization_update(&self, m: &PetCustomizationUpdate) {
        let (key, record) = stored(&m.customization);
        self.pet_customizations.borrow_mut().insert(key, record);
        self.fire("PetCustomizationUpdated", vec![crate::ui_event::EventArg::PetCustomization(key.0, key.1)]);
    }
}

impl Units {
    /// Sets the mount list's data.
    pub fn with_mounts(mut self, mounts: MountData) -> Units {
        self.mounts = mounts;
        self
    }

    /// Sets `PetFlair.tbl`.
    pub fn with_pet_flairs(mut self, flairs: PetFlairs) -> Units {
        self.pet_flairs = flairs;
        self
    }
}

impl Units {
    /// `FUN_1404ce430`: whether the spell's mount vehicle can be customized.
    fn mount_customizable(&self, spell_id: u32) -> bool {
        if spell_id == 0 || self.spells.get(spell_id).is_none() {
            return false;
        }
        let Some(effect) = self.mounts.effects.get(&spell_id) else { return false };
        self.mounts.vehicles.get(&effect.data0).is_some_and(|(_, flags)| flags & VEHICLE_NO_CUSTOMIZE == 0)
    }
}

/// `FUN_140766e20`.
fn mount_list(lua: &Lua, u: &Units) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let book = u.ability_book();
    for &base_id in &u.mounts.bases {
        let Some(spell_id) = u.spells.spell4_for(base_id, 1) else { continue };
        let Some(spell) = u.spells.get(spell_id) else { continue };
        let has = |tag: u32| spell.tags.contains(&tag);
        let known = book.iter().find(|(id, _)| *id == base_id).is_some_and(|(_, tiers)| tiers[0] != 0);
        if !known && has(TAG_HIDDEN_UNTIL_KNOWN) {
            continue;
        }
        let effect = u.mounts.effects.get(&spell_id).copied().unwrap_or_default();
        let vehicle = u.mounts.vehicles.get(&effect.data0).copied();
        let hoverboard = vehicle.is_some_and(|(kind, _)| kind == VEHICLE_HOVERBOARD);
        let e = lua.create_table()?;
        e.set("nId", base_id)?;
        e.set("nSpellId", spell_id)?;
        e.set("strName", u.spell_text(spell.name_text_id))?;
        e.set("bIsKnown", known)?;
        e.set("bCanUseOnSecondaryBars", crate::ability_book::on_secondary_bars(spell))?;
        e.set("strDescription", u.spell_text(spell.description_text_id))?;
        e.set("nPreviewCreatureId", if effect.data3 != 0 { effect.data3 } else { effect.data0 })?;
        e.set("nPreviewHoverboardItemDisplay", effect.data4)?;
        e.set("bIsHoverboard", hoverboard)?;
        e.set("bIsRentalMount", has(TAG_RENTAL))?;
        e.set("bCanCustomize", vehicle.is_some_and(|(_, flags)| flags & VEHICLE_NO_CUSTOMIZE == 0))?;
        e.set(
            "custPetCustomization",
            LuaPetCustomization { pet_type: u32::from(hoverboard) + 1, pet_id: spell_id },
        )?;
        e.set("splObject", LuaSpell(spell_id))?;
        list.raw_push(e)?;
    }
    Ok(list)
}

/// The vanity pets `FUN_140767e50` and `FUN_140768b80` walk: `(base id, tier-1 spell id, known)`, the unknown
/// ones tagged 11 marked by `hidden`.
fn vanity_pets(u: &Units) -> Vec<(u32, u32, bool, bool)> {
    let book = u.ability_book();
    let mut out = Vec::new();
    for &base_id in &u.mounts.vanity_pets {
        let Some(spell_id) = u.spells.spell4_for(base_id, 1) else { continue };
        let Some(spell) = u.spells.get(spell_id) else { continue };
        let known = base_id != 0 && book.iter().find(|(id, _)| *id == base_id).is_some_and(|(_, tiers)| tiers[0] != 0);
        let hidden = !known && spell.tags.contains(&TAG_HIDDEN_UNTIL_KNOWN);
        out.push((base_id, spell_id, known, hidden));
    }
    out
}

/// `FUN_140767e50`.
fn vanity_pet_list(lua: &Lua, u: &Units) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for (base_id, spell_id, known, hidden) in vanity_pets(u) {
        let Some(spell) = u.spells.get(spell_id).filter(|_| !hidden) else { continue };
        let e = lua.create_table()?;
        e.set("nId", base_id)?;
        e.set("nSpellId", spell_id)?;
        e.set("strName", u.spell_text(spell.name_text_id))?;
        e.set("bIsKnown", known)?;
        e.set("bCanUseOnSecondaryBars", crate::ability_book::on_secondary_bars(spell))?;
        e.set("strDescription", u.spell_text(spell.description_text_id))?;
        e.set("nPreviewCreatureId", u.mounts.pet_creatures.get(&spell_id).copied().unwrap_or(0))?;
        e.set("splObject", LuaSpell(spell_id))?;
        list.raw_push(e)?;
    }
    Ok(list)
}

/// `CollectiblesLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CollectiblesLib;

impl ApiModule for CollectiblesLib {
    fn name(&self) -> &'static str {
        "CollectiblesLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set(
            "GetMountList",
            lua.create_function(|lua, ()| match units(lua) {
                Some(u) => mount_list(lua, &u),
                None => lua.create_table(),
            })?,
        )?;
        t.set(
            "GetVanityPetList",
            lua.create_function(|lua, ()| match units(lua) {
                Some(u) => vanity_pet_list(lua, &u),
                None => lua.create_table(),
            })?,
        )?;
        // FUN_140768b80: false at the first unknown pet tagged 11.
        t.set(
            "HasPurchasedAllStorePets",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_none_or(|u| !vanity_pets(&u).iter().any(|&(_, _, _, hidden)| hidden)))
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "CollectiblesLib")?;
        Ok(t)
    }
}

/// `PetCustomizationLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct PetCustomizationLib;

impl ApiModule for PetCustomizationLib {
    fn name(&self) -> &'static str {
        "PetCustomizationLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "PetCustomizationLib")?;
        t.set(
            "CanCustomize",
            lua.create_function(|lua, (kind, spell): (Option<i64>, Option<i64>)| {
                let Some(kind) = kind.filter(|&k| k != 3) else { return Ok(mlua::MultiValue::new()) };
                let can = match kind {
                    0 => true,
                    1 | 2 => units(lua).is_some_and(|u| u.mount_customizable(spell.unwrap_or(0) as u32)),
                    _ => false,
                };
                can.into_lua_multi(lua)
            })?,
        )?;
        // FUN_1406f3b00: the unlocked flair of a type (0..7), nothing for none.
        t.set(
            "GetUnlockedPetFlairByType",
            lua.create_function(|lua, kind: Value| {
                let Some(kind) = slot_arg(&kind).filter(|k| (0..8).contains(k)) else { return Ok(MultiValue::new()) };
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                let Some(ids) = u.pet_flair_unlocks.borrow().by_type.get(&(kind as u32)).cloned() else {
                    return Ok(MultiValue::new());
                };
                let list = lua.create_table()?;
                for (i, id) in ids.into_iter().enumerate() {
                    // FUN_140434100 pushes nil for a missing row.
                    if u.pet_flairs.rows.contains_key(&id) {
                        list.raw_set(i + 1, LuaPetFlair(id))?;
                    }
                }
                list.into_lua_multi(lua)
            })?,
        )?;
        // FUN_1406f3cc0: a `Game.PetCustomization` of (type, lua_tointeger(id)); nothing for no type or type 3.
        t.set(
            "GetCustomization",
            lua.create_function(|lua, (kind, id): (Value, Value)| {
                let Some(kind) = slot_arg(&kind).filter(|&k| k != 3) else { return Ok(MultiValue::new()) };
                let pet_id = crate::costume::to_integer(lua, &id) as u32;
                LuaPetCustomization { pet_type: kind as u32, pet_id }.into_lua_multi(lua)
            })?,
        )?;
        Ok(t)
    }
}
