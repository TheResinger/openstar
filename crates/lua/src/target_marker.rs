//! `GameLib`'s target marker natives, over `TargetMarker.tbl` and the primary group's marks ([`crate::group`]).
//!
//! **`GetAvailableTargetMarkers()`** (`FUN_140701a20`): `{ [ID] = bool }` for every `TargetMarker.tbl` row, in table
//! order. The unit is the one the primary group's first mark with that marker holds (`group + 0x70` / `+0x78`), or 0
//! with no group or no such mark; the marker is available when that unit is not known (`FUN_1403d90d0`) or is dead
//! (`unit + 0x250`).
//!
//! **`GetTargetMarkerIcon(nId)`** (`FUN_140701880`): the row's `iconPath` (`FUN_140240f80` finds it), "" without one.
//!
//! **`ClearAllTargetMarkers()`** (`FUN_140701950`): `FUN_1406020b0(mgr, ID, 0)` for every row, which with a primary
//! group whose own member row (`FUN_140605380` position 0) can mark (flag 0x2000, `GroupLib.SetCanMark`) sends
//! 0x0432 GroupSetTargetMarker `{ marker, unit 0 }`. The marks themselves change when the server answers with 0x045B.

use mlua::{Lua, Table, Value};
use openstar_wire::GroupSetTargetMarker;

use crate::group::member_at;
use crate::unit::{units, ClientRequest, Units};

/// The member flag `GroupLib.SetCanMark` sets (`0x140743b20`).
const MEMBER_CAN_MARK: u32 = 0x2000;

/// One `TargetMarker.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetMarkerRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `iconPath` (`+0x08`).
    pub icon: String,
}

impl Units {
    /// Attaches `TargetMarker.tbl`, in table order.
    pub fn with_target_markers(mut self, rows: Vec<TargetMarkerRow>) -> Units {
        self.target_markers = rows;
        self
    }

    /// `FUN_140701a20`'s value for one marker: its mark's unit is unknown or dead.
    pub fn target_marker_available(&self, marker: u32) -> bool {
        let unit = {
            let groups = self.groups();
            groups
                .primary
                .as_ref()
                .and_then(|g| g.marks.iter().find(|(m, _)| *m == marker).map(|(_, u)| *u))
                .unwrap_or(0)
        };
        self.get(unit).is_none_or(|s| s.dead)
    }

    /// `FUN_140701950`: a 0x0432 clearing each marker, when the player may mark in the primary group.
    pub fn clear_all_target_markers(&self) {
        let can_mark = {
            let groups = self.groups();
            groups
                .primary
                .as_ref()
                .and_then(|g| member_at(g, groups.me, 0))
                .is_some_and(|(_, m, _)| m.flags & MEMBER_CAN_MARK != 0)
        };
        if !can_mark {
            return;
        }
        for row in &self.target_markers {
            self.push_request(ClientRequest::GroupSetTargetMarker(GroupSetTargetMarker {
                marker_id: row.id,
                unit_id: 0,
            }));
        }
    }
}

pub(crate) fn add_target_marker_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140701a20 (module docs); empty with no store attached.
    t.set(
        "GetAvailableTargetMarkers",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            if let Some(u) = units(lua) {
                for row in &u.target_markers {
                    out.raw_set(row.id, u.target_marker_available(row.id))?;
                }
            }
            Ok(out)
        })?,
    )?;
    // FUN_140701880: the row's icon, "" without one.
    t.set(
        "GetTargetMarkerIcon",
        lua.create_function(|lua, id: Value| {
            // `lua_tointeger`: numbers and numeric strings, 0 otherwise.
            let id = match id {
                Value::Integer(i) => i,
                Value::Number(n) => n as i64,
                Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
                _ => 0,
            };
            let icon = units(lua).and_then(|u| {
                u.target_markers.iter().find(|r| i64::from(r.id) == id).map(|r| r.icon.clone())
            });
            Ok(icon.unwrap_or_default())
        })?,
    )?;
    // FUN_140701950 (module docs).
    t.set(
        "ClearAllTargetMarkers",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.clear_all_target_markers();
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
