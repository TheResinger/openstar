//! The rest of `MatchingGameLib` / `MatchMakingLib`: the current match's entry, the pending info, the group queue
//! checks, eligible roles and the role check's answers (0x05B2), `LeaveAllQueues` (0x05B4), `TransferIntoMatch`
//! (0x0606), the queue results' texts, the replacement search (0x05F2 / 0x0604, 0x05D5 / 0x0602), the vote kick
//! (0x0614 and its ends, 0x05D1 / 0x0617), the surrender ballot (0x0624) and the Warplot plugs (0x0958).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::content_finder::{ContentFinderData, MatchingGameMapRow, MatchingGameTypeRow};
use openstar_lua::matching::QUEUE_RESULT_TEXTS;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterIdentity, GroupInfo, GroupJoined, GroupMember, ItemCharacterIdentity, LeaveAllQueues,
    LookForMatchReplacements, MatchCastVoteKick, MatchCastVoteSurrender, MatchJoined, MatchLeft,
    MatchLookingForReplacements, MatchReady, MatchStoppedLookingForReplacements, MatchVoteKickBegin,
    MatchVoteKickCanceled, MatchVoteKickFailed, MatchVoteKickInitiate, MatchVoteKickSucceeded,
    MatchVoteSurrenderBegin, MatchingRoleCheckResponse, PendingMemberUpdate, QueueJoined, QueueState,
    StopLookingForMatchReplacements, TransferIntoMatch, WarplotBattleStateUpdate, WarplotPlugStateEntry,
};
use openstar_lua::{ClientRequest, LuaRuntime, MatchMakingLib, MatchingGameLib, UnitState, Units};

const PLAYER: u32 = 0x10;

fn game_type(id: u32, match_type: u32, team_size: u32) -> MatchingGameTypeRow {
    MatchingGameTypeRow {
        id,
        name: format!("Type{id}"),
        description: String::new(),
        match_type,
        flags: 1,
        team_size,
        min_level: 1,
        max_level: 50,
    }
}

fn map(id: u32, game_type_id: u32) -> MatchingGameMapRow {
    MatchingGameMapRow {
        id,
        flags: 1,
        name: format!("Map{id}"),
        description: String::new(),
        game_type_id,
        world_id: 1000 + id,
        recommended_item_level: 0,
        prerequisite_id: 0,
        ..Default::default()
    }
}

/// Map 70 a Dungeon (team 5), 71 a WorldStory (team 5), 72 a Battleground (team 10), 73 an Arena (team 3), 74 a map
/// whose game type is missing.
fn data() -> ContentFinderData {
    let types = [game_type(1, 1, 5), game_type(2, 9, 5), game_type(3, 0, 10), game_type(4, 3, 3)];
    ContentFinderData {
        maps: vec![map(70, 1), map(71, 2), map(72, 3), map(73, 4), map(74, 99)],
        types: types.into_iter().map(|t| (t.id, t)).collect(),
        ..Default::default()
    }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let texts: HashMap<u32, String> = QUEUE_RESULT_TEXTS.iter().map(|&id| (id, format!("T{id:x}"))).collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts).with_content_finder(data()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MatchingGameLib).unwrap();
    rt.register(MatchMakingLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchingGameLib' require 'MatchMakingLib' Log = {} Obj = {} \
         for _, e in ipairs({'MatchLookingForReplacements', 'MatchStoppedLookingForReplacements', \
         'MatchVoteKickBegin', 'MatchVoteKickEnd', 'WarplotBattleStateChanged'}) do \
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

fn player(units: &Units, class_id: u32) {
    units.insert(PLAYER, UnitState { class_id, character: Some((1, 1)), ..UnitState::default() });
    units.set_player(Some(PLAYER));
}

fn who(id: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: 1, character_id: id }
}

fn item_who(id: u64) -> ItemCharacterIdentity {
    ItemCharacterIdentity { realm_id: 1, character_id: id }
}

