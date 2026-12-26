//! The communicator manager and `CommunicatorLib` (`spec/rules/quests.md` §8): the condition evaluator
//! (`FUN_14043d3d0` / `FUN_14043d870`), the show path (`FUN_14043bf30` / `FUN_14043c1a0`), 0x0757 and 0x073A, the
//! auto and world-ready scans, the ring timer and delayed calls, and the natives.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::communicator::{CommRow, CommunicatorData, CommunicatorLib};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, CommunicatorMessage, CommunicatorText, LocalizedArg, LocalizedArgBody, LocalizedArgPlayer,
    LocalizedArgString, LocalizedMessage, QuestInit, QuestInitActive, QuestMentioned, QuestState, UnitStatInteger,
};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::quest_log::{QuestData, QuestObjectiveRow, QuestRow};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{ClientRequest, EventArg, LuaRuntime, UiEvent, UnitState, Units};

const PLAYER: u32 = 1;
/// A quest offered by communicator (`Quest2.flags` 0x4), given by creature 500.
const OFFER: u32 = 10;
/// A quest turned in by communicator (0x10000), received by creature 600, with objectives 900 and 901.
const TURN_IN: u32 = 11;
/// A quest with objectives 900 and 901.
const PLAIN: u32 = 12;
/// A repeatable quest (0x20).
const REPEATABLE: u32 = 13;

fn quests() -> QuestData {
    let mut d = QuestData::default();
    d.quests.insert(OFFER, QuestRow { flags: 0x4, ..QuestRow::default() });
    let objectives = [900, 901, 0, 0, 0, 0];
    d.quests.insert(TURN_IN, QuestRow { flags: 0x1_0000, objectives, ..QuestRow::default() });
    d.quests.insert(PLAIN, QuestRow { objectives, ..QuestRow::default() });
    d.quests.insert(REPEATABLE, QuestRow { flags: 0x20, ..QuestRow::default() });
    d.objectives.insert(900, QuestObjectiveRow { kind: 2, ..QuestObjectiveRow::default() });
    d.objectives.insert(901, QuestObjectiveRow { kind: 2, ..QuestObjectiveRow::default() });
    d
}

fn row(id: u32) -> CommRow {
    CommRow { id, text: format!("row {id} for $n(target)"), creature: 77, ..CommRow::default() }
}

fn store(rows: Vec<CommRow>) -> Units {
    let givers = HashMap::from([(OFFER, vec![500])]);
    let receivers = HashMap::from([(TURN_IN, vec![600])]);
    let zones = HashMap::from([
        (2, ZoneRow { name: "Outer".into(), ..ZoneRow::default() }),
        (3, ZoneRow { name: "Inner".into(), parent: 2, ..ZoneRow::default() }),
        (9, ZoneRow { name: "Elsewhere".into(), ..ZoneRow::default() }),
    ]);
    let prerequisites = HashMap::from([
        (77, PrerequisiteRow { entries: [level_at_least(5), Default::default(), Default::default()], flags: 0 }),
        (78, PrerequisiteRow { entries: [level_at_least(20), Default::default(), Default::default()], flags: 0 }),
    ]);
    let formulas = Formulas::from_rows([(486, FormulaRow { ints: [6000, 0, 0, 0, 0], ..Default::default() })]);
    let text: openstar_lua::communicator::TextLookup = std::sync::Arc::new(|id| (id == 100).then(|| "Hi $2n, $1n says".to_string()));
    Units::new(formulas)
        .with_quest_data(quests())
        .with_world_zones(zones)
        .with_prerequisites(prerequisites)
        .with_communicator(CommunicatorData::new(rows, givers, receivers).with_text(text))
}

fn level_at_least(value: u32) -> PrerequisiteEntry {
    PrerequisiteEntry { kind: 1, comparison: 4, object: 0, value }
}

/// A store with the player (level 10, Exile, race 1, class 2) in world 7, zone 3.
fn world(rows: Vec<CommRow>) -> Units {
    let units = store(rows);
    let player = UnitState {
        kind: 20,
        level: 10,
        initial_faction: 167,
        race: 1,
        class_id: 2,
        name: "Tester".into(),
        ..Default::default()
    };
    units.insert(PLAYER, player);
    units.set_player(Some(PLAYER));
    units.set_current_world(7);
    units.set_player_zone(3);
    units.set_clock(0);
    drop(units.drain_ui_events());
    units
}

