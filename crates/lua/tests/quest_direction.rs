//! The quest direction manager (`quest_direction.rs`): routes, goals, the excluded zone and the zone-exit fallback.

use std::collections::HashMap;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::path_episode::{PathData, WorldLocation};
use openstar_lua::quest_direction::{Direction, QuestDirectionEntryRow, QuestDirectionRow, QuestDirectionTables};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{UnitState, Units};

const PLAYER: u32 = 1;
const WORLD: u32 = 7;

fn entry(location: u32, zone: u32, faction: u32) -> QuestDirectionEntryRow {
    QuestDirectionEntryRow { location, inactive_location: location + 10, zone, flags: 0, faction }
}

/// Zones 10 (exit 900) above 11 and 12, and 20 on its own. Locations in world 7: 901 at the origin, 902 100 m
/// east (radius 10), 903 100 m north, the exit 900 50 m east (radius 20). Entries 1 (901, zone 11), 2 (902,
/// zone 12), 3 (903, no zone) and 4 (Dominion only).
fn units() -> Units {
    let zone = |parent, exit| ZoneRow { parent, exit, ..ZoneRow::default() };
    let zones = HashMap::from([(10, zone(0, 900)), (11, zone(10, 0)), (12, zone(10, 0)), (20, zone(0, 0))]);
    let loc = |x: f32, z: f32, radius: f32| WorldLocation { radius, position: [x, 0.0, z], world: WORLD, phases: 1, ..Default::default() };
    let mut d = PathData::default();
    d.world_locations.extend([
        (901, loc(0.0, 0.0, 5.0)),
        (911, loc(0.0, 1.0, 5.0)),
        (902, loc(100.0, 0.0, 10.0)),
        (903, loc(0.0, 100.0, 1.0)),
        (913, loc(0.0, 101.0, 1.0)),
        (900, loc(50.0, 0.0, 20.0)),
    ]);
    let mut t = QuestDirectionTables::default();
    t.entries.extend([(1, entry(901, 11, 0)), (2, entry(902, 12, 0)), (3, entry(903, 0, 0)), (4, entry(904, 11, 2))]);
    let route = |entries: Vec<u32>, flags, excluded_zone| QuestDirectionRow { flags, entries, excluded_zone };
    // 1 a route, 2 goals, 3 a route excluded under zone 10, 4 only the Dominion entry; 5's list stops at the
    // missing entry 8.
    let five = t.entry_list([1, 8, 2]);
    t.directions.extend([
        (1, route(vec![1, 2, 3], 0, 0)),
        (2, route(vec![1, 2, 3], 1, 0)),
        (3, route(vec![1, 2, 3], 0, 10)),
        (4, route(vec![4], 0, 0)),
        (5, route(five, 0, 0)),
    ]);
    let units = Units::new(Formulas::from_rows([])).with_world_zones(zones).with_path_data(d).with_quest_directions(t);
    units.insert(PLAYER, UnitState { kind: 20, initial_faction: 167, ..Default::default() });
    units.set_player(Some(PLAYER));
    units
}

fn at(units: &Units, zone: u32, x: f32, z: f32) {
    units.set_player_zone(zone);
    units.set_player_position([x, 0.0, z]);
}

fn resolve(units: &Units, id: u32, progress: u32, inactive: bool, candidates: &[u32]) -> Direction {
    units.resolve_quest_direction(id, WORLD, progress, inactive, candidates, true)
}

fn to(location: u32) -> Direction {
    Direction { location, exit: false }
}

#[test]
fn a_route_points_at_the_leg_the_player_is_on() {
    let u = units();
    at(&u, 11, 0.0, 0.0);
    assert_eq!(resolve(&u, 1, 0, false, &[]), to(901));
    assert_eq!(resolve(&u, 1, 0, true, &[]), to(911));
    // In zone 12 the first leg does not hold the player, the second does.
    at(&u, 12, 0.0, 0.0);
    assert_eq!(resolve(&u, 1, 0, false, &[]), to(902));
    // Elsewhere but inside the second leg's location, the first leg still leads there.
    at(&u, 20, 100.0, 0.0);
    assert_eq!(resolve(&u, 1, 0, false, &[]), to(901));
    // Far off, the last leg has no zone and zone 20 has no exit: its location.
    at(&u, 20, -500.0, 0.0);
    assert_eq!(resolve(&u, 1, 0, false, &[]), to(903));
    // The entry list stops at the first missing entry: only entry 1 is left, which zone 12 does not hold.
    at(&u, 11, 0.0, 0.0);
    assert_eq!(resolve(&u, 5, 0, false, &[]), to(901));
    at(&u, 12, 0.0, 0.0);
    assert_eq!(resolve(&u, 5, 0, false, &[]), Direction { location: 900, exit: true });
}

#[test]
fn goals_skip_the_done_ones_and_prefer_the_player_s_zone() {
    let u = units();
    at(&u, 11, 0.0, 0.0);
    assert_eq!(resolve(&u, 2, 0, false, &[]), to(901));
    // Entry 0 done: no zoned goal left in zone 11, so the unzoned one.
    assert_eq!(resolve(&u, 2, 0b1, false, &[]), to(903));
    assert_eq!(resolve(&u, 2, 0b1, true, &[]), to(913));
}

#[test]
fn an_excluded_zone_and_the_fallback_use_the_candidates_and_exits() {
    let u = units();
    // Under the excluded zone 10: the nearest candidate.
    at(&u, 11, 0.0, 0.0);
    assert_eq!(resolve(&u, 3, 0, false, &[903, 902]), to(902));
    assert_eq!(u.resolve_quest_direction(3, WORLD, 0, false, &[903, 902], false), to(902));
    // Only a Dominion entry for an Exile player: the fallback finds zone 10's exit, which the player is outside.
    assert_eq!(resolve(&u, 4, 0, false, &[903]), Direction { location: 900, exit: true });
    // Inside the exit's radius: the nearest candidate, else the exit after all.
    at(&u, 11, 45.0, 0.0);
    assert_eq!(resolve(&u, 4, 0, false, &[903]), Direction { location: 903, exit: true });
    assert_eq!(resolve(&u, 0, 0, false, &[]), Direction { location: 900, exit: true });
    // Without the fallback, nothing; an id the table lacks gives nothing either.
    assert_eq!(u.resolve_quest_direction(4, WORLD, 0, false, &[903], false), Direction::default());
    assert_eq!(resolve(&u, 99, 0, false, &[903]), Direction::default());
}
