//! The `ZoneMapWindow` class: `CreateOverlayType` (`FUN_140531cb0`), the display mode (`FUN_140531000`,
//! `FUN_140530dd0`, `FUN_140530ec0`, `FUN_140530f60`), `SetZone` (`FUN_14052ea60`), `GetWorldLocAtPoint`
//! (`FUN_140531360`), `GetHexAtPoint` (`FUN_140531050`), `CenterOnPlayer` (`FUN_14052ed40`) and
//! `GetContinentZoneInfo` (`FUN_14052feb0`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::map_zone::{hex_corner, MapContinentRow, MapZonePoi, MapZoneRow, MapZones};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::zone_map::{MapPicture, ZoneMapData};
use openstar_lua::openstar_wire::{AnyMessage, MapZoneExploreBitmap};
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
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="300">
    <Control Class="ZoneMapWindow" Name="Map" RAnchorOffset="200" BAnchorOffset="200"/>
    <Control Class="ZoneMapWindow" Name="Other" RAnchorOffset="200" BAnchorOffset="200"/>
  </Form>
</Forms>"#;

fn runtime() -> LuaRuntime {
    runtime_at([0.0; 3])
}

/// A runtime whose player stands at `pos`.
fn runtime_at(pos: [f32; 3]) -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    let zone = |id: u32, continent: u32, parent: u32, name: &str| MapZoneRow {
        id,
        continent,
        parent,
        name: name.to_owned(),
        hex_min: (0, 0),
        hex_lim: (9, 9),
        ..Default::default()
    };
    let zones = MapZones::new(
        vec![
            MapZoneRow { id: 12, hex_min: (0, 0), hex_lim: (9, 9), ..Default::default() },
            zone(21, 1, 20, "Child"),
            zone(20, 1, 0, "Top"),
            zone(30, 2, 0, "Hidden"),
            zone(40, 3, 0, "Unlisted"),
        ],
        HashMap::from([(1, 4), (2, 5), (3, 0)]),
        HashMap::new(),
    );
    let units = Units::new(Formulas::from_rows([])).with_map_zones(zones);
    units.set_player_position(pos);
    rt.attach_units(Rc::new(units));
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
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

#[test]
fn overlay_types_count_up_from_five_per_map() {
    let rt = runtime();
    let r = rt
        .eval(
            "t",
            "local m, o = W:FindChild('Map'), W:FindChild('Other') \
             return m:CreateOverlayType(), m:CreateOverlayType(), o:CreateOverlayType(), W:CreateOverlayType()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(6), Integer(7), Integer(6), Integer(5)])");
}

#[test]
fn the_display_mode_starts_scaled_and_stays_within_its_limits() {
    let rt = runtime();
    assert_eq!(eval(&rt, "return W:FindChild('Map'):GetDisplayMode(), W:GetDisplayMode()"),
        "MultiValue([Integer(3), Integer(3)])");
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') local r = {} \
            m:SetDisplayMode(9) r[1] = m:GetDisplayMode() \
            m:SetDisplayMode(0) r[2] = m:GetDisplayMode() \
            m:SetMinDisplayMode(2) m:SetMaxDisplayMode(4) r[3] = m:GetDisplayMode() \
            m:SetDisplayMode('1') r[4] = m:GetDisplayMode() \
            m:SetDisplayMode(5) r[5] = m:GetDisplayMode() \
            return table.concat(r, ' ')"),
        r#"MultiValue([String("5 1 1 2 4")])"#
    );
}

#[test]
fn world_loc_is_the_world_corner_until_a_zone_loads() {
    let rt = runtime();
    assert_eq!(
        eval(&rt, "local p = W:FindChild('Map'):GetWorldLocAtPoint(10, 20) return p.x, p.y, p.z, W:GetWorldLocAtPoint(1, 1)"),
        "MultiValue([Integer(-32768), Integer(0), Integer(-32768), Nil])"
    );
    // An unknown zone loads nothing.
    assert_eq!(eval(&rt, "local m = W:FindChild('Map') m:SetZone(99) return m:GetWorldLocAtPoint(0, 0).x"),
        "MultiValue([Integer(-32768)])");
}

