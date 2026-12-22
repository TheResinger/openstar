//! The `CostumeWindow` class's natives (method table `0x140c59430`) over [`openstar_ui::costume`]: which model a
//! window shows, what it wears, and how it is looked at. The client renders it and answers a model with the window's
//! `ModelLoaded` event ([`openstar_ui::WindowTree::model_loaded`]). Written up in `spec/rules/costume-window.md`.
//!
//! **PROVISIONAL**: the natives' bodies are not read. What each does comes from its name and from how the stock
//! addons call it (`Character.lua`, `Costumes.lua`, `MountCustomization.lua`, `Storefront.lua`).
//!
//! Not built (logged no-ops): `SetOverlay`, `SetFrame`, `SetSpeed`, `PlayTalkSequence`, `SetToolEquipped`,
//! `SetCostumeToActor`, `SetCostumeToGuildStandard`, `SetItemsByCreationId`, `SetVisualFromItem`, `IsDirty` and the
//! character customization's natives.

use mlua::{Lua, UserDataMethods, Value, Variadic};
use openstar_ui::{CostumeData, CostumeItem, CostumeSource, WindowId};

use crate::costume::to_integer;
use crate::item::{instance_of, with_def};
use crate::unit::{units, LuaUnit};
use crate::window::{read, string_arg, ui, wnd_arg, Wnd};

type Args = Variadic<Value>;

/// Runs `f` on a costume window's state; nothing on a window of another class.
fn with(lua: &Lua, id: WindowId, f: impl FnOnce(&mut CostumeData)) -> mlua::Result<()> {
    let ui = ui(lua)?;
    if let Some(c) = ui.tree.borrow_mut().costume_mut(id) {
        f(c);
    }
    Ok(())
}

fn int(lua: &Lua, args: &Args, i: usize) -> i64 {
    args.get(i).map_or(0, |v| to_integer(lua, v))
}

fn number(lua: &Lua, args: &Args, i: usize) -> f32 {
    args.get(i).and_then(|v| lua.coerce_number(v.clone()).ok().flatten()).map_or(0.0, |n| n as f32)
}

fn truthy(args: &Args, i: usize) -> bool {
    !matches!(args.get(i), None | Some(Value::Nil | Value::Boolean(false)))
}

/// The slot and display of a `Game.ItemData` that shows on a figure, in the colours its instance is dyed.
fn worn(lua: &Lua, v: &Value) -> Option<(u16, CostumeItem)> {
    let (slot, display) = with_def(lua, v, None, |_, d| Some((d.item_slot as u16, d.item_display)))?;
    let dye = instance_of(lua, v).map_or(0, |i| i.dyes);
    (slot != 0 && display != 0).then_some((slot, CostumeItem { display, dye }))
}

