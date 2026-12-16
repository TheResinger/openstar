//! The `ZoneMapWindow` class: `CreateOverlayType` (`FUN_140531cb0`), the display mode (`FUN_140531000`,
//! `FUN_140530dd0`, `FUN_140530ec0`, `FUN_140530f60`), `SetZone` (`FUN_14052ea60`), `GetWorldLocAtPoint`
//! (`FUN_140531360`), `GetHexAtPoint` (`FUN_140531050`), `CenterOnPlayer` (`FUN_14052ed40`) and
//! `GetContinentZoneInfo` (`FUN_14052feb0`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::map_zone::{MapZoneRow, MapZones};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{LuaRuntime, Units};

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
    // Zone 12 covers hexes (0, 0) - (9, 9): 544 x 609.68 world units from (-32800, -32795.71), so the map is
    // 1828 x 2048 pixels, letterboxed in the 200 x 200 window to [10, 190) x [0, 200), at 609.68 / 2048 * 10.24
    // = 3.0484 world units per pixel: (100, 100) is 90 and 100 pixels in.
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) local p = m:GetWorldLocAtPoint(100, 100) \
            return string.format('%.2f %d %.2f', p.x, p.y, p.z)"),
        r#"MultiValue([String("-32525.64 0 -32490.87")])"#
    );

    // (60, 60) is at (-32647.58, -32612.81): in hex (2, 3), whose corner is (-32704, -32629.43).
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') local h = m:GetHexAtPoint(60, 60) return h.x, h.y, W:GetHexAtPoint(1, 1)"),
        "MultiValue([Integer(2), Integer(3), Nil])"
    );

    // The World mode reads a map size the client never sets.
    let err = rt.eval("t", "local m = W:FindChild('Map') m:SetDisplayMode(5) m:GetWorldLocAtPoint(0, 0)").unwrap_err();
    assert!(err.to_string().contains("display mode 5 over a loaded zone is not implemented (client FUN_14052af60)"), "{err}");
}

#[test]
fn the_panning_modes_project_from_the_pan() {
    // The 1828 x 2048 map does not fit the 200 x 200 client, so the drawn rect is the client; a pixel is
    // 609.68 / 2048 = 0.2977 world units in Panning and half that in SuperPanning. The pan starts at 0.
    let rt = runtime();
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) m:SetDisplayMode(2) local p = m:GetWorldLocAtPoint(100, 100) \
            m:SetDisplayMode(1) local q = m:GetWorldLocAtPoint(100, 100) \
            return string.format('%.2f %.2f %.2f %.2f', p.x, p.z, q.x, q.z)"),
        r#"MultiValue([String("-32770.23 -32765.94 -32785.11 -32780.82")])"#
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
        r#"MultiValue([String("-32499.9 -32395.6 -32525.64")])"#
    );
    // At the zone's corner the pan would be negative, and is held at 0.
    let rt = runtime_at([-32800.0, 0.0, -32795.71]);
    assert_eq!(
        eval(&rt, "local m = W:FindChild('Map') m:SetZone(12) m:SetDisplayMode(2) m:CenterOnPlayer() \
            local p = m:GetWorldLocAtPoint(100, 100) return string.format('%.2f %.2f', p.x, p.z)"),
        r#"MultiValue([String("-32770.23 -32765.94")])"#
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
