//! `CraftingLib`'s runecrafting natives over the static tradeskill database's rune lists.
//!
//! **Static data** (`FUN_1405be7d0`, after `FUN_1405bcf90` built the database): it walks `TradeskillSchematic2.tbl`
//! itself, in table order and with no currency filter, and for each row of `tradeSkillId` 22 whose
//! `item2IdOutput` has an item record of family 33 (`Item2Family` rune, record `+0x140`) it pushes the schematic id
//! (`+0xe8`), inserts the item's `powerLevel` (`+0x160`) into the sorted levels (`+0xf8`) and, when the item has a
//! rune set and a set power, the set id into the sorted sets (`+0x108`).
//!
//! A rune's record (`FUN_1404445d0` -> `FUN_14040e460`, family 33 only):
//! - `+0x124` / `+0x128`, the set and its power: `ItemRuneInstance.tbl` (`Item2.itemRuneInstanceId`, record
//!   `+0x170`) `itemSetId` / `itemSetPower`, both kept only when both are non-zero.
//! - `+0x114`, the element mask ([`element_mask`]): over the item's stat slots of type 1 (unit property), the
//!   largest budget; then the `UnitProperty2.itemCraftingGroupFlagBitMask` of each such property whose `flags`
//!   have 4 and whose budget is that largest one (within 0x54 ulps). 0x7f (Fusion) without a type-1 slot or a
//!   budget row. **PROVISIONAL**: the stat and budget rows are taken to be the item's `itemStatId` and
//!   `itemBudgetId` rows (the shapes match `ctx + 0x110` / `+0x108`, where the context sets them was not traced).
//!
//! The natives (an element argument is an `Item.CodeEnumRuneType`, mapped to its bit by `FUN_14049bdc0`: 7..12 to
//! 1..0x20, 13 Fusion to 0x40, anything else to 0; a Fusion rune is one whose mask is 0x7f, an element rune one
//! whose mask is not 0x7f and shares the bit):
//! - `GetRunecraftingLevels()` (`FUN_140597a20`): the sorted levels.
//! - `GetRuneSets(eClass)` (`FUN_140597c90`): the sets, all of them for class 0, else those of the rune
//!   schematics whose item fits the class (`classRequired` 0 or holding bit `class - 1`), each built by
//!   `FUN_140677330` with no power and no active flags ([`set_info`]).
//! - `GetRunecraftingSchematicList(eElement, nLevel, bCraftable, eSlot)` (`FUN_140596fb0`) and
//!   `GetRuneSetSchematicList(idSet, ...)` (`FUN_140597500`): the rune schematics of that element (with no set) or
//!   that set, of that `powerLevel` unless 0, fitting that `ItemSlot.tbl` row's `equippedSlotFlags` when the row
//!   exists and the item has slot flags, craftable now when asked (`FUN_1405e5b90`, [`can_craft`]), with no parent
//!   and a tier; sorted stably by set descending, `powerLevel` descending, quality descending, type ascending and
//!   slot flags descending (`LAB_14059df50`); each entry by `FUN_14059e000`.
//! - `GetRunecraftingSchematicFilters(eElement)` (`FUN_140594980`) and `GetRuneSetSchematicFilters(idSet)`
//!   (`FUN_140595cb0`): over the same schematics (no parent, tier or level filter), the counts per level
//!   (`arLevels`, ascending), per craftable flag (`arCan`, false first) and per `ItemSlot.tbl` row with slot flags
//!   that the item fits (`arSlots`, by slot id).
//! - `GetRunecraftingPropertyIds(eElement)` (`FUN_140598110`): the first 197 `UnitProperty2.tbl` rows (table index
//!   0..0xc4) with `flags & 4` and a crafting group mask, split by whether the mask shares the element's bit.
//!
//! **PROVISIONAL / not built:** `can_craft` counts the schematic's own materials: the profession's material substitution (`FUN_14079e710`, profession `+0x220`) is not
//! traced and the talent reduction (`FUN_1405e6300` type 6) is none.
//!
//! **Rune slots** (`item.rs`: [`RuneLayout`], [`ItemLevels`], [`ItemData::rune_slot_limits`]): each item instance
//! keeps its layout word (`item+0xDC`) and socketed runes (`item+0xBC..`) from `ItemRecord`, 0x056B and 0x056D.
//! - `GetItemsWithRuneSlots(bEquipped, bInventory)` (`FUN_14059c9e0`), `GetValidRuneItems(itemData, nSlot)`
//!   (`FUN_14059ccb0`), `InstallRuneIntoSlot(itemData, tRunes)` (`FUN_14059d250`, 0x085B) and
//!   `GetEngravingInfo([itemData])` (`FUN_14059d130`): see each function. The fit check is `FUN_14056afb0` /
//!   `FUN_14040f1b0` ([`rune_fits`]); the costs `FUN_140513cc0`, `FUN_140513f30`, `FUN_140514170`, `FUN_1405143c0`.
//!
//! **PROVISIONAL** there: the levels block's quality and level are the `Item2` row's (see [`ItemLevels`]); a rune's
//! `ItemSpecial` spells are read through `itemSpecialId00` ([`ItemData::has_special_spell`]); the error texts are
//! the ids `FUN_1403cc530` names, some through a lookup (`FUN_14034bdd0`) whose fallback is not traced.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use mlua::{Lua, MultiValue, Table, Value};
use openstar_rules::Formulas;
use openstar_wire::RuneInstall;

use crate::item::{
    item_of, socket_type_bit, use_error, ItemData, ItemDef, ItemInstance, ItemLevels, LuaItem, RuneLayout,
    EQUIPPED_LOCATION, INVENTORY_LOCATION,
};
use crate::item_tooltip::{spell_fields, SpellSource};
use crate::money::Money;
use crate::ui_event::EventArg;
use crate::unit::ClientRequest;
use crate::tradeskill::{SchematicRow, SCHEMATIC_ONE_USE};
use crate::unit::{units, Units};

/// The runecrafting tradeskill (`Tradeskill.tbl` 22).
pub const TRADESKILL_RUNECRAFTING: u32 = 22;
/// `Item2Family.tbl` 33, runes (`FUN_14040e460` runs only for it).
pub const FAMILY_RUNE: u32 = 0x21;
/// The element mask of a rune with no element: Fusion.
pub const ELEMENT_FUSION_MASK: u32 = 0x7f;
/// `UnitProperty2.tbl` rows `FUN_140598110` walks: table index 0..0xc4.
const PROPERTY_ROWS_WALKED: usize = 0xc5;

