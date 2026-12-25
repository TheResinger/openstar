//! The `CostumeWindow` class's natives (method table `0x140c59430`) over [`openstar_ui::costume`]: which model a
//! window shows, what it wears, and how it is looked at. The client renders it and answers a model with the window's
//! `ModelLoaded` event ([`openstar_ui::WindowTree::model_loaded`]). Written up in `spec/rules/costume-window.md`.
//!
//! The bodies of `SetCostumeFromCostumeWindow`, `IsSheathed`, `StopTalkSequence` and `SetFallbackCamera` are not
//! read: **PROVISIONAL**, what they do comes from their names and from how the stock addons call them.
//!
//! Not built (logged no-ops): `SetOverlay`, `SetFrame`, `SetSpeed`, `SetToolEquipped`,
//! `SetCostumeToGuildStandard`, `SetVisualFromItem`, `IsDirty` and the character customization's natives.

use std::rc::Rc;

use mlua::{Lua, UserDataMethods, Value, Variadic};
use openstar_ui::{CostumeData, CostumeFace, CostumeItem, CostumeSource, Spin, WindowId};

use crate::costume::to_integer;
use crate::item::{instance_of, with_def};
use crate::stage::{actor_arg, Dress, Figure, Stage};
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

/// An integer argument that is there and not negative.
fn id(lua: &Lua, args: &Args, i: usize) -> Option<u32> {
    args.get(i).filter(|v| !v.is_nil()).and_then(|v| u32::try_from(to_integer(lua, v)).ok())
}

fn truthy(args: &Args, i: usize) -> bool {
    !matches!(args.get(i), None | Some(Value::Nil | Value::Boolean(false)))
}

/// The slot (item record `+0x17c`) and display (`+0x184`) of a `Game.ItemData` that shows on a figure, in its own
/// colours (`+0x188`) and those its instance is dyed (instance `+0x88`).
fn worn(lua: &Lua, v: &Value) -> Option<(u16, CostumeItem)> {
    let def = |_: &_, d: &crate::item::ItemDef| Some((d.item_slot as u16, d.item_display, d.color_set));
    let (slot, display, color_set) = with_def(lua, v, None, def)?;
    let dye = instance_of(lua, v).map_or(0, |i| i.dyes);
    (slot != 0 && display != 0).then_some((slot, CostumeItem { display, color_set, dye }))
}

/// Show `figure` in the window.
fn dress_as(c: &mut CostumeData, figure: &Figure) {
    let item = |d: &Dress| CostumeItem { display: d.display, color_set: d.color_set, dye: d.dye };
    let face = match &figure.character_bones {
        Some(bones) => CostumeFace::Bones(bones.iter().map(|b| b.to_bits()).collect()),
        None => {
            let moved = figure.custom.sliders().iter().filter(|s| s.1 != 0.0);
            CostumeFace::Sliders(moved.map(|&(id, value)| (id, value.to_bits())).collect())
        }
    };
    let items = figure.dress.iter().map(|(&slot, d)| (slot as u16, item(d)));
    c.dress(figure.custom.race() as u8, figure.custom.sex() as u8, items, face);
}

/// Show `figure` in the costume window a script's value names (`CharacterScreenLib.ApplyCharacterToCostumeWindow`,
/// `FUN_1404f87c0`).
pub fn dress_window(lua: &Lua, window: &Value, figure: &Figure) -> mlua::Result<()> {
    match wnd_arg(window) {
        Some(id) => with(lua, id, |c| dress_as(c, figure)),
        None => Ok(()),
    }
}

/// The most items `SetItemDye` takes in a table.
const DYE_ITEMS: usize = 6;

