//! The `ItemSlotWindow` class over the player's equipped items: what fills its cell ([`openstar_ui::item_slot`]),
//! its natives (method table `0x140c5e7e0`), and its clicks and drops. The rules are written up in
//! `spec/rules/item-slot-window.md`; the drags, moves and requests are the BagWindow's ([`crate::bag_window`]).

use mlua::{Lua, UserDataMethods};
use openstar_ui::bag::BAG_ITEM;
use openstar_ui::{BagItem, DragDrop, DragResult, MouseButton, WindowId};

use crate::bag_window::{equip_slot, move_item, packed, unpacked};
use crate::item::{data, ItemInstance, EQUIPPED_LOCATION};
use crate::ui_event::EventArg;
use crate::unit::{units, Units};
use crate::window::{self, ui, Wnd};

/// The equipped slot of item slot window `id`; `None` for a window of another class.
pub(crate) fn equipped_slot(lua: &Lua, id: WindowId) -> Option<u32> {
    window::read(lua, id, |w| w.item_slot.as_ref().map(|s| s.cell.slot)).ok().flatten().flatten()
}

/// The player's item in item slot window `id`'s slot.
pub(crate) fn item(lua: &Lua, id: WindowId) -> Option<ItemInstance> {
    units(lua)?.item_at(EQUIPPED_LOCATION, equipped_slot(lua, id)?)
}

/// Each frame: the item slots on the screen follow the player's equipped items, which the client looks up as it
/// paints (`FUN_1406d8920`). **PROVISIONAL**: an empty slot has no icon of its own; the client asks
/// `FUN_1403976a0` for one, which is not read.
pub(crate) fn update(lua: &Lua) {
    let Ok(ui) = ui(lua) else { return };
    let Some(u) = units(lua) else { return };
    let slots = ui.tree.borrow().shown_item_slots();
    if slots.is_empty() {
        return;
    }
    let d = data(lua);
    let mut tree = ui.tree.borrow_mut();
    for (id, slot) in slots {
        let item = u.item_at(EQUIPPED_LOCATION, slot).map(|i| {
            let def = d.items.get(&i.item_id);
            BagItem {
                guid: i.guid,
                icon: def.map(|d| d.icon.clone()).unwrap_or_default(),
                quality: def.map_or(0, |d| d.quality),
                count: 1,
                ..BagItem::default()
            }
        });
        if let Some(s) = tree.get_mut(id).and_then(|w| w.item_slot.as_mut()) {
            s.cell.item = item;
        }
    }
}

/// `FUN_1406d8e10`: a click on the slot's item. The left button picks it up, or with Alt asks to craft with it; the
/// right one puts it in the first empty inventory slot, or with Shift links it, Ctrl shows it in the dressing room
/// and Alt opens its menu.
pub(crate) fn click(
    lua: &Lua,
    window: WindowId,
    u: &Units,
    item: &ItemInstance,
    button: MouseButton,
    modifiers: u32,
) -> mlua::Result<()> {
    let d = data(lua);
    let def = d.items.get(&item.item_id);
    let arg = vec![EventArg::ItemInstance(item.guid)];
    match (button, modifiers) {
        (MouseButton::Left, 4) => {
            if def.is_some_and(|d| d.budget != 0) {
                u.fire("CraftingModItem", arg);
            }
        }
        (MouseButton::Left, _) => drag_item(lua, window, item)?,
        (_, 1) => u.fire("ItemLink", arg),
        (_, 2) => u.fire("ShowItemInDressingRoom", arg),
        (_, 4) => u.fire("ToggleItemContextMenu", arg),
        _ => {
            if let Some(to) = def.and_then(|def| equip_slot(lua, u, item, def)) {
                move_item(lua, u, (item.location, item.slot), to, false);
            }
        }
    }
    Ok(())
}

/// Starts dragging the slot's item (`FUN_1400e9500`). **PROVISIONAL**: the drag has no text; the client passes the
/// name of a `UI_BK3_ItemDrag_Quality_*` sprite where the BagWindow passes the count, and what it draws of it is not
/// read.
pub(crate) fn drag_item(lua: &Lua, window: WindowId, item: &ItemInstance) -> mlua::Result<()> {
    let icon = data(lua).items.get(&item.item_id).map(|d| d.icon.clone()).unwrap_or_default();
    window::start_drag(lua, window, BAG_ITEM, &icon, packed(item.location, item.slot), "", false)
}

/// `FUN_1406d8c90`: what an item slot window answers drag `d`.
pub(crate) fn query(d: &DragDrop) -> DragResult {
    if d.kind == BAG_ITEM { DragResult::Accept } else { DragResult::Invalid }
}

/// `FUN_1406d8cd0`: drag `d` is dropped on the window of equipped slot `slot`.
pub(crate) fn drop_on(lua: &Lua, slot: u32, d: &DragDrop) {
    if let Some(u) = units(lua).filter(|_| d.kind == BAG_ITEM) {
        move_item(lua, &u, unpacked(d.data), (EQUIPPED_LOCATION, slot), false);
    }
}

/// The class's natives but for `GetItem`, which the BagWindow has too, and `SetContentId`, which does nothing.
pub(crate) fn add_item_slot_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // FUN_1406d96e0: nil without one. PROVISIONAL: the name as the form has it, where the client gives the sprite's
    // own.
    m.add_method("GetSprWhenEmpty", |lua, this, ()| {
        let name = window::read(lua, this.0, |w| w.item_slot.as_ref().map(|s| s.when_empty.clone()))?.flatten();
        Ok(name.filter(|n| !n.is_empty()))
    });
}
