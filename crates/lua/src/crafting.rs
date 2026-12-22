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
//! - `GetSchematicList(eTradeskill, eItemCategory, eTier, bAll)` (`FUN_1405940b0`): an empty list unless the
//!   tradeskill has a profession. The candidates are the top-level schematics (`tradeskillSchematic2IdParent` 0,
//!   `+0x4c`) of the tradeskill with a non-zero `tier` (`+0x1c`), equal to `eTier` when that is not 0, whose output
//!   item exists and, when `eItemCategory` is not 0, is of that category (record `+0x148`; `FUN_14059e900`). With
//!   `bAll` they come from the whole table; without it, from the profession's known list in the order learned,
//!   then from the one-use schematics of each inventory item in slot order (`FUN_1403d6710` over world `+0xb8`, the
//!   database's `+0xB0`), in both cases only those whose `tier` is at most the profession's (0 while inactive). They
//!   are sorted (`LAB_14059df50`, [`crate::runecrafting::schematic_order`]) and each is `FUN_14059e000(p, t,
//!   bAll)`'s entry: the sub-recipes are every child with `bAll`, else the known ones.
//! - `GetCurrentCraft()` (`FUN_14059b2f0`) with the coordinate block (`FUN_1405a0050`).
//! - `GetAvailablePowerCores(id)` (`FUN_14059c630`): the power cores a circuit board schematic takes, held and in
//!   the supply satchel.
//! - The schematic argument of these (`FUN_1405925d0`) is an id or the `Game.ItemData` of a one-use schematic.
//! - `GetAvailableProperties(schematic)` (`FUN_14059c210`): a circuit board's crafting groups and their properties.
//! - `CompleteCraft(tSocketInfo)` (`FUN_14059bb60`): false short of a crafting station, like `CraftItem`.
//! - `GetPreviewInfo(schematic, tSocketInfo)` (`FUN_14059ada0`): the output's `Game.ItemData`; nil for a circuit
//!   board, whose stat simulation is not built.
//! - `CraftItem(id, itemCatalyst, nCount)` (`FUN_14059bb20` -> `FUN_1405a1970`): returns nothing and fires
//!   `CraftingInterrupted` when the craft cannot start; the station check always fails here (see `at_station`),
//!   so it never sends.
//!
//! - `GetAvailableAdditives(eTradeskill, schematic)` / `GetAvailableCatalysts(eTradeskill, schematic)`
//!   (`FUN_14059bc00` / `FUN_14059be70`): the tradeskill's additive or catalyst items (`spec/rules/tradeskills.md`
//!   §5.1a) up to or at the schematic's tier; `AddAdditive` (`FUN_14059b7c0`) stops at the station check.
//! - The runecrafting natives are in [`crate::runecrafting`].
//!
//! **PROVISIONAL / not built:** `GetSchematicInfo`'s runecrafting (`FUN_14059ff20`) and circuit board
//! (`FUN_14059f9c0`: `arStats`, `monMaxCraftingCost`) blocks and `achTier`; `GetCurrentCraft`'s runecrafting cost
//! and circuit board blocks (nil there); the talent bonuses (none); the other natives.

use std::collections::BTreeSet;

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{TradeskillLearn, TradeskillPickTalent, TradeskillResetTalents};

