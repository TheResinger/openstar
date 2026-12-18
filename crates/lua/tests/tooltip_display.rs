//! Tooltips on screen (`spec/rules/ui-tooltips.md`): the `GenerateTooltip` events a mouse move sends, the window
//! tooltip methods, the documents they take and the world tooltip container.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::{GameInfo, GameLib, LuaRuntime};
use openstar_ui::{DrawList, UiFiles, UiResources, WindowTree};

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.get(path).map(|s| s.clone().into_bytes())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="400" BAnchorOffset="400">
    <Event Name="GenerateTooltip" Function="OnTooltip"/>
    <Control Class="Window" Name="Lazy" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="50" BAnchorOffset="50" IgnoreMouse="1"/>
    <Control Class="Window" Name="Text" LAnchorOffset="60" TAnchorOffset="10" RAnchorOffset="100" BAnchorOffset="50" Tooltip="Hello"/>
    <Control Class="Window" Name="Off" LAnchorOffset="110" TAnchorOffset="10" RAnchorOffset="150" BAnchorOffset="50" Enabled="0" Tooltip="Off"/>
    <Control Class="CashWindow" Name="Cash" LAnchorOffset="160" TAnchorOffset="10" RAnchorOffset="200" BAnchorOffset="50"/>
    <Control Class="Grid" Name="Grid" LAnchorOffset="10" TAnchorOffset="100" RAnchorOffset="110" BAnchorOffset="200" RowHeight="20" MultiColumn="1">
      <Column Name="A" Width="50"/>
      <Column Name="B" Width="50"/>
    </Control>
  </Form>
  <Form Class="Window" Name="Stack" RAnchorOffset="200" BAnchorOffset="200">
    <Control Class="Window" Name="Top" RAnchorOffset="200" BAnchorOffset="80" BottomEdgeControlsAnchor="Top_Bottom"/>
    <Control Class="MLWindow" Name="Body" TAnchorPoint="Top_Bottom" TAnchorOffset="6" RAnchorOffset="200" BAnchorPoint="Top_Bottom" BottomEdgeControlsAnchor="Body_Bottom"/>
    <Control Class="Window" Name="Rest" TAnchorPoint="Body_Bottom" TAnchorOffset="10" RAnchorOffset="200" BAnchorPoint="1" BAnchorOffset="-8" Visible="0"/>
  </Form>
  <Form Class="Window" Name="Tip" RAnchorOffset="120" BAnchorOffset="40" TooltipForm="1"/>
</Forms>"#;

const SCRIPT: &[u8] = br#"
    Log = {}
    H = {}
    function H:OnTooltip(wndHandler, wndControl, eType, a, b)
        if type(a) == "userdata" then a = a:GetAmount() b = b:GetAmount() end
        Log[#Log + 1] = wndControl:GetName() .. " " .. eType .. " " .. tostring(a) .. " " .. tostring(b)
        if wndControl:GetName() == "Lazy" then
            wndControl:SetTooltip("Made")
        end
    end
    local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
    X = xml
    W = Apollo.LoadForm(xml, "Main", nil, H)
"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.attach_ui(Rc::clone(&tree), Rc::clone(&res), Rc::new(files));
    rt.exec("Test", "t.lua", SCRIPT).unwrap();
    tree.borrow_mut().set_screen_size(800.0, 600.0);
    tree.borrow_mut().layout(&res.borrow());
    (rt, tree)
}

fn log(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "local l = Log Log = {} return table.concat(l, '|')").unwrap();
    match v.front() {
        Some(mlua::Value::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}

/// Moves the mouse and runs a frame `dt` later. Returns the window whose tooltip shows, if one does.
fn hover(rt: &LuaRuntime, tree: &RefCell<WindowTree>, x: f32, y: f32, dt: f64) -> Option<String> {
    tree.borrow_mut().mouse_move(x, y);
    rt.dispatch_ui_events();
    let mut t = tree.borrow_mut();
    t.advance(dt);
    t.draw(&mut UiResources::empty(), &mut DrawList::default());
    let id = t.tooltip_window().filter(|_| t.tooltip_shown())?;
    t.get(id).map(|w| w.name.clone())
}

#[test]
fn a_window_without_a_tooltip_is_asked_for_one() {
    let (rt, tree) = runtime();
    // The window makes one, so it shows; its parent is asked too, as a move goes to every window under the mouse.
    assert_eq!(hover(&rt, &tree, 15.0, 30.0, 1.0).as_deref(), Some("Lazy"));
    assert_eq!(log(&rt), "Lazy 0 5 20|Main 0 15 30");
    // It has one now.
    hover(&rt, &tree, 16.0, 30.0, 1.0);
    assert_eq!(log(&rt), "Main 0 16 30");
    assert_eq!(hover(&rt, &tree, 70.0, 30.0, 0.0).as_deref(), Some("Text"));
    // A disabled window's does not show, nor is it asked.
    assert_eq!(hover(&rt, &tree, 120.0, 30.0, 1.0), None);
    assert_eq!(log(&rt), "Main 0 70 30|Main 0 120 30");
    // The delay is the console variable's.
    assert_eq!(hover(&rt, &tree, 70.0, 30.0, 0.1), None);
    rt.exec("Test", "t.lua", b"Apollo.SetConsoleVariable('ui.TooltipDelay', 0.05)").unwrap();
    rt.dispatch_ui_events();
    assert_eq!(hover(&rt, &tree, 70.0, 31.0, 0.1).as_deref(), Some("Text"));
}

#[test]
fn money_and_grids_say_what_is_under_the_mouse() {
    let (rt, tree) = runtime();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        W:FindChild("Cash"):SetAmount(250, true)
        local grid = W:FindChild("Grid")
        grid:AddRow("one") grid:AddRow("two")
        "#,
    )
    .unwrap();
    hover(&rt, &tree, 170.0, 30.0, 0.0);
    hover(&rt, &tree, 171.0, 30.0, 0.0);
    assert_eq!(log(&rt), "Cash 10 250 0|Main 0 170 30|Main 0 171 30");
    hover(&rt, &tree, 20.0, 105.0, 0.0);
    hover(&rt, &tree, 22.0, 105.0, 0.0);
    hover(&rt, &tree, 70.0, 125.0, 0.0);
    let calls: Vec<String> = log(&rt).split('|').filter(|l| l.starts_with("Grid")).map(str::to_owned).collect();
    assert_eq!(calls, ["Grid 1 0 0", "Grid 1 1 1"]);
}

