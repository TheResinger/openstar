//! The character's reward properties (`world + 0x1bf8`, the tree at `world + 0x1c00`) from 0x092C RewardProperties
//! (`spec/protocol/0x092C-RewardProperties.md`), and `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`), which reads
//! one of them.
//!
//! 0x092C upserts each entry by `(property_id, object_id)` and never removes one, then `UpdateRewardProperties(tChanged)`
//! goes out throttled (`FUN_1404297c0`, `crate::ui_throttle`) with `{ eRewardProperty, nObjectId }` for each. `FUN_1403ac060` reads a property
//! as a float: the stored value when its `value_type` is 0 or 2, else (and when absent) 1.0.
//!
//! The static per-tier properties (`AccountItemLib.GetStaticRewardPropertyForTier`'s source, `DAT_140c658c8`) are
//! built at startup from `RewardPropertyPremiumModifier.tbl` (`FUN_140436310`): each row of the premium system adds a
//! modifier to its tier's property `(rewardPropertyId, rewardPropertyData)`, a row with flag 1 also to every higher
//! tier (`FUN_140436700`), and an `entitlementIdModifierCount` row (integer properties only) adds that
//! `Entitlement.tbl` row's `maxCount` in the tree that counts entitlements (`+0x38`, `FUN_1403aaba0`). Modifiers
//! combine by `RewardProperty.tbl`'s `rewardModifierValueTypeEnum` (`FUN_1403aaec0`): 0 is 1 + the sum, 1 the sum,
//! 2 the product, the floats clamped at 0.
//!
//! `AccountItemLib.GetPlayerRewardProperty(type = 40, data = 0)` (`FUN_1404e7500` -> `FUN_1403abc00`) gives
//! `{ eValueType, nValue, tModifiers }`: a stored property's own value type and value (`FUN_1403aafe0`: a float for
//! types 0 and 2, an integer for 1, no `nValue` for any other), else, for a property with a `RewardProperty.tbl`
//! row, its `rewardModifierValueTypeEnum` with the default value (1.0 for 0 and 2, 0 for 1); `{}` for an unknown
//! property; nothing outside the world.
//!
//! `AccountItemLib.GetStaticRewardPropertyForTier(tier = 0, type = 40, data = 0, bNoEntitlements)` (`FUN_1404e7650`)
//! builds the same table from the static properties of `tier` (unsigned, clamped to the highest tier): from the tree
//! without entitlement modifiers (`+0x60`, `FUN_140020690`) when the fourth argument is the boolean `true`, else from
//! the one with them (`+0x38`, `FUN_140436d70`). It answers outside the world too.
//!
//! `AccountItemLib.GetStaticRewardPropertyValueForTier(tier = 0, type = 40, data = 0, bNoEntitlements)`
//! (`FUN_1404e78d0`) reads the same trees, arguments and clamp, but returns the value alone (`FUN_1403abf30`): nil
//! when `RewardProperty.tbl` has no row `type` (`FUN_14022f2c0`); for a row whose `rewardModifierValueTypeEnum` is 0
//! or 2 the float of `FUN_1403ac060` (the stored value when its own value type is 0 or 2, else and when absent 1.0);
//! for 1 the integer of `FUN_1403abfe0` (the stored value when its value type is 1, else 0). For any other value
//! type `FUN_1403abf30` returns no value; it is taken here as nil (**PROVISIONAL**: what the native then pushes is
//! not traced).
//!
//! `AccountItemLib.GetPlayerRewardPropertyValue(type = 40, data = 0)` (`FUN_1404e7820`) is the same value
//! (`FUN_1403abf30`) read from the character's tree, nothing outside the world. `GetPlayerRewardProperties()`
//! (`FUN_1404e6b30`, the world needed too) and `GetStaticRewardPropertiesForTier(tier, bNoEntitlements)`
//! (`FUN_1404e6f40`; the tree without entitlement modifiers when the second argument is the boolean `true`) list a
//! whole tree (`FUN_1403abab0`'s keys): one `GetPlayerRewardProperty` table per key with `eRewardProperty` and
//! `nObjectId` added. `GetRewardPropertyName(type = 40)` (`FUN_1404e7a00`) is the `RewardProperty.tbl` row's
//! `localizedTextId` text, nil without a row.
//!
//! `GameLib.HasXPBonus()` (`FUN_1407088f0`) is true when the stored property `(1, 0)` (`FUN_1403abb90`, the node's
//! value at `+0x28`) has a modifier (16-byte records at `+0x10`, count `+0x18`) whose owner type (first u32) is 3;
//! 0x092C replaces a property's modifier list with each upsert, and they are kept for this
//! ([`Units::reward_property_modifiers`]).
//!
//! `GameLib.GetXpBonusData(eType)` (`FUN_1406f88c0`) looks the argument up in a static table of 32 records of
//! 0x4c bytes (`DAT_140c65c50`, key at `+0x00`, then six `{ eType, nXp, fBonus }` triples from `+0x04`), and for a
//! match returns `{ [1..6] = { eType, nXp, fBonus } }` (`fBonus` the stored integer as a float). Without an argument,
//! for 0, and when no record matches it returns `{ [0] = {} }`. Nothing in the binary writes the table (Ghidra finds
//! only this function's reads of `0x140c65c50` / `0x140c65c54`, and the `.bss` is zero), so every key is 0 and the
//! answer is always `{ [0] = {} }`. **PROVISIONAL**: a writer through a computed address would not show as a
//! reference.
//!
//! **PROVISIONAL / not modelled:** the modifier breakdowns in `tModifiers` (always empty; the client lists
//! `{ eOwnerType, nOwnerId, nValue }` per modifier) and the integer readers. `nWeeklyBonusEarned` is the account item manager's `+0x168`
//! (`*(DAT_140c635f0 + 0x15d0)`), which 0x096F sets (`spec/protocol/_STORE.md`); that message has no spec yet, so
//! it is 0 here.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, RewardProperties, RewardPropertyModifier};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `RewardProperty.tbl` 13, `BankSlots`: the bank bag slots bought (`GameLib.GetNumBankBagSlots`).
pub const BANK_SLOTS: u32 = 13;
/// `RewardProperty.tbl` 26, `BagSlots`: the inventory bag slots (`GameLib.GetNumInventoryBagSlots`).
pub const BAG_SLOTS: u32 = 26;
/// `RewardProperty.tbl` 12, `TradeskillMatTrading`.
pub const TRADESKILL_MAT_TRADING: u32 = 12;
/// `RewardProperty.tbl` 14, `Trading`.
pub const TRADING: u32 = 14;
/// `RewardProperty.tbl` 20, `MoneyTradeLimit`: `GameLib.GetMoneyTradeLimit` answers only while it is set.
pub const MONEY_TRADE_LIMIT: u32 = 20;
/// `RewardProperty.tbl` 33, `OmnibitCap`: the weekly Omnibit cap's multiplier.
pub const OMNIBIT_CAP: u32 = 33;
/// `GameFormula.tbl` row whose `dataint0` is the weekly Omnibit cap (`FUN_140006ac0`, `0x4e3`).
const OMNIBIT_CAP_FORMULA: u32 = 0x4e3;