#[test]
fn world_loc_projects_through_a_loaded_zone_in_the_scaled_mode() {
    let rt = runtime();
    // Zone 12 covers hexes (0, 0) - (9, 9): 496 x 581.97 world units from (-32800, -32795.71), so the map is
    // 1745 x 2048 pixels, letterboxed in the 200 x 200 window from 14 on, at 581.97 / 2048 * 10.24 = 2.9098 world
    // units per pixel: (100, 100) is 86 and 100 pixels in.
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) local p = m:GetWorldLocAtPoint(100, 100) \
            return string.format('%.2f %d %.2f', p.x, p.y, p.z)"),
        r#"MultiValue([String("-32549.75 0 -32504.73")])"#
    );

    // (60, 60) is at (-32666.15, -32621.12): in hex (2, 3), whose corner is (-32704, -32629.43).
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') local h = m:GetHexAtPoint(60, 60) return h.x, h.y, W:GetHexAtPoint(1, 1)"),
        "MultiValue([Integer(2), Integer(3), Nil])"
    );

    // The Continent and World modes have no projection yet, and answer the world's corner.
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetDisplayMode(4) local x = m:GetWorldLocAtPoint(9, 9).x \
            m:SetDisplayMode(5) return x, m:GetWorldLocAtPoint(9, 9).z"),
        "MultiValue([Integer(-32768), Integer(-32768)])"
    );
}

#[test]
fn the_panning_modes_project_from_the_pan() {
    // The 1745 x 2048 map does not fit the 200 x 200 client, so the drawn rect is the client; a pixel is
    // 581.97 / 2048 = 0.2842 world units in Panning and half that in SuperPanning. The pan starts at 0.
    let rt = runtime();
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) m:SetDisplayMode(2) local p = m:GetWorldLocAtPoint(100, 100) \
            m:SetDisplayMode(1) local q = m:GetWorldLocAtPoint(100, 100) \
            return string.format('%.2f %.2f %.2f %.2f', p.x, p.z, q.x, q.z)"),
        r#"MultiValue([String("-32771.58 -32767.29 -32785.79 -32781.50")])"#
    );
}

#[test]
fn center_on_player_pans_the_player_to_the_middle() {
    // The zone's minimum hex corner is (-32800, -32795.71); the player stands 300 and 400 units in, and lands
    // within the pixel the client rounds to.
    let rt = runtime_at([-32500.0, 0.0, -32395.71]);
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) m:SetDisplayMode(2) m:CenterOnPlayer() \
            local p = m:GetWorldLocAtPoint(100, 100) \
            m:SetDisplayMode(3) m:CenterOnPlayer() local s = m:GetWorldLocAtPoint(100, 100) \
            return string.format('%.1f %.1f %.2f', p.x, p.z, s.x)"),
        r#"MultiValue([String("-32499.9 -32395.6 -32549.75")])"#
    );
    // At the zone's corner the pan would be negative, and is held at 0.
    let rt = runtime_at([-32800.0, 0.0, -32795.71]);
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) m:SetDisplayMode(2) m:CenterOnPlayer() \
            local p = m:GetWorldLocAtPoint(100, 100) return string.format('%.2f %.2f', p.x, p.z)"),
        r#"MultiValue([String("-32771.58 -32767.29")])"#
    );
}

#[test]
fn continent_zone_info_lists_a_listed_continents_zones() {
    let rt = runtime();
    let r = eval(
        &rt,
        "local m = W:FindChild('Map') \
         local t = m:GetContinentZoneInfo(1) \
         local s = #t \
         for _, z in ipairs(t) do s = s .. ' ' .. z.id .. ':' .. z.strName .. ':' .. z.parentZoneId .. ':' .. z.continentId end \
         return s, #m:GetContinentZoneInfo(2), #m:GetContinentZoneInfo(3), #m:GetContinentZoneInfo(9), \
           #m:GetContinentZoneInfo(), select('#', W:GetContinentZoneInfo(1))",
    );
    assert_eq!(
        r,
        "MultiValue([String(\"2 20:Top:0:1 21:Child:20:1\"), Integer(0), Integer(0), Integer(0), Integer(0), Integer(0)])"
    );
}

/// A runtime over one 4 x 4 hex zone of a continent with a map, whose hex (0, 0) lies outside it, with a point of
/// interest in the middle of each of its hexes (1, 1) and (3, 3). The player stands on hex (1, 1) of its world.
struct Drawn {
    rt: LuaRuntime,
    units: Rc<Units>,
    tree: Rc<RefCell<WindowTree>>,
}

