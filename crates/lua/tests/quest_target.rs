//! The units that quests and public events mark (`spec/rules/quests.md` §2.4): the activation rows of
//! `openstar_lua::quest_target` and the `TargetGroup` rows they go by.

use std::collections::HashMap;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::openstar_rules::{Factions, Formulas};
use openstar_lua::openstar_wire::*;
use openstar_lua::public_event::{PublicEventObjectiveRow, PublicEventTables};
use openstar_lua::quest_log::{QuestData, QuestObjectiveRow, QuestRow};
use openstar_lua::quest_target::TargetGroupRow;
use openstar_lua::{UnitState, Units};

const PLAYER: u32 = 1;
const UNIT: u32 = 2;
const CREATURE: u32 = 10;
const EXILES: u32 = 167;
const DOMINION: u32 = 166;
const CRITTER: u32 = 219;

const PUBLIC_EVENT: u32 = 25;
const TALK_TO: u32 = 37;
const INTERACT: u32 = 39;
const BANK: u32 = 66;
const QUEST_KILL: u32 = 95;
const QUEST_TARGET: u32 = 96;
const EVENT_KILL: u32 = 97;
const EVENT_TARGET: u32 = 98;

/// `QuestObjective.flags` 0x80: its units are marked.
const MARKS: u32 = 0x80;

/// Creature 10 of `UnitRace` 3 with a bank row: group 30 lists it, 31 lists another, 32 is any of the two and 33 both.
fn data() -> QuestData {
    let group = |kind, data: &[u32]| {
        let mut all = [0; 7];
        all[..data.len()].copy_from_slice(data);
        TargetGroupRow { kind, data: all }
    };
    let groups = [
        (30, group(1, &[7, CREATURE])),
        (31, group(1, &[7])),
        (32, group(11, &[32, 31, 30])),
        (33, group(10, &[30, 31])),
        (34, group(2, &[7])),
        (35, group(3, &[CRITTER])),
        (36, group(4, &[CRITTER])),
        (37, group(9, &[55])),
        (38, group(12, &[3])),
        (39, group(13, &[3])),
        (40, group(12, &[4])),
    ];
    QuestData { target_groups: HashMap::from(groups), ..Default::default() }
}

fn units(quest: QuestRow, objectives: &[QuestObjectiveRow], events: PublicEventTables) -> Units {
    let mut d = data();
    let mut ids = [0; 6];
    for (i, o) in objectives.iter().enumerate() {
        ids[i] = 900 + i as u32;
        d.objectives.insert(ids[i], *o);
    }
    d.quests.insert(100, QuestRow { objectives: ids, ..quest });
    let bank = CreatureActivation { flags: 0x1, ..Default::default() };
    let tables = ActivationTables {
        creatures: HashMap::from([(CREATURE, bank)]),
        unit_races: HashMap::from([(CREATURE, 3)]),
        ..Default::default()
    };
    let factions = Factions::from_rows([(165, 0), (166, 165), (167, 165), (219, 0)], [(166, 167, 0)]);
    let u = Units::new(Formulas::from_rows([]))
        .with_factions(factions)
        .with_quest_data(d)
        .with_public_event_tables(events)
        .with_activation_tables(tables);
    u.insert(PLAYER, UnitState { kind: 20, faction: EXILES, level: 5, ..Default::default() });
    u.insert(UNIT, UnitState { creature_id: CREATURE, faction: CRITTER, checklist_index: -1, ..Default::default() });
    u.set_player(Some(PLAYER));
    u
}

fn accept(u: &Units, counts: &[u32]) {
    let active = QuestInitActive { quest_id: 100, state: 1, flags: 2, objective_counts: counts.to_vec(), ..Default::default() };
    u.apply(&AnyMessage::QuestInit(QuestInit { active: vec![active], ..Default::default() }));
}

fn rows(u: &Units) -> Vec<u32> {
    u.activations_changed();
    u.activation_rows(UNIT).iter().map(|r| r.id).collect()
}

/// The rows of the unit with a quest of one objective at `count`.
fn wanted(o: QuestObjectiveRow, count: u32) -> Vec<u32> {
    let u = units(QuestRow::default(), &[o], Default::default());
    accept(&u, &[count]);
    rows(&u)
}

fn objective(kind: u32, data: u32) -> QuestObjectiveRow {
    QuestObjectiveRow { kind, data, flags: MARKS, count: 1, ..Default::default() }
}

