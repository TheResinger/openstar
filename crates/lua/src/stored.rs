//! Lua values the host keeps from one call to the next.
//!
//! mlua holds every live handle on a reference value (a `Table`, `Function`, `String`, `AnyUserData`, or a `Value`
//! wrapping one) in a slot of an auxiliary Lua thread, and Lua 5.1 caps a thread's stack at `LUAI_MAXCSTACK`
//! (8000) slots. Once that many handles are alive, every native that makes a new one fails with "out of Lua stack".
//! The in-game UI has more windows than that, so what the host keeps per window lives in the Lua registry instead,
//! which has no such cap; plain values (nil, booleans, numbers, light userdata) are kept as they are.

use mlua::{Lua, RegistryKey, Value};

/// A Lua value kept outside the reference slots.
#[derive(Debug)]
pub(crate) enum Stored {
    Plain(Value),
    Key(RegistryKey),
}

impl Stored {
    pub(crate) fn new(lua: &Lua, v: Value) -> mlua::Result<Stored> {
        Ok(match v {
            Value::Nil | Value::Boolean(_) | Value::LightUserData(_) | Value::Integer(_) | Value::Number(_) => {
                Stored::Plain(v)
            }
            v => Stored::Key(lua.create_registry_value(v)?),
        })
    }

    pub(crate) fn get(&self, lua: &Lua) -> mlua::Result<Value> {
        match self {
            Stored::Plain(v) => Ok(v.clone()),
            Stored::Key(k) => lua.registry_value(k),
        }
    }
}
