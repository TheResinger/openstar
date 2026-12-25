//! The local player's zone (`world + 0x74ec`), its name (`FUN_14053b190`), its PvP rules (`FUN_1403c9210`,
//! `GameLib.GetCurrentZonePvpRules`) and the `SubZoneChanged` event the world's frame update raises when it changes
//! (`FUN_14053a990`).
//!
//! The client works the zone out itself: the controlled unit's terrain query (`FUN_14036d040` with flag 0x2000,
//! `FUN_140388a30`) reads the `WorldZone.tbl` id from the tile cell under it (`.area` `CHNK` bits 28 and 16), and
//! keeps it at `unit + 0x17e8`. The host passes that id to [`Units::set_player_zone`] once a frame.
//! In a building's room the zone is the room's where it has one (`FUN_1402d1210`, `spec/rules/structure-i3.md` §4), which
//! the window client asks first (`WorldSession::player_zone`); the headless one, which reads no rooms, does not.
//!
//! **Frame update (`FUN_14053a990`).** When the unit's zone differs from `world + 0x74ec`, the client stores it
//! there and as the pending zone (`+0x74e8`) with the time (`+0x74f0`). If the name the old zone resolved to
//! equals the new one's (`FUN_14018e220`, a wide `strcmp`), `SubZoneChanged(idZone, "")` fires at once and
//! nothing is pending. Otherwise, on a later frame more than 500 ms after the change, it fires
//! `SubZoneChanged(idPending, strCurrentName)` and clears the pending zone.
//!
//! **Names (`FUN_14053b190`).** From the current zone up its `parentZoneId` chain, the first row whose
//! `localizedTextIdName` gives a non-empty text; `""` when none does.
//!
//! **PvP rules (`FUN_1403c9210`).** The first non-zero `WorldZone.tbl` `zonePvpRulesEnum` from the current zone
//! up its parent chain. With none, `Pvp` (4) when the local player's PvP flags (`unit + 0x15a8`, from 0x0262 and
//! 0x08BD) have bit 0 (`FUN_1403b48b0`, [`Units::is_pvp_flagged`]) and bit 1 set, else `None` (0).
//!
//! **PvP flag info (`GameLib.GetPvpFlagInfo`, `FUN_140700cc0`).** `bIsFlagged` is the player's bit 0 (false with no
//! player), `bIsForced` its bit 1 (true with no player), `bIsInCrossFactionGroup` the primary group's flag 0x100
//! (`world + 0x6c50`, `+0x08`), and `nCooldown` the seconds left of the unflag countdown (`world + 0x6de8`, a client
//! tick): 0x013E PvpFlagCooldownSet starts it at now + `cooldown_ms`, 0x013D PvpFlagCooldownClear and a 0x08BD that
//! unflags the local player (`FUN_1403ddc60`) end it, and the native itself clears it when the player is not
//! flagged or the tick has passed. 0x013E / 0x013D fire `UnitPvpFlagsChanged(player)`. **PROVISIONAL:** with no
//! player unit they fire nothing here; 0x08BD's flagging alert (`FUN_140051af0(0, 0xae)`) and sound
//! (`FUN_140437a10(.., 0x18e, ..)`) are not raised.
//!
//! **PROVISIONAL / not modelled:** the housing case (world type 2 or 5, names from the residence,
//! `FUN_1405b16c0`), the per-zone name overrides at `world + 0x7560` (phasing, `spec/rules/phasing.md`), the
//! cinematic gate on the delayed event (`world + 0x71a8` / `+0x7198`, `spec/protocol/0x0219`), the forced
//! refresh flag `world + 0x7580`, and the 0x063A ZoneChanged report the movement timer sends.

use std::collections::HashMap;

use mlua::{Lua, Table};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// One `WorldZone.tbl` row as the name lookup reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneRow {
    /// `localizedTextIdName` (`+0x04`) as text, empty for none.
    pub name: String,
    /// `parentZoneId` (`+0x08`).
    pub parent: u32,
    /// `zonePvpRulesEnum` (`+0x20`, `GameLib.CodeEnumZonePvpRules`).
    pub pvp_rules: u32,
    /// `worldLocation2IdExit` (`+0x18`), where a quest direction leads out of the zone (`crate::quest_direction`).
    pub exit: u32,
    /// `flags` (`+0x1c`).
    pub flags: u32,
}

/// The world's zone fields.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ZoneState {
    /// `world + 0x74ec`.
    pub current: u32,
    /// `world + 0x74e8`: the zone whose `SubZoneChanged` is still to fire, 0 for none.
    pub pending: u32,
    /// `world + 0x74f0`: the client clock at the last change.
    pub changed_ms: u32,
}

/// The delay before the pending `SubZoneChanged` fires (`FUN_14053a990`: `0 < now - changed - 500`).
const SUBZONE_DELAY_MS: i32 = 500;
/// `unit + 0x15a8` bit 0 (`bIsFlagged`) and bit 1 (`bIsForced`), from 0x08BD UnitPvpFlagsUpdate.
pub const PVP_FLAGGED: u32 = 1;
pub const PVP_FORCED: u32 = 2;
/// `GameLib.CodeEnumZonePvpRules.Pvp`.
const ZONE_PVP_RULES_PVP: u32 = 4;
/// A bound on the parent walk; the client's has none.
const MAX_ZONE_DEPTH: usize = 64;

