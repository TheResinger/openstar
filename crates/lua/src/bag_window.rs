//! The `BagWindow` class over the player's items: what fills its cells ([`openstar_ui::bag`]), its natives
//! (method table `0x140c5e620`), and what its clicks, drags and drops ask the server for. The rules are written up
//! in `spec/rules/bag-window.md`.
//!
//! Built: the cells of the inventory (location 1), the bank (2) and, with no slots, the shared realm bank (10); the
//! sorting by the addon's comparer; the tooltip; the `ItemClick` event and the modifier clicks' events; dragging an
//! item onto another cell (0x0182) or part of a stack (0x017D); equipping, using and putting away by right click
//! (0x0182, 0x0943, 0x012A, 0x00B6, 0x015E, 0x04E7).
//!
//! **PROVISIONAL**, not built:
//! - what a right click does while the bank, a mailbox, a guild bank or a trade is open, and that it sells the whole
//!   stack with a vendor open (not read); the quest-start and generic unlock items (`FUN_1403998e0`);
//! - the click-stick for an activation spell that needs a unit when the target is not one (`DDUseItemWithTarget`);
//!   the item is used on the current target instead, for the server to refuse;
//! - the server's 10 second lock after a move (cooldown 0x309), and the errors a refused move shows;
//! - drops from the supply satchel (0x0184) and the guild banks.

use std::cell::Cell;

use mlua::{Function, Lua, UserDataMethods, Value, Variadic};
use openstar_ui::bag::{BAG_ITEM, SPLIT_STACK};
use openstar_ui::{BagAction, BagCell, BagItem, DragDrop, DragResult, MouseButton, WindowId};
use openstar_wire::ItemLocation;

use crate::host::host;
use crate::item::{
    active_slots, data, empty_slots, instance_of, use_error, ItemData, ItemDef, ItemInstance, LuaItem,
    EQUIPPED_LOCATION, INVENTORY_LOCATION,
};
use crate::item_slot_window;
use crate::item_tooltip::{auto_salvage, can_salvage};
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};
use crate::window::{self, ui, wnd_arg, Wnd};

/// The bank (`IsBank`) and the shared realm bank (`IsSharedRealmBank`).
const BANK_LOCATION: u16 = 2;
const REALM_BANK_LOCATION: u16 = 10;
/// The equipped slots a character's bags go in (`FUN_1406d6370`: a bag number 1 to 4 plus 0x10).
const FIRST_BAG_SLOT: u32 = 17;
/// The type of an item to be used on another one.
const USE_WITH_INVENTORY: &str = "DDUseItemWithInventory";
/// `Spell4TargetMechanics.targetType` of a spell cast on an item.
const TARGET_ITEM: u32 = 6;
/// `Item2.flags`: an item that cannot be deleted (`FUN_1403c1360`).
const NOT_DELETABLE: u32 = 0x1_0000;
/// `item2 + 0x150` (`bindFlags`): bound once equipped.
const BIND_ON_EQUIP: u32 = 0x10;

/// The Lua side of one bag window.
#[derive(Default)]
pub(crate) struct BagState {
    /// `SetItemSortComparer`'s function (`+0x7f8`).
    comparer: Option<Function>,
    /// `SetSort` (`+0x824`).
    sort: bool,
    /// `+0x820`: sort again at the next refresh.
    resort: Cell<bool>,
}

/// `(location << 8) + slot`, as the drags and natives carry it.
pub(crate) fn packed(location: u16, slot: u32) -> i64 {
    i64::from(location) << 8 | i64::from(slot & 0xff)
}

/// A container and a slot in it.
pub(crate) type Place = (u16, u32);
/// No place (`FUN_1403998e0`).
const NOWHERE: Place = (300, u32::MAX);

/// The place in a drag's or native's integer.
pub(crate) fn unpacked(data: i64) -> Place {
    ((data >> 8 & 0xff) as u16, (data & 0xff) as u32)
}

fn wire((location, slot): Place) -> ItemLocation {
    ItemLocation { location, slot }
}

/// The container a native's window argument names (`wnd + 0x44c`), the inventory without a bag window.
pub(crate) fn location_arg(lua: &Lua, v: &Value) -> u16 {
    wnd_arg(v).and_then(|id| location(lua, id)).unwrap_or(INVENTORY_LOCATION)
}

/// Bag window `id`'s container; `None` for another window.
fn location(lua: &Lua, id: WindowId) -> Option<u16> {
    window::read(lua, id, |w| w.bag.as_ref().map(|b| b.location)).ok().flatten().flatten()
}

/// Whether an item of `location` came in since the last `MarkAllItemsAsSeen` (`FUN_1406d6ea0`).
pub(crate) fn any_item_new(u: &Units, location: u16) -> bool {
    let new = u.new_items.borrow();
    u.items().iter().any(|i| i.location == location && new.contains(&i.guid))
}

/// The spell an item casts when used (`FUN_14056a030`), if the tables have it.
fn use_spell(u: &Units, d: &ItemData, def: &ItemDef) -> Option<u32> {
    let spell = d.specials.get(&def.special).filter(|_| def.special != 0)?.spell_on_activate;
    (spell != 0 && u.spells().get(spell).is_some()).then_some(spell)
}

