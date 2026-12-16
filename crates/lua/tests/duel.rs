//! The local player's duel from 0x0896 / 0x0893 / 0x0895 / 0x0894 and the duel natives (`FUN_140701120` ...).

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, FormulaRow};
use openstar_lua::openstar_wire::{
    AnyMessage, DuelAccepted, DuelBegin, DuelCancelWarning, DuelFinished, DuelLeftArea, DuelRequest,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, UnitState, Units};

const ME: u32 = 1;
const RIVAL: u32 = 2;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let formulas = Formulas::from_rows([(953, FormulaRow { ints: [10000, 0, 0, 0, 0], ..Default::default() })]);
    let units = Rc::new(Units::new(formulas));
    units.insert(ME, UnitState::default());
    units.insert(RIVAL, UnitState::default());
    units.set_player(Some(ME));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = {} \
         local function rec(name) return function(self, ...) \
           local parts = { name } \
           for i = 1, select('#', ...) do local v = select(i, ...) \
             parts[#parts + 1] = type(v) == 'userdata' and (v == GameLib.GetUnitById(2) and 'rival' or 'unit') \
               or tostring(v) end \
           Log[#Log + 1] = table.concat(parts, ' ') end end \
         for _, e in ipairs({ 'DuelStateChanged', 'DuelAccepted', 'DuelLeftArea', 'DuelCancelWarning' }) do \
           Obj['On' .. e] = rec(e) Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn log(rt: &LuaRuntime) -> Vec<String> {
    rt.fire_unit_events();
    let v = rt.eval("t", "local l = Log Log = {} return table.concat(l, '; ')").unwrap();
    let s = v[0].as_string().map(|s| s.to_string_lossy()).unwrap_or_default();
    s.split("; ").filter(|s| !s.is_empty()).map(String::from).collect()
}

fn requests(units: &Units) -> Vec<ClientRequest> {
    units.drain_requests()
}

#[test]
fn a_challenge_received_accepted_fought_and_lost() {
    let (rt, units) = runtime();
    // Nothing to accept yet.
    rt.eval("t", "GameLib.AcceptDuel() GameLib.ForfeitDuel()").unwrap();
    assert!(requests(&units).is_empty());
    units.apply(&AnyMessage::DuelRequest(DuelRequest { challenger_unit_id: RIVAL, target_unit_id: ME }));
    assert_eq!(log(&rt), ["DuelStateChanged 1 rival"]);
    let state = rt.eval("t", "return GameLib.GetDuelState(), GameLib.GetDuelOpponent() == GameLib.GetUnitById(2)");
    assert_eq!(format!("{:?}", state.unwrap()), "MultiValue([Integer(1), Boolean(true)])");
    rt.eval("t", "GameLib.AcceptDuel()").unwrap();
    assert_eq!(requests(&units), [ClientRequest::DuelAccept(Default::default())]);
    units.apply(&AnyMessage::DuelAccepted(DuelAccepted { challenger_unit_id: RIVAL, target_unit_id: ME }));
    // No GameFormula row 896: 5000 ms.
    assert_eq!(log(&rt), ["DuelStateChanged 2 rival", "DuelAccepted 5"]);
    units.apply(&AnyMessage::DuelBegin(DuelBegin { challenger_unit_id: RIVAL, target_unit_id: ME }));
    assert_eq!(log(&rt), ["DuelStateChanged 3 rival"]);
    units.apply(&AnyMessage::DuelLeftArea(DuelLeftArea {}));
    units.apply(&AnyMessage::DuelCancelWarning(DuelCancelWarning {}));
    assert_eq!(log(&rt), ["DuelLeftArea 10", "DuelCancelWarning"]);
    rt.eval("t", "GameLib.ForfeitDuel()").unwrap();
    assert_eq!(requests(&units), [ClientRequest::DuelForfeit(Default::default())]);
    units.apply(&AnyMessage::DuelFinished(DuelFinished { winner_unit_id: RIVAL, loser_unit_id: ME, reason: 1 }));
    assert_eq!(log(&rt), ["DuelStateChanged 0"]);
    assert_eq!(
        format!("{:?}", rt.eval("t", "return GameLib.GetDuelState(), GameLib.GetDuelOpponent()").unwrap()),
        "MultiValue([Integer(0), Nil])"
    );
}

#[test]
fn a_challenge_made_and_other_duels() {
    let (rt, units) = runtime();
    rt.eval("t", "GameLib.InitiateDuel(GameLib.GetUnitById(2))").unwrap();
    assert_eq!(requests(&units), [ClientRequest::DuelInitiate(Default::default())]);
    units.apply(&AnyMessage::DuelRequest(DuelRequest { challenger_unit_id: ME, target_unit_id: RIVAL }));
    assert_eq!(log(&rt), ["DuelStateChanged 2 rival"]);
    // Pending, not waiting to accept: nothing to decline.
    rt.eval("t", "GameLib.DeclineDuel()").unwrap();
    assert!(requests(&units).is_empty());
    // A duel between two others changes nothing here, but everyone hears the countdown.
    units.apply(&AnyMessage::DuelRequest(DuelRequest { challenger_unit_id: 7, target_unit_id: 8 }));
    units.apply(&AnyMessage::DuelAccepted(DuelAccepted { challenger_unit_id: 7, target_unit_id: 8 }));
    units.apply(&AnyMessage::DuelFinished(DuelFinished { winner_unit_id: 7, loser_unit_id: 8, reason: 0 }));
    assert_eq!(log(&rt), ["DuelAccepted 5"]);
    assert_eq!(units.duel().state, 2);
    // Reason 5 clears it whoever it names.
    units.apply(&AnyMessage::DuelFinished(DuelFinished { winner_unit_id: 7, loser_unit_id: 8, reason: 5 }));
    assert_eq!(log(&rt), ["DuelStateChanged 0"]);
}
