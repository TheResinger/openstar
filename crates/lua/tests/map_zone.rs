//! `GameLib.GetCurrentZoneMap`: the hex under a position, the map-zone search and the zone table.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::map_zone::{hex_at, hex_corner, zone_edges, MapZoneRow, MapZones, ZoneCompletionRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::zone::ZoneRow;
use openstar_lua::{EventArg, GameInfo, GameLib, LuaRuntime, UnitState, Units};

const WORLD: u32 = 10;
const PLAYER: u32 = 7;

/// The centre of hex (`x`, `y`).
fn centre(x: i32, y: i32) -> (f32, f32) {
    let (wx, wz) = hex_corner(x, y);
    (wx + 32.0, wz + 55.425_625 * 0.5)
}

#[test]
fn hex_centres_map_back_to_their_hex() {
    for (x, y) in [(760, 482), (761, 482), (100, 7), (1023, 1023), (0, 0)] {
        let (wx, wz) = centre(x, y);
        assert_eq!(hex_at(wx, wz), (x, y), "hex ({x}, {y}) at ({wx}, {wz})");
    }
    // Northern Wilds' first hex (MapZone 1: hexMinX 760, hexMinY 482).
    let (x, z) = hex_corner(760, 482);
    assert_eq!(x, 3680.0);
    assert!((z - (-32768.0 - 27.712_812 + 482.0 * 55.425_625)).abs() < 0.01, "{z}");
    // Odd columns sit half a hex south.
    assert!((hex_corner(761, 482).1 - z - 27.712_812).abs() < 0.01);
}

fn zone(id: u32, parent: u32, world_zone: u32, min: (i32, i32), lim: (i32, i32)) -> MapZoneRow {
    MapZoneRow {
        id,
        name: format!("Zone {id}"),
        continent: 1,
        folder: format!("Folder{id}"),
        hex_min: min,
        hex_lim: lim,
        parent,
        world_zone,
        worlds: vec![WORLD],
        ..MapZoneRow::default()
    }
}

/// Map zone 1 (world zone 100) over hexes 100..=120 x 100..=120 with child 2 (world zone 101, inside 100) over
/// 105..=110; map zone 3 (world zone 300, child of 1 but elsewhere) over 200..=210; map zone 4 on continent 2,
/// which is hidden.
fn units(hex_flags: u32) -> Units {
    let mut child = zone(2, 1, 101, (105, 105), (110, 110));
    child.hexes.insert((106, 106), hex_flags);
    let mut hidden = zone(4, 0, 400, (500, 500), (510, 510));
    hidden.continent = 2;
    let zones = MapZones::new(
        vec![zone(1, 0, 100, (100, 100), (120, 120)), child, zone(3, 1, 300, (200, 200), (210, 210)), hidden],
        HashMap::from([(1, 0), (2, 1)]),
        HashMap::from([(WORLD, 0)]),
    );
    let world_zones = HashMap::from([
        (100, ZoneRow { name: "Big".into(), parent: 0, ..ZoneRow::default() }),
        (101, ZoneRow { name: "Small".into(), parent: 100, ..ZoneRow::default() }),
        (300, ZoneRow { name: "Far".into(), parent: 0, ..ZoneRow::default() }),
        (400, ZoneRow { name: "Hidden".into(), parent: 0, ..ZoneRow::default() }),
    ]);
    Units::new(Formulas::from_rows([])).with_world_zones(world_zones).with_map_zones(zones)
}

fn place(units: &Units, hex: (i32, i32), world_zone: u32) {
    let (x, z) = centre(hex.0, hex.1);
    units.set_player_position([x, 0.0, z]);
    units.set_player_zone(world_zone);
}

fn found(units: &Units, hint: Option<u32>) -> Option<u32> {
    units.current_map_zone(WORLD, hint).map(|z| z.id)
}

#[test]
fn a_child_zone_takes_the_hexes_of_its_world_zone() {
    let u = units(0);
    place(&u, (106, 106), 101);
    assert_eq!(found(&u, None), Some(2));
    // Outside the child's bounds, or not in its world zone: the parent.
    place(&u, (115, 115), 101);
    assert_eq!(found(&u, None), Some(1));
    place(&u, (106, 106), 100);
    assert_eq!(found(&u, None), Some(1));
}

#[test]
fn a_flagged_hex_belongs_to_the_parent() {
    let u = units(1);
    place(&u, (106, 106), 101);
    assert_eq!(found(&u, None), Some(1));
    place(&u, (107, 107), 101);
    assert_eq!(found(&u, None), Some(2));
}

#[test]
fn outside_every_zone_the_world_zone_or_the_nearest_child_wins() {
    let u = units(0);
    // In world zone 300 but on no zone's hexes: map zone 3, whose world zone it is.
    place(&u, (300, 300), 300);
    assert_eq!(found(&u, None), Some(3));
    // In no known world zone: the child with the nearest corner (3's corner (211, 211) is nearer than 2's).
    place(&u, (215, 215), 999);
    assert_eq!(found(&u, None), Some(3));
    place(&u, (104, 104), 999);
    assert_eq!(found(&u, None), Some(1));
}

