//! `CraftingLib` (preloaded): so far the universal Master Craftsman schematics the player owns.
//!
//! The static tradeskill database (`DAT_140c65b90`, built by `FUN_1405bcf90`) keeps at `+0xB0` the
//! `TradeskillSchematic2.tbl` rows with `flags & 0x04` (one-use) by their `item2IdMaterial00`, when that is not 0.
//! The loader leaves out any schematic whose `item2IdOutput` or `item2IdOutputCrit` costs a currency other than
//! Credits from a vendor (`Item2.tbl` `currencyAmount0 != 0 && currencyTypeId0 != 1`, or the same for `..1`;
//! `spec/rules/tradeskills.md` §1.1).
//!
//! - `GetUniversalSchematicsOwned()` (`FUN_140598d90`): a list of the `Game.ItemData` of every item in the
//!   inventory, the bank and the shared realm bank (world `+0xb8`, `+0xd0`, `+0xe8`, `FUN_1403d6710`, in that
//!   order) whose item id keys a schematic list there holding a schematic of `tier` 0 (`+0x1c`): the universal
//!   schematics.
//! - `IsAtCraftingStation()` / `IsAtEngravingStation()` (`FUN_14059b270` / `FUN_14059b2b0`): whether the game's
//!   station map (game `+0x66c8`, `std::map<int, int>`, created empty by `FUN_1403e1400`) holds a non-zero value
//!   for key 0x2c / 0x4f (`FUN_1405a4850`). Its only writer, `FUN_1404824c0`, is called from a unit's frame update
//!   (`FUN_14045a640`) for the five station components a unit may carry (flag bytes at `+0x2574`, `+0x318c`,
//!   `+0x2f4c`, `+0x30fc`, `+0x2bec`, each with a range at `+0xc` past it, 5 when not positive) once the player is
//!   in range (`FUN_1403ad690`). **PROVISIONAL**: no unit in the store carries those components yet, so the map
//!   stays empty and both are false.
//!
//! The professions and the tradeskill database are in [`crate::tradeskill`]. Built on them:
//! - `GetKnownTradeskills()` (`FUN_1405926f0`): `{ eId, strName }` per profession with a static entry, in the
//!   profession list's order.
//! - `GetTradeskillInfo(id)` (`FUN_140592910`): nil without a static entry; the entry's texts, flags, max tier and
//!   XP tiers, the profession's XP and tier, the relearn cost and cooldown and the talent tiers.
//! - `GetTradeskillTierXp(id, tier)` (`FUN_140593cb0`), `GetRelearnCost(id)` (`FUN_140593f30`),
//!   `GetRelearnCooldown()` (`FUN_140593ec0`).
//! - `LearnTradeskill(idLearn, idDrop)` (`FUN_140593db0`): sends 0x0857 unless that profession is active.
//! - `GetSchematicInfo(id)` (`FUN_140599010`) with the coordinate block (`FUN_14059e9a0`).
//! - `GetCurrentCraft()` (`FUN_14059b2f0`) with the coordinate block (`FUN_1405a0050`).
//! - `CraftItem(id, itemCatalyst, nCount)` (`FUN_14059bb20` -> `FUN_1405a1970`): the checks of
//!   `spec/rules/tradeskills.md` §5.1; the station check always fails here (see `at_station`), so it sends nothing.
//!
//! **PROVISIONAL / not built:** `GetSchematicInfo`'s runecrafting (`FUN_14059ff20`) and circuit board
//! (`FUN_14059f9c0`: `arStats`, `monMaxCraftingCost`) blocks and `achTier`; `GetCurrentCraft`'s runecrafting cost
//! and circuit board blocks (nil there); the talent bonuses (none); the other natives.

use std::collections::BTreeSet;

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::TradeskillLearn;

use crate::achievement::Achievement;
use crate::item::{LuaItem, INVENTORY_LOCATION};
use crate::module::ApiModule;
use crate::money::Money;
use crate::tradeskill::{
    Profession, TradeskillDef, SCHEMATIC_AUTO_CRAFT, SCHEMATIC_AUTO_LEARN, SCHEMATIC_DISCOVERABLE, SCHEMATIC_ONE_USE,
};
use crate::unit::{units, ClientRequest, Units};

