//! `Button:AttachWindow` (FUN_140131e90) and the check state that shows and
//! hides the attached window (`SetCheck`, FUN_140131880).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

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

// Shaped like ObjectiveTracker's settings button and its context menu.
const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="40">
    <Control Class="Button" Name="ShortcutBtn" ButtonType="Check" RAnchorOffset="40" BAnchorOffset="40">
      <Control Class="Window" Name="ContextMenu" Visible="1" NoClip="1"/>
    </Control>
  </Form>
</Forms>"#;

#[test]
fn check_state_shows_and_hides_the_attached_window() {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), res, Rc::new(files));
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, {})
        B = W:FindChild("ShortcutBtn")
        M = W:FindChild("ContextMenu")
        B:AttachWindow(M)
        Attached = M:IsShown()
        ByWindow = B:IsChecked()
        M:Show(false)
        Hidden = B:IsChecked()
        M:Show(true)
        Shown = B:IsChecked()
        B:SetCheck(false)
        Unchecked = M:IsShown()
        B:SetCheck(true)
        Checked = M:IsShown()
        "#,
    )
    .unwrap();
    let got: Vec<String> =
        rt.eval("t", "return Attached, Unchecked, Checked, ByWindow, Hidden, Shown").unwrap().iter().map(|v| format!("{v:?}")).collect();
    // Attaching changes nothing; setting the state, even unchanged, does.
    assert_eq!(got[..3], ["Boolean(true)", "Boolean(false)", "Boolean(true)"]);
    // And the button is checked while the window is shown.
    assert_eq!(got[3..], ["Boolean(true)", "Boolean(false)", "Boolean(true)"]);
}
