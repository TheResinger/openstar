//! Drag and drop: `Apollo.BeginDragDrop` / `BeginClickStick` (FUN_14011d310 / FUN_14011d590), the window events
//! a drag sends (`QueryBeginDragDrop`, `QueryDragDrop`, `DragDrop`, `DragDropEnd`, `DragDropCancel`,
//! `DragDropClear`), the `DragDropSysBegin` / `DragDropSysEnd` Apollo events, and
//! `GameLib.DragDropDataToItemLocation` / `ItemLocationToDragDropData` (FUN_1406fba40 / FUN_1406fbbd0).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::{DragResult, MouseButton, UiFiles, UiResources, WindowTree};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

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
    <Control Class="Window" Name="Src" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="50" BAnchorOffset="50">
      <Event Name="QueryBeginDragDrop" Function="OnBegin"/>
      <Event Name="DragDropEnd" Function="OnEnd"/>
      <Event Name="DragDropCancel" Function="OnCancel"/>
      <Event Name="DragDropClear" Function="OnClear"/>
    </Control>
    <Control Class="Window" Name="Dst" LAnchorOffset="100" TAnchorOffset="10" RAnchorOffset="150" BAnchorOffset="50">
      <Event Name="QueryDragDrop" Function="OnQuery"/>
      <Event Name="DragDrop" Function="OnDrop"/>
    </Control>
  </Form>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    Log = {}
    local function log(s) Log[#Log + 1] = s end
    H = {}
    function H:OnBegin(wndHandler, wndControl, x, y)
        log("begin " .. x .. "," .. y)
        Apollo.BeginDragDrop(wndControl, "DDNonCombat", "IconSprite", wndControl:GetData())
        return true
    end
    function H:OnQuery(wndHandler, wndControl, x, y, wndSource, strType, iData)
        log("query " .. wndSource:GetName() .. " " .. strType .. " " .. iData)
        return Accept
    end
    function H:OnDrop(wndHandler, wndControl, x, y, wndSource, strType, iData)
        log("drop " .. x .. "," .. y .. " " .. strType .. " " .. iData)
    end
    function H:OnEnd(wndHandler, wndControl, strType, iData) log("end " .. strType) return KeepAfterEnd end
    function H:OnCancel(wndHandler, wndControl, strType, iData, eReason) log("cancel " .. eReason) end
    function H:OnClear(wndHandler, wndControl, strType, iData) log("clear " .. iData) end
    Sys = {}
    function Sys:Begin(wnd, strType, iData) log("sysbegin " .. wnd:GetName() .. " " .. strType .. " " .. iData) end
    function Sys:End(strType, iData) log("sysend " .. strType .. " " .. iData) end
    Apollo.RegisterEventHandler("DragDropSysBegin", "Begin", Sys)
    Apollo.RegisterEventHandler("DragDropSysEnd", "End", Sys)
    Accept = Apollo.DragDropQueryResult.Accept
    local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
    W = Apollo.LoadForm(xml, "Main", nil, H)
    S = W:FindChild("Src")
    S:SetData(7)
"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
    rt.exec("Test", "t.lua", SCRIPT).unwrap();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    (rt, tree)
}

fn log(rt: &LuaRuntime) -> Vec<String> {
    let v = rt.eval("t", "local l = Log Log = {} return table.concat(l, '|')").unwrap();
    match v.front() {
        Some(mlua::Value::String(s)) => s.to_string_lossy().split('|').filter(|s| !s.is_empty()).map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn drag_from_a_press_and_drop_on_an_accepting_window() {
    let (rt, tree) = runtime();
    tree.borrow_mut().mouse_move(20.0, 20.0);
    tree.borrow_mut().mouse_button(MouseButton::Left, true);
    tree.borrow_mut().mouse_move(25.0, 22.0);
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), ["begin 15,12", "sysbegin Src DDNonCombat 7"]);
    assert_eq!(tree.borrow().drag().map(|d| (d.kind.clone(), d.sprite.clone(), d.data)), Some(("DDNonCombat".into(), "IconSprite".into(), 7)));
    // Over the destination: asked once for this position, then the release drops there; the drop handler returns
    // nothing, so the source's DragDropEnd runs and (returning nothing) ends the drag.
    tree.borrow_mut().mouse_move(110.0, 20.0);
    rt.dispatch_ui_events();
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), ["query Src DDNonCombat 7"]);
    assert!(tree.borrow_mut().mouse_button(MouseButton::Left, false));
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), ["drop 10,10 DDNonCombat 7", "end DDNonCombat", "clear 7", "sysend DDNonCombat 7"]);
    assert!(tree.borrow().drag().is_none());
}

#[test]
fn click_stick_cancels_and_a_new_drag_ends_the_old() {
    let (rt, tree) = runtime();
    rt.eval("t", "Apollo.BeginClickStick(S, 'DDBagItem', 'Icon', 3)").unwrap();
    assert_eq!(log(&rt), ["sysbegin Src DDBagItem 3"]);
    // A second drag ends the first (DragDropClear, then DragDropSysEnd) before it starts.
    rt.eval("t", "Apollo.BeginClickStick(S, 'DDBagItem', 'Icon', {})").unwrap();
    assert_eq!(log(&rt), ["clear 3", "sysend DDBagItem 3", "sysbegin Src DDBagItem 0"]);
    // Over the form, which has no query handler: it ignores the drag. A right click on the stuck drag cancels it
    // (ClickedOnNothing).
    tree.borrow_mut().mouse_move(400.0, 400.0);
    rt.dispatch_ui_events();
    assert!(tree.borrow().drag().is_some_and(|d| d.result == DragResult::Ignore && d.target.is_some() && d.stuck));
    assert!(tree.borrow_mut().mouse_button(MouseButton::Right, true));
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), ["cancel 2", "clear 0", "sysend DDBagItem 0"]);
    // No window: nothing starts.
    rt.eval("t", "Apollo.BeginDragDrop(nil, 'DDBagItem', 'Icon', 1)").unwrap();
    assert!(log(&rt).is_empty() && tree.borrow().drag().is_none());
    // DragDropEnd returning true keeps the drag after a drop.
    rt.eval("t", "KeepAfterEnd = true Apollo.BeginDragDrop(S, 'DDBagItem', 'Icon', 5)").unwrap();
    tree.borrow_mut().mouse_move(120.0, 30.0);
    rt.dispatch_ui_events();
    tree.borrow_mut().mouse_button(MouseButton::Left, false);
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), ["sysbegin Src DDBagItem 5", "query Src DDBagItem 5", "drop 20,20 DDBagItem 5", "end DDBagItem"]);
    assert!(tree.borrow().drag().is_some());
}

#[test]
fn item_location_drag_data() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([]))));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local G = require 'GameLib' local l = G.DragDropDataToItemLocation(0x1203) \
             local s = G.DragDropDataToItemLocation('513') local n = G.DragDropDataToItemLocation({}) \
             return l.eType, l.nBagIndex, s.eType, s.nBagIndex, n.eType, \
             G.ItemLocationToDragDropData(1, 5), G.ItemLocationToDragDropData(0x112, 0x1ff), \
             G.ItemLocationToDragDropData(300, 1)",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Integer(18), Integer(3), Integer(2), Integer(1), Integer(0), Integer(261), Integer(4863), \
         Integer(-1)])"
    );
}