/// Location 2, the character bank (world `+0xd0`, `spec/protocol/_BANK.md` §3.1).
const BANK_LOCATION: u16 = 2;

/// Location 10, the shared realm bank (world `+0xe8`).
const REALM_BANK_LOCATION: u16 = 10;

/// What `CraftingLib` reads of the static tradeskill database.
#[derive(Debug, Clone, Default)]
pub struct CraftingTables {
    /// The `item2IdMaterial00` of the one-use schematics (`+0xB0`) with a `tier` 0 schematic among them.
    pub universal_materials: BTreeSet<u32>,
    /// The tradeskills, schematics and talents.
    pub tradeskill: crate::tradeskill::TradeskillTables,
}

impl Units {
    /// Sets the tradeskill data `CraftingLib` reads.
    pub fn with_crafting_tables(mut self, tables: CraftingTables) -> Units {
        self.crafting_tables = tables;
        self
    }
}

/// `CraftingLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CraftingLib;

impl ApiModule for CraftingLib {
    fn name(&self) -> &'static str {
        "CraftingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CraftingLib")?;
        t.set(
            "GetUniversalSchematicsOwned",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                let items = u.items();
                for location in [INVENTORY_LOCATION, BANK_LOCATION, REALM_BANK_LOCATION] {
                    for i in items.iter().filter(|i| i.location == location) {
                        if u.crafting_tables.universal_materials.contains(&i.item_id) {
                            list.raw_push(LuaItem::Instance(i.guid))?;
                        }
                    }
                }
                Ok(list)
            })?,
        )?;
        t.set("GetKnownTradeskills", lua.create_function(|lua, ()| known_tradeskills(lua))?)?;
        t.set("GetTradeskillInfo", lua.create_function(|lua, id: Value| tradeskill_info(lua, to_u32(&id)))?)?;
        t.set(
            "GetTradeskillTierXp",
            lua.create_function(|lua, (id, tier): (Value, Value)| {
                // FUN_140593cb0: FUN_1405a48c0 of the static entry, 0 without one.
                let Some(u) = units(lua) else { return Ok(0) };
                Ok(u.tradeskill_tables().tradeskills.get(&to_u32(&id)).map_or(0, |d| d.tier_xp(to_u32(&tier))))
            })?,
        )?;
        t.set(
            "GetRelearnCooldown",
            lua.create_function(|lua, _: MultiValue| {
                // FUN_140593ec0: the time left in days while the cooldown runs.
                let Some(u) = units(lua) else { return Ok(0.0) };
                let end = u.professions.borrow().relearn_end;
                Ok(end.map_or(0.0, |end| f64::from(end.wrapping_sub(u.clock()) as i32).max(0.0) * 1.157_407_4e-8))
            })?,
        )?;
        t.set(
            "GetRelearnCost",
            lua.create_function(|lua, id: Value| {
                // FUN_140593f30: the current tier's relearnCost for an inactive profession, else 0.
                let id = to_u32(&id);
                let amount = units(lua).map_or(0, |u| {
                    let p = u.profession(id);
                    let d = u.tradeskill_tables().tradeskills.get(&id);
                    match (p, d) {
                        (Some(p), Some(d)) if !p.active => d.tier(p.tier).map_or(0, |t| t.relearn_cost),
                        _ => 0,
                    }
                });
                Ok(Money::credits(amount as i64))
            })?,
        )?;
        t.set(
            "LearnTradeskill",
            lua.create_function(|lua, (learn, drop): (Value, Value)| {
                // FUN_140593db0: nothing when that profession is already active, else 0x0857.
                let Some(u) = units(lua) else { return Ok(()) };
                let learn = to_u32(&learn);
                if u.profession(learn).is_some_and(|p| p.active) {
                    return Ok(());
                }
                u.push_request(ClientRequest::TradeskillLearn(TradeskillLearn {
                    learn_tradeskill_id: learn,
                    drop_tradeskill_id: to_u32(&drop),
                }));
                Ok(())
            })?,
        )?;
        t.set("GetSchematicInfo", lua.create_function(|lua, id: Value| schematic_info(lua, to_u32(&id)))?)?;
        t.set("GetCurrentCraft", lua.create_function(|lua, _: MultiValue| current_craft(lua))?)?;
        t.set(
            "CraftItem",
            lua.create_function(|lua, args: MultiValue| {
                let id = args.front().map_or(0, to_u32);
                let count = args.get(2).map_or(1, to_u32).max(1);
                Ok(craft_item(lua, id, count))
            })?,
        )?;
        // FUN_14059b270 / FUN_14059b2b0: the station map's entries for 0x2c and 0x4f; it is never filled here.
        t.set("IsAtCraftingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_CRAFTING)))?)?;
        t.set("IsAtEngravingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_ENGRAVING)))?)?;
        Ok(t)
    }
}

