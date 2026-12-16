//! `HousingLib` (preloaded, `FUN_140737da0`): so far the decor edit mode, control mode, dyes, decor lists and plug
//! items, outside any housing plot.
//!
//! The housing manager at `DAT_140c7dfb0` finds the current plot with `FUN_1405b1510`: its `+0x30`, else the
//! player's residence by world `+0x6490`'s `+0x17e8` / `+0x17ec`, else `+0x28` unless a residence of type 5 is
//! listed. Openstar handles none of the housing messages that fill it, so there is never a plot.
//! - `SetEditMode(bEdit)` (`FUN_140736a50`): when `bEdit` differs from the edit flag at `*DAT_140c659f0`, calls
//!   `FUN_1404b59b0`, which stores it, re-places the plot's decor (with a plot only) and fires
//!   `HousingEditModeChanged` with the new flag (format `"b"`, `DAT_1409ec214`).
//! - `GetControlMode()` (`FUN_140736cb0`): 1 with no plot or a plot whose `+0xc0` is 4, else
//!   `DAT_140c659f0 + 0xd4`.
//! - `SetControlMode(eMode)` (`FUN_140736d30`): with a plot whose `+0xc0` is not 4, stores the mode (a number,
//!   else 0) at `DAT_140c659f8 + 0xd4`; nothing with no plot.
//! - `GetDecorColorOptions()` (`FUN_1407324b0`): a list with one `{ id, strName }` per id in the dye set at
//!   `DAT_140c659f8 + 0xe8` that has a `ColorShift.tbl` row (`strName` from its text id at `+0x10`). The housing
//!   state's constructor (`FUN_1404c89b0`) makes that set empty. **PROVISIONAL**: the message that fills it is not
//!   traced; none of the housing messages are handled, so the list is empty.
//!
//! - 0x010E HousingIdentifiers (`FUN_1403cd6d0`) stores the owned residence id (`world + 0x7508`), fires
//!   `HousingBasicsUpdated`, and `HousingPrivacyUpdated` when the privacy flags' bit 0x1 changes
//!   (`spec/protocol/0x010E-HousingIdentifiers.md`); `IsResidenceOwner()` (`0x140731aa0`) is whether that id is
//!   not 0.
//!
//! - `RefreshUI()` (`FUN_140733330`): see [`Units::refresh_housing_ui`].
//! - `GetPlot(n)` (`FUN_140736270`): the current residence's plot `n`; no value at all without a residence.
//! - `RequestVendorList()` (`FUN_1407363b0`): sends 0x0525 for the current residence (`+0x08` / `+0x10`); none
//!   without one.
//! - `GetResidence()` (`FUN_140736230`): the current residence (`FUN_1405b1510`) as a `Residence` object
//!   (`FUN_1404339c0`, by its id at `+0xbc`); with none it returns no value at all, which is always the case here.
//!
//! - `IsHousingWorld()` (`FUN_140731a20`): whether the current world's `World.tbl` type is 2, 5 or 7 (mask 0xa4);
//!   false with no row.
//!
//! - `IsOnMyResidence()` (`FUN_140731ad0`): whether the current plot's owner (`+0x20`) is the player
//!   (`DAT_140c635f0 + 0x16a0`); false with no plot.
//!
//! - `IsOnMyCommunity()` (`0x140731b30`): whether a listed residence of type 5 belongs to the player's community
//!   (guild type 7); the residence list (`DAT_140c7dfc0`) is never filled here, so false.
//!
//! - `GetDecorColorInfo(id)` (`FUN_140732910`) and `GetDecorColorPrice(id[, bServiceTokens])` (`FUN_140732b20` ->
//!   `FUN_1404b8680`) read `ColorShift.tbl` and `GameFormula` 0x941.
//! - The remodel lists: with no current residence (`FUN_1405b1510(*(DAT_140c659f0 + 0x338))`) the wallpaper, sky,
//!   music and ground lists return no value at all; the roof, entry and door lists are the decor list
//!   (`FUN_140734230`) for hook type 0x3f.
//! - `GetWarplotMaintenanceCost()` (`FUN_140737060`): 0, as no warplot is kept.
//! - `GetPlugItem(id)` (`FUN_140736310` -> `FUN_1406a6c80`): a `HousingPlugItem.tbl` row with its costs, repairs,
//!   prerequisites and warplot info.
//!
//! Not yet: the plots, residences and the other natives; 0x04DF's removal of the own residence.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, Table, Value};