/// The stored properties: `(property_id, object_id)` to `(value_type, value)`.
pub type RewardPropertyMap = BTreeMap<(u32, u32), (u8, u32)>;

/// The stored properties' modifier lists (`node + 0x38`, count `+0x40`), by `(property_id, object_id)`.
pub type RewardModifierMap = BTreeMap<(u32, u32), Vec<RewardPropertyModifier>>;

/// `RewardProperty.tbl` 1, the XP multiplier `HasXPBonus` reads.
pub const XP_MULTIPLIER: u32 = 1;
/// The modifier owner type `HasXPBonus` looks for (`FUN_1407088f0`).
const XP_BONUS_OWNER_TYPE: u8 = 3;

/// A `RewardPropertyPremiumModifier.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PremiumModifierRow {
    /// `premiumSystemEnum`.
    pub system: u32,
    /// `tier`.
    pub tier: u32,
    /// `rewardPropertyId`.
    pub property: u32,
    /// `rewardPropertyData`: the property's object.
    pub object: u32,
    /// `modifierValueInt`.
    pub value_int: u32,
    /// `modifierValueFloat`.
    pub value_float: f32,
    /// `entitlementIdModifierCount`.
    pub entitlement: u32,
    /// `flags`: 1 carries the modifier to the higher tiers.
    pub flags: u32,
}