/// The station map's key for a crafting station (`FUN_14059b270`, `FUN_1403a0d80`).
const STATION_CRAFTING: i32 = 0x2c;
/// The station map's key for an engraving (runecrafting) station (`FUN_14059b2b0`).
const STATION_ENGRAVING: i32 = 0x4f;
/// The station map's key for a Master Craftsman station (`FUN_1405a1970`, universal schematics).
const STATION_MASTER_CRAFTSMAN: i32 = 0x57;

/// `FUN_1405a4850`: whether the station map holds a non-zero value for `key`. **PROVISIONAL**: the units' station
/// components that fill it are not modelled, so it holds nothing.
pub(crate) fn at_station(_key: i32) -> bool {
    false
}

/// A Lua number argument as the client reads it (`lua_tointeger`): 0 for anything else.
fn to_u32(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

/// An item's name (`Item2.tbl` `localizedTextIdName`), "" when the item data lacks it.
fn item_name(lua: &Lua, item: u32) -> String {
    let d = crate::item::data(lua);
    d.items.get(&item).map_or_else(String::new, |i| d.text(i.name_text).to_string())
}

fn item_exists(lua: &Lua, item: u32) -> bool {
    crate::item::data(lua).items.contains_key(&item)
}

/// `FUN_1405926f0`: `{ eId, strName }` for each profession whose tradeskill has a static entry.
fn known_tradeskills(lua: &Lua) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let tables = u.tradeskill_tables();
    for p in &u.professions.borrow().list {
        let Some(d) = tables.tradeskills.get(&p.tradeskill) else { continue };
        let e = lua.create_table()?;
        e.set("eId", p.tradeskill)?;
        e.set("strName", d.name.as_str())?;
        list.raw_push(e)?;
    }
    Ok(list)
}

/// `FUN_140592910`: `CraftingLib.GetTradeskillInfo(id)`.
fn tradeskill_info(lua: &Lua, id: u32) -> mlua::Result<Option<Table>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let Some(d) = u.tradeskill_tables().tradeskills.get(&id) else { return Ok(None) };
    let prof = u.profession(id);
    let t = lua.create_table()?;
    t.set("strName", d.name.as_str())?;
    t.set("strDescription", d.description.as_str())?;
    t.set("nXpMax", d.tiers.last().map_or(0, |r| r.required_xp))?;
    t.set("nTierMax", d.tiers.len())?;
    t.set("bIsHobby", d.flags & 1 != 0)?;
    t.set("bIsAutoLearn", d.flags & 0x10 != 0)?;
    t.set("bIsHarvesting", d.flags & 2 != 0)?;
    t.set("bIsCircuitBoardCrafting", d.flags & 4 != 0)?;
    t.set("bIsCoordinateCrafting", d.flags & 8 != 0)?;
    t.set("tXpTiers", lua.create_sequence_from(d.tiers.iter().map(|r| r.required_xp))?)?;
    t.set("tAxisNames", lua.create_sequence_from(d.axis_names.iter().map(String::as_str))?)?;
    match &prof {
        Some(p) => {
            t.set("bIsActive", p.active)?;
            t.set("nXp", p.xp)?;
            t.set("eTier", p.tier)?;
            t.set("nXpForTier", d.tier_xp(p.tier))?;
            t.set("nXpForNextTier", d.tier_xp(p.tier + 1))?;
            t.set("nTalentPoints", p.talent_points)?;
        }
        None => {
            t.set("bIsActive", false)?;
            for k in ["nXp", "eTier", "nXpForTier", "nXpForNextTier", "nTalentPoints"] {
                t.set(k, 0)?;
            }
        }
    }
    let cost = prof.as_ref().and_then(|p| d.tier(p.tier)).map_or(0, |r| r.relearn_cost);
    t.set("monRelearnCost", Money::credits(cost as i64))?;
    t.set("nRelearnCooldownDays", u.relearn_cooldown_days(id))?;
    t.set("tTalentTiers", talent_tiers(lua, &u, d, prof.as_ref())?)?;
    Ok(Some(t))
}

