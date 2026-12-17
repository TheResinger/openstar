//! `Game.IncidentReport` (`FUN_14073e860`) and the natives that prepare one: `GameLib.PrepareInfractionReport` /
//! `GetLastTargetedPlayerName`, `ChatSystemLib.PrepareInfractionReport`, `FriendshipLib.PrepareInfractionReportInvite`,
//! `GroupLib.PrepareInfractionReportInvite`, `P2PTrading.PrepareInfractionReport`,
//! `GuildLib.PrepareInfractionReportInvite` and `HousingLib.PrepareInfractionReport`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::incident_report::{ChatReportLine, REPORT_TEXTS};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountFriendInvite, AnyMessage, CharacterFriendInvite, CharacterIdentity, FriendshipAccountInvitesSnapshot,
    FriendshipInvitesSnapshot, GroupInvited, GroupMemberInfo, GuildInviteNotify,
    HousingNeighborInvite, ItemCharacterIdentity, P2PTradeInvite, WString,
};
use openstar_lua::{
    ChatSystemLib, FriendshipLib, GameInfo, GameLib, GroupLib, GuildLib, HousingLib, LuaRuntime, P2PTradingLib,
    UnitState, Units,
};

const PLAYER: u32 = 1;
const ANN: u32 = 2;
const BOB: u32 = 3;
const CRAB: u32 = 4;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let strings = ["Report $1n for $2n? \\n\\n$3n", "Unknown", "Spam", "Botting", "hacks or cheats", "being AFK"];
    let texts: HashMap<u32, String> = REPORT_TEXTS.iter().zip(strings).map(|(&id, s)| (id, s.to_owned())).collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    units.insert(PLAYER, UnitState { kind: 0x14, name: "Me".into(), ..Default::default() });
    units.insert(ANN, UnitState { kind: 0x14, name: "Ann".into(), character: Some((1, 70)), ..Default::default() });
    units.insert(BOB, UnitState { kind: 0x17, name: "Bob".into(), ..Default::default() });
    units.insert(CRAB, UnitState { kind: 0x05, name: "Crab".into(), ..Default::default() });
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(ChatSystemLib).unwrap();
    rt.register(FriendshipLib).unwrap();
    rt.register(GroupLib).unwrap();
    rt.register(P2PTradingLib).unwrap();
    rt.register(GuildLib).unwrap();
    rt.register(HousingLib).unwrap();
    rt.register_catalog().unwrap();
    rt.eval(
        "t",
        "GameLib = require 'GameLib'; ChatSystemLib = require 'ChatSystemLib' \
         FriendshipLib = require 'FriendshipLib'; GroupLib = require 'GroupLib'; P2PTrading = require 'P2PTrading' \
         IncidentReportLib = require 'IncidentReportLib' \
         GuildLib = require 'GuildLib'; HousingLib = require 'HousingLib' \
         function show(r) if not r then return 'nil' end \
           return table.concat({tostring(r:GetName()), tostring(r:GetSource()), tostring(r:GetReason()), \
             r:GetDescription()}, '|') end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v: Vec<String> = rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect();
    v.join(" ")
}

#[test]
fn the_last_targeted_players() {
    let (rt, units) = runtime();
    let names = "return GameLib.GetLastTargetedPlayerName(1), GameLib.GetLastTargetedPlayerName(2)";
    assert_eq!(eval(&rt, names), "Nil Nil");
    // A creature or the player itself is not kept.
    units.set_player_target(CRAB);
    units.set_player_target(PLAYER);
    assert_eq!(eval(&rt, names), "Nil Nil");
    units.set_player_target(ANN);
    units.set_player_target(BOB);
    assert_eq!(eval(&rt, names), r#"String("Bob") String("Ann")"#);
    // The one in slot 1 swaps back to slot 0.
    units.set_player_target(ANN);
    assert_eq!(eval(&rt, names), r#"String("Ann") String("Bob")"#);
    assert_eq!(eval(&rt, "return GameLib.GetLastTargetedPlayerName(3)"), "Nil");

    // A slot as the input: source 4 (InWorld), reason 1 (Bot) by default.
    assert_eq!(
        eval(&rt, "return show(GameLib.PrepareInfractionReport(1)), show(GameLib.PrepareInfractionReport(2, 3))"),
        r#"String("Ann|4|1|Report Ann for Botting? \\n\\n") String("Bob|4|3|Report Bob for being AFK? \\n\\n")"#
    );
    assert_eq!(eval(&rt, "return GameLib.PrepareInfractionReport(3)"), "Nil");
}

#[test]
fn a_name_or_nothing_as_the_input() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(&rt, "return show(GameLib.PrepareInfractionReport('Zed')), show(GameLib.PrepareInfractionReport())"),
        r#"String("Zed|0|1|Report Zed for Botting? \\n\\n") String("nil|0|1|Report Unknown for Botting? \\n\\n")"#
    );
    assert_eq!(eval(&rt, "return GameLib.PrepareInfractionReport('')"), "Nil");
}