fn events(units: &Units) -> Vec<(String, Vec<EventArg>)> {
    units.drain_ui_events().into_iter().map(|UiEvent { name, args, .. }| (name.to_string(), args)).collect()
}

fn names(units: &Units) -> Vec<String> {
    events(units).into_iter().map(|(n, _)| n).collect()
}

fn message(id: u16, skip_if_shown: bool) -> AnyMessage {
    AnyMessage::CommunicatorMessage(CommunicatorMessage { communicator_message_id: id, skip_if_shown })
}

fn set_state(units: &Units, quest: u32, state: u32) {
    let m = QuestState { quest_id: quest as u16, state, dynamic_objective_id: 0 };
    assert!(units.apply(&AnyMessage::QuestState(m)));
}

/// The quest accepted with objective flags `flags` (`1 << (idx + 2)` per completed objective).
fn accept(units: &Units, quest: u32, flags: u32) {
    let active = QuestInitActive { quest_id: quest as u16, state: 1, flags, ..Default::default() };
    assert!(units.apply(&AnyMessage::QuestInit(QuestInit { active: vec![active], ..Default::default() })));
}

#[test]
fn evaluator_checks_each_condition() {
    let units = world(Vec::new());
    let holds = |r: CommRow| units.row_conditions_hold(&r);
    assert!(holds(row(1)));
    assert!(holds(CommRow { world: 7, ..row(1) }));
    assert!(!holds(CommRow { world: 8, ..row(1) }));
    // The current zone (3) lies in zone 2.
    assert!(holds(CommRow { zone: 3, ..row(1) }));
    assert!(holds(CommRow { zone: 2, ..row(1) }));
    assert!(!holds(CommRow { zone: 9, ..row(1) }));
    assert!(holds(CommRow { min_level: 5, max_level: 10, ..row(1) }));
    assert!(!holds(CommRow { min_level: 11, ..row(1) }));
    assert!(!holds(CommRow { max_level: 9, ..row(1) }));
    // 0 and 2 mean either faction.
    assert!(holds(CommRow { faction: 2, ..row(1) }));
    assert!(holds(CommRow { faction: 167, ..row(1) }));
    assert!(!holds(CommRow { faction: 166, ..row(1) }));
    assert!(holds(CommRow { race: 1, class: 2, ..row(1) }));
    assert!(!holds(CommRow { race: 3, ..row(1) }));
    assert!(!holds(CommRow { class: 5, ..row(1) }));
    // Without the faction manager the player has no faction object, so a reputation range fails (code 8).
    assert!(!holds(CommRow { reputation_faction: 166, reputation_max: 100, ..row(1) }));
    assert!(holds(CommRow { prerequisite: 77, ..row(1) }));
    assert!(!holds(CommRow { prerequisite: 78, ..row(1) }));
    assert!(!holds(CommRow { prerequisite: 99, ..row(1) }));
    assert!(holds(CommRow { quests: [PLAIN, 0, 0], states: [0, 0, 0], ..row(1) }));
    assert!(!holds(CommRow { quests: [PLAIN, 0, 0], states: [1, 0, 0], ..row(1) }));

    // Without a player, a row needing one fails.
    let alone = store(Vec::new());
    assert!(alone.row_conditions_hold(&row(1)));
    assert!(!alone.row_conditions_hold(&CommRow { min_level: 1, ..row(1) }));
    assert!(!alone.row_conditions_hold(&CommRow { race: 1, ..row(1) }));
}

#[test]
fn state_codes_follow_fun_14043d870() {
    let units = world(Vec::new());
    let m = |code| units.quest_state_matches(PLAIN, code);
    // Unknown.
    assert!(m(0) && m(11) && !m(12) && !m(13) && !m(1) && !m(5) && !m(14));
    // Mentioned reads as 0.
    set_state(&units, PLAIN, 5);
    assert!(m(0) && m(11));
    // Accepted with objective 0 complete.
    accept(&units, PLAIN, 1 << 2);
    assert!(m(1) && m(12) && !m(13) && !m(11));
    assert!(m(5) && !m(6));
    assert!(!m(14) && m(15));
    // Objective slots past the quest's are never complete.
    assert!(!m(7) && m(16));
    // Both objectives complete: Achieved.
    accept(&units, PLAIN, 3 << 2);
    assert!(m(2) && m(12) && m(13) && m(5) && m(6));
    set_state(&units, PLAIN, 3);
    assert!(m(3) && m(13) && !m(11) && !m(5));
    set_state(&units, PLAIN, 4);
    assert!(m(4) && m(11) && !m(12));
    // A completed repeatable quest is available again.
    set_state(&units, REPEATABLE, 3);
    assert!(units.quest_state_matches(REPEATABLE, 11));
    assert!(!units.quest_state_matches(PLAIN, 20));
}