/// What `FUN_14040e460` puts in a rune's item record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuneItem {
    /// `powerLevel` (`+0x160`).
    pub power_level: u32,
    /// `+0x124`: `ItemRuneInstance.itemSetId`, 0 unless the set power is also set.
    pub set: u32,
    /// `+0x128`: `ItemRuneInstance.itemSetPower`, 0 unless the set is also set.
    pub set_power: u32,
    /// `+0x114`: the element mask ([`element_mask`]).
    pub element_mask: u32,
}

/// An `ItemSet.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemSetRow {
    /// `localizedTextId` as text.
    pub name: String,
    /// `itemSetBonusId00..11`.
    pub bonuses: [u32; 12],
}

/// An `ItemSetBonus.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SetBonusRow {
    /// `requiredPower` (`+0x04`).
    pub required_power: u32,
    /// `unitProperty2Id` (`+0x08`).
    pub property: u32,
    /// `scalar` (`+0x0c`).
    pub scalar: f32,
    /// `offset` (`+0x10`).
    pub offset: f32,
    /// `spell4Id` (`+0x14`).
    pub spell: u32,
}

/// A `UnitProperty2.tbl` row as the runecrafting natives and the item database's crafting groups read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuneProperty {
    pub id: u32,
    /// `flags` (`+0x24`).
    pub flags: u32,
    /// `itemCraftingGroupFlagBitMask` (`+0x30`).
    pub group_mask: u32,
    /// `localizedTextId` (`+0x1c`) as text.
    pub name: String,
    /// `tooltipDisplayOrder` (`+0x28`).
    pub tooltip_order: u32,
    /// `profiencyFlagEnum` (`+0x2c`): the profession flags (`+0x10`) a circuit board needs for it.
    pub proficiency_flags: u32,
    /// `equippedSlotFlags` (`+0x34`).
    pub slot_flags: u32,
}

/// The runecrafting part of the static tradeskill database and the rows its natives read.
#[derive(Debug, Clone, Default)]
pub struct RuneTables {
    /// `+0xe8`: the rune schematics in table order, with their rows.
    pub schematics: Vec<(u32, SchematicRow)>,
    /// `+0xf8`: the runes' `powerLevel`s, sorted, unique.
    pub levels: Vec<u32>,
    /// `+0x108`: the runes' set ids, sorted, unique.
    pub sets: Vec<u32>,
    /// The family 33 items' rune data by item id.
    pub runes: HashMap<u32, RuneItem>,
    pub item_sets: HashMap<u32, ItemSetRow>,
    pub set_bonuses: HashMap<u32, SetBonusRow>,
    /// `UnitProperty2.tbl` in table order.
    pub properties: Vec<RuneProperty>,
    /// `ItemSlot.tbl` in table order: `(ID, equippedSlotFlags)`.
    pub slots: Vec<(u32, u32)>,
}

impl RuneTables {
    /// `FUN_1405be7d0`'s pass over `TradeskillSchematic2.tbl`, given in table order: keeps the rows of tradeskill 22
    /// whose output is a rune ([`RuneTables::runes`]) and collects their levels and sets.
    pub fn index_schematics(&mut self, rows: impl IntoIterator<Item = (u32, SchematicRow)>) {
        let mut levels = BTreeSet::new();
        let mut sets = BTreeSet::new();
        for (id, row) in rows {
            if row.tradeskill != TRADESKILL_RUNECRAFTING {
                continue;
            }
            let Some(rune) = self.runes.get(&row.output) else { continue };
            levels.insert(rune.power_level);
            if rune.set != 0 && rune.set_power != 0 {
                sets.insert(rune.set);
            }
            self.schematics.push((id, row));
        }
        self.levels = levels.into_iter().collect();
        self.sets = sets.into_iter().collect();
    }

    /// A set's bonuses that have a spell or a property.
    fn bonuses_of<'a>(&'a self, set: &'a ItemSetRow) -> impl Iterator<Item = &'a SetBonusRow> {
        set.bonuses.iter().filter_map(|b| self.set_bonuses.get(b)).filter(|b| b.spell != 0 || b.property != 0)
    }

    /// The largest `requiredPower` of a set's bonuses.
    pub(crate) fn set_max_power(&self, set: &ItemSetRow) -> u32 {
        self.bonuses_of(set).map(|b| b.required_power).max().unwrap_or(0)
    }

    fn property(&self, id: u32) -> Option<&RuneProperty> {
        self.properties.iter().find(|p| p.id == id)
    }
}

/// Whether two floats are within 0x54 units in the last place (the client's near-equality).
fn near(a: f32, b: f32) -> bool {
    // Map the bit patterns onto a line where adjacent floats differ by one.
    let key = |f: f32| {
        let b = f.to_bits() as i32;
        if b < 0 {
            i64::from(i32::MIN) - i64::from(b)
        } else {
            i64::from(b)
        }
    };
    (key(a) - key(b)).abs() <= 0x54
}

/// `FUN_14040e460`'s element mask (record `+0x114`) from the item's stat row (`itemStatTypeEnum00..04`,
/// `itemStatData00..04`) and budget row (`budget00..04`), with `property(id)` giving a `UnitProperty2.tbl` row's
/// `flags` and `itemCraftingGroupFlagBitMask`. [`ELEMENT_FUSION_MASK`] without a type-1 slot or without either row.
pub fn element_mask(
    stat: Option<([u32; 5], [u32; 5])>,
    budget: Option<[f32; 5]>,
    property: impl Fn(u32) -> Option<(u32, u32)>,
) -> u32 {
    let (Some((types, data)), Some(budget)) = (stat, budget) else { return ELEMENT_FUSION_MASK };
    let slots: Vec<usize> = (0..5).filter(|&i| types[i] == 1).collect();
    let Some(max) = slots.iter().map(|&i| budget[i]).reduce(f32::max) else { return ELEMENT_FUSION_MASK };
    slots
        .iter()
        .filter(|&&i| near(budget[i], max))
        .filter_map(|&i| property(data[i]))
        .filter(|&(flags, _)| flags & 4 != 0)
        .fold(0, |mask, (_, group)| mask | group)
}

/// `FUN_14049bdc0`: an `Item.CodeEnumRuneType`'s bit.
pub fn rune_type_mask(rune_type: i64) -> u32 {
    match rune_type {
        7..=12 => 1 << (rune_type - 7),
        13 => 0x40,
        _ => 0,
    }
}

