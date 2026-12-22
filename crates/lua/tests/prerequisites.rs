//! The prerequisite checker's conditions (`FUN_1404a2100`) the level-up unlocks need: class, active path, the grants of
//! an asked level, committed AMPs and Primal Matrix ranks.

use std::collections::HashMap;

use openstar_lua::openstar_rules::formula::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AmpList, AnyMessage, PathInitialization, PrimalMatrixStateUpdate};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow, AMP_POWER_LEVEL_FORMULA};
use openstar_lua::primal_matrix::{MatrixNodeRow, PrimalMatrixTables};
use openstar_lua::{UnitState, Units};

const PLAYER: u32 = 1;
const OTHER: u32 = 2;
const EQUAL: u32 = 1;
const NOT_EQUAL: u32 = 2;
const AT_LEAST: u32 = 4;

/// A Warrior (class 1) player and an Engineer (class 2) beside it.
fn world(formulas: Formulas) -> Units {
    let node = MatrixNodeRow { id: 18, ..Default::default() };
    let units = Units::new(formulas)
        .with_level_ability_points(HashMap::from([(4, 0), (10, 1)]))
        .with_primal_matrix(PrimalMatrixTables::new(vec![node], HashMap::new()));
    units.insert(PLAYER, UnitState { class_id: 1, level: 3, ..UnitState::default() });
    units.insert(OTHER, UnitState { class_id: 2, level: 3, ..UnitState::default() });
    units.set_player(Some(PLAYER));
    units
}

/// Checks a one-condition prerequisite on `unit`, asked about `level`.
fn check(units: Units, unit: u32, level: Option<u32>, kind: u32, comparison: u32, object: u32, value: u32) -> (Units, Option<bool>) {
    let mut row = PrerequisiteRow::default();
    row.entries[0] = PrerequisiteEntry { kind, comparison, object, value };
    let units = units.with_prerequisites(HashMap::from([(9, row)]));
    let got = match level {
        Some(level) => units.check_prerequisite_at(unit, level, 9),
        None => units.check_prerequisite(unit, 9),
    };
    (units, got)
}

fn empty() -> Units {
    world(Formulas::from_rows([]))
}

#[test]
fn class_is_the_units_or_without_one_the_players() {
    let (u, got) = check(empty(), OTHER, None, 3, EQUAL, 0, 2);
    assert_eq!(got, Some(true));
    let (u, got) = check(u, OTHER, None, 3, NOT_EQUAL, 0, 2);
    assert_eq!(got, Some(false));
    // No such unit: the player's class.
    let (u, got) = check(u, 99, None, 3, EQUAL, 0, 1);
    assert_eq!(got, Some(true));
    // Only == and != are known.
    let (_, got) = check(u, OTHER, None, 3, AT_LEAST, 0, 1);
    assert_eq!(got, Some(false));
}

#[test]
fn combat_is_the_units() {
    let u = empty();
    u.update(OTHER, |u| u.in_combat = true);
    let cases = [(PLAYER, EQUAL, false), (PLAYER, NOT_EQUAL, true), (OTHER, EQUAL, true), (OTHER, NOT_EQUAL, false), (99, NOT_EQUAL, false)];
    cases.into_iter().fold(u, |u, (unit, comparison, want)| {
        let (u, got) = check(u, unit, None, 28, comparison, 0, 0);
        assert_eq!(got, Some(want), "unit {unit}, comparison {comparison}");
        u
    });
}

#[test]
fn path_is_the_active_one() {
    let (u, got) = check(empty(), PLAYER, None, 52, EQUAL, 0, 0);
    assert_eq!(got, Some(false), "no path manager yet");
    u.apply(&AnyMessage::PathInitialization(PathInitialization { active_path: 2, unlocked_paths: 4, ..Default::default() }));
    let (u, got) = check(u, PLAYER, None, 52, EQUAL, 0, 2);
    assert_eq!(got, Some(true));
    let (_, got) = check(u, PLAYER, None, 52, NOT_EQUAL, 0, 2);
    assert_eq!(got, Some(false));
}

#[test]
fn an_asked_level_grants_an_ability_point() {
    let mut u = empty();
    for (level, comparison, want) in
        [(4, EQUAL, false), (10, EQUAL, true), (4, NOT_EQUAL, true), (10, NOT_EQUAL, false), (99, NOT_EQUAL, false)]
    {
        let (next, got) = check(u, PLAYER, Some(level), 224, comparison, 0, 0);
        assert_eq!(got, Some(want), "level {level}, comparison {comparison}");
        u = next;
    }
    // A caller that sets no level cannot be answered.
    assert_eq!(check(u, PLAYER, None, 224, EQUAL, 0, 0).1, None);
}

#[test]
fn an_asked_level_grants_amp_power_from_the_formulas_level() {
    let mut u = world(Formulas::from_rows([(AMP_POWER_LEVEL_FORMULA, FormulaRow { ints: [10, 7, 0, 0, 0], floats: [0.0; 5] })]));
    for (level, comparison, want) in [(9, EQUAL, false), (10, EQUAL, true), (9, NOT_EQUAL, true), (10, NOT_EQUAL, false)] {
        let (next, got) = check(u, PLAYER, Some(level), 225, comparison, 0, 0);
        assert_eq!(got, Some(want), "level {level}, comparison {comparison}");
        u = next;
    }
    assert_eq!(check(u, PLAYER, None, 225, EQUAL, 0, 0).1, None);
    // Without the row the level is 6.
    let (u, got) = check(empty(), PLAYER, Some(6), 225, EQUAL, 0, 0);
    assert_eq!(got, Some(true));
    assert_eq!(check(u, PLAYER, Some(5), 225, EQUAL, 0, 0).1, Some(false));
}

#[test]
fn an_amp_is_the_local_players_in_the_current_spec() {
    let u = empty();
    u.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![40], ..Default::default() }));
    u.apply(&AnyMessage::AmpList(AmpList { spec_index: 1, amp_ids: vec![66], ..Default::default() }));
    let mut u = u;
    for (unit, comparison, amp, want) in [
        (PLAYER, EQUAL, 40, true),
        (PLAYER, EQUAL, 66, false),
        (PLAYER, NOT_EQUAL, 66, true),
        (OTHER, EQUAL, 40, false),
        (OTHER, NOT_EQUAL, 66, false),
    ] {
        let (next, got) = check(u, unit, None, 227, comparison, amp, 59072);
        assert_eq!(got, Some(want), "unit {unit}, AMP {amp}, comparison {comparison}");
        u = next;
    }
}

#[test]
fn a_matrix_node_compares_the_local_players_rank() {
    let (u, got) = check(empty(), PLAYER, None, 292, EQUAL, 18, 1);
    assert_eq!(got, Some(false));
    u.apply(&AnyMessage::PrimalMatrixStateUpdate(PrimalMatrixStateUpdate {
        node_ids: vec![18],
        allocations: vec![2],
        ..Default::default()
    }));
    let (u, got) = check(u, PLAYER, None, 292, AT_LEAST, 18, 1);
    assert_eq!(got, Some(true));
    let (_, got) = check(u, OTHER, None, 292, AT_LEAST, 18, 1);
    assert_eq!(got, Some(false));
}