use crate::achievement::Achievement;
use crate::item::{LuaItem, INVENTORY_LOCATION};
use crate::module::ApiModule;
use crate::money::Money;
use crate::tradeskill::{
    Profession, SchematicRow, TradeskillDef, SCHEMATIC_AUTO_CRAFT, SCHEMATIC_AUTO_LEARN, SCHEMATIC_DISCOVERABLE,
    SCHEMATIC_ONE_USE,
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
    /// The rune schematics, levels and sets and the rows the runecrafting natives read.
    pub runes: crate::runecrafting::RuneTables,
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
        // FUN_14059b230: the station check for key 0x57, the Master Craftsman (see `at_station`).
        t.set("IsAtMasterCraftsman", lua.create_function(|_, ()| Ok(at_station(0x57)))?)?;
        // FUN_1405926d0 -> FUN_1405e69e0: for each active profession, the tutorial manager shows its tradeskill's
        // `tutorialId` (`def + 0x14`, `FUN_140437a10(.., id, 0, 0, 0, 0, 1)`). That manager is not modelled (see
        // `Event_ShowTutorial` in `ingame.rs`), so, as there, nothing is raised.
        t.set("ShowTradeskillTutorial", lua.create_function(|_, _: MultiValue| Ok(()))?)?;
        t.set("GetTradeskillTalents", lua.create_function(|lua, id: Value| tradeskill_talents(lua, to_u32(&id)))?)?;
        t.set(
            "GetTradeskillTalentRespecCost",
            lua.create_function(|lua, id: Value| Ok(talent_respec_cost(lua, to_u32(&id))))?,
        )?;
        t.set(
            "PickTradeskillTalent",
            lua.create_function(|lua, (id, level, talent): (Value, Value, Value)| {
                pick_talent(lua, to_u32(&id), to_u32(&level).wrapping_sub(1), to_u32(&talent));
                Ok(())
            })?,
        )?;
        t.set(
            "ResetTradeskillTalents",
            lua.create_function(|lua, id: Value| {
                // FUN_14059acb0: 0x0858 for an active profession with a talent picked. The client checks no
                // balance here; the stock UI compares the respec cost with the player's money before asking.
                let Some(u) = units(lua) else { return Ok(()) };
                let id = to_u32(&id);
                if u.profession(id).is_some_and(|p| p.active && p.talent_ids.iter().any(|&t| t != 0)) {
                    u.push_request(ClientRequest::TradeskillResetTalents(TradeskillResetTalents { tradeskill_id: id }));
                }
                Ok(())
            })?,
        )?;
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
        t.set(
            "GetSchematicInfo",
            lua.create_function(|lua, args: MultiValue| schematic_info(lua, schematic_arg(lua, args.front())?))?,
        )?;
        t.set(
            "GetAvailablePowerCores",
            lua.create_function(|lua, args: MultiValue| available_power_cores(lua, schematic_arg(lua, args.front())?))?,
        )?;
        t.set("GetCurrentCraft", lua.create_function(|lua, _: MultiValue| current_craft(lua))?)?;
        t.set("GetSchematicList", lua.create_function(|lua, args: MultiValue| schematic_list(lua, &args))?)?;
        t.set(
            "GetAvailableProperties",
            lua.create_function(|lua, args: MultiValue| available_properties(lua, schematic_arg(lua, args.front())?))?,
        )?;
        t.set("CompleteCraft", lua.create_function(|lua, _: MultiValue| Ok(complete_craft(lua)))?)?;
        t.set(
            "GetPreviewInfo",
            lua.create_function(|lua, args: MultiValue| preview_info(lua, schematic_arg(lua, args.front())?))?,
        )?;
        t.set(
            "CraftItem",
            lua.create_function(|lua, args: MultiValue| {
                // FUN_14059bb20: no results; `CraftingInterrupted` when FUN_1405a1970 fails.
                let id = schematic_arg(lua, args.front())?;
                let count = args.get(2).map_or(1, to_u32).max(1);
                if !craft_item(lua, id, count) {
                    if let Some(u) = units(lua) {
                        u.fire("CraftingInterrupted", vec![]);
                    }
                }
                Ok(())
            })?,
        )?;
        t.set(
            "GetAvailableAdditives",
            lua.create_function(|lua, args: MultiValue| {
                let tradeskill = args.front().map_or(0, to_u32);
                available_additives(lua, tradeskill, schematic_arg(lua, args.get(1))?)
            })?,
        )?;
        t.set(
            "GetAvailableCatalysts",
            lua.create_function(|lua, args: MultiValue| {
                let tradeskill = args.front().map_or(0, to_u32);
                available_catalysts(lua, tradeskill, schematic_arg(lua, args.get(1))?)
            })?,
        )?;
        t.set(
            "AddAdditive",
            lua.create_function(|lua, args: MultiValue| {
                add_additive(lua, args.front());
                Ok(())
            })?,
        )?;
        // FUN_14059b270 / FUN_14059b2b0: the station map's entries for 0x2c and 0x4f; it is never filled here.
        t.set("IsAtCraftingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_CRAFTING)))?)?;
        t.set("IsAtEngravingStation", lua.create_function(|_, _: mlua::MultiValue| Ok(at_station(STATION_ENGRAVING)))?)?;
        crate::runecrafting::register(lua, &t)?;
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
/// `CraftingLib.GetTradeskillTalents(eTradeskill)` (`FUN_14059a060`): nothing without the tradeskill's static
/// entry, else a list of its talent tiers (`def + 0x210`, up to the first id that is 0 or has no
/// `TradeskillTalentTier.tbl` row), each `{ nPointsRequired, tTalents = { { nTalentId, bActive, strIcon, strName,
/// strTooltip }, ... } }` for the tier's bonuses `TradeskillBonus.tbl` has. `bActive` is whether the profession
/// (active or not) picked that bonus in the tier. The client's second argument only logs the tiers to its console.
fn tradeskill_talents(lua: &Lua, id: u32) -> mlua::Result<MultiValue> {
    let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
    let tables = u.tradeskill_tables();
    let Some(d) = tables.tradeskills.get(&id) else { return Ok(MultiValue::new()) };
    let prof = u.profession(id);
    let list = lua.create_table()?;
    for (i, tier_id) in d.talent_tiers.iter().enumerate().take(10) {
        let Some(row) = tables.talent_tiers.get(tier_id).filter(|_| *tier_id != 0) else { break };
        let picked = prof.as_ref().map(|p| p.talent_ids[i]);
        let tier = lua.create_table()?;
        tier.set("nPointsRequired", row.points_to_unlock)?;
        let talents = lua.create_table()?;
        for &bonus in row.bonuses.iter().filter(|&&b| b != 0) {
            let Some(b) = tables.bonuses.get(&bonus) else { continue };
            let t = lua.create_table()?;
            t.set("nTalentId", bonus)?;
            t.set("bActive", picked == Some(bonus))?;
            t.set("strIcon", b.icon.as_str())?;
            t.set("strName", b.name.as_str())?;
            t.set("strTooltip", b.tooltip.as_str())?;
            talents.raw_push(t)?;
        }
        tier.set("tTalents", talents)?;
        list.raw_push(tier)?;
    }
    Ok(MultiValue::from_vec(vec![Value::Table(list)]))
}

/// `CraftingLib.GetTradeskillTalentRespecCost(eTradeskill)` (`FUN_14059aaa0`): the `respecCost` of the last talent
/// tier the profession has a pick in (0 with none), as credits when the tradeskill's flags have bit 0, else as
/// crafting vouchers (also without a static entry).
fn talent_respec_cost(lua: &Lua, id: u32) -> Money {
    const CRAFTING_VOUCHERS: i32 = 4;
    let Some(u) = units(lua) else { return Money::new(CRAFTING_VOUCHERS) };
    let tables = u.tradeskill_tables();
    let Some(d) = tables.tradeskills.get(&id) else { return Money::new(CRAFTING_VOUCHERS) };
    let mut cost = 0;
    if let Some(p) = u.profession(id) {
        for (i, tier) in d.talent_tiers.iter().enumerate().take(10) {
            if p.talent_ids[i] != 0 {
                if let Some(row) = tables.talent_tiers.get(tier) {
                    cost = row.respec_cost;
                }
            }
        }
    }
    let money_type = if d.flags & 1 != 0 { crate::money::currency_type::CREDITS } else { CRAFTING_VOUCHERS };
    Money { amount: cost.into(), ..Money::new(money_type) }
}

/// `CraftingLib.PickTradeskillTalent(eTradeskill, nLevel, nTalentId)` (`FUN_14059a900`): 0x084E for tier
/// `nLevel - 1` when the profession is active, the tier is one of the tradeskill's with no pick yet, the
/// profession has the tier's `pointsToUnlock` (a threshold, not spent) and the talent is one of the tier's bonuses.
fn pick_talent(lua: &Lua, id: u32, tier: u32, talent: u32) {
    let Some(u) = units(lua) else { return };
    let tables = u.tradeskill_tables();
    let (Some(d), Some(p)) = (tables.tradeskills.get(&id), u.profession(id)) else { return };
    if !p.active || tier >= 10 {
        return;
    }
    let tier_id = d.talent_tiers.get(tier as usize).copied().unwrap_or(0);
    if tier_id == 0 || p.talent_ids[tier as usize] != 0 {
        return;
    }
    let Some(row) = tables.talent_tiers.get(&tier_id) else { return };
    if row.points_to_unlock <= p.talent_points && row.bonuses.contains(&talent) {
        let m = TradeskillPickTalent { tradeskill_id: id, tier_index: tier, talent_id: talent };
        u.push_request(ClientRequest::TradeskillPickTalent(m));
    }
}

fn to_u32(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

/// `FUN_1405925d0(L, idx)`: a schematic argument. A `Game.ItemData` names the first one-use schematic keyed by its
/// item id (`FUN_1405be2c0`, 0 for none); a number is read with `luaL_checkinteger`; nil or none gives 0.
fn schematic_arg(lua: &Lua, v: Option<&Value>) -> mlua::Result<u32> {
    let Some(v) = v else { return Ok(0) };
    if let Some(item) = crate::item::data_id(lua, v) {
        let u = units(lua);
        let first = u.as_ref().and_then(|u| u.tradeskill_tables().one_use.get(&item).and_then(|l| l.first().copied()));
        return Ok(first.unwrap_or(0));
    }
    match v {
        Value::Nil => Ok(0),
        Value::Integer(_) | Value::Number(_) => Ok(to_u32(v)),
        Value::String(s) => match s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()) {
            Some(n) => Ok(n as i64 as u32),
            None => Err(mlua::Error::runtime("bad argument #1 (number expected, got string)")),
        },
        other => Err(mlua::Error::runtime(format!("bad argument #1 (number expected, got {})", other.type_name()))),
    }
}

/// The item database's per-tradeskill additive (`+0x188`) or catalyst (`+0x1a8`) list, built by `FUN_1404422f0`:
/// every item whose `tradeskillAdditiveId` / `tradeskillCatalystId` names a row, under that row's `tradeSkillId`,
/// then each list sorted with `FUN_1404420b0` / `FUN_140442220` ([`additive_order`], [`catalyst_order`]). Items
/// with `Item2.flags & 0x4000` are not listed (`spec/rules/tradeskills.md` §5.1a).
/// **PROVISIONAL**: the sort (`FUN_140029250`) is taken to put an item first when the comparator returns -1, and
/// items the comparator ties keep their id order.
fn tradeskill_items(lua: &Lua, u: &Units, tradeskill: u32, catalysts: bool) -> Vec<u32> {
    let d = crate::item::data(lua);
    let tables = u.tradeskill_tables();
    let mut ids: Vec<u32> = d
        .items
        .values()
        .filter(|i| i.flags & 0x4000 == 0)
        .filter(|i| {
            if catalysts {
                tables.catalysts.get(&i.tradeskill_catalyst).is_some_and(|c| c.tradeskill == tradeskill)
            } else {
                tables.additives.get(&i.tradeskill_additive).is_some_and(|a| a.tradeskill == tradeskill)
            }
        })
        .map(|i| i.id)
        .collect();
    ids.sort_unstable();
    let key = |id: &u32| d.items.get(id);
    ids.sort_by(|a, b| {
        let (Some(a), Some(b)) = (key(a), key(b)) else { return std::cmp::Ordering::Equal };
        if catalysts {
            catalyst_order(tables, a, b)
        } else {
            additive_order(tables, a, b)
        }
    });
    ids
}

/// `FUN_1404420b0`: the higher additive `tier` first, then the higher `powerLevel` (`Item2` row `+0x3c`), then the
/// longer vector, then the larger `radius`. The client's vector length for the second item mixes in the first's
/// `vectorX` (`x_a² + y_b²`), kept here.
pub(crate) fn additive_order(
    tables: &crate::tradeskill::TradeskillTables,
    a: &crate::item::ItemDef,
    b: &crate::item::ItemDef,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (Some(ra), Some(rb)) = (tables.additives.get(&a.tradeskill_additive), tables.additives.get(&b.tradeskill_additive))
    else {
        return Ordering::Equal;
    };
    let la = ra.vector.0 * ra.vector.0 + ra.vector.1 * ra.vector.1;
    let lb = ra.vector.0 * ra.vector.0 + rb.vector.1 * rb.vector.1;
    rb.tier
        .cmp(&ra.tier)
        .then(b.power_level.cmp(&a.power_level))
        .then(lb.partial_cmp(&la).unwrap_or(Ordering::Equal))
        .then(rb.radius.partial_cmp(&ra.radius).unwrap_or(Ordering::Equal))
}

/// `FUN_140442220`: the higher catalyst `tier` first, then the higher `powerLevel`.
pub(crate) fn catalyst_order(
    tables: &crate::tradeskill::TradeskillTables,
    a: &crate::item::ItemDef,
    b: &crate::item::ItemDef,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (Some(ra), Some(rb)) = (tables.catalysts.get(&a.tradeskill_catalyst), tables.catalysts.get(&b.tradeskill_catalyst))
    else {
        return Ordering::Equal;
    };
    rb.tier.cmp(&ra.tier).then(b.power_level.cmp(&a.power_level))
}

/// `FUN_14059bc00`: `CraftingLib.GetAvailableAdditives(eTradeskill, schematic)`, always a list. With a static entry
/// for `eTradeskill` (`FUN_1405be150`) and a row for the schematic (`FUN_140245c00`), the `Game.ItemData` of each
/// item of the tradeskill's additive list ([`tradeskill_items`]) whose additive `tier` is at most the schematic's
/// `tier` (`+0x1c`); for a hobby tradeskill (`flags & 1`) at most the talent bonus 0x1b plus 1, so 1 here (the
/// talent bonuses are none, see [`crate::tradeskill`]).
fn available_additives(lua: &Lua, tradeskill: u32, schematic: u32) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let tables = u.tradeskill_tables();
    let (Some(def), Some(row)) = (tables.tradeskills.get(&tradeskill), tables.schematics.get(&schematic)) else {
        return Ok(list);
    };
    let max_tier = if def.flags & 1 != 0 { 1 } else { row.tier };
    let d = crate::item::data(lua);
    for id in tradeskill_items(lua, &u, tradeskill, false) {
        let tier = d.items.get(&id).and_then(|i| tables.additives.get(&i.tradeskill_additive)).map(|a| a.tier);
        if tier.is_some_and(|t| t <= max_tier) {
            list.raw_push(LuaItem::Data(id))?;
        }
    }
    Ok(list)
}

/// `FUN_14059be70`: `CraftingLib.GetAvailableCatalysts(eTradeskill, schematic)`, always a list. With a static entry
/// and a schematic row as for the additives, one `{ nCount, itemCatalyst }` per item of the tradeskill's catalyst
/// list the player holds (`FUN_1403ac840` with scan mask 2, the count) whose catalyst `tier` equals the
/// schematic's. When the schematic is the current craft's (world `+0x1ad0`), the items among the craft's used ids
/// (`+0x1b04`, the first `+0x1b1c` of them) are left out. **PROVISIONAL**: the client does not clamp that count to
/// the five ids (past them it reads the fields that follow); here it is clamped. The `nCount` key is the stock
/// `CraftingGrid` addon's.
fn available_catalysts(lua: &Lua, tradeskill: u32, schematic: u32) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let tables = u.tradeskill_tables();
    let (Some(_), Some(row)) = (tables.tradeskills.get(&tradeskill), tables.schematics.get(&schematic)) else {
        return Ok(list);
    };
    let craft = u.current_craft();
    let used: &[u32] =
        if craft.schematic == schematic { &craft.used[..(craft.used_count as usize).min(5)] } else { &[] };
    let d = crate::item::data(lua);
    for id in tradeskill_items(lua, &u, tradeskill, true) {
        let count = u.item_count(2, id);
        let tier = d.items.get(&id).and_then(|i| tables.catalysts.get(&i.tradeskill_catalyst)).map(|c| c.tier);
        if count == 0 || tier != Some(row.tier) || used.contains(&id) {
            continue;
        }
        let e = lua.create_table()?;
        e.set("nCount", count)?;
        e.set("itemCatalyst", LuaItem::Data(id))?;
        list.raw_push(e)?;
    }
    Ok(list)
}