/// Whether a rune of `mask` is of the element `wanted` (a [`rune_type_mask`] value).
fn of_element(wanted: u32, mask: u32) -> bool {
    if wanted & 0x40 != 0 {
        mask == ELEMENT_FUSION_MASK
    } else {
        mask != ELEMENT_FUSION_MASK && wanted & mask != 0
    }
}

/// `FUN_1400f26a0`: an optional integer argument, floored; 0 for nil, none or anything not a number.
fn int_arg(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Integer(i)) => *i,
        Some(Value::Number(n)) => n.floor() as i64,
        Some(Value::String(s)) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n.floor() as i64),
        _ => 0,
    }
}

/// `lua_toboolean`.
fn bool_arg(v: Option<&Value>) -> bool {
    !matches!(v, None | Some(Value::Nil) | Some(Value::Boolean(false)))
}

impl Units {
    pub(crate) fn rune_tables(&self) -> &RuneTables {
        &self.crafting_tables.runes
    }
}

/// Registers the runecrafting natives on `CraftingLib`.
pub(crate) fn register(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetRunecraftingLevels",
        lua.create_function(|lua, _: MultiValue| {
            let levels = units(lua).map(|u| u.rune_tables().levels.clone()).unwrap_or_default();
            lua.create_sequence_from(levels)
        })?,
    )?;
    t.set("GetRuneSets", lua.create_function(|lua, args: MultiValue| rune_sets(lua, int_arg(args.front())))?)?;
    t.set(
        "GetRunecraftingSchematicList",
        lua.create_function(|lua, args: MultiValue| {
            let mask = rune_type_mask(int_arg(args.front()));
            schematic_list(lua, &args, |r| r.set == 0 && of_element(mask, r.element_mask))
        })?,
    )?;
    t.set(
        "GetRuneSetSchematicList",
        lua.create_function(|lua, args: MultiValue| {
            let set = int_arg(args.front()) as u32;
            schematic_list(lua, &args, |r| r.set == set)
        })?,
    )?;
    t.set(
        "GetRunecraftingSchematicFilters",
        lua.create_function(|lua, args: MultiValue| {
            let mask = rune_type_mask(int_arg(args.front()));
            schematic_filters(lua, |r| r.set == 0 && of_element(mask, r.element_mask))
        })?,
    )?;
    t.set(
        "GetRuneSetSchematicFilters",
        lua.create_function(|lua, args: MultiValue| {
            let set = int_arg(args.front()) as u32;
            schematic_filters(lua, |r| r.set == set)
        })?,
    )?;
    t.set(
        "GetRunecraftingPropertyIds",
        lua.create_function(|lua, args: MultiValue| {
            let mask = rune_type_mask(int_arg(args.front()));
            let (mut primary, mut secondary) = (BTreeSet::new(), BTreeSet::new());
            if let Some(u) = units(lua) {
                for p in u.rune_tables().properties.iter().take(PROPERTY_ROWS_WALKED) {
                    if p.flags & 4 == 0 || p.group_mask == 0 {
                        continue;
                    }
                    if mask & p.group_mask != 0 { &mut primary } else { &mut secondary }.insert(p.id);
                }
            }
            let t = lua.create_table()?;
            t.set("arPrimary", lua.create_sequence_from(primary)?)?;
            t.set("arSecondary", lua.create_sequence_from(secondary)?)?;
            Ok(t)
        })?,
    )?;
    t.set(
        "GetItemsWithRuneSlots",
        lua.create_function(|lua, args: MultiValue| items_with_rune_slots(lua, bool_arg(args.front()), bool_arg(args.get(1))))?,
    )?;
    t.set(
        "GetValidRuneItems",
        lua.create_function(|lua, args: MultiValue| {
            valid_rune_items(lua, args.front().unwrap_or(&Value::Nil), int_arg(args.get(1)))
        })?,
    )?;
    t.set(
        "InstallRuneIntoSlot",
        lua.create_function(|lua, args: MultiValue| {
            install_rune(lua, args.front().unwrap_or(&Value::Nil), args.get(1).unwrap_or(&Value::Nil))
        })?,
    )?;
    t.set(
        "GetEngravingInfo",
        lua.create_function(|lua, args: MultiValue| engraving_info(lua, args.front().unwrap_or(&Value::Nil)))?,
    )?;
    Ok(())
}

/// `FUN_140597c90`: `CraftingLib.GetRuneSets(eClass)`.
fn rune_sets(lua: &Lua, class: i64) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let tables = u.rune_tables();
    let ids: Vec<u32> = if class == 0 {
        tables.sets.clone()
    } else {
        let d = crate::item::data(lua);
        let bit = 1u32.checked_shl((class - 1) as u32).unwrap_or(0);
        let mut ids = BTreeSet::new();
        for (_, row) in &tables.schematics {
            let (Some(rune), Some(item)) = (tables.runes.get(&row.output), d.items.get(&row.output)) else { continue };
            if rune.set == 0 || (item.class_required != 0 && item.class_required & bit == 0) {
                continue;
            }
            ids.insert(rune.set);
        }
        ids.into_iter().collect()
    };
    for id in ids {
        if let Some(e) = set_info(lua, &u, id, None)? {
            list.raw_push(e)?;
        }
    }
    Ok(list)
}

/// The power of a set in use, for [`set_info`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SetPower {
    /// `nPower`, left out when 0.
    pub power: u32,
    /// Whether each bonus says if that power reaches it (`bIsActive`).
    pub active: bool,
}

/// `FUN_140677330(ctx, t, setId, power, active flags)`: `{ nSetId, strName, [nPower], arBonuses, nMaxPower }`,
/// nil without an `ItemSet.tbl` row. Each bonus row with a spell or a property gives `{ [bIsActive], nPower }` with
/// the spell's fields ([`spell_fields`]) and the property's (`FUN_1406769c0`); `nMaxPower` is the largest
/// `requiredPower`.
pub(crate) fn set_info(
    lua: &Lua,
    u: &Units,
    id: u32,
    power: Option<SetPower>,
) -> mlua::Result<Option<Table>> {
    let tables = u.rune_tables();
    let Some(set) = tables.item_sets.get(&id) else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("nSetId", id)?;
    t.set("strName", set.name.as_str())?;
    if let Some(p) = power.filter(|p| p.power != 0) {
        t.set("nPower", p.power)?;
    }
    let bonuses = lua.create_table()?;
    for b in tables.bonuses_of(set) {
        let e = lua.create_table()?;
        if let Some(p) = power.filter(|p| p.active) {
            e.set("bIsActive", b.required_power <= p.power)?;
        }
        e.set("nPower", b.required_power)?;
        if b.spell != 0 {
            spell_fields(u, &e, b.spell, SpellSource::OnEquip)?;
        }
        if b.property != 0 {
            property_bonus(tables, &e, b.property, b.offset, b.scalar, None)?;
        }
        bonuses.raw_push(e)?;
    }
    t.set("arBonuses", bonuses)?;
    t.set("nMaxPower", tables.set_max_power(set))?;
    Ok(Some(t))
}

