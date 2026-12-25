//! The prerequisite checker's conditions on what the player has done (`FUN_1404a2100`): quests and their objectives,
//! the spells on a unit, items, events and challenges; and what a creature does by them.

use std::collections::HashMap;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemLocation, ItemRecord, PublicEventJoin, PublicEventObjectiveEntry, PublicEventObjectiveState,
    QuestInit, QuestInitActive, QuestInitCompleted, QuestObjectiveProgress, SpellGo, SpellStart, SpellTargetInfo,
    SpellTargetsRemoved,
};
use openstar_lua::prerequisite::{never_passes, PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::public_event::{PublicEventObjectiveRow, PublicEventTables};
use openstar_lua::quest_log::{QuestData, QuestObjectiveRow, QuestRow};
use openstar_lua::{UnitState, Units};

const PLAYER: u32 = 1;
/// A creature, the third of its checklist.
const SWITCH: u32 = 2;
const CREATURE: u32 = 10;
/// Its quest: slot 0 counts to 5, slot 1 opens after it, slot 2 is a checklist.
const QUEST: u32 = 100;
const DONE_QUEST: u32 = 101;
const SPELL: u32 = 85562;

const EQUAL: u32 = 1;
const NOT_EQUAL: u32 = 2;
const AT_LEAST: u32 = 4;

fn quests() -> QuestData {
    let mut d = QuestData::default();
    d.quests.insert(QUEST, QuestRow { objectives: [900, 901, 902, 0, 0, 0], ..QuestRow::default() });
    d.quests.insert(DONE_QUEST, QuestRow { objectives: [900, 0, 0, 0, 0, 0], ..QuestRow::default() });
    d.objectives.insert(900, QuestObjectiveRow { kind: 2, count: 5, flags: 0x200, ..Default::default() });
    d.objectives.insert(901, QuestObjectiveRow { kind: 2, count: 1, flags: 0x2, ..Default::default() });
    d.objectives.insert(902, QuestObjectiveRow { kind: 10, count: 4, ..Default::default() });
    d
}

fn row(entries: &[PrerequisiteEntry]) -> PrerequisiteRow {
    let mut row = PrerequisiteRow::default();
    row.entries[..entries.len()].copy_from_slice(entries);
    row
}

fn entry(kind: u32, comparison: u32, object: u32, value: u32) -> PrerequisiteEntry {
    PrerequisiteEntry { kind, comparison, object, value }
}

/// The player beside [`SWITCH`], with these prerequisites, and [`DONE_QUEST`] done.
fn world(rows: &[(u32, PrerequisiteRow)], creature: CreatureActivation) -> Units {
    let tables = ActivationTables { creatures: HashMap::from([(CREATURE, creature)]), ..Default::default() };
    let objectives = HashMap::from([(559, PublicEventObjectiveRow { event: 145, kind: 4, ..Default::default() })]);
    let u = Units::new(Formulas::from_rows([]))
        .with_quest_data(quests())
        .with_prerequisites(rows.iter().cloned().collect())
        .with_activation_tables(tables)
        .with_public_event_tables(PublicEventTables { objectives, ..Default::default() });
    u.insert(PLAYER, UnitState { kind: 20, race: 4, sex: 1, ..Default::default() });
    u.insert(SWITCH, UnitState { kind: 10, creature_id: CREATURE, checklist_index: 2, ..Default::default() });
    u.set_player(Some(PLAYER));
    u
}

/// The quest accepted, with these counters and complete objectives.
fn log(u: &Units, counts: &[u32], done: &[u32]) {
    let flags = done.iter().fold(0, |f, slot| f | 1 << (slot + 2));
    let active = QuestInitActive {
        quest_id: QUEST as u16, state: 1, flags, objective_counts: counts.to_vec(), ..Default::default()
    };
    u.apply(&AnyMessage::QuestInit(QuestInit {
        completed: vec![QuestInitCompleted { quest_id: DONE_QUEST as u16, counts_for_period: false }],
        active: vec![active],
        ..Default::default()
    }));
}

/// Checks each condition on the player, about [`SWITCH`].
#[track_caller]
fn expect(set: impl Fn(&Units), cases: &[(PrerequisiteEntry, bool)]) {
    let rows: Vec<_> = cases.iter().enumerate().map(|(i, c)| (i as u32 + 1, row(&[c.0]))).collect();
    let u = world(&rows, CreatureActivation::default());
    set(&u);
    for (i, (e, want)) in cases.iter().enumerate() {
        assert_eq!(u.check_prerequisite_about(PLAYER, SWITCH, i as u32 + 1), Some(*want), "{e:?}");
    }
}

fn cast(u: &Units, casting_id: u32, target: u32, stack_count: u16) {
    u.apply(&AnyMessage::SpellStart(SpellStart {
        casting_id, spell4_id: SPELL, root_spell4_id: SPELL, caster_unit_id: PLAYER, target_unit_id: target,
        ..Default::default()
    }));
    let targets = vec![SpellTargetInfo { unit_id: target, stack_count, ..Default::default() }];
    u.apply(&AnyMessage::SpellGo(SpellGo { casting_id, targets, ..Default::default() }));
}

#[test]
fn a_quests_state_is_none_past_completed() {
    expect(|u| log(u, &[2, 0, 0], &[]), &[
        (entry(6, EQUAL, QUEST, 1), true),
        (entry(6, NOT_EQUAL, QUEST, 0), true),
        (entry(6, EQUAL, DONE_QUEST, 3), true),
        (entry(6, EQUAL, 999, 0), true),
        (entry(6, AT_LEAST, QUEST, 1), false),
    ]);
}

#[test]
fn an_objectives_count_is_compared_by_its_slot() {
    expect(|u| log(u, &[2, 0, 0b101], &[]), &[
        (entry(22, EQUAL, QUEST, 2), true),
        (entry(22, AT_LEAST, QUEST, 3), false),
        (entry(23, EQUAL, QUEST, 0), true),
        // Slot 2 is a checklist, which counts its marks.
        (entry(33, EQUAL, QUEST, 2), true),
        (entry(34, EQUAL, QUEST, 0), true),
        // A completed quest has all it needed, one not in the log nothing.
        (entry(22, EQUAL, DONE_QUEST, 5), true),
        (entry(22, EQUAL, 999, 0), true),
    ]);
}

#[test]
fn an_objective_is_open_until_it_is_complete() {
    let cases = |second: bool| {
        [
            (entry(43, EQUAL, QUEST, 0), !second),
            (entry(43, EQUAL, QUEST, 1), second),
            (entry(43, NOT_EQUAL, QUEST, 1), !second),
            (entry(68, EQUAL, QUEST, 0), second),
            (entry(68, NOT_EQUAL, QUEST, 0), !second),
            // A completed quest's objectives are complete, not open.
            (entry(68, EQUAL, DONE_QUEST, 0), true),
            (entry(43, EQUAL, DONE_QUEST, 0), false),
            // Past the last slot there is nothing.
            (entry(68, EQUAL, DONE_QUEST, 1), false),
            (entry(43, EQUAL, 999, 0), false),
        ]
    };
    expect(|u| log(u, &[2, 0, 0], &[]), &cases(false));
    expect(|u| log(u, &[5, 0, 0], &[0]), &cases(true));
}

#[test]
fn a_checklist_unit_has_its_own_mark() {
    let cases = |marked: bool| {
        [
            (entry(94, EQUAL, QUEST, 2), marked),
            (entry(94, NOT_EQUAL, QUEST, 2), !marked),
            // Slot 0 is no checklist, whatever its counter.
            (entry(94, EQUAL, QUEST, 0), false),
        ]
    };
    expect(|u| log(u, &[4, 0, 0b100], &[]), &cases(true));
    expect(|u| log(u, &[4, 0, 0b011], &[]), &cases(false));
    // With no unit but the player only "is not" passes.
    let u = world(&[(1, row(&[entry(94, EQUAL, QUEST, 2)])), (2, row(&[entry(94, NOT_EQUAL, QUEST, 2)]))], Default::default());
    log(&u, &[0, 0, 0b100], &[]);
    assert_eq!((u.check_prerequisite(PLAYER, 1), u.check_prerequisite(PLAYER, 2)), (Some(false), Some(true)));
}

#[test]
fn a_spell_is_on_its_targets_until_it_leaves_them() {
    let cases = |on: bool| {
        [
            (entry(15, EQUAL, 0, SPELL), on),
            (entry(15, NOT_EQUAL, 0, SPELL), !on),
            (entry(15, EQUAL, 0, SPELL + 1), false),
            (entry(59, AT_LEAST, SPELL, 3), on),
            (entry(59, EQUAL, SPELL, 0), !on),
            // On both units: it is on the player alone.
            (entry(279, EQUAL, 0, SPELL), false),
            (entry(279, NOT_EQUAL, 0, SPELL), !on),
            // The other unit did not cast it.
            (entry(50, EQUAL, 0, SPELL), false),
            (entry(60, EQUAL, SPELL, 0), true),
        ]
    };
    expect(|_| {}, &cases(false));
    expect(|u| cast(u, 7, PLAYER, 3), &cases(true));
    expect(
        |u| {
            cast(u, 7, PLAYER, 3);
            u.apply(&AnyMessage::SpellTargetsRemoved(SpellTargetsRemoved { casting_id: 7, unit_ids: vec![PLAYER], ..Default::default() }));
        },
        &cases(false),
    );
    // Another unit's spell on the player is that unit's.
    let by_switch = |u: &Units| {
        u.apply(&AnyMessage::SpellStart(SpellStart { casting_id: 8, spell4_id: SPELL, caster_unit_id: SWITCH, ..Default::default() }));
        let targets = vec![SpellTargetInfo { unit_id: PLAYER, stack_count: 2, ..Default::default() }];
        u.apply(&AnyMessage::SpellGo(SpellGo { casting_id: 8, targets, ..Default::default() }));
    };
    expect(by_switch, &[(entry(50, EQUAL, 0, SPELL), true), (entry(60, EQUAL, SPELL, 2), true)]);
    // On another unit it is not on the player, and no unit fails either way.
    expect(|u| cast(u, 7, SWITCH, 1), &[(entry(15, EQUAL, 0, SPELL), false)]);
    let u = world(&[(1, row(&[entry(15, NOT_EQUAL, 0, SPELL)]))], Default::default());
    assert_eq!(u.check_prerequisite(99, 1), Some(false));
}

#[test]
fn items_are_counted_where_the_type_looks() {
    let add = |u: &Units, guid: u64, item: u32, location: u16, stack: u32| {
        let location = ItemLocation { location, slot: guid as u32 };
        let item = ItemRecord { item_guid: guid, item_id: item, location, stack_count: stack, ..Default::default() };
        u.apply(&AnyMessage::ItemAdd(ItemAdd { item, ..Default::default() }));
    };
    let set = |u: &Units| {
        add(u, 1, 50, 0, 1);
        add(u, 2, 51, 1, 4);
    };
    expect(set, &[
        (entry(13, EQUAL, 0, 50), true),
        (entry(13, EQUAL, 0, 51), false),
        (entry(14, EQUAL, 0, 51), true),
        (entry(14, NOT_EQUAL, 0, 52), true),
        (entry(51, EQUAL, 51, 4), true),
        (entry(51, AT_LEAST, 50, 2), false),
        (entry(246, EQUAL, 0, 50), true),
    ]);
}

#[test]
fn an_event_objective_is_the_joined_events() {
    let join = |u: &Units| {
        let state = PublicEventObjectiveState { status: 1, count: 0b110, ..Default::default() };
        let objective = PublicEventObjectiveEntry { objective_id: 559, state, ..Default::default() };
        let join = PublicEventJoin { public_event_id: 145, joined_team_id: 3, objectives: vec![objective], ..Default::default() };
        u.apply(&AnyMessage::PublicEventJoin(join));
    };
    let cases = |joined: bool| {
        [
            (entry(117, EQUAL, 145, 0), joined),
            (entry(118, EQUAL, 559, 1), joined),
            (entry(118, EQUAL, 559, 0), !joined),
            // The switch is the third of the checklist.
            (entry(119, EQUAL, 559, 0), joined),
            (entry(119, NOT_EQUAL, 559, 0), !joined),
            (entry(120, EQUAL, 145, 0), joined),
            (entry(120, EQUAL, 145, 3), joined),
            (entry(120, EQUAL, 145, 4), false),
            (entry(123, EQUAL, 559, 2), joined),
        ]
    };
    expect(|_| {}, &cases(false));
    expect(join, &cases(true));
}

#[test]
fn the_player_itself() {
    expect(|u| u.set_current_world(990), &[
        (entry(2, EQUAL, 0, 4), true),
        (entry(10, NOT_EQUAL, 0, 1), false),
        (entry(39, EQUAL, 0, 0), true),
        (entry(109, EQUAL, 990, 0), true),
        (entry(109, EQUAL, 0, 990), false),
        (entry(69, EQUAL, 5, 0), false),
        (entry(69, NOT_EQUAL, 5, 0), true),
    ]);
}

#[test]
fn a_type_only_the_server_checks_fails_either_way() {
    expect(|_| {}, &[(entry(47, EQUAL, 0, 1), false), (entry(47, NOT_EQUAL, 0, 1), false), (entry(17, NOT_EQUAL, 0, 0), false)]);
    for built in [1, 11, 15, 22, 43, 68, 94, 292] {
        assert!(!never_passes(built), "{built}");
    }
}

/// The Hoverboard Projector (creature 73419, prerequisites 41799, 41795 and 43010): it can be used once the objective
/// before it is complete and until the player rides.
#[test]
fn a_projector_offers_itself_after_the_objective_and_off_the_board() {
    let summon = PrerequisiteRow { flags: 1, ..row(&[entry(68, EQUAL, QUEST, 0), entry(68, EQUAL, 999, 0)]) };
    let rows = [
        (41799, row(&[entry(11, EQUAL, 41795, 0), entry(11, EQUAL, 43010, 1)])),
        (41795, row(&[entry(15, NOT_EQUAL, 0, SPELL)])),
        (43010, summon),
    ];
    let c = CreatureActivation { spells: [(86744, 0), (0, 0), (0, 0), (0, 0)], anim_prerequisite: 41799, ..Default::default() };
    let u = world(&rows, c);
    // `Creature2.uiFlags` 175 of these objects: they ask for a condition.
    u.update(SWITCH, |s| s.ui_flags = 175);
    let offered = |u: &Units| u.primary_activation(SWITCH).id != openstar_lua::activation::NONE;
    log(&u, &[4, 0, 0], &[]);
    assert!(!offered(&u));
    u.apply(&AnyMessage::QuestObjectiveProgress(QuestObjectiveProgress {
        quest_id: QUEST as u16, objective_index: 0, count: 5, ..Default::default()
    }));
    assert!(offered(&u), "the objective is complete");
    cast(&u, 7, PLAYER, 1);
    assert!(!offered(&u), "riding");
}

/// An Eldan circuit (creature 73498): red (6670) until its objective is complete, then green (1118).
#[test]
fn a_circuit_holds_the_sequence_of_its_first_passing_slot() {
    let rows = [(41951, row(&[entry(68, EQUAL, QUEST, 0)])), (7, row(&[entry(19, EQUAL, 1, 0)]))];
    let mut c = CreatureActivation { sequences: [(1118, 41951), (6670, 0), (0, 0), (0, 0), (0, 0)], ..Default::default() };
    let u = world(&rows, c);
    log(&u, &[0, 0, 0], &[]);
    assert_eq!(u.held_sequence(SWITCH), 6670);
    log(&u, &[5, 0, 0], &[0]);
    assert_eq!(u.held_sequence(SWITCH), 1118);
    assert_eq!(u.held_sequence(PLAYER), 0);
    // A door is posed by the server alone.
    u.update(SWITCH, |s| s.kind = 4);
    assert_eq!(u.held_sequence(SWITCH), 0);
    // A slot whose condition is not built leaves the pose unknown.
    c.sequences[0].1 = 7;
    assert_eq!(world(&rows, c).held_sequence(SWITCH), 0);
}