#[test]
fn a_hint_in_bounds_is_kept() {
    let u = units(0);
    place(&u, (106, 106), 100);
    assert_eq!(found(&u, Some(1)), Some(1));
    // A hint whose bounds miss the player falls back to the search.
    assert_eq!(found(&u, Some(3)), Some(1));
    // A parent hint gives way to the child the player is in.
    place(&u, (106, 106), 101);
    assert_eq!(found(&u, Some(1)), Some(2));
}

#[test]
fn edges_span_the_bounds() {
    let z = zone(1, 0, 100, (100, 100), (120, 120));
    let [west, north, east, south] = zone_edges(&z);
    assert_eq!((west, north), hex_corner(100, 100));
    // The far corner is the last hex's, as the client's map lies (`spec/rules/map-zones.md` §4).
    let (ex, sz) = hex_corner(120, 120);
    assert_eq!((east, south), (ex + 64.0, sz + 55.425_625));
}

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    units.set_player(Some(PLAYER));
    let info = Rc::new(GameInfo::default());
    info.world_id.set(WORLD);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(info)).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_native_returns_the_zone_table() {
    let (rt, units) = runtime(units(0));
    place(&units, (106, 106), 101);
    assert_eq!(
        eval(
            &rt,
            "local t = GameLib.GetCurrentZoneMap() \
             return t.id, t.strName, t.strFolder, t.nWorldId, t.continentId, t.parentZoneId, t.fWest < t.fEast, t.fNorth < t.fSouth"
        ),
        r#"Integer(2) String("Zone 2") String("Folder2") Integer(10) Integer(1) Integer(1) Boolean(true) Boolean(true)"#
    );
    assert_eq!(eval(&rt, "return GameLib.GetCurrentZoneMap(1).id"), "Integer(2)");
    // A zone on a hidden continent, and no player: nothing.
    place(&units, (505, 505), 400);
    assert_eq!(eval(&rt, "return select('#', GameLib.GetCurrentZoneMap())"), "Integer(0)");
    units.set_player(None);
    place(&units, (106, 106), 101);
    assert_eq!(eval(&rt, "return select('#', GameLib.GetCurrentZoneMap())"), "Integer(0)");
}

#[test]
fn tutorial_zones_by_flag() {
    let mut tutorial = zone(5, 0, 500, (0, 0), (1, 1));
    tutorial.flags = 6;
    let mut other = zone(6, 0, 600, (0, 0), (1, 1));
    other.flags = 2;
    let u = Units::new(Formulas::from_rows([]))
        .with_map_zones(MapZones::new(vec![tutorial, other], HashMap::new(), HashMap::new()));
    let (rt, _) = runtime(u);
    assert_eq!(eval(&rt, "return GameLib.IsTutorialZone(5), GameLib.IsTutorialZone(6), GameLib.IsTutorialZone(0)"),
        "Boolean(true) Boolean(false) Boolean(false)");
    // The argument must be a number.
    assert!(rt.eval("t", "return GameLib.IsTutorialZone(nil)").is_err());
}