/// `FUN_1406769c0(prop, value, scalar, compared, other)`: a property bonus's fields, none without a `UnitProperty2`
/// row. `other` is the compared item's value: it adds `nDiff`, how much more this one has. Properties 0xaf and 0xb0 are
/// percentages (the value times 100), 0xb2 milliseconds shown as seconds (times 0.001, compared inversely), the
/// others plain. `nValue` only when the value is not 0 (0x54 ulps) or there is something to compare.
pub(crate) fn property_bonus(
    tables: &RuneTables,
    e: &Table,
    property: u32,
    value: f32,
    scalar: f32,
    other: Option<f32>,
) -> mlua::Result<()> {
    let Some(p) = tables.property(property) else { return Ok(()) };
    e.set("strName", p.name.as_str())?;
    let shown = match property {
        0xaf | 0xb0 => {
            e.set("bPercentage", true)?;
            100.0
        }
        0xb2 => {
            e.set("bSeconds", true)?;
            e.set("bInverseCompare", true)?;
            0.001
        }
        _ => {
            e.set("bDefault", true)?;
            1.0
        }
    };
    let value = value * shown;
    e.set("nSortOrder", p.tooltip_order)?;
    e.set("eProperty", property)?;
    if !near(value, 0.0) || other.is_some() {
        e.set("nValue", value)?;
    }
    e.set("nScalar", scalar)?;
    if let Some(other) = other {
        e.set("nDiff", value - other * shown)?;
    }
    Ok(())
}

/// `FUN_1405e5b90(professions, schematic)`: the schematic's tradeskill has a static entry, its output exists and
/// every material with a cost is held (scan mask 0x406) at least that many times. The cap of `GameFormula` 1257 and
/// the talent reduction (none) leave the cost as the count needed.
pub(crate) fn can_craft(lua: &Lua, u: &Units, row: &SchematicRow) -> bool {
    if !u.tradeskill_tables().tradeskills.contains_key(&row.tradeskill) {
        return false;
    }
    let d = crate::item::data(lua);
    if !d.items.contains_key(&row.output) {
        return false;
    }
    row.materials
        .iter()
        .zip(&row.costs)
        .filter(|&(&m, &c)| m != 0 && c != 0)
        .all(|(&m, &c)| u.crafting_material_count(m) >= c)
}

/// The rune schematics `keep` accepts, with their rune and item records.
fn matching<'a>(
    lua: &Lua,
    tables: &'a RuneTables,
    keep: impl Fn(&RuneItem) -> bool,
) -> Vec<(u32, &'a SchematicRow, RuneItem, crate::item::ItemDef)> {
    let d = crate::item::data(lua);
    tables
        .schematics
        .iter()
        .filter_map(|(id, row)| {
            let rune = *tables.runes.get(&row.output)?;
            let item = d.items.get(&row.output)?.clone();
            keep(&rune).then_some((*id, row, rune, item))
        })
        .collect()
}

/// `FUN_140596fb0` / `FUN_140597500` past their first argument: `(nLevel, bCraftable, eSlot)`.
fn schematic_list(lua: &Lua, args: &MultiValue, keep: impl Fn(&RuneItem) -> bool) -> mlua::Result<Table> {
    let level = int_arg(args.get(1)) as u32;
    let craftable = bool_arg(args.get(2));
    let slot = int_arg(args.get(3)) as u32;
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let tables = u.rune_tables();
    let slot_flags = tables.slots.iter().find(|&&(id, _)| id == slot).map(|&(_, f)| f);
    let mut rows: Vec<_> = matching(lua, tables, keep)
        .into_iter()
        .filter(|(_, row, _, item)| {
            (level == 0 || item.power_level == level)
                && slot_flags.is_none_or(|f| item.slot_flags == 0 || f & item.slot_flags != 0)
                && (!craftable || can_craft(lua, &u, row))
                && row.parent == 0
                && row.tier != 0
        })
        .collect();
    rows.sort_by(|a, b| schematic_order(&u, (a.1, &a.3), (b.1, &b.3)));
    for (id, row, _, item) in rows {
        list.raw_push(schematic_entry(lua, &u, id, row, &item, false)?)?;
    }
    Ok(list)
}

/// `LAB_14059df50`, the schematic lists' order: for a runecrafting schematic (the first one's tradeskill 22) the
/// higher rune set (record `+0x124`) first; then the higher `powerLevel` (`+0x160`), the higher quality (`+0x158`),
/// the lower item type (`+0x144`), and for runecrafting the higher slot flags (`+0x180`).
pub(crate) fn schematic_order(
    u: &Units,
    a: (&SchematicRow, &crate::item::ItemDef),
    b: (&SchematicRow, &crate::item::ItemDef),
) -> std::cmp::Ordering {
    let runes = a.0.tradeskill == TRADESKILL_RUNECRAFTING;
    let set = |item: &crate::item::ItemDef| u.rune_tables().runes.get(&item.id).map_or(0, |r| r.set);
    let (a, b) = (a.1, b.1);
    let by_set = if runes { set(b).cmp(&set(a)) } else { std::cmp::Ordering::Equal };
    let by_slot = if runes { b.slot_flags.cmp(&a.slot_flags) } else { std::cmp::Ordering::Equal };
    by_set
        .then(b.power_level.cmp(&a.power_level))
        .then(b.quality.cmp(&a.quality))
        .then(a.item_type.cmp(&b.item_type))
        .then(by_slot)
}

