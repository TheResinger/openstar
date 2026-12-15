//! `HousingLib` (preloaded, `FUN_140737da0`): so far the decor edit mode, control mode and dye options, outside any housing plot.
//!
//! The housing manager at `DAT_140c7dfb0` finds the current plot with `FUN_1405b1510`: its `+0x30`, else the
//! player's residence by world `+0x6490`'s `+0x17e8` / `+0x17ec`, else `+0x28` unless a residence of type 5 is
//! listed. Openstar handles none of the housing messages that fill it, so there is never a plot.
//! - `SetEditMode(bEdit)` (`FUN_140736a50`): when `bEdit` differs from the edit flag at `*DAT_140c659f0`, calls
//!   `FUN_1404b59b0`, which stores it, re-places the plot's decor (with a plot only) and fires
//!   `HousingEditModeChanged` with the new flag (format `"b"`, `DAT_1409ec214`).
//! - `GetControlMode()` (`FUN_140736cb0`): 1 with no plot or a plot whose `+0xc0` is 4, else
//!   `DAT_140c659f0 + 0xd4`.
//! - `GetDecorColorOptions()` (`FUN_1407324b0`): a list with one `{ id, strName }` per id in the dye set at
//!   `DAT_140c659f8 + 0xe8` that has a `ColorShift.tbl` row (`strName` from its text id at `+0x10`). The housing
//!   state's constructor (`FUN_1404c89b0`) makes that set empty. **PROVISIONAL**: the message that fills it is not
//!   traced; none of the housing messages are handled, so the list is empty.
//!
//! Not yet: the plots, residences and the other natives.

use std::cell::Cell;
use std::rc::Rc;

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::units;

/// `HousingLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct HousingLib;

impl ApiModule for HousingLib {
    fn name(&self) -> &'static str {
        "HousingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `*DAT_140c659f0`: 0 at start.
        let edit = Rc::new(Cell::new(false));
        let e = Rc::clone(&edit);
        t.set(
            "SetEditMode",
            lua.create_function(move |lua, v: Value| {
                // Lua truthiness of argument 1.
                let on = !matches!(v, Value::Nil | Value::Boolean(false));
                if on != e.get() {
                    // FUN_1404b59b0, with no plot to re-place.
                    e.set(on);
                    if let Some(u) = units(lua) {
                        u.fire("HousingEditModeChanged", vec![EventArg::Bool(on)]);
                    }
                }
                Ok(())
            })?,
        )?;
        // No plot: 1 (`DecorControlMode.Local`).
        t.set("GetControlMode", lua.create_function(|_, ()| Ok(1))?)?;
        // The dye set is empty (see the module notes).
        t.set("GetDecorColorOptions", lua.create_function(|lua, ()| lua.create_table())?)?;
        crate::catalog::set_library_constants(lua, &t, "HousingLib")?;
        Ok(t)
    }
}
