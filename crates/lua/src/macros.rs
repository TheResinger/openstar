//! The player's macros (`world + 0x7350`) and `MacrosLib`.
//!
//! The client keeps its macros in a tree by id (`+0x18` / `+0x20`), read from and saved to the local
//! `LocalMacros.xml`; no message carries them. `GetMacrosList()` (`FUN_140746ce0`) lists, through `FUN_140778290`,
//! the global macros (`+0x04`) and those whose character name (`+0x50`) is the player's (`world + 0x88`), in id
//! order, each as `{ nId, strName, strSprite, bIsGlobal, arCommands }` (`FUN_1407469d0`; `arCommands` from `+0x68`).
//!
//! `GetMacro(nId)` (`FUN_140746de0`) looks the id up in the same tree, whatever character the macro belongs to, and
//! returns that entry, or nil when there is none.
//!
//! `CreateMacro()` (`FUN_140747210`) takes the manager's next id (`+0x48`) and counts it on, and inserts
//! (`FUN_1407781b0`, insert or replace by id) a new macro (`FUN_140776e80`): global, named `"new"` (`0x140b49d70`),
//! with no sprite and no commands. It returns the id; no event, no save.
//!
//! `DeleteMacro(nId)` (`FUN_1407476c0` -> `FUN_1407785e0`) removes the id if the tree has it, then tells the in-game
//! UI (`world + 0x7340`, vtable `+0x40`) `(0x405, 0, id)`. `DoMacro(nId)` (`FUN_1407476f0` -> `FUN_1407784c0`)
//! appends a copy of each of the macro's command lines, in order, to the manager's pending-command list (`+0x40`);
//! an unknown id does nothing. Both read the id with `FUN_140056d60` (a non-number is 0).
//!
//! `SetMacroData(nId, bGlobal, strName, strSprite, strCommands)` (`FUN_140747380`) splits `strCommands` on `'\n'`,
//! keeping only the non-empty pieces as command lines, and calls the setter (`FUN_1407771f0`) on the macro: it stores
//! `bGlobal` (false only for nil, none and `false`); a macro made not global takes the player's name as its
//! character when it has none, a global one drops its character; the name, sprite and commands are replaced. The
//! strings are read with `FUN_140056bb0` (numbers coerce, anything else is ""). Nothing is returned and no event fires.
//!
//! `GetMacroIconList()` (`FUN_140746e90`) walks the groups of the `IconSprites` sprite document (the UI's sprite
//! manager, `*(world + 0x7340) + 0xf0`, `FUN_140108e00`) in order and, for each group whose name starts with
//! `Icon_Skill` but not with `Icon_SkillElemental` nor `Icon_SkillTemporary` (prefix compares, `FUN_14018e3e0`),
//! appends the names of all its sprites to one 1-based array. In `UI/Assets/Docs/Sprites/IconSprites.xml` the groups
//! are its `<Folder Name Path>` elements, each sprite of a folder named `Name` followed by a texture file's stem
//! (`IconSprites:Icon_ItemMisc_grass` is `ui\icon\Item\Misc\grass.tex`); the host lists them
//! ([`Units::with_macro_icon_groups`]).
//!
//! **PROVISIONAL**:
//! - `LocalMacros.xml` is not read yet, so the host gives no macros and the list is the empty one of a character
//!   without the file. The order of `strName` and `strSprite` in the entry is not traced.
//! - The first id `CreateMacro` hands out is set when that file is read (not traced): taken as one past the highest
//!   id the host gave, or 1 with none.
//! - `DeleteMacro`'s UI notification `(0x405, 0, id)` is not modelled (likely it clears the action bar shortcuts that
//!   pointed at the macro).
//! - The consumer of `DoMacro`'s pending list is not traced; the lines run at once, each as
//!   `ChatSystemLib.Command` runs one (`crate::chat`), not on a later frame.
//! - The order of a folder's sprites: the archive directory's file order, and only `.tex` files count.
//!
//! Not yet: `SaveMacros` (writes `LocalMacros.xml`).