impl Units {
    /// Adds the `WorldZone.tbl` rows, by `ID`.
    pub fn with_world_zones(mut self, rows: HashMap<u32, ZoneRow>) -> Units {
        self.world_zones = rows;
        self
    }

    /// The player's zone and the pending event.
    pub fn zone_state(&self) -> ZoneState {
        *self.zone.borrow()
    }

    /// The name of `zone` (`FUN_14053b190`): the first non-empty name up its parent chain, else `""`.
    pub fn zone_name(&self, zone: u32) -> String {
        let mut z = zone;
        for _ in 0..MAX_ZONE_DEPTH {
            let Some(row) = self.world_zones.get(&z) else { break };
            if !row.name.is_empty() {
                return row.name.clone();
            }
            z = row.parent;
            if z == 0 {
                break;
            }
        }
        String::new()
    }

    /// The current zone's PvP rules (`FUN_1403c9210`): the first non-zero `zonePvpRulesEnum` from the current zone
    /// (`world + 0x74ec`) up its parent chain; failing that, `Pvp` (4) when the player is flagged (`unit + 0x15a8`
    /// bit 0, `FUN_1403b48b0`) and forced (bit 1), else `None` (0).
    pub fn zone_pvp_rules(&self) -> u32 {
        let mut row = self.world_zones.get(&self.zone_state().current);
        for _ in 0..MAX_ZONE_DEPTH {
            let Some(r) = row else { break };
            if r.pvp_rules != 0 {
                return r.pvp_rules;
            }
            row = self.world_zones.get(&r.parent);
        }
        let flags = self.player().and_then(|id| self.get(id)).map_or(0, |u| u.pvp_flags);
        if flags & PVP_FLAGGED != 0 && flags & PVP_FORCED != 0 {
            ZONE_PVP_RULES_PVP
        } else {
            0
        }
    }

    /// 0x013E (`cooldown_ms`) / 0x013D (`None`): the unflag countdown's end tick (`world + 0x6de8`), then
    /// `UnitPvpFlagsChanged(player)`.
    pub(crate) fn pvp_cooldown_set(&self, cooldown_ms: Option<u32>) {
        self.pvp_cooldown_until.set(cooldown_ms.map_or(0, |ms| self.clock().wrapping_add(ms)));
        if let Some(id) = self.player() {
            self.fire("UnitPvpFlagsChanged", vec![EventArg::Unit(id)]);
        }
    }

    /// `nCooldown` of `GetPvpFlagInfo` (`FUN_140700cc0`): the whole seconds until the unflag countdown ends while the
    /// player is flagged; otherwise 0, and the countdown is cleared, as the native does.
    pub fn pvp_cooldown_secs(&self) -> u32 {
        let until = self.pvp_cooldown_until.get();
        if until == 0 {
            return 0;
        }
        let now = self.clock();
        let flagged = self.player().and_then(|id| self.get(id)).is_some_and(|u| u.pvp_flags & PVP_FLAGGED != 0);
        if flagged && now <= until {
            return (until - now) / 1000;
        }
        self.pvp_cooldown_until.set(0);
        0
    }

    /// `FUN_1403b5ea0`: the ms left of the unflag countdown while the player is flagged and it has not passed;
    /// otherwise 0, and a countdown that was set is cleared.
    fn pvp_cooldown_remaining_ms(&self) -> u32 {
        let until = self.pvp_cooldown_until.get();
        if until == 0 {
            return 0;
        }
        let now = self.clock();
        let flagged = self.player().and_then(|id| self.get(id)).is_some_and(|u| u.pvp_flags & PVP_FLAGGED != 0);
        if flagged && now <= until {
            return until - now;
        }
        self.pvp_cooldown_until.set(0);
        0
    }

    /// The frame update's zone part (`FUN_14053a990`, module docs) with the controlled unit's zone `zone`.
    pub fn set_player_zone(&self, zone: u32) {
        let clock = self.clock();
        let mut events = Vec::new();
        let changed = zone != self.zone.borrow().current;
        {
            let mut st = self.zone.borrow_mut();
            if zone != st.current {
                let old_name = self.zone_name(st.current);
                st.current = zone;
                st.pending = zone;
                st.changed_ms = clock;
                if old_name == self.zone_name(zone) {
                    if st.pending != 0 {
                        events.push((st.pending, String::new()));
                    }
                    st.pending = 0;
                }
            }
            if st.pending != 0 && (clock.wrapping_sub(st.changed_ms) as i32) - SUBZONE_DELAY_MS > 0 {
                events.push((st.pending, self.zone_name(st.current)));
                st.pending = 0;
            }
        }
        for (id, name) in events {
            self.fire("SubZoneChanged", vec![EventArg::Int(id.into()), EventArg::Str(name)]);
        }
        // FUN_14043b3f0: the communicator's zone scan.
        if changed {
            self.communicator_zone_changed(zone);
        }
    }
}

