//! `ChatSystemLib.GetEmotes` (`FUN_1407312b0`): the chat manager's emote commands, one per `Emotes.tbl` row.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::chat::ChatChannelRow;
use openstar_lua::{ChatSystemLib, ClientRequest, LuaRuntime, Units};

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
        universal: Default::default(),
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
fn chat_text_is_capped_and_tags_are_parsed() {
    use openstar_lua::ui_event::EventArg;
    let (rt, units) = channel_runtime();
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, string.rep('a', 600))").unwrap();
    let ev = units.drain_ui_events();
    let Some(EventArg::List(segs)) = ev[0].args[1].get("arMessageSegments") else { panic!() };
    let Some(EventArg::Str(text)) = segs[0].get("strText") else { panic!() };
    assert_eq!(text.len(), 499);
    // A `<` that starts no tag is text.
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, '1 < 2 <P>')").unwrap();
    let ev = units.drain_ui_events();
    let Some(EventArg::List(segs)) = ev[0].args[1].get("arMessageSegments") else { panic!() };
    assert_eq!(segs[0].get("strText"), Some(&EventArg::Str("1 < 2 <P>".into())));
    // `<#>` opens an alien range (its own segment) and `<!>` closes it; `<#` without `>` is text.
    rt.eval("t", "ChatSystemLib.PostOnChannel(24, 'a <#>b<!> <#c')").unwrap();
    let ev = units.drain_ui_events();
    let Some(EventArg::List(segs)) = ev[0].args[1].get("arMessageSegments") else { panic!() };
    let got: Vec<_> = segs.iter().map(|s| (s.get("strText").cloned(), s.get("bAlien").cloned())).collect();
    let seg = |t: &str, alien| (Some(EventArg::Str(t.into())), Some(EventArg::Bool(alien)));
    assert_eq!(got, [seg("a ", false), seg("b", true), seg(" <#c", false)]);
}

/// Command (1), Say (4, universal `say` / `s`), Whisper (6), Support (19, not listed) and the Lua handlers the
/// tests record with.
fn send_runtime() -> (LuaRuntime, Rc<Units>) {
    let mut say = row(4, 0x1d, "Say");
    say.command = "say".into();
    say.universal = ["say".into(), "s".into()];
    let mut support = row(19, 0x10c, "Support");
    support.abbreviation = "X".into();
    let rows = vec![row(1, 0xc, "Command"), say, row(6, 0xc, "Whisper"), support];
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_chat_channels(rows)
            .with_say_command("say".into())
            .with_ui_texts([(openstar_lua::chat::UNKNOWN_COMMAND_TEXT, "Unknown command".into())].into())
            .with_emotes(vec!["wave".into(), String::new()])
            .with_emote_universal_commands(vec![["Bow".into(), String::new()], Default::default()]),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChatSystemLib).unwrap();
    rt.eval(
        "t",
        "ChatSystemLib = require 'ChatSystemLib' Log = {} \
         Obj = { \
           OnChat = function(self, ch, m) \
             local s = ch:GetType() .. ' ' .. m.strSender .. ' ' .. tostring(m.bShowChatBubble) .. ' ' \
               .. tostring(m.unitSource) .. ' ' .. m.nPremiumTier \
             for _, seg in ipairs(m.arMessageSegments) do \
               s = s .. '|' .. seg.strText .. ':' .. tostring(seg.bAlien) .. tostring(seg.bRolePlay) end \
             Log[#Log + 1] = s end, \
           OnResult = function(self, ch, r) Log[#Log + 1] = 'result ' .. ch:GetType() .. ' ' .. r end, \
           OnFoo = function(self, c, rest) Log[#Log + 1] = 'foo ' .. c .. ' [' .. rest .. ']' end } \
         Apollo.RegisterEventHandler('ChatMessage', 'OnChat', Obj) \
         Apollo.RegisterEventHandler('ChatResult', 'OnResult', Obj) \
         Apollo.RegisterSlashCommand('foo', 'OnFoo', Obj)",
    )
    .unwrap();
    (rt, units)
}

/// Fires the queued UI events, then returns the log the handlers wrote and clears it.
fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, '\\n') Log = {} return s")
}