/// A group with the player (1) and members 2..=`count`, led by `leader`.
fn join(units: &Units, flags: u32, count: u64, leader: u64) {
    let group = GroupInfo {
        group_id: 9,
        flags,
        max_size: 5,
        members: (1..=count).map(|id| GroupMember { identity: who(id), ..Default::default() }).collect(),
        leader: who(leader),
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
}

/// 0x05E3 with the match type (a change of type leaves the old match), then 0x05C6 with the map.
fn current_match(units: &Units, game_map_id: u32, match_type: u8) {
    let m = QueueState { update_code: 2, current_match_type: match_type, role_check_type: 16, ..Default::default() };
    units.apply(&AnyMessage::QueueState(m));
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: game_map_id.try_into().unwrap() }));
}

fn queue(units: &Units, match_type: u8, as_group: bool) {
    let m = QueueJoined { match_type, as_group, ..Default::default() };
    units.apply(&AnyMessage::QueueJoined(m));
}

#[test]
fn selected_entry_is_the_current_match() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return MatchMakingLib.GetSelectedEntry(), MatchingGameLib.GetQueueEntry()"), "Nil Nil");
    current_match(&units, 70, 1);
    assert_eq!(
        eval(
            &rt,
            "return MatchMakingLib.GetSelectedEntry():GetInfo().strName, \
             MatchingGameLib.GetQueueEntry():GetInfo().eMatchType"
        ),
        r#"String("Map70") Integer(1)"#
    );
    // A map whose game type row is missing gives nil.
    current_match(&units, 74, 1);
    assert_eq!(eval(&rt, "return MatchMakingLib.GetSelectedEntry()"), "Nil");
}

#[test]
fn pending_info_counts_allies_and_enemies() {
    let (rt, units) = runtime();
    const INFO: &str = "local t = MatchingGameLib.GetPendingInfo() \
         return t.eMatchType, t.nAcceptedAllies, t.nTotalAllies, t.nAcceptedEnemies, t.nTotalEnemies";
    assert_eq!(eval(&rt, INFO), "Integer(16) Integer(0) Integer(0) Integer(0) Integer(0)");
    units.apply(&AnyMessage::MatchReady(MatchReady { match_type: 0, allies_pending: 5, enemies_pending: 4 }));
    units.apply(&AnyMessage::PendingMemberUpdate(PendingMemberUpdate { is_ally: true }));
    units.apply(&AnyMessage::PendingMemberUpdate(PendingMemberUpdate { is_ally: false }));
    units.apply(&AnyMessage::PendingMemberUpdate(PendingMemberUpdate { is_ally: false }));
    assert_eq!(eval(&rt, INFO), "Integer(0) Integer(1) Integer(5) Integer(2) Integer(4)");
}

#[test]
fn group_queue_checks_need_the_leader() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return MatchMakingLib.CanQueueAsGroup()"), "Boolean(false)");
    join(&units, 1, 3, 2);
    assert_eq!(eval(&rt, "return MatchMakingLib.CanQueueAsGroup()"), "Boolean(false)");
    join(&units, 0, 3, 1);
    assert_eq!(eval(&rt, "return MatchMakingLib.CanQueueAsGroup()"), "Boolean(true)");
    // A current match blocks it until it finishes.
    current_match(&units, 70, 1);
    assert_eq!(eval(&rt, "return MatchMakingLib.CanQueueAsGroup()"), "Boolean(false)");
    units.apply(&AnyMessage::MatchFinished(Default::default()));
    assert_eq!(eval(&rt, "return MatchMakingLib.CanQueueAsGroup()"), "Boolean(true)");

    // Leaving a queue as a group: the type's entry must be a group one, with no pending game.
    assert_eq!(eval(&rt, "return MatchMakingLib.CanLeaveQueueAsGroup(1)"), "Boolean(false)");
    queue(&units, 1, true);
    queue(&units, 8, false);
    assert_eq!(
        eval(&rt, "return MatchMakingLib.CanLeaveQueueAsGroup(1), MatchMakingLib.CanLeaveQueueAsGroup('1'), \
                   MatchMakingLib.CanLeaveQueueAsGroup(8), MatchMakingLib.CanLeaveQueueAsGroup()"),
        "Boolean(true) Boolean(true) Boolean(false) Boolean(false)"
    );
    units.apply(&AnyMessage::MatchReady(MatchReady { match_type: 1, allies_pending: 5, enemies_pending: 0 }));
    assert_eq!(eval(&rt, "return MatchMakingLib.CanLeaveQueueAsGroup(1)"), "Boolean(false)");
    units.apply(&AnyMessage::MatchReadyCancel(Default::default()));
    assert_eq!(eval(&rt, "return MatchMakingLib.CanLeaveQueueAsGroup(1)"), "Boolean(true)");
    join(&units, 0, 3, 2);
    assert_eq!(eval(&rt, "return MatchMakingLib.CanLeaveQueueAsGroup(1)"), "Boolean(false)");
}