/// The tables the static per-tier properties are built from.
#[derive(Debug, Clone, Default)]
pub struct StaticRewardTables {
    /// `RewardPropertyPremiumModifier.tbl` in row order.
    pub modifiers: Vec<PremiumModifierRow>,
    /// `RewardProperty.tbl`'s `rewardModifierValueTypeEnum` by `ID`.
    pub value_types: HashMap<u32, u32>,
    /// `RewardProperty.tbl`'s `localizedTextId` texts by `ID` (`AccountItemLib.GetRewardPropertyName`).
    pub names: HashMap<u32, String>,
}

/// `FUN_1403aaba0`'s test for a float modifier equal to `to` (fewer than 0x55 units in the last place apart).
fn float_near(value: u32, to: u32) -> bool {
    let mut v = value as i32;
    let t = to as i32;
    if (v ^ t) < 0 {
        v = (0x8000_0000u32 as i32).wrapping_sub(v);
    }
    v.wrapping_sub(t).wrapping_abs() < 0x55
}

impl Units {
    /// The tables for [`Units::static_reward_property`].
    pub fn with_static_reward_tables(mut self, tables: StaticRewardTables) -> Units {
        self.static_reward_tables = tables;
        self
    }

    /// A static property at `tier` (clamped to the highest), as `(value type, value bits)`, or `None` when no
    /// modifier names it. `entitlements` selects the tree that counts entitlement modifiers (`+0x38`,
    /// `FUN_140436d70`) over the one that does not (`+0x60`).
    pub fn static_reward_property(
        &self,
        tier: u32,
        property: u32,
        object: u32,
        entitlements: bool,
    ) -> Option<(u32, u32)> {
        let tables = &self.static_reward_tables;
        let tier = tier.min(crate::account_item::PREMIUM_TIER_MAX);
        let value_type = *tables.value_types.get(&property)?;
        let mut found = false;
        let mut values = Vec::new();
        for row in &tables.modifiers {
            if row.system != crate::account_item::PREMIUM_SYSTEM || row.property != property || row.object != object {
                continue;
            }
            let carried = row.flags & 1 != 0 && row.tier < tier;
            if row.tier != tier && !carried {
                continue;
            }
            if row.entitlement != 0 {
                // FUN_140436310: an entitlement modifier is kept for integer properties whose entitlement exists.
                let Some(e) = self.account_item_tables.entitlements.get(&row.entitlement) else { continue };
                if value_type != 1 {
                    continue;
                }
                found = true;
                if entitlements {
                    values.push(e.max_count);
                }
                continue;
            }
            found = true;
            let value = match value_type {
                1 => row.value_int,
                _ => row.value_float.to_bits(),
            };
            let zero = match value_type {
                0 => float_near(value, 0),
                1 => value == 0,
                2 => float_near(value, 1.0f32.to_bits()),
                _ => false,
            };
            if !zero {
                values.push(value);
            }
        }
        if !found {
            return None;
        }
        let value = match value_type {
            1 => values.iter().fold(0i32, |a, v| a.wrapping_add(*v as i32)) as u32,
            0 => values.iter().fold(1.0f32, |a, v| a + f32::from_bits(*v)).max(0.0).to_bits(),
            _ => values.iter().fold(1.0f32, |a, v| a * f32::from_bits(*v)).max(0.0).to_bits(),
        };
        Some((value_type, value))
    }

