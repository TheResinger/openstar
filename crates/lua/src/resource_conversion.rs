//! The resource conversions (`DAT_140c659c8`, built by `FUN_1404ab490`) and `MatrixWindow:GetResourceConversions`.
//!
//! **Store** (`FUN_1404ab490`): every `ResourceConversion.tbl` row with a non-zero `ID`, `sourceCount` and
//! `targetCount` (by `ID`, the first row of an id kept), then every `ResourceConversionGroup.tbl` row with a non-zero
//! `ID` (the first row of an id kept): its `resourceConversionId00..05` that name a stored conversion of the same
//! `resourceConversionTypeEnum` as the first one found, by conversion id. A group with none is dropped.
//!
//! **`GetResourceConversions()`** (`FUN_1406ecd40`; the argument must be a window, `FUN_1406e8880`): a list built
//! over the groups `GameFormula.tbl` row 0x955 names in `dataint0..3` (read once, `DAT_140c8b048..54`), each
//! group's conversions in id order. Each conversion gets a table with `idConversion`; one of type 4 (currency) also
//! gets `idSource` (`sourceId`), `monSource` (a `Game.Money` of `sourceCount` of currency `sourceId`), `idTarget`
//! and `monTarget` likewise. When it has a `surchargeId` whose `AccountCurrencyType.tbl` row exists
//! (`FUN_1401e87e0`) and a positive `surchargeCount`, it also gets `surchargeSprite` (the row's `iconName`),
//! `surchargeTooltip` (its `localizedTextId`, `FUN_14034bdd0`), `monSurcharge` (`surchargeCount`, money type 1,
//! account currency `surchargeId`), `nSourceCount`, `nAvailableCount` (`FUN_1404ab2b0`), `eType` and
//! `nTargetCount`, and only then is it added to the list.
//!
//! **`nAvailableCount`** (`FUN_1404ab2b0`) for type 4: the player's currency `sourceId` (world `+0x15f0`, ids
//! 1..=14) less its remainder by `sourceCount`, as an int, 0 unless positive. Types below 2 count an item and type 3
//! an account currency; the list never shows them.

use std::collections::BTreeMap;

use mlua::{Lua, Table};

use crate::money::Money;
use crate::unit::{units, Units};

/// The `GameFormula.tbl` row naming the Primal Matrix's conversion groups (`FUN_1406ecd40`).
const MATRIX_GROUPS_FORMULA: u32 = 0x955;

/// `resourceConversionTypeEnum` of a currency-to-currency conversion.
const TYPE_CURRENCY: u32 = 4;

/// A `ResourceConversion.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResourceConversionRow {
    /// `ID`.
    pub id: u32,
    /// `resourceConversionTypeEnum` (`+0x04`).
    pub kind: u32,
    /// `sourceId` (`+0x08`).
    pub source_id: u32,
    /// `sourceCount` (`+0x0c`).
    pub source_count: u32,
    /// `targetId` (`+0x10`).
    pub target_id: u32,
    /// `targetCount` (`+0x14`).
    pub target_count: u32,
    /// `surchargeId` (`+0x18`), an `AccountCurrencyType.tbl` id.
    pub surcharge_id: u32,
    /// `surchargeCount` (`+0x1c`).
    pub surcharge_count: u32,
}

/// The conversion store: groups by id, each its conversions by id.
#[derive(Debug, Clone, Default)]
pub struct ResourceConversions {
    groups: BTreeMap<u32, BTreeMap<u32, ResourceConversionRow>>,
}

impl ResourceConversions {
    /// `FUN_1404ab490` over the tables: the conversions, and the groups as (`ID`, `resourceConversionId00..05`).
    pub fn new(rows: Vec<ResourceConversionRow>, groups: Vec<(u32, [u32; 6])>) -> ResourceConversions {
        let mut by_id = BTreeMap::new();
        for r in rows.into_iter().filter(|r| r.id != 0 && r.source_count != 0 && r.target_count != 0) {
            by_id.entry(r.id).or_insert(r);
        }
        let mut out = BTreeMap::new();
        for (id, members) in groups {
            if id == 0 || out.contains_key(&id) {
                continue;
            }
            let mut kind = None;
            let mut group = BTreeMap::new();
            for m in members.into_iter().filter(|&m| m != 0) {
                let Some(r) = by_id.get(&m) else { continue };
                if *kind.get_or_insert(r.kind) != r.kind {
                    continue;
                }
                group.insert(r.id, r.clone());
            }
            if !group.is_empty() {
                out.insert(id, group);
            }
        }
        ResourceConversions { groups: out }
    }

    /// A group's conversions in id order.
    pub fn group(&self, id: u32) -> impl Iterator<Item = &ResourceConversionRow> {
        self.groups.get(&id).into_iter().flat_map(|g| g.values())
    }
}

impl Units {
    /// Sets the conversion store.
    pub fn with_resource_conversions(mut self, conversions: ResourceConversions) -> Units {
        self.resource_conversions = conversions;
        self
    }

    /// `FUN_1404ab2b0` for a currency conversion: the player's `sourceId` currency less its remainder by
    /// `sourceCount`, 0 unless positive.
    fn available_count(&self, r: &ResourceConversionRow) -> i32 {
        if r.kind != TYPE_CURRENCY {
            return 0;
        }
        let held = if (1..=14).contains(&r.source_id) { self.wallet().currency(r.source_id as i32) as i64 } else { 0 };
        let n = held - held % i64::from(r.source_count.max(1));
        if n > 0 { n as i32 } else { 0 }
    }
}

/// `MatrixWindow:GetResourceConversions` (`FUN_1406ecd40`).
pub(crate) fn resource_conversions(lua: &Lua) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let groups = u.formulas().row(MATRIX_GROUPS_FORMULA).map(|f| [f.ints[0], f.ints[1], f.ints[2], f.ints[3]]);
    let data = crate::money::currency_data(lua);
    for group in groups.unwrap_or_default().into_iter().filter(|&g| g != 0) {
        for r in u.resource_conversions.group(group) {
            if r.kind != TYPE_CURRENCY {
                continue;
            }
            let Some(surcharge) = data.account_currencies.get(&r.surcharge_id).filter(|_| r.surcharge_id != 0) else {
                continue;
            };
            if r.surcharge_count == 0 {
                continue;
            }
            let t = lua.create_table()?;
            t.set("idConversion", r.id)?;
            t.set("idSource", r.source_id)?;
            t.set("monSource", Money { amount: r.source_count.into(), ..Money::new(r.source_id as i32) })?;
            t.set("idTarget", r.target_id)?;
            t.set("monTarget", Money { amount: r.target_count.into(), ..Money::new(r.target_id as i32) })?;
            t.set("surchargeSprite", surcharge.icon.as_str())?;
            t.set("surchargeTooltip", data.texts.get(&surcharge.text_id).map_or("", String::as_str))?;
            t.set(
                "monSurcharge",
                Money { amount: r.surcharge_count.into(), account_currency: r.surcharge_id as i32, ..Money::new(1) },
            )?;
            t.set("nSourceCount", r.source_count)?;
            t.set("nAvailableCount", u.available_count(r))?;
            t.set("eType", r.kind)?;
            t.set("nTargetCount", r.target_count)?;
            list.raw_push(t)?;
        }
    }
    Ok(list)
}
