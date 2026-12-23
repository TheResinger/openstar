//! The `ZoneMapWindow` class: `CreateOverlayType` (`FUN_140531cb0`), the display mode (`FUN_140531000`,
//! `FUN_140530dd0`, `FUN_140530ec0`, `FUN_140530f60`), `SetZone` (`FUN_14052ea60`), `GetWorldLocAtPoint`
//! (`FUN_140531360`), `GetHexAtPoint` (`FUN_140531050`), `CenterOnPlayer` (`FUN_14052ed40`) and
//! `GetContinentZoneInfo` (`FUN_14052feb0`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{MouseButton, UiFiles, UiResources, WindowTree};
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
        // The continent's other end.
        let east = MapZoneRow { id: 10, continent: 6, name: "East".into(), hex_min: (8, 0), hex_lim: (15, 7), ..Default::default() };
        let child = |id, flags| MapZoneRow { id, continent: 6, parent: 7, flags, ..Default::default() };
        let mut zones = MapZones::new(vec![row, child(8, 2), child(9, 0), east], HashMap::from([(6, 4)]), HashMap::new());
        zones.continent_rows = vec![MapContinentRow {
            id: 6,
            name: "Alizar".into(),
            image: "East".into(),
            image_size: (1000, 500),
            image_offset: (100, 0),
            hex_lim: (15, 7),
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
    // The first frame follows the player, which only the panning modes would show.
    d.frame();
    let mut src = Vec::new();
    for mode in [2, 1] {
        d.rt.eval("t", &format!("M:SetDisplayMode({mode})")).unwrap();
        let (_, _, s) = d.frame().picture.unwrap();
        src.push([s.left, s.top, s.right, s.bottom]);
    }
    assert_eq!(src, [[170.0, 0.0, 370.0, 200.0], [170.0, 0.0, 270.0, 100.0]]);
}

#[test]
fn a_press_or_the_wheel_over_the_continent_enters_the_zone_under_the_mouse() {
    let d = Drawn::new();
    let code = "W:FindChild('Other'):Show(false) Log = {} local o = {} \
        function o:Zone(strContinent, id) Log[#Log + 1] = strContinent .. ' ' .. id end \
        function o:Mode(eMode) Log[#Log + 1] = 'mode ' .. eMode end \
        Apollo.RegisterEventHandler('ZoneMapWindowChange', 'Zone', o) \
        Apollo.RegisterEventHandler('ZoneMapWindowModeChange', 'Mode', o) M:SetDisplayMode(4)";
    d.rt.eval("t", code).unwrap();
    d.frame();
    let at = |x: f32, act: &dyn Fn(&mut WindowTree)| -> String {
        d.tree.borrow_mut().mouse_move(x, 70.0);
        act(&mut d.tree.borrow_mut());
        d.rt.dispatch_ui_events();
        d.frame();
        let code = "local s = table.concat(Log, ', ') .. ' in ' .. M:GetZoneInfo().id Log = {} return s";
        d.rt.lua().load(code).eval().unwrap()
    };
    let press = |t: &mut WindowTree| {
        t.mouse_button(MouseButton::Left, true);
        t.mouse_button(MouseButton::Left, false);
    };
    let turn = |notches: f32| move |t: &mut WindowTree| _ = t.mouse_wheel(notches, 0);
    // The continent's 16 hex columns lie on the pixels 20 to 180 and its 8 rows on 50 to 146; the first zone has
    // the first four of both.
    assert_eq!(at(137.0, &press), "Alizar 10, mode 3 in 10");
    // The wheel does not tell of the zone.
    assert_eq!(at(30.0, &turn(-1.0)), "mode 4 in 10");
    assert_eq!(at(30.0, &turn(1.0)), "mode 3 in 7");
    // A press on the loaded zone only changes the mode; one between the zones does nothing.
    assert_eq!(at(30.0, &turn(-1.0)), "mode 4 in 7");
    assert_eq!(at(80.0, &press), " in 7");
    assert_eq!(at(30.0, &press), "mode 3 in 7");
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
    // Its hexes cover the art from 100 to 900, or the window from 20 to 180: 784 world units over 160 pixels. The player
    // is 80 and 110.9 units from their corner.
    assert_eq!(m.arrow, Some(((20 + 16, 50 + 23), -0.5)));
    assert_eq!(
        eval(&d.rt, "local p = M:GetWorldLocAtPoint(20, 100) return string.format('%.1f', p.x)"),
        r#"MultiValue([String("-32800.0")])"#
    );
}

#[test]
fn the_panning_modes_follow_the_player() {
    let d = Drawn::new();
    d.rt.eval("t", "M:SetDisplayMode(1)").unwrap();
    d.frame();
    let at = || eval(&d.rt, "local p = M:GetWorldLocAtPoint(100, 100) return string.format('%.0f %.0f', p.x, p.z)");
    let first = at();
    let (x, z) = middle((2, 2));
    d.units.set_player_position([x, 0.0, z]);
    // Only as the next frame sees it.
    assert_eq!(at(), first);
    d.frame();
    assert_ne!(at(), first);
    let there = at();
    let arrow = d.frame().arrow.unwrap().0;
    assert!((arrow.0 - 100).abs() <= 1 && (arrow.1 - 100).abs() <= 1, "{arrow:?}");
    // A player who stands still leaves the map where a script puts it.
    d.frame();
    assert_eq!(at(), there);
}

#[test]
fn the_points_and_ghost_mode_follow_their_setters() {
    let d = Drawn::new();
    d.explore(&[5]);
    for (code, shown) in [("M:TogglePOIs(false)", 0), ("M:TogglePOIs(true)", 1), ("M:TogglePOIs()", 0)] {
        d.rt.eval("t", code).unwrap();
        assert_eq!(d.frame().points.len(), shown, "{code}");
    }
    assert_eq!(
        eval(&d.rt, "local a = M:IsShowingGhostWindow() M:SetGhostWindow(true) return a, M:IsShowingGhostWindow()"),
        "MultiValue([Boolean(false), Boolean(true)])"
    );
}

/// The marks a frame draws: where, the sprite, half their side and whether they are at the edge.
fn marks(d: &Drawn) -> Vec<((i32, i32), String, Option<f32>, bool)> {
    let m = d.frame().marks;
    m.into_iter().map(|m| ((m.at.0.round() as i32, m.at.1.round() as i32), m.sprite, m.half, m.turn.is_some())).collect()
}

/// A script's place table for the middle of a hex.
fn place(hex: (i32, i32)) -> String {
    let (x, z) = middle(hex);
    format!("{{x = {x}, y = 0, z = {z}}}")
}

#[test]
fn objects_show_by_type_and_user_data() {
    let d = Drawn::new();
    let (near, far) = (place((1, 1)), place((2, 2)));
    d.rt.eval("t", &format!(
        "T = M:CreateOverlayType() U = M:CreateOverlayType() \
         A = M:AddObject(T, {near}, 'Near', {{strIcon = 'Pin'}}, {{bFixedSizeSmall = true}}, false, 'a') \
         B = M:AddObject(U, {far}, 'Far', {{strIcon = 'Dot'}}, {{bFixedSizeLarge = true, bAboveOverlay = true}}, true, 'b')"
    )).unwrap();
    let only = |d: &Drawn| marks(d).into_iter().map(|m| (m.1, m.2)).collect::<Vec<_>>();
    // It lies on the player, and the second is hidden.
    let first = &marks(&d)[0];
    let arrow = d.frame().arrow.unwrap().0;
    assert!((first.0 .0 - arrow.0).abs() <= 1 && (first.0 .1 - arrow.1).abs() <= 1, "{first:?} {arrow:?}");
    assert_eq!(only(&d), [("Pin".to_owned(), Some(8.0))]);
    d.rt.eval("t", "M:ShowObjectsByType(U)").unwrap();
    assert_eq!(only(&d).len(), 2);
    let at = format!("M:GetObjectsAt({}, {})", first.0 .0, first.0 .1);
    assert_eq!(
        eval(&d.rt, &format!("local t = {at} return #t, t[1].eType == T, t[1].strName, t[1].userData, #M:GetObjectsAt(0, 0)")),
        r#"MultiValue([Integer(1), Boolean(true), String("Near"), String("a"), Integer(0)])"#
    );
    d.rt.eval("t", "M:SetObjectsVisibility({U})").unwrap();
    assert_eq!(only(&d), [("Dot".to_owned(), Some(16.0))]);
    d.rt.eval("t", "M:SetObjectsVisibility({T}, {'b'}, {'a'})").unwrap();
    assert_eq!(only(&d), [("Dot".to_owned(), Some(16.0))]);
    // The same thing under another type stays.
    d.rt.eval("t", "M:RemoveObjectsByUserData(T, 'b') M:RemoveObject(A)").unwrap();
    assert_eq!(only(&d).len(), 1);
    d.rt.eval("t", "M:RemoveObjectsByUserData(U, 'b')").unwrap();
    assert!(only(&d).is_empty());
    // Another zone's objects are not on this map.
    d.rt.eval("t", &format!("M:SetZone(9) M:AddObject(T, {near}, '', {{strIcon = 'Pin'}}) M:SetZone(7)")).unwrap();
    assert!(only(&d).is_empty());
}

#[test]
fn objects_off_the_map_stay_at_its_edge_or_away() {
    let d = Drawn::new();
    let (x, z) = middle((1, 1));
    let add = |options: &str, z: f32| {
        d.rt.eval("t", &format!(
            "M:RemoveAllObjects() M:AddObject(6, {{x = {x}, y = 0, z = {z}}}, '', {{strIcon = 'In', strIconEdge = 'Edge'}}, {options})"
        )).unwrap();
        d.frame().marks
    };
    // The 1708 x 2048 zone is drawn 200 high: 9000 units north is far past its upper edge, almost straight up.
    let m = add("{bFixedSizeLarge = true}", z - 9000.0);
    assert_eq!((m[0].sprite.as_str(), m[0].at.1, m[0].half), ("Edge", 20.0, None));
    assert!(m[0].turn.unwrap().abs() < 0.02, "{m:?}");
    let m = add("{}", z + 9000.0);
    assert_eq!(m[0].at.1, 180.0);
    assert!((m[0].turn.unwrap().abs() - std::f32::consts::PI).abs() < 0.02);
    assert!(add("{bNeverShowOnEdge = true}", z - 9000.0).is_empty());
    assert_eq!(add("{bOnlyShowOnEdge = true}", z - 9000.0).len(), 1);
    assert!(add("{bOnlyShowOnEdge = true}", z).is_empty());
    assert_eq!(add("{}", z)[0].sprite, "In");
}

#[test]
fn units_carry_their_marks_with_them() {
    let d = Drawn::new();
    d.units.insert(5, Default::default());
    let rt_unit = |hex| {
        let (x, z) = middle(hex);
        d.units.set_unit_positions([(5, [x, 0.0, z])].into_iter());
        marks(&d)
    };
    rt_unit((1, 1));
    d.rt.lua().globals().set("V", d.rt.unit(5).unwrap()).unwrap();
    d.rt.eval("t", "M:AddUnit(V, 6, {strIcon = 'Second'}, {}, true) M:AddUnit(V, 6, {strIcon = 'Vendor'}, {}) \
        M:AddUnit(V, 6, {strIcon = 'Bank'}, {})").unwrap();
    // Only the first mark that is not hidden.
    let (a, b) = (rt_unit((1, 1)), rt_unit((2, 2)));
    assert_eq!((a.len(), &*a[0].1), (1, "Vendor"));
    assert!(b[0].0 .0 > a[0].0 .0 && b[0].0 .1 > a[0].0 .1);
    d.rt.eval("t", "M:RemoveUnit(V)").unwrap();
    assert!(rt_unit((1, 1)).is_empty());
}

#[test]
fn regions_mark_their_place_and_light_their_hexes() {
    let d = Drawn::new();
    let at = place((2, 1));
    d.rt.eval("t", &format!(
        "local c = {{r = 1, g = 0, b = 0, a = 1}} \
         T = M:CreateOverlayType(c, {{r = 0, g = 1, b = 0, a = 0.5}}, 'Plain', 'Lit') \
         R = M:AddRegion(T, 0, {{{{x = 0, y = 0}}, {{x = 1, y = 0}}, {{x = 2, y = 1}}}}, 'q', {at}, '3') \
         N = select('#', M:AddRegion(T, 0, {{}}, 'none', {at}))"
    )).unwrap();
    let over = |d: &Drawn| d.frame().picture.unwrap().0.cells.iter().map(|c| c[1]).collect::<Vec<_>>();
    let none = MapPicture::NO_OVERLAY;
    let m = d.frame().marks;
    assert_eq!((m.len(), m[0].sprite.as_str(), m[0].text.as_str(), m[0].half), (1, "Plain", "3", Some(16.0)));
    assert!(over(&d).iter().all(|&c| c == none));
    d.rt.eval("t", "M:HighlightRegionsByUserData('q')").unwrap();
    assert_eq!(marks(&d)[0].1, "Lit");
    // Not the hex outside the zone.
    let lit = over(&d);
    assert_eq!((lit[0], lit[1], lit[6], lit.iter().filter(|&&c| c == 6).count()), (none, 6, 6, 2));
    let picture = d.frame().picture.unwrap().0;
    assert_eq!((picture.overlay.len(), picture.overlay[6].edge.r, picture.overlay[6].fill.a), (7, 1.0, 0.5));
    let (px, py) = marks(&d)[0].0;
    assert_eq!(
        eval(&d.rt, &format!("local t = M:GetRegionsAt({px}, {py}) return #t, t[1].userData, #M:GetRegionsAt({px}, 199)")),
        r#"MultiValue([Integer(1), String("q"), Integer(0)])"#
    );
    d.rt.eval("t", "M:HideRegionsByType(T)").unwrap();
    assert!(marks(&d).is_empty() && over(&d).iter().all(|&c| c == none));
    d.rt.eval("t", "M:ShowRegionsByType(T) M:SetOverlayTypeInfo(T, nil, nil, 'New', 'New')").unwrap();
    assert_eq!(marks(&d)[0].1, "New");
    d.rt.eval("t", "M:RemoveRegionByUserData(T, 'q')").unwrap();
    assert!(marks(&d).is_empty());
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
