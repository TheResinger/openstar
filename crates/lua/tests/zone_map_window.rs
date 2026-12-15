//! The `ZoneMapWindow` class: `CreateOverlayType` (`FUN_140531cb0`).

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

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="300">
    <Control Class="ZoneMapWindow" Name="Map" RAnchorOffset="200" BAnchorOffset="200"/>
    <Control Class="ZoneMapWindow" Name="Other" RAnchorOffset="200" BAnchorOffset="200"/>
  </Form>
</Forms>"#;

#[test]
fn overlay_types_count_up_from_five_per_map() {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(tree, res, Rc::new(files));
    rt.exec(
        "Test",
        "t.lua",
        br#"
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, {})
        "#,
    )
    .unwrap();
    let r = rt
        .eval(
            "t",
            "local m, o = W:FindChild('Map'), W:FindChild('Other') \
             return m:CreateOverlayType(), m:CreateOverlayType(), o:CreateOverlayType(), W:CreateOverlayType()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(6), Integer(7), Integer(6), Integer(5)])");
}
