//! The addon environment's standard libraries, matched to the real client.
//!
//! Confirmed in `WildStar64.exe` (`docs/LUA_API.md` section 1): stock Lua 5.1.4
//! whose `luaL_openlibs` (FUN_14078b630, list @0x140b50620) opens base,
//! package, table, io, os, string, bit32, math and debug, with:
//! - `io` removed: its opener is a stub (@0x140001ba0);
//! - `coroutine` absent: the base opener never registers it;
//! - `os` trimmed to `clock`, `date`, `difftime`, `time` (table @0x140b50dd0);
//! - `bit32` back-ported from Lua 5.2 (table @0x140b507b0).
//!
//! Deliberate deviations, for memory safety (scripts can be third-party):
//! - `debug` keeps only the read-only `traceback`, `getinfo`, `getlocal` and
//!   `gethook`. The rest (`getregistry`, `setmetatable`, `setupvalue`,
//!   `sethook`, ...) can corrupt the host's userdata or replace the watchdog
//!   hook. The shipped UI does not use `debug` at all.
//! - `package` cannot load native modules: `package.loadlib` and the C
//!   searchers are removed. Lua-file `require` and `package.preload` work.

use mlua::{Lua, LuaOptions, StdLib, Table, Value, Variadic};

/// `os` functions the client keeps.
const OS_KEEP: [&str; 4] = ["clock", "date", "difftime", "time"];
/// `debug` functions we keep (see module docs).
const DEBUG_KEEP: [&str; 4] = ["traceback", "getinfo", "getlocal", "gethook"];

/// Create a Lua state with the client's library set.
pub(crate) fn new_state() -> mlua::Result<Lua> {
    let libs = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::OS | StdLib::PACKAGE;
    // SAFETY: `unsafe_new_with` is required to open `debug`. The unsound parts
    // of it, and native module loading, are removed below before any script
    // runs; what remains is reachable from the safe constructor's libraries.
    let lua = unsafe { Lua::unsafe_new_with(libs | StdLib::DEBUG, LuaOptions::default()) };
    let g = lua.globals();
    let package: Table = g.get("package")?;
    let loaded: Table = package.get("loaded")?;

    // coroutine: Lua 5.1's base library opens it; the client's does not.
    g.raw_set("coroutine", Value::Nil)?;
    loaded.raw_set("coroutine", Value::Nil)?;

    keep_only(&g.get::<Table>("os")?, &OS_KEEP)?;
    keep_only(&g.get::<Table>("debug")?, &DEBUG_KEEP)?;

    package.raw_set("loadlib", Value::Nil)?;
    package.raw_set("cpath", "")?;
    // 5.1 `package.loaders`: [1] preload, [2] Lua files, [3] C, [4] C root.
    let loaders: Table = package.get("loaders")?;
    loaders.raw_set(4, Value::Nil)?;
    loaders.raw_set(3, Value::Nil)?;

    let bit32 = bit32_table(&lua)?;
    loaded.raw_set("bit32", &bit32)?;
    g.raw_set("bit32", bit32)?;
    Ok(lua)
}

fn keep_only(t: &Table, keep: &[&str]) -> mlua::Result<()> {
    let mut drop = Vec::new();
    for pair in t.pairs::<Value, Value>() {
        let (k, _) = pair?;
        let keep_it =
            matches!(&k, Value::String(s) if keep.iter().any(|n| s.as_bytes() == n.as_bytes()));
        if !keep_it {
            drop.push(k);
        }
    }
    for k in drop {
        t.raw_set(k, Value::Nil)?;
    }
    Ok(())
}

// --- bit32 (Lua 5.2 lbitlib.c semantics, ported from the reference manual) ---

/// Lua 5.2's `lua_number2unsigned` on IEEE doubles: add 2^52 + 2^51 and take
/// the low 32 bits of the mantissa. Integers wrap modulo 2^32; fractions round
/// to nearest even. **PROVISIONAL**: the client's back-port may convert
/// fractional arguments differently (integers are unaffected).
fn to_u32(n: f64) -> u32 {
    (n + 6_755_399_441_055_744.0).to_bits() as u32
}