use std::cell::RefCell;
use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// One macro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Macro {
    /// `+0x00`.
    pub id: u32,
    /// `+0x04`: shown to every character.
    pub global: bool,
    /// `+0x50`: the character the macro belongs to, when not global.
    pub character: String,
    /// `+0x08`.
    pub name: String,
    /// `+0x28`.
    pub sprite: String,
    /// `+0x68`: the command lines.
    pub commands: Vec<String>,
}

/// One sprite group of the `IconSprites` document: a `<Folder>` and the sprites it names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IconGroup {
    /// The folder's `Name`, e.g. `Icon_SkillMisc_`.
    pub name: String,
    /// Its sprites' names, in order.
    pub sprites: Vec<String>,
}

/// Whether `GetMacroIconList` takes a group's sprites (`FUN_140746e90`).
pub fn is_macro_icon_group(name: &str) -> bool {
    name.starts_with("Icon_Skill")
        && !name.starts_with("Icon_SkillElemental")
        && !name.starts_with("Icon_SkillTemporary")
}

/// The macro manager (`world + 0x7350`).
#[derive(Debug)]
pub struct MacroManager {
    /// `+0x18`: the macros by id.
    macros: BTreeMap<u32, Macro>,
    /// `+0x48`: the id `CreateMacro` hands out next.
    next_id: u32,
    /// The `IconSprites` groups, in document order.
    icon_groups: Vec<IconGroup>,
}

impl Default for MacroManager {
    fn default() -> Self {
        MacroManager { macros: BTreeMap::new(), next_id: 1, icon_groups: Vec::new() }
    }
}

pub(crate) type MacroCell = RefCell<MacroManager>;

impl Units {
    /// Sets the macros the host read; `CreateMacro` hands out ids past the highest.
    pub fn with_macros(self, macros: Vec<Macro>) -> Units {
        {
            let mut m = self.macros.borrow_mut();
            m.macros = macros.into_iter().map(|mac| (mac.id, mac)).collect();
            m.next_id = m.macros.keys().next_back().map_or(1, |id| id + 1);
        }
        self
    }

    /// Sets the `IconSprites` groups (`<Folder>`s, in document order) `GetMacroIconList` walks.
    pub fn with_macro_icon_groups(self, groups: Vec<IconGroup>) -> Units {
        self.macros.borrow_mut().icon_groups = groups;
        self
    }

    /// The macro with id `id`, for any character (`FUN_140746de0`).
    pub fn macro_by_id(&self, id: u32) -> Option<Macro> {
        self.macros.borrow().macros.get(&id).cloned()
    }

    /// The macros `GetMacrosList` shows `character` (`FUN_140778290`), in id order.
    pub fn macros_for(&self, character: &str) -> Vec<Macro> {
        self.macros.borrow().macros.values().filter(|m| m.global || m.character == character).cloned().collect()
    }

    /// `CreateMacro` (`FUN_140747210`): a new global macro named `"new"`; returns its id.
    pub fn create_macro(&self) -> u32 {
        let mut m = self.macros.borrow_mut();
        let id = m.next_id;
        m.next_id = id.wrapping_add(1);
        m.macros.insert(id, Macro { id, global: true, name: "new".into(), ..Macro::default() });
        id
    }

    /// `DeleteMacro` (`FUN_1407785e0`): removes the macro if there is one.
    pub fn delete_macro(&self, id: u32) {
        self.macros.borrow_mut().macros.remove(&id);
    }

    /// `SetMacroData` on an existing macro (`FUN_1407771f0`); `player` is the player's name. An unknown id does
    /// nothing.
    pub fn set_macro_data(&self, id: u32, global: bool, player: &str, name: String, sprite: String, commands: &str) {
        let mut m = self.macros.borrow_mut();
        let Some(mac) = m.macros.get_mut(&id) else { return };
        mac.global = global;
        if global {
            mac.character.clear();
        } else if mac.character.is_empty() {
            mac.character = player.to_string();
        }
        mac.name = name;
        mac.sprite = sprite;
        mac.commands = commands.split('\n').filter(|l| !l.is_empty()).map(str::to_string).collect();
    }