pub(crate) fn add_costume_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // 0x1404f8a40: a unit, and for the Holo-Wardrobe whether its weapon is sheathed.
    m.add_method("SetCostume", |lua, this, args: Args| {
        let unit = match args.first() {
            Some(Value::UserData(ud)) => ud.borrow::<LuaUnit>().ok().map(|u| u.0),
            _ => None,
        };
        with(lua, this.0, |c| {
            c.show(unit.map_or(CostumeSource::None, CostumeSource::Unit));
            if args.len() > 1 {
                c.sheathed = truthy(&args, 1);
            }
        })
    });
    // 0x1404f8b00: a `Creature2` id.
    m.add_method("SetCostumeToCreatureId", |lua, this, args: Args| {
        let id = int(lua, &args, 0) as u32;
        with(lua, this.0, |c| c.show(if id == 0 { CostumeSource::None } else { CostumeSource::Creature(id) }))
    });
    // 0x1404f9390.
    m.add_method("SetCostumeToRaceGender", |lua, this, args: Args| {
        let (race, sex) = (int(lua, &args, 0) as u8, int(lua, &args, 1) as u8);
        with(lua, this.0, |c| c.show(CostumeSource::Figure { race, sex }))
    });
    // 0x1404f9970: true when the other window has a model to copy.
    m.add_method("SetCostumeFromCostumeWindow", |lua, this, args: Args| {
        let Some(from) = args.first().and_then(wnd_arg) else { return Ok(false) };
        let from = read(lua, from, |w| w.costume.clone())?.flatten().filter(|c| c.look.source != CostumeSource::None);
        let Some(from) = from else { return Ok(false) };
        with(lua, this.0, |c| {
            c.show(from.look.source);
            (c.look, c.sequence, c.sheathed) = (from.look, from.sequence, from.sheathed);
        })?;
        Ok(true)
    });
    // 0x1404fa0b0, 0x1404fa280 (an item and its three `DyeColorRamp` ids), 0x1404fa200.
    m.add_method("SetItem", |lua, this, args: Args| {
        let Some((slot, item)) = args.first().and_then(|v| worn(lua, v)) else { return Ok(()) };
        with(lua, this.0, |c| c.set_item(slot, Some(item)))
    });
    m.add_method("SetItemDye", |lua, this, args: Args| {
        let Some((slot, item)) = args.first().and_then(|v| worn(lua, v)) else { return Ok(()) };
        let ids = [1, 2, 3].map(|i| int(lua, &args, i) as u32);
        let dye = units(lua).map_or(0, |u| u.costume_tables.pack(ids));
        with(lua, this.0, |c| c.set_item(slot, Some(CostumeItem { dye, ..item })))
    });
    m.add_method("RemoveItem", |lua, this, args: Args| {
        let slot = int(lua, &args, 0) as u16;
        with(lua, this.0, |c| c.set_item(slot, None))
    });
    // 0x1404fa760: an `ItemSlot` (a mount's 65 to 69) and an `ItemDisplay` id.
    m.add_method("SetAttachment", |lua, this, args: Args| {
        let (slot, display) = (int(lua, &args, 0) as u16, int(lua, &args, 1) as u32);
        with(lua, this.0, |c| c.attach(slot, display))
    });
    // 0x1404f8870, a `ModelCamera.EnumName`.
    m.add_method("SetCamera", |lua, this, args: Args| {
        let name = string_arg(args.first());
        with(lua, this.0, |c| c.camera = name)
    });
    m.add_method("SetFallbackCamera", |lua, this, args: Args| {
        let name = string_arg(args.first());
        with(lua, this.0, |c| c.fallback_camera = name)
    });
    // 0x1404f8b40.
    m.add_method("SetMask", |lua, this, args: Args| {
        let mask = string_arg(args.first());
        with(lua, this.0, |c| c.mask = mask)
    });
    // 0x1404f8bb0, 0x1404f8d00 (a `ModelSequence` id).
    m.add_method("SetAnimated", |lua, this, args: Args| with(lua, this.0, |c| c.animated = truthy(&args, 0)));
    m.add_method("SetModelSequence", |lua, this, args: Args| {
        let sequence = u16::try_from(int(lua, &args, 0)).ok().filter(|&s| s != 0);
        with(lua, this.0, |c| c.sequence = sequence)
    });
    // 0x1404f8ea0, 0x1404f8f60.
    m.add_method("SetSheathed", |lua, this, args: Args| with(lua, this.0, |c| c.sheathed = truthy(&args, 0)));
    m.add_method("IsSheathed", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.costume.as_ref().is_some_and(|c| c.sheathed))?.unwrap_or(false))
    });
    // 0x1404f9000, 0x1404f90c0, 0x1404f9190, 0x1404f9260.
    m.add_method("SetSpin", |lua, this, args: Args| {
        let spin = Some(number(lua, &args, 0)).filter(|n| n.is_finite()).unwrap_or(0.0);
        with(lua, this.0, |c| c.spin = spin)
    });
    m.add_method("ToggleLeftSpin", |lua, this, args: Args| with(lua, this.0, |c| c.spin_left = truthy(&args, 0)));
    m.add_method("ToggleRightSpin", |lua, this, args: Args| with(lua, this.0, |c| c.spin_right = truthy(&args, 0)));
    m.add_method("ResetSpin", |lua, this, _: Args| with(lua, this.0, CostumeData::reset_spin));
    // 0x1404f92a0, 0x1404f9360. The MatrixWindow's natives of the same names are not built.
    m.add_method("SetZoom", |lua, this, args: Args| {
        let zoom = number(lua, &args, 0);
        with(lua, this.0, |c| c.set_zoom(zoom))
    });
    m.add_method("ResetZoom", |lua, this, _: Args| with(lua, this.0, |c| c.set_zoom(0.0)));
}
