//! `GameLib`'s quest-unit and settler-structure callout toggles.
//!
//! The callout object at game `+0x73f8` is made at game set-up (`FUN_1403e68f0`, `0x1403e6b52`) with eleven
//! "hidden" flags at `+0xa0..=+0xc8` all 0, so every callout starts visible.
//! - `ToggleQuestUnitCallouts()` (`FUN_1406f6230` → `FUN_140608d00`) flips all eleven and fires
//!   `QuestCalloutToggle`. **PROVISIONAL**: the event is fired with no arguments; its argument spec is not traced.
//!   The flags hide a callout type each, from 2 on (`FUN_140609d70`): [`crate::activation::Callout`].
//! - `AreQuestUnitCalloutsVisible()` (`0x1406f6260`) is whether `+0xa0` is 0.
//! - `ToggleSettlerStructureCallouts()` (`0x1406f62c0`) flips `+0xb4` alone; `AreSettlerStructureCalloutsVisible()`
//!   (`0x1406f62f0`) is whether it is 0. The quest toggle flips `+0xb4` too.

use std::cell::Cell;
use std::rc::Rc;

use mlua::{Lua, Table};

use crate::unit::units;

/// The eleven flags, bit `i` for `+0xa0 + 4 * i`.
const ALL: u16 = (1 << 11) - 1;
/// `+0xa0`.
const QUEST: u16 = 1 << 0;
/// `+0xb4`.
const SETTLER: u16 = 1 << 5;

/// Adds the four natives to `GameLib`, over one set of hidden flags.
pub(crate) fn add_callout_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    let hidden = Rc::new(Cell::new(0u16));
    let flip = |lua: &Lua, hidden: &Cell<u16>, bits: u16| {
        hidden.set(hidden.get() ^ bits);
        if let Some(u) = units(lua) {
            u.callouts_hidden.set(hidden.get());
        }
    };
    let h = Rc::clone(&hidden);
    t.set(
        "ToggleQuestUnitCallouts",
        lua.create_function(move |lua, ()| {
            flip(lua, &h, ALL);
            if let Some(u) = units(lua) {
                u.fire("QuestCalloutToggle", Vec::new());
            }
            Ok(())
        })?,
    )?;
    let h = Rc::clone(&hidden);
    t.set("AreQuestUnitCalloutsVisible", lua.create_function(move |_, ()| Ok(h.get() & QUEST == 0))?)?;
    let h = Rc::clone(&hidden);
    t.set(
        "ToggleSettlerStructureCallouts",
        lua.create_function(move |lua, ()| {
            flip(lua, &h, SETTLER);
            Ok(())
        })?,
    )?;
    t.set("AreSettlerStructureCalloutsVisible", lua.create_function(move |_, ()| Ok(hidden.get() & SETTLER == 0))?)?;
    Ok(())
}
