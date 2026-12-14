//! The local player's character flags (`world + 0x6328`) and `GameLib`'s duel-request natives over them.
//!
//! - 0x00FE CharacterFlagsUpdate (inline in the world dispatcher at `0x1403ef871`,
//!   `spec/protocol/0x00FE-CharacterFlagsUpdate.md`) stores the flags and fires `CharacterFlagsUpdated()`.
//! - `IsIgnoringDuelRequests()` (`0x140701260`) is bit 3 (`0x08`).
//! - `SetIgnoreDuelRequests(bIgnore)` (`FUN_140701290`) takes nil, nothing or `false` as "allow" and anything
//!   else as "ignore", and sends 0x0170 SetIgnoreDuelRequests only when that changes bit 3; the flags themselves
//!   change when the server answers with 0x00FE.
//!
//! Bit 1 is the friend-request lock (`spec/protocol/0x00B8-FriendshipSetLock.md`); `FriendshipLib` is not built.

use mlua::{Lua, Table, Value};
use openstar_wire::{CharacterFlagsUpdate, SetIgnoreDuelRequests};

use crate::unit::{units, ClientRequest, Units};

/// Bit 3: incoming duel requests are refused.
pub const IGNORE_DUELS: u32 = 0x08;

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

/// Adds `IsIgnoringDuelRequests` and `SetIgnoreDuelRequests` to `GameLib`.
pub(crate) fn add_character_flag_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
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
    Ok(())
}