/// `FUN_14059e000(p, t, all)`: `{ nSchematicId, strName, eItemType, eTier, bIsKnown, bIsOneUse, bIsUniversal,
/// strItemTypeName, tSubRecipes }`, the sub-recipes being the children whose output exists that are known, or with
/// `all` every one, each `{ nSchematicId, strName, bIsKnown }`.
pub(crate) fn schematic_entry(
    lua: &Lua,
    u: &Units,
    id: u32,
    row: &SchematicRow,
    item: &crate::item::ItemDef,
    all: bool,
) -> mlua::Result<Table> {
    let d = crate::item::data(lua);
    let prof = u.profession(row.tradeskill);
    let known = |s: u32| prof.as_ref().is_some_and(|p| p.known.contains(&s));
    let t = lua.create_table()?;
    t.set("nSchematicId", id)?;
    t.set("strName", d.text(item.name_text))?;
    t.set("eItemType", item.item_type)?;
    t.set("eTier", row.tier)?;
    t.set("bIsKnown", known(id))?;
    t.set("bIsOneUse", row.flags & SCHEMATIC_ONE_USE != 0)?;
    t.set("bIsUniversal", row.tier == 0 && row.flags & SCHEMATIC_ONE_USE != 0)?;
    if let Some(k) = d.types.get(&item.item_type) {
        t.set("strItemTypeName", d.text(k.text_id))?;
    }
    let subs = lua.create_table()?;
    let tables = u.tradeskill_tables();
    for &child in tables.children.get(&id).into_iter().flatten() {
        let Some(c) = tables.schematics.get(&child) else { continue };
        let Some(out) = d.items.get(&c.output) else { continue };
        if !all && !known(child) {
            continue;
        }
        let s = lua.create_table()?;
        s.set("nSchematicId", child)?;
        s.set("strName", d.text(out.name_text))?;
        s.set("bIsKnown", known(child))?;
        subs.raw_push(s)?;
    }
    t.set("tSubRecipes", subs)?;
    Ok(t)
}

/// `FUN_140594980` / `FUN_140595cb0`: `{ arLevels = { nLevel, nCount }, arCan = { bCanCraft, nCount }, arSlots =
/// { eSlotId, nCount } }` over the rune schematics `keep` accepts.
fn schematic_filters(lua: &Lua, keep: impl Fn(&RuneItem) -> bool) -> mlua::Result<Table> {
    let mut levels: BTreeMap<u32, u32> = BTreeMap::new();
    let mut can: BTreeMap<bool, u32> = BTreeMap::new();
    let mut slots: BTreeMap<u32, u32> = BTreeMap::new();
    if let Some(u) = units(lua) {
        let tables = u.rune_tables();
        for (_, row, _, item) in matching(lua, tables, keep) {
            *levels.entry(item.power_level).or_default() += 1;
            *can.entry(can_craft(lua, &u, row)).or_default() += 1;
            for &(slot, flags) in &tables.slots {
                if flags != 0 && (item.slot_flags == 0 || flags & item.slot_flags != 0) {
                    *slots.entry(slot).or_default() += 1;
                }
            }
        }
    }
    let pairs = |key: &str, map: Vec<(Value, u32)>| -> mlua::Result<Table> {
        let list = lua.create_table()?;
        for (k, n) in map {
            let e = lua.create_table()?;
            e.set(key, k)?;
            e.set("nCount", n)?;
            list.raw_push(e)?;
        }
        Ok(list)
    };
    let t = lua.create_table()?;
    t.set("arLevels", pairs("nLevel", levels.into_iter().map(|(k, n)| (Value::Integer(k.into()), n)).collect())?)?;
    t.set("arCan", pairs("bCanCraft", can.into_iter().map(|(k, n)| (Value::Boolean(k), n)).collect())?)?;
    t.set("arSlots", pairs("eSlotId", slots.into_iter().map(|(k, n)| (Value::Integer(k.into()), n)).collect())?)?;
    Ok(t)
}

/// `GameFormula` row of the add-slot chance (`datafloat0`) and its credit cost factor (`datafloat01`)
/// (`0x3c2`, `FUN_1405a3cf0` / `FUN_140513f30`).
pub const ADD_SLOT_FORMULA: u32 = 0x3c2;
/// `GameFormula` row of the clear cost factor (`datafloat0`, `0x3c3`, `FUN_1405143c0`).
pub const CLEAR_SLOT_FORMULA: u32 = 0x3c3;
/// `GameFormula` row of the reroll chance (`datafloat0`) and its credit cost factor (`datafloat01`) (`0x3c4`,
/// `FUN_1405a3d50` / `FUN_140514170`).
pub const REROLL_SLOT_FORMULA: u32 = 0x3c4;
/// `GameFormula` rows of the service token costs to reroll, add and clear (`dataint0` + `defaultRunes` x
/// `dataint01`; the clear one times the rune's set power plus `dataint02`) (`FUN_140514170`, `FUN_140513f30`,
/// `FUN_1405143c0`).
pub const REROLL_TOKEN_FORMULA: u32 = 0x520;
pub const ADD_TOKEN_FORMULA: u32 = 0x521;
pub const CLEAR_TOKEN_FORMULA: u32 = 0x522;
/// `GameFormula` row of the base credit cost curve (`FUN_140513cc0`).
pub const RUNE_COST_FORMULA: u32 = 0x52f;
/// The account currency the service token costs are in (`+0x10` = `0x900000000`).
const SERVICE_TOKENS: i32 = 9;

/// The generic errors `InstallRuneIntoSlot` raises and the `LocalizedText` ids `FUN_1403cc530` gives them: 1 (bad
/// arguments), 6 (no such rune item), 0x1e (a unique rune already socketed in the equipped gear), 0x20 (the slot holds
/// another rune), 0x70 (the rune does not fit the slot).
pub const RUNE_ERROR_TEXTS: [(i64, u32); 5] = [(1, 0x11fff), (6, 0x12009), (0x1e, 0x12027), (0x20, 0x12049), (0x70, 0xad113)];

/// `FUN_1403cc530(world, code)`: `GenericError(code, text)`.
fn generic_error(u: &Units, code: i64) {
    let text = RUNE_ERROR_TEXTS.iter().find(|&&(c, _)| c == code).and_then(|&(_, t)| u.ui_texts.get(&t));
    u.fire("GenericError", vec![EventArg::Int(code), EventArg::Str(text.cloned().unwrap_or_default())]);
}