fn sent(units: &Units) -> Vec<String> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::ChatSend(m) => format!(
                "send {} {} #{} {:?} {}",
                m.channel.r#type,
                m.channel.id,
                m.text.message_id,
                m.text.text.to_string_lossy(),
                m.text.formats.len()
            ),
            ClientRequest::ChatWhisperSend(m) => format!(
                "whisper {:?} {:?} #{} {:?}",
                m.target_name.to_string_lossy(),
                m.target_realm.to_string_lossy(),
                m.text.message_id,
                m.text.text.to_string_lossy()
            ),
            ClientRequest::ChatChannelJoin(m) => format!(
                "join {} {:?} {:?} {}",
                m.channel_type,
                m.channel_name.to_string_lossy(),
                m.password.to_string_lossy(),
                m.options
            ),
            ClientRequest::ServerConsoleCommand(m) => format!("console {:?}", m.command.to_string_lossy()),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn post_fires_chat_message_with_segments() {
    let (rt, units) = send_runtime();
    // Type 40 has no channel, so the line goes to Say; the alien range is its own segment.
    rt.eval("t", "ChatSystemLib.PostOnChannel(40, 'hi <#>there<!> x', 'Bob')").unwrap();
    assert_eq!(log(&rt), r#"MultiValue([String("4 Bob false nil 0|hi :falsefalse|there:truefalse| x:falsefalse")])"#);
    // A channel with row flag 0x100 posts nothing; argument 5 is not read without a known unit.
    rt.eval("t", "ChatSystemLib.PostOnChannel(19, 'x') ChatSystemLib.PostOnChannel(4, 'y', nil, nil, 1)").unwrap();
    assert_eq!(log(&rt), r#"MultiValue([String("4  false nil 0|y:falsefalse")])"#);
    // A channel handle posts on its own channel.
    let post = "for _, c in ipairs(ChatSystemLib.GetChannels()) do if c:GetType() == 6 then c:Post('w', 'Al') end end";
    rt.eval("t", post).unwrap();
    assert_eq!(log(&rt), r#"MultiValue([String("6 Al false nil 0|w:falsefalse")])"#);
    assert!(units.drain_requests().is_empty());
}

#[test]
fn commands_send_on_their_channels() {
    let (rt, units) = send_runtime();
    rt.eval(
        "t",
        "ChatSystemLib.Command('hello') ChatSystemLib.Command('/S again <*>rp') ChatSystemLib.Command('/say') \
         ChatSystemLib.Command('/W Bob Smith-Realm hi there') ChatSystemLib.Command('')",
    )
    .unwrap();
    assert_eq!(
        sent(&units),
        [
            r#"send 4 0 #1 "hello" 0"#,
            r#"send 4 0 #2 "again rp" 1"#,
            r#"whisper "Bob Smith" "Realm" #3 "hi there""#,
        ]
    );
    // A name the map does not have runs its Lua slash command; an emote command is not built and sends nothing.
    rt.eval("t", "ChatSystemLib.Command('/foo  a b') ChatSystemLib.Command('/bow') ChatSystemLib.Command('/nope x')")
        .unwrap();
    assert_eq!(log(&rt), r#"MultiValue([String("foo foo [a b]")])"#);
    assert!(units.drain_requests().is_empty());
    // A pending slot is free again after 30 s.
    units.set_clock(30_000);
    rt.eval("t", "ChatSystemLib.Command('later')").unwrap();
    assert_eq!(sent(&units), [r#"send 4 0 #1 "later" 0"#]);
}

/// `/c` and `/cc` (`FUN_14063fb40`) send the rest of the line to the server as 0x03E0 (`FUN_14063fb10`). Here the
/// Command channel's abbreviation `C` was registered first and keeps `/c`; the real channels and emotes have no `c`.
#[test]
fn console_commands_go_to_the_server() {
    let (rt, units) = send_runtime();
    rt.eval("t", "ChatSystemLib.Command('/cc character level 50') ChatSystemLib.Command('/CC  help')").unwrap();
    assert_eq!(sent(&units), [r#"console "character level 50""#, r#"console "help""#]);
    assert_eq!(eval(&rt, "return Apollo.ParseInput('/cc x')"), r#"MultiValue([String("")])"#);
    assert_eq!(sent(&units), [r#"console "x""#]);
}

/// `Apollo.ParseInput` (`FUN_14011b630`) runs the line as `Command` does and returns `FUN_14011b780`'s answer: text
/// 0x16 only for a command neither the map nor a `SlashCmd_` handler has.
#[test]
fn parse_input_returns_the_command_answer() {
    let (rt, units) = send_runtime();
    assert_eq!(
        eval(&rt, "return Apollo.ParseInput('/nope x'), Apollo.ParseInput('/foo y'), Apollo.ParseInput('/bow')"),
        r#"MultiValue([String("Unknown command"), String(""), String("")])"#
    );
    assert_eq!(log(&rt), r#"MultiValue([String("foo foo [y]")])"#);
    assert_eq!(
        eval(&rt, "local P = Apollo.ParseInput return P('hi'), P(''), P('/  '), P()"),
        r#"MultiValue([String(""), String(""), String(""), String("")])"#
    );
    assert_eq!(sent(&units), [r#"send 4 0 #1 "hi" 0"#]);
    // A number reads as its text; a table as "".
    let got = eval(&rt, "return Apollo.ParseInput({}), Apollo.ParseInput(5)");
    assert_eq!(got, r#"MultiValue([String(""), String("")])"#);
    assert_eq!(sent(&units), [r#"send 4 0 #2 "5" 0"#]);
}

#[test]
fn send_reports_a_truncated_line() {
    let (rt, units) = send_runtime();
    let send = "for _, c in ipairs(ChatSystemLib.GetChannels()) do \
        if c:GetType() == 4 then c:Send(string.rep('a', 600)) end end";
    rt.eval("t", send).unwrap();
    assert_eq!(log(&rt), r#"MultiValue([String("result 4 19")])"#);
    let reqs = units.drain_requests();
    let [ClientRequest::ChatSend(m)] = reqs.as_slice() else { panic!("{reqs:?}") };
    assert_eq!(m.text.text.0.len(), 499);
    // An empty line sends nothing; a non-string is an argument error.
    rt.eval("t", "ChatSystemLib.GetChannels()[1]:Send('')").unwrap();
    assert!(units.drain_requests().is_empty());
    assert!(rt.eval("t", "ChatSystemLib.GetChannels()[1]:Send({})").is_err());
}

#[test]
fn split_input_names_the_command_and_channel() {
    let (rt, _) = send_runtime();
    let show = |line: &str| {
        eval(
            &rt,
            &format!(
                "local t = ChatSystemLib.SplitInput('{line}') return t.strCommand, t.strMessage, \
                 t.channelCommand and t.channelCommand:GetType(), t.bValidCommand"
            ),
        )
    };
    assert_eq!(
        show("/s hello there"),
        r#"MultiValue([String("s"), String("hello there"), Integer(4), Boolean(true)])"#
    );
    assert_eq!(show("/FOO x"), r#"MultiValue([String("FOO"), String("x"), Integer(1), Nil])"#);
    assert_eq!(show("/foo x"), r#"MultiValue([String("foo"), String("x"), Integer(1), Boolean(true)])"#);
    assert_eq!(show("/wave"), r#"MultiValue([String("wave"), String(""), Integer(1), Boolean(true)])"#);
    assert_eq!(show("/nope"), r#"MultiValue([String("nope"), String(""), Integer(1), Nil])"#);
    assert_eq!(show("plain text"), r#"MultiValue([String(""), String("plain text"), Nil, Nil])"#);
}

#[test]
fn get_commands_lists_native_and_lua_commands() {
    let (rt, _) = send_runtime();
    assert_eq!(
        eval(&rt, "return table.concat(ChatSystemLib.GetCommands(), ',')"),
        concat!(
            r#"MultiValue([String(",Bow,C,cc,Command0,commandcmd,foo,S,say,Say0,Support0,supportcmd,W,wave,"#,
            r#"Whisper0,whispercmd,X")])"#
        )
    );
}

#[test]
fn join_channel_asks_for_a_custom_channel() {
    let (rt, units) = send_runtime();
    let join = "ChatSystemLib.JoinChannel('Traders', 'pw', 1) ChatSystemLib.JoinChannel('Open') \
        ChatSystemLib.JoinChannel(9)";
    rt.eval("t", join).unwrap();
    assert_eq!(sent(&units), [r#"join 18 "Traders" "pw" 1"#, r#"join 18 "Open" "" 0"#, r#"join 18 "9" "" 0"#]);
    assert!(rt.eval("t", "ChatSystemLib.JoinChannel()").is_err());
}
