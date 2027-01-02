//! `OpenstarControllerLib` over what the client has in effect.

use std::rc::Rc;
use std::sync::Arc;

use openstar_lua::controller::{ControllerLib, ControllerRequest, ControllerState, Setting, SETTINGS};
use openstar_lua::keybinding::{InputAction, KeyBindings, KeyTexts};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{LuaRuntime, Units};

fn setup() -> (LuaRuntime, Rc<Units>) {
    let mut b = KeyBindings::from_input_map("<InputBindings/>", KeyTexts::from_lookup(|_| String::new())).unwrap();
    let action = |id, name: &str, category| InputAction {
        id,
        name: name.into(),
        localized: format!("{name}!"),
        category,
        display_index: id,
        up_down: false,
    };
    b.list = vec![action(1, "Jump", 2), action(2, "Mount", 3), action(3, "Escape", 1), action(4, "Hidden", 9), action(5, "Options", 1)];
    let units = Rc::new(Units::new(Formulas::default()).with_key_bindings(b));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ControllerLib).unwrap();
    units.set_controller_state(&Arc::new(ControllerState {
        settings: SETTINGS.iter().map(|_| Setting::Number(0.5)).collect(),
        defaults: SETTINGS.iter().map(|_| Setting::Number(0.25)).collect(),
        bindings: vec![("Options".into(), "Menu".into()), ("Mount".into(), "LB+Up".into())],
        family: "steamdeck",
        active: true,
        connected: true,
    }));
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let code = format!("local L = require 'OpenstarControllerLib' local function s(...) local t = {{...}} for i = 1, select('#', ...) do t[i] = tostring(t[i]) end return table.concat(t, ' ') end {code}");
    let v = rt.eval("t", &code).unwrap();
    v.into_iter().next().and_then(|v| v.to_string().ok()).unwrap_or_default()
}

#[test]
fn reads_what_is_in_effect() {
    let (rt, _) = setup();
    assert_eq!(eval(&rt, "return s(L.GetSettings().trigger_point, L.GetFamily(), L.IsActive(), L.IsConnected())"), "0.5 steamdeck true true");
    let info = "local i = L.GetSettingInfo() return s(#i, i[1].strName, i[1].strType, i[2].arChoices[4], i[3].nMax, i[3].default)";
    assert_eq!(eval(&rt, info), "18 enabled boolean steamdeck 0.9 0.25");
    let bound = "local b = L.GetBindings()[2] return s(b.strAction, b.strButtons, b.arSprites[1], b.arSprites[2])";
    assert_eq!(eval(&rt, bound), "Mount LB+Up OpenstarPad:steamdeck_LB OpenstarPad:steamdeck_Up");
    // Not categories 1 and 9, but for Escape and what is bound.
    let actions = "local n = {} for i, a in ipairs(L.GetActions()) do n[i] = a.strAction end return s(unpack(n))";
    assert_eq!(eval(&rt, actions), "Jump Mount Escape Options CursorMode");
    assert_eq!(eval(&rt, "return s(L.GetSprites('a', 'xbox')[1], L.GetSprites('LB')[1], L.GetSprites('Q'), L.GetSprites('A', 'sega'))"),
        "OpenstarPad:xbox_A OpenstarPad:steamdeck_LB nil nil");
}

#[test]
fn the_crosshair_is_where_an_addon_says() {
    let (rt, units) = setup();
    assert_eq!(units.crosshair(), None);
    eval(&rt, "L.SetCrosshair(0.5, 0.4)");
    assert_eq!(units.crosshair(), Some((0.5, 0.4)));
    eval(&rt, "L.SetCrosshair()");
    assert_eq!(units.crosshair(), None);
    eval(&rt, "L.SetCrosshair(0.5, 0/0)");
    assert_eq!(units.crosshair(), None);
    units.set_crosshair_over(99);
    assert_eq!(units.crosshair_over(), 0, "a unit that is gone");
}

#[test]
fn queues_only_what_can_be() {
    let (rt, units) = setup();
    let refused = "return s(L.SetSetting('bogus', 1), L.SetSetting('enabled', 1), L.SetSetting('glyphs', 'sega'), \
        L.SetSetting('aim_speed', 0/0), L.SetBinding('Bogus', 'A'), L.SetBinding('Jump', 'LB'), L.SetBinding('Jump', 'RB+A'))";
    // Each call in the middle of a list gives its first value only.
    assert_eq!(eval(&rt, refused), "false false false false false false false nil");
    assert!(units.take_controller_requests().is_empty());

    assert_eq!(eval(&rt, "return s(L.SetBinding('jump', 'lb+up'))"), "true Mount", "who had the buttons");
    eval(&rt, "L.SetBinding('CursorMode', '') L.SetSetting('aim_speed', 1e9) L.SetSetting('glyphs', 'Xbox') L.StartCapture() L.ResetToDefaults()");
    assert_eq!(
        units.take_controller_requests(),
        [
            ControllerRequest::Bind("Jump".into(), Some("LB+Up".into())),
            ControllerRequest::Bind("CursorMode".into(), None),
            ControllerRequest::Set("aim_speed", Setting::Number(100.0)),
            ControllerRequest::Set("glyphs", Setting::Text("xbox".into())),
            ControllerRequest::Capture(true),
            ControllerRequest::Reset,
        ]
    );
}
