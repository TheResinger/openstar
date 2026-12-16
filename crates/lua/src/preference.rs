//! `GameLib.SetSharedChallengePreference`: the player preference the server keeps.
//!
//! `SetSharedChallengePreference(e)` (`FUN_1407055b0`) reads its argument as an integer (`FUN_140056d60`) and sends
//! 0x012B SetPlayerPreferenceOption `{ option_type: 1, value }` (`FUN_1403f4900(world, 299, ..)`,
//! `spec/protocol/0x012B-SetPlayerPreferenceOption.md`). It keeps nothing itself and returns nothing.

use mlua::{Lua, Table};
use openstar_wire::SetPlayerPreferenceOption;

use crate::unit::{units, ClientRequest};

/// 0x012B's `option_type` for the shared-challenge preference.
pub const SHARED_CHALLENGE_OPTION: u32 = 1;

/// Adds `SetSharedChallengePreference` to `GameLib`.
pub(crate) fn add_preference_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "SetSharedChallengePreference",
        lua.create_function(|lua, value: f64| {
            if let Some(u) = units(lua) {
                let value = value as i64 as i32 as u32;
                u.push_request(ClientRequest::PlayerPreference(SetPlayerPreferenceOption {
                    option_type: SHARED_CHALLENGE_OPTION,
                    value,
                }));
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
