//! `GameLib.GetKeyBinding` over an input map and the client's short key names.

use std::rc::Rc;

use openstar_lua::keybinding::{Key, KeyBindings, KeyTexts, DEVICE_KEYBOARD, MOD_ALT, MOD_CTRL, MOD_SHIFT};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

const MAP: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<InputBindings>
    <Input Name="Nothing"/>
    <Input Name="Interact">
        <Key Order="0" Device="Keyboard" Code="33" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="Escape">
        <Key Order="0" Device="Keyboard" Code="1" EventType="Click" MetaKeys=""/>
    </Input>
    <Input Name="ToggleMap">
        <Key Order="0" Device="Keyboard" Code="50" EventType="Click" MetaKeys="CTRL"/>
    </Input>
    <Input Name="Select">
        <Key Order="0" Device="Mouse" Code="1" EventType="Click" MetaKeys="ALT"/>
    </Input>
    <Input Name="MouseInteract">
        <Key Order="3" Device="Mouse" Code="1" EventType="Click" MetaKeys=""/>
    </Input>
</InputBindings>"#;

/// The English texts the formatter uses.
fn text(id: u32) -> String {
    match id {
        63 => "Error !",
        0x7657a => "Unbound",
        0x96a6c => "Unknown",
        0xb3d95 => "C",
        0xb3d96 => "S",
        0xb3d97 => "A",
        0x9596d => "RMB",
        736673 => "Esc",
        _ => "",
    }
    .into()
}

fn bindings() -> KeyBindings {
    KeyBindings::from_input_map(MAP, KeyTexts::from_lookup(text)).unwrap()
}

#[test]
fn short_names_of_the_first_slot() {
    let b = bindings();
    // A scan code Windows names (F), one from the client's own table (Esc), modifiers, a mouse button.
    assert_eq!(b.short_text("Interact"), "F");
    assert_eq!(b.short_text("Escape"), "Esc");
    assert_eq!(b.short_text("ToggleMap"), "C-M");
    assert_eq!(b.short_text("Select"), "A-RMB");
    // Names compare without case.
    assert_eq!(b.short_text("interact"), "F");
    // No key in slot 0: unbound; an action the map does not have: the error text.
    assert_eq!(b.short_text("Nothing"), "Unbound");
    assert_eq!(b.short_text("MouseInteract"), "Unbound");
    assert_eq!(b.short_text("NoSuchAction"), "Error !");
}

#[test]
fn modifiers_print_ctrl_alt_shift() {
    let b = bindings();
    let k = Key { device: DEVICE_KEYBOARD, code: 16, modifiers: MOD_SHIFT | MOD_ALT | MOD_CTRL };
    assert_eq!(b.key_text(k), "C-A-S-Q");
    // A scan code with no name: "Unknown", still with its modifiers.
    assert_eq!(b.key_text(Key { device: DEVICE_KEYBOARD, code: 0x170, modifiers: MOD_SHIFT }), "S-Unknown");
    // Unbound takes no modifiers.
    assert_eq!(b.key_text(Key { device: 0, code: 5, modifiers: MOD_CTRL }), "Unbound");
}

#[test]
fn get_key_binding_from_lua() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_key_bindings(bindings()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval("t", "require 'GameLib' return GameLib.GetKeyBinding('Interact'), GameLib.GetKeyBinding('Bogus')")
        .unwrap();
    assert_eq!(format!("{v:?}"), r#"MultiValue([String("F"), String("Error !")])"#);
}
