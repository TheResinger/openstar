//! The `ActionConfirmButton` window class: `Window:SetActionData(eType, data)` and what a click does.
//!
//! `SetActionData` (`FUN_140526610`) frees the button's previous action object (`+0x5c0`), stores the type
//! (`+0x5b8`), builds the action object for it (a switch over `GameLib.CodeEnumConfirmButtonType`, each type its
//! own vtable) and hands the Lua arguments to the object's `vtable+0x18`. A click runs the object's `vtable+0x08`.
//!
//! Built so far:
//! - `SaveKeyBinding` (35, vtable `0x140b6ac40`): `FUN_140521a70` reads one record per entry of the table (the
//!   second argument) with `FUN_1406f4860`: `idAction`, then `arInputs[1..3]` each read like
//!   `GetInputKeyNameText`'s argument (`FUN_1406f46d0`: `eDevice`, and for a device other than 0 `nCode` and
//!   `eModifier`). The click is `FUN_1405212e0` ([`crate::unit::Units::save_key_bindings`]), which ends by firing
//!   the window event `KeyBindingSaved` on the button (`FUN_1400d4040`).
//!
//! - `DeleteItem` (3), `SalvageItem` (4) and `EquipItem` (5): the item's place as `GetInventoryId` gives it, for
//!   the last with an optional destination. The clicks (`FUN_140516160`, `FUN_1405156d0`, `FUN_140516320`) send
//!   0x0149, 0x015E or 0x0182 ([`crate::bag_window`]) and fire `DeleteItemRequested(iData)`,
//!   `SalvageItemRequested(iData)` or `EquipItemRequested(iData)` on the button.
//! - `LootItem` (6): a drop's id. The click (`FUN_140516ae0`) sends 0x014F with `confirmed` ([`crate::loot`]) and fires
//!   `LootItemRequested(nLootId)` on the button.
//! - `WakeHereService` (34), no data: the click (`FUN_140520f80`), when the account holds the Service Token price
//!   and the player has a unit, sends 0x015A with type 0x40 ([`crate::unit::Units::resurrect_with_service_tokens`])
//!   and fires `WakeHereServiceTokenCompleted` on the button.
//!
//! Every other type is stored and its click logged, unbuilt. PROVISIONAL: the button also signals `ButtonSignal`
//! like a push button; whether the client's class does is not traced (the stock forms bind none on it).

use mlua::{Lua, Table, Value};
use openstar_ui::{EventArg, WindowId};

use crate::keybinding::{Key, SavedBinding, SAVED_SLOTS};
use crate::unit::{units, ClientRequest};
use crate::window::ui;

/// `GameLib.CodeEnumConfirmButtonType.SaveKeyBinding`.
pub const CONFIRM_SAVE_KEY_BINDING: i64 = 35;
/// `CodeEnumConfirmButtonType.DeleteItem`, `SalvageItem` and `EquipItem`.
const CONFIRM_DELETE_ITEM: i64 = 3;
const CONFIRM_SALVAGE_ITEM: i64 = 4;
const CONFIRM_EQUIP_ITEM: i64 = 5;
/// `CodeEnumConfirmButtonType.LootItem`.
const CONFIRM_LOOT_ITEM: i64 = 6;
/// `CodeEnumConfirmButtonType.WakeHereService`.
const CONFIRM_WAKE_HERE_SERVICE: i64 = 34;

/// What `SetActionData` stored on a button.
#[derive(Debug, Clone)]
pub(crate) enum ActionData {
    SaveKeyBinding(Vec<SavedBinding>),
    /// The item's place.
    DeleteItem(i64),
    /// The item's place.
    SalvageItem(i64),
    /// The item's place and where it goes (0 for wherever it fits).
    EquipItem(i64, i64),
    /// The drop.
    LootItem(i64),
    WakeHereService,
    /// A type not built yet.
    Other(i64),
}

