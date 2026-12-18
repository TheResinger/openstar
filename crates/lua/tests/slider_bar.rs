//! SliderBar changes the user makes (FUN_1401749f0): `SliderBarChanging`'s
//! handler allows or refuses the change, then `SliderBarChanged` fires.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::LuaRuntime;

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
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="40">
    <Control Class="SliderBar" Name="Slider" Min="0" Max="10" TickAmount="1" DiscreteTicks="1" InitialValue="2">
      <Event Name="SliderBarChanging" Function="OnChanging"/>
      <Event Name="SliderBarChanged" Function="OnChanged"/>
    </Control>
  </Form>
</Forms>"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>, WindowId) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), res, Rc::new(files));
    rt.exec(
        "Test",
        "t.lua",
        br#"
        Log = {}
        Allow = true
        local H = {}
        function H:OnChanging(wndHandler, wndControl, fNew, fOld)
            table.insert(Log, "changing " .. fNew .. " " .. fOld)
            return Allow
        end
        function H:OnChanged(wndHandler, wndControl, fNew, fOld)
            table.insert(Log, "changed " .. fNew .. " " .. fOld)
        end
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, H)
        S = W:FindChild("Slider")
        "#,
    )
    .unwrap();
    let id = {
        let t = tree.borrow();
        t.all_windows().into_iter().find(|w| t.get(*w).is_some_and(|w| w.name == "Slider")).unwrap()
    };
    (rt, tree, id)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn changing_handler_allows_or_refuses() {
    let (rt, tree, id) = runtime();
    // Snapped to the tick before the events.
    tree.borrow_mut().slider_change(id, 5.4);
    rt.dispatch_ui_events();
    assert_eq!(
        eval(&rt, "return S:GetValue(), table.concat(Log, ', ')"),
        ["Integer(5)", r#"String("changing 5 2, changed 5 2")"#]
    );
    rt.exec("Test", "u.lua", b"Allow = false; Log = {}").unwrap();
    tree.borrow_mut().slider_change(id, 8.0);
    rt.dispatch_ui_events();
    assert_eq!(
        eval(&rt, "return S:GetValue(), table.concat(Log, ', ')"),
        ["Integer(5)", r#"String("changing 8 5")"#]
    );
}

#[test]
fn set_value_snaps_without_events() {
    let (rt, _, _) = runtime();
    assert_eq!(eval(&rt, "S:SetValue(3.6); return S:GetValue(), #Log"), ["Integer(4)", "Integer(0)"]);
}
