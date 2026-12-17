//! `GameLib`'s target marker natives over `TargetMarker.tbl` and the primary group's marks:
//! `GetAvailableTargetMarkers` (`FUN_140701a20`), `GetTargetMarkerIcon` (`FUN_140701880`) and
//! `ClearAllTargetMarkers` (`FUN_140701950`), and `SearchRelationshipStatusByCharacterName` (`FUN_1406f9fe0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountFriendCharacter, AccountFriendEntry, AnyMessage, CharacterIdentity, FriendshipAccountFriendsSnapshot,
    GroupInfo, GroupJoined, GroupMark, GroupMember, GroupMemberInfo, GroupSetTargetMarker, ItemCharacterIdentity,
    WString,
};
use openstar_lua::target_marker::TargetMarkerRow;
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, UnitState, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let rows = [(1, "Icon_Star"), (2, ""), (3, "")];
    let rows = rows.iter().map(|&(id, icon)| TargetMarkerRow { id, icon: icon.into() }).collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_target_markers(rows));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn who(id: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: 1, character_id: id }
}

fn member(id: u64, name: &str, flags: u32) -> GroupMember {
    GroupMember {
        identity: who(id),
        flags,
        info: GroupMemberInfo { name: WString::from(name), ..Default::default() },
        ..Default::default()
    }
}

/// A group of Bob and the player ("Me", with `my_flags`), with marker 1 on unit 0x10 and marker 2 on unit 0x11.
fn join(units: &Units, my_flags: u32) {
    let group = GroupInfo {
        group_id: 7,
        max_size: 5,
        members: vec![member(2, "Bob", 0), member(1, "Me", my_flags)],
        leader: who(2),
        marks: vec![GroupMark { marker_id: 1, unit_id: 0x10 }, GroupMark { marker_id: 2, unit_id: 0x11 }],
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group })));
}

const AVAILABLE: &str = "local t = GameLib.GetAvailableTargetMarkers() \
    return tostring(t[1]), tostring(t[2]), tostring(t[3]), tostring(t[4])";

#[test]
fn a_marker_is_available_unless_its_unit_is_known_and_alive() {
    let (rt, units) = runtime();
    // No group: every row is available.
    assert_eq!(eval(&rt, AVAILABLE), r#"String("true") String("true") String("true") String("nil")"#);
    join(&units, 0);
    // Units 0x10 and 0x11 are not known yet.
    assert_eq!(eval(&rt, AVAILABLE), r#"String("true") String("true") String("true") String("nil")"#);
    units.insert(0x10, UnitState::default());
    units.insert(0x11, UnitState { dead: true, ..Default::default() });
    assert_eq!(eval(&rt, AVAILABLE), r#"String("false") String("true") String("true") String("nil")"#);
}

#[test]
fn the_icon_is_the_rows_path() {
    let (rt, _units) = runtime();
    assert_eq!(
        eval(&rt, "return GameLib.GetTargetMarkerIcon(1), GameLib.GetTargetMarkerIcon(2), GameLib.GetTargetMarkerIcon(9)"),
        r#"String("Icon_Star") String("") String("")"#
    );
}

fn sent(units: &Units) -> Vec<(u32, u32)> {
    units
        .drain_requests()
        .into_iter()
        .filter_map(|r| match r {
            ClientRequest::GroupSetTargetMarker(GroupSetTargetMarker { marker_id, unit_id }) => Some((marker_id, unit_id)),
            _ => None,
        })
        .collect()
}

#[test]
fn clearing_needs_a_group_and_the_mark_permission() {
    let (rt, units) = runtime();
    eval(&rt, "GameLib.ClearAllTargetMarkers()");
    assert!(sent(&units).is_empty());
    join(&units, 0);
    eval(&rt, "GameLib.ClearAllTargetMarkers()");
    assert!(sent(&units).is_empty());
    // With `SetCanMark`'s flag, one 0x0432 per row.
    join(&units, 0x2000);
    eval(&rt, "GameLib.ClearAllTargetMarkers()");
    assert_eq!(sent(&units), [(1, 0), (2, 0), (3, 0)]);
}

fn account_character(id: u64, name: &str) -> AccountFriendCharacter {
    AccountFriendCharacter {
        character_name: name.into(),
        identity: ItemCharacterIdentity { realm_id: 1, character_id: id },
        ..Default::default()
    }
}

#[test]
fn relationships_are_found_by_name_without_case() {
    let (rt, units) = runtime();
    let search = |name: &str| {
        eval(
            &rt,
            &format!(
                "local t = GameLib.SearchRelationshipStatusByCharacterName('{name}') \
                 return t.tAccountFriend and t.tAccountFriend.strCharacterName, t.nPartyIndex, tostring(t.tFriend), \
                 tostring(t.tSuggested)"
            ),
        )
    };
    assert_eq!(search("bob"), r#"Nil Nil String("nil") String("nil")"#);
    join(&units, 0);
    // The member list puts the player first, so Bob is the second member.
    assert_eq!(search("bob"), r#"Nil Integer(2) String("nil") String("nil")"#);
    assert_eq!(search("ME"), r#"Nil Integer(1) String("nil") String("nil")"#);
    let friend = |key: u32, uuid: u64, characters| AccountFriendEntry {
        account_key: key,
        friend_uuid: uuid,
        display_name: format!("Acct{key}").as_str().into(),
        presence_state: 1,
        characters,
        ..Default::default()
    };
    let snap = FriendshipAccountFriendsSnapshot {
        friends: vec![
            friend(10, 100, vec![account_character(5, "Alt"), account_character(6, "Bob")]),
            friend(11, 101, vec![account_character(7, "bOB")]),
        ],
    };
    assert!(units.apply(&AnyMessage::FriendshipAccountFriendsSnapshot(snap)));
    // The list is newest first; the last friend with the name wins.
    let name = eval(&rt, "return GameLib.SearchRelationshipStatusByCharacterName('Bob').tAccountFriend.strCharacterName");
    assert_eq!(name, r#"String("Acct10")"#);
    assert_eq!(search("alt"), r#"String("Acct10") Nil String("nil") String("nil")"#);
    assert_eq!(search("nobody"), r#"Nil Nil String("nil") String("nil")"#);
    // A non-string argument is an error; none is "".
    assert!(rt.eval("t", "GameLib.SearchRelationshipStatusByCharacterName({})").is_err());
    assert_eq!(eval(&rt, "return next(GameLib.SearchRelationshipStatusByCharacterName())"), "Nil");
}