#[test]
fn zone_completion_lists_the_players_faction_zones_in_table_order() {
    let mut zones = MapZones::new(
        vec![zone(1, 0, 100, (100, 100), (120, 120)), zone(3, 0, 300, (200, 200), (210, 210)), zone(5, 0, 500, (0, 0), (1, 1))],
        HashMap::new(),
        HashMap::new(),
    );
    // Faction enum 0 is both factions', 1 the Exiles', 2 the Dominion's; zone 9 has no MapZone row.
    zones.completion = [(3, 1), (1, 0), (5, 2), (9, 1)]
        .into_iter()
        .map(|(map_zone, faction)| ZoneCompletionRow { map_zone, faction, ..Default::default() })
        .collect();
    let ids = |faction: u32| {
        let units = Units::new(Formulas::from_rows([])).with_map_zones(zones.clone());
        units.insert(PLAYER, UnitState { initial_faction: faction, ..UnitState::default() });
        let (rt, _units) = runtime(units);
        eval(
            &rt,
            "local t = GameLib.GetAllZoneCompletionMapZones() if not t then return 'none' end \
             local r = {} for _, z in ipairs(t) do r[#r+1] = z.nMapZoneId .. ':' .. z.strName .. ':' .. z.nWorldZoneId end \
             return table.concat(r, ',')",
        )
    };
    assert_eq!(ids(167), r#"String("3:Zone 3:300,1:Zone 1:100")"#);
    assert_eq!(ids(166), r#"String("1:Zone 1:100,5:Zone 5:500")"#);
    assert_eq!(ids(0), r#"String("none")"#);
}

#[test]
fn zone_completion_types_name_the_seven_categories() {
    use openstar_lua::map_zone::ZONE_COMPLETION_TYPE_TEXTS;
    let texts = ZONE_COMPLETION_TYPE_TEXTS.iter().enumerate().map(|(i, &id)| (id, format!("Type {i}"))).collect();
    let (rt, _units) = runtime(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    assert_eq!(
        eval(&rt, "local t = GameLib.GetZoneCompletionTypes() return #t, t[1].nTypeEnum, t[1].strTypeName, t[7].nTypeEnum, t[7].strTypeName"),
        r#"Integer(7) Integer(0) String("Type 0") Integer(6) String("Type 6")"#
    );
}

#[test]
fn get_zone_map_finds_the_zone_at_a_position() {
    let (rt, _) = runtime(units(0));
    let (x, z) = centre(106, 106);
    let call = |args: String| eval(&rt, &format!("local t = GameLib.GetZoneMap({args}) return t and t.id or 'none'"));
    assert_eq!(call(format!("{WORLD}, 101, {{x = {x}, y = 0, z = {z}}}")), "Integer(2)");
    assert_eq!(call(format!("'{WORLD}', '101', {{x = '{x}', z = {z}}}")), "Integer(2)");
    assert_eq!(call(format!("{WORLD}, 100, {{x = {x}, z = {z}}}")), "Integer(1)");
    assert_eq!(call(format!("99, 101, {{x = {x}, z = {z}}}")), r#"String("none")"#);
    assert!(rt.eval("t", "return GameLib.GetZoneMap(10, 101)").is_err());
}

#[test]
fn exploration_counts_the_bitmap() {
    use openstar_lua::openstar_wire::{AnyMessage, MapZoneExploreBitmap};
    let (rt, units) = runtime(units(0));
    let percent = |id: u32| eval(&rt, &format!("return GameLib.GetZoneExplorationPercent({id})"));
    let bitmap = |map_zone_id, explored_hex_bitmap| {
        units.apply(&AnyMessage::MapZoneExploreBitmap(MapZoneExploreBitmap { map_zone_id, explored_hex_bitmap }))
    };
    assert_eq!(percent(1), "Integer(0)");
    // Zone 1 is 21 x 21 hexes: 441 bits in 56 bytes; another length is ignored.
    bitmap(1, vec![0xff; 10]);
    assert_eq!(units.zone_explored(1), (0, 0));
    let mut bits = vec![0; 56];
    bits[0] = 0xff;
    bitmap(1, bits);
    assert_eq!(units.zone_explored(1), (8, 441));
    assert_eq!(percent(1), "Integer(1)");
    bitmap(1, vec![0xff; 56]);
    assert_eq!(percent(1), "Integer(100)");
    // A child zone's hexes all count as explored.
    bitmap(3, vec![0; 16]);
    assert_eq!(units.zone_explored(3), (121, 121));
    assert_eq!(percent(99), "Integer(0)");
}

#[test]
fn is_in_location_measures_from_the_player() {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    let mut data = PathData::default();
    let loc = |world| WorldLocation { radius: 10.0, position: [100.0, 0.0, 100.0], world, ..Default::default() };
    data.world_locations = [(1, loc(WORLD)), (2, loc(WORLD + 1))].into();
    let (rt, units) = runtime(units(0).with_path_data(data));
    units.set_player_position([106.0, 6.0, 105.0]);
    let inside = || eval(&rt, "return GameLib.IsInLocation(1), GameLib.IsInLocation('1'), GameLib.IsInLocation(2), \
        GameLib.IsInLocation(3), GameLib.IsInLocation({})");
    assert_eq!(inside(), "Boolean(true) Boolean(true) Boolean(false) Boolean(false) Boolean(false)");
    // 3D distance: 6^2 + 8^2 + 6^2 > 10^2.
    units.set_player_position([106.0, 8.0, 106.0]);
    assert_eq!(inside(), "Boolean(false) Boolean(false) Boolean(false) Boolean(false) Boolean(false)");
}

#[test]
fn entering_the_world_names_the_map_zone_the_player_stands_in() {
    let units = units(0);
    units.change_world(WORLD);
    let events = |units: &Units| {
        units.entered_world();
        units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect::<Vec<_>>()
    };
    place(&units, (102, 102), 100);
    units.drain_ui_events();
    // Without the player's unit there is nowhere to search from.
    assert_eq!(events(&units), [("PlayerEnteredWorld", vec![])]);
    units.insert(PLAYER, UnitState::default());
    units.set_player(Some(PLAYER));
    units.drain_ui_events();
    let zone = ("ZoneCompletionUpdated", vec![EventArg::Int(1)]);
    assert_eq!(events(&units), [zone, ("PlayerEnteredWorld", vec![])]);
    // A world with no map zone: only the entry.
    units.change_world(WORLD + 1);
    units.insert(PLAYER, UnitState::default());
    units.set_player(Some(PLAYER));
    units.drain_ui_events();
    assert_eq!(events(&units), [("PlayerEnteredWorld", vec![])]);
}
