//! The character's reward properties (`world + 0x1bf8`, the tree at `world + 0x1c00`) from 0x092C RewardProperties
//! (`spec/protocol/0x092C-RewardProperties.md`), and `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`), which reads
//! one of them.
//!
//! 0x092C upserts each entry by `(property_id, object_id)` and never removes one. `FUN_1403ac060` reads a property
//! as a float: the stored value when its `value_type` is 0 or 2, else (and when absent) 1.0.
//!
//! **PROVISIONAL / not modelled:** the modifier breakdowns, the deferred `UpdateRewardProperties(tChanged)` event
//! (`FUN_1404297c0`) and the integer readers. `nWeeklyBonusEarned` is the account item manager's `+0x168`
//! (`*(DAT_140c635f0 + 0x15d0)`), which 0x096F sets (`spec/protocol/_STORE.md`); that message has no spec yet, so
//! it is 0 here.

use std::collections::BTreeMap;

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, RewardProperties};

use crate::unit::{units, Units};

/// `RewardProperty.tbl` 14, `Trading`.
pub const TRADING: u32 = 14;
/// `RewardProperty.tbl` 33, `OmnibitCap`: the weekly Omnibit cap's multiplier.
pub const OMNIBIT_CAP: u32 = 33;
/// `GameFormula.tbl` row whose `dataint0` is the weekly Omnibit cap (`FUN_140006ac0`, `0x4e3`).
const OMNIBIT_CAP_FORMULA: u32 = 0x4e3;

/// The stored properties: `(property_id, object_id)` to `(value_type, value)`.
pub type RewardPropertyMap = BTreeMap<(u32, u32), (u8, u32)>;

impl Units {
    /// 0x092C (`FUN_1403ab820`): upserts every entry.
    fn reward_properties_update(&self, m: &RewardProperties) {
        let mut props = self.reward_properties.borrow_mut();
        for e in &m.entries {
            props.insert((u32::from(e.property_id), e.object_id), (e.value_type, e.value));
        }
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

/// Adds `GetOmnibitsBonusInfo` to `GameLib`.
pub(crate) fn add_reward_property_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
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
    Ok(())
}
