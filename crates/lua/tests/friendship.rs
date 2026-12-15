//! `FriendshipLib.GetList` / `GetById` (`FUN_14070ddc0`, `FUN_14070dcc0`) and `GetInviteList` / `GetInviteById`
//! (`FUN_14070d6e0`, `FUN_14070d8d0`) over the lists the friendship messages fill.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterFriendEntry, CharacterFriendInvite, FriendshipAdded, FriendshipInviteRemoved,
    FriendshipInvitesSnapshot, FriendshipRemoved, FriendshipSnapshot, FriendshipTypeUpdated, ItemCharacterIdentity,
};
use openstar_lua::{FriendshipLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(FriendshipLib).unwrap();
    rt.eval("t", "FriendshipLib = require 'FriendshipLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

fn entry(uuid: u64, character_id: u64, kind: u8, note: &str) -> CharacterFriendEntry {
    CharacterFriendEntry {
        friendship_uuid: uuid,
        character: ItemCharacterIdentity { realm_id: 1, character_id },
        note: note.into(),
        friendship_type: kind,
    }
}

const LIST: &str = "local s = '' for _, f in ipairs(FriendshipLib.GetList()) do \
    s = s .. string.format('%d:%s/%s/%s/%s/%s/%s/%s;', f.nId, tostring(f.bTemporary), tostring(f.bFriend), \
    tostring(f.bIgnore), tostring(f.bRival), tostring(f.fLastOnline), tostring(f.nLevel), f.strNote) end return s";

#[test]
fn snapshot_fills_the_list_newest_first() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return FriendshipLib.IsLoaded(), #FriendshipLib.GetList()"), "MultiValue([Boolean(false), Integer(0)])");

    let snap = FriendshipSnapshot {
        entries: vec![entry(0x1_0000_0000_0005, 10, 0, "pal"), entry(7, 11, 1, ""), entry(0x2_0000_0000_0000, 12, 4, "")],
    };
    assert!(units.apply(&AnyMessage::FriendshipSnapshot(snap.clone())));
    assert_eq!(eval(&rt, "return FriendshipLib.IsLoaded()"), "MultiValue([Boolean(true)])");
    // Pushed at the head, so the last one is first; the ignore has no fLastOnline / nLevel.
    assert_eq!(
        eval(&rt, LIST),
        r#"MultiValue([String("3:false/true/nil/true/0/0/;2:true/nil/true/nil/nil/nil/;1:false/true/nil/nil/0/0/pal;")])"#
    );
    // A second snapshot adds nothing it already has.
    assert!(units.apply(&AnyMessage::FriendshipSnapshot(snap)));
    assert_eq!(eval(&rt, "return #FriendshipLib.GetList()"), "MultiValue([Integer(3)])");

    // Defaults before the character-info lookup: no class / path, faction 0, no name.
    assert_eq!(
        eval(&rt, "local f = FriendshipLib.GetById(1) return f.nClassId, f.nFactionId, f.strCharacterName, FriendshipLib.GetById(9)"),
        "MultiValue([Nil, Integer(0), Nil, Nil])"
    );
}

#[test]
fn added_removed_and_type_updates() {
    let (rt, units) = runtime();
    assert!(units.apply(&AnyMessage::FriendshipAdded(FriendshipAdded { entry: entry(0x1_0000_0000_0001, 5, 3, "x") })));
    assert_eq!(eval(&rt, "return FriendshipLib.GetById(1).bRival"), "MultiValue([Boolean(true)])");

    assert!(units.apply(&AnyMessage::FriendshipTypeUpdated(FriendshipTypeUpdated {
        friendship_uuid: 0x1_0000_0000_0001,
        friendship_type: 0,
    })));
    assert_eq!(eval(&rt, "local f = FriendshipLib.GetById(1) return f.bFriend, f.bRival"), "MultiValue([Boolean(true), Nil])");

    assert!(units.apply(&AnyMessage::FriendshipRemoved(FriendshipRemoved { friendship_uuid: 0x1_0000_0000_0001 })));
    assert_eq!(eval(&rt, "return #FriendshipLib.GetList()"), "MultiValue([Integer(0)])");
}

#[test]
fn invites_share_the_id_counter() {
    let (rt, units) = runtime();
    assert!(units.apply(&AnyMessage::FriendshipSnapshot(FriendshipSnapshot { entries: vec![entry(0x1_0000_0000_0001, 5, 0, "")] })));
    let invite = CharacterFriendInvite {
        invite_uuid: 99,
        inviter: ItemCharacterIdentity { realm_id: 1, character_id: 6 },
        seen_state: 0,
        days_until_expired: 6.5,
        note: "hi".into(),
        character_name: "Bob".into(),
        class_id: 2,
        path_id: 1,
        level: 30,
    };
    assert!(units.apply(&AnyMessage::FriendshipInvitesSnapshot(FriendshipInvitesSnapshot { invites: vec![invite] })));
    assert_eq!(
        eval(
            &rt,
            "local i = FriendshipLib.GetInviteList()[1] \
             return i.nId, i.strCharacterName, i.nClassId, i.nPathId, i.nLevel, i.bIsNew, i.strNote, i.fDaysUntilExpired"
        ),
        r#"MultiValue([Integer(2), String("Bob"), Integer(2), Integer(1), Integer(30), Boolean(true), String("hi"), Number(6.5)])"#
    );
    assert_eq!(eval(&rt, "return FriendshipLib.GetInviteById(2).nLevel"), "MultiValue([Integer(30)])");

    assert!(units.apply(&AnyMessage::FriendshipInviteRemoved(FriendshipInviteRemoved { invite_uuid: 99 })));
    assert_eq!(eval(&rt, "return #FriendshipLib.GetInviteList(), FriendshipLib.GetInviteById(2)"), "MultiValue([Integer(0), Nil])");
}

#[test]
fn unfilled_lists_are_empty() {
    let (rt, _units) = runtime();
    assert_eq!(
        eval(&rt, "return #FriendshipLib.GetAccountList(), #FriendshipLib.GetAccountInviteList(), #FriendshipLib.GetSuggestedList(), FriendshipLib.IsLocked()"),
        "MultiValue([Integer(0), Integer(0), Integer(0), Boolean(false)])"
    );
}

#[test]
fn the_personal_status_from_its_snapshot_and_flags() {
    use openstar_lua::openstar_wire::{FriendshipAccountPersonalFlagsUpdate, FriendshipAccountPersonalStatusSnapshot};
    let (rt, units) = runtime();
    let read = "local p = FriendshipLib.GetPersonalStatus() \
                return p.nPresenceState, p.strDisplayName, p.strPublicNote, p.bIgnoreStrangerInvites, p.strAwayMsg";
    assert_eq!(eval(&rt, read), "MultiValue([Integer(0), Nil, Nil, Boolean(false), Nil])");
    let snap = FriendshipAccountPersonalStatusSnapshot {
        public_note: "hi".into(),
        display_name: "Pal".into(),
        presence_state: 2,
        ignore_stranger_invites: false,
    };
    units.apply(&AnyMessage::FriendshipAccountPersonalStatusSnapshot(snap));
    assert_eq!(eval(&rt, read), r#"MultiValue([Integer(2), String("Pal"), String("hi"), Boolean(false), Nil])"#);
    // Only bit 1 of the flags is kept.
    units.apply(&AnyMessage::FriendshipAccountPersonalFlagsUpdate(FriendshipAccountPersonalFlagsUpdate { flags: 2 }));
    assert_eq!(eval(&rt, "return FriendshipLib.GetPersonalStatus().bIgnoreStrangerInvites"), "MultiValue([Boolean(true)])");
    units.apply(&AnyMessage::FriendshipAccountPersonalFlagsUpdate(FriendshipAccountPersonalFlagsUpdate { flags: 1 }));
    assert_eq!(eval(&rt, "return FriendshipLib.GetPersonalStatus().bIgnoreStrangerInvites"), "MultiValue([Boolean(false)])");
}

#[test]
fn locations_are_asked_for_the_named_character_friends() {
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    // No ids: nothing is sent.
    eval(&rt, "FriendshipLib.GetLocations({})");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::FriendshipSnapshot(FriendshipSnapshot { entries: vec![entry(5, 10, 0, ""), entry(6, 11, 0, "")] }));
    // Repeated ids count once; an id that names no friend adds nothing.
    eval(&rt, "FriendshipLib.GetLocations({2, 2, 9})");
    let sent: Vec<_> = units
        .drain_requests()
        .into_iter()
        .filter_map(|r| match r {
            ClientRequest::FriendshipGetLocations(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].characters, vec![ItemCharacterIdentity { realm_id: 1, character_id: 11 }]);
    assert!(sent[0].account_friend_uuids.is_empty());
}
