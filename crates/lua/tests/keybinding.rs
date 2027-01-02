//! `GameLib.GetKeyBinding` over an input map and the client's short key names.

use std::rc::Rc;

use openstar_lua::keybinding::{InputAction, Key, KeyBindings, KeyTexts, DEVICE_KEYBOARD, MOD_ALT, MOD_CTRL, MOD_SHIFT};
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
    <Input Name="Both">
        <Key Order="0" Device="Keyboard" Code="33" EventType="Raw" MetaKeys=""/>
        <Key Order="1" Device="Mouse" Code="3" EventType="Raw" MetaKeys=""/>
        <Key Order="2" Device="Mouse" Code="5" EventType="Raw" MetaKeys="SHIFT"/>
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
        626575 => "Escape",
        0x6f362 => "Control",
        0x6f360 => "Shift",
        0x9596c => "Right Mouse Button",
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
fn a_buttons_key_is_slot_1_or_in_automatic_mouse_mode_slot_2_else_the_first() {
    let mut b = bindings();
    let names = ["Both", "Interact", "Select", "Nothing"];
    b.list = (1..).zip(names).map(|(id, name)| InputAction { id, name: name.into(), ..Default::default() }).collect();
    let key = |id, auto| {
        let k = b.button_key(id, auto);
        (k.text, k.mouse.map(|s| s[1]))
    };
    let none = ("'\u{2022}'".to_string(), None);
    // A button with no sprite is named; the wheel is one, after its modifiers.
    assert_eq!(key(1, false), ("".into(), None), "the test's texts name no fourth button");
    assert_eq!(key(1, true), ("S-".into(), Some("BK3:UI_BK3_MouseKey_BottomBar_ScrUp_Red")));
    for auto in [false, true] {
        assert_eq!(key(2, auto), ("F".into(), None));
        assert_eq!(key(3, auto), ("A-".into(), Some("BK3:UI_BK3_MouseKey_BottomBar_Rght_Red")));
        // An action with no key, and none at all: a bullet between two apostrophes.
        assert_eq!((key(4, auto), key(9, auto)), (none.clone(), none.clone()));
    }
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

struct Files(&'static str);

impl openstar_lua::openstar_ui::UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| self.0.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

/// As HUDInteract, which writes a changed key into the window around the one it first showed it in, and HUDAlerts, which
/// shows it once.
#[test]
fn a_shown_key_follows_the_device() {
    use openstar_lua::keybinding::{PadLabel, PadLabels};
    use openstar_lua::openstar_ui::{UiResources, WindowTree};
    use std::{cell::RefCell, sync::Arc};
    let mut b = bindings();
    b.list = vec![InputAction { id: 1, name: "Interact".into(), localized: String::new(), category: 2, display_index: 1, up_down: false }];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_key_bindings(b));
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let forms = r#"<Forms><Form Class="Window" Name="Main"><Control Class="Window" Name="Key"><Control Class="Window" Name="KeyText"/></Control>
        <Control Class="Window" Name="Go"/><Control Class="Window" Name="Word"/></Form></Forms>"#;
    rt.attach_ui(tree, Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files(forms)));
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.exec("Test", "t.lua", br#"
        require "GameLib"
        W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})
        W:FindChild("KeyText"):SetText(GameLib.GetKeyBinding("Interact"))
        W:FindChild("Go"):SetText(GameLib.GetKeyBinding("Interact") .. " >")
        function OnKey() W:FindChild("Key"):SetText(GameLib.GetKeyBinding("Interact")) end
        function Texts()
            local t = {}
            for i, n in ipairs({ "Key", "KeyText", "Go", "Word" }) do t[i] = W:FindChild(n):GetText() end
            return table.concat(t, "|")
        end"#).unwrap();
    let texts = || rt.eval("t", "return Texts()").unwrap().into_iter().next().unwrap().to_string().unwrap();
    rt.update(0.1);
    // Long after: a word that only looks like the key.
    rt.exec("Test", "t.lua", br#"W:FindChild("Word"):SetText("F")"#).unwrap();
    assert_eq!(texts(), "|F|F >|F");

    let label = PadLabel { text: "\u{f502}".into(), sprites: Arc::new(["x".to_owned()]) };
    units.set_pad_labels(Some(Arc::new(PadLabels::from([("interact".to_owned(), label)]))));
    rt.update(0.1);
    rt.exec("Test", "t.lua", b"OnKey()").unwrap();
    assert_eq!(texts(), "|\u{f502}|\u{f502} >|F", "once, in the inner window");
    units.set_pad_labels(None);
    rt.exec("Test", "t.lua", b"OnKey()").unwrap();
    rt.update(0.1);
    assert_eq!(texts(), "|F|F >|F", "and back");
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

#[test]
fn get_key_bindings_lists_the_actions_outside_categories_1_and_9() {
    let mut b = bindings();
    let action = |id, name: &str, category| InputAction {
        id,
        name: name.into(),
        localized: format!("{name}!"),
        category,
        display_index: id * 10,
        up_down: false,
    };
    b.list = vec![action(1, "Interact", 2), action(2, "Escape", 1), action(3, "ToggleMap", 9), action(4, "Select", 3)];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_key_bindings(b));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "require 'GameLib' local t = GameLib.GetKeyBindings() local a, s = t[1], t[2] \
             return #t, a.strAction, a.strActionLocalized, a.idAction, a.idCategory, a.nDisplayIndex, \
             #a.arInputs, a.arInputs[1].eDevice, a.arInputs[1].nCode, a.arInputs[2].eDevice, \
             s.strAction, s.arInputs[1].eDevice, s.arInputs[1].nCode, s.arInputs[1].eModifier",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        r#"MultiValue([Integer(2), String("Interact"), String("Interact!"), Integer(1), Integer(2), Integer(10), Integer(8), Integer(1), Integer(33), Integer(0), String("Select"), Integer(2), Integer(1), Integer(4)])"#
    );
}

