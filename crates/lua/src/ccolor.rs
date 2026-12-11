//! `CColor` (base environment; library table 0x140c2c7d0: `new`, `is`,
//! `Complement`; metatable 0x140c2c810: `Saturate`, `Complement`,
//! `__tostring`, `__index`, `__newindex`, arithmetic, `__eq`, `__unm`).
//!
//! A plain `r, g, b, a` colour value, used by the PreGame addons as
//! `wnd:SetBGColor(CColor.new(0.4, 0.4, 0.4, 1.0))`. Implemented in Lua over
//! tables `{ r, g, b, a }` with a shared metatable, which the window methods
//! accept wherever a colour is expected.
//! **PROVISIONAL**: the client's colours are userdata, and the natives were
//! not decompiled: a missing `a` defaulting to 1, `Complement` as `1 - rgb`
//! (alpha kept), `Saturate` as a clamp to 0..1 and component-wise arithmetic
//! are assumptions.

use mlua::{Lua, Table};

use crate::ApiModule;

const SOURCE: &str = r#"
local C = {}
local M = {}
M.__index = M
local function new(r, g, b, a)
    return setmetatable({ r = r or 0, g = g or 0, b = b or 0, a = a or 1 }, M)
end
local function col(v)
    if type(v) == "number" then return new(v, v, v, v) end
    return v
end
local function clamp(x) return math.max(0, math.min(1, x)) end
function C.new(r, g, b, a)
    if type(r) == "table" then return new(r.r or r[1], r.g or r[2], r.b or r[3], r.a or r[4]) end
    return new(r, g, b, a)
end
function C.is(v) return getmetatable(v) == M end
function M:Complement() return new(1 - self.r, 1 - self.g, 1 - self.b, self.a) end
C.Complement = function(c) return M.Complement(c) end
function M:Saturate() return new(clamp(self.r), clamp(self.g), clamp(self.b), clamp(self.a)) end
M.__add = function(x, y) x, y = col(x), col(y) return new(x.r + y.r, x.g + y.g, x.b + y.b, x.a + y.a) end
M.__sub = function(x, y) x, y = col(x), col(y) return new(x.r - y.r, x.g - y.g, x.b - y.b, x.a - y.a) end
M.__mul = function(x, y) x, y = col(x), col(y) return new(x.r * y.r, x.g * y.g, x.b * y.b, x.a * y.a) end
M.__div = function(x, y) x, y = col(x), col(y) return new(x.r / y.r, x.g / y.g, x.b / y.b, x.a / y.a) end
M.__unm = function(x) return new(-x.r, -x.g, -x.b, -x.a) end
M.__eq = function(x, y) return x.r == y.r and x.g == y.g and x.b == y.b and x.a == y.a end
M.__tostring = function(x) return string.format("(%g, %g, %g, %g)", x.r, x.g, x.b, x.a) end
return C
"#;

pub struct CColorLib;

impl ApiModule for CColorLib {
    fn name(&self) -> &'static str {
        "CColor"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        lua.load(SOURCE).set_name("=CColor").eval()
    }
}

#[cfg(test)]
mod tests {
    use crate::profiler::ProfilerConfig;
    use crate::LuaRuntime;

    #[test]
    fn construct_and_combine() {
        let rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
        let v = rt
            .eval(
                "t",
                "local c = CColor.new(0.4, 0.4, 0.4) * 2 \
                 return CColor.is(c) and c.a == 2 and c:Saturate() == CColor.new(0.8, 0.8, 0.8, 1) \
                    and c:Complement().r == 1 - 0.8",
            )
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
    }
}
