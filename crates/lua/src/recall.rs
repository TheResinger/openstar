//! `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand`: the recall the Recall button uses, and the stuck
//! dialog's recalls (`GetStuckCooldowns`, `SupportStuck`).
//!
//! The game object keeps it at `+0x7548`, 18 (`CodeEnumRecallCommand.BindPoint`) from its set-up
//! (`FUN_1403e1400`, `0x1403e3248`). `SetDefaultRecallCommand(e)` (`FUN_1406fbed0`) stores a value only if it is
//! one of the recall commands (mask `0x302c0000`: 18 BindPoint, 19 House, 21 Warplot, 28 Illium, 29 Thayd) and
//! returns nothing; `GetDefaultRecallCommand()` (`FUN_1406fbf10`) returns it. The key binding that recalls
//! (`FUN_1404d7a10` case `0x98`) runs the command stored here.
//!
//! The bind point (`world + 0x1694`, `spec/protocol/0x016D-BindPointSet.md`) comes from 0x025E
//! CharacterInitialize `+0xd4` (`FUN_1403b5f80`) and 0x016D BindPointSet (`FUN_1403cbb10`).
//! `HasBindPoint()` (`FUN_1406fbe80`) is whether `BindPoint.tbl` has that row (`FUN_1401ed460`).
//! `GetBindPoint()` (`FUN_1406fbcf0`) renders text 173882 (`0x2a73a`, `$?b/$bindpoint/Unbound/;`) with the
//! world's text variables. **PROVISIONAL**: that conditional is read as "the bind point's name
//! (`BindPoint.localizedTextId`) when there is one, else `Unbound`"; the formatter (`FUN_1400b7660` over
//! `PTR_FUN_140b69230`) is not traced.

use std::cell::Cell;
use std::rc::Rc;

use std::collections::HashMap;

use mlua::{Lua, Table};

use crate::unit::{units, ClientRequest, Units};

/// The text `GetBindPoint` renders.
pub const BIND_POINT_TEXT: u32 = 173_882;

/// `GetStuckCooldowns`' recall spells by `SupportStuckAction` (1 RecallBind, 2 RecallHouse, 3 RecallDeath): the
/// `GameFormula` row whose `dataint0` names the spell, and the spell when the row is missing (`FUN_140700480`).
pub const STUCK_SPELLS: [(u32, u32); 3] = [(0x3cb, 0xc2d9), (0x3cc, 0xc2da), (0x3e2, 0xcd61)];

/// The value at start-up: `BindPoint`.
pub const DEFAULT_RECALL: u32 = 18;

/// Whether `FUN_1406fbed0` accepts `command`.
pub fn is_recall_command(command: u32) -> bool {
    command < 0x1e && (0x302c_0000u32 >> command) & 1 != 0
}

impl Units {
    /// `GameLib.SupportStuck(eAction)` (`FUN_140700450` -> `FUN_14053bcc0`, `spec/protocol/0x0831-SupportStuck.md`):
    /// for actions 1..3, the action's recall spell (`FUN_14053bfc0`: [`STUCK_SPELLS`]), a local cast begun with the
    /// next client cast id (as [`Units::request_cast`]), and 0x0831 `{ support_action, client_cast_id }` queued.
    /// Returns whether it was queued.
    ///
    /// **PROVISIONAL**: the local cast check (`FUN_1403988d0`) is taken to pass whenever there is a player and the
    /// spell has a `Spell4` row; its failures (the `FUN_1403a12a0` error, the confirm dialog at `world + 0x6648`
    /// = 10) are not modelled. For action 3 the client first looks for a death-recall override in the player's
    /// `+0x1608` list (`GameFormula` 0x3e2); not modelled.
    pub fn support_stuck(&self, action: i64) -> bool {
        let Some(&(row, fallback)) = usize::try_from(action - 1).ok().and_then(|i| STUCK_SPELLS.get(i)) else {
            return false;
        };
        if self.player().is_none() {
            return false;
        }
        let spell = self.formulas().int(row, 0, fallback);
        if spell == 0 || self.spells().get(spell).is_none() {
            return false;
        }
        let client_cast_id = self.next_cast_id.get().wrapping_add(1);
        self.next_cast_id.set(client_cast_id);
        self.begin_own_cast(client_cast_id, spell, 0);
        self.push_request(ClientRequest::SupportStuck(openstar_wire::SupportStuck {
            action: action as u8,
            client_cast_id,
        }));
        true
    }

