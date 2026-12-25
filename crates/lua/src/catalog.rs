//! The client's native Lua libraries as their registration functions build them: every library's constants and
//! function names, generated from the binary (`generated/lua_libs.rs`, by `tools/lua_api/gen_lua_libs.py`).
//!
//! [`CatalogLib`] registers a library from its entry: the constants as the client sets them, and every function
//! the client registers. A function with an implementation here ([`CatalogLib::native`]) runs it. The others raise
//! a Lua error naming the native and its client address, so an addon that needs one stops there with a clear
//! message rather than on a missing value later.
//!
//! A constant read from a `GameFormula.tbl` row (`FUN_140200220`) takes the row's field when the [`Units`] store
//! carries the row, otherwise the client's own fallback for a missing row.
//!
//! Some registration functions also name constants after a table's rows ([`ROW_CONSTANTS`]); those come from the
//! rows the host attaches ([`LibRows`]), and are absent without game data.
//!
//! [`Units`]: crate::unit::Units

use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Function, Lua, Table, Value};

use crate::module::ApiModule;

/// A field of a `GameFormula.tbl` row: `dataint0..04` (`+0x04..+0x14`) or `datafloat0..04` (`+0x18..+0x28`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field {
    Int(usize),
    Float(usize),
}

/// A constant a registration function sets.
#[derive(Debug, Clone, Copy)]
pub enum Const {
    Int(i64),
    Num(f64),
    /// `GameFormula.tbl` row `row`'s `field`, or `default` when the row is missing.
    Formula { row: u32, field: Field, default: f64 },
    /// A nested table (an enum).
    Table(&'static [(&'static str, Const)]),
}

/// One library: what its registration function (`opener`) sets.
#[derive(Debug)]
pub struct LibDef {
    pub name: &'static str,
    /// The registration function (`FUN_<opener>`).
    pub opener: u64,
    /// Registered through `package.preload` rather than in every environment.
    pub preload: bool,
    pub constants: &'static [(&'static str, Const)],
    /// The natives, by name, with their client addresses.
    pub functions: &'static [(&'static str, u64)],
    /// Constants the registration builds from other tables' rows at runtime, not read statically (set by the
    /// library's own module where it is implemented).
    pub unresolved: &'static [&'static str],
}

/// Every library the generator read.
pub fn libs() -> &'static [LibDef] {
    crate::generated::lua_libs::LIBS
}

/// The globals GameMgr registers in the in-game environment (`crate::ingame`), by name, with their client addresses.
pub fn ingame_globals() -> impl Iterator<Item = (&'static str, u64)> {
    use crate::generated::lua_libs::{INGAME_EVENT_GLOBALS, INGAME_GLOBALS};
    INGAME_GLOBALS.iter().chain(INGAME_EVENT_GLOBALS).copied()
}

/// The methods the client registers for each of the game's object classes (`Game.Quest`, ...), with their addresses.
pub fn object_classes() -> &'static [(&'static str, &'static [(&'static str, u64)])] {
    crate::generated::lua_libs::OBJECT_CLASSES
}

