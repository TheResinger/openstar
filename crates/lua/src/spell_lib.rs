//! `Spell` (preloaded, `FUN_1405e8230`): the library table beside the `Game.Spell` class (`buff.rs`), with
//! `Spell.is`, `Spell.ShowFloater` and the spell enums the addons index (`Spell.CodeEnumSpellEffectType.Damage`, ...).
//!
//! The enums are the client's own. `CodeEnumCastResult`, `CodeEnumSpellEffectType`, `CodeEnumSpellTag`,
//! `CombatMessageType` and `CodeEnumSpellClass` are filled in a loop over `{ name, value }` arrays (`0x140c2f290`,
//! `0x140c34140`, `0x140c2e680`, `0x140c2e240`, `0x140c2e730`); the others are set one by one in
//! `FUN_1405e8230`. All read from the binary, through the generated catalogue ([`crate::catalog`]).

use mlua::{Lua, MultiValue, Table, Value};

use crate::buff::LuaSpell;
use crate::host::host;
use crate::module::ApiModule;
use crate::unit::{units, LuaUnit};


/// `Spell`. `ShowFloater` reads the units of the attached [`Units`](crate::Units).
#[derive(Default)]
pub struct SpellLib;

impl ApiModule for SpellLib {
    fn name(&self) -> &'static str {
        "Spell"
    }

    /// `Spell` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_1405e8070: true for a userdata whose metatable is the registry's `Game.Spell`, false for anything else.
        t.set(
            "is",
            lua.create_function(|_, v: Value| Ok(v.as_userdata().is_some_and(|u| u.is::<LuaSpell>())))?,
        )?;
        // FUN_1405e9470: `ShowFloater(?, unitTarget, unitSource, strMessage)` fires `GenericFloater` "US" with the
        // target (nil unless the client knows the unit) and the message (empty unless argument 4 is a string or
        // number). The source unit is looked up and not used; argument 1 is not read.
        t.set(
            "ShowFloater",
            lua.create_function(|lua, args: MultiValue| {
                let target = args.get(1).and_then(|v| known_unit(lua, v));
                let text = match args.get(3) {
                    Some(Value::String(s)) => s.to_str()?.to_string(),
                    Some(Value::Integer(n)) => n.to_string(),
                    Some(Value::Number(n)) => n.to_string(),
                    _ => String::new(),
                };
                let target = match target {
                    Some(id) => Value::UserData(lua.create_userdata(LuaUnit(id))?),
                    None => Value::Nil,
                };
                let args = MultiValue::from_vec(vec![target, Value::String(lua.create_string(&text)?)]);
                host(lua).fire(lua, "GenericFloater", &args);
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "Spell")?;
        Ok(t)
    }
}

/// The id of a `Unit` argument the client still has (`FUN_1406622c0` then `FUN_1403d90d0`).
fn known_unit(lua: &Lua, v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    let id = ud.borrow::<LuaUnit>().ok()?.0;
    units(lua)?.get(id).map(|_| id)
}

#[cfg(test)]
mod tests {
    use crate::catalog::{enum_entries, enum_value};

    #[test]
    fn enums_match_their_arrays() {
        assert_eq!(enum_entries("Spell", "CodeEnumCastResult").unwrap().len(), 327);
        assert_eq!(enum_entries("Spell", "CodeEnumSpellEffectType").unwrap().len(), 150);
        assert_eq!(enum_entries("Spell", "CombatMessageType").unwrap().len(), 63);
        // 0x1405e8a3f; the older generated catalogue's 7 was a misread.
        assert_eq!(enum_value("Spell", "CodeEnumCastMethod", "Multiphase"), Some(8));
    }
}
