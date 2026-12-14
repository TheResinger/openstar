//! `DialogSys` (preloaded, `FUN_14050f270`): the NPC dialog the client keeps at `DAT_140c7dc60` (state, NPC unit,
//! communicator creature, the response text and the response lists per state), and the library the Dialog and
//! FloatText addons read it through.
//!
//! The client builds a dialog's responses itself when 0x0357 DialogStart arrives (`FUN_140554510` →
//! `FUN_1405546b0`, from `Creature2` quest lists, the quest log and the unit's services). That is not built yet, so
//! no dialog opens here: the state stays `DialogState_Inactive`, with no responses. 0x0358 DialogEnd and
//! `DialogSys.End` reset it and fire `Dialog_Close` as the client does.

use mlua::{Lua, MultiValue, Table, Value};

use crate::host::host;
use crate::module::ApiModule;
use crate::unit::{units, LuaUnit, Units};

/// The `DialogState_*` constants `FUN_14050f270` sets on `DialogSys` (directly, not in a sub-table).
pub mod dialog_state {
    pub const INACTIVE: u32 = 0;
    pub const TOPIC_CHOICE: u32 = 1;
    pub const QUEST_ACCEPT: u32 = 2;
    pub const QUEST_COMPLETE: u32 = 3;
    pub const QUEST_INCOMPLETE: u32 = 4;
    pub const VENDING: u32 = 5;
    pub const TRAINING: u32 = 6;
    pub const TRADESKILL_TRAINING: u32 = 7;
    pub const CRAFTING_STATION: u32 = 8;
}

const STATES: &[(&str, i64)] = &[
    ("DialogState_Inactive", 0),
    ("DialogState_TopicChoice", 1),
    ("DialogState_QuestAccept", 2),
    ("DialogState_QuestComplete", 3),
    ("DialogState_QuestIncomplete", 4),
    ("DialogState_Vending", 5),
    ("DialogState_Training", 6),
    ("DialogState_TradeskillTraining", 7),
    ("DialogState_CraftingStation", 8),
];

/// The open dialog (`DAT_140c7dc60`).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct DialogTracker {
    /// `+0x00`: a [`dialog_state`].
    pub state: u32,
    /// `+0x04` (`DAT_140c7dc64`): the NPC's unit, 0 for none.
    pub npc_unit: u32,
    /// `+0x08` (`DAT_140c7dc68`): the communicator's creature, 0 for none.
    pub comm_creature: u32,
    /// `+0x50` (`DAT_140c7dcb0`): the response text. `None` until the client first allocates it; ending a dialog
    /// empties it without freeing it.
    pub response_text: Option<String>,
}

impl Units {
    /// The open dialog's [`dialog_state`] (`DialogSys.GetState`).
    pub fn dialog_state(&self) -> u32 {
        self.dialog.borrow().state
    }

    /// `FUN_14050f770` without its event: empties the response text, sets the state to `Inactive` and forgets
    /// the NPC (`FUN_140554ea0`). With the dialog's NPC still known, the client also turns it back
    /// (`unit + 0xef0 = 3`) and, if the player's interaction (`world + 0x6644`) is `0x25` TalkTo, sends 0x07EA
    /// `{0, 0x65}`. **PROVISIONAL**: no interaction is tracked yet, and no dialog opens, so neither happens here.
    pub(crate) fn end_dialog(&self) {
        let mut d = self.dialog.borrow_mut();
        if let Some(text) = d.response_text.as_mut() {
            text.clear();
        }
        d.state = dialog_state::INACTIVE;
        d.npc_unit = 0;
        d.comm_creature = 0;
    }

    /// 0x0358 DialogEnd (`0x1403eecd1` → `FUN_14050f770`): ends the dialog and queues `Dialog_Close`. The
    /// message's one field is not read.
    pub(crate) fn dialog_ended(&self) {
        self.end_dialog();
        self.fire("Dialog_Close", Vec::new());
    }
}

/// `DialogSys`. Reads the dialog of the attached [`Units`].
#[derive(Default)]
pub struct DialogSysLib;

impl ApiModule for DialogSysLib {
    fn name(&self) -> &'static str {
        "DialogSys"
    }

    /// `DialogSys` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14050f600: the state as a number.
        t.set(
            "GetState",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.dialog_state())))?,
        )?;
        // FUN_14050f630: `GetResponses(idQuest)`, a list of `DialogResponse`s from the current state's list
        // (`FUN_140556670`), or nothing when that list is empty. No responses are built yet (module docs).
        t.set("GetResponses", lua.create_function(|_, _: MultiValue| Ok(MultiValue::new()))?)?;
        // FUN_14050f770: ends the dialog and fires `Dialog_Close`. Returns nothing.
        t.set(
            "End",
            lua.create_function(|lua, _: MultiValue| {
                if let Some(u) = units(lua) {
                    u.end_dialog();
                }
                host(lua).fire(lua, "Dialog_Close", &MultiValue::new());
                Ok(())
            })?,
        )?;
        // FUN_14050f800: `GetViewableQuest(idQuest)`, the `Quest` of a quest response (types 6, 7, 8, 10, 11 or
        // 13) for that quest in any state's list, or nothing. There are no responses yet.
        t.set("GetViewableQuest", lua.create_function(|_, _: MultiValue| Ok(MultiValue::new()))?)?;
        // 0x14050f8a0: the communicator creature, nothing when 0.
        t.set(
            "GetCommCreatureId",
            lua.create_function(|lua, ()| {
                let id = units(lua).map_or(0, |u| u.dialog.borrow().comm_creature);
                Ok(if id == 0 { MultiValue::new() } else { MultiValue::from_vec(vec![Value::Integer(id.into())]) })
            })?,
        )?;
        // 0x14050f8d0 → FUN_140649870: nothing without an NPC, nil for an NPC the client no longer has, else its
        // `Unit`.
        t.set(
            "GetNPC",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                let id = u.dialog.borrow().npc_unit;
                if id == 0 {
                    return Ok(MultiValue::new());
                }
                let v = match u.get(id) {
                    Some(_) => Value::UserData(lua.create_userdata(LuaUnit(id))?),
                    None => Value::Nil,
                };
                Ok(MultiValue::from_vec(vec![v]))
            })?,
        )?;
        // FUN_14050fa10: the response text, nil before the client first allocates it.
        t.set(
            "GetResponseText",
            lua.create_function(|lua, ()| Ok(units(lua).and_then(|u| u.dialog.borrow().response_text.clone())))?,
        )?;
        // FUN_14050fa60: with an NPC the client has, bit 9 of its flags (`unit + 0x28`); otherwise nothing.
        // **PROVISIONAL**: that flag is not kept on the units yet, so it reads false.
        t.set(
            "IsItemQuestGiver",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                let id = u.dialog.borrow().npc_unit;
                Ok(if id != 0 && u.get(id).is_some() {
                    MultiValue::from_vec(vec![Value::Boolean(false)])
                } else {
                    MultiValue::new()
                })
            })?,
        )?;
        // `GetNPCText` (FUN_14050f8f0) is left out: it builds a text object from the NPC's text ids
        // (`DAT_140c7dc98`, `FUN_1407421d0`) that is not modelled yet, and only an open dialog reads it.
        set_states(&t)?;
        Ok(t)
    }
}

/// The constants sit on the library itself, not in an enum sub-table.
fn set_states(t: &Table) -> mlua::Result<()> {
    for &(name, value) in STATES {
        t.set(name, value)?;
    }
    Ok(())
}