/// Whether `class` (of [`object_classes`]) has a method `name` here that is built: `None` when nothing here stands for
/// the class. A method that is there only to raise "not implemented" at the client's address does not count.
pub fn method_built(lua: &Lua, class: &str, name: &str, addr: u64) -> mlua::Result<Option<bool>> {
    use mlua::ObjectLike;
    macro_rules! proxy {
        ($($class:literal: $ty:ty,)*) => {
            match class {
                $($class => lua.create_proxy::<$ty>()?,)*
                _ => return Ok(None),
            }
        };
    }
    let proxy = proxy! {
        "Game.Achievement": crate::achievement::Achievement,
        "Game.CREDDExchangeOrder": crate::credd::LuaCreddOrder,
        "Game.Challenges": crate::challenge::LuaChallenge,
        "Game.CharacterTitle": crate::character_title::CharacterTitle,
        "Game.ChatChannel": crate::chat::LuaChatChannel,
        "Game.CommDialog": crate::dialog::LuaCommDialog,
        "Game.CommodityOrder": crate::commodity_order::LuaCommodityOrder,
        "Game.Costume": crate::costume::Costume,
        "Game.CustomerSurvey": crate::customer_survey::CustomerSurvey,
        "Game.Decor": crate::decor::LuaDecor,
        "Game.DialogResponse": crate::dialog::LuaDialogResponse,
        "Game.Episode": crate::quest_log::LuaEpisode,
        "Game.GalacticArchiveArticle": crate::galactic_archive::LuaArchiveArticle,
        "Game.GalacticArchiveEntry": crate::galactic_archive::LuaArchiveEntry,
        "Game.Guild": crate::guild::LuaGuild,
        "Game.IncidentReport": crate::incident_report::LuaIncidentReport,
        "Game.ItemData": crate::item::LuaItem,
        "Game.LiveEvent": crate::live_event::LuaLiveEvent,
        "Game.MailSystem": crate::mail::LuaMail,
        "Game.MatchMakingEntry": crate::content_finder::MatchEntry,
        "Game.Money": crate::money::Money,
        "Game.PathEpisode": crate::path_episode::LuaPathEpisode,
        "Game.PathMission": crate::path_episode::LuaPathMission,
        "Game.PetCustomization": crate::collectibles::LuaPetCustomization,
        "Game.PetFlair": crate::collectibles::LuaPetFlair,
        "Game.PublicEvent": crate::public_event::LuaPublicEvent,
        "Game.Quest": crate::quest::LuaQuest,
        "Game.QuestCategory": crate::quest_log::LuaQuestCategory,
        "Game.QuestHub": crate::quest_log::LuaQuestHub,
        "Game.RewardTrack": crate::reward_track::LuaRewardTrack,
        "Game.ScientistScanBotProfile": crate::path::ScientistScanBotProfile,
        "Game.SettlerImprovement": crate::settler_hub::LuaSettlerImprovement,
        "Game.SoldierEvent": crate::soldier_event::LuaSoldierEvent,
        "Game.Spell": crate::buff::LuaSpell,
        "Game.Unit": crate::unit::LuaUnit,
    };
    let Ok(Value::Function(f)) = proxy.get::<Value>(name) else { return Ok(Some(false)) };
    let stub = format!(":{name} is not implemented (client FUN_{addr:x})");
    Ok(Some(!f.call::<Value>(()).is_err_and(|e| e.to_string().contains(&stub))))
}

/// The library named `name`.
pub fn lib(name: &str) -> Option<&'static LibDef> {
    libs().iter().find(|l| l.name == name)
}

/// The value of a constant, as Lua sees it.
pub fn const_value(lua: &Lua, c: &Const) -> mlua::Result<Value> {
    Ok(match *c {
        Const::Int(n) => Value::Number(n as f64),
        Const::Num(n) => Value::Number(n),
        Const::Formula { row, field, default } => {
            let units = crate::unit::units(lua);
            let found = units.as_ref().and_then(|u| u.formulas().row(row).copied());
            Value::Number(match (found, field) {
                (Some(r), Field::Int(i)) => r.ints[i] as i32 as f64,
                (Some(r), Field::Float(i)) => r.floats[i] as f64,
                (None, _) => default,
            })
        }
        Const::Table(entries) => {
            let t = lua.create_table()?;
            set_constants(lua, &t, entries)?;
            Value::Table(t)
        }
    })
}

/// Set `entries` on `t`.
pub fn set_constants(lua: &Lua, t: &Table, entries: &[(&str, Const)]) -> mlua::Result<()> {
    for (k, c) in entries {
        t.raw_set(*k, const_value(lua, c)?)?;
    }
    Ok(())
}

/// The `Lib.Name` of every native [`unimplemented`] made in a Lua state, in the order they were made.
#[derive(Debug, Default)]
pub struct UnbuiltNatives(pub std::cell::RefCell<Vec<String>>);

/// A native the client registers that is not implemented here: calling it raises an error naming it. Its name is
/// recorded in the state's [`UnbuiltNatives`] (`LuaRuntime::unbuilt_natives`).
pub fn unimplemented(lua: &Lua, lib: &'static str, name: &'static str, addr: u64) -> mlua::Result<Function> {
    if lua.app_data_ref::<UnbuiltNatives>().is_none() {
        lua.set_app_data(UnbuiltNatives::default());
    }
    if let Some(u) = lua.app_data_ref::<UnbuiltNatives>() {
        u.0.borrow_mut().push(format!("{lib}.{name}"));
    }
    lua.create_function(move |_, _: mlua::MultiValue| -> mlua::Result<()> {
        Err(mlua::Error::runtime(format!("{lib}.{name} is not implemented (client FUN_{addr:x})")))
    })
}

/// Constants a registration function names after the rows of a game table: `[prefix .. name] = ID` for every row
/// of `table` the client keeps, set on the library or on its sub-table `sub`.
#[derive(Debug)]
pub struct RowConstants {
    pub lib: &'static str,
    pub sub: Option<&'static str>,
    pub prefix: &'static str,
    /// The `.tbl` (in [`LibRows`]) the rows come from.
    pub table: &'static str,
}