/// `FUN_14040f1b0(rune, item2, levels, types, slot)`: whether a rune (with its element mask, record `+0x114`) fits
/// slot `slot` of an item. Both must lack `Item2.flags & 0x4000`, the rune be of family 33, the slot be below the
/// slot count, the rune's slot flags be none or share a bit with the item's, a rune with `Item2.flags & 0x8000`
/// (its levels `+0x20` bit 0) needs an item with it and one with `Item2.flags & 0x800` an item without it, and the
/// rune's `requiredItemLevel` be at most the item's level. Then the slot's element ([`socket_type_bit`]): a rune
/// with no element mask fits none, a 0x40 slot takes any other, else the mask must share its bit.
pub fn rune_fits(rune: &ItemDef, element_mask: u32, item: &ItemDef, levels: &ItemLevels, types: &[u8; 8], slot: u32) -> bool {
    if rune.flags & 0x4000 != 0 || item.flags & 0x4000 != 0 || rune.family != FAMILY_RUNE {
        return false;
    }
    let rune_flag = rune.flags & 0x8000 != 0;
    let item_flag = levels.flags & 1 != 0;
    if slot >= levels.rune_slots
        || (rune.slot_flags != 0 && item.slot_flags & rune.slot_flags == 0)
        || (rune_flag && !item_flag)
        || (rune.flags & 0x800 != 0 && item_flag)
        || rune.required_item_level > levels.level
    {
        return false;
    }
    let bit = types.get(slot as usize).map_or(0, |&t| socket_type_bit(t));
    element_mask != 0 && (bit == 0x40 || element_mask & bit != 0)
}

/// `FUN_14056afb0(world, rune, item2, levels, types, slot)`: the player may use both the rune and the item
/// (`FUN_1403b4710`, [`use_error`]) and the rune fits the slot ([`rune_fits`]).
fn can_socket(u: &Units, d: &ItemData, rune: &ItemDef, item: &ItemDef, levels: &ItemLevels, types: &[u8; 8], slot: u32) -> bool {
    let mask = u.rune_tables().runes.get(&rune.id).map_or(0, |r| r.element_mask);
    use_error(u, d, rune) == 0 && use_error(u, d, item) == 0 && rune_fits(rune, mask, item, levels, types, slot)
}

/// The `Game.ItemData` a native was given, as `FUN_140412ad0` fills its object: the `Item2` record, the levels
/// block, the rune layout and the socketed runes (an `Item2` id alone has no layout word and no runes).
struct RuneTarget {
    instance: Option<ItemInstance>,
    def: ItemDef,
    levels: ItemLevels,
    layout: RuneLayout,
    runes: [u32; 8],
}

fn rune_target(u: &Units, d: &ItemData, v: &Value) -> Option<RuneTarget> {
    let (instance, id) = match item_of(v)? {
        LuaItem::Instance(guid) => {
            let i = u.item(guid)?;
            (Some(i), i.item_id)
        }
        LuaItem::Data(id) | LuaItem::Stack(id, _) => (None, id),
    };
    let def = d.items.get(&id)?.clone();
    let layout = RuneLayout::unpack(instance.map_or(0, |i| i.rune_layout));
    let levels = d.levels(&def, &layout, u.formulas());
    Some(RuneTarget { instance, def, levels, layout, runes: instance.map_or([0; 8], |i| i.runes) })
}

/// `FUN_1403af9e0(world + 0xa0, id)`: how many times rune `id` is socketed in the equipped items, each counted over
/// its first slot-count (at most 8) slots.
fn equipped_rune_count(u: &Units, d: &ItemData, id: u32) -> usize {
    u.items()
        .iter()
        .filter(|i| i.location == EQUIPPED_LOCATION)
        .filter_map(|i| {
            let def = d.items.get(&i.item_id)?;
            let slots = d.levels(def, &RuneLayout::unpack(i.rune_layout), u.formulas()).rune_slots.min(8) as usize;
            Some(i.runes[..slots].iter().filter(|&&r| r == id).count())
        })
        .sum()
}

/// `FUN_14059c9e0`: `CraftingLib.GetItemsWithRuneSlots(bEquipped, bInventory)`: the equipped items, then the
/// inventory's (each in slot order, `FUN_1403d6710`), whose levels block has rune slots.
fn items_with_rune_slots(lua: &Lua, equipped: bool, inventory: bool) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let d = crate::item::data(lua);
    let wanted = [(equipped, EQUIPPED_LOCATION), (inventory, INVENTORY_LOCATION)];
    for location in wanted.iter().filter(|w| w.0).map(|w| w.1) {
        for i in u.items().into_iter().filter(|i| i.location == location) {
            let Some(def) = d.items.get(&i.item_id) else { continue };
            if d.levels(def, &RuneLayout::unpack(i.rune_layout), u.formulas()).rune_slots != 0 {
                list.raw_push(LuaItem::Instance(i.guid))?;
            }
        }
    }
    Ok(list)
}

/// `FUN_14059ccb0`: `CraftingLib.GetValidRuneItems(itemData, nSlot)`: the inventory's items that could go into slot
/// `nSlot` (1-based) of the item. Empty unless the slot is 1..8 and has a socket type. The item's socketed runes
/// that belong to a set (record `+0x124`) exclude every inventory item of the same id, and when one of them has an
/// `ItemSpecial` spell, the candidates with one are excluded too. A candidate must pass the fit check
/// ([`can_socket`]); a unique one (`bindFlags & 2`) going into an equipped item (instance location 0) must not be
/// socketed in the equipped gear already ([`equipped_rune_count`]).
fn valid_rune_items(lua: &Lua, item: &Value, slot: i64) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let d = crate::item::data(lua);
    let slot = (slot as u32).wrapping_sub(1);
    let Some(target) = rune_target(&u, &d, item).filter(|_| slot < 8) else { return Ok(list) };
    if target.layout.types[slot as usize] == 0 {
        return Ok(list);
    }
    let mut set_runes = BTreeSet::new();
    let mut special = false;
    for id in target.runes {
        let Some(rune) = d.items.get(&id) else { continue };
        if u.rune_tables().runes.get(&id).is_some_and(|r| r.set != 0) {
            set_runes.insert(id);
        }
        special |= d.has_special_spell(rune);
    }
    let equipped = target.instance.is_some_and(|i| i.location == EQUIPPED_LOCATION);
    for i in u.items().into_iter().filter(|i| i.location == INVENTORY_LOCATION) {
        let Some(rune) = d.items.get(&i.item_id) else { continue };
        if set_runes.contains(&i.item_id) || (special && d.has_special_spell(rune)) {
            continue;
        }
        if !can_socket(&u, &d, rune, &target.def, &target.levels, &target.layout.types, slot) {
            continue;
        }
        if rune.bind_flags & 2 != 0 && equipped && equipped_rune_count(&u, &d, i.item_id) != 0 {
            continue;
        }
        list.raw_push(LuaItem::Instance(i.guid))?;
    }
    Ok(list)
}

