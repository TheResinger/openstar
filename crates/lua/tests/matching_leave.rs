//! Leaving a match and the surrender vote (0x05DA, 0x05D3, 0x0621, 0x061F, 0x0623) and the matchmaking penalties
//! (0x05D9, 0x0436, `MatchMakingLib.GetPenalizedPartyMembers`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterIdentity, GroupInfo, GroupJoined, GroupMember, GroupMemberInfo, GroupMemberMatchPenalties,
    ItemCharacterIdentity, LeaveGame, MatchLeft, MatchVoteSurrenderBegin, MatchVoteSurrenderEnd,
    MatchVoteSurrenderInitiate, MatchVoteSurrenderResult, MatchingPenaltyUpdate, QueueState, WString,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, MatchMakingLib, MatchingGameLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let texts = HashMap::from([(0x6c, "Unknown".to_owned())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = "Me".to_owned();
    rt.register(GameLib::new(info)).unwrap();
    rt.register(MatchingGameLib).unwrap();
    rt.register(MatchMakingLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchingGameLib' require 'MatchMakingLib' Log = {} Obj = {} \
         for _, e in ipairs({'MatchVoteSurrenderBegin', 'MatchVoteSurrenderEnd', 'MatchingPenaltyUpdated', \
         'MatchLeft'}) do \
           Obj['On' .. e] = function() Log[#Log + 1] = e end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ' ') Log = {} return s")
}

fn current_match(units: &Units, current: u8) {
    let m = QueueState { update_code: 2, current_match_type: current, role_check_type: 16, ..Default::default() };
    units.apply(&AnyMessage::QueueState(m));
}

fn surrender() -> ClientRequest {
    ClientRequest::MatchVoteSurrenderInitiate(MatchVoteSurrenderInitiate {})
}

#[test]
fn leave_game_needs_a_current_match() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return MatchingGameLib.LeaveGame()"), "");
    assert!(units.drain_requests().is_empty());
    current_match(&units, 1);
    eval(&rt, "MatchingGameLib.LeaveGame()");
    assert_eq!(units.drain_requests(), [ClientRequest::LeaveGame(LeaveGame {})]);
}

#[test]
fn surrender_needs_a_surrenderable_match_and_no_vote() {
    let (rt, units) = runtime();
    eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
    assert!(units.drain_requests().is_empty());
    // Battleground (0), Arena (3) and WorldStory (9) are outside the mask 0x116.
    for t in [0, 3, 9] {
        current_match(&units, t);
        eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
        assert!(units.drain_requests().is_empty(), "type {t}");
    }
    for t in [1, 2, 4, 8] {
        current_match(&units, t);
        eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
        assert_eq!(units.drain_requests(), [surrender()], "type {t}");
    }
    log(&rt);
    units.apply(&AnyMessage::MatchVoteSurrenderBegin(MatchVoteSurrenderBegin {}));
    assert_eq!(log(&rt), r#"String("MatchVoteSurrenderBegin")"#);
    assert_eq!(eval(&rt, "return MatchingGameLib.IsVoteSurrenderActive()"), "Boolean(true)");
    eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::MatchVoteSurrenderEnd(MatchVoteSurrenderEnd {}));
    assert_eq!(log(&rt), r#"String("MatchVoteSurrenderEnd")"#);
    assert_eq!(eval(&rt, "return MatchingGameLib.IsVoteSurrenderActive()"), "Boolean(false)");
    eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
    assert_eq!(units.drain_requests(), [surrender()]);
}

#[test]
fn surrender_cooldown_holds_the_request_back() {
    let (rt, units) = runtime();
    current_match(&units, 1);
    units.set_clock(1_000);
    // A result without a cooldown code stores nothing.
    units.apply(&AnyMessage::MatchVoteSurrenderResult(MatchVoteSurrenderResult { result_code: 5, cooldown_ms: 9_000 }));
    assert_eq!(units.matching().surrender_cooldown.ms, 0);
    units.apply(&AnyMessage::MatchVoteSurrenderResult(MatchVoteSurrenderResult { result_code: 30, cooldown_ms: 5_000 }));
    let c = units.matching().surrender_cooldown;
    assert_eq!((c.result, c.start, c.ms), (30, 1_000, 5_000));
    units.set_clock(3_000);
    eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
    assert!(units.drain_requests().is_empty());
    // The replay stores the time left from now: the cooldown still ends at 6000.
    let c = units.matching().surrender_cooldown;
    assert_eq!((c.result, c.start, c.ms), (30, 3_000, 3_000));
    units.set_clock(6_000);
    eval(&rt, "MatchingGameLib.InitiateVoteToSurrender()");
    assert_eq!(units.drain_requests(), [surrender()]);
}

#[test]
fn leaving_the_match_ends_the_vote() {
    let (rt, units) = runtime();
    current_match(&units, 2);
    units.apply(&AnyMessage::MatchVoteSurrenderBegin(MatchVoteSurrenderBegin {}));
    units.apply(&AnyMessage::MatchVoteSurrenderResult(MatchVoteSurrenderResult { result_code: 31, cooldown_ms: 5_000 }));
    units.apply(&AnyMessage::MatchLeft(MatchLeft::default()));
    log(&rt);
    assert_eq!(eval(&rt, "return MatchingGameLib.IsVoteSurrenderActive()"), "Boolean(false)");
    assert_eq!(units.matching().surrender_cooldown.ms, 0);
}

fn who(id: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: 1, character_id: id }
}

fn member(id: u64, name: &str) -> GroupMember {
    GroupMember {
        identity: who(id),
        info: GroupMemberInfo { name: WString::from(name), ..Default::default() },
        ..Default::default()
    }
}

fn join(units: &Units, id: u64, flags: u32) {
    let group = GroupInfo {
        group_id: id,
        flags,
        max_size: 5,
        members: vec![member(1, "Me"), member(2, "Bob"), member(3, ""), member(4, "Ann")],
        leader: who(1),
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
}

fn member_penalty(units: &Units, group: u64, id: u64, kind: usize, ms: u32) {
    let mut penalties_ms = [0; 16];
    penalties_ms[kind] = ms;
    let member = ItemCharacterIdentity { realm_id: 1, character_id: id };
    let m = GroupMemberMatchPenalties { group_id: group, unknown_08: 0, member, penalties_ms };
    units.apply(&AnyMessage::GroupMemberMatchPenalties(m));
}

const PENALIZED: &str = "local t = MatchMakingLib.GetPenalizedPartyMembers(1) \
     return tostring(t.bSelfPenalized), table.concat(t.arPenalized, ','), t.fPenaltyDuration";

#[test]
fn penalized_party_members() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, PENALIZED), r#"String("nil") String("") Integer(0)"#);
    assert_eq!(eval(&rt, "return MatchMakingLib.GetPenalizedPartyMembers(16)"), "Nil");
    let mut penalty_durations_ms = [0; 16];
    penalty_durations_ms[1] = 2_000;
    units.apply(&AnyMessage::MatchingPenaltyUpdate(MatchingPenaltyUpdate { penalty_durations_ms }));
    assert_eq!(log(&rt), r#"String("MatchingPenaltyUpdated")"#);
    assert_eq!(eval(&rt, PENALIZED), r#"String("true") String("Me") Integer(2)"#);
    // Members of the open-world group, by the group's member order; an unknown name is text 0x6c.
    join(&units, 7, 1);
    member_penalty(&units, 7, 4, 1, 4_500);
    member_penalty(&units, 7, 3, 1, 1_000);
    member_penalty(&units, 7, 2, 2, 9_000);
    member_penalty(&units, 7, 9, 1, 9_000);
    assert_eq!(log(&rt), r#"String("MatchingPenaltyUpdated MatchingPenaltyUpdated MatchingPenaltyUpdated")"#);
    assert_eq!(eval(&rt, PENALIZED), r#"String("true") String("Me,Unknown,Ann") Number(4.5)"#);
    // An instance group stows the open-world one, which is still read from the secondary slot.
    join(&units, 8, 0);
    assert_eq!(eval(&rt, PENALIZED), r#"String("true") String("Me,Unknown,Ann") Number(4.5)"#);
    // Without a penalty of its own the player is not listed.
    units.apply(&AnyMessage::MatchingPenaltyUpdate(MatchingPenaltyUpdate { penalty_durations_ms: [0; 16] }));
    assert_eq!(eval(&rt, PENALIZED), r#"String("nil") String("Unknown,Ann") Number(4.5)"#);
}
