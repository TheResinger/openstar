//! `GameLib.GetGameCommand(eCommand)`: one of the client's game commands, which the Non-Combat Spellbook lists and
//! drags onto the action bars.
//!
//! **Commands.** `FUN_1405b3270` fills the 36 slots of `DAT_140c89d80` (`CodeEnumGameCommandType`) with one
//! shortcut object each; slots 7, 22, 24 and 25 stay empty. Each object is built by `FUN_1405c7150(obj, type)`, its
//! action type (`+0x08`) 1 for the gadget (`FUN_14077e0c0`) and 3 for every other.
//!
//! **Native** (`FUN_140702c60`): nil without a player (`world + 0x78`), for an id past 35 or an empty slot. Else:
//! - `nGameCommandId`; `strName` (`FUN_1405b2fe0`, [`command_name`]); `eActionType` (`+0x08`);
//! - `itemAbility` when the object holds an item (`+0x140`), as a `Game.Item` (`FUN_140415c70`);
//! - `splAbility` when the object's spell (vtable `+0x80`, `FUN_1405c8450`: for type 3, the spell record of its
//!   `+0x114` when there is a player) exists, as a `Game.Spell` of `+0x114` (`FUN_1403d3470`);
//! - `strIcon` (vtable `+0xb0`, [`command_icon`]).
//!
//! Sprint's spell (`+0x114`, `FUN_1403982a0(world, 1)`) is `GameFormula` 415's `dataint` at a state: 3 while the
//! player rides a unit of kind 7, else 0. Its icon is the spell's (`Spell4Base.icon`), "" without one
//! (`FUN_14077e8b0`). The gadget's icon is the icon of the item in equipped slot 11 (`FUN_14077e270`), else
//! `Icon_ItemMisc_gadget_0001`.
//!
//! **PROVISIONAL / not modelled:** Sprint's states 1 (`FUN_14047be40`) and 2 (`FUN_14039e1a0`); the gadget's item
//! and spell (`FUN_1405c7ad0`), the default attack's spell (`FUN_140397740`, `FUN_1405c7620`) and the class innate's
//! (`world + 0x6d90`, `FUN_1405c7620`), so those three have neither `itemAbility` nor `splAbility`. The client
//! builds the objects once (`FUN_1405b3270`); here they are read when asked.

use mlua::{Lua, Table, Value};

use crate::buff::LuaSpell;
use crate::unit::{units, Units};

/// The name `FUN_1405b2fe0` gives an id with no text, and `GetGameCommand` an id past 35.
pub const UNKNOWN_COMMAND: &str = "Unknown game command";

/// `FUN_1405b2fe0`'s text per command, 0 where it returns [`UNKNOWN_COMMAND`] or depends on the path.
const COMMAND_TEXTS: [u32; 36] = [
    500_327, 136_284, 131_101, 136_286, 48_416, 136_287, 131_017, 0, 131_015, 131_012, 0, 0, 136_293, 136_294,
    136_295, 136_296, 0, 130_990, 0, 0, 0, 0, 0, 616_916, 0, 0, 577_405, 577_406, 0, 0, 596_986, 596_987, 596_988,
    596_989, 596_993, 596_994,
];

/// Command 10 (path action): Soldier and Settler, Scientist, Explorer.
const PATH_ACTION_TEXTS: [u32; 3] = [131_013, 136_297, 136_298];
/// Command 11 (scanbot): summoned, dismissed.
const SCANBOT_TEXTS: [u32; 2] = [166_989, 166_987];

/// Every text the names use, for the host to load.
pub fn command_text_ids() -> impl Iterator<Item = u32> {
    COMMAND_TEXTS.into_iter().filter(|&id| id != 0).chain(PATH_ACTION_TEXTS).chain(SCANBOT_TEXTS)
}

/// The slots `FUN_1405b3270` leaves empty.
pub(crate) const EMPTY_SLOTS: [u32; 4] = [7, 22, 24, 25];

const GADGET: u32 = 0;
const SPRINT: u32 = 5;
const PATH_ACTION: u32 = 10;
const SCANBOT: u32 = 11;

/// Sprint's spells by state (`FUN_1403982a0` with `param_2 = 1`).
const SPRINT_FORMULA: u32 = 415;
/// Equipped slot 11, the gadget (`FUN_14077e270`, inventory key `{0, 0xb}`).
const GADGET_SLOT: u32 = 11;
const PATH_SCIENTIST: u32 = 2;
const PATH_EXPLORER: u32 = 3;

const GADGET_ICON: &str = "Icon_ItemMisc_gadget_0001";
const DONUT_ICON: &str = "Icon_ItemMisc_UI_Item_Donut";