#[test]
fn the_report_methods() {
    let (rt, _) = runtime();
    rt.eval("t", "r = GameLib.PrepareInfractionReport('Zed')").unwrap();
    assert_eq!(eval(&rt, "return #r:GetAvailableReasons(), IncidentReportLib.is(r), IncidentReportLib.is({})"),
        "Integer(4) Boolean(true) Boolean(false)");
    // Reasons past 3 are ignored.
    rt.eval("t", "r:SetReason(2) r:SetReason(7)").unwrap();
    assert_eq!(eval(&rt, "return show(r)"), r#"String("Zed|0|2|Report Zed for hacks or cheats? \\n\\n")"#);
    assert_eq!(eval(&rt, "return r:SetName('Kim'), r:GetName()"), r#"Boolean(true) String("Kim")"#);
    assert_eq!(eval(&rt, "return r:GetPermanentIgnore()"), "Nil");
    rt.eval("t", "r:SetPermanentIgnore(true)").unwrap();
    assert_eq!(eval(&rt, "return r:GetPermanentIgnore()"), "Boolean(true)");
    // The same object is equal to itself only.
    assert_eq!(
        eval(&rt, "local s = r return r == s, r == GameLib.PrepareInfractionReport('Zed')"),
        "Boolean(true) Boolean(false)"
    );
}

#[test]
fn chat_lines() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return ChatSystemLib.PrepareInfractionReport(7)"), "Nil");
    units.add_chat_report_line(7, ChatReportLine { character: (1, 9), name: "Spammer".into(), text: "buy gold".into() });
    let r = "local r = ChatSystemLib.PrepareInfractionReport(7) ";
    // Chat offers only Spam, and its name cannot be changed.
    assert_eq!(
        eval(&rt, &format!("{r} return show(r), #r:GetAvailableReasons(), r:SetName('x')")),
        r#"String("Spammer|5|0|Report Spammer for Spam? \\n\\nbuy gold") Integer(1) Boolean(false)"#
    );
    assert_eq!(eval(&rt, &format!("{r} r:SetReason(1) return r:GetReason()")), "Integer(0)");
}

#[test]
fn friend_invites() {
    let (rt, units) = runtime();
    let invite = CharacterFriendInvite {
        invite_uuid: 99,
        inviter: ItemCharacterIdentity { realm_id: 1, character_id: 6 },
        note: "hi".into(),
        character_name: "Bob".into(),
        ..Default::default()
    };
    units.apply(&AnyMessage::FriendshipInvitesSnapshot(FriendshipInvitesSnapshot { invites: vec![invite] }));
    let account = AccountFriendInvite {
        invite_uuid: 50,
        invite_type: 1,
        display_name: "Stranger".into(),
        note: "add me".into(),
        ..Default::default()
    };
    let snap = FriendshipAccountInvitesSnapshot { unknown_0: 0, invites: vec![account] };
    units.apply(&AnyMessage::FriendshipAccountInvitesSnapshot(snap));
    let ids = "local a = FriendshipLib.GetInviteList()[1].nId local b = FriendshipLib.GetAccountInviteList()[1].nId ";
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{ids} return show(FriendshipLib.PrepareInfractionReportInvite(a)), \
                 show(FriendshipLib.PrepareInfractionReportInvite(b)), FriendshipLib.PrepareInfractionReportInvite(999)"
            )
        ),
        r#"String("Bob|2|0|Report Bob for Spam? \\n\\nhi") String("Stranger|9|0|Report Stranger for Spam? \\n\\nadd me") Nil"#
    );
}

