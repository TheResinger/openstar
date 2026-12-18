//! Saving rebinds: the `SaveKeyBinding` `ActionConfirmButton` (`SetActionData` = `FUN_140526610` /
//! `FUN_140521a70`, the click `FUN_1405212e0`), the 0x056F it sends (`FUN_1404db030`) and the 0x056F the server
//! sends laid over the base map (`FUN_1404d7090`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::keybinding::{InputAction, KeyBindings, KeyTexts};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{AnyMessage, KeyBindingEntry, KeyBindingSetData};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

const MAP: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<InputBindings>
    <Input Name="Interact">
        <Key Order="0" Device="Keyboard" Code="33" EventType="Raw" MetaKeys=""/>
    </Input>
    <Input Name="Jump">
        <Key Order="0" Device="Keyboard" Code="57" EventType="Raw" MetaKeys=""/>
    </Input>
</InputBindings>"#;

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)).map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="ActionConfirmButton" Name="Save" ButtonType="PushButton" LAnchorOffset="10" TAnchorOffset="10"
             RAnchorOffset="50" BAnchorOffset="50">
      <Event Name="KeyBindingSaved" Function="OnSaved"/>
    </Control>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    require 'GameLib'
    Log = {}
    H = {}
    function H:OnSaved(wndHandler, wndControl) Log[#Log + 1] = "saved " .. wndControl:GetName() end
    function H:OnKeyChanged(strName) Log[#Log + 1] = "changed " .. strName end
    function H:OnUpdated() Log[#Log + 1] = "updated" end
    Apollo.RegisterEventHandler("KeyBindingKeyChanged", "OnKeyChanged", H)
    Apollo.RegisterEventHandler("KeyBindingUpdated", "OnUpdated", H)
    local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
    W = Apollo.LoadForm(xml, "Main", nil, H)
    Save = W:FindChild("Save")
    -- What the Keybinding addon does: edit GetKeyBindings' list and hand it to the button.
    function Rebind(code, code2)
        local t = GameLib.GetKeyBindings()
        for _, a in ipairs(t) do
            if a.strAction == "Interact" then
                a.arInputs[1].nCode = code
                a.arInputs[2] = { eDevice = 1, nCode = code2, eModifier = 0 }
            end
        end
        Save:SetActionData(GameLib.CodeEnumConfirmButtonType.SaveKeyBinding, t)
    end
"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>, Rc<Units>) {
    let mut b = KeyBindings::from_input_map(MAP, KeyTexts::default()).unwrap();
    b.list = vec![
        InputAction { id: 5, name: "Interact".into(), category: 2, ..Default::default() },
        InputAction { id: 6, name: "Jump".into(), category: 3, ..Default::default() },
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_key_bindings(b));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
    rt.exec("Test", "t.lua", SCRIPT).unwrap();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    (rt, tree, units)
}

fn click(rt: &LuaRuntime, tree: &RefCell<WindowTree>) {
    tree.borrow_mut().mouse_move(20.0, 20.0);
    tree.borrow_mut().mouse_button(MouseButton::Left, true);
    tree.borrow_mut().mouse_button(MouseButton::Left, false);
    rt.dispatch_ui_events();
    rt.fire_unit_events();
}

fn log(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "local l = Log Log = {} return table.concat(l, '|')").unwrap();
    match v.front() {
        Some(mlua::Value::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

fn entry(action_id: u16, slot0_code: u32) -> KeyBindingEntry {
    KeyBindingEntry { action_id, slot0_device: 1, slot0_code, ..Default::default() }
}

#[test]
fn saving_applies_the_records_fires_the_events_and_sends_the_keyset() {
    let (rt, tree, units) = runtime();
    // The account's keyset (3, the default) arrives empty: the base map.
    units.apply(&AnyMessage::KeyBindingSetData(KeyBindingSetData { entries: vec![], key_set_owner_id: 0 }));
    units.drain_requests();
    rt.fire_unit_events();
    assert_eq!(log(&rt), "updated");
    // The dispatch's index is built from the bindings before the save.
    assert_eq!(units.key_bindings().press(1, 33, 0, 0, 0).iter().map(|e| e.action).collect::<Vec<_>>(), [5]);
    units.key_bindings().release(1, 33, 0);
    // Interact to F (code 33 → 18) with Shift (42), which cannot be bound, in its second slot.
    rt.eval("t", "Rebind(18, 42)").unwrap();
    click(&rt, &tree);
    assert_eq!(log(&rt), "saved Save|changed Interact");
    assert_eq!(units.key_bindings().key("Interact", 0).map(|k| k.code), Some(18));
    // The reserved key's slot is unbound (device 0), its code kept.
    assert_eq!(units.key_bindings().key("Interact", 1).map(|k| (k.device, k.code)), Some((0, 42)));
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::SaveKeySet(KeyBindingSetData {
            entries: vec![KeyBindingEntry { slot1_code: 42, ..entry(5, 18) }],
            key_set_owner_id: 0,
        })]
    );
    assert_eq!(eval(&rt, "return GameLib.GetKeyBinding('Interact')"), r#"MultiValue([String("E")])"#);
    // The world's input dispatch follows: the new key presses Interact, the old one nothing.
    let b = units.key_bindings();
    assert_eq!(b.press(1, 18, 0, 0, 1000).iter().map(|e| (e.action, e.down)).collect::<Vec<_>>(), [(5, true)]);
    b.release(1, 18, 0);
    assert!(b.press(1, 33, 0, 0, 2000).is_empty());
    b.release(1, 33, 0);
    // The same records again change nothing: no event, nothing sent, but the button still says it saved.
    click(&rt, &tree);
    assert_eq!(log(&rt), "saved Save");
    assert!(units.drain_requests().is_empty());
    // Back to the default: the cached entry is sent at its default so the server's copy follows.
    let back = "local t = GameLib.GetKeyBindings() t[1].arInputs[1].nCode = 33 t[1].arInputs[2] = { eDevice = 0 } \
                Save:SetActionData(GameLib.CodeEnumConfirmButtonType.SaveKeyBinding, t)";
    rt.eval("t", back).unwrap();
    click(&rt, &tree);
    assert_eq!(log(&rt), "saved Save|changed Interact");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::SaveKeySet(KeyBindingSetData { entries: vec![entry(5, 33)], key_set_owner_id: 0 })]
    );
}

#[test]
fn the_server_s_keyset_lays_its_entries_over_the_base_map() {
    let (rt, _tree, units) = runtime();
    let m = KeyBindingSetData { entries: vec![entry(6, 47)], key_set_owner_id: 0 };
    units.apply(&AnyMessage::KeyBindingSetData(m));
    rt.fire_unit_events();
    assert_eq!(log(&rt), "updated");
    assert_eq!(units.key_bindings().key("Jump", 0).map(|k| k.code), Some(47));
    assert_eq!(units.key_bindings().default_key("Jump", 0).map(|k| k.code), Some(57));
    // The stock keysets stay the base map.
    assert_eq!(
        eval(&rt, "local t = GameLib.GetInputKeySet(1) return t[2].arInputs[1].nCode"),
        "MultiValue([Integer(57)])"
    );
    // Another owner's keyset is kept, not loaded.
    units.apply(&AnyMessage::KeyBindingSetData(KeyBindingSetData { entries: vec![entry(6, 48)], key_set_owner_id: 9 }));
    rt.fire_unit_events();
    assert_eq!(log(&rt), "");
    assert_eq!(units.key_bindings().key("Jump", 0).map(|k| k.code), Some(47));
}