    /// The keys of the static tree of `tier` (`FUN_1403abab0` over `FUN_140436d70` / `FUN_140020690`): every
    /// `(property, object)` some modifier of that tier names, in key order (**PROVISIONAL**: the tree's order is
    /// taken as ascending `(property, object)`).
    pub fn static_reward_property_keys(&self, tier: u32, entitlements: bool) -> Vec<(u32, u32)> {
        let keys: std::collections::BTreeSet<(u32, u32)> = self
            .static_reward_tables
            .modifiers
            .iter()
            .filter(|r| r.system == crate::account_item::PREMIUM_SYSTEM)
            .map(|r| (r.property, r.object))
            .collect();
        keys.into_iter().filter(|&(p, o)| self.static_reward_property(tier, p, o, entitlements).is_some()).collect()
    }
}

impl Units {
    /// 0x092C (`FUN_1403ab820`): upserts every entry, and `FUN_1404297c0` puts each key in the set the throttled
    /// `UpdateRewardProperties` lists.
    fn reward_properties_update(&self, m: &RewardProperties) {
        let mut props = self.reward_properties.borrow_mut();
        let mut modifiers = self.reward_modifiers.borrow_mut();
        for e in &m.entries {
            let key = (u32::from(e.property_id), e.object_id);
            props.insert(key, (e.value_type, e.value));
            modifiers.insert(key, e.modifiers.clone());
            self.changed_reward_properties.borrow_mut().insert(key);
        }
        // PROVISIONAL: a message without entries is taken to ask for nothing.
        if !m.entries.is_empty() {
            self.request_event(crate::ui_throttle::Throttled::UpdateRewardProperties);
        }
    }

    /// `UpdateRewardProperties`' argument (`0x140429c52`): `{ eRewardProperty, nObjectId }` for each property that
    /// changed since the last one, in key order; empties the set.
    pub(crate) fn changed_reward_properties(&self) -> Vec<EventArg> {
        let changed = std::mem::take(&mut *self.changed_reward_properties.borrow_mut());
        let int = |v: u32| EventArg::Int(v.into());
        changed
            .into_iter()
            .map(|(property, object)| EventArg::Table(vec![("eRewardProperty", int(property)), ("nObjectId", int(object))]))
            .collect()
    }

    /// A stored property's modifier list (`FUN_1403abb90`'s node `+0x10` / `+0x18`); empty when not stored.
    pub fn reward_property_modifiers(&self, property: u32, object: u32) -> Vec<RewardPropertyModifier> {
        self.reward_modifiers.borrow().get(&(property, object)).cloned().unwrap_or_default()
    }

    /// `FUN_1407088f0`: property `(1, 0)` has a modifier of owner type 3.
    pub fn has_xp_bonus(&self) -> bool {
        self.reward_modifiers
            .borrow()
            .get(&(XP_MULTIPLIER, 0))
            .is_some_and(|m| m.iter().any(|m| m.owner_type == XP_BONUS_OWNER_TYPE))
    }

    /// `FUN_1403ac060`: the property as a float, 1.0 when absent or not of a float type.
    pub fn reward_property_float(&self, property: u32, object: u32) -> f32 {
        match self.reward_properties.borrow().get(&(property, object)) {
            Some(&(0 | 2, v)) => f32::from_bits(v),
            _ => 1.0,
        }
    }

    /// An integer property's value (`value_type` 1), else 0 (`FUN_1403a6930` for `Trading`).
    pub fn reward_property_int(&self, property: u32, object: u32) -> u32 {
        match self.reward_properties.borrow().get(&(property, object)) {
            Some(&(1, v)) => v,
            _ => 0,
        }
    }

