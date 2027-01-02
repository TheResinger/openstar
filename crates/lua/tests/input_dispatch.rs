//! The input manager's dispatch (`spec/rules/key-bindings.md` §6): keys and buttons to the actions they start and
//! end.

use openstar_lua::input_dispatch::ActionEvent;
use openstar_lua::keybinding::{
    EventType, InputAction, KeyBindings, KeyTexts, CONTEXT_AUTOMATIC_MOUSE_MODE, CONTEXT_MOUSE_OVER_INTERACTIVE,
    DEVICE_KEYBOARD, DEVICE_MOUSE, MOD_CTRL, MOD_SHIFT,
};

const MAP: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<InputBindings>
    <Input Name="CharacterPanel">
        <Key Order="0" Device="Keyboard" Code="25" EventType="Click" MetaKeys=""/>
    </Input>
    <Input Name="Escape">
        <Key Order="0" Device="Keyboard" Code="1" EventType="Click" MetaKeys=""/>
    </Input>
    <Input Name="Select">
        <Key Order="1" Device="Mouse" Code="0" EventType="Click" MetaKeys="" AutomaticMouseMode="False"/>
    </Input>
    <Input Name="MouseInteract">
        <Key Order="4" Device="Mouse" Code="0" EventType="DoubleClick" MetaKeys="" MouseOverInteractive="True"/>
    </Input>
    <Input Name="CameraIn">
        <Key Order="0" Device="Mouse" Code="5" EventType="Click" MetaKeys=""/>
    </Input>
    <Input Name="MoveForward">
        <Key Order="0" Device="Keyboard" Code="17" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="SprintModifier">
        <Key Order="0" Device="Keyboard" Code="42" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="ActionBar1_Slot1">
        <Key Order="0" Device="Keyboard" Code="2" EventType="Raw" MetaKeys="CTRL"/>
    </Input>
    <Input Name="LimitedActionSet1">
        <Key Order="0" Device="Keyboard" Code="2" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="Dodge">
        <Key Order="0" Device="Keyboard" Code="18" EventType="DoubleHold" MetaKeys=""/>
        <Key Order="1" Device="Keyboard" Code="19" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="Autorun">
        <Key Order="0" Device="Keyboard" Code="18" EventType="Click" MetaKeys=""/>
        <Key Order="1" Device="Keyboard" Code="19" EventType="Click" MetaKeys=""/>
    </Input>
</InputBindings>"#;

fn bindings() -> KeyBindings {
    let mut b = KeyBindings::from_input_map(MAP, KeyTexts::from_lookup(|_| String::new())).unwrap();
    let action = |id, name: &str| InputAction { id, name: name.into(), ..Default::default() };
    b.list = vec![
        action(3, "CharacterPanel"),
        action(7, "Escape"),
        action(10, "Select"),
        action(11, "MouseInteract"),
        action(24, "MoveForward"),
        action(33, "SprintModifier"),
        action(49, "LimitedActionSet1"),
        action(61, "ActionBar1_Slot1"),
        action(162, "Dodge"),
        action(163, "Autorun"),
        action(170, "CameraIn"),
    ];
    b
}

fn ev(action: u32, down: bool, event: EventType) -> ActionEvent {
    ActionEvent { action, down, event, double: false }
}

#[test]
fn raw_bindings_go_down_and_up() {
    let b = bindings();
    assert_eq!(b.press(DEVICE_KEYBOARD, 17, 0, 0, 1000), [ev(24, true, EventType::Raw)]);
    assert!(b.is_action_down(24));
    assert_eq!(b.release(DEVICE_KEYBOARD, 17, 0), [ev(24, false, EventType::Raw)]);
    assert!(!b.is_action_down(24));
    // A key nothing is bound to, and a release without a press.
    assert!(b.press(DEVICE_KEYBOARD, 99, 0, 0, 1100).is_empty());
    assert!(b.release(DEVICE_KEYBOARD, 25, 0).is_empty());
}

#[test]
fn clicks_go_down_on_the_press_and_have_no_up() {
    let b = bindings();
    assert_eq!(b.press(DEVICE_KEYBOARD, 25, 0, 0, 1000), [ev(3, true, EventType::Click)]);
    assert!(b.is_action_down(3));
    assert!(b.release(DEVICE_KEYBOARD, 25, 0).is_empty());
    assert!(!b.is_action_down(3));
}