#[test]
fn a_target_group_lists_creatures_factions_races_or_other_groups() {
    let u = units(QuestRow::default(), &[], Default::default());
    let holds: Vec<u32> = (30..=41).filter(|&g| u.in_target_group(UNIT, g)).collect();
    assert_eq!(holds, [30, 32, 34, 35, 38]);
    u.update(UNIT, |s| s.cluster_group = 55);
    assert!(u.in_target_group(UNIT, 37));
    assert!(!u.in_target_group(99, 30));
}

#[test]
fn an_objective_marks_the_units_it_is_after() {
    // By creature or group, to kill or not.
    assert_eq!(wanted(objective(2, CREATURE), 0), [BANK, QUEST_KILL]);
    assert_eq!(wanted(objective(2, 7), 0), [BANK]);
    assert_eq!(wanted(objective(8, 30), 0), [BANK, QUEST_KILL]);
    assert_eq!(wanted(objective(12, CREATURE), 0), [BANK, QUEST_TARGET]);
    assert_eq!(wanted(objective(23, 32), 0), [BANK, QUEST_TARGET]);
    // The reward pane's group whatever the type.
    assert_eq!(wanted(QuestObjectiveRow { marked_group: 30, ..objective(5, 0) }, 0), [BANK, QUEST_TARGET]);
    // Only with flag 0x80, and not once it is complete.
    assert_eq!(wanted(QuestObjectiveRow { flags: 0, ..objective(2, CREATURE) }, 0), [BANK]);
    let u = units(QuestRow::default(), &[objective(2, CREATURE)], Default::default());
    assert_eq!(rows(&u), [BANK]);
    accept(&u, &[0]);
    assert_eq!(rows(&u), [BANK, QUEST_KILL]);
    let done = QuestObjectiveProgress { quest_id: 100, objective_index: 0, count: 1, ..Default::default() };
    u.apply(&AnyMessage::QuestObjectiveProgress(done));
    assert_eq!(rows(&u), [BANK]);
    // A contract marks none.
    let u = units(QuestRow { flags: 0x8_0000, ..Default::default() }, &[objective(2, CREATURE)], Default::default());
    accept(&u, &[0]);
    assert_eq!(rows(&u), [BANK]);
}

#[test]
fn a_checklist_marks_the_units_whose_bit_is_clear() {
    let u = units(QuestRow::default(), &[objective(10, 30)], Default::default());
    accept(&u, &[0b10]);
    for (index, expected) in [(0, true), (1, false), (2, true)] {
        u.apply(&AnyMessage::UnitAuxiliaryValueUpdate(UnitAuxiliaryValueUpdate { unit_id: UNIT, reward_state_index: index }));
        assert_eq!(rows(&u).contains(&QUEST_TARGET), expected, "{index}");
    }
}

#[test]
fn only_a_quest_lets_the_player_talk_or_deliver() {
    let plain = |kind, data| QuestObjectiveRow { flags: 0, ..objective(kind, data) };
    assert_eq!(wanted(plain(3, CREATURE), 0), [TALK_TO, BANK]);
    assert_eq!(wanted(plain(3, 7), 0), [BANK]);
    assert_eq!(wanted(plain(9, CREATURE), 0), [INTERACT, BANK]);
    // A checklist of units to talk to wants units with a bit of their own.
    let u = units(QuestRow::default(), &[plain(18, 30)], Default::default());
    accept(&u, &[0b10]);
    assert_eq!(rows(&u), [BANK]);
    u.update(UNIT, |s| s.checklist_index = 0);
    assert_eq!(rows(&u), [TALK_TO, BANK]);
    u.update(UNIT, |s| s.checklist_index = 1);
    assert_eq!(rows(&u), [BANK]);
}

#[test]
fn a_dead_or_hostile_unit_keeps_the_rows_that_go_with_it() {
    let u = units(QuestRow::default(), &[objective(2, CREATURE), objective(3, CREATURE)], Default::default());
    accept(&u, &[0]);
    assert_eq!(rows(&u), [TALK_TO, BANK, QUEST_KILL]);
    // A hostile unit has nothing to say, but is still to be killed; a dead one is nothing.
    u.update(UNIT, |s| s.faction = DOMINION);
    assert_eq!(rows(&u), [QUEST_KILL]);
    u.update(UNIT, |s| s.in_combat = true);
    assert_eq!(rows(&u), [0, QUEST_KILL]);
    u.update(UNIT, |s| s.dead = true);
    assert_eq!(rows(&u), [0; 0]);
    // One tagged by another player keeps the quests' marks alone.
    u.update(UNIT, |s| (s.dead, s.in_combat, s.faction, s.tagger_unit_id) = (false, false, CRITTER, 77));
    assert_eq!(rows(&u), [QUEST_KILL]);
}

