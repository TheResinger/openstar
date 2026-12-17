//! The character flags from 0x00FE and `GameLib`'s duel-request natives.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, CharacterFlagsUpdate};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

fn sent(units: &Units) -> Vec<bool> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::IgnoreDuels(m) => m.ignore_duels,
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

#[test]
fn ignore_duel_requests() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "G = require 'GameLib' N = 0 Obj = { On = function() N = N + 1 end } \
         Apollo.RegisterEventHandler('CharacterFlagsUpdated', 'On', Obj)",
    )
    .unwrap();
    let ignoring = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return G.IsIgnoringDuelRequests()").unwrap());
    assert_eq!(ignoring(&rt), "MultiValue([Boolean(false)])");
    // Allowing is no change: nothing is sent. Any value but nil / false asks to ignore, even 0.
    rt.eval("t", "G.SetIgnoreDuelRequests(false) G.SetIgnoreDuelRequests()").unwrap();
    assert_eq!(sent(&units), Vec::<bool>::new());
    rt.eval("t", "G.SetIgnoreDuelRequests(0)").unwrap();
    assert_eq!(sent(&units), vec![true]);
    // The flag changes only when the server answers.
    assert_eq!(ignoring(&rt), "MultiValue([Boolean(false)])");
    units.apply(&AnyMessage::CharacterFlagsUpdate(CharacterFlagsUpdate { character_flags: 0x0a }));
    rt.fire_unit_events();
    assert_eq!(ignoring(&rt), "MultiValue([Boolean(true)])");
    assert_eq!(format!("{:?}", rt.eval("t", "return N").unwrap()), "MultiValue([Integer(1)])");
    rt.eval("t", "G.SetIgnoreDuelRequests(true)").unwrap();
    assert_eq!(sent(&units), Vec::<bool>::new());
    rt.eval("t", "G.SetIgnoreDuelRequests(nil)").unwrap();
    assert_eq!(sent(&units), vec![false]);
}

#[test]
fn guild_holomarks_follow_the_flags_and_the_reward_property() {
    use openstar_lua::openstar_wire::{RewardProperties, RewardPropertyEntry};
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "G = require 'GameLib'").unwrap();
    let ask = |rt: &LuaRuntime| {
        let v = rt
            .eval(
                "t",
                "return G.GetGuildHolomarkVisible(0), G.GetGuildHolomarkVisible(1), G.GetGuildHolomarkVisible(2), \
                 G.CanShowGuildHolomark(0), G.CanShowGuildHolomark(2), G.GetGuildHolomarkDistance()",
            )
            .unwrap();
        v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    };
    // Without the GuildHolomark property only the back holomark can show.
    assert_eq!(ask(&rt), "Boolean(false) Boolean(false) Boolean(true) Boolean(false) Boolean(true) Boolean(false)");
    let prop = RewardPropertyEntry { property_id: 28, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![prop] }));
    assert_eq!(ask(&rt), "Boolean(true) Boolean(true) Boolean(true) Boolean(true) Boolean(true) Boolean(false)");
    // Bits 5 and 7 hide the left and back holomarks; bit 9 is the distance flag.
    units.apply(&AnyMessage::CharacterFlagsUpdate(CharacterFlagsUpdate { character_flags: 0x2a0 }));
    assert_eq!(ask(&rt), "Boolean(false) Boolean(true) Boolean(false) Boolean(true) Boolean(true) Boolean(true)");
    let err = rt.eval("t", "return G.GetGuildHolomarkVisible(3)").unwrap_err().to_string();
    assert!(err.contains("bad GuildHolomark"), "{err}");
}

#[test]
fn show_guild_holomark_sends_the_hide_bits_when_they_change() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "G = require 'GameLib'").unwrap();
    let sent = |units: &Units| {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::ShowGuildHolomark(m) => [m.hide_left, m.hide_right, m.hide_back, m.display_near],
                other => panic!("unexpected request {other:?}"),
            })
            .collect::<Vec<_>>()
    };
    // With no flags set, all three showing and far is no change; missing arguments count as false.
    rt.eval("t", "G.ShowGuildHolomark(true, 1, 0, false)").unwrap();
    assert!(sent(&units).is_empty());
    rt.eval("t", "G.ShowGuildHolomark(true)").unwrap();
    assert_eq!(sent(&units), vec![[false, true, true, false]]);
    // The flags change only when the server answers; bits outside 5, 6, 7 and 9 are not compared.
    units.apply(&AnyMessage::CharacterFlagsUpdate(CharacterFlagsUpdate { character_flags: 0x0c8 }));
    rt.eval("t", "G.ShowGuildHolomark(true, false, nil)").unwrap();
    assert!(sent(&units).is_empty());
    rt.eval("t", "G.ShowGuildHolomark(true, false, nil, true)").unwrap();
    assert_eq!(sent(&units), vec![[false, true, true, true]]);
}