fn shift(r: u32, disp: i64) -> u32 {
    if disp < 0 {
        if disp <= -32 {
            0
        } else {
            r >> (-disp)
        }
    } else if disp >= 32 {
        0
    } else {
        r << disp
    }
}

fn field_args(field: i64, width: Option<i64>) -> mlua::Result<(u32, u32)> {
    let width = width.unwrap_or(1);
    if field < 0 {
        return Err(mlua::Error::runtime(
            "bad argument to bit32 (field cannot be negative)",
        ));
    }
    if width <= 0 {
        return Err(mlua::Error::runtime(
            "bad argument to bit32 (width must be positive)",
        ));
    }
    if field + width > 32 {
        return Err(mlua::Error::runtime("trying to access non-existent bits"));
    }
    Ok((field as u32, width as u32))
}

fn mask(width: u32) -> u32 {
    if width >= 32 {
        u32::MAX
    } else {
        (1u32 << width) - 1
    }
}

fn fold(args: Variadic<f64>, init: u32, f: fn(u32, u32) -> u32) -> u32 {
    args.iter().fold(init, |acc, &n| f(acc, to_u32(n)))
}

fn bit32_table(lua: &Lua) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    // Results are pushed as numbers in [0, 2^32), like lua_pushunsigned.
    t.set(
        "arshift",
        lua.create_function(|_, (x, disp): (f64, i64)| {
            let r = to_u32(x);
            Ok(if disp < 0 || r & 0x8000_0000 == 0 {
                shift(r, -disp)
            } else if disp >= 32 {
                u32::MAX
            } else {
                (r >> disp) | !(u32::MAX >> disp)
            } as f64)
        })?,
    )?;
    t.set(
        "band",
        lua.create_function(|_, a: Variadic<f64>| Ok(fold(a, u32::MAX, |x, y| x & y) as f64))?,
    )?;
    t.set(
        "bor",
        lua.create_function(|_, a: Variadic<f64>| Ok(fold(a, 0, |x, y| x | y) as f64))?,
    )?;
    t.set(
        "bxor",
        lua.create_function(|_, a: Variadic<f64>| Ok(fold(a, 0, |x, y| x ^ y) as f64))?,
    )?;
    t.set(
        "btest",
        lua.create_function(|_, a: Variadic<f64>| Ok(fold(a, u32::MAX, |x, y| x & y) != 0))?,
    )?;
    t.set(
        "bnot",
        lua.create_function(|_, x: f64| Ok(!to_u32(x) as f64))?,
    )?;
    t.set(
        "lshift",
        lua.create_function(|_, (x, d): (f64, i64)| Ok(shift(to_u32(x), d) as f64))?,
    )?;
    t.set(
        "rshift",
        lua.create_function(|_, (x, d): (f64, i64)| Ok(shift(to_u32(x), -d) as f64))?,
    )?;
    t.set(
        "lrotate",
        lua.create_function(|_, (x, d): (f64, i64)| {
            Ok(to_u32(x).rotate_left(d.rem_euclid(32) as u32) as f64)
        })?,
    )?;
    t.set(
        "rrotate",
        lua.create_function(|_, (x, d): (f64, i64)| {
            Ok(to_u32(x).rotate_right(d.rem_euclid(32) as u32) as f64)
        })?,
    )?;
    t.set(
        "extract",
        lua.create_function(|_, (n, field, width): (f64, i64, Option<i64>)| {
            let (f, w) = field_args(field, width)?;
            Ok(((to_u32(n) >> f) & mask(w)) as f64)
        })?,
    )?;
    t.set(
        "replace",
        lua.create_function(|_, (n, v, field, width): (f64, f64, i64, Option<i64>)| {
            let (f, w) = field_args(field, width)?;
            let m = mask(w);
            let r = (to_u32(n) & !(m << f)) | ((to_u32(v) & m) << f);
            Ok(r as f64)
        })?,
    )?;
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_bool(lua: &Lua, src: &str) -> bool {
        lua.load(src)
            .eval::<bool>()
            .unwrap_or_else(|e| panic!("{src}: {e}"))
    }

    #[test]
    fn library_set_matches_client() {
        let lua = new_state().unwrap();
        for absent in [
            "io",
            "coroutine",
            "os.execute",
            "os.getenv",
            "os.exit",
            "os.remove",
            "debug.getregistry",
            "debug.setmetatable",
            "debug.sethook",
            "package.loadlib",
        ] {
            assert!(
                eval_bool(&lua, &format!("return {absent} == nil")),
                "{absent} present"
            );
        }
        for present in [
            "os.clock",
            "os.date",
            "os.difftime",
            "os.time",
            "debug.traceback",
            "unpack",
            "loadstring",
            "setfenv",
            "getfenv",
            "newproxy",
            "gcinfo",
            "bit32.band",
            "package.preload",
            "require",
            "string.format",
            "table.insert",
            "math.floor",
        ] {
            assert!(
                eval_bool(&lua, &format!("return {present} ~= nil")),
                "{present} missing"
            );
        }
        assert!(eval_bool(&lua, r#"return _VERSION == "Lua 5.1""#));
        assert!(eval_bool(&lua, "return require('bit32') == bit32"));
    }

    #[test]
    fn bit32_matches_lua52_reference_values() {
        let lua = new_state().unwrap();
        // Expected values from the Lua 5.2 test suite (bitwise.lua) and manual.
        for case in [
            "bit32.band() == 2^32 - 1",
            "bit32.bor() == 0",
            "bit32.band(-1) == 2^32 - 1",
            "bit32.band(0xff00, 0x0ff0) == 0x0f00",
            "bit32.bor(0xf0, 0x0f) == 0xff",
            "bit32.bxor(0xff, 0x0f) == 0xf0",
            "bit32.bnot(0) == 2^32 - 1",
            "bit32.bnot(-1) == 0",
            "bit32.btest(1, 2) == false",
            "bit32.btest(3, 2) == true",
            "bit32.lshift(1, 31) == 2^31",
            "bit32.lshift(1, 32) == 0",
            "bit32.lshift(0xff, -4) == 0xf",
            "bit32.rshift(2^31, 31) == 1",
            "bit32.rshift(-1, 32) == 0",
            "bit32.arshift(2^31, 1) == 0xC0000000",
            "bit32.arshift(-1, 40) == 2^32 - 1",
            "bit32.arshift(0x40000000, 1) == 0x20000000",
            "bit32.lrotate(0x80000001, 1) == 3",
            "bit32.rrotate(3, 1) == 0x80000001",
            "bit32.lrotate(0x12345678, 32) == 0x12345678",
            "bit32.extract(0xF0, 4, 4) == 0xF",
            "bit32.extract(2^31, 31) == 1",
            "bit32.replace(0, 0xF, 4, 4) == 0xF0",
            "bit32.replace(0xFFFF, 0, 0, 8) == 0xFF00",
            "bit32.band(2^32 + 5) == 5",
            "bit32.band('12', 4) == 4",
        ] {
            assert!(eval_bool(&lua, &format!("return {case}")), "{case}");
        }
        assert!(lua.load("bit32.extract(1, 30, 3)").exec().is_err());
        assert!(lua.load("bit32.band(nil)").exec().is_err());
    }

    #[test]
    fn native_module_loading_disabled() {
        let lua = new_state().unwrap();
        assert!(eval_bool(
            &lua,
            "return package.loaders[3] == nil and package.cpath == ''"
        ));
        assert!(eval_bool(
            &lua,
            "return type(package.loaders[1]) == 'function'"
        ));
    }
}