/// A cooldown as it is written over an icon (`FUN_1406c5a40`, texts 0x790f0 to 0x790f3: `%.1fs`, `%ds`, `%dm`,
/// `%dh`; the first without its leading 0).
pub(crate) fn cooldown_text(ms: u32) -> String {
    match ms {
        0 => String::new(),
        1..1000 => {
            let text = format!("{:.1}s", f64::from(ms) / 1000.0);
            text.get(1..).unwrap_or_default().to_owned()
        }
        1000..100_000 => format!("{}s", ms / 1000),
        100_000..3_600_000 => format!("{}m", (ms + 30_000) / 60_000),
        _ => format!("{}h", ms / 3_600_000),
    }
}

/// What a cell shows of `i` (`FUN_1406d1da0`). **PROVISIONAL**: the mark of an item that cannot be used is drawn for
/// gear, items of kind 0x4000 and items with a spell when [`use_error`] refuses them; for the last the client asks
/// the whole cast check (`FUN_1403986f0`). A quest is taken to be offered when it is not in the log. The overlay of the
/// global cooldown (`spec/rules/action-bar-button.md` §4a) is not drawn here.
fn cell_item(u: &Units, d: &ItemData, i: &ItemInstance, drag: Option<&DragDrop>) -> BagItem {
    let count = i.stack_count.max(1);
    let pending = drag.is_some_and(|g| {
        [BAG_ITEM, SPLIT_STACK, USE_WITH_INVENTORY].contains(&g.kind.as_str())
            && g.data & 0xffff == packed(i.location, i.slot)
    });
    let new = u.new_items.borrow().contains(&i.guid);
    let Some(def) = d.items.get(&i.item_id) else {
        return BagItem { guid: i.guid, count, pending, new, ..BagItem::default() };
    };
    let quest = def.quest_activation;
    let spell = use_spell(u, d, def);
    let shown = spell.map(|s| u.shown_cooldown(s)).unwrap_or_default();
    let checked = def.is_equippable() || def.kind_flags & 0x4000 != 0 || spell.is_some();
    BagItem {
        guid: i.guid,
        icon: def.icon.clone(),
        quality: def.quality,
        count,
        begins_quest: quest != 0 && u.quest_known(quest) && !u.quest_log.borrow().active.contains_key(&quest),
        new,
        cannot_use: checked && use_error(u, d, def) != 0,
        pending,
        // The global cooldown is shown without its time.
        cooldown: if shown.global { String::new() } else { cooldown_text(shown.remaining_ms) },
    }
}

/// Each frame (`FUN_1406d2aa0`): the cells of every bag window on the screen follow the player's containers.
pub(crate) fn update(lua: &Lua) {
    let Ok(ui) = ui(lua) else { return };
    let Some(u) = units(lua) else { return };
    let bags: Vec<(WindowId, u16)> = ui.tree.borrow().shown_bags();
    if bags.is_empty() {
        return;
    }
    let d = data(lua);
    let items = u.items();
    for (id, location) in bags {
        let slots = active_slots(lua, location);
        let mut cells: Vec<BagCell> = (0..slots).map(|slot| BagCell { slot, item: None }).collect();
        {
            let tree = ui.tree.borrow();
            for i in items.iter().filter(|i| i.location == location) {
                if let Some(c) = cells.get_mut(i.slot as usize) {
                    c.item = Some(cell_item(&u, &d, i, tree.drag()));
                }
            }
        }
        let old = ui.tree.borrow().get(id).and_then(|w| w.bag.as_ref().map(|b| b.cells.clone())).unwrap_or_default();
        sort_cells(lua, id, &old, &mut cells);
        if cells == old {
            continue;
        }
        if let Some(b) = ui.tree.borrow_mut().get_mut(id).and_then(|w| w.bag.as_mut()) {
            b.cells = cells;
        }
        // The tooltip of an item no longer under the mouse goes (`FUN_1406d31c0`).
        let shown = ui.tooltip_items.borrow().get(&id).copied();
        let under = ui.tree.borrow().bag_cell(id).and_then(|c| c.item.as_ref()).map(|i| i.guid);
        if shown.is_some() && shown != under {
            clear_tooltips(lua, id);
        }
    }
}

/// Drops bag window `id`'s tooltips.
pub(crate) fn clear_tooltips(lua: &Lua, id: WindowId) {
    let Ok(ui) = ui(lua) else { return };
    ui.tooltip_items.borrow_mut().remove(&id);
    for secondary in [false, true] {
        let gone = ui.tree.borrow_mut().set_tooltip_doc(id, secondary, None);
        ui.forget(&gone);
    }
}