#[test]
fn spam_repeat_rule_and_seq_numbering() {
    let rows = vec![
        CommRow { flags: 1, ..row(1) },
        CommRow { flags: 1 | 2, ..row(2) },
        // Flag 1 clear: 0x0757 ignores it.
        row(3),
    ];
    let units = world(rows);
    assert!(units.apply(&message(1, false)));
    assert_eq!(
        events(&units),
        [(
            "Communicator_ShowSpamMsg".to_string(),
            vec![EventArg::Int(1), EventArg::Int(77), EventArg::Str("row 1 for Tester".into()), EventArg::Bool(false)]
        )]
    );
    // Not repeatable: shown once a session.
    units.apply(&message(1, false));
    assert!(events(&units).is_empty());
    // Repeatable: replaces its old entry with the next seq.
    units.apply(&message(2, false));
    units.apply(&message(2, false));
    let seqs: Vec<EventArg> = events(&units).into_iter().map(|(_, a)| a[0].clone()).collect();
    assert_eq!(seqs, [EventArg::Int(2), EventArg::Int(3)]);
    let spam: Vec<(u32, u32)> = units.communicator().spam.iter().map(|e| (e.seq, e.row)).collect();
    assert_eq!(spam, [(1, 1), (3, 2)]);
    units.apply(&message(3, false));
    assert!(events(&units).is_empty());
}

#[test]
fn skip_if_shown_drops_a_row_whose_conditions_fail() {
    let units = world(vec![CommRow { flags: 1, world: 8, ..row(1) }]);
    units.apply(&message(1, true));
    assert!(events(&units).is_empty());
    units.apply(&message(1, false));
    assert_eq!(names(&units), ["Communicator_ShowSpamMsg"]);
}

#[test]
fn a_quest_call_mentions_the_quest_and_rings() {
    let call = CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(20) };
    let again = CommRow { id: 21, ..call.clone() };
    let units = world(vec![call, again, CommRow { flags: 1, ..row(1) }]);
    units.apply(&message(20, false));
    assert_eq!(
        events(&units),
        [
            ("Communicator_UpdateCallback".to_string(), vec![EventArg::Int(1), EventArg::Bool(false)]),
            (
                "Communicator_ShowQuestMsg".to_string(),
                vec![
                    EventArg::Int(1),
                    EventArg::Int(500),
                    EventArg::Quest(OFFER),
                    EventArg::Str("row 20 for Tester".into())
                ]
            ),
        ]
    );
    assert_eq!(units.quest_state(OFFER), 5);
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::QuestMentioned(QuestMentioned { quest_id: OFFER as u16, mentioned: true })]
    );
    assert_eq!(units.communicator().ring, 15.0);
    // The quest is pending: another call for it is dropped.
    units.apply(&message(21, false));
    assert!(events(&units).is_empty());
    // Spam has a seq counter of its own.
    units.apply(&message(1, false));
    assert_eq!(events(&units)[0].1[0], EventArg::Int(1));
}