#[test]
fn group_invites_and_trades() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GroupLib.PrepareInfractionReportInvite(), P2PTrading.PrepareInfractionReport()"), "Nil Nil");
    let info = |name: &str| GroupMemberInfo { name: WString::from(name), ..Default::default() };
    units.apply(&AnyMessage::GroupInvited(GroupInvited {
        group_id: 5,
        leader_index: 0,
        inviter_index: 1,
        members: vec![info("Lea"), info("Ivy")],
    }));
    assert_eq!(
        eval(&rt, "return show(GroupLib.PrepareInfractionReportInvite())"),
        r#"String("Ivy|3|0|Report Ivy for Spam? \\n\\n")"#
    );
    units.apply(&AnyMessage::P2PTradeInvite(P2PTradeInvite { initiator_unit_id: ANN }));
    assert_eq!(
        eval(&rt, "return show(P2PTrading.PrepareInfractionReport())"),
        r#"String("Ann|8|0|Report Ann for Spam? \\n\\n")"#
    );
}

#[test]
fn guild_invites() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GuildLib.PrepareInfractionReportInvite()"), "Nil");
    // Wire order: the inviter's name (+0x00), then the guild's (+0x08); the event passes the guild's first.
    units.apply(&AnyMessage::GuildInviteNotify(GuildInviteNotify {
        inviter_name: WString::from("Ivy"),
        guild_name: WString::from("Nexus Watch"),
        guild_flags: 0b0101,
        guild_type: 1,
        guild_id: 77,
    }));
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "GuildInvite");
    let flags = concat!(
        r#"Table([("bTax", Bool(true)), ("bRecruiting", Bool(false)), "#,
        r#"("bMercenary", Bool(true)), ("bRename", Bool(false))])"#
    );
    assert_eq!(events[0].1, format!(r#"[Str("Nexus Watch"), Str("Ivy"), Int(1), {flags}]"#));
    // Source 6 (GuildRequest): the inviter's name, the guild's name as the text.
    let report = "local r = GuildLib.PrepareInfractionReportInvite() \
        return show(r), #r:GetAvailableReasons()";
    assert_eq!(eval(&rt, report), r#"String("Ivy|6|0|Report Ivy for Spam? \\n\\nNexus Watch") Integer(1)"#);
    // Answering sends 0x0490 and leaves the invite pending.
    rt.eval("t", "GuildLib.Decline()").unwrap();
    let sent: Vec<_> = units.drain_requests().iter().map(|r| format!("{r:?}")).collect();
    assert_eq!(sent, ["GuildInviteRespond(GuildInviteRespond { accepted: false })"]);
    assert_eq!(eval(&rt, "return GuildLib.PrepareInfractionReportInvite():GetName()"), r#"String("Ivy")"#);
}

#[test]
fn neighbor_invites() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return HousingLib.PrepareInfractionReport()"), "Nil");
    let invite = |realm: u16, id: u64, name: &str| {
        AnyMessage::HousingNeighborInvite(HousingNeighborInvite {
            inviter: CharacterIdentity { realm_id: realm, character_id: id },
            inviter_name: WString::from(name),
        })
    };
    // An inviter without a realm is kept and announced, but not reported.
    units.apply(&invite(0, 9, "Zed"));
    assert_eq!(eval(&rt, "return HousingLib.PrepareInfractionReport()"), "Nil");
    units.apply(&invite(2, 41, "Ivy"));
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(
        events,
        [
            ("HousingNeighborInviteRecieved", r#"[Str("Zed")]"#.to_string()),
            ("HousingNeighborInviteRecieved", r#"[Str("Ivy")]"#.to_string()),
        ]
    );
    // Source 10 (NeighborRequest): no reasons to choose from.
    assert_eq!(
        eval(&rt, "local r = HousingLib.PrepareInfractionReport() return show(r), #r:GetAvailableReasons()"),
        r#"String("Ivy|10|0|Report Ivy for Spam? \\n\\n") Integer(0)"#
    );
    rt.eval("t", "HousingLib.NeighborInviteAccept()").unwrap();
    assert_eq!(eval(&rt, "return HousingLib.PrepareInfractionReport():GetName()"), r#"String("Ivy")"#);
}