/// With sorting on, puts `cells` in the order they show: the last one while the items stay where they were, else
/// sorted (`FUN_1406d78f0`): the items by the comparer (by slot without one), then the empty slots.
fn sort_cells(lua: &Lua, id: WindowId, old: &[BagCell], cells: &mut Vec<BagCell>) {
    let Ok(ui) = ui(lua) else { return };
    let comparer = {
        let states = ui.bags.borrow();
        let Some(state) = states.get(&id).filter(|s| s.sort) else { return };
        let guid = |c: &BagCell| c.item.as_ref().map(|i| i.guid);
        let same = old.len() == cells.len()
            && old.iter().all(|o| cells.get(o.slot as usize).is_some_and(|c| guid(c) == guid(o)));
        if same && !state.resort.replace(false) {
            *cells = old.iter().map(|o| cells[o.slot as usize].clone()).collect();
            return;
        }
        state.comparer.clone()
    };
    let (filled, empty): (Vec<_>, Vec<_>) = cells.drain(..).partition(|c| c.item.is_some());
    let mut order: Vec<(BagCell, Value)> = Vec::with_capacity(filled.len());
    for c in filled {
        let guid = c.item.as_ref().map_or(0, |i| i.guid);
        let value = lua.create_userdata(LuaItem::Instance(guid)).map_or(Value::Nil, Value::UserData);
        order.push((c, value));
    }
    if let Some(f) = comparer {
        let mut failed = false;
        order = merge_sort(order, &mut |a, b| {
            if failed {
                return false;
            }
            match f.call::<Option<f64>>((a.1.clone(), b.1.clone())) {
                Ok(n) => n.unwrap_or(0.0) > 0.0,
                Err(e) => {
                    failed = true;
                    host(lua).report_error(lua, None, format!("BagWindowItemCompare: {e}"));
                    false
                }
            }
        });
    }
    cells.extend(order.into_iter().map(|(c, _)| c));
    cells.extend(empty);
}

/// A stable merge sort, `after(a, b)` telling whether `a` goes after `b`. A script's comparer need not be a real
/// order, which the standard library's sort may panic on.
fn merge_sort<T>(mut v: Vec<T>, after: &mut impl FnMut(&T, &T) -> bool) -> Vec<T> {
    if v.len() < 2 {
        return v;
    }
    let right = v.split_off(v.len() / 2);
    let mut left = merge_sort(v, after).into_iter().peekable();
    let mut right = merge_sort(right, after).into_iter().peekable();
    let mut out = Vec::new();
    while let (Some(l), Some(r)) = (left.peek(), right.peek()) {
        let next = if after(l, r) { right.next() } else { left.next() };
        out.extend(next);
    }
    out.extend(left);
    out.extend(right);
    out
}

/// Acts on what the mouse did to the bags' and the item slots' items. Returns the number of handler calls.
pub(crate) fn run_actions(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let actions = ui.tree.borrow_mut().take_bag_actions();
    let mut calls = 0;
    for action in actions {
        let (BagAction::BeginDrag { window, slot }
        | BagAction::Click { window, slot, .. }
        | BagAction::Wheel { window, slot, .. }) = action;
        let Some(u) = units(lua) else { continue };
        if item_slot_window::equipped_slot(lua, window).is_some() {
            match (action, item_slot_window::item(lua, window)) {
                (BagAction::BeginDrag { .. }, Some(i)) => item_slot_window::drag_item(lua, window, &i)?,
                (BagAction::Click { button, modifiers, .. }, Some(i)) => {
                    item_slot_window::click(lua, window, &u, &i, button, modifiers)?
                }
                _ => {}
            }
            continue;
        }
        let Some(loc) = location(lua, window) else { continue };
        let item = u.item_at(loc, slot);
        match (action, item) {
            (BagAction::BeginDrag { .. }, Some(i)) => drag_item(lua, window, &i, BAG_ITEM, i.stack_count.max(1), false)?,
            (BagAction::Click { button: MouseButton::Left, modifiers, .. }, Some(i)) => {
                left_click(lua, window, &u, &i, modifiers)?
            }
            (BagAction::Click { modifiers, .. }, Some(i)) => calls += right_click(lua, window, &u, &i, modifiers)?,
            (BagAction::Wheel { up, .. }, i) => calls += wheel(lua, window, slot, i.as_ref(), up)?,
            _ => {}
        }
    }
    Ok(calls)
}

/// Starts dragging `count` of `item` out of `window` (`FUN_1406d4d50`).
fn drag_item(lua: &Lua, window: WindowId, item: &ItemInstance, kind: &str, count: u32, stick: bool) -> mlua::Result<()> {
    let icon = data(lua).items.get(&item.item_id).map(|d| d.icon.clone()).unwrap_or_default();
    let at = packed(item.location, item.slot);
    let at = if kind == SPLIT_STACK { at | i64::from(count & 0xffff) << 16 } else { at };
    window::start_drag(lua, window, kind, &icon, at, &count.to_string(), stick)
}

/// `FUN_1406d34c0`, the left button: Alt asks to craft with the item, Shift to split it, Ctrl for its menu, and
/// none picks it up.
fn left_click(lua: &Lua, window: WindowId, u: &Units, item: &ItemInstance, modifiers: u32) -> mlua::Result<()> {
    let arg = vec![EventArg::ItemInstance(item.guid)];
    match modifiers {
        4 => {
            if data(lua).items.get(&item.item_id).is_some_and(|d| d.budget != 0) {
                u.fire("CraftingModItem", arg);
            }
        }
        1 => u.fire("SplitItemStack", arg),
        2 => u.fire("ToggleItemContextMenu", arg),
        _ => drag_item(lua, window, item, BAG_ITEM, item.stack_count.max(1), true)?,
    }
    Ok(())
}