use crate::buff::LuaSpell;
use crate::item::LuaItem;
use crate::module::ApiModule;
use crate::money::Money;
use crate::ui_event::EventArg;
use openstar_wire::AnyMessage;

use crate::unit::{units, ClientRequest, Units};

/// What 0x010E sets: `world + 0x7508` and the flags at `+0x7518`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HousingBasics {
    pub owned_residence_id: u64,
    pub flags: u32,
}

impl Units {
    /// `HousingLib.RefreshUI` (`FUN_140733330`) with no plot. The client first asks the community guild (type 3)
    /// for its plots when the residence manager has one (`DAT_140c7dfe0`), then `FUN_14053adc0(world)` updates the
    /// housing panels from the player's residence (`world + 0x6490` `+0x17e8`) and the panel state (`world +
    /// 0x74f4`, 0 until housing messages set it). With no residence: on a warplot map (`World.tbl` `type` 8, `world +
    /// 0x7258` `+0x14`) it fires `HousingPanelControlOpen(0, residence, false)`; elsewhere `HousingPanelControlClose`
    /// and `WarPartyBattleClose`. Nothing without a controlled unit. PROVISIONAL: the player's residence id at
    /// `+0x17e8` is not kept, so it is 0.
    pub(crate) fn refresh_housing_ui(&self, world_type: Option<u32>) {
        if self.player().is_none() {
            return;
        }
        if world_type == Some(8) {
            self.fire("HousingPanelControlOpen", vec![EventArg::Int(0), EventArg::Int(0), EventArg::Bool(false)]);
        } else {
            self.fire("HousingPanelControlClose", vec![]);
            self.fire("WarPartyBattleClose", vec![]);
        }
    }

    /// Applies 0x010E; returns whether `msg` was it.
    pub(crate) fn apply_housing(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::HousingIdentifiers(m) = msg else { return self.apply_reward_track(msg) };
        let old = self.housing_basics.replace(HousingBasics { owned_residence_id: m.owned_residence_id, flags: m.flags });
        self.fire("HousingBasicsUpdated", vec![]);
        if (old.flags ^ m.flags) & 1 != 0 {
            self.fire("HousingPrivacyUpdated", vec![]);
        }
        true
    }
}

/// A `ColorShift.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColorShiftRow {
    /// `localizedTextId` as text.
    pub name: String,
    /// `previewSwatchIcon`.
    pub preview_swatch: String,
}

/// A `HousingDecorInfo.tbl` row, the columns the decor lists read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecorInfoRow {
    pub id: u32,
    /// `housingDecorTypeId`.
    pub decor_type: u32,
    /// `hookTypeId`.
    pub hook_type: u32,
    /// `localizedTextIdName` as text.
    pub name: String,
    /// `flags`.
    pub flags: u32,
    /// `hookAssetId`.
    pub hook_asset_id: u32,
    /// `cost`.
    pub cost: u32,
    /// `costCurrencyTypeId`.
    pub currency_type: u32,
    /// `prerequisiteIdUnlock`.
    pub prerequisite_unlock: u32,
    /// `spell4IdInteriorBuff`.
    pub interior_buff: u32,
}

