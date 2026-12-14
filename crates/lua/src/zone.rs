//! The local player's zone (`world + 0x74ec`), its name (`FUN_14053b190`) and the `SubZoneChanged` event the
//! world's frame update raises when it changes (`FUN_14053a990`).
//!
//! The client works the zone out itself: the controlled unit's terrain query (`FUN_14036d040` with flag 0x2000,
//! `FUN_140388a30`) reads the `WorldZone.tbl` id from the tile cell under it (`.area` `CHNK` bits 28 and 16), and
//! keeps it at `unit + 0x17e8`. The host passes that id to [`Units::set_player_zone`] once a frame.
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
//! **PROVISIONAL / not modelled:** the housing case (world type 2 or 5, names from the residence,
//! `FUN_1405b16c0`), the per-zone name overrides at `world + 0x7560` (phasing, `spec/rules/phasing.md`), the
//! cinematic gate on the delayed event (`world + 0x71a8` / `+0x7198`, `spec/protocol/0x0219`), the forced
//! refresh flag `world + 0x7580`, interior structures' zones (the query's structure list, which takes
//! precedence over the terrain), and the 0x063A ZoneChanged report the movement timer sends.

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

    /// The frame update's zone part (`FUN_14053a990`, module docs) with the controlled unit's zone `zone`.
    pub fn set_player_zone(&self, zone: u32) {
        let clock = self.clock();
        let mut events = Vec::new();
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
    }
}

/// `GetCurrentZoneName` / `GetCurrentSubZoneName` (both `FUN_14050bcd0`): the current zone's name, `""` with no
/// store attached.
pub(crate) fn current_zone_name(lua: &Lua) -> String {
    units(lua).map(|u| u.zone_name(u.zone_state().current)).unwrap_or_default()
}

/// Adds the zone natives to `GameLib`.
pub(crate) fn add_zone_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // `0x1406fb0c0`: world `+0x74ec`, the zone the frame update last took from the player (0 before any).
    t.set(
        "GetCurrentZoneId",
        lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.zone_state().current)))?,
    )?;
    Ok(())
}
