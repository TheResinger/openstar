//! `ChatSystemLib.GetEmotes` (`FUN_1407312b0`): the chat manager's emote commands, one per `Emotes.tbl` row.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::chat::ChatChannelRow;
use openstar_lua::{ChatSystemLib, LuaRuntime, Units};

fn runtime(emotes: &[&str]) -> LuaRuntime {
    let units = Units::new(Formulas::from_rows([])).with_emotes(emotes.iter().map(|s| s.to_string()).collect());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(units));
    rt.register(ChatSystemLib).unwrap();
    rt.eval("t", "ChatSystemLib = require 'ChatSystemLib'").unwrap();
    rt
}

const SHOW: &str = "local t = ChatSystemLib.GetEmotes() local s = #t .. ':' \
    for i, e in ipairs(t) do s = s .. '[' .. e .. ']' end return s";

#[test]
fn emotes_list_every_row_in_order() {
    // A row whose command has no text still has its (empty) entry.
    let rt = runtime(&["wave", "", "dance"]);
    assert_eq!(format!("{:?}", rt.eval("t", SHOW).unwrap()), r#"MultiValue([String("3:[wave][][dance]")])"#);
}

#[test]
fn emotes_are_empty_without_the_table() {
    let rt = runtime(&[]);
    assert_eq!(format!("{:?}", rt.eval("t", SHOW).unwrap()), r#"MultiValue([String("0:")])"#);
}

fn row(id: u32, flags: u32, name: &str) -> ChatChannelRow {
    ChatChannelRow {
        id,
        flags,
        name: name.into(),
        command: format!("{}cmd", name.to_lowercase()),
        abbreviation: name[..1].into(),
        alternates: [format!("{name}0"), String::new()],
    }
}

fn channel_runtime() -> (LuaRuntime, Rc<Units>) {
    // Row order is not type order; Zone (flag 0x80) and LFG (no flag 0x8) are not built at setup, Support (0x100)
    // is built but not listed.
    let rows = vec![
        row(6, 0xc, "Whisper"),
        row(4, 0x1d, "Say"),
        row(9, 0x68c, "Zone"),
        row(12, 0x40, "LFG"),
        row(7, 0x1c, "Party"),
        row(19, 0x10c, "Support"),
        row(24, 0x8, "Combat"),
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_chat_channels(rows));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChatSystemLib).unwrap();
    rt.eval("t", "ChatSystemLib = require 'ChatSystemLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

#[test]
fn channels_list_the_setup_channels_by_type() {
    let (rt, _) = channel_runtime();
    let show = "local s = '' for _, c in ipairs(ChatSystemLib.GetChannels()) do \
        s = s .. string.format('%d %s %s %s %s %s %s|', c:GetType(), c:GetUniqueId(), c:GetName(), c:GetCommand(), \
        c:GetAbbreviation(), c:GetAlternate(0), tostring(c:CanSend())) end return s";
    assert_eq!(
        eval(&rt, show),
        r#"MultiValue([String("4 4 Say saycmd S Say0 true|6 6 Whisper whispercmd W Whisper0 true|7 7 Party partycmd P Party0 false|24 24 Combat combatcmd C Combat0 false|")])"#
    );
    // Alternate 2 does not exist; IsCustom and the member flags are false.
    assert_eq!(
        eval(&rt, "local c = ChatSystemLib.GetChannels()[1] return select('#', c:GetAlternate(2)), c:IsCustom(), c:IsOwner(), c:IsMuted()"),
        r#"MultiValue([Integer(0), Boolean(false), Boolean(false), Boolean(false)])"#
    );
}

#[test]
fn channel_state_is_kept_per_channel() {
    let (rt, _) = channel_runtime();
    let code = "local a, b = ChatSystemLib.GetChannels()[1], ChatSystemLib.GetChannels()[2] \
        a:SetProfanity(true) a:SetData({ n = 5 }) \
        local a2 = ChatSystemLib.GetChannels()[1] \
        return a2:GetProfanity(), b:GetProfanity(), a2:GetData().n, b:GetData(), a == a2, a == b";
    assert_eq!(
        eval(&rt, code),
        "MultiValue([Boolean(true), Boolean(false), Integer(5), Nil, Boolean(true), Boolean(false)])"
    );
}

#[test]
fn post_on_channel_queues_a_chat_message() {
    use openstar_lua::ui_event::EventArg;
    use openstar_lua::UnitState;
    let (rt, units) = channel_runtime();
    units.insert(7, UnitState { premium_tier: 2, ..Default::default() });
    rt.lua().globals().set("U", openstar_lua::unit::LuaUnit(7)).unwrap();
    // Combat (24): a line with a sender, a known unit and a bubble.
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, 'hit\\1 for 5', 'Bob', U, 1)").unwrap();
    let ev = units.drain_ui_events();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].name, "ChatMessage");
    assert_eq!(ev[0].args[0], EventArg::ChatChannel(24, 0));
    let m = &ev[0].args[1];
    assert_eq!(m.get("strSender"), Some(&EventArg::Str("Bob".into())));
    assert_eq!(m.get("strRealmName"), Some(&EventArg::Str(String::new())));
    assert_eq!(m.get("unitSource"), Some(&EventArg::Unit(7)));
    assert_eq!(m.get("bShowChatBubble"), Some(&EventArg::Bool(true)));
    assert_eq!(m.get("nPremiumTier"), Some(&EventArg::Int(2)));
    assert_eq!(m.get("bSelf"), Some(&EventArg::Bool(false)));
    // The control character is dropped; one plain segment.
    let segment = EventArg::Table(vec![
        ("bAlien", EventArg::Bool(false)),
        ("bRolePlay", EventArg::Bool(false)),
        ("bProfanity", EventArg::Bool(false)),
        ("strText", EventArg::Str("hit for 5".into())),
    ]);
    assert_eq!(m.get("arMessageSegments"), Some(&EventArg::List(vec![segment])));

    // No sender: ""; no unit, so the bubble argument is not read; an unknown type falls back to Say (4).
    rt.eval("t", "ChatSystemLib.PostOnChannel(99, 'x', nil, nil, 'not a number')").unwrap();
    let ev = units.drain_ui_events();
    assert_eq!(ev[0].args[0], EventArg::ChatChannel(4, 0));
    assert_eq!(ev[0].args[1].get("strSender"), Some(&EventArg::Str(String::new())));
    assert_eq!(ev[0].args[1].get("unitSource"), None);
    assert_eq!(ev[0].args[1].get("nPremiumTier"), Some(&EventArg::Int(0)));
    // With a unit, the bubble argument must be a number.
    assert!(rt.eval("t", "ChatSystemLib.PostOnChannel(24, 'x', '', U, true)").is_err());
    // Support (flag 0x100) fires nothing.
    rt.eval("t", "ChatSystemLib.PostOnChannel(19, 'x')").unwrap();
    assert!(units.drain_ui_events().is_empty());
    // A non-number type is an argument error.
    assert!(rt.eval("t", "ChatSystemLib.PostOnChannel('Say', 'x')").is_err());
}

#[test]
fn chat_text_is_capped_and_tags_are_not_parsed_yet() {
    use openstar_lua::ui_event::EventArg;
    let (rt, units) = channel_runtime();
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, string.rep('a', 600))").unwrap();
    let ev = units.drain_ui_events();
    let Some(EventArg::List(segs)) = ev[0].args[1].get("arMessageSegments") else { panic!() };
    let Some(EventArg::Str(text)) = segs[0].get("strText") else { panic!() };
    assert_eq!(text.len(), 499);
    // A `<` that starts no tag is text; `<#` (alien) is not parsed yet.
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, '1 < 2 <P>')").unwrap();
    let ev = units.drain_ui_events();
    let Some(EventArg::List(segs)) = ev[0].args[1].get("arMessageSegments") else { panic!() };
    assert_eq!(segs[0].get("strText"), Some(&EventArg::Str("1 < 2 <P>".into())));
    let err = rt.eval("t", "ChatSystemLib.PostOnChannel(24, 'a <#b')").unwrap_err().to_string();
    assert!(err.contains("FUN_140402720"), "{err}");
}