/// `Window:SetActionData(eType, ...)`.
pub(crate) fn set_action_data(lua: &Lua, id: WindowId, kind: i64, data: Value, more: Value) -> mlua::Result<()> {
    let place = |v: &Value| crate::costume::to_integer(lua, v);
    let stored = match kind {
        CONFIRM_DELETE_ITEM => ActionData::DeleteItem(place(&data)),
        CONFIRM_SALVAGE_ITEM => ActionData::SalvageItem(place(&data)),
        CONFIRM_EQUIP_ITEM => ActionData::EquipItem(place(&data), place(&more)),
        CONFIRM_LOOT_ITEM => ActionData::LootItem(place(&data)),
        CONFIRM_WAKE_HERE_SERVICE => ActionData::WakeHereService,
        CONFIRM_SAVE_KEY_BINDING => ActionData::SaveKeyBinding(match data {
            Value::Table(t) => read_key_bindings(&t)?,
            _ => Vec::new(),
        }),
        other => ActionData::Other(other),
    };
    ui(lua)?.action_data.borrow_mut().insert(id, stored);
    Ok(())
}

/// `FUN_140521a70`: the records of `arKeyBindings`. PROVISIONAL: the client reads as many entries as the input
/// manager's list holds (`vtable+0x140`); the table's sequence is read here.
fn read_key_bindings(t: &Table) -> mlua::Result<Vec<SavedBinding>> {
    let mut out = Vec::new();
    for entry in t.sequence_values::<Table>() {
        let entry = entry?;
        let mut keys = [Key::default(); SAVED_SLOTS];
        if let Some(inputs) = entry.get::<Option<Table>>("arInputs")? {
            for (i, k) in keys.iter_mut().enumerate() {
                if let Some(input) = inputs.get::<Option<Table>>(i + 1)? {
                    *k = read_input(&input)?;
                }
            }
        }
        out.push(SavedBinding { action_id: int(&entry, "idAction")?, keys });
    }
    Ok(out)
}

/// `FUN_1406f46d0`: one input key table.
fn read_input(t: &Table) -> mlua::Result<Key> {
    let device = int(t, "eDevice")?;
    Ok(match device {
        0 => Key::default(),
        _ => Key { device, code: int(t, "nCode")?, modifiers: int(t, "eModifier")? },
    })
}

/// A number field as the client's 32-bit value; missing fields read as 0.
fn int(t: &Table, k: &str) -> mlua::Result<u32> {
    Ok(t.get::<Option<f64>>(k)?.map_or(0, |v| v as i64 as u32))
}

/// A click on `id`: runs its action if `SetActionData` gave it one.
pub(crate) fn clicked(lua: &Lua, id: WindowId) -> mlua::Result<()> {
    let ui = ui(lua)?;
    let Some(data) = ui.action_data.borrow().get(&id).cloned() else { return Ok(()) };
    match data {
        ActionData::SaveKeyBinding(records) => {
            if let Some(u) = units(lua) {
                u.save_key_bindings(&records);
            }
            ui.tree.borrow_mut().push_event("KeyBindingSaved", id, Vec::new());
        }
        ActionData::DeleteItem(item) => {
            crate::bag_window::delete_confirmed(lua, item);
            ui.tree.borrow_mut().push_event("DeleteItemRequested", id, vec![EventArg::Int(item)]);
        }
        ActionData::SalvageItem(item) => {
            crate::bag_window::salvage_confirmed(lua, item);
            ui.tree.borrow_mut().push_event("SalvageItemRequested", id, vec![EventArg::Int(item)]);
        }
        ActionData::EquipItem(item, to) => {
            crate::bag_window::equip_confirmed(lua, item, to);
            ui.tree.borrow_mut().push_event("EquipItemRequested", id, vec![EventArg::Int(item)]);
        }
        ActionData::LootItem(drop) => {
            if units(lua).is_some_and(|u| u.request_loot(drop as u32, true)) {
                ui.tree.borrow_mut().push_event("LootItemRequested", id, vec![EventArg::Int(drop)]);
            }
        }
        ActionData::WakeHereService => {
            if let Some((u, request)) = units(lua).and_then(|u| u.resurrect_with_service_tokens().map(|r| (u, r))) {
                u.push_request(ClientRequest::Resurrect(request));
                ui.tree.borrow_mut().push_event("WakeHereServiceTokenCompleted", id, Vec::new());
            }
        }
        ActionData::Other(kind) => ui.warn_once(&format!("ActionConfirmButton type {kind}")),
    }
    Ok(())
}
