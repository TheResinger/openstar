//! The chat manager's server messages (`crate::chat_inbound`): received lines and their report ids, the echo of
//! the player's own lines (0x01C2), results, system lines and the joinable channels.

use std::rc::Rc;
use std::sync::Arc;

use openstar_lua::chat::ChatChannelRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterFriendEntry, ChatChannelId, ChatChannelJoined, ChatChannelLeft, ChatCharacterIdentity,
    ChatMessage, ChatMessageAccepted, ChatResult, ChatSystemTextId, ChatText, ChatWhisperFailed, ChatZoneChanged,
    FriendshipSnapshot, ItemCharacterIdentity, RealmBroadcast, RealmFirstAchievementAnnounce,
};
use openstar_lua::ui_event::EventArg;
use openstar_lua::{ChatSystemLib, ClientRequest, LuaRuntime, Units};

fn row(id: u32, flags: u32, name: &str, command: &str, universal: &str) -> ChatChannelRow {
    ChatChannelRow {
        id,
        flags,
        name: name.into(),
        command: command.into(),
        universal: [universal.into(), String::new()],
        ..Default::default()
    }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // The flags are `ChatChannel.tbl`'s: Say and the system channel are built at setup; Zone (0x68c) and Custom
    // (0x84) are joinable, Zone named after the chat zone.
    let rows = vec![
        row(2, 0x8, "System", "", ""),
        row(4, 0x1d, "Say", "say", "s"),
        row(6, 0xc, "Whisper", "whisper", "w"),
        row(9, 0x68c, "Zone", "zone", "z"),
        row(18, 0x84, "", "", "$1c"),
        row(25, 0x8, "Realm", "", ""),
    ];
    let texts: openstar_lua::communicator::TextLookup = Arc::new(|id| match id {
        100 => Some("Server".to_string()),
        200 => Some("Welcome".to_string()),
        0x6c => Some("Unknown".to_string()),
        0x8361e => Some("$1n has earned: $2n!".to_string()),
        0x8361f => Some("Guild $1n has earned: $2n!".to_string()),
        _ => None,
    });
    let mut zones = std::collections::HashMap::new();
    zones.insert(5, openstar_lua::zone::ZoneRow { name: "Thayd".into(), ..Default::default() });
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_chat_channels(rows)
            .with_chat_text_opt(Some(texts))
            .with_world_zones(zones)
            .with_achievements([(7, openstar_lua::AchievementRow { texts: [300, 0, 0], ..Default::default() })])
            .with_achievement_texts([(300, "Big {Hunter}".to_string())].into()),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChatSystemLib).unwrap();
    rt.eval("t", "ChatSystemLib = require 'ChatSystemLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

fn channel(kind: u16, id: u64) -> ChatChannelId {
    ChatChannelId { r#type: kind, id }
}

fn line(kind: u16, sender: &str, character_id: u64, text: &str) -> ChatMessage {
    ChatMessage {
        channel: channel(kind, 0),
        sender: ChatCharacterIdentity { realm_id: 1, character_id },
        sender_name: sender.into(),
        sender_realm: "Realm".into(),
        presence_state: 2,
        text: ChatText { text: text.into(), ..Default::default() },
        ..Default::default()
    }
}

fn segments_text(m: &EventArg) -> String {
    match m.get("arMessageSegments") {
        Some(EventArg::List(segs)) => segs
            .iter()
            .map(|s| match s.get("strText") {
                Some(EventArg::Str(t)) => t.clone(),
                _ => String::new(),
            })
            .collect(),
        _ => String::new(),
    }
}

#[test]
fn a_received_line_fires_chat_message_with_a_report_id() {
    let (_rt, units) = runtime();
    assert!(units.apply(&AnyMessage::ChatMessage(line(4, "Alice", 10, "hello"))));
    assert!(units.apply(&AnyMessage::ChatMessage(line(4, "Bob", 11, "there"))));
    let ev = units.drain_ui_events();
    assert_eq!(ev.len(), 2);
    assert_eq!(ev[0].name, "ChatMessage");
    assert_eq!(ev[0].args[0], EventArg::ChatChannel(4, 0));
    let m = &ev[0].args[1];
    assert_eq!(m.get("strSender"), Some(&EventArg::Str("Alice".into())));
    assert_eq!(m.get("strRealmName"), Some(&EventArg::Str("Realm".into())));
    assert_eq!(m.get("nPresenceState"), Some(&EventArg::Int(2)));
    assert_eq!(m.get("bSelf"), Some(&EventArg::Bool(false)));
    assert_eq!(m.get("nReportId"), Some(&EventArg::Int(1)));
    // No unit the client knows: no unitSource and no bubble.
    assert_eq!(m.get("unitSource"), None);
    assert_eq!(m.get("bShowChatBubble"), Some(&EventArg::Bool(false)));
    assert_eq!(segments_text(m), "hello");
    assert_eq!(ev[1].args[1].get("nReportId"), Some(&EventArg::Int(2)));
}

#[test]
fn received_lines_are_dropped_for_ignored_senders_and_missing_channels() {
    let (_rt, units) = runtime();
    let ignore = CharacterFriendEntry {
        friendship_uuid: 1,
        character: ItemCharacterIdentity { realm_id: 1, character_id: 10 },
        friendship_type: 1,
        ..Default::default()
    };
    units.apply(&AnyMessage::FriendshipSnapshot(FriendshipSnapshot { entries: vec![ignore], ..Default::default() }));
    units.drain_ui_events();
    units.apply(&AnyMessage::ChatMessage(line(4, "Alice", 10, "hidden")));
    // Zone (9) has not been joined yet.
    units.apply(&AnyMessage::ChatMessage(line(9, "Bob", 11, "nowhere")));
    // An account whisper from someone who is not an account friend.
    units.apply(&AnyMessage::ChatMessage(line(34, "Carl", 12, "psst")));
    assert!(units.drain_ui_events().is_empty());
}

#[test]
fn an_accepted_line_comes_back_as_the_players_own() {
    let (rt, units) = runtime();
    rt.eval("t", "ChatSystemLib.GetChannels()[2]:Send('hi <*>there<*>')").unwrap();
    let message_id = match units.drain_requests().as_slice() {
        [ClientRequest::ChatSend(m)] => m.text.message_id,
        other => panic!("{other:?}"),
    };
    assert_eq!(message_id, 1);
    let accepted = ChatMessageAccepted { message_id, sender_name: "Me".into(), ..Default::default() };
    units.apply(&AnyMessage::ChatMessageAccepted(accepted.clone()));
    let ev = units.drain_ui_events();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].args[0], EventArg::ChatChannel(4, 0));
    let m = &ev[0].args[1];
    assert_eq!(m.get("bSelf"), Some(&EventArg::Bool(true)));
    assert_eq!(m.get("strSender"), Some(&EventArg::Str("Me".into())));
    // The player's own line gets no report id; the role-play range splits the segments.
    assert_eq!(m.get("nReportId"), None);
    assert_eq!(segments_text(m), "hi there");
    // The slot is free again: a second answer shows nothing, and the next line takes slot 1.
    units.apply(&AnyMessage::ChatMessageAccepted(accepted));
    assert!(units.drain_ui_events().is_empty());
    rt.eval("t", "ChatSystemLib.GetChannels()[2]:Send('again')").unwrap();
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::ChatSend(m)] if m.text.message_id == 1));
}

