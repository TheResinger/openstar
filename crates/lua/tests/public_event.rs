//! The joined public events (0x0112, 0x0113, 0x00D6) and `PublicEvent.GetActiveEvents`.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, PublicEventEnd, PublicEventJoin, PublicEventLeave};
use openstar_lua::{LuaRuntime, PublicEventLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PublicEventLib).unwrap();
    (rt, units)
}

const COUNT: &str = "require 'PublicEvent' return #PublicEvent.GetActiveEvents()";

#[test]
fn no_events_gives_an_empty_list() {
    let (rt, _units) = runtime();
    assert_eq!(format!("{:?}", rt.eval("t", COUNT).unwrap()), "MultiValue([Integer(0)])");
}

#[test]
fn joined_events_are_kept_until_left() {
    let (rt, units) = runtime();
    let join = PublicEventJoin { public_event_id: 667, joined_team_id: 1, ..Default::default() };
    units.apply(&AnyMessage::PublicEventJoin(join));
    assert_eq!(units.public_events()[&667].team, 1);
    // The PublicEvent object is not built, so a joined event raises rather than being left out.
    assert!(rt.eval("t", COUNT).is_err());
    units.apply(&AnyMessage::PublicEventEnd(PublicEventEnd { public_event_id: 667, result: 1, ..Default::default() }));
    assert_eq!(units.public_events()[&667].result, Some(1));
    units.apply(&AnyMessage::PublicEventLeave(PublicEventLeave { public_event_id: 667, reason: 0 }));
    assert!(units.public_events().is_empty());
    assert_eq!(format!("{:?}", rt.eval("t", COUNT).unwrap()), "MultiValue([Integer(0)])");
}

#[test]
fn active_public_event_list_from_0x0700() {
    use openstar_lua::openstar_wire::ActivePublicEventState;
    use openstar_lua::public_event::PublicEventTables;
    // 10 and 11 have rows; 11's live event is flagged 0x8; 12 has none.
    let tables = PublicEventTables { events: [(10, false), (11, true)].into() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_public_event_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(openstar_lua::PublicEventsLib).unwrap();
    for id in [10, 11, 12] {
        units.apply(&AnyMessage::ActivePublicEventState(ActivePublicEventState { public_event_id: id, active: true }));
    }
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["PublicEventStart", "PublicEventStart"]);
    let r = rt
        .eval("t", "local l = require('PublicEventsLib').GetActivePublicEventList() return l[10] ~= nil, l[11], l[12]")
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(true), Nil, Nil])");
    units.apply(&AnyMessage::ActivePublicEventState(ActivePublicEventState { public_event_id: 10, active: false }));
    let names: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["PublicEventCleared"]);
    let r = rt.eval("t", "return next(require('PublicEventsLib').GetActivePublicEventList())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Nil])");
}

#[test]
fn objectives_are_empty_for_an_event_not_joined() {
    use openstar_lua::public_event::LuaPublicEvent;
    use openstar_lua::UnitState;
    let (rt, units) = runtime();
    rt.lua().globals().set("E", LuaPublicEvent(667)).unwrap();
    // No player: empty.
    assert_eq!(format!("{:?}", rt.eval("t", "return #E:GetObjectives()").unwrap()), "MultiValue([Integer(0)])");
    units.insert(1, UnitState::default());
    units.set_player(Some(1));
    assert_eq!(format!("{:?}", rt.eval("t", "return #E:GetObjectives()").unwrap()), "MultiValue([Integer(0)])");
    // Joined: the objectives are not kept yet.
    let join = PublicEventJoin { public_event_id: 667, joined_team_id: 1, ..Default::default() };
    units.apply(&AnyMessage::PublicEventJoin(join));
    let err = rt.eval("t", "return E:GetObjectives()").unwrap_err().to_string();
    assert!(err.contains("not implemented for a joined event"), "{err}");
}
