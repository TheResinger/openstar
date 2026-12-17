//! `AlienFxLib` with no AlienFX runtime.

use openstar_lua::LuaRuntime;

#[test]
fn alienfx_is_never_usable() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(openstar_lua::AlienFxLib).unwrap();
    let v = rt.eval("t", "local L = require 'AlienFxLib' return L.CanUse(), L.IsReady(), L.EnumDeviceTypes.Keyboard").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Boolean(false), Boolean(false), Integer(6)])");
}

#[test]
fn set_location_color_fails_without_a_device() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(openstar_lua::AlienFxLib).unwrap();
    let err = rt.eval("t", "require('AlienFxLib').SetLocationColor(1, 'white')").unwrap_err().to_string();
    assert!(err.contains("SetLocationColor failed to set light color"), "{err}");
}
