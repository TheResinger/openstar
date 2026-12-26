//! The dialog behind `DialogSys` (`crate::dialog`): a communicator call opening it, the response lists, accepting,
//! completing with a reward, declining, more info, `GetNPCText`, and an NPC dialog from 0x0357.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::communicator::{CommRow, CommunicatorData, CommunicatorLib};
use openstar_lua::dialog::{DialogData, QuestDialogText};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CommunicatorMessage, DialogOpened, DialogStart, ItemLocation, QuestAccept, QuestComplete, QuestInit,
    QuestInitActive, QuestState,
};
use openstar_lua::quest_log::{QuestData, QuestRewardRow, QuestRow};
use openstar_lua::sound::{SoundRequest, Speaker};
use openstar_lua::{ClientRequest, DialogSysLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const NPC: u32 = 2;
/// Offered by communicator (`Quest2.flags` 0x4) by creature 500, with two more-info lines.
const OFFER: u32 = 10;
/// Turned in by communicator (0x8) to creature 600, with two choice rewards.
const TURN_IN: u32 = 11;
/// A second quest creature 500 gives.
const OTHER: u32 = 12;
/// More info that can be chosen in any order (0x20000).
const ANY_INFO: u32 = 13;

fn text_of(id: u32) -> Option<String> {
    Some(
        match id {
            100 => "Come see me, $n(target).",
            101 => "Offer title",
            102 => "Will you help?",
            103 => "Thanks!",
            104 => "Tell me more",
            105 => "Tell me even more",
            106 => "Here is more.",
            107 => "And more.",
            108 => "",
            110 => "Turn-in title",
            111 => "Take your pick.",
            112 => "I'll take it",
            120 => "Other title",
            0x50c7 => "Goodbye",
            0x5d9e => "Not now",
            _ => return None,
        }
        .to_string(),
    )
}

fn store() -> Units {
    let mut quests = QuestData::default();
    quests.quests.insert(OFFER, QuestRow { flags: 0x4, ..QuestRow::default() });
    quests.quests.insert(TURN_IN, QuestRow { flags: 0x8, ..QuestRow::default() });
    quests.quests.insert(OTHER, QuestRow::default());
    quests.quests.insert(ANY_INFO, QuestRow { flags: 0x2_0004, ..QuestRow::default() });
    let choice = |id| QuestRewardRow { id, kind: 3, object: 1, amount: 5, flags: 1 };
    quests.rewards.insert(TURN_IN, vec![choice(70), choice(71)]);
    let rows = [CommRow {
        id: 20,
        text: "Come see me, Tester.".into(),
        text_id: 100,
        flags: 1,
        creature: 500,
        quest_delivered: OFFER,
        ..CommRow::default()
    }];
    let givers = HashMap::from([(OFFER, vec![500]), (OTHER, vec![500]), (ANY_INFO, vec![700])]);
    let receivers = HashMap::from([(TURN_IN, vec![600])]);
    let mut dialog = DialogData::default();
    let mut offer = QuestDialogText { title: 101, more_info_say: [104, 105, 0, 0, 0], ..QuestDialogText::default() };
    offer.vo_texts[0] = 102;
    offer.vo_texts[1] = 103;
    offer.vo_texts[8] = 106;
    offer.vo_texts[9] = 107;
    // A text that is empty ends the more-info rows.
    offer.vo_texts[10] = 108;
    offer.vo_texts[11] = 107;
    dialog.quests.insert(OFFER, offer);
    dialog.quests.insert(ANY_INFO, offer);
    dialog.quests.insert(TURN_IN, QuestDialogText { title: 110, complete_response: 112, ..QuestDialogText::default() });
    dialog.quests.insert(OTHER, QuestDialogText { title: 120, ..QuestDialogText::default() });
    dialog.vo.insert(102, 4242);
    dialog.vo.insert(103, 4343);
    dialog.text = Some(std::sync::Arc::new(text_of));
    let units = Units::new(Formulas::from_rows([]))
        .with_quest_data(quests)
        .with_communicator(CommunicatorData::new(rows, givers, receivers))
        .with_dialog_data(dialog);
    units.insert(PLAYER, UnitState { kind: 20, level: 10, name: "Tester".into(), ..Default::default() });
    units.set_player(Some(PLAYER));
    units.insert(NPC, UnitState { kind: 1, creature_id: 500, ..Default::default() });
    drop(units.drain_ui_events());
    units
}

/// Records each `Dialog_ShowState` as "state:quest:npc text:response types", each `Dialog_Close` as "close" and
/// each `Dialog_ResponseText` as "said:text", in the global `Log`.
const RECORD: &str = "require 'DialogSys' require 'CommunicatorLib' Log = {} Obj = {} \
     local function types(q) local out = {} for _, r in ipairs(DialogSys.GetResponses(q) or {}) do \
         out[#out + 1] = r:GetType() end return table.concat(out, ',') end \
     function Obj:OnShow(eState, que) local q = que and que:GetId() or 0 local cd = DialogSys.GetNPCText(q) Cd = cd \
         Log[#Log + 1] = eState .. ':' .. q .. ':' .. (cd and cd:GetText() or 'nil') .. ':' .. types(q) end \
     function Obj:OnClose() Log[#Log + 1] = 'close' end \
     function Obj:OnSaid(s) Log[#Log + 1] = 'said:' .. s end \
     Apollo.RegisterEventHandler('Dialog_ShowState', 'OnShow', Obj) \
     Apollo.RegisterEventHandler('Dialog_Close', 'OnClose', Obj) \
     Apollo.RegisterEventHandler('Dialog_ResponseText', 'OnSaid', Obj) \
     function Pick(nType, nIdx) local q = DialogSys.GetState() == 1 and 0 or Quest \
         for _, r in ipairs(DialogSys.GetResponses(q)) do \
             if r:GetType() == nType and (nIdx == nil or r:GetRewardId() == nIdx) then \
                 if r:GetQuestId() ~= 0 then Quest = r:GetQuestId() end r:Select() return true end end \
         return false end";

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(DialogSysLib).unwrap();
    rt.register(CommunicatorLib).unwrap();
    rt.eval("t", RECORD).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

/// The log since the last call.
fn log(rt: &LuaRuntime) -> Vec<String> {
    let out = rt.eval("t", "local l = Log Log = {} return table.concat(l, '|')").unwrap();
    match out.iter().next() {
        Some(mlua::Value::String(s)) if !s.to_str().unwrap().is_empty() => {
            s.to_str().unwrap().split('|').map(str::to_string).collect()
        }
        _ => Vec::new(),
    }
}

fn set_state(units: &Units, quest: u32, state: u32) {
    let m = QuestState { quest_id: quest as u16, state, dynamic_objective_id: 0 };
    assert!(units.apply(&AnyMessage::QuestState(m)));
}

/// The offer's call (0x0757 row 20), which mentions it, then `CallbackLastContact`.
fn call_offer(rt: &LuaRuntime, units: &Units) {
    let m = CommunicatorMessage { communicator_message_id: 20, skip_if_shown: false };
    assert!(units.apply(&AnyMessage::CommunicatorMessage(m)));
    drop(units.drain_requests());
    rt.fire_unit_events();
    rt.eval("t", "CommunicatorLib.CallbackLastContact()").unwrap();
}

#[test]
fn comm_call_opens_the_dialog_and_accept_sends_quest_accept() {
    let (rt, units) = runtime(store());
    assert_eq!(eval(&rt, "return DialogSys.GetNPCText(), CommunicatorLib.IsVisible()"), ["Nil", "Boolean(false)"]);
    call_offer(&rt, &units);
    // TopicChoice: the offer and the Goodbye; the greeting is the call's row text. No message is sent.
    assert_eq!(log(&rt), ["1:0:Come see me, Tester.:6,9"]);
    assert!(units.drain_requests().is_empty());
    assert_eq!(
        eval(&rt, "return DialogSys.GetCommCreatureId(), CommunicatorLib.IsVisible(), DialogSys.GetState()"),
        ["Integer(500)", "Boolean(true)", "Integer(1)"]
    );
    assert_eq!(units.communicator().ring, 0.0);
    // The offer: accept, the first more-info line only, decline.
    assert_eq!(eval(&rt, "return Pick(6)"), ["Boolean(true)"]);
    assert_eq!(log(&rt), ["said:Offer title", "2:10:Will you help?:11,13,9"]);
    assert_eq!(
        eval(
            &rt,
            "local r = DialogSys.GetResponses(10) \
             return r[1]:GetText(), r[2]:GetText(), r[3]:GetText(), DialogSys.GetNPCText(10), Cd:HasVO(), \
             DialogSys.GetViewableQuest(10):GetId(), r[1] == r[1], r[1] == r[2]"
        ),
        // The accept response falls back on text 0x50cf, which this test's texts lack.
        [
            r#"String("")"#,
            r#"String("Tell me more")"#,
            r#"String("Not now")"#,
            // The text is there only while `Dialog_ShowState` fires. A quest that is looked at has no voice.
            "Nil",
            "Boolean(false)",
            "Integer(10)",
            "Boolean(true)",
            "Boolean(false)",
        ]
    );
    assert_eq!(eval(&rt, "return Pick(11)"), ["Boolean(true)"]);
    // Accepting sends 0x035B with no giver item and leaves the state; the NPC text is the accept line.
    let giver_item = ItemLocation { location: 300, slot: 0xFFFF_FFFF };
    let accept = QuestAccept { giver_item, quest_id: OFFER as u16 };
    assert_eq!(units.drain_requests(), [ClientRequest::QuestAccept(accept)]);
    assert_eq!(log(&rt), ["said:"]);
    assert_eq!(
        eval(&rt, "return DialogSys.GetState(), DialogSys.GetNPCText(10):GetText()"),
        ["Integer(2)", r#"String("Thanks!")"#]
    );
    // The server's 0x035C: nothing is left to talk about, so the dialog closes.
    set_state(&units, OFFER, 1);
    rt.fire_unit_events();
    assert_eq!(log(&rt), ["close"]);
    assert_eq!(
        eval(&rt, "return DialogSys.GetState(), CommunicatorLib.IsVisible()"),
        ["Integer(0)", "Boolean(false)"]
    );
    // The accept line is said as a call, with its voice where the host plays them.
    units.drain_context_sounds();
    let call = units.communicator().spam.last().cloned().unwrap();
    assert_eq!((call.text.as_str(), call.vo), ("Thanks!", 4343));
    let play = format!("return CommunicatorLib.PlaySpamVO({})", call.seq);
    assert_eq!(eval(&rt, &play), ["Boolean(false)"]);
    units.set_voices(true);
    assert_eq!(eval(&rt, &play), ["Boolean(true)"]);
    let speaker = Speaker::Communicator { spam: true };
    assert_eq!(units.drain_context_sounds(), [SoundRequest::Voice { speaker, event: 4343 }]);
}

#[test]
fn complete_with_a_reward_sends_quest_complete_by_communicator() {
    let (rt, units) = runtime(store());
    let active = QuestInitActive { quest_id: TURN_IN as u16, state: 2, ..Default::default() };
    assert!(units.apply(&AnyMessage::QuestInit(QuestInit { active: vec![active], ..Default::default() })));
    rt.fire_unit_events();
    rt.eval("t", "CommunicatorLib.CallContact(nil)").unwrap();
    // CallContact without a quest takes the Achieved quest that can be turned in remotely.
    assert_eq!(log(&rt), ["1:0:nil:7,9"]);
    assert_eq!(eval(&rt, "return DialogSys.GetCommCreatureId()"), ["Integer(600)"]);
    assert_eq!(eval(&rt, "return Pick(7)"), ["Boolean(true)"]);
    assert_eq!(log(&rt), ["said:Turn-in title", "3:11:nil:10,10,9"]);
    assert_eq!(eval(&rt, "return DialogSys.GetResponseText()"), [r#"String("I'll take it")"#]);
    assert_eq!(eval(&rt, "return Pick(10, 71)"), ["Boolean(true)"]);
    let m = QuestComplete { quest_id: TURN_IN as u16, reward_id: 71, by_communicator: true };
    assert_eq!(units.drain_requests(), [ClientRequest::QuestComplete(m)]);
}

#[test]
fn decline_closes_or_goes_back_to_topic_choice() {
    // A communicator call has only its quest: declining closes.
    let (rt, units) = runtime(store());
    call_offer(&rt, &units);
    log(&rt);
    rt.eval("t", "Pick(6)").unwrap();
    log(&rt);
    assert_eq!(eval(&rt, "return Pick(9)"), ["Boolean(true)"]);
    assert_eq!(log(&rt), ["said:Not now", "close"]);
    assert!(units.drain_requests().is_empty());

    // An NPC giving two quests: 0x0357 opens with both and sends 0x0356; declining goes back to the topics.
    let (rt, units) = runtime(store());
    assert!(units.apply(&AnyMessage::DialogStart(DialogStart { unit_id: NPC, unknown_4: false })));
    assert_eq!(units.drain_requests(), [ClientRequest::DialogOpened(DialogOpened {})]);
    rt.fire_unit_events();
    assert_eq!(log(&rt), ["1:0:nil:6,6,9"]);
    assert_eq!(eval(&rt, "return DialogSys.GetNPC() ~= nil, DialogSys.GetCommCreatureId()"), ["Boolean(true)"]);
    rt.eval("t", "Pick(6)").unwrap();
    log(&rt);
    rt.eval("t", "Pick(9)").unwrap();
    assert_eq!(log(&rt), ["said:Not now", "1:0:nil:6,6,9"]);
    // Goodbye from the topics closes.
    rt.eval("t", "Pick(9)").unwrap();
    assert_eq!(log(&rt), ["said:Goodbye", "close"]);
    assert_eq!(eval(&rt, "return DialogSys.GetState(), DialogSys.GetNPC()"), ["Integer(0)"]);
}

#[test]
fn more_info_steps_through_the_lines() {
    let (rt, units) = runtime(store());
    call_offer(&rt, &units);
    rt.eval("t", "Pick(6)").unwrap();
    log(&rt);
    // The first line: its text shows with the event, then is cleared; the next line is offered.
    assert_eq!(eval(&rt, "return Pick(13)"), ["Boolean(true)"]);
    assert_eq!(log(&rt), ["said:Tell me more", "2:10:Here is more.:11,13,9"]);
    assert_eq!(
        eval(&rt, "return DialogSys.GetNPCText(10), DialogSys.GetResponses(10)[2]:GetText()"),
        ["Nil", r#"String("Tell me even more")"#]
    );
    rt.eval("t", "Pick(13)").unwrap();
    assert_eq!(log(&rt), ["said:Tell me even more", "2:10:And more.:11,9"]);

    // A quest whose lines can be chosen in any order lists them all, and jumps to the one chosen.
    let (rt, units) = runtime(store());
    units.insert(3, UnitState { kind: 1, creature_id: 700, ..Default::default() });
    units.apply(&AnyMessage::DialogStart(DialogStart { unit_id: 3, unknown_4: false }));
    rt.fire_unit_events();
    rt.eval("t", "Pick(6)").unwrap();
    assert_eq!(log(&rt), ["1:0:nil:6,9", "said:Offer title", "2:13:Will you help?:11,13,13,9"]);
    rt.eval(
        "t",
        "for _, r in ipairs(DialogSys.GetResponses(13)) do \
             if r:GetText() == 'Tell me even more' then r:Select() end end",
    )
    .unwrap();
    assert_eq!(log(&rt), ["said:Tell me even more", "2:13:And more.:11,13,13,9"]);
}

#[test]
fn npc_text_is_nil_without_a_dialog_and_select_needs_the_current_list() {
    let (rt, units) = runtime(store());
    assert_eq!(eval(&rt, "return DialogSys.GetNPCText(10)"), ["Nil"]);
    call_offer(&rt, &units);
    log(&rt);
    // A response kept from TopicChoice does nothing once the state has moved on.
    rt.eval("t", "Old = DialogSys.GetResponses(0)[1] Old:Select() Old:Select()").unwrap();
    assert_eq!(log(&rt), ["said:Offer title", "2:10:Will you help?:11,13,9"]);
    // CommunicatorLib.Close ends the dialog.
    rt.eval("t", "CommunicatorLib.Close()").unwrap();
    assert_eq!(log(&rt), ["close"]);
    assert_eq!(
        eval(&rt, "return DialogSys.GetNPCText(10), select('#', DialogSys.GetResponses(10))"),
        ["Nil", "Integer(0)"]
    );
}

#[test]
fn is_knows_the_dialog_objects() {
    let (mut rt, units) = runtime(store());
    rt.register_catalog().unwrap();
    call_offer(&rt, &units);
    assert_eq!(
        eval(
            &rt,
            "require 'DialogResponse' require 'CommDialog' \
             local r, cd = DialogSys.GetResponses(0)[1], DialogSys.GetNPCText(0) \
             return DialogResponse.is(r), CommDialog.is(cd), DialogResponse.is(cd), CommDialog.is({}), \
             DialogResponse.DialogResponseType_ViewQuestAccept == r:GetType()"
        ),
        ["Boolean(true)", "Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(true)"]
    );
}

/// The NPC dialog of creature 500, which offers [`OFFER`] and [`OTHER`].
fn talk(rt: &LuaRuntime, units: &Units) {
    assert!(units.apply(&AnyMessage::DialogStart(DialogStart { unit_id: NPC, unknown_4: false })));
    rt.fire_unit_events();
    drop(units.drain_requests());
    log(rt);
}

/// The chat lines queued, as (channel, text).
fn chat_lines(units: &Units) -> Vec<String> {
    units.drain_ui_events().iter().filter(|e| e.name == "ChatMessage").map(|e| format!("{:?}", e.args)).collect()
}

#[test]
fn an_accepted_quest_closes_the_dialog_once_nothing_is_left_to_offer() {
    let (rt, units) = runtime(store());
    talk(&rt, &units);
    eval(&rt, "Pick(6)");
    let quest = eval(&rt, "return Quest")[0].clone();
    eval(&rt, "Pick(11)");
    log(&rt);
    // The other quest is still offered: back to the topics.
    let (first, second) = if quest == format!("Integer({OFFER})") { (OFFER, OTHER) } else { (OTHER, OFFER) };
    set_state(&units, first, 1);
    rt.fire_unit_events();
    assert!(log(&rt)[0].starts_with("1:0:"));
    eval(&rt, "Pick(6)");
    eval(&rt, "Pick(11)");
    log(&rt);
    set_state(&units, second, 1);
    rt.fire_unit_events();
    // Both are in progress, which does not keep it open.
    assert_eq!(log(&rt), ["close"]);
    assert_eq!(units.dialog_state(), 0);
}

#[test]
fn another_quests_state_leaves_the_dialog_alone() {
    let (rt, units) = runtime(store());
    talk(&rt, &units);
    set_state(&units, TURN_IN, 1);
    rt.fire_unit_events();
    assert_eq!(log(&rt), Vec::<String>::new());
    assert_eq!(units.dialog_state(), 1);
}

#[test]
fn the_npc_says_its_answer_as_the_dialog_closes_and_is_the_target_no_more() {
    let mut store = store();
    store.insert(NPC, UnitState { kind: 1, creature_id: 500, name: "Dorian".into(), ..Default::default() });
    store = store.with_chat_channels(vec![openstar_lua::chat::ChatChannelRow { id: 20, flags: 0x8, ..Default::default() }]);
    let (rt, units) = runtime(store);
    units.target_unit(NPC);
    talk(&rt, &units);
    set_state(&units, OTHER, 1);
    rt.fire_unit_events();
    eval(&rt, "Pick(6) Pick(11)");
    drop(units.drain_ui_events());
    set_state(&units, OFFER, 1);
    assert_eq!(units.player_target(), 0);
    let lines = chat_lines(&units);
    assert!(lines.len() == 1 && lines[0].contains("Thanks!") && lines[0].contains("Dorian"), "{lines:?}");
}