    /// The sprite names `GetMacroIconList` returns (`FUN_140746e90`).
    pub fn macro_icons(&self) -> Vec<String> {
        let m = self.macros.borrow();
        m.icon_groups.iter().filter(|g| is_macro_icon_group(&g.name)).flat_map(|g| g.sprites.iter().cloned()).collect()
    }
}

/// `MacrosLib` (preloaded, `FUN_140747770`).
pub struct MacrosLib;

impl ApiModule for MacrosLib {
    fn name(&self) -> &'static str {
        "MacrosLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MacrosLib")?;
        // FUN_140746ce0.
        t.set(
            "GetMacrosList",
            lua.create_function(|lua, ()| {
                let list = lua.create_table()?;
                let Some(u) = units(lua) else { return Ok(list) };
                for m in u.macros_for(&player_name(lua)) {
                    list.raw_push(macro_entry(lua, &m)?)?;
                }
                Ok(list)
            })?,
        )?;
        // FUN_140746de0.
        t.set(
            "GetMacro",
            lua.create_function(|lua, id: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                match u.macro_by_id(int_arg(&id)) {
                    Some(m) => Ok(Value::Table(macro_entry(lua, &m)?)),
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        // FUN_140747210.
        t.set(
            "CreateMacro",
            lua.create_function(|lua, ()| Ok(units(lua).map(|u| u.create_macro())))?,
        )?;
        // FUN_1407476c0 -> FUN_1407785e0.
        t.set(
            "DeleteMacro",
            lua.create_function(|lua, id: Value| {
                if let Some(u) = units(lua) {
                    u.delete_macro(int_arg(&id));
                }
                Ok(())
            })?,
        )?;
        // FUN_1407476f0 -> FUN_1407784c0.
        t.set(
            "DoMacro",
            lua.create_function(|lua, id: Value| {
                let Some(lines) = units(lua).and_then(|u| u.macro_by_id(int_arg(&id))).map(|m| m.commands) else {
                    return Ok(());
                };
                for line in &lines {
                    crate::chat::run_command(lua, line);
                }
                Ok(())
            })?,
        )?;
        // FUN_140747380.
        t.set(
            "SetMacroData",
            lua.create_function(|lua, (id, global, name, sprite, commands): (Value, Value, Value, Value, Value)| {
                let global = !matches!(global, Value::Nil | Value::Boolean(false));
                let (name, sprite, commands) =
                    (opt_string(lua, name), opt_string(lua, sprite), opt_string(lua, commands));
                if let Some(u) = units(lua) {
                    u.set_macro_data(int_arg(&id), global, &player_name(lua), name, sprite, &commands);
                }
                Ok(())
            })?,
        )?;
        // FUN_140746e90.
        t.set(
            "GetMacroIconList",
            lua.create_function(|lua, ()| {
                let icons = units(lua).map(|u| u.macro_icons()).unwrap_or_default();
                lua.create_sequence_from(icons)
            })?,
        )?;
        Ok(t)
    }
}

/// The player's name (`world + 0x88`), "" without one.
fn player_name(lua: &Lua) -> String {
    crate::gamelib::game_info(lua).map(|i| i.character_name.borrow().clone()).unwrap_or_default()
}

/// A macro id argument (`FUN_140056d60`): a non-number is 0.
fn int_arg(v: &Value) -> u32 {
    match *v {
        Value::Integer(i) => i as u32,
        Value::Number(n) => n as i64 as u32,
        _ => 0,
    }
}

/// A string argument (`FUN_140056bb0`): numbers coerce, anything else is "".
fn opt_string(lua: &Lua, v: Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(_) | Value::Number(_) => {
            lua.coerce_string(v).ok().flatten().map(|s| s.to_string_lossy()).unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// A macro's entry (`FUN_1407469d0`).
fn macro_entry(lua: &Lua, m: &Macro) -> mlua::Result<Table> {
    let e = lua.create_table()?;
    e.set("nId", m.id)?;
    e.set("strName", m.name.as_str())?;
    e.set("strSprite", m.sprite.as_str())?;
    e.set("bIsGlobal", m.global)?;
    e.set("arCommands", lua.create_sequence_from(m.commands.iter().map(String::as_str))?)?;
    Ok(e)
}