/// `FUN_1406d34c0`, the right button: Shift links the item, Alt opens its menu; else the window's `ItemClick`
/// handler may take the click, and what it leaves uses the item.
fn right_click(lua: &Lua, window: WindowId, u: &Units, item: &ItemInstance, modifiers: u32) -> mlua::Result<usize> {
    let arg = vec![EventArg::ItemInstance(item.guid)];
    match modifiers {
        1 => {
            u.fire("ItemLink", arg);
            return Ok(0);
        }
        4 => {
            u.fire("ToggleItemContextMenu", arg);
            return Ok(0);
        }
        _ => {}
    }
    let value = Value::UserData(lua.create_userdata(LuaItem::Instance(item.guid))?);
    let args = vec![Value::Integer(MouseButton::Right as i64), value];
    let (calls, out) = window::deliver(lua, window, "ItemClick", args)?;
    // The handler may have moved or dropped the item.
    let Some(item) = u.item(item.guid).filter(|_| !window::returned_true(&out)) else { return Ok(calls) };
    let d = data(lua);
    let Some(def) = d.items.get(&item.item_id) else { return Ok(calls) };
    if u.open_vendor().is_some() {
        u.sell_to_vendor(item.location, item.slot, item.stack_count.max(1));
    } else if matches!(item.location, BANK_LOCATION | REALM_BANK_LOCATION) {
        u.push_request(ClientRequest::BankQuickMove(openstar_wire::BankQuickMoveRequest {
            item_guid: item.guid,
            to_bank: false,
        }));
    } else if modifiers == 2 {
        match def.housing_decor {
            _ if def.item_slot >= 0x48 => {}
            0 => u.fire("ShowItemInDressingRoom", arg),
            decor => u.fire("DecorPreviewOpen", vec![EventArg::Int(i64::from(decor))]),
        }
    } else if u.material_of(item.item_id) != 0 {
        u.push_request(ClientRequest::ItemToSupplySatchel(openstar_wire::ItemToSupplySatchel {
            item_guid: item.guid,
            count: item.stack_count.max(1),
        }));
    } else {
        let spell = use_spell(u, &d, def).and_then(|s| u.spells().get(s));
        if spell.is_some_and(|s| s.target_type == TARGET_ITEM) {
            drag_item(lua, window, &item, USE_WITH_INVENTORY, item.stack_count.max(1), true)?;
        } else if spell.is_none() && d.salvage_exceptions.get(&def.id).is_some_and(|f| f & 4 != 0) {
            // It is opened with a key, which the addon asks about.
            u.fire("SalvageKeyRequiresConfirm", arg);
        } else if use_item(lua, u, &item) {
            u.fire("RefreshInventoryBags", Vec::new());
        }
    }
    Ok(calls)
}

/// `FUN_1406d4370`: Shift and the wheel. Down over a stack takes one off it, and one more each time while the drag
/// is over its own cell; up puts one back. Up over a cell the drag may drop on drops it there.
fn wheel(lua: &Lua, window: WindowId, slot: u32, item: Option<&ItemInstance>, up: bool) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let drag = ui.tree.borrow().drag().cloned();
    let Some(d) = drag else {
        if let Some(i) = item.filter(|_| !up) {
            drag_item(lua, window, i, SPLIT_STACK, 1, true)?;
        }
        return Ok(0);
    };
    let Some(loc) = location(lua, window).filter(|_| d.stuck) else { return Ok(0) };
    if d.kind != SPLIT_STACK || d.data & 0xffff != packed(loc, slot) {
        if up && query(lua, window, &d) == Some(DragResult::Accept) {
            drop_on(lua, window, &d)?;
            return window::drag_end_or_keep(lua, &d);
        }
        return Ok(0);
    }
    let count = d.data >> 16;
    let count = match up {
        true if count < 2 => return window::end_drag(lua),
        true => count - 1,
        false if count >= i64::from(item.map_or(1, |i| i.stack_count.max(1))) => return Ok(0),
        false => count + 1,
    };
    ui.tree.borrow_mut().set_drag_data(d.data & 0xffff | count << 16, &count.to_string());
    Ok(0)
}

/// `FUN_1406d48c0`: what bag window `window` answers drag `d`, or an item slot window; `None` for a window of
/// another class.
/// **PROVISIONAL**: a shared realm bank takes any item, where the client refuses the soulbound ones, and
/// `DDUseItemWithInventory` is taken on any item, for the server to refuse.
pub(crate) fn query(lua: &Lua, window: WindowId, d: &DragDrop) -> Option<DragResult> {
    if item_slot_window::equipped_slot(lua, window).is_some() {
        return Some(item_slot_window::query(d));
    }
    let loc = location(lua, window)?;
    let ui = ui(lua).ok()?;
    let slot = ui.tree.borrow().bag_cell(window).map(|c| c.slot);
    let u = units(lua)?;
    let on = slot.and_then(|s| u.item_at(loc, s));
    let accept_if = |ok: bool| if ok { DragResult::Accept } else { DragResult::Invalid };
    Some(match d.kind.as_str() {
        BAG_ITEM => DragResult::Accept,
        SPLIT_STACK => {
            let from = unpacked(d.data);
            let source = u.item_at(from.0, from.1);
            let same = on.is_some_and(|o| source.is_some_and(|s| s.item_id == o.item_id));
            accept_if(slot.is_some() && (on.is_none() || same))
        }
        USE_WITH_INVENTORY => accept_if(on.is_some()),
        _ => DragResult::Ignore,
    })
}