/// A `HousingPlugItem.tbl` row, the columns `GetPlugItem` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlugItemRow {
    /// `housingPlotTypeId`.
    pub plot_type: u32,
    /// `localizedTextIdName` as text.
    pub name: String,
    /// `localizedTextIdTooltip` as text.
    pub tooltip: String,
    /// `flags`.
    pub flags: u32,
    /// `screenshotSprite00..04`.
    pub screenshots: [String; 5],
    /// `housingUpkeepTypeEnum`.
    pub upkeep_type: u32,
    /// `housingContributionInfoId00..04`.
    pub contributions: [u32; 5],
    /// `housingContributionInfoIdUpkeepCost00..04`.
    pub upkeep_contributions: [u32; 5],
    /// `prerequisiteId00..02`.
    pub prerequisites: [u32; 3],
    /// `localizedTextIdPrereqTooltip00..02` as text.
    pub prerequisite_tooltips: [String; 3],
}

/// A `HousingContributionInfo.tbl` row, the columns `GetPlugItem` reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContributionInfoRow {
    /// `housingContributionTypeId`.
    pub kind: u32,
    /// `contributionPointRequirement`.
    pub point_requirement: u32,
    /// `item2IdTier00`.
    pub item: u32,
    /// `contributionPointValueTier00`.
    pub point_value: u32,
}

/// A `HousingWarplotPlugInfo.tbl` row, the columns `GetPlugItem` reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WarplotPlugInfoRow {
    /// `housingPlugItemId`.
    pub plug_item: u32,
    /// `maintenanceCost`.
    pub maintenance_cost: u32,
    /// `upgradeCost00..02`.
    pub upgrade_costs: [u32; 3],
    /// `spell4IdAbility00..02` (the native reads only the first three).
    pub abilities: [u32; 3],
}

/// The housing tables the natives read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingTables {
    /// `ColorShift.tbl` by `ID`.
    pub color_shifts: HashMap<u32, ColorShiftRow>,
    /// `HousingDecorInfo.tbl` in row order.
    pub decor: Vec<DecorInfoRow>,
    /// `HousingPlugItem.tbl` by `ID`.
    pub plug_items: HashMap<u32, PlugItemRow>,
    /// `HousingContributionInfo.tbl` by `ID`.
    pub contributions: HashMap<u32, ContributionInfoRow>,
    /// `HousingWarplotPlugInfo.tbl` in row order.
    pub warplot_plugs: Vec<WarplotPlugInfoRow>,
}

impl Units {
    /// Sets `ColorShift.tbl` and the housing decor and plug tables.
    pub fn with_housing_tables(mut self, tables: HousingTables) -> Units {
        self.housing_tables = tables;
        self
    }
}

/// `GameFormula.tbl` row with a decor dye's price (`FUN_1404b8680`).
const DECOR_COLOR_FORMULA: u32 = 0x941;

/// The hook type the roof, entry and door lists use without a residence (`FUN_140734ec0` and the others).
const NO_RESIDENCE_HOOK_TYPE: u32 = 0x3f;

/// `FUN_1400f26a0`: argument `v` as an integer, 0 when it is not a number or a numeric string.
fn int_arg(v: &Value) -> i64 {
    match v {
        Value::Integer(i) => *i,
        Value::Number(n) => *n as i64,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
        _ => 0,
    }
}