#[test]
fn quest_call_gates() {
    let call = CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(20) };
    let wrong_giver = CommRow { id: 22, creature: 501, ..call.clone() };
    // Before the first world ready a Mentioned quest still rings, without a new 0x0360.
    let units = world(vec![call.clone(), wrong_giver]);
    units.apply(&message(22, false));
    assert!(events(&units).is_empty());
    set_state(&units, OFFER, 5);
    drop(units.drain_ui_events());
    units.apply(&message(20, false));
    assert_eq!(names(&units), ["Communicator_UpdateCallback", "Communicator_ShowQuestMsg"]);
    assert!(units.drain_requests().is_empty());

    // After it, a quest in the inactive tree is dropped.
    let units = world(vec![call.clone()]);
    units.communicator_world_ready();
    set_state(&units, OFFER, 5);
    drop(units.drain_ui_events());
    units.apply(&message(20, false));
    assert!(events(&units).is_empty());

    // Ignored never rings.
    let units = world(vec![call]);
    set_state(&units, OFFER, 7);
    drop(units.drain_ui_events());
    units.apply(&message(20, false));
    assert!(events(&units).is_empty());

    // A turn-in call needs the quest Achieved and the creature among its receivers.
    let turn_in = CommRow { flags: 1, creature: 600, quest_delivered: TURN_IN, ..row(30) };
    let units = world(vec![turn_in]);
    accept(&units, TURN_IN, 1 << 2);
    drop(units.drain_ui_events());
    units.apply(&message(30, false));
    assert!(events(&units).is_empty());
    accept(&units, TURN_IN, 3 << 2);
    drop(units.drain_ui_events());
    units.apply(&message(30, false));
    let ev = events(&units);
    assert_eq!(ev[0], ("Communicator_UpdateCallback".to_string(), vec![EventArg::Int(1), EventArg::Bool(true)]));
}

#[test]
fn the_ring_times_out_with_end_incoming() {
    let units = world(vec![CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(20) }]);
    units.apply(&message(20, false));
    drop(units.drain_ui_events());
    units.set_clock(10_000);
    assert!(events(&units).is_empty());
    assert_eq!(units.communicator().ring, 5.0);
    units.set_clock(15_500);
    assert_eq!(names(&units), ["Communicator_EndIncoming"]);
    units.set_clock(30_000);
    assert!(events(&units).is_empty());
}

#[test]
fn delayed_calls_fire_when_due() {
    let rows =
        vec![CommRow { flags: 1, delay: 2000, ..row(40) }, CommRow { flags: 1, delay: 500, world: 8, ..row(41) }];
    let units = world(rows);
    units.set_clock(1000);
    units.apply(&message(40, false));
    units.apply(&message(41, false));
    assert!(events(&units).is_empty());
    units.set_clock(2999);
    assert!(events(&units).is_empty());
    // Row 41's conditions fail when it comes due, so only row 40 shows.
    units.set_clock(3000);
    assert_eq!(names(&units), ["Communicator_ShowSpamMsg"]);
    assert!(units.communicator().delayed.is_empty());
}

#[test]
fn a_waiting_quest_row_fails_its_conditions() {
    let waiting = CommRow { flags: 1, delay: 2000, creature: 500, quest_delivered: OFFER, ..row(42) };
    let units = world(vec![waiting.clone()]);
    units.set_clock(1000);
    assert!(units.row_conditions_hold(&waiting));
    // 0x0757 schedules a delayed row without checking it; while it waits, FUN_14043d3d0 returns 0xd.
    units.apply(&message(42, true));
    assert_eq!(units.communicator().delayed.len(), 1);
    assert!(!units.row_conditions_hold(&waiting));
}

fn text_message(text_id: u32) -> AnyMessage {
    let arg = |body| LocalizedArg { body, ..Default::default() };
    AnyMessage::CommunicatorText(CommunicatorText {
        text: LocalizedMessage {
            text_id,
            text_line_id: 0,
            args: vec![
                arg(LocalizedArgBody::String(LocalizedArgString { text: "Bob".into() })),
                arg(LocalizedArgBody::LocalPlayer(LocalizedArgPlayer { unused: 0 })),
            ],
        },
        creature_id: 33,
        display_duration: 2500,
        portrait_placement: 1,
        overlay: 2,
        background: 3,
    })
}

#[test]
fn communicator_text_shows_rowless_spam() {
    let units = world(Vec::new());
    assert!(units.apply(&text_message(100)));
    assert_eq!(
        events(&units),
        [(
            "Communicator_ShowSpamMsg".to_string(),
            vec![
                EventArg::Int(1),
                EventArg::Int(33),
                EventArg::Str("Hi Tester, Bob says".into()),
                EventArg::Bool(false)
            ]
        )]
    );
    assert_eq!(units.spam_layout(1), (secs(2500), 1, 2, 3));
    // A text the client cannot resolve is empty, and empty spam is not shown.
    units.apply(&text_message(101));
    assert!(events(&units).is_empty());
}

/// `ms * 0.001` in single precision, as `FUN_140757670` computes `fDuration`.
fn secs(ms: u32) -> f64 {
    f64::from(ms as f32 * 0.001)
}