/// `FUN_1406d50f0`: drag `d` is dropped on bag window `window`, or on an item slot window.
pub(crate) fn drop_on(lua: &Lua, window: WindowId, d: &DragDrop) -> mlua::Result<()> {
    if let Some(slot) = item_slot_window::equipped_slot(lua, window) {
        item_slot_window::drop_on(lua, slot, d);
        return Ok(());
    }
    let (Some(loc), Some(u)) = (location(lua, window), units(lua)) else { return Ok(()) };
    let Some(slot) = ui(lua)?.tree.borrow().bag_cell(window).map(|c| c.slot) else { return Ok(()) };
    let to = (loc, slot);
    let from = unpacked(d.data);
    let Some(item) = u.item_at(from.0, from.1) else { return Ok(()) };
    let on = u.item_at(loc, slot);
    let items = data(lua);
    match d.kind.as_str() {
        BAG_ITEM if from != to => {
            // In a sorted bag a move inside it would not show, so only stacks are put together.
            let sorted = ui(lua)?.bags.borrow().get(&window).is_some_and(|b| b.sort);
            let stacks = on.is_some_and(|o| {
                o.item_id == item.item_id && items.items.get(&o.item_id).is_some_and(|i| i.kind_flags & 4 != 0)
            });
            if !sorted || from.0 != loc || stacks {
                move_item(lua, &u, from, to);
            }
        }
        SPLIT_STACK => {
            let count = (d.data >> 16 & 0xffff) as u32;
            let kind = |id: u32| items.items.get(&id).map(|i| i.item_type);
            match on {
                None if count == item.stack_count.max(1) => {
                    move_item(lua, &u, from, to);
                }
                Some(o) if kind(o.item_id) != kind(item.item_id) => {}
                _ => u.push_request(ClientRequest::ItemSplit(openstar_wire::ItemSplitRequest {
                    item_guid: item.guid,
                    destination: wire(to),
                    count,
                })),
            }
        }
        USE_WITH_INVENTORY if on.is_some() => {
            if let Some(spell) = items.items.get(&item.item_id).and_then(|def| use_spell(&u, &items, def)) {
                send_use(&u, &item, spell, to);
            }
        }
        _ => {}
    }
    Ok(())
}

/// `FUN_1403c17d0`: asks for the item at `from` to go to `to`, whatever is there changing places with it. An item
/// that binds when equipped first asks the player (`ItemConfirmSoulboundOnEquip`). Returns whether it was asked for.
///
/// **PROVISIONAL**: of the client's checks (`FUN_1403ad100`) these are made: the places differ, the slot exists, no
/// gear changes in combat, and the gear fits its slot and can be used; the rest is left to the server.
pub(crate) fn move_item(lua: &Lua, u: &Units, from: Place, to: Place) -> bool {
    let d = data(lua);
    let Some(item) = u.item_at(from.0, from.1).filter(|_| from != to) else { return false };
    let on = u.item_at(to.0, to.1);
    let equips = from.0 == EQUIPPED_LOCATION || to.0 == EQUIPPED_LOCATION;
    if equips && u.player().and_then(|p| u.get(p).map(|s| s.in_combat)).unwrap_or(false) {
        return false;
    }
    if matches!(to.0, EQUIPPED_LOCATION | INVENTORY_LOCATION) && to.1 >= active_slots(lua, to.0) {
        return false;
    }
    // What ends up equipped, and where.
    let worn = match (to.0, from.0) {
        (EQUIPPED_LOCATION, _) => Some((item, to.1)),
        (_, EQUIPPED_LOCATION) => on.map(|o| (o, from.1)),
        _ => None,
    };
    if let Some((worn, slot)) = worn {
        let Some(def) = d.items.get(&worn.item_id) else { return false };
        let bag = def.kind_flags & 0x100 != 0 && slot >= FIRST_BAG_SLOT;
        if !bag && (!def.is_equippable() || def.slot_flags >> slot & 1 == 0) || use_error(u, &d, def) != 0 {
            return false;
        }
        if def.bind_flags & BIND_ON_EQUIP != 0 && worn.flags & 1 == 0 && worn.location != EQUIPPED_LOCATION {
            let ids = [i64::from(slot), packed(from.0, from.1), packed(to.0, to.1)];
            u.fire("ItemConfirmSoulboundOnEquip", ids.map(EventArg::Int).to_vec());
            return true;
        }
    }
    send_move(u, from, to);
    true
}

/// 0x0182, which also takes the new-item marks off both items (`FUN_1403c17d0`).
fn send_move(u: &Units, from: Place, to: Place) {
    for at in [from, to] {
        if let Some(i) = u.item_at(at.0, at.1) {
            u.new_items.borrow_mut().remove(&i.guid);
        }
    }
    u.push_request(ClientRequest::ItemMove(openstar_wire::ItemMoveRequest { source: wire(from), destination: wire(to) }));
}