/// An optional name filter argument: a string (or a number, as `lua_tostring` gives it); empty means none.
fn filter_arg(v: &Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy().to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// `FUN_1406a9170`: a `hookTypeId` as the `HousingLib.CodeEnumDecorHookType` the decor entry gives.
pub fn decor_hook_type(hook_type: u32) -> u32 {
    match hook_type {
        2 | 15 | 18 | 20 | 25 | 28 | 31 | 34 | 37 | 40 | 43 | 46 | 49 | 52 | 59 | 62 => 2,
        3 => 7,
        4..=9 | 13 | 16 | 19 | 23 | 26 | 29 | 32 | 35 | 38 | 41 | 44 | 47 | 50 | 57 | 60 => 1,
        14 | 17 | 21 | 24 | 27 | 30 | 33 | 36 | 39 | 42 | 45 | 48 | 51 | 58 | 61 => 3,
        22 => 9,
        53 => 6,
        54 => 10,
        _ => 5,
    }
}

/// `FUN_1403ac840(inventory, 2, item)`: the stack counts of the items with that id in the inventory (location 1),
/// each at least 1. **PROVISIONAL**: flag 2 also adds the item's virtual count (item def `+0x1c8`), which is not
/// kept.
fn inventory_count(u: &Units, item: u32) -> u32 {
    let held = u.items().into_iter().filter(|i| i.location == crate::item::INVENTORY_LOCATION && i.item_id == item);
    held.map(|i| i.stack_count.max(1)).sum()
}

/// The prerequisite check on the player. **PROVISIONAL**: with no player, or a condition `crate::prerequisite`
/// does not build, it fails.
fn player_meets(u: &Units, prerequisite: u32) -> bool {
    u.player().is_some_and(|p| u.check_prerequisite(p, prerequisite) == Some(true))
}

/// `FUN_140734230(L, hookType, tbl)`: the `HousingDecorInfo.tbl` rows, in table order, whose name contains
/// `filter` (case-sensitive; empty is no filter), without flag 1, without flag 8 (kept only with a residence whose
/// `+0x30` is not 5; there is never one here), of hook type `hook_type` (0 keeps all), each built by
/// [`decor_entry`] (which skips a row whose unlock prerequisite fails).
fn decor_list(lua: &Lua, hook_type: u32, filter: &str) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let rows = u.housing_tables.decor.iter().filter(|r| {
        (filter.is_empty() || r.name.contains(filter))
            && r.flags & 1 == 0
            && r.flags & 8 == 0
            && (hook_type == 0 || r.hook_type == hook_type)
    });
    for row in rows {
        if let Some(e) = decor_entry(lua, &u, row)? {
            list.push(e)?;
        }
    }
    Ok(list)
}

/// `FUN_1406ad5f0(L, row, list)`: a decor entry, or `None` when the row's `prerequisiteIdUnlock` is set and the
/// player fails it. Not on a warplot (`DAT_140c7dfe0`, never set here), so `eCurrencyType` is the row's currency
/// and `eGroupCurrencyType` 0; on one they would be 15 and 1.
fn decor_entry(lua: &Lua, u: &Units, row: &DecorInfoRow) -> mlua::Result<Option<Table>> {
    if row.prerequisite_unlock != 0 && !player_meets(u, row.prerequisite_unlock) {
        return Ok(None);
    }
    let t = lua.create_table()?;
    t.set("nId", row.id)?;
    t.set("nCost", row.cost)?;
    t.set("eCurrencyType", row.currency_type)?;
    t.set("eGroupCurrencyType", 0)?;
    t.set("nHookAssetId", row.hook_asset_id)?;
    t.set("nFlags", row.flags)?;
    t.set("strName", row.name.as_str())?;
    t.set("eHookType", decor_hook_type(row.hook_type))?;
    t.set("eDecorType", row.decor_type)?;
    // FUN_1403acd90 + FUN_1403d3470: a `Game.Spell` when the spell exists.
    if u.spells.get(row.interior_buff).is_some() {
        t.set("splBuff", LuaSpell(row.interior_buff))?;
    }
    Ok(Some(t))
}