/// `FUN_14059b7c0`: `CraftingLib.AddAdditive(itemAdditive[, itemCatalyst])`, no results. It needs an item with a
/// `tradeskillAdditiveId` (record `+0x1c0`), its `TradeskillAdditive` row, the current craft's schematic (world
/// `+0x1ad0`) and its tradeskill's static entry with `flags & 8` (coordinate crafting), then the schematic's
/// station in range (`FUN_1403a0d20`), which never is here (see [`at_station`]), so it stops there. **Not built**:
/// what follows (`spec/protocol/0x084A-AddCraftingAdditive.md`): the additive's tradeskill against the schematic's,
/// the additive limit (`Craft_TooManyAdditives` 0x55 past it), the price (record `+0x30`, the base value for an
/// item without buy currencies) against the credits, the tier, the optional catalyst's checks, then 0x084A.
fn add_additive(lua: &Lua, item: Option<&Value>) {
    let Some(u) = units(lua) else { return };
    let Some(id) = item.and_then(|v| crate::item::data_id(lua, v)) else { return };
    let d = crate::item::data(lua);
    let Some(def) = d.items.get(&id) else { return };
    let tables = u.tradeskill_tables();
    if def.tradeskill_additive == 0 || !tables.additives.contains_key(&def.tradeskill_additive) {
        return;
    }
    let Some(row) = tables.schematics.get(&u.current_craft().schematic) else { return };
    if !tables.tradeskills.get(&row.tradeskill).is_some_and(|t| t.flags & TRADESKILL_COORDINATE != 0) {
        return;
    }
    if !at_station(station_for(row)) {
        return;
    }
    // Past the station: the checks and 0x084A (not built).
}

