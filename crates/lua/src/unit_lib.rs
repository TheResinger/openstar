//! `Unit` (preloaded, `FUN_1406481d0`): the library table beside the `Game.Unit` class, with `Unit.is`,
//! `Unit.GetVitalTable` and the unit enums the addons index (`Unit.CodeEnumDisposition.Hostile`, ...).
//!
//! The enums are the client's own: the literal ones are set one by one in `FUN_1406481d0`; `CodeEnumCCState`,
//! `CodeEnumEliteness`, `CodeEnumRank`, `CodeEnumProperties` and `CodeEnumSpellMechanic` are filled in a loop over
//! `{ name, value }` arrays (`0x140c33250`, `0x140c35b90`, `0x140c37120`, `0x140c35160`, `0x140c33450`) and
//! `CodeEnumArchetype`, `CodeEnumRewardInfoType` and `CreatureRisk` by `FUN_1400f0490` over `0x140c33200`,
//! `0x140c31a20` and `0x140c33e40`. All read from the binary, through the generated catalogue ([`crate::catalog`]).

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::unit::{units, LuaUnit};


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
        // PROVISIONAL: the client names a vital from the player's class resource instead when the resource object
        // at `world + 0x6d90` has one for it (`FUN_1406621f0` maps the vital to the resource), and in one game mode
        // (`+0x10c == 4`) gives vital 22, 23 or 24 (by GameFormula 0x363) text 0x899de; neither is modelled.
        t.set(
            "GetVitalTable",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                if let Some(u) = units(lua) {
                    for (id, name) in u.vital_names() {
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
