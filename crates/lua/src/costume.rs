//! `CostumesLib` (preloaded): so far the costume slot natives the character window reads.
//!
//! - `GetCostumeIndex` (`0x1407632c0`): the active slot `world + 0xa40` plus 1, so 0 for none. 0x025E
//!   CharacterInitialize sets it from `+0xd8` (`spec/protocol/0x025E-CharacterInitialize.md`).
//! - `GetCostumeCount` (`0x140763220`): the character's reward property `CostumeSlots` (11, object 0) from 0x092C,
//!   when it is an integer, else 0 (`crate::reward_property`).
//! - `GetCostumeMaxCount([nTier])` (`FUN_140763130`): the static property `CostumeSlots` at that tier (the highest
//!   when omitted, and clamped to it), counting entitlements (`FUN_140436d70`), when it is an integer, else 0.
//!
//! **PROVISIONAL**: the slot before 0x025E is taken as none (-1). `SetCostumeIndex` (0x0256) and the costume
//! records (0x00D9 CostumeList, 0x00D8 CostumeUpdate) are not built yet.

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::units;

/// `RewardProperty.tbl` 11, `CostumeSlots`.
pub const COSTUME_SLOTS: u32 = 11;

/// `CostumesLib`.
pub struct CostumesLib;

impl ApiModule for CostumesLib {
    fn name(&self) -> &'static str {
        "CostumesLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CostumesLib")?;
        t.set(
            "GetCostumeIndex",
            lua.create_function(|lua, ()| {
                let index = units(lua).map_or(-1, |u| u.costume_index.get());
                Ok(i64::from(index) + 1)
            })?,
        )?;
        t.set(
            "GetCostumeCount",
            lua.create_function(|lua, ()| {
                Ok(units(lua).map_or(0, |u| u.reward_property_int(COSTUME_SLOTS, 0)))
            })?,
        )?;
        t.set(
            "GetCostumeMaxCount",
            lua.create_function(|lua, tier: Value| {
                let max = crate::account_item::PREMIUM_TIER_MAX;
                // FUN_140763130: a number argument (`FUN_140056d60`, unsigned) when given, clamped to the highest.
                let tier = match tier {
                    Value::Integer(n) => n as u32,
                    Value::Number(n) => n as i64 as u32,
                    _ => max,
                };
                let value = units(lua)
                    .and_then(|u| u.static_reward_property(tier, COSTUME_SLOTS, 0, true))
                    .map_or(0, |(kind, v)| if kind == 1 { v } else { 0 });
                Ok(value)
            })?,
        )?;
        Ok(t)
    }
}