/// The row-named constants the libraries' registration functions set. Which rows each keeps is on [`LibRows`].
pub const ROW_CONSTANTS: &[RowConstants] = &[
    // FUN_14072fae0: "ChatChannel" + "_" + `enumName` (the row's string at +0x08) = `ID`, every row.
    RowConstants { lib: "ChatSystemLib", sub: None, prefix: "ChatChannel_", table: "ChatChannel" },
    // FUN_14075b350: `GuildLib.Perk[luaName]` (+0x18) = `ID`, for rows with a `luaName`.
    RowConstants { lib: "GuildLib", sub: Some("Perk"), prefix: "", table: "GuildPerk" },
    // FUN_1404f25a0: `StorefrontLib.CodeEnumStoreLink[enumName]` (+0x08) = `ID`, every row, after `Signature = -1`.
    RowConstants { lib: "StorefrontLib", sub: Some("CodeEnumStoreLink"), prefix: "", table: "StoreLink" },
    // FUN_140121730: `Sound[luaVariableName]` (+0x08) = `ID`, for rows with a name and a `soundEventId` (+0x10).
    RowConstants { lib: "Sound", sub: None, prefix: "", table: "SoundUIContext" },
];

/// The table rows [`ROW_CONSTANTS`] names constants after: by table name, `(ID, name)` for each row the client
/// keeps (see each entry). The host reads them from the game data.
#[derive(Debug, Default)]
pub struct LibRows {
    pub tables: HashMap<&'static str, Vec<(u32, String)>>,
}

/// Set the row-named constants of the library `name` on its table.
fn set_row_constants(lua: &Lua, t: &Table, name: &str) -> mlua::Result<()> {
    let Some(rows) = lua.app_data_ref::<Rc<LibRows>>().map(|r| Rc::clone(&r)) else { return Ok(()) };
    for rc in ROW_CONSTANTS.iter().filter(|rc| rc.lib == name) {
        let Some(rows) = rows.tables.get(rc.table) else { continue };
        let target = match rc.sub {
            Some(sub) => match t.raw_get::<Value>(sub)? {
                Value::Table(s) => s,
                _ => {
                    let s = lua.create_table()?;
                    t.raw_set(sub, &s)?;
                    s
                }
            },
            None => t.clone(),
        };
        for (id, row_name) in rows {
            target.raw_set(format!("{}{row_name}", rc.prefix), *id)?;
        }
    }
    Ok(())
}

type Native = Box<dyn Fn(&Lua) -> mlua::Result<Function>>;

/// A library registered from its catalogue entry, with the natives implemented so far.
pub struct CatalogLib {
    def: &'static LibDef,
    natives: Vec<(&'static str, Native)>,
}

impl CatalogLib {
    /// The library `name`. Panics if the catalogue has no such library (a programming error).
    pub fn new(name: &str) -> CatalogLib {
        let def = lib(name).unwrap_or_else(|| panic!("no Lua library {name} in the catalogue"));
        CatalogLib { def, natives: Vec::new() }
    }

    /// Implement the native `name` (which the client must register) with the function `make` builds.
    pub fn native(mut self, name: &'static str, make: impl Fn(&Lua) -> mlua::Result<Function> + 'static) -> CatalogLib {
        debug_assert!(
            self.def.functions.iter().any(|(n, _)| *n == name),
            "{}.{name} is not one of the client's natives",
            self.def.name
        );
        self.natives.push((name, Box::new(make)));
        self
    }

    pub fn def(&self) -> &'static LibDef {
        self.def
    }
}

impl ApiModule for CatalogLib {
    fn name(&self) -> &'static str {
        self.def.name
    }

    fn preload(&self) -> bool {
        self.def.preload
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for (name, addr) in self.def.functions {
            let f = match self.natives.iter().find(|(n, _)| n == name) {
                Some((_, make)) => make(lua)?,
                None => unimplemented(lua, self.def.name, name, *addr)?,
            };
            t.raw_set(*name, f)?;
        }
        set_library_constants(lua, &t, self.def.name)?;
        Ok(t)
    }
}

/// Whether a userdata is one of a class's objects.
type ClassCheck = fn(&mlua::AnyUserData) -> bool;