/// `FUN_1405b2fe0` for `id <= 35`.
pub fn command_name(u: &Units, id: u32) -> String {
    let text = |id: u32| u.ui_texts.get(&id).cloned().unwrap_or_default();
    let path = u.paths();
    match id {
        // 0x1405b3078: no path manager gives the unknown name.
        PATH_ACTION => match path.map(|p| p.active) {
            None => UNKNOWN_COMMAND.to_string(),
            Some(PATH_SCIENTIST) => text(PATH_ACTION_TEXTS[1]),
            Some(PATH_EXPLORER) => text(PATH_ACTION_TEXTS[2]),
            Some(_) => text(PATH_ACTION_TEXTS[0]),
        },
        // 0x1405b30b2: only for a Scientist; the scanbot (`+0xc0`) picks stop or start.
        SCANBOT => match path {
            Some(p) if p.active == PATH_SCIENTIST => text(SCANBOT_TEXTS[usize::from(p.scanbot == 0)]),
            _ => UNKNOWN_COMMAND.to_string(),
        },
        _ => match COMMAND_TEXTS.get(id as usize) {
            Some(&t) if t != 0 => text(t),
            _ => UNKNOWN_COMMAND.to_string(),
        },
    }
}

/// Sprint's spell (`FUN_1403982a0(world, 1)`).
fn sprint_spell(u: &Units) -> u32 {
    let riding_kind_7 = u
        .player()
        .and_then(|p| u.get(p).map(|s| s.riding.0))
        .and_then(|v| u.get(v).map(|s| s.kind == 7))
        .unwrap_or(false);
    let state = if riding_kind_7 { 3 } else { 0 };
    u.formulas().int(SPRINT_FORMULA, state, 0)
}

/// The object's `+0x114`: Sprint's spell, 0 for the others modelled.
pub(crate) fn command_spell(u: &Units, id: u32) -> u32 {
    if id == SPRINT { sprint_spell(u) } else { 0 }
}

/// Vtable `+0xb0` of each command's class.
pub fn command_icon(lua: &Lua, u: &Units, id: u32) -> String {
    let path = u.paths().map(|p| p.active);
    let icon = match id {
        GADGET => {
            let item = u.item_at(0, GADGET_SLOT).map(|i| i.item_id);
            let data = crate::item::data(lua);
            return item.and_then(|i| data.items.get(&i)).map_or(GADGET_ICON.to_string(), |d| d.icon.clone());
        }
        SPRINT => {
            let spell = command_spell(u, id);
            return u.spells.get(spell).map_or("", |_| u.spells.icon(spell)).to_string();
        }
        // FUN_14077ec00.
        PATH_ACTION => match path {
            Some(2) => GADGET_ICON,
            Some(3) => "Icon_ItemMisc_gadget_0002",
            _ => DONUT_ICON,
        },
        // FUN_14077ed20 / FUN_14077ee00.
        16 | SCANBOT => match path {
            Some(2) => GADGET_ICON,
            _ => DONUT_ICON,
        },
        _ => fixed_icon(id),
    };
    icon.to_string()
}

/// The icons that depend on nothing but the command.
pub(crate) fn fixed_icon(id: u32) -> &'static str {
    match id {
        12 => "Icon_SkillMisc_UI_misc_dshfwd",
        13 => "Icon_SkillMisc_UI_misc_dshbck",
        14 => "Icon_SkillMisc_UI_misc_dshlft",
        15 => "Icon_SkillMisc_UI_misc_dshrt",
        17 => "sprAlert_InteractMarkBase",
        23 => "Icon_SkillMisc_Warplot_Bank",
        30 => "IconSprites:Icon_ItemMisc_grass",
        31 => "IconSprites:Icon_ItemMisc_Hammer",
        32 => "IconSprites:Icon_ItemMisc_Crate_of_Cogs",
        33 => "IconSprites:Icon_ItemMisc_bag_0001",
        34 => "IconSprites:Icon_ItemMisc_CanvasCloth",
        35 => "IconSprites:Icon_ItemMisc_UI_Item_Gears",
        // 0x1405b3b20 / 0x14077ebe0.
        _ => GADGET_ICON,
    }
}

/// `FUN_140702c60`.
fn game_command(lua: &Lua, id: f64) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    if u.player().is_none() {
        return Ok(Value::Nil);
    }
    let id = id as i64 as i32;
    let Ok(id) = u32::try_from(id) else { return Ok(Value::Nil) };
    if id > 35 || EMPTY_SLOTS.contains(&id) {
        return Ok(Value::Nil);
    }
    let t: Table = lua.create_table()?;
    t.set("nGameCommandId", id)?;
    t.set("strName", command_name(&u, id))?;
    t.set("eActionType", if id == GADGET { 1 } else { 3 })?;
    let spell = command_spell(&u, id);
    if spell != 0 && u.spells.get(spell).is_some() {
        t.set("splAbility", LuaSpell(spell))?;
    }
    t.set("strIcon", command_icon(lua, &u, id))?;
    Ok(Value::Table(t))
}

/// Adds `GetGameCommand` to `GameLib`.
pub(crate) fn add_game_command_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetGameCommand", lua.create_function(game_command)?)?;
    Ok(())
}