/// `tTalentTiers`: per talent tier of the entry, `{ nId, nPointsNeeded, [1..] = { nId, bIsActive } }` for each of
/// its bonuses `TradeskillBonus.tbl` has. A bonus is active when the profession is and its pick of index `i` (the
/// bonus's place in the tier, as the client indexes it) is that bonus.
fn talent_tiers(lua: &Lua, u: &Units, d: &TradeskillDef, prof: Option<&Profession>) -> mlua::Result<Table> {
    let tables = u.tradeskill_tables();
    let list = lua.create_table()?;
    for id in &d.talent_tiers {
        let Some(row) = tables.talent_tiers.get(id) else { continue };
        let tier = lua.create_table()?;
        tier.set("nId", *id)?;
        tier.set("nPointsNeeded", row.points_to_unlock)?;
        for (i, &bonus) in row.bonuses.iter().enumerate() {
            if bonus == 0 || !tables.bonuses.contains(&bonus) {
                continue;
            }
            let b = lua.create_table()?;
            b.set("nId", bonus)?;
            b.set("bIsActive", prof.is_some_and(|p| p.active && p.talent_ids[i] == bonus))?;
            tier.raw_push(b)?;
        }
        list.raw_push(tier)?;
    }
    Ok(list)
}

/// The tradeskill with the runecrafting flows (`FUN_140599010`, `FUN_14059b2f0`).
const TRADESKILL_RUNECRAFTING: u32 = 22;
/// `Tradeskill.flags` bit 2: circuit board crafting.
const TRADESKILL_CIRCUIT: u32 = 4;
/// `Tradeskill.flags` bit 3: coordinate crafting.
const TRADESKILL_COORDINATE: u32 = 8;

/// `FUN_140599010`: `CraftingLib.GetSchematicInfo(id)`.
fn schematic_info(lua: &Lua, id: u32) -> mlua::Result<Option<Table>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&id).copied() else { return Ok(None) };
    if !item_exists(lua, row.output) {
        return Ok(None);
    }
    let prof = u.profession(row.tradeskill);
    let def = tables.tradeskills.get(&row.tradeskill);
    let known = prof.as_ref().is_some_and(|p| p.known.contains(&id));
    let t = lua.create_table()?;
    t.set("nSchematicId", id)?;
    t.set("eTradeskillId", row.tradeskill)?;
    t.set("eTier", row.tier)?;
    t.set("strName", item_name(lua, row.output))?;
    t.set("nParentSchematicId", row.parent)?;
    t.set("itemOutput", LuaItem::Data(row.output))?;
    if let Some(&ach) = tables.achievement_rewards.get(&id) {
        if u.achievements.borrow().rows.contains_key(&ach) {
            t.set("achSource", Achievement(ach))?;
        }
    }
    // The XP of the profession's current tier, while it is active.
    let tier = prof.as_ref().filter(|p| p.active).and_then(|p| def.and_then(|d| d.tier(p.tier)));
    t.set("nCraftXp", tier.map_or(0, |r| r.craft_xp))?;
    t.set("nFailXp", tier.map_or(0, |r| r.fail_xp))?;
    t.set("nLearnXp", tier.map_or(0, |r| r.learn_xp))?;
    t.set("bIsKnown", known)?;
    t.set("bIsOneUse", row.flags & SCHEMATIC_ONE_USE != 0)?;
    t.set("bIsAutoCraft", row.flags & SCHEMATIC_AUTO_CRAFT != 0)?;
    t.set("bIsAutoLearn", row.flags & SCHEMATIC_AUTO_LEARN != 0)?;
    t.set("bIsUniversal", row.tier == 0 && row.flags & SCHEMATIC_ONE_USE != 0)?;
    if row.tradeskill != TRADESKILL_RUNECRAFTING {
        if let Some(d) = def.filter(|d| d.flags & TRADESKILL_COORDINATE != 0) {
            coordinate_info(lua, &u, &t, id, &row, d, prof.as_ref())?;
        }
    }
    let root = if row.parent != 0 { row.parent } else { id };
    let at_once = craft_at_once_max(&u, prof.as_ref(), root);
    if at_once > 1 {
        t.set("nCraftAtOnceMax", at_once)?;
    }
    let materials = lua.create_table()?;
    for (&item, &cost) in row.materials.iter().zip(&row.costs) {
        if item == 0 || cost == 0 || !item_exists(lua, item) {
            continue;
        }
        let m = lua.create_table()?;
        m.set("nNeeded", cost)?;
        m.set("nOwned", u.crafting_material_count(item))?;
        m.set("itemMaterial", LuaItem::Data(item))?;
        materials.raw_push(m)?;
    }
    t.set("arMaterials", materials)?;
    t.set("nCreateCount", row.output_count)?;
    Ok(Some(t))
}

