//! `GameLib.SetSharedChallengePreference`: the player preference the server keeps, and
//! `GameLib.RefreshCustomTelegraphColors`.
//!
//! `SetSharedChallengePreference(e)` (`FUN_1407055b0`) reads its argument as an integer (`FUN_140056d60`) and sends
//! 0x012B SetPlayerPreferenceOption `{ option_type: 1, value }` (`FUN_1403f4900(world, 299, ..)`,
//! `spec/protocol/0x012B-SetPlayerPreferenceOption.md`). It keeps nothing itself and returns nothing.
//!
//! `RefreshCustomTelegraphColors()` (`FUN_140705f70`) has the client read the player's own telegraph colours
//! (`spell.custom1*TelegraphColor*`, `spell.custom2*`) again (`FUN_140549270`). Our client reads them whenever one of
//! them changes, so there is nothing left to do.

use mlua::{Lua, Table};
use openstar_wire::SetPlayerPreferenceOption;

use crate::unit::{units, ClientRequest};

/// 0x012B's `option_type` for the shared-challenge preference.
pub const SHARED_CHALLENGE_OPTION: u32 = 1;

/// Adds `SetSharedChallengePreference` and `RefreshCustomTelegraphColors` to `GameLib`.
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
    t.set("RefreshCustomTelegraphColors", lua.create_function(|_, ()| Ok(()))?)?;
    Ok(())
}