fn middle((x, y): (i32, i32)) -> (f32, f32) {
    let (west, north) = hex_corner(x, y);
    (west + 32.0, north + 27.712_812)
}

impl Drawn {
    fn new() -> Self {
        let point = |hex, name: &str| MapZonePoi { position: middle(hex), name: name.into(), sprite: "Icon".into() };
        let row = MapZoneRow {
            id: 7,
            continent: 6,
            name: "Wilds".into(),
            folder: "Wilds".into(),
            hex_min: (0, 0),
            hex_lim: (3, 3),
            worlds: [426].into_iter().collect(),
            hexes: HashMap::from([((0, 0), 1)]),
            points: vec![point((1, 1), "Near"), point((3, 3), "Far")],
            ..Default::default()
        };
        let child = |id, flags| MapZoneRow { id, continent: 6, parent: 7, flags, ..Default::default() };
        let mut zones = MapZones::new(vec![row, child(8, 2), child(9, 0)], HashMap::from([(6, 4)]), HashMap::new());
        zones.continent_rows = vec![MapContinentRow {
            id: 6,
            name: "Alizar".into(),
            image: "East".into(),
            image_size: (1000, 500),
            flags: 4,
            ..Default::default()
        }];
        let units = Rc::new(Units::new(Formulas::from_rows([])).with_map_zones(zones));
        let (x, z) = middle((1, 1));
        units.set_player_position([x, 0.0, z]);
        units.set_player_yaw(0.5);
        units.set_player(Some(1));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        let info = Rc::new(GameInfo::default());
        info.world_id.set(426);
        rt.register(GameLib::new(info)).unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
        rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(files));
        rt.exec("Test", "t.lua", br#"
            W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})
            M = W:FindChild("Map")
            M:SetZone(7)
        "#).unwrap();
        Self { rt, units, tree }
    }

    /// What the map draws after a frame.
    fn frame(&self) -> ZoneMapData {
        self.rt.update(0.01);
        let t = self.tree.borrow();
        let id = t.shown_zone_maps().into_iter().find(|&id| t.get(id).is_some_and(|w| w.name == "Map")).unwrap();
        t.get(id).unwrap().zone_map.clone().unwrap()
    }

    /// Explores the zone's hexes with these numbers, counted along the rows.
    fn explore(&self, hexes: &[usize]) {
        let mut bits = vec![0; 2];
        for h in hexes {
            bits[h / 8] |= 1 << (h % 8);
        }
        let m = MapZoneExploreBitmap { map_zone_id: 7, explored_hex_bitmap: bits };
        self.units.apply(&AnyMessage::MapZoneExploreBitmap(m));
    }
}