    /// `BindPoint.tbl`: each row's name (`localizedTextId`) by `ID`.
    pub fn with_bind_points(mut self, rows: HashMap<u32, String>) -> Units {
        self.bind_points = rows;
        self
    }

    /// The player's bind point (`world + 0x1694`), 0 when unbound.
    pub fn bind_point(&self) -> u32 {
        self.bind_point.get()
    }

    /// The bind point's row name, `None` when there is no such row.
    pub(crate) fn bind_point_name(&self) -> Option<&str> {
        self.bind_points.get(&self.bind_point.get()).map(String::as_str)
    }
}

/// Renders `$?<v>/<then>/<else>/;` (the shape of text 173882): `then` with `$bindpoint` replaced by `name` when
/// there is one, otherwise `else`. Text of another shape is returned as it is.
fn render_bind_point(format: &str, name: Option<&str>) -> String {
    let Some(body) = format.strip_prefix("$?").and_then(|r| r.split_once('/')).map(|(_, r)| r) else {
        return format.to_string();
    };
    let parts: Vec<&str> = body.splitn(3, '/').collect();
    match (parts.as_slice(), name) {
        ([then, _, rest], Some(n)) if rest.starts_with(';') => then.replace("$bindpoint", n),
        ([_, other, rest], None) if rest.starts_with(';') => other.to_string(),
        _ => format.to_string(),
    }
}

/// Adds the two natives to `GameLib`, over one stored command.
pub(crate) fn add_recall_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    let command = Rc::new(Cell::new(DEFAULT_RECALL));
    let get = command.clone();
    t.set("GetDefaultRecallCommand", lua.create_function(move |_, ()| Ok(get.get()))?)?;
    t.set(
        "SetDefaultRecallCommand",
        lua.create_function(move |_, value: f64| {
            // `luaL_checkinteger`, then compared unsigned: a negative command is refused.
            let value = value as i64 as i32 as u32;
            if is_recall_command(value) {
                command.set(value);
            }
            Ok(())
        })?,
    )?;
    // FUN_140700480: `{ [action] = { fCooldownPercent, fCooldownTime } }` for actions 1..3, each over its recall
    // spell's cooldown (`FUN_1405650e0`): the fraction gone (`1 - remaining / duration`) and the seconds left, both
    // 0 without a cooldown, a player or a spell.
    t.set(
        "GetStuckCooldowns",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let u = units(lua);
            for (action, (row, fallback)) in (1..).zip(STUCK_SPELLS) {
                let (remaining, duration) = match &u {
                    Some(u) if u.player().is_some() => {
                        let spell = u.formulas().int(row, 0, fallback);
                        if spell == 0 { (0, 0) } else { u.spell_cooldown(spell) }
                    }
                    _ => (0, 0),
                };
                let t = lua.create_table()?;
                let percent = if remaining == 0 { 0.0 } else { 1.0 - remaining as f32 / duration as f32 };
                t.set("fCooldownPercent", f64::from(percent))?;
                t.set("fCooldownTime", f64::from(remaining as f32 * 0.001))?;
                out.raw_set(action, t)?;
            }
            Ok(out)
        })?,
    )?;
    // FUN_140700450: `luaL_checkinteger`, then `Units::support_stuck`; returns nothing.
    t.set(
        "SupportStuck",
        lua.create_function(|lua, action: f64| {
            if let Some(u) = units(lua) {
                u.support_stuck(action as i64);
            }
            Ok(())
        })?,
    )?;
    t.set(
        "HasBindPoint",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.bind_point_name().is_some())))?,
    )?;
    t.set(
        "GetBindPoint",
        lua.create_function(|lua, ()| {
            Ok(units(lua).and_then(|u| {
                let format = u.ui_texts.get(&BIND_POINT_TEXT)?;
                Some(render_bind_point(format, u.bind_point_name()))
            }))
        })?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bind_point_text() {
        let f = "$?b/$bindpoint/Unbound/;";
        assert_eq!(super::render_bind_point(f, Some("Thayd")), "Thayd");
        assert_eq!(super::render_bind_point(f, None), "Unbound");
        assert_eq!(super::render_bind_point("plain", None), "plain");
    }
}