#[test]
fn a_raid_marks_only_what_its_quests_allow() {
    for (flags, expected) in [(0, vec![BANK]), (0x4_0000, vec![BANK, QUEST_KILL])] {
        let u = units(QuestRow { flags, ..Default::default() }, &[objective(2, CREATURE)], Default::default());
        accept(&u, &[0]);
        assert!(rows(&u).contains(&QUEST_KILL));
        let group = GroupInfo { group_id: 9, flags: 0x2, ..Default::default() };
        u.apply(&AnyMessage::GroupJoined(GroupJoined { group, ..Default::default() }));
        assert_eq!(rows(&u), expected);
    }
}

/// The rows with event 5 joined for team 2 and its objective 50 active at `count`.
fn event(row: PublicEventObjectiveRow, count: u32, change: impl FnOnce(&Units)) -> Vec<u32> {
    let tables = PublicEventTables {
        min_levels: HashMap::from([(5, 5)]),
        objectives: HashMap::from([(50, PublicEventObjectiveRow { event: 5, ..row })]),
        ..Default::default()
    };
    let u = units(QuestRow::default(), &[], tables);
    let state = PublicEventObjectiveState { status: 1, count, ..Default::default() };
    let objectives = vec![PublicEventObjectiveEntry { objective_id: 50, state, ..Default::default() }];
    let join = PublicEventJoin { public_event_id: 5, joined_team_id: 2, objectives, ..Default::default() };
    u.apply(&AnyMessage::PublicEventJoin(join));
    change(&u);
    rows(&u)
}

#[test]
fn a_public_event_marks_the_units_its_objectives_are_after() {
    const ON_MAP: u32 = 0x400;
    let o = |kind, object, flags| PublicEventObjectiveRow { kind, object, flags, ..Default::default() };
    let unit = |target_id, op| {
        let m = AnyMessage::PublicEventUnitDelta(PublicEventUnitDelta { unit_id: UNIT, target_id, op });
        move |u: &Units| _ = u.apply(&m)
    };
    assert_eq!(event(o(0, 30, ON_MAP), 0, |_| {}), [BANK, EVENT_KILL]);
    assert_eq!(event(o(0, 31, ON_MAP), 0, |_| {}), [BANK]);
    assert_eq!(event(o(0, 30, 0), 0, |_| {}), [BANK]);
    assert_eq!(event(o(3, 30, 0), 0, |_| {}), [PUBLIC_EVENT, BANK]);
    assert_eq!(event(o(17, 30, 0), 0, |_| {}), [TALK_TO, BANK]);
    assert_eq!(event(PublicEventObjectiveRow { marked_group: 30, ..o(5, 0, ON_MAP) }, 0, |_| {}), [BANK, EVENT_TARGET]);
    // The units the server binds to the event (0) or to the objective (2).
    assert_eq!(event(o(1, 0, ON_MAP), 0, unit(5, 0)), [BANK, EVENT_KILL]);
    assert_eq!(event(o(8, 0, ON_MAP), 0, unit(50, 2)), [BANK, EVENT_KILL]);
    assert_eq!(event(o(5, 0, 0x1000), 0, unit(50, 2)), [BANK, EVENT_TARGET]);
    // A checklist's unit whose bit is clear.
    let second = |u: &Units| _ = u.update(UNIT, |s| s.checklist_index = 1);
    assert_eq!(event(o(4, 30, 0), 0b01, second), [PUBLIC_EVENT, BANK]);
    assert_eq!(event(o(4, 30, 0), 0b10, second), [BANK]);
    // Nothing of another team's, of a paused or left event, of a complete objective or below the event's level.
    assert_eq!(event(PublicEventObjectiveRow { team: 1, ..o(0, 30, ON_MAP) }, 0, |_| {}), [BANK]);
    let paused = PublicEventTimerUpdate { public_event_id: 5, timer_paused: true, ..Default::default() };
    let left = PublicEventLeave { public_event_id: 5, ..Default::default() };
    let complete = PublicEventObjectiveState { status: 2, ..Default::default() };
    let complete = PublicEventObjectiveStateUpdate { objective_id: 50, state: complete };
    for m in [
        AnyMessage::PublicEventTimerUpdate(paused),
        AnyMessage::PublicEventLeave(left),
        AnyMessage::PublicEventObjectiveStateUpdate(complete),
    ] {
        assert_eq!(event(o(0, 30, ON_MAP), 0, |u| _ = u.apply(&m)), [BANK]);
    }
    assert_eq!(event(o(0, 30, ON_MAP), 0, |u| _ = u.update(PLAYER, |p| p.level = 4)), [BANK]);
}
