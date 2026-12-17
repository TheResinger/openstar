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

mod account {
    //! The account friends and invites (0x03A3 / 0x03B0 / 0x039F / 0x03A0) and `GetAccountById` /
    //! `GetAccountInviteById` (`FUN_14070ece0` / `FUN_14070ede0`).

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{
        AccountFriendCharacter, AccountFriendEntry, AccountFriendInvite, AnyMessage, FriendshipAccountFriendsSnapshot,
        FriendshipAccountInviteRemoved, FriendshipAccountInvitesSnapshot, FriendshipAccountRemoved, ItemCharacterIdentity,
    };
    use openstar_lua::zone::ZoneRow;
    use openstar_lua::{FriendshipLib, LuaRuntime, Units};

    use super::eval;

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let zones = HashMap::from([
            (5, ZoneRow { name: String::new(), parent: 4, ..Default::default() }),
            (4, ZoneRow { name: "Thayd".into(), ..Default::default() }),
        ]);
        let texts = HashMap::from([(openstar_lua::friendship::UNKNOWN_REALM_TEXT, "Unknown".to_string())]);
        let units = Rc::new(Units::new(Formulas::from_rows([])).with_world_zones(zones).with_ui_texts(texts));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(FriendshipLib).unwrap();
        rt.eval(
            "t",
            "FriendshipLib = require 'FriendshipLib' Log = {} \
             Obj = {} \
             for _, e in ipairs({'FriendshipAccountDataUpdate', 'FriendshipAccountFriendsRecieved', \
                 'FriendshipAccountFriendRemoved', 'FriendshipAccountInvitesRecieved', 'FriendshipAccountInviteRemoved'}) do \
               Obj[e] = function(_, a) Log[#Log + 1] = e .. ':' .. (type(a) == 'table' and #a or tostring(a)) end \
               Apollo.RegisterEventHandler(e, e, Obj) \
             end",
        )
        .unwrap();
        (rt, units)
    }

    fn log(rt: &LuaRuntime) -> String {
        rt.fire_unit_events();
        eval(rt, "local s = table.concat(Log, ';') Log = {} return s")
    }

    fn character(id: u64, level: u32, zone: u16) -> AccountFriendCharacter {
        AccountFriendCharacter {
            character_name: format!("Char{id}").as_str().into(),
            identity: ItemCharacterIdentity { realm_id: 2, character_id: id },
            class_id: 3,
            race_id: 1,
            path_id: 2,
            level,
            world_zone_id: zone,
            faction_id: 166,
        }
    }

    fn friend(key: u32, uuid: u64, last_online: f32, characters: Vec<AccountFriendCharacter>) -> AccountFriendEntry {
        AccountFriendEntry {
            account_key: key,
            friend_uuid: uuid,
            public_note: "pub".into(),
            last_online_days: last_online,
            private_note: "priv".into(),
            display_name: format!("Acct{key}").as_str().into(),
            presence_state: 1,
            characters,
        }
    }

    #[test]
    fn the_snapshot_fills_the_account_list() {
        let (rt, units) = runtime();
        let snap = FriendshipAccountFriendsSnapshot {
            friends: vec![
                // The second character repeats the first: only its level and zone are taken.
                friend(10, 100, 0.0, vec![character(7, 20, 5), character(7, 25, 4)]),
                friend(11, 101, 3.0, vec![]),
                friend(10, 102, 0.0, vec![]),
            ],
        };
        assert!(units.apply(&AnyMessage::FriendshipAccountFriendsSnapshot(snap)));
        // The offline friend fires its data update from the constructor, before the list event; the repeated
        // account key is skipped.
        assert_eq!(log(&rt), r#"MultiValue([String("FriendshipAccountDataUpdate:2;FriendshipAccountFriendsRecieved:2")])"#);
        assert_eq!(
            eval(&rt, "local l = FriendshipLib.GetAccountList() return #l, l[1].nId, l[2].nId"),
            "MultiValue([Integer(2), Integer(2), Integer(1)])"
        );
        assert_eq!(
            eval(
                &rt,
                "local a = FriendshipLib.GetAccountById(1) local c = a.arCharacters[1] \
                 return a.strCharacterName, a.strPublicNote, a.strPrivateNote, a.nPresenceState, a.fLastOnline, \
                 #a.arCharacters, c.strCharacterName, c.nLevel, c.strWorldZone, c.strRealm, c.nFactionId, c.nRaceId"
            ),
            r#"MultiValue([String("Acct10"), String("pub"), String("priv"), Integer(1), Integer(0), Integer(1), String("Char7"), Integer(25), String("Thayd"), String("Unknown"), Integer(166), Integer(1)])"#
        );
        // Offline: presence 3, the days since, no characters.
        assert_eq!(
            eval(&rt, "local a = FriendshipLib.GetAccountById(2) return a.nPresenceState, a.fLastOnline, a.arCharacters"),
            "MultiValue([Integer(3), Integer(3), Nil])"
        );
        assert_eq!(eval(&rt, "return FriendshipLib.GetAccountById(9)"), "MultiValue([Nil])");

        assert!(units.apply(&AnyMessage::FriendshipAccountRemoved(FriendshipAccountRemoved { friend_uuid: 100 })));
        assert_eq!(log(&rt), r#"MultiValue([String("FriendshipAccountFriendRemoved:1")])"#);
        assert_eq!(eval(&rt, "return #FriendshipLib.GetAccountList(), FriendshipLib.GetAccountById(1)"), "MultiValue([Integer(1), Nil])");

        // An empty snapshot fires nothing.
        units.apply(&AnyMessage::FriendshipAccountFriendsSnapshot(FriendshipAccountFriendsSnapshot { friends: vec![] }));
        assert_eq!(log(&rt), r#"MultiValue([String("")])"#);
    }

    #[test]
    fn account_invites_and_their_removal() {
        let (rt, units) = runtime();
        let invite = |uuid: u64, flags: u32| AccountFriendInvite {
            invite_uuid: uuid,
            invite_type: 1,
            display_name: "Stranger".into(),
            note: "add me".into(),
            days_until_expired: 4.5,
            flags,
        };
        let snap = FriendshipAccountInvitesSnapshot { unknown_0: 0, invites: vec![invite(50, 0), invite(51, 1), invite(50, 0)] };
        assert!(units.apply(&AnyMessage::FriendshipAccountInvitesSnapshot(snap)));
        assert_eq!(log(&rt), r#"MultiValue([String("FriendshipAccountInvitesRecieved:2")])"#);
        assert_eq!(
            eval(
                &rt,
                "local i = FriendshipLib.GetAccountInviteById(1) \
                 return #FriendshipLib.GetAccountInviteList(), i.strInviteType, i.strNote, i.strDisplayName, i.bIsNew, \
                 i.fDaysUntilExpired, FriendshipLib.GetAccountInviteById(2).bIsNew"
            ),
            r#"MultiValue([Integer(2), Integer(1), String("add me"), String("Stranger"), Boolean(true), Number(4.5), Boolean(false)])"#
        );
        assert!(units.apply(&AnyMessage::FriendshipAccountInviteRemoved(FriendshipAccountInviteRemoved {
            reason_or_unused: 0,
            invite_uuid: 50,
        })));
        assert_eq!(log(&rt), r#"MultiValue([String("FriendshipAccountInviteRemoved:1")])"#);
        assert_eq!(eval(&rt, "return FriendshipLib.GetAccountInviteById(1)"), "MultiValue([Nil])");
    }
}

mod requests {
    //! `AddByName` (0x03B4), `Remove` (0x03C1), `RespondToInvite` (0x03BC), `GetUnitById` and `GetSuggestedById`.

    use openstar_lua::openstar_wire::{
        AnyMessage, CharacterFriendInvite, FriendshipInvitesSnapshot, FriendshipSnapshot, ItemCharacterIdentity,
    };
    use openstar_lua::ClientRequest;

    use super::{entry, eval, runtime};

    const RESULTS: &str = "Results = {} Res = { On = function(_, n, r) Results[#Results + 1] = tostring(n) .. ':' .. r end } \
                           Apollo.RegisterEventHandler('FriendshipResult', 'On', Res)";

    #[test]
    fn add_by_name_checks_the_note() {
        let (rt, units) = runtime();
        eval(&rt, RESULTS);
        eval(&rt, "FriendshipLib.AddByName(FriendshipLib.CharacterFriendshipType_Rival, 'Bob')");
        eval(&rt, "FriendshipLib.AddByName(0, 'Ann', 'Other', 'hello')");
        // Type 12 allows 32 characters.
        eval(&rt, "FriendshipLib.AddByName(0, 'Cy', nil, string.rep('x', 40))");
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .filter_map(|r| match r {
                ClientRequest::FriendshipAddByName(m) => Some(m),
                _ => None,
            })
            .collect();
        assert_eq!(sent.len(), 2);
        assert_eq!((sent[0].character_name.to_string_lossy(), sent[0].realm_name.to_string_lossy(), sent[0].friendship_type), ("Bob".into(), String::new(), 3));
        assert_eq!((sent[1].realm_name.to_string_lossy(), sent[1].note.to_string_lossy()), ("Other".into(), "hello".into()));
        rt.fire_unit_events();
        assert_eq!(eval(&rt, "return table.concat(Results, ';')"), r#"MultiValue([String("nil:10")])"#);
    }

    #[test]
    fn remove_and_respond_need_a_known_entry() {
        let (rt, units) = runtime();
        eval(&rt, RESULTS);
        units.apply(&AnyMessage::FriendshipSnapshot(FriendshipSnapshot { entries: vec![entry(5, 10, 0, "")] }));
        let invite = CharacterFriendInvite {
            invite_uuid: 77,
            inviter: ItemCharacterIdentity { realm_id: 1, character_id: 6 },
            character_name: "Bob".into(),
            ..Default::default()
        };
        units.apply(&AnyMessage::FriendshipInvitesSnapshot(FriendshipInvitesSnapshot { invites: vec![invite] }));
        eval(&rt, "FriendshipLib.Remove(1, 0) FriendshipLib.Remove(9, 0)");
        eval(&rt, "FriendshipLib.RespondToInvite(2, 1) FriendshipLib.RespondToInvite(1, 1)");
        let sent = units.drain_requests();
        assert_eq!(sent.len(), 2);
        match &sent[0] {
            ClientRequest::FriendshipRemove(m) => {
                assert_eq!(m.target, ItemCharacterIdentity { realm_id: 1, character_id: 10 });
                assert_eq!(m.friendship_type, 0);
            }
            other => panic!("{other:?}"),
        }
        match &sent[1] {
            ClientRequest::FriendshipInviteRespond(m) => assert_eq!((m.invite_uuid, m.response), (77, 1)),
            other => panic!("{other:?}"),
        }
        rt.fire_unit_events();
        assert_eq!(eval(&rt, "return table.concat(Results, ';')"), r#"MultiValue([String("nil:0;nil:7")])"#);
        // The friend's character is not in view, and there are no suggested friends.
        assert_eq!(eval(&rt, "return FriendshipLib.GetUnitById(1), FriendshipLib.GetSuggestedById(1)"), "MultiValue([Nil, Nil])");
    }

    #[test]
    fn public_note_is_throttled_and_checked() {
        use openstar_lua::openstar_wire::FriendshipAccountPersonalStatusSnapshot;
        use openstar_lua::Units;
        let (rt, units) = runtime();
        eval(&rt, RESULTS);
        let notes = |units: &Units| -> Vec<String> {
            units
                .drain_requests()
                .into_iter()
                .map(|r| match r {
                    ClientRequest::FriendshipSetPublicNote(m) => m.public_note.to_string_lossy(),
                    other => panic!("{other:?}"),
                })
                .collect()
        };
        eval(&rt, "FriendshipLib.SetPublicNote('Away for a bit')");
        assert_eq!(notes(&units), ["Away for a bit"]);
        // Within 800 ms of the last account request it let through: ThrottledRequest (30).
        units.set_clock(799);
        eval(&rt, "FriendshipLib.SetPublicNote('again')");
        assert!(notes(&units).is_empty());
        units.set_clock(800);
        eval(&rt, "FriendshipLib.SetPublicNote(42)");
        assert_eq!(notes(&units), ["42"]);
        // A note past type 20's bound: InvalidPublicNote (32 in the client's enum). The throttle still counts it.
        units.set_clock(5000);
        eval(&rt, &format!("FriendshipLib.SetPublicNote('{}')", "y".repeat(200)));
        assert!(notes(&units).is_empty());
        // Presence 4: nothing is sent and nothing fires.
        let status = FriendshipAccountPersonalStatusSnapshot { presence_state: 4, ..Default::default() };
        units.apply(&AnyMessage::FriendshipAccountPersonalStatusSnapshot(status));
        units.set_clock(10_000);
        eval(&rt, "FriendshipLib.SetPublicNote('busy')");
        assert!(notes(&units).is_empty());
        rt.fire_unit_events();
        assert_eq!(eval(&rt, "return table.concat(Results, ';')"), r#"MultiValue([String("nil:30;nil:32")])"#);
    }
}

mod account_requests {
    //! `AccountInviteRespond` (0x03A1), `AccountRemove` (0x03AF), `InviteMarkSeen` (0x03BD) and
    //! `SetPersonalPresenceState` (0x03A7 / 0x03B7).

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::friendship::{DEFAULT_AWAY_TEXT, DEFAULT_BUSY_TEXT};
    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{
        AccountFriendEntry, AccountFriendInvite, AnyMessage, CharacterFriendInvite, FriendshipAccountFriendsSnapshot,
        FriendshipAccountInvitesSnapshot, FriendshipInvitesSnapshot, ItemCharacterIdentity,
    };
    use openstar_lua::{ClientRequest, FriendshipLib, LuaRuntime, Units};

    use super::eval;

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let texts = HashMap::from([(DEFAULT_AWAY_TEXT, "Away".to_string()), (DEFAULT_BUSY_TEXT, "Busy".to_string())]);
        let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(FriendshipLib).unwrap();
        rt.eval(
            "t",
            "FriendshipLib = require 'FriendshipLib' Log = {} \
             Obj = { Res = function(_, n, r) Log[#Log + 1] = tostring(n) .. ':' .. r end, \
                     Status = function() Log[#Log + 1] = 'status' end } \
             Apollo.RegisterEventHandler('FriendshipResult', 'Res', Obj) \
             Apollo.RegisterEventHandler('FriendshipAccountPersonalStatusUpdate', 'Status', Obj)",
        )
        .unwrap();
        (rt, units)
    }

    fn log(rt: &LuaRuntime) -> String {
        rt.fire_unit_events();
        match rt.eval("t", "local s = table.concat(Log, ';') Log = {} return s").unwrap().into_iter().next() {
            Some(mlua::Value::String(s)) => s.to_string_lossy(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn account_invite_respond_and_remove_go_through_the_throttle() {
        let (rt, units) = runtime();
        let invite = AccountFriendInvite { invite_uuid: 500, display_name: "Stranger".into(), ..Default::default() };
        let invites = FriendshipAccountInvitesSnapshot { unknown_0: 0, invites: vec![invite] };
        units.apply(&AnyMessage::FriendshipAccountInvitesSnapshot(invites));
        let friend = AccountFriendEntry { account_key: 9, friend_uuid: 600, ..Default::default() };
        let friends = FriendshipAccountFriendsSnapshot { friends: vec![friend] };
        units.apply(&AnyMessage::FriendshipAccountFriendsSnapshot(friends));
        log(&rt);
        // Invite nId 1, friend nId 2.
        eval(&rt, "FriendshipLib.AccountInviteRespond(1, true)");
        // Within 800 ms: ThrottledRequest, nothing sent.
        units.set_clock(799);
        eval(&rt, "FriendshipLib.AccountRemove(2)");
        units.set_clock(800);
        eval(&rt, "FriendshipLib.AccountRemove(2)");
        // Only nil and false decline; a number 0 accepts.
        units.set_clock(1600);
        eval(&rt, "FriendshipLib.AccountInviteRespond(1, 0)");
        units.set_clock(2400);
        eval(&rt, "FriendshipLib.AccountInviteRespond(1)");
        // An unknown id passes the throttle but sends and fires nothing.
        units.set_clock(3200);
        eval(&rt, "FriendshipLib.AccountInviteRespond(7, true)");
        units.set_clock(4000);
        eval(&rt, "FriendshipLib.AccountRemove(1)");
        let sent: Vec<String> = units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::FriendshipAccountInviteRespond(m) => format!("respond {} {}", m.invite_uuid, m.accept),
                ClientRequest::FriendshipAccountRemove(m) => format!("remove {}", m.friend_uuid),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(sent, ["respond 500 true", "remove 600", "respond 500 true", "respond 500 false"]);
        assert_eq!(log(&rt), "nil:30");
    }

    fn invite(uuid: u64, seen_state: u8) -> CharacterFriendInvite {
        CharacterFriendInvite {
            invite_uuid: uuid,
            inviter: ItemCharacterIdentity { realm_id: 1, character_id: uuid },
            seen_state,
            ..Default::default()
        }
    }

    fn marked(units: &Units) -> Vec<Vec<u64>> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::FriendshipInvitesMarkSeen(m) => m.invite_uuids,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn invite_mark_seen_batches_for_30_seconds() {
        let (rt, units) = runtime();
        let snap = FriendshipInvitesSnapshot { invites: vec![invite(77, 0), invite(78, 0), invite(79, 1)] };
        units.apply(&AnyMessage::FriendshipInvitesSnapshot(snap));
        // nIds 1..3 for 77, 78, 79. An unknown id starts nothing.
        eval(&rt, "FriendshipLib.InviteMarkSeen(9)");
        units.set_clock(40_000);
        assert!(marked(&units).is_empty());

        units.set_clock(50_000);
        eval(&rt, "FriendshipLib.InviteMarkSeen(2)");
        assert_eq!(eval(&rt, "return FriendshipLib.GetInviteById(2).bIsNew"), "MultiValue([Boolean(false)])");
        units.set_clock(60_000);
        // Marked again, or already seen: not queued again.
        eval(&rt, "FriendshipLib.InviteMarkSeen(1) FriendshipLib.InviteMarkSeen(2) FriendshipLib.InviteMarkSeen(3)");
        units.set_clock(79_999);
        assert!(marked(&units).is_empty());
        units.set_clock(80_000);
        assert_eq!(marked(&units), [vec![78, 77]]);
        // A seen invite still starts the timer, but an empty batch sends nothing.
        eval(&rt, "FriendshipLib.InviteMarkSeen(1)");
        units.set_clock(110_000);
        assert!(marked(&units).is_empty());
    }

    fn sent(units: &Units) -> Vec<String> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::FriendshipSetAccountPresenceState(m) => format!("presence {}", m.presence_state),
                ClientRequest::FriendshipSetAutoResponseMessages(m) => {
                    format!("auto {}/{}", m.away_message.to_string_lossy(), m.busy_message.to_string_lossy())
                }
                other => panic!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn presence_changes_send_and_fire() {
        let (rt, units) = runtime();
        let status = "local p = FriendshipLib.GetPersonalStatus() return p.nPresenceState, p.strAwayMsg, p.strBusyMsg";
        assert_eq!(eval(&rt, status), "MultiValue([Integer(0), Nil, Nil])");
        // The empty messages take their defaults and go out; then the presence.
        assert_eq!(eval(&rt, "return FriendshipLib.SetPersonalPresenceState(1)"), "MultiValue([Integer(1)])");
        assert_eq!(sent(&units), ["auto Away/Busy", "presence 1"]);
        assert_eq!(log(&rt), "status");
        assert_eq!(eval(&rt, status), r#"MultiValue([Integer(1), String("Away"), String("Busy")])"#);
        // The same presence again: nothing.
        assert_eq!(eval(&rt, "return FriendshipLib.SetPersonalPresenceState(1)"), "MultiValue([Integer(1)])");
        assert!(sent(&units).is_empty());
        assert_eq!(log(&rt), "");

        // Busy with a message, within 800 ms of the last account request: 0x03A7 waits, the message goes.
        units.set_clock(100);
        assert_eq!(eval(&rt, "return FriendshipLib.SetPersonalPresenceState(2, 'brb')"), "MultiValue([Integer(2)])");
        assert_eq!(sent(&units), ["auto Away/brb"]);
        assert_eq!(log(&rt), "status;nil:30");
        units.set_clock(899);
        assert!(sent(&units).is_empty());
        units.set_clock(900);
        assert_eq!(sent(&units), ["presence 2"]);

        // A message type 7 rejects: InvalidAutoResponse (37), nothing changes.
        let long = format!("return FriendshipLib.SetPersonalPresenceState(2, '{}')", "x".repeat(600));
        assert_eq!(eval(&rt, &long), "MultiValue([Integer(2)])");
        assert!(sent(&units).is_empty());
        assert_eq!(log(&rt), "nil:37");
        assert_eq!(eval(&rt, status), r#"MultiValue([Integer(2), String("Away"), String("brb")])"#);

        // Back to the presence 0x03A6 gave (0): the event fires but 0x03A7 is not sent; a message is ignored.
        units.set_clock(2000);
        let r = eval(&rt, "return FriendshipLib.SetPersonalPresenceState(0, 'ignored')");
        assert_eq!(r, "MultiValue([Integer(0)])");
        assert!(sent(&units).is_empty());
        assert_eq!(log(&rt), "status");

        // Past 4 clamps to 4, which then never changes.
        assert_eq!(eval(&rt, "return FriendshipLib.SetPersonalPresenceState(9)"), "MultiValue([Integer(4)])");
        assert_eq!(sent(&units), ["presence 4"]);
        units.set_clock(4000);
        assert_eq!(eval(&rt, "return FriendshipLib.SetPersonalPresenceState(1, 'x')"), "MultiValue([Integer(4)])");
        assert!(sent(&units).is_empty());
        assert_eq!(log(&rt), "status");
    }
}
