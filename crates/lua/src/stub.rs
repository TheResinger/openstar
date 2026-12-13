//! Stand-ins for native objects not modelled yet (the PreGame 3D scene and
//! its actors, ...). A stub accepts any method call, logs the first use of
//! each method, and returns another stub, so chained calls
//! (`scene:AddActorByFile(...):SetPosition(...)`) keep working. Addons that
//! test a result (`if actor then`) see a truthy value.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, Table, Value, Variadic};

/// A table that answers every method with a logged no-op returning a stub.
pub fn stub_object(lua: &Lua, name: &str) -> mlua::Result<Table> {
    let seen: Rc<RefCell<HashSet<String>>> = Rc::default();
    make(lua, name.to_owned(), seen)
}

fn make(lua: &Lua, name: String, seen: Rc<RefCell<HashSet<String>>>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let meta = lua.create_table()?;
    let index = lua.create_function(move |lua, (_t, key): (Value, Value)| {
        let Value::String(k) = key else { return Ok(Value::Nil) };
        let method = k.to_str()?.to_owned();
        let label = format!("{name}:{method}");
        let (seen, name) = (Rc::clone(&seen), name.clone());
        let f = lua.create_function(move |lua, _args: Variadic<Value>| {
            if seen.borrow_mut().insert(label.clone()) {
                log::debug!(target: "lua", "stub called: {label}");
            }
            make(lua, format!("{name}.{method}()"), Rc::clone(&seen))
        })?;
        Ok(Value::Function(f))
    })?;
    meta.set(MetaMethod::Index.name(), index)?;
    t.set_metatable(Some(meta))?;
    Ok(t)
}

#[cfg(test)]
mod tests {
    #[test]
    fn chained_calls_work() {
        let lua = mlua::Lua::new();
        lua.globals()
            .set("S", super::stub_object(&lua, "S").unwrap())
            .unwrap();
        let ok: bool = lua
            .load("local a = S:AddActorByFile(1, 'x') a:SetPosition(1) return a ~= nil")
            .eval()
            .unwrap();
        assert!(ok);
    }
}