#[test]
fn tooltip_forms_belong_to_their_window() {
    let (rt, tree) = runtime();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local w = W:FindChild("Text")
        assert(w:HasTooltip() and not w:HasTooltipSecondary())
        local a = w:LoadTooltipForm(X, "Tip", {})
        local b = w:LoadTooltipFormSecondary(X, "Tip", {})
        assert(a:IsValid() and w:HasTooltip() and w:HasTooltipSecondary())
        -- A window with a parent is no tooltip form.
        assert(w:SetTooltipForm(W:FindChild("Lazy")) == false and a:IsValid())
        assert(w:SetTooltipForm(a) == true and a:IsValid())
        local other = W:FindChild("Lazy")
        local doc = XmlDoc.new()
        doc:AddLine("x")
        w:SetTooltipDoc(doc)
        assert(not a:IsValid() and b:IsValid() and w:HasTooltip())
        -- Only documents are copied.
        other:SetTooltipToWindow(w)
        assert(other:HasTooltip() and not other:HasTooltipSecondary())
        w:SetTooltip("")
        w:SetTooltipFormSecondary(nil)
        assert(not w:HasTooltip() and not w:HasTooltipSecondary() and not b:IsValid())
        T = w:LoadTooltipForm(X, "Tip", {})
        w:SetTooltipType(1) -- NavText
        Apollo.SetNavTextAnchor(30, true, 500, false)
        "#,
    )
    .unwrap();
    assert_eq!(hover(&rt, &tree, 70.0, 30.0, 1.0).as_deref(), Some("Text"));
    let left = rt.eval("t", "local l, t, r, b = T:GetAnchorOffsets() return l .. ',' .. t .. ',' .. r .. ',' .. b").unwrap();
    assert_eq!(left.front().unwrap().to_string().unwrap(), "30,460,150,500");
    rt.exec("Test", "t.lua", b"W:Destroy() assert(not T:IsValid())").unwrap();
}

/// The spell tooltip's description: its edges follow a named anchor, and the hidden block below
/// keeps its height until the form is placed again, which the addon's sums rely on.
#[test]
fn content_height_counts_from_a_named_anchor() {
    let (rt, _tree) = runtime();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local form = Apollo.LoadForm(X, "Stack", nil, {})
        local body, rest = form:FindChild("Body"), form:FindChild("Rest")
        local before = rest:GetHeight()
        local _, height = body:SetHeightToContentHeight(30)
        assert(height >= 30, height)
        assert(math.abs(body:GetHeight() - height) < 0.01, body:GetHeight() .. " " .. height)
        local l, t, r, b = body:GetAnchorOffsets()
        assert(t == 6 and b == 6 + height, t .. " " .. b)
        assert(rest:GetHeight() == before, rest:GetHeight() .. " " .. before)
        form:SetAnchorOffsets(0, 0, 200, 220)
        assert(math.abs(rest:GetHeight() - (220 - 8 - 80 - b - 10)) < 0.01, rest:GetHeight())
        "#,
    )
    .unwrap();
}

#[test]
fn documents_keep_their_lines_formatting() {
    let (rt, _tree) = runtime();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local doc = XmlDoc.new()
        doc:StartTooltip(250)
        doc:AddLine("A <T TextColor=\"red\">b</T>", "ff00ff00", "CRB_InterfaceSmall", "Right")
        doc:AppendText(" < c", ApolloColor.new(1, 0, 0, 1))
        doc:AddLine("d")
        doc:AddLine(nil)
        S = doc:ToString()
        "#,
    )
    .unwrap();
    let s = rt.eval("t", "return S").unwrap().front().unwrap().to_string().unwrap();
    assert_eq!(
        s,
        "<P TextColor=\"ff00ff00\" Font=\"CRB_InterfaceSmall\" Align=\"Right\">A <T TextColor=\"red\">b</T>\
         <T TextColor=\"FFFF0000\"> &lt; c</T></P><P TextColor=\"FFFFFFFF\" Font=\"Default\" Align=\"Left\">d</P>"
    );
    assert_eq!(openstar_ui::aml::plain_text(&s), "A b < c\nd");
}

#[test]
fn the_world_container_is_asked_each_frame() {
    let (rt, tree) = runtime();
    rt.exec("Test", "t.lua", b"require 'GameLib' GameLib.SetWorldTooltipContainer(W:FindChild('Lazy'))").unwrap();
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), "Lazy 7 nil ");
    // Its tooltip is the one that shows now, so it is not asked again until the mouse moves.
    rt.dispatch_ui_events();
    assert_eq!(log(&rt), "");
    assert_eq!(hover(&rt, &tree, 70.0, 30.0, 1.0).as_deref(), Some("Text"));
    assert_eq!(log(&rt), "Main 0 70 30");
}
