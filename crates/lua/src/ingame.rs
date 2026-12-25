//! The globals the in-game environment registers: GameMgr's 68 functions (`Print`, `GetUnit`, `IsInGame`, ...,
//! the array at `0x140c59af0`) and its 38 `Event_*` functions (`Event_FireGenericEvent`, ..., `0x140c59100`), as
//! listed in `generated/lua_libs.rs`.
//!
//! The ones built here follow their natives; the others raise an error naming the native, like the catalogue's
//! libraries ([`crate::catalog`]).

use mlua::{Function, Lua, MultiValue, Value, Variadic};

use crate::catalog::unimplemented;
use crate::generated::lua_libs::{INGAME_EVENT_GLOBALS, INGAME_GLOBALS};
use crate::host::host;
use crate::unit::{units, LuaUnit};

/// Install every in-game global on `lua`'s globals.
pub fn install_ingame_globals(lua: &Lua) -> mlua::Result<()> {
    let g = lua.globals();
    for &(name, addr) in INGAME_GLOBALS.iter().chain(INGAME_EVENT_GLOBALS) {
        let f = match native(lua, name)? {
            Some(f) => f,
            None => unimplemented(lua, "_G", name, addr)?,
        };
        g.raw_set(name, f)?;
    }
    Ok(())
}

/// One integer, or no value at all (the client pushes nothing).
fn some_or_nothing(v: Option<u32>) -> MultiValue {
    v.map_or_else(MultiValue::new, |v| MultiValue::from_vec(vec![Value::Integer(i64::from(v))]))
}

/// `ChatChannel.tbl` `Datachron`, the type `FUN_14050d0b0` posts on.
const DATACHRON_CHANNEL: u32 = 0x17;

/// A global that fires `event`, then ends the player's interaction when it is of type `ends`.
fn fire_global(lua: &Lua, event: &'static str, ends: Option<u32>) -> mlua::Result<Function> {
    lua.create_function(move |lua, _: MultiValue| {
        host(lua).fire(lua, event, &MultiValue::new());
        if let Some(u) = units(lua).filter(|u| ends == Some(u.interaction().1)) {
            crate::ui_event::fire_now(lua, &u, || u.end_interaction());
        }
        Ok(())
    })
}

