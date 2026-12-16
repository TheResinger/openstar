//! `GuildLib.GetGuilds` (`FUN_14075c0d0`) and the `Game.Guild` getters over the list 0x0497 GuildSnapshot,
//! 0x0493 GuildJoined and 0x0495 GuildLeft keep.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, GuildIdentity, GuildInfo, GuildJoined, GuildLeft, GuildSnapshot};
use openstar_lua::{GuildLib, GuildTypeLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GuildLib).unwrap();
    rt.register(GuildTypeLib).unwrap();
    rt.eval(
        "t",
        "GuildLib = require 'GuildLib' GuildTypeLib = require 'GuildTypeLib' Log = {} \
         Obj = { Change = function() Log[#Log + 1] = 'change' end, \
                 Motd = function(_, g) Log[#Log + 1] = 'motd:' .. g:GetName() end } \
         Apollo.RegisterEventHandler('GuildChange', 'Change', Obj) \
         Apollo.RegisterEventHandler('GuildMessageOfTheDay', 'Motd', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn info(id: u64, name: &str, kind: u8, motd: &str) -> GuildInfo {
    GuildInfo {
        guild_id: id,
        name: name.into(),
        guild_type: kind,
        member_count: 10 + id as u32,
        online_member_count: id as u32,
        message_of_the_day: motd.into(),
        ..Default::default()
    }
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

const LIST: &str = "local s = '' for _, g in ipairs(GuildLib.GetGuilds()) do \
    s = s .. string.format('%s/%d/%d/%d/%s;', g:GetName(), g:GetType(), g:GetMemberCount(), \
    g:GetOnlineMemberCount(), tostring(g:IsNameplate())) end return s";

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ',') Log = {} return s")
}

#[test]
fn snapshot_lists_the_guilds_by_descending_id() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return #GuildLib.GetGuilds()"), "Integer(0)");
    let snap = GuildSnapshot {
        nameplate_index: 1,
        guilds: vec![info(2, "Circle", 2, ""), info(5, "Guild", 1, "hello"), info(3, "Party", 3, "go")],
        ..Default::default()
    };
    units.apply(&AnyMessage::GuildSnapshot(snap));
    assert_eq!(eval(&rt, LIST), r#"String("Guild/1/15/5/true;Party/3/13/3/false;Circle/2/12/2/false;")"#);
    // GuildChange, then a message of the day per new guild with one, by ascending id.
    assert_eq!(log(&rt), r#"String("change,motd:Party,motd:Guild")"#);

    // A second snapshot updates, drops the unlisted guild and announces only the new one.
    let snap = GuildSnapshot {
        nameplate_index: u32::MAX,
        guilds: vec![info(5, "Guild2", 1, "hello"), info(9, "Arena", 4, "new")],
        ..Default::default()
    };
    units.apply(&AnyMessage::GuildSnapshot(snap));
    assert_eq!(eval(&rt, LIST), r#"String("Arena/4/19/9/false;Guild2/1/15/5/false;")"#);
    assert_eq!(log(&rt), r#"String("change,motd:Arena")"#);
}

#[test]
fn joined_and_left_update_the_list() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::GuildJoined(GuildJoined {
        info: info(4, "Warband", 3, ""),
        is_nameplate: true,
        ..Default::default()
    }));
    assert_eq!(eval(&rt, LIST), r#"String("Warband/3/14/4/true;")"#);
    assert_eq!(log(&rt), r#"String("change")"#);
    rt.eval("t", "Held = GuildLib.GetGuilds()[1]").unwrap();
    assert_eq!(
        eval(&rt, "return Held == GuildLib.GetGuilds()[1], GuildTypeLib.is(Held), GuildTypeLib.is({})"),
        "Boolean(true) Boolean(true) Boolean(false)"
    );

    // The realm is not compared.
    units.apply(&AnyMessage::GuildLeft(GuildLeft { guild: GuildIdentity { realm_id: 77, guild_id: 4 } }));
    assert_eq!(eval(&rt, LIST), r#"String("")"#);
    assert_eq!(log(&rt), r#"String("change")"#);
    // A held object of a guild that has gone answers nothing.
    assert_eq!(eval(&rt, "return Held:GetName(), Held:GetType(), Held:IsNameplate()"), "Nil Nil Boolean(false)");
    let err = rt.eval("t", "return Held:GetRanks()").unwrap_err().to_string();
    assert!(err.contains("Guild:GetRanks is not implemented"), "{err}");
}