/// The object class a library's `is` tests a value against, for the libraries with no module of their own.
///
/// Every `is` is the same client function (e.g. `FUN_140687b80` for `PublicEventObjective`): it pushes the value's
/// metatable and the registry's `Game.<Class>` metatable and returns whether they are equal, false for a value with
/// no metatable. Here that is whether the value is the userdata type the class is built as; the classes listed
/// with `None` are ones no native creates yet, so no value is one of them.
fn class_is(lib: &str) -> Option<Option<ClassCheck>> {
    use mlua::AnyUserData;
    Some(match lib {
        "ChatChannelLib" => Some(|ud: &AnyUserData| ud.is::<crate::chat::LuaChatChannel>()),
        "QuestHub" => Some(|ud: &AnyUserData| ud.is::<crate::quest_log::LuaQuestHub>()),
        "SoldierEvent" => Some(|ud: &AnyUserData| ud.is::<crate::soldier_event::LuaSoldierEvent>()),
        "SettlerImprovement" => Some(|ud: &AnyUserData| ud.is::<crate::settler_hub::LuaSettlerImprovement>()),
        "CommDialog" => Some(|ud: &AnyUserData| ud.is::<crate::dialog::LuaCommDialog>()),
        "DialogResponse" => Some(|ud: &AnyUserData| ud.is::<crate::dialog::LuaDialogResponse>()),
        "PetCustomization" => Some(|ud: &AnyUserData| ud.is::<crate::collectibles::LuaPetCustomization>()),
        "PetFlair" => Some(|ud: &AnyUserData| ud.is::<crate::collectibles::LuaPetFlair>()),
        "IncidentReportLib" => Some(|ud: &AnyUserData| ud.is::<crate::incident_report::LuaIncidentReport>()),
        "CommodityOrder" => Some(|ud: &AnyUserData| ud.is::<crate::commodity_order::LuaCommodityOrder>()),
        "CREDDExchangeOrder" => Some(|ud: &AnyUserData| ud.is::<crate::credd::LuaCreddOrder>()),
        "LiveEvent" => Some(|ud: &AnyUserData| ud.is::<crate::live_event::LuaLiveEvent>()),
        "Decor" => Some(|ud: &AnyUserData| ud.is::<crate::decor::LuaDecor>()),
        "Achievement" | "ApolloCursor" | "Contract"
        | "GenericMapNode" | "HexGroups" | "HousingPlot" | "ICComm"
        | "ItemAuction" | "PublicEventObjective" | "Residence"
        | "ScientistScanBotProfile" | "SoldierImprovement" => None,
        _ => return None,
    })
}

/// [`CatalogLib::new`] with the library's `is` built when [`class_is`] knows its class.
pub fn catalog_lib(name: &str) -> CatalogLib {
    let lib = CatalogLib::new(name);
    let lib = match name {
        "CommodityOrder" => crate::commodity_order::add_natives(lib),
        "CREDDExchangeOrder" => crate::credd::add_order_natives(lib),
        _ => lib,
    };
    match class_is(name) {
        Some(check) => lib.native("is", move |lua| {
            lua.create_function(move |_, v: Value| {
                Ok(match (&v, check) {
                    (Value::UserData(ud), Some(check)) => check(ud),
                    _ => false,
                })
            })
        }),
        None => lib,
    }
}

/// Set every constant the client's registration function sets on the library `name`. Panics if the catalogue has
/// no such library (a programming error).
pub fn set_library_constants(lua: &Lua, t: &Table, name: &str) -> mlua::Result<()> {
    let def = lib(name).unwrap_or_else(|| panic!("no Lua library {name} in the catalogue"));
    set_constants(lua, t, def.constants)?;
    set_row_constants(lua, t, name)
}

/// The entries of the enum table `table` the library `lib` registers.
pub fn enum_entries(lib_name: &str, table: &str) -> Option<&'static [(&'static str, Const)]> {
    lib(lib_name)?.constants.iter().find_map(|(k, c)| match c {
        Const::Table(e) if *k == table => Some(*e),
        _ => None,
    })
}

/// `name`'s value in the enum table `table` of the library `lib`, when it is a plain integer.
pub fn enum_value(lib_name: &str, table: &str, name: &str) -> Option<i64> {
    enum_entries(lib_name, table)?.iter().find_map(|(k, c)| match c {
        Const::Int(v) if *k == name => Some(*v),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_library_has_unique_constant_and_function_names() {
        for l in libs() {
            let mut seen = std::collections::HashSet::new();
            for (k, _) in l.constants {
                assert!(seen.insert(*k), "{}.{k} appears twice", l.name);
            }
            for (k, _) in l.functions {
                assert!(!l.constants.iter().any(|(c, _)| c == k), "{}.{k} is both a constant and a native", l.name);
            }
        }
    }
}
