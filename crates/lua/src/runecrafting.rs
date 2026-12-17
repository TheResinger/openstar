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
//! **PROVISIONAL / not built:** `splBonus` is the bonus's `Spell4` as a `Game.Spell` (the key is the stock
//! `RuneSets` addon's; whether the client drops a spell it cannot resolve is not traced). `can_craft` counts the
//! schematic's own materials: the profession's material substitution (`FUN_14079e710`, profession `+0x220`) is not
//! traced and the talent reduction (`FUN_1405e6300` type 6) is none. `GetEngravingInfo`, `InstallRuneIntoSlot`,
//! `GetValidRuneItems` and `GetItemsWithRuneSlots` need an item instance's rune slots (`ItemRecord` `+0xBC..`,
//! `spec/protocol/0x056D-ItemSlotValues.md`), which the item store does not keep.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use mlua::{Lua, MultiValue, Table, Value};

use crate::buff::LuaSpell;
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

/// A `UnitProperty2.tbl` row as the runecrafting natives read it.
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
        if let Some(e) = set_info(lua, tables, id)? {
            list.raw_push(e)?;
        }
    }
    Ok(list)
}

/// `FUN_140677330(ctx, t, setId, power 0, no active flags)`: `{ nSetId, strName, arBonuses, nMaxPower }`, nil
/// without an `ItemSet.tbl` row. Each bonus row with a spell or a property gives `{ nPower, splBonus }` or
/// `{ nPower, ... }` with the property's fields (`FUN_1406769c0`); `nMaxPower` is the largest `requiredPower`.
fn set_info(lua: &Lua, tables: &RuneTables, id: u32) -> mlua::Result<Option<Table>> {
    let Some(set) = tables.item_sets.get(&id) else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("nSetId", id)?;
    t.set("strName", set.name.as_str())?;
    let bonuses = lua.create_table()?;
    let mut max_power = 0;
    for b in set.bonuses.iter().filter_map(|b| tables.set_bonuses.get(b)) {
        if b.spell == 0 && b.property == 0 {
            continue;
        }
        let e = lua.create_table()?;
        e.set("nPower", b.required_power)?;
        if b.spell != 0 {
            e.set("splBonus", LuaSpell(b.spell))?;
        }
        if b.property != 0 {
            property_bonus(tables, &e, b.property, b.offset, b.scalar)?;
        }
        max_power = max_power.max(b.required_power);
        bonuses.raw_push(e)?;
    }
    t.set("arBonuses", bonuses)?;
    t.set("nMaxPower", max_power)?;
    Ok(Some(t))
}

/// `FUN_1406769c0(prop, value, scalar, no diff)`: a property bonus's fields. Properties 0xaf and 0xb0 are
/// percentages (the value times 100), 0xb2 milliseconds shown as seconds (times 0.001, compared inversely), the
/// others plain. `nValue` only when the value is not 0 (0x54 ulps).
fn property_bonus(tables: &RuneTables, e: &Table, property: u32, value: f32, scalar: f32) -> mlua::Result<()> {
    let p = tables.property(property);
    e.set("strName", p.map_or("", |p| p.name.as_str()))?;
    let value = match property {
        0xaf | 0xb0 => {
            e.set("bPercentage", true)?;
            value * 100.0
        }
        0xb2 => {
            e.set("bSeconds", true)?;
            e.set("bInverseCompare", true)?;
            value * 0.001
        }
        _ => {
            e.set("bDefault", true)?;
            value
        }
    };
    e.set("nSortOrder", p.map_or(0, |p| p.tooltip_order))?;
    e.set("eProperty", property)?;
    if !near(value, 0.0) {
        e.set("nValue", value)?;
    }
    e.set("nScalar", scalar)?;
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
    // LAB_14059df50.
    rows.sort_by(|a, b| {
        b.2.set
            .cmp(&a.2.set)
            .then(b.3.power_level.cmp(&a.3.power_level))
            .then(b.3.quality.cmp(&a.3.quality))
            .then(a.3.item_type.cmp(&b.3.item_type))
            .then(b.3.slot_flags.cmp(&a.3.slot_flags))
    });
    for (id, row, _, item) in rows {
        list.raw_push(schematic_entry(lua, &u, id, row, &item)?)?;
    }
    Ok(list)
}

/// `FUN_14059e000(p, t, 0)`: `{ nSchematicId, strName, eItemType, eTier, bIsKnown, bIsOneUse, bIsUniversal,
/// strItemTypeName, tSubRecipes }`, the sub-recipes being the known children whose output exists.
fn schematic_entry(lua: &Lua, u: &Units, id: u32, row: &SchematicRow, item: &crate::item::ItemDef) -> mlua::Result<Table> {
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
        if !known(child) {
            continue;
        }
        let s = lua.create_table()?;
        s.set("nSchematicId", child)?;
        s.set("strName", d.text(out.name_text))?;
        s.set("bIsKnown", true)?;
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
