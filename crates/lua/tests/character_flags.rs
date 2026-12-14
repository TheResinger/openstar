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