#[test]
fn spam_layouts() {
    let rows = vec![
        CommRow { flags: 1, display_duration: 4000, portrait: 1, overlay: 2, background: 4, ..row(1) },
        CommRow { flags: 1, ..row(2) },
    ];
    let units = world(rows);
    units.apply(&message(1, false));
    units.apply(&message(2, false));
    assert_eq!(units.spam_layout(1), (secs(4000), 1, 2, 4));
    // No display duration: GameFormula 486.
    assert_eq!(units.spam_layout(2), (secs(6000), 0, 0, 0));
    // No entry.
    assert_eq!(units.spam_layout(99), (secs(6000), 0, 0, 0));
}

#[test]
fn quest_layouts() {
    let pending =
        CommRow { flags: 1, creature: 500, quest_delivered: OFFER, portrait: 1, overlay: 1, background: 2, ..row(20) };
    let achieved = CommRow { quests: [TURN_IN, 0, 0], states: [2, 0, 0], ..row(0) };
    let first = CommRow { id: 30, background: 1, ..achieved.clone() };
    let delivers = CommRow { id: 31, quest_delivered: TURN_IN, background: 3, ..achieved };
    let wrong_state = CommRow { quests: [TURN_IN, 0, 0], states: [1, 0, 0], background: 4, ..row(32) };
    let units = world(vec![pending, first, delivers, wrong_state]);
    assert_eq!(units.quest_layout(OFFER), None);
    units.apply(&message(20, false));
    assert_eq!(units.quest_layout(OFFER), Some((1, 1, 2)));
    // Achieved: the state-2 rows, preferring one that delivers the quest.
    accept(&units, TURN_IN, 3 << 2);
    assert_eq!(units.quest_layout(TURN_IN), Some((0, 0, 3)));
    assert_eq!(units.quest_layout(PLAIN), None);
}

#[test]
fn auto_scans_on_quest_zone_and_level() {
    let rows = vec![
        CommRow { quests: [PLAIN, 0, 0], states: [1, 0, 0], ..row(50) },
        CommRow { zone: 9, ..row(51) },
        CommRow { min_level: 11, ..row(52) },
        // The level hook looks the new level up by minLevel: a row with only a maxLevel is not offered.
        CommRow { max_level: 20, ..row(54) },
        // Server-only rows are never scanned.
        CommRow { flags: 1, quests: [PLAIN, 0, 0], states: [1, 0, 0], ..row(53) },
    ];
    let units = world(rows);
    // Nothing is scanned before scanning is enabled (DAT_140c7cd60).
    set_state(&units, PLAIN, 1);
    assert!(!names(&units).iter().any(|n| n.starts_with("Communicator_Show")));
    units.communicator_world_ready();
    drop(units.drain_ui_events());
    set_state(&units, PLAIN, 0);
    set_state(&units, PLAIN, 1);
    let ev = events(&units);
    let spam = ev.iter().filter(|(n, _)| n == "Communicator_ShowSpamMsg");
    let shown: Vec<EventArg> = spam.map(|(_, a)| a[2].clone()).collect();
    assert_eq!(shown, [EventArg::Str("row 50 for Tester".into())]);
    units.set_player_zone(9);
    assert_eq!(names(&units).iter().filter(|n| *n == "Communicator_ShowSpamMsg").count(), 1);
    assert!(units.apply(&AnyMessage::UnitStatInteger(UnitStatInteger { unit_id: PLAYER, stat: 10, value: 11 })));
    assert_eq!(names(&units), ["Communicator_ShowSpamMsg"]);
}

#[test]
fn world_ready_scan_and_queue_next_call() {
    let rows = vec![
        CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(60) },
        CommRow { creature: 500, quest_delivered: OFFER, ..row(61) },
        CommRow { flags: 1, next: 71, ..row(70) },
        CommRow { ..row(71) },
    ];
    let units = world(rows);
    units.apply(&message(70, false));
    drop(units.drain_ui_events());
    // Not before scanning is enabled.
    units.queue_next_call(1);
    assert!(events(&units).is_empty());
    units.communicator_world_ready();
    let c = units.communicator();
    assert!(c.scan_enabled && c.world_ready);
    // The first client row of quest 10's list (61; 60 is server-only).
    assert_eq!(names(&units), ["Communicator_UpdateCallback", "Communicator_ShowQuestMsg"]);
    assert_eq!(units.communicator().pending[0].row, 61);
    units.queue_next_call(1);
    let ev = events(&units);
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].1[2], EventArg::Str("row 71 for Tester".into()));
    // Seq 0 does nothing.
    units.queue_next_call(0);
    assert!(events(&units).is_empty());
}