/// `FUN_14059d250`: `CraftingLib.InstallRuneIntoSlot(itemData, tRunes)`. The item must be one of the player's
/// (generic error 1 otherwise). A table second argument may hold at most the item's slot count of entries (its
/// length, else error 1), read in `lua_next` order as integers into the slots (up to 8). Each slot given a rune it
/// does not hold already must be empty (error 0x20), name an item (6), fit ([`can_socket`], 0x70) and, for a unique
/// rune going into an equipped item, not be socketed in the equipped gear (0x1e). Then 0x085B carries the item's
/// guid and the first length entries. Anything but a table sends no runes.
fn install_rune(lua: &Lua, item: &Value, runes: &Value) -> mlua::Result<()> {
    let Some(u) = units(lua) else { return Ok(()) };
    let d = crate::item::data(lua);
    let Some(target) = rune_target(&u, &d, item) else {
        generic_error(&u, 1);
        return Ok(());
    };
    let Some(instance) = target.instance else {
        generic_error(&u, 1);
        return Ok(());
    };
    let mut wanted = [0u32; 8];
    let mut count = 0usize;
    if let Value::Table(t) = runes {
        count = t.raw_len();
        if count as u64 > u64::from(target.levels.rune_slots) {
            generic_error(&u, 1);
            return Ok(());
        }
        // The client writes every entry lua_next gives; past 8 it would run off its array.
        for (slot, pair) in t.clone().pairs::<Value, Value>().take(8).enumerate() {
            wanted[slot] = crate::money::to_int(&pair?.1) as u32;
        }
    }
    for (slot, (&id, &current)) in wanted.iter().zip(&target.runes).enumerate() {
        if id == current || id == 0 {
            continue;
        }
        let code = if current != 0 {
            0x20
        } else if let Some(rune) = d.items.get(&id) {
            if !can_socket(&u, &d, rune, &target.def, &target.levels, &target.layout.types, slot as u32) {
                0x70
            } else if instance.location == EQUIPPED_LOCATION
                && rune.bind_flags & 2 != 0
                && equipped_rune_count(&u, &d, id) != 0
            {
                0x1e
            } else {
                continue;
            }
        } else {
            6
        };
        generic_error(&u, code);
        return Ok(());
    }
    u.push_request(ClientRequest::RuneInstall(RuneInstall {
        item_guid: instance.guid,
        rune_item_ids: wanted[..count.min(8)].to_vec(),
    }));
    Ok(())
}

/// cvttss2si to 32 bits: out of range or NaN gives `i32::MIN`.
fn trunc32(x: f32) -> i32 {
    if x.is_nan() || !(-2147483648.0..2147483648.0).contains(&x) { i32::MIN } else { x as i32 }
}

/// cvttss2si to 64 bits: out of range or NaN gives `i64::MIN`.
fn trunc64(x: f32) -> i64 {
    if x.is_nan() || !(-9.223372e18..9.223372e18).contains(&x) { i64::MIN } else { x as i64 }
}

/// The cost helpers' rounding: up to the next whole number (towards zero below 0), then that many hundreds of
/// copper (silver).
fn whole_silver(x: f32) -> i64 {
    let i = trunc32(x);
    let up = if i == i32::MIN || i as f32 == x { x } else { i.wrapping_add(i32::from(!x.is_sign_negative())) as f32 };
    trunc64(up).wrapping_mul(100)
}

/// `FUN_140513cc0(levels)`: the base credit cost, from `GameFormula` 0x52f's floats and the quality's
/// `runeCostMultiplier`: `e^(f1 * e^(f2 / f3 * level)) * (f0 * multiplier / 100)`, in whole silver. `None` without a
/// quality row or for 0.
fn base_rune_cost(d: &ItemData, f: &Formulas, levels: &ItemLevels) -> Option<i64> {
    let q = d.qualities.get(&levels.quality)?;
    let fl = |c| f.float(RUNE_COST_FORMULA, c, 0.0);
    let scale = fl(0) * q.rune_cost_multiplier / 100.0;
    let e = std::f32::consts::E;
    let curve = e.powf(e.powf(fl(2) / fl(3) * levels.level as f32) * fl(1));
    Some(whole_silver(curve * scale)).filter(|&a| a != 0)
}

/// A credit cost: `base` times `factor` percent, in whole silver; `None` for 0.
fn scaled_cost(base: i64, factor: f32) -> Option<Money> {
    Some(whole_silver(base as f32 * factor / 100.0)).filter(|&a| a != 0).map(Money::credits)
}

/// A service token cost of `dataint0 + defaultRunes * dataint01` of `formula`, times `times`; `None` for 0.
fn token_cost(f: &Formulas, formula: u32, q: &crate::item::QualityRow, times: u64) -> Option<Money> {
    let n = u64::from(f.int(formula, 0, 0));
    let per = u64::from(f.int(formula, 1, 0));
    let amount = u64::from(q.default_runes).wrapping_mul(per).wrapping_add(n).wrapping_mul(times);
    (amount != 0).then(|| Money::account(SERVICE_TOKENS, amount as i64))
}

/// `FUN_140513f30(levels, out, service)`: the cost to add a slot. Credits: the base cost times `GameFormula` 0x3c2
/// `datafloat01` percent; tokens: [`token_cost`] of 0x521. `None` without a quality row.
fn add_cost(d: &ItemData, f: &Formulas, levels: &ItemLevels, service: bool) -> Option<Money> {
    let q = d.qualities.get(&levels.quality)?;
    if service {
        return token_cost(f, ADD_TOKEN_FORMULA, q, 1);
    }
    scaled_cost(base_rune_cost(d, f, levels)?, f.float(ADD_SLOT_FORMULA, 1, 0.0))
}

/// `FUN_140514170(levels, out, service)`: the cost to reroll. Credits: the base cost times `GameFormula` 0x3c4
/// `datafloat01` percent; tokens: [`token_cost`] of 0x520.
fn reroll_cost(d: &ItemData, f: &Formulas, levels: &ItemLevels, service: bool) -> Option<Money> {
    if service {
        return token_cost(f, REROLL_TOKEN_FORMULA, d.qualities.get(&levels.quality)?, 1);
    }
    scaled_cost(base_rune_cost(d, f, levels)?, f.float(REROLL_SLOT_FORMULA, 1, 0.0))
}

