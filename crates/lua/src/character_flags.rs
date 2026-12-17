//! The local player's character flags (`world + 0x6328`) and `GameLib`'s duel-request natives over them.
//!
//! - 0x00FE CharacterFlagsUpdate (inline in the world dispatcher at `0x1403ef871`,
//!   `spec/protocol/0x00FE-CharacterFlagsUpdate.md`) stores the flags and fires `CharacterFlagsUpdated()`.
//! - `IsIgnoringDuelRequests()` (`0x140701260`) is bit 3 (`0x08`).
//! - `SetIgnoreDuelRequests(bIgnore)` (`FUN_140701290`) takes nil, nothing or `false` as "allow" and anything
//!   else as "ignore", and sends 0x0170 SetIgnoreDuelRequests only when that changes bit 3; the flags themselves
//!   change when the server answers with 0x00FE.
//!
//! - `GetGuildHolomarkVisible(eHolomark)` (`FUN_1406f9e90`): holomark 0 and 1 need the integer reward property
//!   `GuildHolomark` (28, object 0, `FUN_1403abfe0`), then are visible while bit 5 / bit 6 is clear; holomark 2 is
//!   visible while bit 7 is clear; any other raises "bad GuildHolomark".
//! - `CanShowGuildHolomark(eHolomark)` (`FUN_1406f9db0`): that property for 0 and 1, true for 2.
//! - `GetGuildHolomarkDistance()` (`0x1406f9fb0`): bit 9.
//! - `ShowGuildHolomark(bLeft, bRight, bBack, bNear)` (`FUN_1406f9c40` -> `FUN_1403cc480`): each argument counts
//!   unless nil, false or missing. The first three are negated into the hide bits 5, 6 and 7, the fourth is bit 9;
//!   0x010C goes out only when that changes the flags, which change when the server answers with 0x00FE.
//!
//! Bit 1 is the friend-request lock (`spec/protocol/0x00B8-FriendshipSetLock.md`); `FriendshipLib` is not built.

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{CharacterFlagsUpdate, SetIgnoreDuelRequests, ShowGuildHolomark};

use crate::unit::{units, ClientRequest, Units};

/// Bit 3: incoming duel requests are refused.
pub const IGNORE_DUELS: u32 = 0x08;
/// Bits 5, 6 and 7: the left, right and back guild holomarks are hidden.
pub const HIDE_HOLOMARKS: [u32; 3] = [0x20, 0x40, 0x80];
/// Bit 9: the guild holomark shows at close camera distance.
pub const HOLOMARK_NEAR: u32 = 0x200;

impl Units {
    /// The character flags (`world + 0x6328`).
    pub fn character_flags(&self) -> u32 {
        self.character_flags.get()
    }

    /// 0x00FE: stores the flags and queues `CharacterFlagsUpdated`.
    pub(crate) fn character_flags_update(&self, m: &CharacterFlagsUpdate) {
        self.character_flags.set(m.character_flags);
        self.fire("CharacterFlagsUpdated", Vec::new());
    }
}

/// `RewardProperty.tbl` 28, which unlocks the left and right holomarks.
const GUILD_HOLOMARK_PROPERTY: u32 = 28;

/// The holomark argument (`FUN_1400f26a0`, an integer, 0 for nil), checked as `FUN_1406f9e90` does.
fn holomark(v: &Value) -> mlua::Result<i64> {
    let n = match v {
        Value::Integer(n) => *n,
        Value::Number(n) => *n as i64,
        _ => 0,
    };
    if !(0..=2).contains(&n) {
        return Err(mlua::Error::runtime("bad argument #1 (bad GuildHolomark)"));
    }
    Ok(n)
}

/// Adds the duel-request and guild holomark natives to `GameLib`.
pub(crate) fn add_character_flag_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetGuildHolomarkVisible",
        lua.create_function(|lua, v: Value| {
            let which = holomark(&v)?;
            let Some(u) = units(lua) else { return Ok(false) };
            let unlocked = which == 2 || u.reward_property_int(GUILD_HOLOMARK_PROPERTY, 0) != 0;
            let hidden = u.character_flags() >> (5 + which) & 1 != 0;
            Ok(unlocked && !hidden)
        })?,
    )?;
    t.set(
        "CanShowGuildHolomark",
        lua.create_function(|lua, v: Value| {
            let which = holomark(&v)?;
            Ok(which == 2 || units(lua).is_some_and(|u| u.reward_property_int(GUILD_HOLOMARK_PROPERTY, 0) != 0))
        })?,
    )?;
    t.set(
        "GetGuildHolomarkDistance",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.character_flags() >> 9 & 1 != 0)))?,
    )?;
    t.set(
        "IsIgnoringDuelRequests",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.character_flags() & IGNORE_DUELS != 0)))?,
    )?;
    t.set(
        "SetIgnoreDuelRequests",
        lua.create_function(|lua, arg: Value| {
            let ignore = !matches!(arg, Value::Nil | Value::Boolean(false));
            if let Some(u) = units(lua) {
                let flags = u.character_flags();
                let wanted = if ignore { flags | IGNORE_DUELS } else { flags & !IGNORE_DUELS };
                if wanted != flags {
                    u.push_request(ClientRequest::IgnoreDuels(SetIgnoreDuelRequests { ignore_duels: ignore }));
                }
            }
            Ok(())
        })?,
    )?;
    t.set(
        "ShowGuildHolomark",
        lua.create_function(|lua, args: MultiValue| {
            let truthy = |i: usize| !matches!(args.get(i), None | Some(Value::Nil) | Some(Value::Boolean(false)));
            let m = ShowGuildHolomark {
                hide_left: !truthy(0),
                hide_right: !truthy(1),
                hide_back: !truthy(2),
                display_near: truthy(3),
            };
            if let Some(u) = units(lua) {
                let flags = u.character_flags();
                let mut wanted = flags & !(HIDE_HOLOMARKS[0] | HIDE_HOLOMARKS[1] | HIDE_HOLOMARKS[2] | HOLOMARK_NEAR);
                for (bit, on) in HIDE_HOLOMARKS.into_iter().zip([m.hide_left, m.hide_right, m.hide_back]) {
                    if on {
                        wanted |= bit;
                    }
                }
                if m.display_near {
                    wanted |= HOLOMARK_NEAR;
                }
                if wanted != flags {
                    u.push_request(ClientRequest::ShowGuildHolomark(m));
                }
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