/// `Item2.tbl` `item2CategoryId` 143, the power cores (`FUN_14059c630`).
const CATEGORY_POWER_CORE: u32 = 0x8f;

/// `FUN_14059c630`: `CraftingLib.GetAvailablePowerCores(schematic)`, the current craft's schematic for 0. Nil
/// unless the schematic's tradeskill is a circuit board one (`flags & 4`) and its output item exists. Else the
/// power cores (`item2CategoryId` 143) whose `powerLevel` (`+0x160`) is at most the output's `requiredItemLevel`
/// (`+0x164`) and whose slot flags (`+0x180`) are 0 or share a bit with the output's: first the items of the
/// inventory, the bank and the shared realm bank (world `+0xb8`, `+0xd0`, `+0xe8`), then, for each
/// `TradeskillMaterial.tbl` row below 512 with a supply satchel count, its `item2IdStatRevolution` as a
/// `Game.ItemData` of that count (`FUN_140415e70`). **PROVISIONAL**: the schematic is looked up among the rows the
/// tradeskill database keeps, where the client reads `TradeskillSchematic2.tbl` itself (`FUN_140245c00`).
fn available_power_cores(lua: &Lua, id: u32) -> mlua::Result<Option<Table>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let id = if id == 0 { u.current_craft().schematic } else { id };
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&id) else { return Ok(None) };
    let d = crate::item::data(lua);
    let (Some(def), Some(output)) = (tables.tradeskills.get(&row.tradeskill), d.items.get(&row.output)) else {
        return Ok(None);
    };
    if def.flags & TRADESKILL_CIRCUIT == 0 {
        return Ok(None);
    }
    let fits = |item: u32| {
        d.items.get(&item).is_some_and(|c| {
            c.category == CATEGORY_POWER_CORE
                && c.power_level <= output.required_item_level
                && (c.slot_flags == 0 || output.slot_flags & c.slot_flags != 0)
        })
    };
    let list = lua.create_table()?;
    let items = u.items();
    for location in [INVENTORY_LOCATION, BANK_LOCATION, REALM_BANK_LOCATION] {
        for i in items.iter().filter(|i| i.location == location && fits(i.item_id)) {
            list.raw_push(LuaItem::Instance(i.guid))?;
        }
    }
    for &(material, item) in &tables.materials {
        let count = u.satchel_count(material);
        if material < 512 && count != 0 && item != 0 && fits(item) {
            list.raw_push(LuaItem::Stack(item, count))?;
        }
    }
    Ok(Some(list))
}