/// `FUN_1406a6c80(L, row, nil, 1)` for `GetPlugItem`: with the 4th argument 1 the hidden check (`flags & 2`) and
/// the unlock-prerequisite upsell are skipped, so `kUpsellLink` is 0.
fn plug_item(lua: &Lua, u: &Units, id: u32, row: &PlugItemRow) -> mlua::Result<Table> {
    let tables = &u.housing_tables;
    let t = lua.create_table()?;
    t.set("nId", id)?;
    t.set("nCost", 0)?;
    t.set("eType", row.plot_type)?;
    t.set("strName", row.name.as_str())?;
    t.set("strTooltip", row.tooltip.as_str())?;
    t.set("kUpsellLink", 0)?;
    // FUN_1406a8160: the first `HousingWarplotPlugInfo` row for this plug.
    if let Some(w) = tables.warplot_plugs.iter().find(|w| w.plug_item == id) {
        let info = lua.create_table()?;
        info.set("nMaintenanceCost", w.maintenance_cost)?;
        info.set("tUpgradeCost", lua.create_sequence_from(w.upgrade_costs)?)?;
        info.set("tSpell4IdAbility", lua.create_sequence_from(w.abilities)?)?;
        t.set("tWarplotPlugInfo", info)?;
    }
    let shots = lua.create_table()?;
    for s in row.screenshots.iter().filter(|s| !s.is_empty()) {
        let e = lua.create_table()?;
        e.set("strSprite", s.as_str())?;
        shots.push(e)?;
    }
    t.set("tScreenshots", shots)?;
    let flags = lua.create_table()?;
    flags.set("bIsUnique", row.flags & 4 != 0)?;
    flags.set("bIsUniqueHarvest", row.flags & 8 != 0)?;
    flags.set("bIsUniqueGarden", row.flags & 0x20 != 0)?;
    flags.set("bIsRotatable", row.flags & 0x10 != 0)?;
    t.set("tFlags", flags)?;

    let items = crate::item::data(lua);
    let mut cost_met = true;
    let costs = lua.create_table()?;
    for c in row.contributions.iter().filter_map(|id| tables.contributions.get(id)) {
        let mut cost = c.point_requirement;
        if row.upkeep_type == 5 && c.point_value != 0 {
            cost /= c.point_value;
        }
        let e = lua.create_table()?;
        e.set("eType", c.kind)?;
        e.set("strName", row.name.as_str())?;
        e.set("nRequiredCost", cost)?;
        match c.kind {
            2 => {
                // An item that does not exist leaves the entry out.
                if !items.items.contains_key(&c.item) {
                    continue;
                }
                let count = inventory_count(u, c.item);
                e.set("itemCostReq", LuaItem::Data(c.item))?;
                e.set("nAvailableCount", count)?;
                cost_met &= count >= cost;
            }
            // Credits (`world + 0x15f8`).
            1 => cost_met &= u.wallet().currency(1) >= u64::from(cost),
            // `world + 0x1600`: currency type 2.
            3 => cost_met &= u.wallet().currency(2) >= u64::from(cost),
            // **PROVISIONAL**: a war party's (guild type 3) `+0x1f8` is not kept, so this never fails.
            _ => {}
        }
        costs.push(e)?;
    }
    t.set("tCostRequirements", costs)?;

    let repairs = lua.create_table()?;
    let ids = if row.upkeep_type.wrapping_sub(4) < 2 { &row.contributions } else { &row.upkeep_contributions };
    for c in ids.iter().filter_map(|id| tables.contributions.get(id)) {
        let e = lua.create_table()?;
        e.set("eType", c.kind)?;
        e.set("strName", row.name.as_str())?;
        // **PROVISIONAL**: the repair cost's source is not traced past `contributionPointRequirement`.
        e.set("nRequiredCost", c.point_requirement)?;
        if c.kind == 2 {
            if !items.items.contains_key(&c.item) {
                continue;
            }
            e.set("itemRepairReq", LuaItem::Data(c.item))?;
            e.set("nAvailableCount", inventory_count(u, c.item))?;
        }
        repairs.push(e)?;
    }
    t.set("tRepairRequirements", repairs)?;

    let prerequisites = lua.create_table()?;
    for (&p, tooltip) in row.prerequisites.iter().zip(&row.prerequisite_tooltips) {
        if p == 0 || !u.prerequisites.contains_key(&p) {
            continue;
        }
        let met = player_meets(u, p);
        cost_met &= met;
        let e = lua.create_table()?;
        e.set("bPrerequisiteMet", met)?;
        e.set("strTooltip", tooltip.as_str())?;
        prerequisites.push(e)?;
    }
    t.set("tPrerequisites", prerequisites)?;
    t.set("bAreCostRequirementsMet", cost_met)?;
    // **PROVISIONAL**: the source of this flag is not traced; true.
    t.set("bAreRepairRequirementsMet", true)?;
    Ok(t)
}

