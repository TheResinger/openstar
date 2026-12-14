//! `AlienFxLib` with no AlienFX runtime.

use openstar_lua::LuaRuntime;

#[test]
fn alienfx_is_never_usable() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(openstar_lua::AlienFxLib).unwrap();
    let v = rt.eval("t", "local L = require 'AlienFxLib' return L.CanUse(), L.IsReady(), L.EnumDeviceTypes.Keyboard").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Boolean(false), Boolean(false), Integer(6)])");
}