    /// `FUN_140006ac0`: `GameFormula[0x4e3].dataint0` times the `OmnibitCap` multiplier, truncated.
    pub fn omnibit_weekly_max(&self) -> u32 {
        let base = self.formulas().int(OMNIBIT_CAP_FORMULA, 0, 0);
        (self.reward_property_float(OMNIBIT_CAP, 0) * base as f32) as i64 as u32
    }

    /// Applies `msg` if it is 0x092C; returns whether it was.
    pub(crate) fn apply_reward_properties(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::RewardProperties(m) => self.reward_properties_update(m),
            other => return self.apply_loot(other),
        }
        true
    }
}

/// `FUN_1403abc00` on the character's tree into a new table (module docs).
pub(crate) fn player_reward_property(lua: &Lua, units: &Units, property: u32, object: u32) -> mlua::Result<Table> {
    let stored = units.reward_properties.borrow().get(&(property, object)).map(|&(kind, value)| (u32::from(kind), value));
    reward_property_table(lua, units, property, stored)
}

/// `FUN_1403abc00` on the static tree of `tier` (`AccountItemLib.GetStaticRewardPropertyForTier`, `FUN_1404e7650`):
/// the one that counts entitlement modifiers unless `without_entitlements` (module docs).
pub(crate) fn static_reward_property_table(
    lua: &Lua,
    units: &Units,
    tier: u32,
    property: u32,
    object: u32,
    without_entitlements: bool,
) -> mlua::Result<Table> {
    let stored = units.static_reward_property(tier, property, object, !without_entitlements);
    reward_property_table(lua, units, property, stored)
}

/// `{ eRewardProperty, nObjectId, ...FUN_1403abc00's fields }` for each key, as `FUN_1404e6b30` /
/// `FUN_1404e6f40` list a tree.
fn reward_property_list(
    lua: &Lua,
    units: &Units,
    keys: Vec<(u32, u32)>,
    stored: impl Fn(u32, u32) -> Option<(u32, u32)>,
) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for (property, object) in keys {
        let t = reward_property_table(lua, units, property, stored(property, object))?;
        t.set("eRewardProperty", property)?;
        t.set("nObjectId", object)?;
        out.push(t)?;
    }
    Ok(out)
}

/// `AccountItemLib.GetPlayerRewardProperties()` (`FUN_1404e6b30`): every property in the character's tree (0x092C's
/// entries, in key order), each with its `eRewardProperty` and `nObjectId`.
pub(crate) fn player_reward_properties(lua: &Lua, units: &Units) -> mlua::Result<Table> {
    let props = units.reward_properties.borrow().clone();
    let keys = props.keys().copied().collect();
    reward_property_list(lua, units, keys, |p, o| props.get(&(p, o)).map(|&(kind, value)| (u32::from(kind), value)))
}

/// `AccountItemLib.GetStaticRewardPropertiesForTier(tier, bNoEntitlements)` (`FUN_1404e6f40`): every property in
/// the static tree of `tier` (clamped to the highest).
pub(crate) fn static_reward_properties(
    lua: &Lua,
    units: &Units,
    tier: u32,
    without_entitlements: bool,
) -> mlua::Result<Table> {
    let keys = units.static_reward_property_keys(tier, !without_entitlements);
    reward_property_list(lua, units, keys, |p, o| units.static_reward_property(tier, p, o, !without_entitlements))
}

/// `FUN_1403abf30` for a tree entry `stored` of `property`: a float for value types 0 and 2, an integer for 1, nil
/// for an unknown property or another value type.
fn reward_property_value(units: &Units, property: u32, stored: Option<(u32, u32)>) -> Option<mlua::Value> {
    let value_type = *units.static_reward_tables.value_types.get(&property)?;
    match value_type {
        // FUN_1403ac060.
        0 | 2 => Some(mlua::Value::Number(match stored {
            Some((0 | 2, v)) => f64::from(f32::from_bits(v)),
            _ => 1.0,
        })),
        // FUN_1403abfe0.
        1 => Some(mlua::Value::Integer(match stored {
            Some((1, v)) => v.into(),
            _ => 0,
        })),
        _ => None,
    }
}