/// Adds the decor dye, remodel list, warplot and plug natives.
fn add_decor_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140732910: `{ id, strName, strPreviewSwatch }` for a `ColorShift.tbl` row, else no value at all.
    t.set(
        "GetDecorColorInfo",
        lua.create_function(|lua, v: Value| {
            let id = int_arg(&v) as u32;
            let Some(u) = units(lua) else { return Ok(mlua::MultiValue::new()) };
            let Some(row) = u.housing_tables.color_shifts.get(&id) else { return Ok(mlua::MultiValue::new()) };
            let t = lua.create_table()?;
            t.set("id", id)?;
            t.set("strName", row.name.as_str())?;
            t.set("strPreviewSwatch", row.preview_swatch.as_str())?;
            mlua::IntoLuaMulti::into_lua_multi(t, lua)
        })?,
    )?;
    // FUN_140732b20 -> FUN_1404b8680: `{ monPrice1 }`, credits from `GameFormula` 0x941 `dataint0` (10000 without
    // the row), or with a true argument 2 Service Tokens (money type 15, account currency 9) from `dataint01` (1
    // without the row). `monPrice2` is never filled. An unknown dye raises an argument error on argument 1.
    t.set(
        "GetDecorColorPrice",
        lua.create_function(|lua, (v, tokens): (Value, Value)| {
            let id = int_arg(&v) as u32;
            let u = units(lua).filter(|u| u.housing_tables.color_shifts.contains_key(&id));
            let Some(u) = u else {
                return Err(mlua::Error::runtime("bad argument #1 to 'GetDecorColorPrice' (Not a valid color shift)"));
            };
            let tokens = !matches!(tokens, Value::Nil | Value::Boolean(false));
            let f = u.formulas();
            let price = if tokens {
                Money::account(SERVICE_TOKENS, i64::from(f.int(DECOR_COLOR_FORMULA, 1, 1)))
            } else {
                Money::credits(i64::from(f.int(DECOR_COLOR_FORMULA, 0, 10000)))
            };
            let t = lua.create_table()?;
            t.set("monPrice1", price)?;
            Ok(t)
        })?,
    )?;
    // The current residence (`FUN_1405b1510(*(DAT_140c659f0 + 0x338))`) is never set, so these return no value at
    // all: `GetRemodelWallpaperInteriorList` (FUN_1407350c0), `GetRemodelSkyExteriorList` (FUN_1407352d0),
    // `GetRemodelMusicExteriorList` (FUN_140735460) and `GetRemodelGroundList` (FUN_1407356f0) through
    // FUN_140734670, and `GetRemodelWallpaperExteriorList` (0x1407352c0 -> FUN_140734a10).
    for name in [
        "GetRemodelWallpaperInteriorList",
        "GetRemodelWallpaperExteriorList",
        "GetRemodelSkyExteriorList",
        "GetRemodelMusicExteriorList",
        "GetRemodelGroundList",
    ] {
        t.set(name, lua.create_function(|_, _: mlua::MultiValue| Ok(()))?)?;
    }
    // FUN_140734ec0 / FUN_140734fc0 / FUN_1407355f0: the decor list (FUN_140734230) for the residence's hook type,
    // 0x3f without a residence, with argument 1 as the name filter.
    for name in ["GetRemodelRoofList", "GetRemodelEntryList", "GetRemodelDoorList"] {
        t.set(
            name,
            lua.create_function(|lua, filter: Value| decor_list(lua, NO_RESIDENCE_HOOK_TYPE, &filter_arg(&filter)))?,
        )?;
    }
    // FUN_140737060: the sum of `HousingWarplotPlugInfo.maintenanceCost` over the current warplot's plugs
    // (`DAT_140c7dfe0`). No warplot is kept (not built), so 0.
    t.set("GetWarplotMaintenanceCost", lua.create_function(|_, ()| Ok(0))?)?;
    // FUN_140736310: the `HousingPlugItem.tbl` row (FUN_140206c60) as FUN_1406a6c80 builds it, else no value.
    t.set(
        "GetPlugItem",
        lua.create_function(|lua, v: Value| {
            let id = int_arg(&v) as u32;
            let Some(u) = units(lua) else { return Ok(mlua::MultiValue::new()) };
            let Some(row) = u.housing_tables.plug_items.get(&id) else { return Ok(mlua::MultiValue::new()) };
            mlua::IntoLuaMulti::into_lua_multi(plug_item(lua, &u, id, row)?, lua)
        })?,
    )?;
    Ok(())
}