/// `FUN_1405e47c0(profession, root)`. **PROVISIONAL**: `GameFormula` 1091's `dataint0` (10 without the row) once
/// every child of the root schematic is known, else 1.
fn craft_at_once_max(u: &Units, prof: Option<&Profession>, root: u32) -> u32 {
    let Some(p) = prof else { return 1 };
    let children = u.tradeskill_tables().children.get(&root);
    let all_known = children.is_some_and(|c| !c.is_empty() && c.iter().all(|id| p.known.contains(id)));
    if all_known {
        u.formulas().int(1091, 0, 10)
    } else {
        1
    }
}

/// `FUN_14059e9a0`: a coordinate schematic's radius, bonuses, vector, additive count and sub-recipes.
fn coordinate_info(
    lua: &Lua,
    u: &Units,
    t: &Table,
    id: u32,
    row: &crate::tradeskill::SchematicRow,
    def: &TradeskillDef,
    prof: Option<&Profession>,
) -> mlua::Result<()> {
    let craft = u.current_craft();
    t.set("fRadius", row.radius * craft.radius_multiplier)?;
    // GameFormula 1281's float by the signature tier: entitlement 22, else 21, else none.
    let tier = if u.entitlement_count(22) != 0 {
        2
    } else {
        usize::from(u.entitlement_count(21) != 0)
    };
    t.set("fBonusSignatureRadius", u.formulas().row(1281).map_or(0.0, |r| r.floats[tier]))?;
    t.set("fBonusLoyaltyRadius", u.entitlement_count(32) as f32 * 0.01)?;
    t.set("fVectorX", row.vector_x)?;
    t.set("fVectorY", row.vector_y)?;
    // The schematic's maxAdditives, else its tier's, else the tradeskill's, for a tier within the entry.
    let additives = def.tier(row.tier).map_or(0, |tier| {
        [row.max_additives, tier.max_additives, def.max_additives].into_iter().find(|&n| n != 0).unwrap_or(0)
    });
    t.set("nMaxAdditives", additives)?;
    let subs = lua.create_table()?;
    for &child in u.tradeskill_tables().children.get(&id).into_iter().flatten() {
        let Some(c) = u.tradeskill_tables().schematics.get(&child).copied() else { continue };
        if !item_exists(lua, c.output) {
            continue;
        }
        let known = prof.is_some_and(|p| p.known.contains(&child));
        let s = lua.create_table()?;
        s.set("nSchematicId", child)?;
        s.set("strName", item_name(lua, c.output))?;
        s.set("bIsKnown", known)?;
        let mut vector = (c.vector_x, c.vector_y);
        let mut undiscovered = false;
        if c.flags & SCHEMATIC_DISCOVERABLE != 0 {
            if known {
                // FUN_1405e5f20: the coordinate the server revealed.
                if let Some(&v) = prof.and_then(|p| p.coords.get(&child)) {
                    vector = v;
                }
            } else {
                undiscovered = true;
                let angle = if c.discoverable_angle > 0.0 {
                    c.discoverable_angle
                } else {
                    c.discoverable_quadrant as f32 * 90.0 + 45.0
                };
                s.set("fDiscoveryAngle", angle)?;
                let half = c.radius * craft.discovery_multiplier;
                s.set("fDiscoveryDistanceMin", c.vector_x - half)?;
                s.set("fDiscoveryDistanceMax", c.vector_y + half)?;
            }
        }
        s.set("bIsUndiscovered", undiscovered)?;
        s.set("fVectorX", vector.0)?;
        s.set("fVectorY", vector.1)?;
        // PROVISIONAL: the third float is taken as the child's radius times the craft's factor.
        s.set("fRadius", c.radius * craft.radius_multiplier)?;
        s.set("itemOutput", LuaItem::Data(c.output))?;
        s.set("nCount", c.output_count)?;
        subs.raw_push(s)?;
    }
    t.set("tSubRecipes", subs)?;
    Ok(())
}