/// `FUN_1405143c0(levels, out, rune, 1, service)`: the cost to clear a slot holding `rune`. Credits: the add cost
/// times `GameFormula` 0x3c3 `datafloat0` percent; tokens: [`token_cost`] of 0x522 for the rune's quality, times the
/// rune's set power plus `dataint02`.
fn clear_cost(u: &Units, d: &ItemData, levels: &ItemLevels, rune: &ItemDef, service: bool) -> Option<Money> {
    let f = u.formulas();
    if service {
        let power = u.rune_tables().runes.get(&rune.id).map_or(0, |r| r.set_power);
        let times = u64::from(power).wrapping_add(u64::from(f.int(CLEAR_TOKEN_FORMULA, 2, 0)));
        return token_cost(f, CLEAR_TOKEN_FORMULA, d.qualities.get(&rune.quality)?, times);
    }
    scaled_cost(add_cost(d, f, levels, false)?.amount, f.float(CLEAR_SLOT_FORMULA, 0, 0.0))
}

/// A success chance, `GameFormula` `formula`'s `datafloat0`, set only when it is above 0 and below 1.
fn set_chance(t: &Table, f: &Formulas, formula: u32) -> mlua::Result<()> {
    let chance = f.float(formula, 0, 0.0);
    if chance > 0.0 && chance < 1.0 {
        t.set("nSuccessChance", f64::from(chance))?;
    }
    Ok(())
}

/// Sets `key` to `cost` when there is one.
fn set_cost(t: &Table, key: &str, cost: Option<Money>) -> mlua::Result<()> {
    match cost {
        Some(m) => t.set(key, m),
        None => Ok(()),
    }
}

/// `FUN_14059d130`: `CraftingLib.GetEngravingInfo([itemData])`, filled by `FUN_1405a2a60`, `FUN_1405a24f0` and
/// `FUN_1405a20d0`:
/// - `tClearInfo` (an item with a rune in a slot): `arSlot`, per slot `{ bAllowed, monCost = 0 Credits,
///   monExtractGoldCost, monServiceTokenCost }`, the costs only for a slot holding a rune ([`clear_cost`]).
/// - `tRerollInfo`: `nSuccessChance` (`GameFormula` 0x3c4); with an item, its costs ([`reroll_cost`]) and
///   `arAllowed` (true for each empty slot), and none at all when no slot is empty.
/// - `tAddInfo`: `nSuccessChance` (`GameFormula` 0x3c2); with an item, its costs ([`add_cost`]), and none at all
///   when the slot count is at the second maximum, or the maximum is at most the count less the layout's bonus
///   slots ([`ItemData::rune_slot_limits`]).
fn engraving_info(lua: &Lua, item: &Value) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(t) };
    let d = crate::item::data(lua);
    let f = u.formulas();
    let target = rune_target(&u, &d, item);
    let rune_at = |target: &RuneTarget, slot: usize| target.runes.get(slot).copied().filter(|&r| r != 0);

    // FUN_1405a2a60.
    if let Some(target) = &target {
        let slots = lua.create_table()?;
        let mut any = false;
        for slot in 0..target.levels.rune_slots as usize {
            let e = lua.create_table()?;
            let rune = rune_at(target, slot).and_then(|r| d.items.get(&r));
            if let Some(rune) = rune {
                any = true;
                e.set("monCost", Money::credits(0))?;
                set_cost(&e, "monExtractGoldCost", clear_cost(&u, &d, &target.levels, rune, false))?;
                set_cost(&e, "monServiceTokenCost", clear_cost(&u, &d, &target.levels, rune, true))?;
            }
            e.set("bAllowed", rune.is_some())?;
            slots.raw_push(e)?;
        }
        if any {
            let clear = lua.create_table()?;
            clear.set("arSlot", slots)?;
            t.set("tClearInfo", clear)?;
        }
    }

    // FUN_1405a24f0.
    let reroll = lua.create_table()?;
    set_chance(&reroll, f, REROLL_SLOT_FORMULA)?;
    match &target {
        None => t.set("tRerollInfo", reroll)?,
        Some(target) => {
            set_cost(&reroll, "monCost", reroll_cost(&d, f, &target.levels, false))?;
            set_cost(&reroll, "monServiceTokenCost", reroll_cost(&d, f, &target.levels, true))?;
            let allowed = lua.create_table()?;
            let mut any = false;
            for slot in 0..target.levels.rune_slots as usize {
                let empty = rune_at(target, slot).is_none();
                any |= empty;
                allowed.raw_set(slot + 1, empty)?;
            }
            if any {
                reroll.set("arAllowed", allowed)?;
                t.set("tRerollInfo", reroll)?;
            }
        }
    }

    // FUN_1405a20d0.
    let add = lua.create_table()?;
    set_chance(&add, f, ADD_SLOT_FORMULA)?;
    match &target {
        None => t.set("tAddInfo", add)?,
        Some(target) => {
            let (_, max, max2) = d.rune_slot_limits(&target.def, &target.levels, f);
            let count = target.levels.rune_slots;
            if max2 > count && max > count.wrapping_sub(u32::from(target.layout.bonus)) {
                set_cost(&add, "monCost", add_cost(&d, f, &target.levels, false))?;
                set_cost(&add, "monServiceTokenCost", add_cost(&d, f, &target.levels, true))?;
                t.set("tAddInfo", add)?;
            }
        }
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_mask_takes_the_largest_budget_properties() {
        let prop = |id| match id {
            10 => Some((4, 0x01)),
            11 => Some((4, 0x04)),
            12 => Some((0, 0x10)),
            _ => None,
        };
        // Two properties tie for the largest budget; the third is smaller.
        let stat = Some(([1, 1, 1, 0, 0], [10, 11, 12, 0, 0]));
        assert_eq!(element_mask(stat, Some([2.0, 2.0, 1.0, 9.0, 0.0]), prop), 0x05);
        // A property without flags & 4 at the largest budget adds nothing.
        assert_eq!(element_mask(stat, Some([1.0, 1.0, 3.0, 0.0, 0.0]), prop), 0);
        assert_eq!(element_mask(Some(([2, 0, 0, 0, 0], [10, 0, 0, 0, 0])), Some([1.0; 5]), prop), 0x7f);
        assert_eq!(element_mask(stat, None, prop), 0x7f);
        assert_eq!(element_mask(None, Some([1.0; 5]), prop), 0x7f);
    }

    #[test]
    fn rune_types_map_to_bits() {
        assert_eq!([6, 7, 9, 12, 13, 14].map(rune_type_mask), [0, 1, 4, 0x20, 0x40, 0]);
        assert!(of_element(0x40, 0x7f) && !of_element(0x40, 0x01));
        assert!(of_element(0x02, 0x03) && !of_element(0x02, 0x7f) && !of_element(0x02, 0x01));
    }
}