#[test]
fn a_raw_binding_tells_a_double_press() {
    let b = bindings();
    let press = |at| b.press(DEVICE_KEYBOARD, 17, 0, 0, at)[0].double_hold();
    let release = |at| b.release(DEVICE_KEYBOARD, 17, at)[0].double_hold();
    // MoveForward tapped twice within 250 ms, and again too late.
    assert_eq!([press(1000), release(1050), press(1250), release(1300), press(1551)], [false, false, true, false, false]);
}

#[test]
fn a_quick_second_press_is_a_double() {
    let b = bindings();
    // E: Click Autorun on a single press, DoubleHold Dodge on a second within 250 ms (Autorun is linked later, so
    // it is first in the list, but a double tries DoubleClick and DoubleHold before Click).
    assert_eq!(b.press(DEVICE_KEYBOARD, 18, 0, 0, 1000), [ev(163, true, EventType::Click)]);
    assert!(b.release(DEVICE_KEYBOARD, 18, 0).is_empty());
    // The first matching binding decides: Autorun's Click, so the double finds nothing but the Click again.
    assert_eq!(b.press(DEVICE_KEYBOARD, 18, 0, 0, 1200), [ev(163, true, EventType::Click)]);
}

#[test]
fn the_first_matching_binding_decides() {
    let b = bindings();
    // R: Dodge's Raw is linked first and Autorun's Click after it, so Autorun is the head of the list and the
    // Raw lookup stops at it.
    assert_eq!(b.press(DEVICE_KEYBOARD, 19, 0, 0, 1000), [ev(163, true, EventType::Click)]);
}

#[test]
fn modifiers_cascade_to_fewer() {
    let b = bindings();
    // Ctrl+1 is ActionBar1_Slot1; 1 alone the limited action set.
    assert_eq!(b.press(DEVICE_KEYBOARD, 2, MOD_CTRL, 0, 1000), [ev(61, true, EventType::Raw)]);
    // The release finds the press's binding though Ctrl is let go first.
    assert_eq!(b.release(DEVICE_KEYBOARD, 2, 0), [ev(61, false, EventType::Raw)]);
    assert_eq!(b.press(DEVICE_KEYBOARD, 2, 0, 0, 2000), [ev(49, true, EventType::Raw)]);
    b.release(DEVICE_KEYBOARD, 2, 0);
    // Ctrl+C has no binding of its own: C's.
    assert_eq!(b.press(DEVICE_KEYBOARD, 25, MOD_CTRL, 0, 3000), [ev(3, true, EventType::Click)]);
    b.release(DEVICE_KEYBOARD, 25, 0);
    // Shift is the sprint key, so it is no modifier at all.
    assert_eq!(b.press(DEVICE_KEYBOARD, 2, MOD_SHIFT | MOD_CTRL, 0, 4000), [ev(61, true, EventType::Raw)]);
}

#[test]
fn without_cascading_only_the_held_modifiers_match() {
    let b = bindings();
    b.input_settings(false, 250, 250);
    assert!(b.press(DEVICE_KEYBOARD, 25, MOD_CTRL, 0, 1000).is_empty());
}

#[test]
fn a_paused_manager_finds_only_escape() {
    let b = bindings();
    b.set_game_action_input_paused(true);
    assert!(b.press(DEVICE_KEYBOARD, 25, 0, 0, 1000).is_empty());
    assert_eq!(b.press(DEVICE_KEYBOARD, 1, 0, 0, 1000), [ev(7, true, EventType::Click)]);
}

#[test]
fn the_context_decides_between_mouse_bindings() {
    let b = bindings();
    // Nothing interactive under the cursor: a left click is Select's.
    assert_eq!(b.press(DEVICE_MOUSE, 0, 0, 0, 1000), [ev(10, true, EventType::Click)]);
    b.release(DEVICE_MOUSE, 0, 1050);
    // A second click within the window finds no DoubleClick binding for this context, so Select's Click again.
    assert_eq!(b.press(DEVICE_MOUSE, 0, 0, 0, 1100), [ev(10, true, EventType::Click)]);
    b.release(DEVICE_MOUSE, 0, 1150);
    // Over something interactive a double click is MouseInteract's: the mouse's lookup passes over Select's Click
    // to find a DoubleClick binding.
    b.press(DEVICE_MOUSE, 0, 0, CONTEXT_MOUSE_OVER_INTERACTIVE, 5000);
    b.release(DEVICE_MOUSE, 0, 5050);
    assert_eq!(
        b.press(DEVICE_MOUSE, 0, 0, CONTEXT_MOUSE_OVER_INTERACTIVE, 5100),
        [ev(11, true, EventType::DoubleClick)]
    );
    // In automatic mouse mode Select's binding does not match.
    b.release(DEVICE_MOUSE, 0, 5150);
    assert!(b.press(DEVICE_MOUSE, 0, 0, CONTEXT_AUTOMATIC_MOUSE_MODE, 9000).is_empty());
}

