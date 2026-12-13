//! `Vector3` (base environment; library 0x140b5c490, methods 0x140c57970).
//!
//! Implemented in Lua over plain tables `{ x, y, z }` with a shared
//! metatable: `New`, `Is`, `Zero`, `One`, `Dot`, `Cross`, `Min`, `Max`,
//! `Modulate`, `CloseEnough`, `InterpolateLinear` and the methods `Length`,
//! `LengthSq`, `Normal`, `NormalFast` plus arithmetic and `__eq`.
//! **PROVISIONAL**: the client's vectors are userdata; the remaining
//! interpolation functions are not provided yet.

use mlua::{Lua, Table};

use crate::ApiModule;

const SOURCE: &str = r#"
local V = {}
local M = {}
M.__index = M
local function new(x, y, z) return setmetatable({ x = x or 0, y = y or 0, z = z or 0 }, M) end
local function vec(a)
    if type(a) == "number" then return new(a, a, a) end
    return a
end
function V.New(x, y, z)
    if type(x) == "table" then return new(x.x or x[1], x.y or x[2], x.z or x[3]) end
    return new(x, y, z)
end
function V.Is(v) return getmetatable(v) == M end
function V.Zero() return new(0, 0, 0) end
function V.One() return new(1, 1, 1) end
function V.Dot(a, b) return a.x * b.x + a.y * b.y + a.z * b.z end
function V.Cross(a, b)
    return new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
end
function V.Min(a, b) return new(math.min(a.x, b.x), math.min(a.y, b.y), math.min(a.z, b.z)) end
function V.Max(a, b) return new(math.max(a.x, b.x), math.max(a.y, b.y), math.max(a.z, b.z)) end
function V.Modulate(a, b) return new(a.x * b.x, a.y * b.y, a.z * b.z) end
function V.CloseEnough(a, b, e)
    e = e or 1e-4
    return math.abs(a.x - b.x) <= e and math.abs(a.y - b.y) <= e and math.abs(a.z - b.z) <= e
end
function V.InterpolateLinear(a, b, t) return a + (b - a) * t end
function M:LengthSq() return self.x * self.x + self.y * self.y + self.z * self.z end
function M:Length() return math.sqrt(self:LengthSq()) end
function M:Normal()
    local l = self:Length()
    if l == 0 then return new(0, 0, 0) end
    return new(self.x / l, self.y / l, self.z / l)
end
M.NormalFast = M.Normal
M.__add = function(a, b) a, b = vec(a), vec(b) return new(a.x + b.x, a.y + b.y, a.z + b.z) end
M.__sub = function(a, b) a, b = vec(a), vec(b) return new(a.x - b.x, a.y - b.y, a.z - b.z) end
M.__mul = function(a, b) a, b = vec(a), vec(b) return new(a.x * b.x, a.y * b.y, a.z * b.z) end
M.__div = function(a, b) a, b = vec(a), vec(b) return new(a.x / b.x, a.y / b.y, a.z / b.z) end
M.__unm = function(a) return new(-a.x, -a.y, -a.z) end
M.__eq = function(a, b) return a.x == b.x and a.y == b.y and a.z == b.z end
M.__tostring = function(a) return string.format("(%g, %g, %g)", a.x, a.y, a.z) end
return V
"#;

pub struct Vector3Lib;

impl ApiModule for Vector3Lib {
    fn name(&self) -> &'static str {
        "Vector3"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        lua.load(SOURCE).set_name("=Vector3").eval()
    }
}

#[cfg(test)]
mod tests {
    use crate::profiler::ProfilerConfig;
    use crate::LuaRuntime;

    #[test]
    fn arithmetic_and_methods() {
        let rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
        let v = rt
            .eval(
                "t",
                "local a = Vector3.New(1, 2, 2) + Vector3.New(0, 0, 1) * 2 \
                 return a:Length() == math.sqrt(1 + 4 + 16) and Vector3:Zero() == Vector3.New(0, 0, 0)",
            )
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
    }
}
