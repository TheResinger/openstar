//! `Unit` (preloaded, `FUN_1406481d0`): the library table beside the `Game.Unit` class, with `Unit.is`,
//! `Unit.GetVitalTable` and the unit enums the addons index (`Unit.CodeEnumDisposition.Hostile`, ...).
//!
//! The enums are the client's own: the literal ones are set one by one in `FUN_1406481d0`; `CodeEnumCCState`,
//! `CodeEnumEliteness`, `CodeEnumRank`, `CodeEnumProperties` and `CodeEnumSpellMechanic` are filled in a loop over
//! `{ name, value }` arrays (`0x140c33250`, `0x140c35b90`, `0x140c37120`, `0x140c35160`, `0x140c33450`) and
//! `CodeEnumArchetype`, `CodeEnumRewardInfoType` and `CreatureRisk` by `FUN_1400f0490` over `0x140c33200`,
//! `0x140c31a20` and `0x140c33e40`. All read from the binary, through the generated catalogue ([`crate::catalog`]).

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::{units, LuaUnit, Units};

/// `Class.tbl`'s resource columns (`vitalEnumResource00`..`07`).
pub const CLASS_RESOURCES: usize = 8;
/// The text ids a Warrior (class 1, vtable `0x140b6e570`, `FUN_1405e7cd0`) and an Engineer (class 2, `0x140b6e3d0`,
/// `FUN_1405e7cf0`) name their resources 0 and 1 with, in place of their `Class.tbl` columns.
const FIXED_RESOURCE_TEXTS: [(u32, [u32; 2]); 2] = [(1, [0x109c, 0x80f2]), (2, [0x109c, 0x80f3])];

/// The class resource a vital is (`FUN_1406621f0`). Vitals 27 to 29 are resources 8 to 10, past the columns: the
/// client reads the `localizedTextIdResourceAlert` ids there, which are no vital, so they keep their own names.
pub(crate) fn vital_resource(vital: u32) -> Option<usize> {
    match vital {
        5..=11 => Some(vital as usize - 5),
        16 => Some(7),
        27..=29 => Some(vital as usize - 19),
        _ => None,
    }
}

/// The vitals each class names itself, by class and vital: `resources` are the `Class.tbl` rows' resource columns,
/// `names` the vitals' own names and `text` the language file. A class resource object (`world + 0x6d90`, vtable
/// `+0x48`) gives the name of the `Vital.tbl` row its class's column holds (`FUN_1405e7770`).
pub fn class_vital_names(
    resources: &HashMap<u32, [u32; CLASS_RESOURCES]>,
    names: &BTreeMap<u32, String>,
    text: &dyn Fn(u32) -> String,
) -> HashMap<u32, BTreeMap<u32, String>> {
    let class_names = |class: u32, row: &[u32; CLASS_RESOURCES]| {
        let fixed = FIXED_RESOURCE_TEXTS.iter().find(|(c, _)| *c == class);
        let name = |resource: usize| match fixed {
            Some((_, texts)) => texts.get(resource).map(|&id| text(id)),
            None => names.get(row.get(resource)?).cloned(),
        };
        names.keys().filter_map(|&vital| Some((vital, name(vital_resource(vital)?)?))).collect()
    };
    resources.iter().map(|(&class, row)| (class, class_names(class, row))).collect()
}

impl Units {
    /// The same store with these names for the player's class resources ([`class_vital_names`]).
    pub fn with_class_vital_names(mut self, names: HashMap<u32, BTreeMap<u32, String>>) -> Units {
        self.class_vital_names = names;
        self
    }

    /// The same store with `Class.tbl`'s resource columns by class.
    pub fn with_class_resources(mut self, columns: HashMap<u32, [u32; CLASS_RESOURCES]>) -> Units {
        self.class_resources = columns;
        self
    }

    /// The vitals the player's class names itself.
    fn player_vital_names(&self) -> Option<&BTreeMap<u32, String>> {
        let class = self.player().and_then(|id| self.get(id))?.class_id;
        self.class_vital_names.get(&class)
    }
}

/// `Unit`. `GetVitalTable` reads the vital names of the attached [`Units`](crate::Units).
#[derive(Default)]
pub struct UnitLib;

impl ApiModule for UnitLib {
    fn name(&self) -> &'static str {
        "Unit"
    }

    /// `Unit` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_140662410: true for a userdata whose metatable is the registry's `Game.Unit`, false for anything else.
        t.set(
            "is",
            lua.create_function(|_, v: Value| Ok(v.as_userdata().is_some_and(|u| u.is::<LuaUnit>())))?,
        )?;
        // FUN_140660680: `{ [Vital.ID] = { strName = <localizedTextIdDisplayText> } }` for every `Vital.tbl` row.
        // A vital that is a resource of the player's class takes that class's name for it (`class_vital_names`).
        // PROVISIONAL: in one game mode (`+0x10c == 4`) the client gives vital 22, 23 or 24 (by GameFormula 0x363)
        // text 0x899de, which is not modelled.
        t.set(
            "GetVitalTable",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                if let Some(u) = units(lua) {
                    let class = u.player_vital_names();
                    for (id, name) in u.vital_names() {
                        let name = class.and_then(|c| c.get(id)).unwrap_or(name);
                        let e = lua.create_table()?;
                        e.set("strName", name.as_str())?;
                        t.raw_set(*id, e)?;
                    }
                }
                Ok(t)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "Unit")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use crate::catalog::{lib, Const};

    #[test]
    fn enum_values_are_unique_per_enum() {
        for (name, c) in lib("Unit").unwrap().constants {
            let Const::Table(values) = c else { continue };
            let mut seen = std::collections::HashSet::new();
            for (k, v) in *values {
                let Const::Int(v) = v else { continue };
                assert!(seen.insert(*v), "{name}.{k} repeats value {v}");
            }
        }
        assert_eq!(crate::catalog::enum_entries("Unit", "CodeEnumProperties").unwrap().len(), 150);
    }
}