#[test]
fn long_names_upper_case_their_modifiers() {
    let b = bindings();
    // The long modifier names are cut to nine characters and upper-cased; keys take their long names.
    let k = Key { device: DEVICE_KEYBOARD, code: 1, modifiers: MOD_CTRL | MOD_SHIFT };
    assert_eq!(b.key_long_text(k), "CONTROL-SHIFT-Escape");
    assert_eq!(b.key_long_text(Key { device: 2, code: 1, modifiers: 0 }), "Right Mouse Button");
    assert_eq!(b.key_long_text(Key { device: 0, code: 0, modifiers: MOD_CTRL }), "Unbound");
}

#[test]
fn key_names_and_action_names_by_enum_from_lua() {
    let mut b = bindings();
    let action =
        |id, name: &str| InputAction { id, name: name.into(), localized: format!("{name}!"), ..Default::default() };
    b.list = vec![action(7, "ToggleMap"), action(8, "Nothing")];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_key_bindings(b));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "require 'GameLib' return GameLib.GetInputKeyNameText({eDevice = 1, nCode = 50, eModifier = 2}), \
             GameLib.GetInputKeyNameText({eDevice = 0, nCode = 50}), \
             GameLib.GetKeyBindingByEnum(7), GameLib.GetKeyBindingByEnum(8), GameLib.GetKeyBindingByEnum(9), \
             GameLib.GetInputActionNameByEnum(7), GameLib.GetInputActionNameByEnum(9), \
             GameLib.CanEditKeySet(2), GameLib.CanEditKeySet(3)",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        r#"MultiValue([String("CONTROL-M"), String("Unbound"), String("C-M"), String("Unbound"), String("Error !"), String("ToggleMap!"), String("Error !"), Boolean(false), Boolean(true)])"#
    );
}