/// `AccountItemLib.GetPlayerRewardPropertyValue(type = 40, data = 0)` (`FUN_1404e7820` -> `FUN_1403abf30` on the
/// character's tree).
pub(crate) fn player_reward_property_value(units: &Units, property: u32, object: u32) -> Option<mlua::Value> {
    let stored = units.reward_properties.borrow().get(&(property, object)).map(|&(kind, value)| (u32::from(kind), value));
    reward_property_value(units, property, stored)
}

/// A static property's value (`AccountItemLib.GetStaticRewardPropertyValueForTier`, `FUN_1404e78d0` ->
/// `FUN_1403abf30`; module docs): a float for value types 0 and 2, an integer for 1, nil for an unknown property or
/// another value type.
pub(crate) fn static_reward_property_value(
    units: &Units,
    tier: u32,
    property: u32,
    object: u32,
    without_entitlements: bool,
) -> Option<mlua::Value> {
    let stored = units.static_reward_property(tier, property, object, !without_entitlements);
    reward_property_value(units, property, stored)
}

/// `FUN_1403abc00`: `{ eValueType, nValue, tModifiers }` for a property whose tree entry is `stored`.
fn reward_property_table(lua: &Lua, units: &Units, property: u32, stored: Option<(u32, u32)>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let (value_type, value) = match stored {
        Some(entry) => entry,
        None => match units.static_reward_tables.value_types.get(&property) {
            Some(&value_type) => (value_type, if value_type == 1 { 0 } else { 1.0f32.to_bits() }),
            None => return Ok(t),
        },
    };
    t.set("eValueType", value_type)?;
    match value_type {
        0 | 2 => t.set("nValue", f64::from(f32::from_bits(value)))?,
        1 => t.set("nValue", value)?,
        _ => {}
    }
    t.set("tModifiers", lua.create_table()?)?;
    Ok(t)
}

/// Adds `GetOmnibitsBonusInfo` to `GameLib`.
pub(crate) fn add_reward_property_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1406f8cf0 -> FUN_1403b4d60: property 13 object 0 in the tree at world `+0x1c00` when its value type is 1
    // (an integer), else 0.
    t.set(
        "GetNumBankBagSlots",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.reward_property_int(BANK_SLOTS, 0))))?,
    )?;
    // FUN_1406f8d40 -> FUN_1403b4dd0: the same for property 26.
    t.set(
        "GetNumInventoryBagSlots",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.reward_property_int(BAG_SLOTS, 0))))?,
    )?;
    // FUN_1407087c0: `{ nWeeklyBonusMax, nWeeklyBonusEarned }`. With no world `FUN_140006ac0` gives the formula's
    // value alone; with no store attached here, 0.
    t.set(
        "GetOmnibitsBonusInfo",
        lua.create_function(|lua, ()| {
            let t = lua.create_table()?;
            t.set("nWeeklyBonusMax", units(lua).map_or(0, |u| u.omnibit_weekly_max()))?;
            t.set("nWeeklyBonusEarned", 0)?;
            Ok(t)
        })?,
    )?;
    // FUN_1407088f0 (module docs); false with no store attached.
    t.set("HasXPBonus", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.has_xp_bonus())))?)?;
    // FUN_1406f88c0 (module docs): the static table is never filled, so every call gives `{ [0] = {} }`. The
    // argument is still read as an integer when given (`FUN_140056d60`).
    t.set(
        "GetXpBonusData",
        lua.create_function(|lua, args: mlua::MultiValue| {
            if let Some(v) = args.into_iter().next().filter(|v| !v.is_nil()) {
                crate::chat::check_integer(&v, 1, "GetXpBonusData")?;
            }
            let t = lua.create_table()?;
            t.raw_set(0, lua.create_table()?)?;
            Ok(t)
        })?,
    )?;
    Ok(())
}
