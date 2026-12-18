//! Hiding the whole interface: the ToggleInterface key and `GameLib.ShowUI`.
//!
//! One flag, `DAT_140c89bb4`, set while the interface is hidden:
//! - input action 109 ToggleInterface flips it on each dispatch (the world's listener `FUN_1404d7a10`; the action is
//!   bound Click, so a key press flips it once);
//! - `GameLib.ShowUI(bShow)` (`0x140701380`) clears it for a true or non-boolean argument and sets it for nil, no
//!   argument or false.
//!
//! The world's frame (`FUN_1403e9aa0`, `0x1403e9fc2`) draws the UI layer (render pass `0x10`) only while the flag is
//! clear; the scene is drawn either way. **PROVISIONAL**: whether the hidden windows still take the mouse is not
//! traced; the hosts here only leave out the draw.

use mlua::{Lua, Table, Value};

use crate::unit::{units, Units};

/// `InputAction.tbl` 109, ToggleInterface.
pub const ACTION_TOGGLE_INTERFACE: u32 = 109;

impl Units {
    /// Whether the interface is hidden (`DAT_140c89bb4`).
    pub fn interface_hidden(&self) -> bool {
        self.interface_hidden.get()
    }

    /// ToggleInterface: flip the flag.
    pub fn toggle_interface(&self) {
        self.interface_hidden.set(!self.interface_hidden.get());
    }
}

/// Adds `ShowUI` to `GameLib`.
pub(crate) fn add_interface_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "ShowUI",
        lua.create_function(|lua, show: Value| {
            let hidden = matches!(show, Value::Nil | Value::Boolean(false));
            if let Some(u) = units(lua) {
                u.interface_hidden.set(hidden);
            }
            Ok(())
        })?,
    )
}