/// An item's name (`Item2.tbl` `localizedTextIdName`) as shown on its own, "" when the item data lacks it.
fn item_name(lua: &Lua, item: u32) -> String {
    let d = crate::item::data(lua);
    d.items.get(&item).map_or_else(String::new, |i| crate::weasel::plain_name(d.text(i.name_text)))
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
            if bonus == 0 || !tables.bonuses.contains_key(&bonus) {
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

/// `FUN_1405940b0`: `CraftingLib.GetSchematicList(eTradeskill, eItemCategory, eTier, bAll)`.
/// PROVISIONAL: with `bAll` the client walks `TradeskillSchematic2.tbl` in table order, taken here as the schematics
/// the database keeps in id order (the rows the loader drops are missing); equal entries keep that order, where the
/// client's sort does not promise one.
fn schematic_list(lua: &Lua, args: &MultiValue) -> mlua::Result<Table> {
    let arg = |i: usize| args.get(i).map_or(0, to_u32);
    let (tradeskill, category, tier) = (arg(0), arg(1), arg(2));
    let all = !matches!(args.get(3), None | Some(Value::Nil) | Some(Value::Boolean(false)));
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let Some(prof) = u.profession(tradeskill) else { return Ok(list) };
    let tables = u.tradeskill_tables();
    let d = crate::item::data(lua);
    let prof_tier = if prof.active { prof.tier } else { 0 };
    // FUN_14059e900, after the tradeskill and parent checks.
    let pick = |id: u32, capped: bool| -> Option<(u32, SchematicRow, crate::item::ItemDef)> {
        let row = *tables.schematics.get(&id)?;
        if row.tradeskill != tradeskill || row.parent != 0 || (capped && row.tier > prof_tier) {
            return None;
        }
        if row.tier == 0 || (tier != 0 && row.tier != tier) {
            return None;
        }
        let item = d.items.get(&row.output)?;
        (category == 0 || item.category == category).then(|| (id, row, item.clone()))
    };
    let mut rows: Vec<(u32, SchematicRow, crate::item::ItemDef)> = if all {
        let mut ids: Vec<u32> = tables.schematics.keys().copied().collect();
        ids.sort_unstable();
        ids.into_iter().filter_map(|id| pick(id, false)).collect()
    } else {
        let held = u.items().into_iter().filter(|i| i.location == INVENTORY_LOCATION);
        let one_use = held.flat_map(|i| tables.one_use.get(&i.item_id).cloned().unwrap_or_default());
        prof.known.iter().copied().chain(one_use).filter_map(|id| pick(id, true)).collect()
    };
    rows.sort_by(|a, b| crate::runecrafting::schematic_order(&u, (&a.1, &a.2), (&b.1, &b.2)));
    for (id, row, item) in &rows {
        list.raw_push(crate::runecrafting::schematic_entry(lua, &u, *id, row, item, all)?)?;
    }
    Ok(list)
}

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

/// `FUN_1405a1970`, in its order: false while a craft runs (world `+0x1ad0`), for schematic 0 or one without a
/// `TradeskillSchematic2.tbl` row, and when the station the schematic needs is not in range: an engraving station
/// (0x4f) for runecrafting (tradeskill 22), a Master Craftsman (0x57) for a one-use `tier` 0 schematic, else a
/// crafting station (0x2c). The station map is never filled here (see [`at_station`]), so it stops there.
/// **Not built**: what follows the station check (the output item, the profession, the craft count against
/// `FUN_1405e47c0`, the materials over scan mask 0x406, the catalyst of a coordinate schematic, then 0x0851 /
/// 0x0852 or the auto-craft cast, `spec/rules/tradeskills.md` §5.1).
fn craft_item(lua: &Lua, id: u32, _count: u32) -> bool {
    let Some(u) = units(lua) else { return false };
    if u.current_craft().schematic != 0 || id == 0 {
        return false;
    }
    let Some(row) = u.tradeskill_tables().schematics.get(&id).copied() else { return false };
    at_station(station_for(&row))
}

/// The station a schematic is crafted at: engraving for Runecrafting, the Master Craftsman's for a universal
/// (one-use, tier 0) schematic, else a crafting station.
fn station_for(row: &SchematicRow) -> i32 {
    if row.tradeskill == TRADESKILL_RUNECRAFTING {
        STATION_ENGRAVING
    } else if row.flags & SCHEMATIC_ONE_USE != 0 && row.tier == 0 {
        STATION_MASTER_CRAFTSMAN
    } else {
        STATION_CRAFTING
    }
}

/// `FUN_14059bb60`: `CraftingLib.CompleteCraft(tSocketInfo)`. False without a current craft or a `Tradeskill.tbl`
/// row; a circuit board tradeskill (`flags & 4`) goes through `FUN_1405a1ee0` (the socket choices read by
/// `FUN_14059d660`, then the station), a coordinate one (`flags & 8`) through `FUN_1405a1df0` (the station), any
/// other gives false. Both stop at the current schematic's station check, which never passes here (see
/// [`at_station`]), so this is false. **Not built**: the socket parsing and the cast and 0x0850 CompleteCraftRequest /
/// 0x084F CompleteCraftExtendedRequest past the station (`spec/rules/tradeskills.md`).
fn complete_craft(lua: &Lua) -> bool {
    let Some(u) = units(lua) else { return false };
    let schematic = u.current_craft().schematic;
    if schematic == 0 {
        return false;
    }
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&schematic) else { return false };
    let Some(def) = tables.tradeskills.get(&row.tradeskill) else { return false };
    if def.flags & (TRADESKILL_CIRCUIT | TRADESKILL_COORDINATE) == 0 {
        return false;
    }
    if !at_station(station_for(row)) {
        return false;
    }
    // Past the station the client casts spell 70386 and sends 0x0850 / 0x084F (not built).
    false
}

/// `FUN_14059ada0`: `CraftingLib.GetPreviewInfo(schematic, tSocketInfo)`. Nil unless the schematic has a row and its
/// output item exists; for a tradeskill without `flags & 4` (or without a `Tradeskill.tbl` row) a `Game.ItemData` of
/// the output item (`FUN_140415bb0` over a copy of its record). A circuit board's preview applies the socket choices
/// (`FUN_14059d660`, argument 2) and the current craft's state through the stat budget (`FUN_1405918a0`,
/// `FUN_140412570`), nil when that fails. **Not built**: that simulation, so a circuit board gives nil here (the
/// stock `Crafting` addon then shows the schematic's `itemOutput`).
fn preview_info(lua: &Lua, id: u32) -> mlua::Result<Option<LuaItem>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&id) else { return Ok(None) };
    if !item_exists(lua, row.output) {
        return Ok(None);
    }
    if tables.tradeskills.get(&row.tradeskill).is_some_and(|t| t.flags & TRADESKILL_CIRCUIT != 0) {
        return Ok(None);
    }
    Ok(Some(LuaItem::Data(row.output)))
}