/// `FUN_140399de0` with no place given: where the item goes. Worn items go to the first empty inventory slot, bags
/// to the first empty bag slot, gear to the first empty slot it fits, else the first it fits.
pub(crate) fn equip_slot(lua: &Lua, u: &Units, item: &ItemInstance, def: &ItemDef) -> Option<Place> {
    let free = |location: u16, slot: u32| u.item_at(location, slot).is_none();
    if item.location == EQUIPPED_LOCATION {
        let slot = (0..active_slots(lua, INVENTORY_LOCATION)).find(|&s| free(INVENTORY_LOCATION, s))?;
        return Some((INVENTORY_LOCATION, slot));
    }
    let slot = if def.kind_flags & 0x100 != 0 {
        (FIRST_BAG_SLOT..FIRST_BAG_SLOT + 4).find(|&s| free(EQUIPPED_LOCATION, s))?
    } else {
        let fits = || (0..31).filter(|s| def.slot_flags >> s & 1 != 0);
        fits().find(|&s| free(EQUIPPED_LOCATION, s)).or_else(|| fits().next())?
    };
    Some((EQUIPPED_LOCATION, slot))
}

/// The `EquipItem` confirm button's click (`FUN_140516320`): the item goes where the button was told, or where it
/// fits, without asking again.
pub(crate) fn equip_confirmed(lua: &Lua, item: i64, destination: i64) {
    let Some(u) = units(lua) else { return };
    let from = unpacked(item);
    let Some(i) = u.item_at(from.0, from.1) else { return };
    let to = if destination > 0 {
        Some(unpacked(destination))
    } else {
        data(lua).items.get(&i.item_id).and_then(|def| equip_slot(lua, &u, &i, def))
    };
    if let Some(to) = to {
        send_move(&u, from, to);
    }
}

/// The `DeleteItem` confirm button's click (`FUN_1403c1360`): 0x0149, but not for an item that cannot be deleted
/// or a bag that is equipped. **PROVISIONAL**: the errors these show and `FUN_1403a68e0`'s check are not built.
pub(crate) fn delete_confirmed(lua: &Lua, item: i64) {
    let Some(u) = units(lua) else { return };
    let at = unpacked(item);
    let Some(i) = u.item_at(at.0, at.1) else { return };
    let deletable = data(lua).items.get(&i.item_id).is_some_and(|d| {
        d.flags & NOT_DELETABLE == 0 && (d.kind_flags & 0x100 == 0 || i.location != EQUIPPED_LOCATION)
    });
    if deletable {
        u.push_request(ClientRequest::ItemDelete(openstar_wire::ItemDeleteRequest {
            location: at.0,
            slot: at.1,
        }));
    }
}

/// The `SalvageItem` confirm button's click (`FUN_1403c1460`).
pub(crate) fn salvage_confirmed(lua: &Lua, item: i64) {
    let Some(u) = units(lua) else { return };
    let at = unpacked(item);
    if let Some(i) = u.item_at(at.0, at.1) {
        salvage(lua, &u, &i);
    }
}

/// `FUN_1403c1460`: 0x015E, unless instance flag 0x10 or the item forbids it. Returns whether it was asked for.
fn salvage(lua: &Lua, u: &Units, item: &ItemInstance) -> bool {
    let d = data(lua);
    let can = d.items.get(&item.item_id).is_some_and(|def| can_salvage(u, &d, def));
    if item.flags & 0x10 != 0 || !can {
        return false;
    }
    u.push_request(ClientRequest::ItemSalvage(openstar_wire::ItemSalvageRequest {
        location: wire((item.location, item.slot)),
        item_guid: item.guid,
    }));
    true
}

/// `FUN_1403998e0`: uses `item`, by what it is: a salvage container is salvaged, gear is equipped, an item with a spell casts it, decor goes to the
/// crate. Returns whether something was asked for.
fn use_item(lua: &Lua, u: &Units, item: &ItemInstance) -> bool {
    let d = data(lua);
    let Some(def) = d.items.get(&item.item_id) else { return false };
    let from = (item.location, item.slot);
    if auto_salvage(u, &d, def) && salvage(lua, u, item) {
        return true;
    }
    if def.is_equippable() && item.location != EQUIPPED_LOCATION {
        return equip_slot(lua, u, item, def).is_some_and(|to| move_item(lua, u, from, to));
    }
    let player = u.player().unwrap_or(0);
    if def.prerequisite != 0 && u.check_prerequisite(player, def.prerequisite) == Some(false) {
        return false;
    }
    if let Some(spell) = use_spell(u, &d, def) {
        // FUN_140398cc0: out of charges (0x19), or too low a level (0x1a).
        let level = u.get(player).map_or(0, |s| s.level);
        if def.max_charges != 0 && item.charges == 0 || level < def.required_level {
            return false;
        }
        send_use(u, item, spell, NOWHERE);
        return true;
    }
    if def.quest_activation == 0 && def.housing_decor != 0 {
        u.push_request(ClientRequest::DepositDecorItem(openstar_wire::DepositDecorItem { item_location: item.guid }));
        return true;
    }
    false
}

/// `FUN_140398cc0`: 0x0943 with the next client cast id. **PROVISIONAL**: the target is the player's for the target
/// types the client reads it for (1, 3, 5 and 8), else none; the local cast check is not made.
fn send_use(u: &Units, item: &ItemInstance, spell: u32, on: Place) {
    let target = match u.spells().get(spell).map(|s| s.target_type) {
        Some(1 | 3 | 5 | 8) => u.current_target(),
        _ => 0,
    };
    let client_cast_id = u.next_cast_id.get().wrapping_add(1);
    u.next_cast_id.set(client_cast_id);
    u.begin_own_cast(client_cast_id, spell, target);
    u.push_request(ClientRequest::ItemUse(openstar_wire::ItemUseRequest {
        client_cast_id,
        item_location: wire((item.location, item.slot)),
        target_unit_id: target,
        target_item_location: wire(on),
        ..Default::default()
    }));
}

