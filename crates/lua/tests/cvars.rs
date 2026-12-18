//! The client's built-in console variables and their defaults.

use openstar_lua::LuaRuntime;

#[test]
fn hud_display_defaults() {
    let rt = LuaRuntime::new().unwrap();
    let ask = |expr: &str| format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap());
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.myUnitFrameDisplay')"), "MultiValue([Integer(1)])");
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.minimapDisplay')"), "MultiValue([Integer(0)])");
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.healthTextOnMouseOver')"), "MultiValue([Boolean(true)])");
    // An unknown name pushes nothing (FUN_14011eb60); names fold case (FUN_14018e2c0).
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.noSuchVariable')"), "MultiValue([])");
    assert_eq!(ask("Apollo.GetConsoleVariable('HUD.MyUnitFrameDisplay')"), "MultiValue([Integer(1)])");
    rt.eval("t", "Apollo.SetConsoleVariable('hud.minimapDisplay', 2)").unwrap();
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.minimapDisplay')"), "MultiValue([Integer(2)])");
    rt.eval("t", "Apollo.ResetConsoleVariable('hud.minimapDisplay')").unwrap();
    assert_eq!(ask("Apollo.GetConsoleVariable('hud.minimapDisplay')"), "MultiValue([Integer(0)])");
    // A vector variable reads as a Vector3 and takes a table's x, y and z, truncated.
    rt.eval("t", "Apollo.SetConsoleVariable('video.exclusiveDisplayMode', Vector3.New(1920.7, 1080, 60))").unwrap();
    assert_eq!(
        ask("Apollo.GetConsoleVariable('video.exclusiveDisplayMode').x, Apollo.GetConsoleVariable('video.exclusiveDisplayMode').z"),
        "MultiValue([Integer(1920), Integer(60)])"
    );
    // A float keeps f32 precision.
    assert_eq!(ask("Apollo.GetConsoleVariable('sound.volumeMaster')"), format!("MultiValue([Number({:?})])", f64::from(0.9f32)));
}

#[test]
fn player_move_speed() {
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
    use openstar_lua::{LuaUnit, Units};

    let mut rt = LuaRuntime::new().unwrap();
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    rt.attach_units(Rc::clone(&units));
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    rt.lua().globals().set("me", LuaUnit(7)).unwrap();
    rt.lua().globals().set("gone", LuaUnit(8)).unwrap();
    let ask = |expr: &str| format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap());
    // `player.moveSpeed` starts at 2 (`Sprint`); an unknown unit answers nil.
    assert_eq!(ask("me:GetPlayerMovementSpeed(), gone:GetPlayerMovementSpeed()"), "MultiValue([Integer(2), Nil])");
    rt.eval("t", "Apollo.SetConsoleVariable('player.moveSpeed', 1)").unwrap();
    assert_eq!(ask("me:GetPlayerMovementSpeed()"), "MultiValue([Integer(1)])");
}