#[test]
fn results_and_failed_whispers_free_the_slot() {
    let (rt, units) = runtime();
    rt.eval("t", "ChatSystemLib.GetChannels()[2]:Send('one') ChatSystemLib.GetChannels()[3]:Send('Nobody hi')").unwrap();
    assert_eq!(units.drain_requests().len(), 2);
    units.apply(&AnyMessage::ChatResult(ChatResult { channel: channel(4, 0), result: 6, message_id: 1 }));
    units.apply(&AnyMessage::ChatWhisperFailed(ChatWhisperFailed {
        target_name: "Nobody".into(),
        is_account_whisper: false,
        message_id: 2,
    }));
    let ev = units.drain_ui_events();
    assert_eq!(ev[0].name, "ChatResult");
    assert_eq!(ev[0].args, vec![EventArg::ChatChannel(4, 0), EventArg::Int(6)]);
    assert_eq!(ev[1].name, "ChatTellFailed");
    assert_eq!(ev[1].args, vec![EventArg::ChatChannel(6, 0), EventArg::Str("Nobody".into())]);
    // Both slots are free, so nothing comes back for them.
    units.apply(&AnyMessage::ChatMessageAccepted(ChatMessageAccepted { message_id: 1, ..Default::default() }));
    assert!(units.drain_ui_events().is_empty());
}

#[test]
fn system_lines_read_their_texts() {
    let (_rt, units) = runtime();
    let m = ChatSystemTextId { channel: channel(2, 0), sender_text_id: 100, text_id: 200 };
    units.apply(&AnyMessage::ChatSystemTextId(m.clone()));
    let ev = units.drain_ui_events();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].args[1].get("strSender"), Some(&EventArg::Str("Server".into())));
    assert_eq!(segments_text(&ev[0].args[1]), "Welcome");
    // Text 0 posts nothing.
    units.apply(&AnyMessage::ChatSystemTextId(ChatSystemTextId { text_id: 0, ..m }));
    assert!(units.drain_ui_events().is_empty());
}