/// `FUN_14059b2f0`: `CraftingLib.GetCurrentCraft()`.
fn current_craft(lua: &Lua) -> mlua::Result<Option<Table>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let craft = u.current_craft();
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&craft.schematic) else { return Ok(None) };
    let Some(def) = tables.tradeskills.get(&row.tradeskill) else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("nSchematicId", craft.schematic)?;
    t.set("nSchematicCount", craft.count)?;
    if row.tradeskill == TRADESKILL_RUNECRAFTING || def.flags & TRADESKILL_CIRCUIT != 0 {
        // FUN_1405a1790 / FUN_1405a0660 are not built (PROVISIONAL).
        return Ok(Some(t));
    }
    if def.flags & TRADESKILL_COORDINATE == 0 {
        return Ok(None);
    }
    // FUN_1405a0050.
    let (x, y) = craft.vector;
    t.set("fVectorX", x)?;
    t.set("fVectorY", y)?;
    let prof = u.profession(row.tradeskill);
    let sub = tables.children.get(&craft.schematic).into_iter().flatten().copied().find(|child| {
        let Some(p) = prof.as_ref().filter(|p| p.known.contains(child)) else { return false };
        let Some(c) = tables.schematics.get(child) else { return false };
        let (cx, cy) = match p.coords.get(child) {
            Some(&v) if c.flags & SCHEMATIC_DISCOVERABLE != 0 => v,
            _ => (c.vector_x, c.vector_y),
        };
        ((cx - x).powi(2) + (cy - y).powi(2)).sqrt() <= c.radius
    });
    t.set("nSubSchematicId", sub.unwrap_or(0))?;
    t.set("nAdditiveCount", craft.additive_count)?;
    if craft.global_catalyst != 0 && item_exists(lua, craft.global_catalyst) {
        t.set("itemGlobalCatalyst", LuaItem::Data(craft.global_catalyst))?;
    }
    Ok(Some(t))
}

/// `FUN_1405a1970`'s checks (`spec/rules/tradeskills.md` §5.1): no craft running, the schematic known (or a
/// one-use schematic whose `item2IdMaterial00` is owned), its tier reached (unless 0), the station in range. The
/// station map is never filled here (see [`at_station`]), so nothing is sent and the result is false.
fn craft_item(lua: &Lua, id: u32, _count: u32) -> bool {
    let Some(u) = units(lua) else { return false };
    if u.current_craft().schematic != 0 {
        return false;
    }
    let Some(row) = u.tradeskill_tables().schematics.get(&id).copied() else { return false };
    let Some(p) = u.profession(row.tradeskill) else { return false };
    let one_use = row.flags & SCHEMATIC_ONE_USE != 0;
    let usable = p.known.contains(&id) || (one_use && u.crafting_material_count(row.materials[0]) != 0);
    if !usable || (row.tier != 0 && row.tier > p.tier) {
        return false;
    }
    let station = if row.tradeskill == TRADESKILL_RUNECRAFTING {
        STATION_ENGRAVING
    } else if row.tier == 0 && one_use {
        STATION_MASTER_CRAFTSMAN
    } else {
        STATION_CRAFTING
    };
    at_station(station)
}