#[test]
fn a_click_comes_up_only_when_the_look_did_not_drag() {
    let b = bindings();
    // Outside mouse look a click's release is not heard.
    b.press(DEVICE_MOUSE, 0, 0, 0, 1000);
    assert!(b.release(DEVICE_MOUSE, 0, 1100).is_empty());
    assert!(!b.is_action_down(10));
    // In mouse look, a release after a short move is heard.
    b.set_mouse_look(true);
    b.press(DEVICE_MOUSE, 0, 0, 0, 5000);
    b.mouse_moved(3.0, 4.0);
    assert_eq!(b.release(DEVICE_MOUSE, 0, 7000), [ev(10, false, EventType::Click)]);
    // Held 2 s, the drag may be 5 px at most (5 / (2000 / 2000) = 5): 6 px is a drag.
    b.press(DEVICE_MOUSE, 0, 0, 0, 10000);
    b.mouse_moved(6.0, 0.0);
    assert!(b.release(DEVICE_MOUSE, 0, 12000).is_empty());
    // Held 100 ms it may be 100 px.
    b.press(DEVICE_MOUSE, 0, 0, 0, 20000);
    b.mouse_moved(60.0, 0.0);
    assert_eq!(b.release(DEVICE_MOUSE, 0, 20100), [ev(10, false, EventType::Click)]);
}

#[test]
fn the_wheel_clicks_without_holding() {
    let b = bindings();
    assert_eq!(b.press(DEVICE_MOUSE, 5, 0, 0, 1000), [ev(170, true, EventType::Click)]);
    assert!(!b.is_action_down(170));
    assert!(b.release(DEVICE_MOUSE, 5, 1000).is_empty());
}

#[test]
fn losing_the_focus_lets_go_of_everything_silently() {
    let b = bindings();
    b.press(DEVICE_KEYBOARD, 17, 0, 0, 1000);
    b.release_all();
    assert!(!b.is_action_down(24));
    assert!(b.release(DEVICE_KEYBOARD, 17, 0).is_empty());
}

#[test]
fn window_actions_fire_their_apollo_events() {
    use openstar_lua::input_dispatch::apollo_event;
    assert_eq!(apollo_event(3, true), Some("ToggleCharacterWindow"));
    assert_eq!(apollo_event(4, false), Some("ToggleInventory"));
    assert_eq!(apollo_event(168, true), None);
    assert_eq!(apollo_event(168, false), Some("ChatReply"));
    assert_eq!(apollo_event(24, true), None);
}

#[test]
fn a_controller_presses_actions_by_name() {
    let mut b = bindings();
    b.list.push(InputAction { id: 189, name: "DirectionalDash".into(), ..Default::default() });
    b.list.push(InputAction { id: 85, name: "ActionBar3_Slot1".into(), up_down: true, ..Default::default() });
    // As the base map binds it: held, with a release, or a click, without.
    let forward = b.press_action("moveforward").unwrap();
    assert_eq!(forward, ev(24, true, EventType::Raw));
    assert!(b.is_action_down(24));
    assert_eq!(b.release_action(forward), Some(ev(24, false, EventType::Raw)));
    assert_eq!(b.release_action(forward), None, "it is up");
    let panel = b.press_action("CharacterPanel").unwrap();
    assert!(panel.is_click());
    assert_eq!(b.release_action(panel), None);
    assert!(!b.is_action_down(3));
    // Unbound in the map: by whether it can be held.
    assert_eq!(b.press_action("DirectionalDash").unwrap().event, EventType::Click);
    assert_eq!(b.press_action("ActionBar3_Slot1").unwrap().event, EventType::Raw);
    assert_eq!(b.press_action("NoSuchAction"), None);
    b.set_game_action_input_paused(true);
    assert_eq!(b.press_action("MoveForward"), None);
    assert!(b.press_action("Escape").is_some());
}