#[test]
fn path_calls_map_their_mission() {
    let units = world(Vec::new());
    assert!(units.communicator_path_call(20231, "Go there".into(), 0, 42));
    assert_eq!(units.communicator().missions.get(&1), Some(&42));
    assert!(!units.communicator_path_call(20231, String::new(), 0, 43));
}

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CommunicatorLib).unwrap();
    rt.eval("t", "CommunicatorLib = require 'CommunicatorLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn natives() {
    let rows = vec![
        CommRow { flags: 1, display_duration: 4000, portrait: 1, overlay: 2, background: 4, ..row(1) },
        CommRow { flags: 1, creature: 500, quest_delivered: OFFER, portrait: 1, overlay: 0, background: 2, ..row(20) },
    ];
    let (rt, units) = runtime(world(rows));
    assert_eq!(
        eval(
            &rt,
            "return CommunicatorLib.CommunicatorBackground_Drusera, CommunicatorLib.IsVisible(), \
             CommunicatorLib.PlaySpamVO(1)"
        ),
        ["Integer(3)", "Boolean(false)", "Boolean(false)"]
    );
    assert_eq!(
        eval(
            &rt,
            "return select('#', CommunicatorLib.GetMessageLayoutForSpam(0)), CommunicatorLib.GetPathMissionDelivered(0), \
             CommunicatorLib.GetPathMissionDelivered(5)"
        ),
        ["Integer(0)", "Nil", "Nil"]
    );
    units.apply(&message(1, false));
    assert_eq!(
        eval(
            &rt,
            "local t = CommunicatorLib.GetMessageLayoutForSpam(1) \
             return t.fDuration, t.ePortraitPlacement, t.eOverlay, t.eBackground"
        ),
        ["Integer(4)", "Integer(1)", "Integer(2)", "Integer(4)"]
    );
    // The quest call's Game.Quest gives the layout of its pending row.
    rt.eval(
        "t",
        "Obj = {} function Obj:OnShow(idMsg, idCreature, que, strText) Que = que end \
         function Obj:OnEnd() Ended = (Ended or 0) + 1 end \
         function Obj:OnQueued(t) Queued = (Queued or '') .. t.s \
             if t.s == 'a' then CommunicatorLib.QueueMessage({ s = 'c' }) end end \
         Apollo.RegisterEventHandler('Communicator_ShowQuestMsg', 'OnShow', Obj) \
         Apollo.RegisterEventHandler('Communicator_EndIncoming', 'OnEnd', Obj) \
         Apollo.RegisterEventHandler('Communicator_ShowQueuedMsg', 'OnQueued', Obj)",
    )
    .unwrap();
    units.apply(&message(20, false));
    rt.fire_unit_events();
    assert_eq!(
        eval(
            &rt,
            "local t = CommunicatorLib.GetMessageLayoutForQuest(Que) \
             return Que:GetId(), t.ePortraitPlacement, t.eOverlay, t.eBackground"
        ),
        ["Integer(10)", "Integer(1)", "Integer(0)", "Integer(2)"]
    );
    assert_eq!(eval(&rt, "return select('#', CommunicatorLib.GetMessageLayoutForQuest(nil))"), ["Integer(0)"]);
    // CallbackLastContact takes the ringing call: the communicator dialog opens and the ring stops.
    rt.eval("t", "CommunicatorLib.CallbackLastContact()").unwrap();
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return Ended"), ["Integer(1)"]);
    assert_eq!(units.communicator().ring, 0.0);
    rt.eval("t", "CommunicatorLib.IgnoreCallback() CommunicatorLib.Close()").unwrap();
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return Ended"), ["Integer(2)"]);
    // QueueMessage: one at a time, a message queued from a handler after the current one.
    rt.eval("t", "CommunicatorLib.QueueMessage({ s = 'a' }) CommunicatorLib.QueueMessage({ s = 'b' })").unwrap();
    assert_eq!(eval(&rt, "return Queued"), [r#"String("acb")"#]);
}

#[test]
fn the_callback_list_has_the_calls_that_can_still_be_taken() {
    let (mut rt, units) = runtime(world(vec![CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(20) }]));
    rt.register(openstar_lua::QuestLib).unwrap();
    // The ids and states with and without the argument; the stock addons also call it as a method.
    let list = "require 'Quest' local function ids(l) local t = {} for i, q in ipairs(l) do t[i] = q:GetId() .. ':' .. q:GetState() end \
                return table.concat(t, ' ') end return ids(Quest.GetCallbackList(true)), ids(Quest:GetCallbackList(true)), \
                ids(Quest.GetCallbackList())";
    let lists = |a: &str, b: &str| vec![format!("String({a:?})"), format!("String({a:?})"), format!("String({b:?})")];
    assert_eq!(eval(&rt, list), lists("", ""));
    // The call mentions the quest, which is a callback from then on. A quest that is not offered by communicator is none.
    units.apply(&message(20, false));
    set_state(&units, PLAIN, 5);
    assert_eq!(eval(&rt, list), lists("10:5", "10:5"));
    // Its `conLevel` 0 is more than 10 below level 11.
    units.update(PLAYER, |u| u.level = 11);
    assert_eq!(eval(&rt, list), lists("10:5", ""));
    set_state(&units, OFFER, 7);
    assert_eq!(eval(&rt, list), lists("10:7", ""));
    set_state(&units, OFFER, 1);
    assert_eq!(eval(&rt, list), lists("", ""));
}

#[test]
fn a_missed_call_is_still_the_last_contact_until_its_quest_is_taken() {
    let units = world(vec![CommRow { flags: 1, creature: 500, quest_delivered: OFFER, ..row(20) }]);
    units.apply(&message(20, false));
    units.set_clock(20_000);
    assert_eq!(units.communicator().ring, -5.0);
    assert_eq!(units.call_contact_target(None), Some((500, OFFER)));
    // An Achieved quest turned in by communicator comes first once the call has stopped ringing: 0x10000 asks for a row
    // that delivers it.
    accept(&units, TURN_IN, 0);
    set_state(&units, TURN_IN, 2);
    assert_eq!(units.call_contact_target(None), None);
    // The dead take no calls.
    set_state(&units, TURN_IN, 3);
    units.update(PLAYER, |u| u.dead = true);
    assert_eq!(units.call_contact_target(None), None);
    units.update(PLAYER, |u| u.dead = false);
    // Taking the quest prunes its call and tells the Datachron that none is left.
    drop(units.drain_ui_events());
    set_state(&units, OFFER, 1);
    assert!(units.communicator().pending.is_empty());
    let update = ("Communicator_UpdateCallback".to_string(), vec![EventArg::Int(0), EventArg::Bool(false)]);
    let fired = events(&units);
    assert_eq!(fired.first(), Some(&update));
    assert_eq!(fired.last().map(|e| e.0.as_str()), Some("QuestStateChanged"));
    assert_eq!(units.call_contact_target(None), None);
}

#[test]
fn a_turn_in_by_communicator_needs_a_row_that_delivers_it() {
    let units = world(vec![CommRow { flags: 1, creature: 600, quest_delivered: TURN_IN, world: 99, ..row(20) }]);
    accept(&units, TURN_IN, 0);
    assert_eq!(units.call_contact_target(Some(TURN_IN)), None);
    // The row's own conditions (another world here) do not matter.
    set_state(&units, TURN_IN, 2);
    assert_eq!(units.call_contact_target(Some(TURN_IN)), Some((600, TURN_IN)));
    assert_eq!(units.call_contact_target(None), Some((600, TURN_IN)));
}

#[test]
fn a_remembered_call_that_is_no_longer_offered_is_withdrawn() {
    let units = world(Vec::new());
    let remembered = |state| {
        let inactive = openstar_lua::openstar_wire::QuestInitInactive { quest_id: OFFER as u16, state };
        units.apply(&AnyMessage::QuestInit(QuestInit { inactive: vec![inactive], ..Default::default() }));
        units.drain_requests()
    };
    assert!(remembered(5).is_empty());
    // Without a player nothing is offered (`FUN_140552550` gives 1).
    units.set_player(None);
    let withdrawn = ClientRequest::QuestMentioned(QuestMentioned { quest_id: OFFER as u16, mentioned: false });
    assert_eq!(remembered(5), [withdrawn]);
    // An Ignored one is left alone.
    assert!(remembered(7).is_empty());
}
