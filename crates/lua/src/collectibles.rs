//! `CollectiblesLib` (preloaded, opener `0x140768dd0`): so far `GetMountList` (`FUN_140766e20`).
//! `PetCustomizationLib` (preloaded, opener `0x1406f3de0`): so far `CanCustomize` (`FUN_1406f3d40`).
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
//! - `Game.PetCustomization` has no methods yet.
//!
//! The pet customization records (`world + 0x7e88`, `spec/protocol/_STRUCTS.md` `PetCustomizationRecord`): one per
//! `(pet type, pet id)`, a custom name (UTF-16, up to 31 units at `+0x08`) and four `PetFlair.tbl` slots (`u16` at
//! `+0x48`). 0x012E PetCustomizationSnapshot (`FUN_1403a8920`) fills them and 0x012F PetCustomizationUpdate
//! (`FUN_1403a8d60`) updates one through `FUN_1403a8810` (which creates a missing record empty), then fires
//! `PetCustomizationUpdated` with its `Game.PetCustomization`. `PlayerPathLib.GetScannerName` reads record (0, 0).
//! **PROVISIONAL**: a snapshot is taken to replace every record; its unlocked flair bitmap and counts
//! (`world + 0x7e68`, `+0x7ea8`) are not kept.
//!
//! `PetCustomizationLib.CanCustomize(ePetType, nSpellId)` gives nothing without a first argument or for type 3;
//! otherwise the pet customization manager's (`DAT_140c65a18`, vtable `0x140b68f98`) `+0x28`, `FUN_1404ce430`:
//! true for type 0; for types 1 and 2 (ground mount, hoverboard) and a spell id the spell manager knows, the
//! first `effectType` 36 effect's `dataBits00` creature, its `unitVehicleId` row and that row's `flags & 0x4000`
//! clear, false when any is missing; false for every other type. **PROVISIONAL**: only the tag-5 (`Mount`)
//! spells' effects are loaded, so another spell reads as having no mount effect.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table, UserData};
use openstar_wire::{PetCustomizationSnapshot, PetCustomizationUpdate};

use crate::buff::LuaSpell;
use crate::module::ApiModule;
use crate::unit::{units, Units};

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
}

/// `Game.PetCustomization` (`FUN_1406b7660`): `+8` the pet type (0 scanbot, 1 mount, 2 hoverboard), `+0xc` the
/// pet id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPetCustomization {
    pub pet_type: u32,
    pub pet_id: u32,
}

impl UserData for LuaPetCustomization {}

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

    /// 0x012E (`FUN_1403a8920`): the records.
    pub(crate) fn pet_customization_snapshot(&self, m: &PetCustomizationSnapshot) {
        *self.pet_customizations.borrow_mut() = m.customizations.iter().map(stored).collect();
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
                mlua::IntoLuaMulti::into_lua_multi(can, lua)
            })?,
        )?;
        Ok(t)
    }
}