/// The globals implemented here.
fn native(lua: &Lua, name: &str) -> mlua::Result<Option<Function>> {
    // FUN_14042ef80..FUN_14042f440, the `Event_Cancel*` globals ([`crate::interaction`]).
    if let Some(f) = crate::interaction::cancel_global(lua, name)? {
        return Ok(Some(f));
    }
    if let Some(f) = crate::cinematic::global(lua, name)? {
        return Ok(Some(f));
    }
    if let Some(f) = crate::game_exit::global(lua, name)? {
        return Ok(Some(f));
    }
    if let Some(f) = crate::vendor::global(lua, name)? {
        return Ok(Some(f));
    }
    let f = match name {
        // FUN_14042e320: `FUN_1400e9d50(host, L)`, the dispatcher PreGame's `Event_FireGenericEvent` also uses:
        // the event named by argument 1, to every handler, with the other arguments unchanged.
        "Event_FireGenericEvent" => lua.create_function(|lua, (event, args): (String, MultiValue)| {
            host(lua).fire(lua, &event, &args);
            Ok(())
        })?,
        // FUN_14050da00: the text formatter ([`crate::weasel`]) over the arguments from 2 on.
        "String_GetWeaselString" => {
            lua.create_function(|lua, (format, args): (Option<String>, Variadic<Value>)| {
                Ok(crate::spell_tokens::format(lua, &format.unwrap_or_default(), &crate::weasel::lua_args(lua, &args)?))
            })?
        }
        // FUN_140512010: argument 1 (`tolstring`, else "") into the chat log's channel 3 (`FUN_140003890`). No
        // chat log is kept yet, so it goes to the log.
        // FUN_14050e160 / FUN_14050e4b0: the support ticket categories (`crate::bug_report`).
        "PlayerTicket_GetErrorTypeList" => lua.create_function(|lua, ()| crate::bug_report::ticket_categories(lua))?,
        "PlayerTicket_GetSubtype" => lua.create_function(|lua, category: Option<f64>| {
            crate::bug_report::ticket_subcategories(lua, category)
        })?,
        // FUN_14050a030 / FUN_14050a130: a pet's valid stance mask and stance, the pet id read as an integer
        // (`FUN_1400f26a0`, 0 for nil); nothing without the pet (`crate::pet`).
        "Pet_GetValidStances" => lua.create_function(|lua, v: Value| {
            let id = crate::costume::int_arg(lua, v, 0, "Pet_GetValidStances")? as u32;
            Ok(some_or_nothing(units(lua).and_then(|u| u.pet_valid_stances(id))))
        })?,
        "Pet_GetStance" => lua.create_function(|lua, v: Value| {
            let id = crate::costume::int_arg(lua, v, 0, "Pet_GetStance")? as u32;
            Ok(some_or_nothing(units(lua).and_then(|u| u.pet_stance(id))))
        })?,
        // FUN_14050bcd0, both names: the current zone's name (`crate::zone`).
        "GetCurrentZoneName" | "GetCurrentSubZoneName" => {
            lua.create_function(|lua, ()| Ok(crate::zone::current_zone_name(lua)))?
        }
        // FUN_14050c310: whether shortcut bar `n` (world `+0x10C0`) is shown; no argument means bar 7
        // (`FloatingSpellBar`), and a bar past 8 is not. A negative bar reads before the array in the client; it
        // answers false here.
        "IsActionBarSetVisible" => lua.create_function(|lua, bar: Option<f64>| {
            let bar = bar.map_or(7, |b| b as i64);
            Ok(usize::try_from(bar).ok().is_some_and(|b| units(lua).is_some_and(|u| u.shortcut_bar_shown(b))))
        })?,
        "Print" => lua.create_function(|_, args: MultiValue| {
            let text = match args.front() {
                Some(Value::String(s)) => s.to_string_lossy(),
                Some(Value::Integer(i)) => i.to_string(),
                Some(Value::Number(n)) => n.to_string(),
                _ => String::new(),
            };
            log::info!(target: "lua::chat", "{text}");
            Ok(())
        })?,
        // The `Event_*` globals that fire one event with no arguments, `FUN_14042e350` .. `FUN_14042e5e0`: the event, and
        // the interaction type the native then ends (0x07EA) when it is the player's.
        "Event_ToggleCodex" => fire_global(lua, "ToggleCodex", None)?,
        "Event_ToggleQuestLog" => fire_global(lua, "ToggleQuestLog", None)?,
        "Event_HideQuestLog" => fire_global(lua, "HideQuestLog", None)?,
        "Event_ToggleAchievementWindow" => fire_global(lua, "ToggleAchievementWindow", None)?,
        "Event_ToggleMailWindow" => fire_global(lua, "ToggleMailWindow", None)?,
        "Event_CloseCraftingWindow" => fire_global(lua, "CloseCraftingWindow", None)?,
        // FUN_14050c500 / FUN_14050c7f0: the same.
        "ToggleInventory" => fire_global(lua, "ToggleInventory", None)?,
        "ToggleTradeSkillsInventory" => fire_global(lua, "ToggleTradeSkillsInventory", None)?,
        // FUN_14050c790 / FUN_14050c820: with whether argument 1 is true, and with false.
        "ShowInventory" => lua.create_function(|lua, show: Value| {
            let show = !matches!(show, Value::Nil | Value::Boolean(false));
            host(lua).fire(lua, "ShowInventory", &MultiValue::from_vec(vec![Value::Boolean(show)]));
            Ok(())
        })?,
        "ToggleAbilitiesWindow" => lua.create_function(|lua, _: MultiValue| {
            host(lua).fire(lua, "ToggleAbilitiesWindow", &MultiValue::from_vec(vec![Value::Boolean(false)]));
            Ok(())
        })?,
        // 0x140001ba0, which does nothing.
        "ToggleCharacterWindow" | "GetAbilitiesWindow" | "GetCharacterWindow" | "GetResourceCooldownPercent" => {
            lua.create_function(|_, _: MultiValue| Ok(()))?
        }
        "Event_CloseVendorWindow" => fire_global(lua, "CloseVendorWindow", Some(0x31))?,
        "Event_CloseTradeskillTrainerWindow" => fire_global(lua, "CloseTradeskillTrainerWindow", Some(0x2b))?,
        "Event_CloseBankWindow" => fire_global(lua, "HideBank", Some(0x42))?,
        "Event_CloseRealmBankWindow" => fire_global(lua, "HideRealmBank", Some(0x43))?,
        // FUN_14042e3b0: `ShowQuestLog(idQuest)`, 0 without an argument.
        "Event_ShowQuestLog" => lua.create_function(|lua, id: Value| {
            let id = crate::costume::int_arg(lua, id, 0, "Event_ShowQuestLog")?;
            host(lua).fire(lua, "ShowQuestLog", &MultiValue::from_vec(vec![Value::Integer(id as i64)]));
            Ok(())
        })?,
        // FUN_14050d0b0: `(idCreature, strText)`: the text on the Datachron channel, in the name of the creature; nothing
        // for no text or a creature without a row (`FUN_1404835c0`).
        "Chat_PostDatachronMsg" => lua.create_function(|lua, (id, text): (Value, Option<String>)| {
            let id = crate::costume::int_arg(lua, id, 0, "Chat_PostDatachronMsg")? as u32;
            if let (Some(u), Some(text)) = (units(lua), text) {
                if let Some(name) = u.creature_names.get(&id).cloned() {
                    u.system_line(DATACHRON_CHANNEL, 0, text.encode_utf16().collect(), name);
                }
            }
            Ok(())
        })?,
        // FUN_14042e610: `FUN_140437a10(tutorials, id, popup, wnd, x, y, z = 1)`, which raises
        // `ShowTutorial(id, bPopup, strContext, nAnchor, bFlag2[, wnd, x, y, z])` for a tutorial whose `Tutorial.tbl`
        // row the manager holds (`+0x08`), not yet seen (`+0x28`, and the character's set at `+0x48` for a
        // popup), whose `tutorialCategoryEnum` bit is set in the visibility mask (`DAT_140c3b3a0`, filled at run
        // time; flags bit 2 skips it), whose `requiredLevel` the player has reached and whose `prerequisiteId` is
        // met. PROVISIONAL: the manager is not modelled, so every tutorial takes the path for one it does not hold,
        // which raises nothing.
        "Event_ShowTutorial" => lua.create_function(|_, _: MultiValue| Ok(()))?,
        // 0x14050bd50: sets the world's reload flag (`+0x7328`) and nothing else; the reload runs at the start of
        // the next frame's UI update ([`crate::LuaRuntime::take_reload_request`]).
        "RequestReloadUI" => lua.create_function(|lua, _: MultiValue| {
            host(lua).reload_ui.set(true);
            Ok(())
        })?,
        // 0x1400448e0: always true here (the in-game environment).
        "IsInGame" => lua.create_function(|_, ()| Ok(true))?,
        // 0x140044a40: whether the world (`DAT_140c65898`) exists: the in-game Lua state has one when it carries
        // the unit store.
        "IsGameValid" => lua.create_function(|lua, ()| Ok(units(lua).is_some()))?,
        // 0x140019200 / 0x140019230: the demo flag and type (`DAT_140c635f0 + 0x1648` / `+0x164c`). Openstar is
        // never the demo build, as in PreGame.
        "IsDemo" => lua.create_function(|_, ()| Ok(false))?,
        "GetDemoType" => lua.create_function(|_, ()| Ok(0))?,
        // FUN_14050c130: `GetUnit(id)`, the unit with that id if the client has it, else nothing.
        "GetUnit" => lua.create_function(|lua, id: Value| {
            let id = match id {
                Value::Integer(i) => u32::try_from(i).ok(),
                Value::Number(n) => Some(n as u32),
                _ => None,
            };
            let known = id.filter(|id| units(lua).is_some_and(|u| u.get(*id).is_some()));
            match known {
                Some(id) => Ok(MultiValue::from_vec(vec![Value::UserData(lua.create_userdata(LuaUnit(id))?)])),
                None => Ok(MultiValue::new()),
            }
        })?,
        // FUN_14050dfb0: the name of a `Creature2` row (`crate::unit_identity`).
        "Creature_GetName" => lua.create_function(crate::unit_identity::creature_name)?,
        // FUN_14050c1d0: the unit under the mouse (`world + 0x64c4`, `crate::targeting`), nothing when none is.
        "GetMouseOverUnit" => lua.create_function(|lua, _: MultiValue| {
            match units(lua).map(|u| u.mouse_over()).filter(|&id| id != 0) {
                Some(id) => Ok(MultiValue::from_vec(vec![Value::UserData(lua.create_userdata(LuaUnit(id))?)])),
                None => Ok(MultiValue::new()),
            }
        })?,
        other => return crate::xp::global(lua, other),
    };
    Ok(Some(f))
}