/// `HousingLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct HousingLib;

/// `GameFormula.tbl` row with a community's rename cost (`FUN_1407379f0`).
const COMMUNITY_RENAME_FORMULA: u32 = 0x95b;

/// Account currency 9, Service Tokens.
const SERVICE_TOKENS: i32 = 9;

/// The first community (`GuildType` 7) in the guild list (`FUN_140731c90`'s search): its id and flags.
fn community(lua: &Lua) -> Option<(u64, u32)> {
    let u = units(lua)?;
    let g = u.guilds();
    g.list().iter().find(|g| g.kind == 7).map(|g| (g.id, g.flags))
}

impl ApiModule for HousingLib {
    fn name(&self) -> &'static str {
        "HousingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `*DAT_140c659f0`: 0 at start.
        let edit = Rc::new(Cell::new(false));
        let e = Rc::clone(&edit);
        t.set(
            "SetEditMode",
            lua.create_function(move |lua, v: Value| {
                // Lua truthiness of argument 1.
                let on = !matches!(v, Value::Nil | Value::Boolean(false));
                if on != e.get() {
                    // FUN_1404b59b0, with no plot to re-place.
                    e.set(on);
                    if let Some(u) = units(lua) {
                        u.fire("HousingEditModeChanged", vec![EventArg::Bool(on)]);
                    }
                }
                Ok(())
            })?,
        )?;
        t.set(
            "IsResidenceOwner",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.housing_basics.get().owned_residence_id != 0)))?,
        )?;
        // 0x140731c90: whether the guild list (`DAT_140c7de18`) has a community (type 7).
        t.set("HasCommunity", lua.create_function(|lua, ()| Ok(community(lua).is_some()))?)?;
        // FUN_140737680: the community's privacy, `Private` (3) when its flag 0x10 (`guild + 0x14`) is set, else
        // `Public` (0). **PROVISIONAL**: without a community the native is not traced; nil is given.
        t.set(
            "GetCommunityPrivacyLevel",
            lua.create_function(|lua, ()| Ok(community(lua).map(|(_, flags)| if flags & 0x10 != 0 { 3 } else { 0 })))?,
        )?;
        // FUN_1407379f0: with a community, `{ monCreditCost, monServiceTokenCost }` from `GameFormula` 0x95b
        // (`dataint0` credits, `dataint01` Service Tokens: money type 15, account currency 9; 0 without the row);
        // nil without one.
        t.set(
            "GetCommunityRenameCosts",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|_| community(lua).is_some()) else { return Ok(Value::Nil) };
                let t = lua.create_table()?;
                t.set("monCreditCost", Money::credits(i64::from(u.formulas().int(COMMUNITY_RENAME_FORMULA, 0, 0))))?;
                t.set(
                    "monServiceTokenCost",
                    Money::account(SERVICE_TOKENS, i64::from(u.formulas().int(COMMUNITY_RENAME_FORMULA, 1, 0))),
                )?;
                Ok(Value::Table(t))
            })?,
        )?;
        // FUN_1407367d0 / FUN_140736890: 0x0531 with only the character / community name set; an empty name fires
        // `HousingResult("", 3)` / `HousingResult("", 62)` (format `Si`) instead.
        for (name, result, by_character) in [("RequestVisitPlayer", 3, true), ("RequestVisitCommunityByName", 62, false)]
        {
            t.set(
                name,
                lua.create_function(move |lua, v: Value| {
                    let Some(u) = units(lua) else { return Ok(()) };
                    let text = match &v {
                        Value::String(s) => s.to_string_lossy().to_string(),
                        Value::Integer(i) => i.to_string(),
                        Value::Number(n) => n.to_string(),
                        _ => String::new(),
                    };
                    if text.is_empty() {
                        u.fire("HousingResult", vec![EventArg::Str(String::new()), EventArg::Int(result)]);
                        return Ok(());
                    }
                    let mut m = openstar_wire::VisitHousingResidence::default();
                    if by_character {
                        m.character_name = text.as_str().into();
                    } else {
                        m.community_name = text.as_str().into();
                    }
                    u.push_request(ClientRequest::VisitHousingResidence(m));
                    Ok(())
                })?,
            )?;
        }
        // No plot: 1 (`DecorControlMode.Local`).
        t.set("GetControlMode", lua.create_function(|_, ()| Ok(1))?)?;
        // FUN_140736d30: with a plot whose `+0xc0` is not 4, stores argument 1 (a number, else 0) at
        // `DAT_140c659f8 + 0xd4` and passes it to the placement control; nothing with no plot. No error either way.
        t.set("SetControlMode", lua.create_function(|_, _: mlua::MultiValue| Ok(()))?)?;
        // The dye set is empty (see the module notes).
        t.set("GetDecorColorOptions", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_140736230: the current residence (`FUN_1405b1510`, its id at `+0xbc`) as a `Residence` object, else no
        // value at all. There is never a plot, so it returns nothing.
        t.set("GetResidence", lua.create_function(|_, ()| Ok(mlua::MultiValue::new()))?)?;
        // FUN_1407363b0: with a current residence, sends 0x0525 with its `+0x08` / `+0x10`; there is never one here.
        t.set("RequestVendorList", lua.create_function(|_, ()| Ok(()))?)?;
        // FUN_140736270: the current residence's plot `n` (1-based, `+0xe8`, `0xc0` bytes each, count `+0x110`) as
        // a plot object (`FUN_1406a5110`), else no value at all with no residence.
        t.set("GetPlot", lua.create_function(|_, _: mlua::MultiValue| Ok(()))?)?;
        // FUN_140731a20: the current world's `World.tbl` row (`FUN_14024acc0`); false without one, else whether its
        // type is at most 7 and in the mask 0xa4 (types 2, 5 and 7).
        t.set(
            "IsHousingWorld",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(false) };
                let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
                Ok(u.map_zones().world_type(world).is_some_and(|t| t <= 7 && (0xa4u32 >> t) & 1 != 0))
            })?,
        )?;
        // FUN_140731ad0: whether the current plot (`FUN_1405b1510`)'s owner at `+0x20` is the player's id at
        // `DAT_140c635f0 + 0x16a0`; false with no plot, which is always the case here.
        t.set("IsOnMyResidence", lua.create_function(|_, ()| Ok(false))?)?;
        // 0x140731b30: with a community among the guilds (`DAT_140c7de18`, type 7 at `+0x10`), whether a listed
        // residence (`DAT_140c7dfc0`..`DAT_140c7dfc8`) of type 5 (`+0x30`) belongs to it (`+0x28` against the
        // community's id); false otherwise. No residences are ever listed here, so false.
        t.set("IsOnMyCommunity", lua.create_function(|_, ()| Ok(false))?)?;
        t.set(
            "RefreshUI",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
                    u.refresh_housing_ui(u.map_zones().world_type(world));
                }
                Ok(())
            })?,
        )?;
        add_decor_natives(lua, &t)?;
        crate::catalog::set_library_constants(lua, &t, "HousingLib")?;
        Ok(t)
    }
}