/// An integer argument (`lua_tointeger`), 0 when it is none.
fn int(lua: &Lua, args: &Variadic<Value>, i: usize) -> i64 {
    args.get(i).map_or(0, |v| crate::costume::to_integer(lua, v))
}

/// The class's natives. Each does nothing, and gives nothing, on a window of another class (`FUN_1406d5fa0`).
pub(crate) fn add_bag_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // FUN_1406d6030.
    m.add_method("GetBagId", |lua, this, ()| Ok(location(lua, this.0)));
    // FUN_1406d6090 only lays the window out again.
    m.add_method("SetBagId", |_, _, _: Variadic<Value>| Ok(()));
    // FUN_1406d6160: the item at a place packed as `GetInventoryId` gives it. An ItemSlotWindow's (FUN_1406d9410)
    // takes no argument: its slot's item.
    m.add_method("GetItem", |lua, this, args: Variadic<Value>| {
        if let Some(i) = item_slot_window::item(lua, this.0) {
            return Ok(Some(LuaItem::Instance(i.guid)));
        }
        if location(lua, this.0).is_none() {
            return Ok(None);
        }
        let at = unpacked(int(lua, &args, 0));
        Ok(units(lua).and_then(|u| u.item_at(at.0, at.1)).map(|i| LuaItem::Instance(i.guid)))
    });
    // FUN_1406d61f0.
    m.add_method("IsItemABag", |lua, this, args: Variadic<Value>| {
        let at = unpacked(int(lua, &args, 0));
        let item = units(lua).filter(|_| location(lua, this.0).is_some()).and_then(|u| u.item_at(at.0, at.1));
        Ok(item.is_some_and(|i| data(lua).items.get(&i.item_id).is_some_and(|d| d.kind_flags & 0x100 != 0)))
    });
    // FUN_1406d62d0: the bag equipped as number 1 to 4.
    m.add_method("GetBagItem", |lua, this, args: Variadic<Value>| {
        let n = int(lua, &args, 0);
        if location(lua, this.0).is_none() || !(1..=4).contains(&n) {
            return Ok(None);
        }
        let item = units(lua).and_then(|u| u.item_at(EQUIPPED_LOCATION, n as u32 + 0x10));
        Ok(item.map(|i| LuaItem::Instance(i.guid)))
    });
    // FUN_1406d6370.
    m.add_method("IsBagEquipped", |lua, _, args: Variadic<Value>| Ok(int(lua, &args, 0) == 0));
    // FUN_1406d64f0.
    m.add_method("GetInventoryIdForBag", |lua, _, args: Variadic<Value>| {
        let n = int(lua, &args, 0);
        Ok(if (1..=4).contains(&n) { n + 0x10 } else { -1 })
    });
    // FUN_1406d6420.
    m.add_method("AssignBag", |lua, this, args: Variadic<Value>| {
        let (at, n) = (int(lua, &args, 0), int(lua, &args, 1));
        if let Some(u) = units(lua).filter(|_| location(lua, this.0).is_some() && (1..=4).contains(&n)) {
            move_item(lua, &u, unpacked(at), (EQUIPPED_LOCATION, n as u32 + 0x10));
        }
        Ok(())
    });
    // FUN_1406d6600 (FUN_1403ad100). PROVISIONAL: true for any bag and bag number.
    m.add_method("CanAssignBag", |lua, _, args: Variadic<Value>| {
        let at = unpacked(int(lua, &args, 0));
        let item = units(lua).and_then(|u| u.item_at(at.0, at.1));
        let bag = item.is_some_and(|i| data(lua).items.get(&i.item_id).is_some_and(|d| d.kind_flags & 0x100 != 0));
        Ok(bag && (1..=4).contains(&int(lua, &args, 1)))
    });
    // FUN_1406d6580, FUN_1406d6b00, FUN_1406d6bf0: always false.
    for name in ["CanRemoveBag", "CanDropItemInBag", "DropItemInBag"] {
        m.add_method(name, |_, _, _: Variadic<Value>| Ok(false));
    }
    // 0x140001ba0: nothing.
    m.add_method("SwapBagItems", |_, _, _: Variadic<Value>| Ok(()));
    // FUN_1406d67b0, FUN_1406d69a0, FUN_1406d6a40, FUN_1406d6ea0, FUN_1406d6f10.
    for name in ["GetBagCapacity", "GetTotalBagSlots"] {
        m.add_method(name, |lua, this, ()| Ok(active_slots(lua, location(lua, this.0).unwrap_or(INVENTORY_LOCATION))));
    }
    m.add_method("GetTotalEmptyBagSlots", |lua, this, ()| {
        Ok(empty_slots(lua, location(lua, this.0).unwrap_or(INVENTORY_LOCATION)))
    });
    m.add_method("AreAnyItemsNew", |lua, this, ()| {
        let loc = location(lua, this.0).unwrap_or(INVENTORY_LOCATION);
        Ok(units(lua).is_some_and(|u| any_item_new(&u, loc)))
    });
    m.add_method("DoAnyItemsBeginQuest", |lua, this, ()| {
        Ok(crate::item::any_item_begins_quest(lua, location(lua, this.0).unwrap_or(INVENTORY_LOCATION)))
    });
    // FUN_1406d6e80.
    m.add_method("MarkAllItemsAsSeen", |lua, this, ()| {
        if let (Some(loc), Some(u)) = (location(lua, this.0), units(lua)) {
            for i in u.items().iter().filter(|i| i.location == loc) {
                u.new_items.borrow_mut().remove(&i.guid);
            }
        }
        Ok(())
    });
    // FUN_1406d6ca0: `(item[, nCount = 1])`, a part of a stack on the mouse.
    m.add_method("StartSplitStack", |lua, this, args: Variadic<Value>| {
        let item = args.first().and_then(|v| instance_of(lua, v));
        let count = if args.len() > 1 { int(lua, &args, 1) } else { 1 };
        match item.filter(|_| location(lua, this.0).is_some()) {
            Some(i) => drag_item(lua, this.0, &i, SPLIT_STACK, count as u32, true),
            None => Ok(()),
        }
    });
    // FUN_1406d6880.
    m.add_method("SetSquareSize", |lua, this, args: Variadic<Value>| {
        let side = |i: usize| args.get(i).filter(|v| !v.is_nil()).map(|v| crate::costume::to_integer(lua, v) as i32);
        let (w, h) = (side(0), side(1));
        let width = window::laid_out(lua, this.0, |_, w| w.client.width() as i32)?.unwrap_or(0);
        with_bag(lua, this.0, |b| b.set_square_size(w, h, width))
    });
    // FUN_1406d6800.
    m.add_method("SetBoxesPerRow", |lua, this, args: Variadic<Value>| {
        let n = if args.is_empty() { 4 } else { int(lua, &args, 0) as i32 };
        with_bag(lua, this.0, |b| b.columns = n.max(1))
    });
    // FUN_1406d6f80, FUN_1406d7000, FUN_1406d7080, FUN_1406d7160.
    m.add_method("SetNewQuestOverlaySprite", |lua, this, args: Variadic<Value>| {
        let name = window::string_arg(args.first());
        with_bag(lua, this.0, |b| b.new_quest_sprite = name)
    });
    m.add_method("SetNewItemOverlaySprite", |lua, this, args: Variadic<Value>| {
        let name = window::string_arg(args.first());
        with_bag(lua, this.0, |b| b.new_item_sprite = name)
    });
    m.add_method("SetCannotUseSprite", |lua, this, args: Variadic<Value>| {
        let name = window::string_arg(args.first());
        let color = args.get(1).and_then(|v| window::color_arg(lua, v));
        with_bag(lua, this.0, |b| {
            b.cannot_use_sprite = name;
            if let Some(c) = color {
                b.cannot_use_color = c;
            }
        })
    });
    m.add_method("SetCannotUseColor", |lua, this, args: Variadic<Value>| {
        let color = args.first().and_then(|v| window::color_arg(lua, v));
        with_bag(lua, this.0, |b| {
            if let Some(c) = color {
                b.cannot_use_color = c;
            }
        })
    });
    // FUN_1406d71d0: an error for anything but a function.
    m.add_method("SetItemSortComparer", |lua, this, f: Function| {
        with_state(lua, this.0, |s| {
            s.comparer = Some(f);
            s.resort.set(true);
        })
    });
    // FUN_1406d74a0.
    m.add_method("SetSort", |lua, this, args: Variadic<Value>| {
        let on = args.first().is_some_and(|v| !matches!(v, Value::Nil | Value::Boolean(false)));
        with_state(lua, this.0, |s| {
            s.sort = on;
            s.resort.set(true);
        })
    });
}

