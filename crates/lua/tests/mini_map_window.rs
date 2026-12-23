//! The `MiniMapWindow` class: the zoom level (`FUN_1406c2020`, `FUN_1406c2140`), `SetMapOrientation` (`FUN_1406c24e0`),
//! `ClientPointToWorldLoc` (`FUN_1406c2200`), the objects it shares with the zone map and what it shows each frame.

use std::cell::RefCell;
use std::rc::Rc;

use openstar_lua::mini_map::MapScene;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::mini_map::MiniMapView;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::{LuaRuntime, Units};

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Test/Test.xml").then(|| FORMS.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="300">
    <Control Class="MiniMapWindow" Name="Map" RAnchorOffset="200" BAnchorOffset="200" CircularItems="1" ItemRadius="0.5"/>
  </Form>
</Forms>"#;

struct Stage {
    rt: LuaRuntime,
    tree: Rc<RefCell<WindowTree>>,
    units: Rc<Units>,
}

impl Stage {
    /// A runtime whose player, if there is one, stands at (1000, 50, -2000).
    fn new(player: bool) -> Stage {
        let mut rt = LuaRuntime::new().unwrap();
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        units.set_player_position([1000.0, 50.0, -2000.0]);
        units.set_player(player.then_some(7));
        rt.attach_units(Rc::clone(&units));
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
        rt.exec(
            "Test",
            "t.lua",
            br#"
            local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
            W = Apollo.LoadForm(xml, "Main", nil, {})
            M = W:FindChild("Map")
            "#,
        )
        .unwrap();
        Stage { rt, tree, units }
    }

    fn eval(&self, code: &str) -> String {
        format!("{:?}", self.rt.eval("t", code).unwrap())
    }

    /// What the map shows in the next frame.
    fn view(&self) -> Option<MiniMapView> {
        self.rt.update(0.01);
        let tree = self.tree.borrow();
        let id = tree.shown_mini_maps()[0];
        tree.get(id).unwrap().mini_map.as_ref().unwrap().view.clone()
    }
}

#[test]
fn the_zoom_level_goes_by_quarters_from_minus_one_to_one() {
    let s = Stage::new(true);
    assert_eq!(
        s.eval(
            "local r = { M:GetZoomLevel() } M:ZoomIn() r[2] = M:GetZoomLevel() M:SetZoomLevel(5) r[3] = M:GetZoomLevel() \
             M:ZoomOut() r[4] = M:GetZoomLevel() M:SetZoomLevel(-0.9) M:ZoomIn() r[5] = M:GetZoomLevel() \
             return table.concat(r, ' ')"
        ),
        r#"MultiValue([String("0 -0.25 1 1 -1")])"#
    );
}

#[test]
fn the_map_shows_nothing_without_a_player() {
    let s = Stage::new(false);
    assert_eq!(s.view(), None);
    assert_eq!(s.eval("return M:ClientPointToWorldLoc(1, 1), M:GetObjectsAtPoint(1, 1)"), "MultiValue([Nil, Nil])");
}

#[test]
fn the_map_follows_the_player_the_zoom_and_the_way_up() {
    let s = Stage::new(true);
    s.units.set_player_yaw(0.5);
    s.units.set_map_scene(MapScene { stem: Some("Map/E/E".into()), camera_yaw: 1.5, tint: [0.5; 3] });
    let v = s.view().unwrap();
    assert_eq!((v.layout.size, v.layout.player), ((200.0, 200.0), (1000.0, -2000.0)));
    assert_eq!((v.layout.scale, v.layout.turn, v.layout.circle), (1.0, 0.0, Some(0.5)));
    assert_eq!((v.facing, v.camera, v.tint, v.stem.as_deref()), (0.5, 1.5, [0.5; 3], Some("Map/E/E")));
    for (mode, turn) in [(1, 0.5), (2, 1.5), (0, 0.0)] {
        s.eval(&format!("M:SetMapOrientation({mode}) M:SetMapOrientation() M:SetZoomLevel(1)"));
        let v = s.view().unwrap();
        assert_eq!((v.layout.turn, v.layout.scale), (turn, 2.0));
    }
}

#[test]
fn a_point_of_the_map_is_a_place_at_the_players_height() {
    let s = Stage::new(true);
    assert_eq!(
        s.eval("M:SetZoomLevel(1) local p = M:ClientPointToWorldLoc(110, 90) return p.x, p.y, p.z, W:ClientPointToWorldLoc(1, 1)"),
        "MultiValue([Integer(1020), Integer(50), Integer(-2020), Nil])"
    );
}

#[test]
fn objects_lie_where_they_are_or_on_the_edge() {
    let s = Stage::new(true);
    assert_eq!(
        s.eval(
            "T = M:CreateOverlayType() \
             local info = { strIcon = 'Icon', strIconEdge = 'Edge', strIconAbove = 'Up', strIconBelow = 'Down' } \
             local function at(x, y, z) return { x = 1000 + x, y = y, z = -2000 + z } end \
             A = M:AddObject(T, at(10, 50, -20), 'Near', info, {}, false, 'data') \
             M:AddObject(T, at(10, 61, 0), 'High', info) \
             M:AddObject(T, at(10, 39, 0), 'Low', info, { bAboveOverlay = true }) \
             M:AddObject(T, at(500, 50, 0), 'Far', info, { bAboveOverlay = true }) \
             M:AddObject(T, at(500, 50, 0), 'Never', info, { bNeverShowOnEdge = true }) \
             M:AddObject(T, at(0, 50, 0), 'Hidden', info, {}, true) \
             return T, W:CreateOverlayType(), W:AddObject(T, at(0, 0, 0), 'Not a map', info)"
        ),
        "MultiValue([Integer(6), Integer(5), Nil])"
    );
    let v = s.view().unwrap();
    let shown = |marks: &[openstar_lua::openstar_ui::zone_map::MapMark]| {
        marks.iter().map(|m| (m.sprite.clone(), m.at, m.turn.is_some())).collect::<Vec<_>>()
    };
    assert_eq!(shown(&v.marks), [("Icon".into(), (110.0, 80.0), false), ("Up".into(), (110.0, 100.0), false)]);
    // Half of the map's half: 50 pixels from the middle.
    assert_eq!(shown(&v.marks_above), [("Down".into(), (110.0, 100.0), false), ("Edge".into(), (150.0, 100.0), true)]);

    s.eval("M:RemoveObject(A) M:HideObjectsByType(T)");
    let v = s.view().unwrap();
    assert!(v.marks.is_empty() && v.marks_above.is_empty());
    s.eval("M:ShowObjectsByType(T)");
    assert_eq!(s.view().unwrap().marks.len(), 2, "with the hidden one, without the removed one");
    s.eval("M:RemoveAllObjects()");
    assert!(s.view().unwrap().marks.is_empty());
}