/// `FUN_14059c210`: `CraftingLib.GetAvailableProperties(schematic)`, the current craft's schematic for 0. Nil unless
/// the schematic has a row, its tradeskill a static entry with `flags & 4` (circuit board) and its output item
/// exists. Then one `{ eCraftingGroup, arProperties }` per crafting group of the item database (`+0x170`, built by
/// `FUN_1404422f0`: for each group bit 1, 2, .. 64, the `UnitProperty2.tbl` rows in table order with `flags` 0x4 and
/// 0x200 whose `itemCraftingGroupFlagBitMask` shares a bit with it, every bit for 64; a group with none is left
/// out), each property kept when its `profiencyFlagEnum` is 0 or all in the profession's flags (`+0x10`), and its
/// `equippedSlotFlags` 0 or sharing a bit with the output item's slot flags (`+0x180`).
fn available_properties(lua: &Lua, id: u32) -> mlua::Result<Option<Table>> {
    let Some(u) = units(lua) else { return Ok(None) };
    let id = if id == 0 { u.current_craft().schematic } else { id };
    let tables = u.tradeskill_tables();
    let Some(row) = tables.schematics.get(&id) else { return Ok(None) };
    let prof = u.profession(row.tradeskill);
    let d = crate::item::data(lua);
    let Some(item) = d.items.get(&row.output) else { return Ok(None) };
    if !tables.tradeskills.get(&row.tradeskill).is_some_and(|t| t.flags & TRADESKILL_CIRCUIT != 0) {
        return Ok(None);
    }
    let properties = &u.rune_tables().properties;
    let list = lua.create_table()?;
    for group in (0..7).map(|bit| 1u32 << bit) {
        let mask = if group & 0x40 != 0 { 0x7f } else { group };
        let members: Vec<_> =
            properties.iter().filter(|p| p.flags & 0x204 == 0x204 && p.group_mask & mask != 0).collect();
        if members.is_empty() {
            continue;
        }
        let props = lua.create_table()?;
        for p in members {
            let need = p.proficiency_flags;
            let proficient = need == 0 || prof.as_ref().is_some_and(|pr| pr.flags & need == need);
            if proficient && (p.slot_flags == 0 || item.slot_flags & p.slot_flags != 0) {
                props.raw_push(p.id)?;
            }
        }
        let g = lua.create_table()?;
        g.set("eCraftingGroup", group)?;
        g.set("arProperties", props)?;
        list.raw_push(g)?;
    }
    Ok(Some(list))
}