fn with_bag(lua: &Lua, id: WindowId, f: impl FnOnce(&mut openstar_ui::BagData)) -> mlua::Result<()> {
    window::write(lua, id, |w| {
        if let Some(b) = w.bag.as_mut() {
            f(b);
        }
    })
}

fn with_state(lua: &Lua, id: WindowId, f: impl FnOnce(&mut BagState)) -> mlua::Result<()> {
    if location(lua, id).is_some() {
        f(ui(lua)?.bags.borrow_mut().entry(id).or_default());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldowns_are_written_short() {
        let texts = [0, 40, 500, 1000, 99_999, 100_000, 3_599_999, 7_200_000].map(cooldown_text);
        assert_eq!(texts, ["", ".0s", ".5s", "1s", "99s", "2m", "60m", "2h"]);
    }

    #[test]
    fn the_sort_is_stable_and_survives_a_bad_comparer() {
        let sorted = merge_sort(vec![(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd'), (0, 'e')], &mut |a, b| a.0 > b.0);
        assert_eq!(sorted, [(0, 'e'), (1, 'b'), (1, 'd'), (2, 'a'), (2, 'c')]);
        let mut all = merge_sort((0..50).collect(), &mut |_, _| true);
        all.sort();
        assert_eq!(all, (0..50).collect::<Vec<_>>());
    }
}