pub(crate) fn add_costume_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // 0x1404f8a40: a unit, and for the Holo-Wardrobe whether its weapon is sheathed.
    m.add_method("SetCostume", |lua, this, args: Args| {
        let unit = match args.first() {
            Some(Value::UserData(ud)) => ud.borrow::<LuaUnit>().ok().map(|u| u.0),
            _ => None,
        };
        with(lua, this.0, |c| {
            c.show(unit.map_or(CostumeSource::None, CostumeSource::Unit));
            c.sheathed = truthy(&args, 1);
        })?;
        // Whether it took: what makes it fail is in `FUN_1404f69b0`, not read. **PROVISIONAL**: only no unit.
        Ok(unit.is_some())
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
    // 0x1404f9500 (`FUN_1404f73e0`): an actor of the PreGame stage as it is now; nothing for one that is no figure.
    m.add_method("SetCostumeToActor", |lua, this, actor: Value| {
        let Some(stage) = lua.app_data_ref::<Rc<Stage>>().map(|s| Rc::clone(&s)) else { return Ok(()) };
        let Some(figure) = actor_arg(&actor).and_then(|a| stage.figure(a)) else { return Ok(()) };
        with(lua, this.0, |c| dress_as(c, &figure))
    });
    // 0x1404f9ee0: the items of a `CharacterCreation.tbl` row, over what the model has on.
    m.add_method("SetItemsByCreationId", |lua, this, args: Args| {
        let Some(stage) = lua.app_data_ref::<Rc<Stage>>().map(|s| Rc::clone(&s)) else { return Ok(()) };
        let gear = stage.creation_gear(int(lua, &args, 0) as u32);
        with(lua, this.0, |c| {
            for (slot, display) in gear.unwrap_or_default() {
                c.set_item(slot as u16, Some(CostumeItem { display, ..CostumeItem::default() }));
            }
        })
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
    // 0x1404fa0b0, 0x1404fa280 (an item or a table of them and three `DyeColorRamp` ids; a channel whose id has no
    // row keeps the item's own colour), 0x1404fa200.
    m.add_method("SetItem", |lua, this, args: Args| {
        let Some((slot, item)) = args.first().and_then(|v| worn(lua, v)) else { return Ok(()) };
        with(lua, this.0, |c| c.set_item(slot, Some(item)))
    });
    m.add_method("SetItemDye", |lua, this, args: Args| {
        let items: Vec<(u16, CostumeItem)> = match args.first() {
            Some(Value::Table(t)) => {
                let items = t.pairs::<Value, Value>().filter_map(|p| p.ok());
                items.filter_map(|(_, v)| worn(lua, &v)).take(DYE_ITEMS).collect()
            }
            v => v.and_then(|v| worn(lua, v)).into_iter().collect(),
        };
        let ids = [1, 2, 3].map(|i| int(lua, &args, i) as u32);
        let dye = units(lua).map_or(0, |u| u.costume_tables.pack(ids));
        with(lua, this.0, |c| {
            for (slot, item) in items {
                c.set_item(slot, Some(CostumeItem { dye, ..item }));
            }
        })
    });
    m.add_method("RemoveItem", |lua, this, args: Args| {
        let slot = int(lua, &args, 0) as u16;
        with(lua, this.0, |c| c.set_item(slot, None))
    });
    // 0x1404fa760: an `ItemSlot` (a mount's 65 to 69) and an `ItemDisplay` id.
    m.add_method("SetAttachment", |lua, this, args: Args| {
        let (Some(slot), Some(display)) = (id(lua, &args, 0), id(lua, &args, 1)) else { return Ok(()) };
        with(lua, this.0, |c| c.attach(slot as u16, display))
    });
    // 0x1404f8870, a `ModelCamera.EnumName`.
    m.add_method("SetCamera", |lua, this, args: Args| {
        let name = string_arg(args.first());
        with(lua, this.0, |c| c.set_camera(&name))
    });
    m.add_method("SetFallbackCamera", |lua, this, args: Args| {
        let name = string_arg(args.first());
        with(lua, this.0, |c| c.fallback_camera = openstar_ui::costume::model_camera(&name).or(c.fallback_camera))
    });
    // 0x1404f8b40.
    m.add_method("SetMask", |lua, this, args: Args| {
        let mask = string_arg(args.first());
        crate::movie_window::set_mask(lua, this.0, mask.clone())?;
        with(lua, this.0, |c| c.mask = mask)
    });
    // 0x1404f8bb0, 0x1404f8d00 (a `ModelSequence` id).
    m.add_method("SetAnimated", |lua, this, args: Args| with(lua, this.0, |c| c.animated = truthy(&args, 0)));
    m.add_method("SetModelSequence", |lua, this, args: Args| {
        let sequence = u16::try_from(int(lua, &args, 0)).ok().filter(|&s| s != 0);
        with(lua, this.0, |c| c.sequence = sequence)
    });
    // 0x1404f8d90, 0x1404f8dc0: the communicator's portraits while their unit talks (`CommDisplay.lua`).
    m.add_method("PlayTalkSequence", |lua, this, _: Args| with(lua, this.0, CostumeData::talk));
    m.add_method("StopTalkSequence", |lua, this, _: Args| with(lua, this.0, |c| c.sequence = None));
    // 0x1404f8ea0, 0x1404f8f60.
    m.add_method("SetSheathed", |lua, this, args: Args| with(lua, this.0, |c| c.sheathed = truthy(&args, 0)));
    m.add_method("IsSheathed", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.costume.as_ref().is_some_and(|c| c.sheathed))?.unwrap_or(false))
    });
    // 0x1404f9000, 0x1404f90c0, 0x1404f9190, 0x1404f9260.
    m.add_method("SetSpin", |lua, this, args: Args| {
        let degrees = number(lua, &args, 0) as i32;
        with(lua, this.0, |c| c.set_spin(degrees))
    });
    // Only `true` counts as held.
    let held = |args: &Args| matches!(args.first(), Some(Value::Boolean(true)));
    m.add_method("ToggleLeftSpin", move |lua, this, args: Args| {
        with(lua, this.0, |c| c.toggle_spin(Spin::Left, held(&args)))
    });
    m.add_method("ToggleRightSpin", move |lua, this, args: Args| {
        with(lua, this.0, |c| c.toggle_spin(Spin::Right, held(&args)))
    });
    m.add_method("ResetSpin", |lua, this, _: Args| with(lua, this.0, CostumeData::reset_spin));
}

/// The class's `SetZoom` (0x1404f92a0), and its `ResetZoom` (0x1404f9360) without a zoom.
pub(crate) fn set_zoom(lua: &Lua, id: WindowId, zoom: Option<&Args>) -> mlua::Result<()> {
    let zoom = zoom.map_or(0.0, |args| number(lua, args, 0));
    with(lua, id, |c| c.set_zoom(zoom))
}