#[test]
fn the_picture_holds_the_art_and_each_hexs_state() {
    let d = Drawn::new();
    let states = |p: &MapPicture| p.cells.iter().map(|c| c[0]).collect::<Vec<_>>();
    let (first, dst, src) = d.frame().picture.unwrap();
    assert_eq!(&*first.art, "UI/Maps/Wilds/UI_CRB_Revealed.tex");
    assert_eq!(first.bounds, [0, 0, 4, 4]);
    assert_eq!(states(&first), [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
    // 208 x 249.42 world units: 1708 x 2048 map pixels, the width's margin split evenly.
    assert_eq!([src.left, src.top, src.right, src.bottom], [170.0, 0.0, 1878.0, 2048.0]);
    assert_eq!((dst.top, dst.bottom), (0.0, 200.0));
    // The art's corner lies the margin west of the zone's.
    let (west, north) = hex_corner(0, 0);
    assert!((first.origin[0] - (west - 170.0 * first.scale)).abs() < 0.01 && first.origin[1] == north);
    // The same picture stays until the server sends the explored hexes.
    assert!(std::sync::Arc::ptr_eq(&first, &d.frame().picture.unwrap().0));
    d.explore(&[5]);
    assert_eq!(states(&d.frame().picture.unwrap().0), [0, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
}

#[test]
fn the_panning_modes_draw_the_part_from_the_pan_on() {
    let d = Drawn::new();
    let mut src = Vec::new();
    for mode in [2, 1] {
        d.rt.eval("t", &format!("M:SetDisplayMode({mode})")).unwrap();
        let (_, _, s) = d.frame().picture.unwrap();
        src.push([s.left, s.top, s.right, s.bottom]);
    }
    assert_eq!(src, [[170.0, 0.0, 370.0, 200.0], [170.0, 0.0, 270.0, 100.0]]);
}

#[test]
fn points_of_interest_show_on_explored_hexes() {
    let d = Drawn::new();
    assert!(d.frame().points.is_empty());
    d.explore(&[5]);
    let points = d.frame().points;
    assert_eq!(points.iter().map(|p| (&*p.sprite, &*p.label)).collect::<Vec<_>>(), [("Icon", "Near")]);
    // The player stands on the same place.
    assert_eq!(d.frame().arrow, Some((points[0].at, -0.5)));
}

#[test]
fn the_player_shows_on_zones_without_a_parent_and_on_the_one_they_are_in() {
    let d = Drawn::new();
    d.rt.exec("Test", "e.lua", br#"
        E = {}
        Apollo.RegisterEventHandler("ZoneMapPlayerIndicatorUpdated", "On", {On = function(_, b) E[#E + 1] = tostring(b) end})
    "#).unwrap();
    let on = "return M:IsShowPlayerOn(), table.concat(E, ' ')";
    // Wherever the player stands.
    d.units.set_player_position([0.0; 3]);
    assert!(d.frame().arrow.is_some());
    assert_eq!(eval(&d.rt, on), r#"MultiValue([Boolean(true), String("")])"#);
    d.rt.eval("t", "M:SetZone(9)").unwrap();
    assert_eq!(eval(&d.rt, on), r#"MultiValue([Boolean(false), String("false")])"#);
    assert_eq!(d.frame().arrow, None);
    d.rt.eval("t", "M:SetZone(7) M:SetDisplayMode(2)").unwrap();
    assert_eq!(eval(&d.rt, on), r#"MultiValue([Boolean(true), String("false true")])"#);
    // Not without a player.
    d.units.set_player(None);
    d.rt.eval("t", "M:SetDisplayMode(3)").unwrap();
    assert_eq!(eval(&d.rt, on), r#"MultiValue([Boolean(false), String("false true false")])"#);
}

#[test]
fn the_continent_mode_draws_the_continents_art() {
    let d = Drawn::new();
    d.rt.eval("t", "M:SetDisplayMode(4)").unwrap();
    let m = d.frame();
    assert!(m.picture.is_none());
    let (art, dst, src) = m.continent.unwrap();
    assert_eq!(&*art, "UI/Maps/East/UI_CRB_Revealed_0.tex");
    // Twice as wide as high, letterboxed in the 200 x 200 window.
    assert_eq!([dst.left, dst.top, dst.right, dst.bottom], [0.0, 50.0, 200.0, 150.0]);
    assert_eq!((src.width(), src.height()), (1000.0, 500.0));
}

#[test]
fn the_map_answers_what_its_zones_are() {
    let d = Drawn::new();
    assert_eq!(
        eval(&d.rt, "local z, c, s = M:GetZoneInfo(), M:GetContinentInfo(6), M:GetAllSubZoneInfo(7) \
            return z.strName, c.strName, c.bCanDisplay, next(M:GetContinentInfo(5)), #s, s[1].id, M:CanZoomZone()"),
        "MultiValue([String(\"Wilds\"), String(\"Alizar\"), Boolean(true), Nil, Integer(1), Integer(9), Boolean(true)])"
    );
    // A negative id is the loaded zone's; an unknown zone, and the subzones of one that is a subzone, give nothing.
    assert_eq!(
        eval(&d.rt, "return M:GetZoneInfo(-1).id, select('#', M:GetZoneInfo(99)), select('#', M:GetAllSubZoneInfo(9)), \
            select('#', M:GetAllSubZoneInfo(99)), W:FindChild('Other'):CanZoomZone()"),
        "MultiValue([Integer(7), Integer(0), Integer(0), Integer(0), Boolean(false)])"
    );
}

#[test]
fn the_script_sets_how_labels_and_the_arrow_look() {
    let d = Drawn::new();
    d.rt.eval("t", "M:ShowLabels(true) M:SetLabelTextColor({r = 1, g = 0.5, b = 0, a = 1}) M:SetPlayerArrowSprite('Arrow')")
        .unwrap();
    let m = d.frame();
    assert!(m.show_labels);
    assert_eq!((m.label_color.r, m.label_color.g, m.label_color.b), (1.0, 0.5, 0.0));
    assert_eq!(m.arrow_sprite, "Arrow");
}