/// `GetCurrentZoneName` / `GetCurrentSubZoneName` (both `FUN_14050bcd0`): the current zone's name, `""` with no
/// store attached.
pub(crate) fn current_zone_name(lua: &Lua) -> String {
    units(lua).map(|u| u.zone_name(u.zone_state().current)).unwrap_or_default()
}

/// Adds the zone natives to `GameLib`.
impl Units {
    /// `FUN_1403c9450`: whether zone `zone` is `outer` or lies in it, following `zone`'s `parentZoneId` chain in
    /// `WorldZone.tbl` until a row is missing. The client would loop forever on a cycle; here a chain longer than
    /// the table ends the walk.
    pub fn is_zone_in_zone(&self, zone: u32, outer: u32) -> bool {
        if zone == outer {
            return true;
        }
        let mut id = zone;
        for _ in 0..=self.world_zones.len() {
            let Some(row) = self.world_zones.get(&id) else { return false };
            if id == outer {
                return true;
            }
            id = row.parent;
        }
        false
    }
}

pub(crate) fn add_zone_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // `FUN_1406faf60`: `FUN_1403c9450(zone, outer)`, the arguments read as numbers (0 otherwise).
    t.set(
        "IsZoneInZone",
        lua.create_function(|lua, (zone, outer): (mlua::Value, mlua::Value)| {
            let (zone, outer) = (crate::quest_log::number_arg(&zone), crate::quest_log::number_arg(&outer));
            Ok(units(lua).is_some_and(|u| u.is_zone_in_zone(zone, outer)))
        })?,
    )?;
    // `FUN_1406fae20` -> `FUN_1403c92e0`: whether the current zone (world `+0x74ec`) is the argument or lies in it,
    // walking `parentZoneId` from the current zone's row; the argument read as a number (0 otherwise).
    t.set(
        "IsInWorldZone",
        lua.create_function(|lua, zone: mlua::Value| {
            let zone = crate::quest_log::number_arg(&zone);
            Ok(units(lua).is_some_and(|u| u.is_zone_in_zone(u.zone_state().current, zone)))
        })?,
    )?;
    // `0x1406fb0c0`: world `+0x74ec`, the zone the frame update last took from the player (0 before any).
    t.set(
        "GetCurrentZoneId",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.zone_state().current)))?,
    )?;
    // `0x1406fb0f0` -> `FUN_1403c9210` (`Units::zone_pvp_rules`), 0 with no store attached.
    t.set(
        "GetCurrentZonePvpRules",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.zone_pvp_rules())))?,
    )?;
    // FUN_140700c70: the player (world `+0x78`) is PvP flagged (`FUN_1403b48b0`, `Units::is_pvp_flagged`); false
    // with no player.
    t.set(
        "IsPvpFlagged",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.player().is_some_and(|p| u.is_pvp_flagged(p)))))?,
    )?;
    // FUN_140701090: with a player not forced into PvP, 0x0173 asks to unflag (false) when the player is flagged
    // and no unflag countdown runs, and to flag (or cancel the countdown) otherwise.
    // **PROVISIONAL:** two more gates are not modelled and taken as passing: the player unit's `+0x2ac` being 0,
    // and `FUN_1405fd420` (a count over `DAT_140c65b80`'s entries) being 0.
    t.set(
        "TogglePvpFlags",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(()) };
            let Some(flags) = u.player().and_then(|id| u.get(id)).map(|p| p.pvp_flags) else { return Ok(()) };
            if flags & PVP_FORCED != 0 {
                return Ok(());
            }
            let unflag = flags & PVP_FLAGGED != 0 && u.pvp_cooldown_remaining_ms() == 0;
            let m = openstar_wire::TogglePvpFlags { enable_pvp: !unflag };
            u.push_request(crate::unit::ClientRequest::TogglePvpFlags(m));
            Ok(())
        })?,
    )?;
    // `FUN_140700cc0`: see the module docs.
    t.set(
        "GetPvpFlagInfo",
        lua.create_function(|lua, ()| {
            let u = units(lua);
            let flags = u.as_ref().and_then(|u| u.player().and_then(|id| u.get(id)).map(|p| p.pvp_flags));
            let t = lua.create_table()?;
            t.set("bIsFlagged", flags.is_some_and(|f| f & PVP_FLAGGED != 0))?;
            t.set("bIsForced", flags.is_none_or(|f| f & PVP_FORCED != 0))?;
            t.set("nCooldown", u.as_ref().map_or(0, |u| u.pvp_cooldown_secs()))?;
            let cross = u.as_ref().is_some_and(|u| {
                u.groups().primary.as_ref().is_some_and(|g| g.flags & crate::group::FLAG_CROSS_FACTION != 0)
            });
            t.set("bIsInCrossFactionGroup", cross)?;
            Ok(t)
        })?,
    )?;
    Ok(())
}