#[test]
fn joined_channels_are_listed_numbered_and_left() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::ChatZoneChanged(ChatZoneChanged { zone_id: 5 }));
    let joined = |kind: u16, id: u64, name: &str| {
        AnyMessage::ChatChannelJoined(ChatChannelJoined {
            channel: channel(kind, id),
            name: name.into(),
            member_flags: 1,
            ..Default::default()
        })
    };
    units.apply(&joined(9, 77, ""));
    units.apply(&joined(18, 3, "Lounge"));
    units.apply(&joined(18, 4, "Den"));
    let ev = units.drain_ui_events();
    let names: Vec<&str> = ev.iter().map(|e| e.name).collect();
    assert_eq!(names, ["ChatZoneChange", "ChatJoin", "ChatJoin", "ChatJoin"]);
    assert_eq!(ev[0].args, vec![EventArg::Str("Thayd".into())]);
    // Zone keeps its plain commands; each custom channel takes the lowest free number for `$1c`.
    let show = "local s = '' for _, c in ipairs(ChatSystemLib.GetChannels()) do if c:GetType() >= 9 and c:GetType() <= 18 then \
        s = s .. string.format('%d %s [%s] %s|', c:GetType(), c:GetName(), c:GetCommand(), tostring(c:IsOwner())) \
        end end return s";
    assert_eq!(eval(&rt, show), r#"MultiValue([String("9 Zone [zone] false|18 Lounge [] true|18 Den [] true|")])"#);
    let split = |s: &str| eval(&rt, &format!("local t = ChatSystemLib.SplitInput('{s}') return t.channelCommand and t.channelCommand:GetName()"));
    assert_eq!(split("/1 hi"), r#"MultiValue([String("Lounge")])"#);
    assert_eq!(split("/2 hi"), r#"MultiValue([String("Den")])"#);
    assert_eq!(split("/z hi"), r#"MultiValue([String("Zone")])"#);

    units.apply(&AnyMessage::ChatChannelLeft(ChatChannelLeft { channel: channel(18, 3), reason: 1 }));
    let ev = units.drain_ui_events();
    assert_eq!(ev[0].name, "ChatLeave");
    assert_eq!(ev[0].args, vec![EventArg::ChatChannel(18, 3), EventArg::Bool(true), EventArg::Bool(false)]);
    assert_eq!(eval(&rt, show), r#"MultiValue([String("9 Zone [zone] false|18 Den [] true|")])"#);
    // A setup channel (no flag 0x80) is not left.
    units.apply(&AnyMessage::ChatChannelLeft(ChatChannelLeft { channel: channel(4, 0), reason: 0 }));
    assert!(units.drain_ui_events().is_empty());
}

#[test]
fn realm_broadcasts_go_on_the_realm_channel() {
    let (_rt, units) = runtime();
    for tier in [0, 1, 2] {
        assert!(units.apply(&AnyMessage::RealmBroadcast(RealmBroadcast { tier, text: "Restart soon".into() })));
    }
    let ev = units.drain_ui_events();
    let names: Vec<&str> = ev.iter().map(|e| e.name).collect();
    assert_eq!(
        names,
        ["RealmBroadcastTierHigh", "ChatMessage", "RealmBroadcastTierMedium", "ChatMessage", "ChatMessage"]
    );
    assert_eq!(ev[0].args, [EventArg::Str("Restart soon".into())]);
    assert_eq!(ev[1].args[0], EventArg::ChatChannel(25, 0));
    assert_eq!(ev[1].args[1].get("strSender"), Some(&EventArg::Str(String::new())));
    assert_eq!(segments_text(&ev[1].args[1]), "Restart soon");
}

#[test]
fn a_realm_first_is_announced_on_the_realm_channel() {
    let (_rt, units) = runtime();
    let announce = |id, is_guild, name: &str| {
        AnyMessage::RealmFirstAchievementAnnounce(RealmFirstAchievementAnnounce {
            achievement_id: id,
            is_guild,
            achiever_name: name.into(),
        })
    };
    // The name goes in as it is; the title is formatted.
    assert!(units.apply(&announce(7, false, "Mira {x}")));
    assert!(units.apply(&announce(7, true, "")));
    // A row the client does not have: nothing.
    assert!(units.apply(&announce(8, false, "Mira")));
    let ev = units.drain_ui_events();
    let names: Vec<&str> = ev.iter().map(|e| e.name).collect();
    assert_eq!(
        names,
        ["ChatMessage", "RealmFirstAchievementAnnounce", "ChatMessage", "RealmFirstAchievementAnnounce"]
    );
    assert_eq!(ev[0].args[0], EventArg::ChatChannel(25, 0));
    assert_eq!(segments_text(&ev[0].args[1]), "Mira {x} has earned: Big !");
    assert_eq!(
        ev[1].args,
        [
            EventArg::Int(7),
            EventArg::Bool(false),
            EventArg::Str("Mira {x}".into()),
            EventArg::Str("Mira {x} has earned: Big !".into()),
        ]
    );
    assert_eq!(segments_text(&ev[2].args[1]), "Guild Unknown has earned: Big !");
}
