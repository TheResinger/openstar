//! The client's built-in console variables and their defaults.

use openstar_lua::LuaRuntime;

#[test]
fn hud_display_defaults() {
    let rt = LuaRuntime::new().unwrap();
    let ask = |expr: &str| format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap());
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.myUnitFrameDisplay')"), "MultiValue([Integer(1)])");
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.minimapDisplay')"), "MultiValue([Integer(0)])");
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.healthTextOnMouseOver')"), "MultiValue([Boolean(true)])");
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.noSuchVariable')"), "MultiValue([Nil])");
    rt.eval("t", "Apollo.SetConsoleVariable('hud.minimapDisplay', 2)").unwrap();
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.minimapDisplay')"), "MultiValue([Integer(2)])");
}
