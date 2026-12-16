//! Window subclasses: `Apollo.RegisterWindowSubclass` (FUN_140119de0), a
//! form control's `Subclass` attribute (FUN_1400c6ff0), `SetWindowSubclass`
//! (FUN_1400df760), `GetWindowSubclass` (FUN_1400df9e0) and the subclass's
//! event handlers.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::tree::EventArg;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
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
    <Control Class="Window" Name="ItemIcon" Subclass="ItemWindowSubclass"/>
    <Control Class="Window" Name="Unregistered" Subclass="NoSuchSubclass"/>
    <Control Class="Window" Name="Plain"/>
  </Form>
</Forms>"#;

// Shaped like UI/Util/ItemWindowSubclass.lua.
const REGISTRAR: &[u8] = br#"
    Log = {}
    local Sub = {}
    function Sub:new(o) o = o or {} setmetatable(o, self) self.__index = self return o end
    function Sub:OnAttached(wnd, strParam) table.insert(Log, "attached " .. wnd:GetName()) end
    function Sub:OnDetached(wnd) table.insert(Log, "detached " .. wnd:GetName()) end
    function Sub:SetItem(item) self.wnd:SetData(item) end
    function Sub:OnMouseButtonUp(wndHandler, wndControl, eButton)
        table.insert(Log, "up " .. wndHandler:GetName() .. " " .. tostring(eButton))
    end
    local Registrar = {}
    function Registrar:SubclassWindow(wndNew, strSubclass, strParam)
        table.insert(Log, "subclass " .. strSubclass)
        wndNew:SetWindowSubclass(Sub:new({wnd = wndNew}), strParam)
    end
    First = Apollo.RegisterWindowSubclass("ItemWindowSubclass", Registrar,
        {{strEvent = "MouseButtonUp", strFunction = "OnMouseButtonUp"}})
    Again = Apollo.RegisterWindowSubclass("ItemWindowSubclass", Registrar, {})
    NotTable = Apollo.RegisterWindowSubclass("Other", 5, {})
"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), res, Rc::new(files));
    rt.exec("Util", "registrar.lua", REGISTRAR).unwrap();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, {})
        I = W:FindChild("ItemIcon")
        "#,
    )
    .unwrap();
    (rt, tree)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn registration() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "return First, Again, NotTable, Apollo.IsWindowSubclassRegistered('ItemWindowSubclass'), \
             Apollo.IsWindowSubclassRegistered('Other')"
        ),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );
}

#[test]
fn form_controls_get_their_subclass() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "return table.concat(Log, ','), I:GetWindowSubclass() ~= nil, \
             W:FindChild('Unregistered'):GetWindowSubclass(), W:FindChild('Plain'):GetWindowSubclass()"
        ),
        ["String(\"subclass ItemWindowSubclass,attached ItemIcon\")", "Boolean(true)", "Nil", "Nil"]
    );
    // As DailyRewards.lua: the subclass object reaches its window.
    assert_eq!(
        eval(&rt, "I:GetWindowSubclass():SetItem(42) return I:GetData()"),
        ["Integer(42)"]
    );
    // A second subclass object is refused while one is set.
    assert_eq!(eval(&rt, "return I:SetWindowSubclass({})"), ["Nil"]);
    assert_eq!(eval(&rt, "return W:FindChild('Plain'):SetWindowSubclass(5)"), ["Boolean(false)"]);
}

#[test]
fn reset_subclass() {
    let (rt, _) = runtime();
    // The same subclass again keeps the object.
    assert_eq!(
        eval(&rt, "local o = I:GetWindowSubclass() local r = I:ResetSubclass('ItemWindowSubclass') \
                   return r, I:GetWindowSubclass() == o, #Log"),
        ["Boolean(true)", "Boolean(true)", "Integer(2)"]
    );
    assert_eq!(eval(&rt, "return I:ResetSubclass('NoSuchSubclass')"), ["Boolean(false)"]);
    // A plain window takes one on request.
    assert_eq!(
        eval(&rt, "local p = W:FindChild('Plain') return p:ResetSubclass('ItemWindowSubclass'), \
                   p:GetWindowSubclass() ~= nil"),
        ["Boolean(true)", "Boolean(true)"]
    );
}

#[test]
fn subclass_event_handlers() {
    let (rt, tree) = runtime();
    let icon = {
        let t = tree.borrow();
        let root = t.roots().into_iter().find(|r| t.get(*r).is_some_and(|w| w.name == "Main")).unwrap();
        t.descendants(root).into_iter().find(|d| t.get(*d).is_some_and(|w| w.name == "ItemIcon")).unwrap()
    };
    tree.borrow_mut().push_event("MouseButtonUp", icon, vec![EventArg::Int(1)]);
    rt.dispatch_ui_events();
    assert_eq!(eval(&rt, "return Log[#Log]"), ["String(\"up ItemIcon 1\")"]);
}