fn response(m: MatchingRoleCheckResponse) -> ClientRequest {
    ClientRequest::MatchingRoleCheckResponse(m)
}

#[test]
fn eligible_roles_and_the_role_check() {
    let (rt, units) = runtime();
    const ROLES: &str = "return table.concat(MatchMakingLib.GetEligibleRoles(), ',')";
    assert_eq!(eval(&rt, ROLES), r#"String("")"#);
    for (class, roles) in [(1, "0,2"), (2, "0,2"), (5, "0,2"), (3, "1,2"), (4, "1,2"), (7, "1,2"), (6, "")] {
        player(&units, class);
        assert_eq!(eval(&rt, ROLES), format!("String(\"{roles}\")"), "class {class}");
    }
    // A Warrior asking for every role gets Tank and DPS; the role check's type comes from 0x05E3.
    player(&units, 1);
    let m = QueueState { update_code: 2, current_match_type: 16, role_check_type: 1, ..Default::default() };
    units.apply(&AnyMessage::QueueState(m));
    eval(&rt, "MatchingGameLib.ConfirmRole({0, 1, 2, 7}) MatchingGameLib.ConfirmRole(5)");
    eval(&rt, "MatchingGameLib.DeclineRoleCheck()");
    assert_eq!(
        units.drain_requests(),
        [
            response(MatchingRoleCheckResponse { role_check_type: 1, roles: 5, accept: true }),
            response(MatchingRoleCheckResponse { role_check_type: 1, roles: 0, accept: false }),
        ]
    );
}

#[test]
fn leave_all_queues_and_transfer() {
    let (rt, units) = runtime();
    eval(&rt, "MatchMakingLib.LeaveAllQueues() MatchingGameLib.TransferIntoMatch()");
    assert!(units.drain_requests().is_empty());
    queue(&units, 1, false);
    eval(&rt, "MatchMakingLib.LeaveAllQueues()");
    assert_eq!(units.drain_requests(), [ClientRequest::LeaveAllQueues(LeaveAllQueues {})]);
    // Dungeon and WorldStory have behavior flag 0x001; Battleground does not.
    for (map, transfers) in [(70, true), (71, true), (72, false), (74, false)] {
        current_match(&units, map, 1);
        eval(&rt, "MatchingGameLib.TransferIntoMatch()");
        let sent = units.drain_requests() == [ClientRequest::TransferIntoMatch(TransferIntoMatch {})];
        assert_eq!(sent, transfers, "map {map}");
    }
}

#[test]
fn queue_result_strings() {
    let (rt, units) = runtime();
    let text = |result: i64| eval(&rt, &format!("return MatchMakingLib.GetMatchQueueResultString({result})"));
    assert_eq!(text(0), r#"String("")"#);
    assert_eq!(text(1), r#"String("T57ba6")"#);
    assert_eq!(text(6), r#"String("T4b85d")"#);
    assert_eq!(text(14), r#"String("T57ba9")"#);
    assert_eq!(text(11), r#"String("T57bbd")"#);
    assert_eq!(text(38), r#"String("T73ae7")"#);
    assert_eq!(text(51), r#"String("Tbb713")"#);
    for unlisted in [13, 20, 30, 50, 52, -1] {
        assert_eq!(text(unlisted), r#"String("")"#, "result {unlisted}");
    }
    // 29, 32, 33 and 35 follow the current match: PvP (0, 3..7) or not.
    assert_eq!(text(29), r#"String("T79245")"#);
    current_match(&units, 72, 0);
    assert_eq!(text(29), r#"String("T6bf3b")"#);
    assert_eq!(text(35), r#"String("T6d22c")"#);
    current_match(&units, 73, 7);
    assert_eq!(text(32), r#"String("T6bd51")"#);
    current_match(&units, 70, 8);
    assert_eq!(text(33), r#"String("T7924d")"#);
}

#[test]
fn replacements() {
    let (rt, units) = runtime();
    const CAN: &str = "return MatchingGameLib.CanLookForReplacements()";
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    // An open-world group (flag 0x1) cannot; a led instance group of 3 in a Dungeon (team 5) can.
    join(&units, 9, 3, 1);
    current_match(&units, 70, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    join(&units, 8, 3, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(true)");
    eval(&rt, "MatchingGameLib.LookForReplacements({0, 2, 3, 'x'}) MatchingGameLib.LookForReplacements()");
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::LookForMatchReplacements(LookForMatchReplacements { roles: 5 }),
            ClientRequest::LookForMatchReplacements(LookForMatchReplacements { roles: 0 }),
        ]
    );
    // A full group, another leader, or a type without the flag (WorldStory) cannot.
    join(&units, 8, 5, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    join(&units, 8, 3, 2);
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    join(&units, 8, 3, 1);
    current_match(&units, 71, 9);
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    current_match(&units, 70, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(true)");

    // The search: 0x05F2 starts it, which blocks a second one; stopping needs the leader.
    eval(&rt, "MatchingGameLib.StopLookingForReplacements()");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::MatchLookingForReplacements(MatchLookingForReplacements {}));
    assert_eq!(log(&rt), r#"String("MatchLookingForReplacements")"#);
    assert_eq!(eval(&rt, "return MatchingGameLib.IsLookingForReplacements()"), "Boolean(true)");
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    eval(&rt, "MatchingGameLib.StopLookingForReplacements()");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::StopLookingForMatchReplacements(StopLookingForMatchReplacements {})]
    );
    units.apply(&AnyMessage::MatchStoppedLookingForReplacements(MatchStoppedLookingForReplacements {}));
    assert_eq!(log(&rt), r#"String("MatchStoppedLookingForReplacements")"#);
    assert_eq!(eval(&rt, "return MatchingGameLib.IsLookingForReplacements()"), "Boolean(false)");
    // Leaving the match ends a search too.
    units.apply(&AnyMessage::MatchLookingForReplacements(MatchLookingForReplacements {}));
    units.apply(&AnyMessage::MatchLeft(MatchLeft::default()));
    assert_eq!(eval(&rt, "return MatchingGameLib.IsLookingForReplacements()"), "Boolean(false)");
}

#[test]
fn vote_kick() {
    let (rt, units) = runtime();
    player(&units, 1);
    const CAN: &str = "return MatchingGameLib.CanVoteKick(), MatchingGameLib.IsVoteKickActive()";
    assert_eq!(eval(&rt, CAN), "Boolean(false) Boolean(false)");
    join(&units, 8, 4, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(true) Boolean(false)");
    // Index 1 is the player (nothing sent), 2.. the others; 0 and past the end do nothing.
    eval(&rt, "MatchingGameLib.InitiateVoteToKick(1) MatchingGameLib.InitiateVoteToKick(0) \
               MatchingGameLib.InitiateVoteToKick(5) MatchingGameLib.InitiateVoteToKick()");
    assert!(units.drain_requests().is_empty());
    eval(&rt, "MatchingGameLib.InitiateVoteToKick(3)");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::MatchVoteKickInitiate(MatchVoteKickInitiate { target: item_who(3) })]
    );
    // The player's own vote leaves no target to vote on.
    units.apply(&AnyMessage::MatchVoteKickBegin(MatchVoteKickBegin { initiator: item_who(1), target: item_who(3) }));
    assert_eq!(eval(&rt, CAN), "Boolean(true) Boolean(false)");
    eval(&rt, "MatchingGameLib.CastVoteKick(true)");
    assert!(units.drain_requests().is_empty());
    // Another member's vote: the player may vote once.
    units.apply(&AnyMessage::MatchVoteKickBegin(MatchVoteKickBegin { initiator: item_who(2), target: item_who(4) }));
    assert_eq!(eval(&rt, CAN), "Boolean(false) Boolean(true)");
    eval(&rt, "MatchingGameLib.InitiateVoteToKick(2)");
    assert!(units.drain_requests().is_empty());
    eval(&rt, "MatchingGameLib.CastVoteKick(nil) MatchingGameLib.CastVoteKick(true)");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::MatchCastVoteKick(MatchCastVoteKick { target: item_who(4), vote_yes: false })]
    );
    assert_eq!(eval(&rt, CAN), "Boolean(true) Boolean(false)");
    // Each end message clears the target and fires MatchVoteKickEnd.
    for end in [
        AnyMessage::MatchVoteKickCanceled(MatchVoteKickCanceled {}),
        AnyMessage::MatchVoteKickFailed(MatchVoteKickFailed {}),
        AnyMessage::MatchVoteKickSucceeded(MatchVoteKickSucceeded {}),
    ] {
        units.apply(&AnyMessage::MatchVoteKickBegin(MatchVoteKickBegin { initiator: item_who(2), target: item_who(4) }));
        assert_eq!(eval(&rt, CAN), "Boolean(false) Boolean(true)");
        units.apply(&end);
        assert_eq!(log(&rt), r#"String("MatchVoteKickEnd")"#);
        assert_eq!(eval(&rt, CAN), "Boolean(true) Boolean(false)");
    }
    // A group without flag 0x8 cannot vote kick.
    join(&units, 0, 4, 1);
    assert_eq!(eval(&rt, CAN), "Boolean(false) Boolean(false)");
}

#[test]
fn surrender_ballot() {
    let (rt, units) = runtime();
    const CAN: &str = "return MatchingGameLib.CanVoteSurrender()";
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    for (t, can) in [(0, false), (1, true), (2, true), (3, false), (4, true), (8, true), (9, false), (16, false)] {
        current_match(&units, 70, t);
        assert_eq!(eval(&rt, CAN), format!("Boolean({can})"), "type {t}");
    }
    current_match(&units, 70, 1);
    eval(&rt, "MatchingGameLib.CastVoteSurrender(true)");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::MatchVoteSurrenderBegin(MatchVoteSurrenderBegin {}));
    assert_eq!(eval(&rt, CAN), "Boolean(false)");
    eval(&rt, "MatchingGameLib.CastVoteSurrender(1) MatchingGameLib.CastVoteSurrender(false)");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::MatchCastVoteSurrender(MatchCastVoteSurrender { vote_yes: true })]
    );
    assert_eq!(eval(&rt, "return MatchingGameLib.IsVoteSurrenderActive()"), "Boolean(false)");
}

#[test]
fn warplot_battle_state() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return #MatchingGameLib.GetWarplotBattleState()"), "Integer(0)");
    let plug = |plug_index, current_health, max_health, upgrade_tier| WarplotPlugStateEntry {
        plug_index,
        current_health,
        max_health,
        upgrade_tier,
    };
    let m = WarplotBattleStateUpdate {
        plugs: vec![plug(3, 50, 100, 2), plug(1, 10, 20, 0), plug(2, 0, 0, 1)],
        ..Default::default()
    };
    units.apply(&AnyMessage::WarplotBattleStateUpdate(m));
    assert_eq!(log(&rt), r#"String("WarplotBattleStateChanged")"#);
    const STATE: &str = "local out = {} for _, p in ipairs(MatchingGameLib.GetWarplotBattleState()) do \
         out[#out + 1] = p.nPlugIndex .. ':' .. p.nCurrentHealth .. '/' .. p.nMaxHealth .. ':' .. p.nUpgradeTier end \
         return table.concat(out, ' ')";
    assert_eq!(eval(&rt, STATE), r#"String("1:10/20:0 3:50/100:2")"#);
    // A later message updates its plugs and keeps the others.
    let m = WarplotBattleStateUpdate { plugs: vec![plug(1, 5, 20, 1)], ..Default::default() };
    units.apply(&AnyMessage::WarplotBattleStateUpdate(m));
    assert_eq!(eval(&rt, STATE), r#"String("1:5/20:1 3:50/100:2")"#);
}
