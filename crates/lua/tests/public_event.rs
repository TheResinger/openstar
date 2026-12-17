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
    let tables = PublicEventTables { events: [(10, false), (11, true)].into(), ..Default::default() };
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

#[test]
fn map_regions_are_the_hexes_around_the_events_location() {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    use openstar_lua::public_event::{LuaPublicEvent, PublicEventTables};
    use openstar_lua::{GameInfo, GameLib, UnitState};
    // The centre of hex (683, 591), as in the path missions' test.
    let (x, z) = (683.0 * 48.0 - 32768.0, 1183.0f32 * 32.0 * 0.866_025_4 - 32768.0);
    let loc = |world: u32, phases: u32| WorldLocation { radius: 1.0, position: [x, 5.0, z], world, phases, zone: 0 };
    let mut data = PathData::default();
    data.world_locations.insert(501, loc(7, 1));
    data.world_locations.insert(502, loc(8, 1));
    data.world_locations.insert(503, loc(7, 2));
    // 10 is at 501; 11 in another world; 12 out of the player's phases; 13 has no location.
    let tables = PublicEventTables {
        events: [(10, false), (11, false), (12, false), (13, false)].into(),
        locations: [(10, 501), (11, 502), (12, 503)].into(),
    };
    let units =
        Rc::new(Units::new(Formulas::from_rows([])).with_path_data(data).with_public_event_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PublicEventLib).unwrap();
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    let get = |id: u32| {
        rt.lua().globals().set("E", LuaPublicEvent(id)).unwrap();
        let r = rt
            .eval(
                "t",
                "local r = E:GetMapRegions() local out = { #r } \
                 for _, g in ipairs(r) do local h = {} for _, v in ipairs(g.tHexes) do h[#h + 1] = v.x .. ',' .. v.y end \
                 out[#out + 1] = table.concat(h, ' ') .. ' @' .. g.tIndicator.y end \
                 return table.concat(out, ' | ')",
            )
            .map(|v| format!("{v:?}"));
        r.map_err(|e| e.to_string())
    };
    // No player: empty.
    assert_eq!(get(10).unwrap(), "MultiValue([String(\"0\")])");
    units.insert(1, UnitState::default());
    units.set_player(Some(1));
    assert_eq!(get(10).unwrap(), "MultiValue([String(\"1 | 683,591 @5\")])");
    for id in [11, 12, 13] {
        assert_eq!(get(id).unwrap(), "MultiValue([String(\"0\")])", "event {id}");
    }
    // Joined: the client manager's locations are not kept yet.
    let join = PublicEventJoin { public_event_id: 10, joined_team_id: 1, ..Default::default() };
    units.apply(&AnyMessage::PublicEventJoin(join));
    assert!(get(10).unwrap_err().contains("FUN_14068a500"));
}

#[test]
fn an_event_is_active_while_joined() {
    use openstar_lua::public_event::LuaPublicEvent;
    use openstar_lua::UnitState;
    let (rt, units) = runtime();
    rt.lua().globals().set("E", LuaPublicEvent(667)).unwrap();
    let active = || format!("{:?}", rt.eval("t", "return E:IsActive()").unwrap());
    let join = PublicEventJoin { public_event_id: 667, joined_team_id: 1, ..Default::default() };
    units.apply(&AnyMessage::PublicEventJoin(join));
    // No player: false.
    assert_eq!(active(), "MultiValue([Boolean(false)])");
    units.insert(1, UnitState::default());
    units.set_player(Some(1));
    assert_eq!(active(), "MultiValue([Boolean(true)])");
    units.apply(&AnyMessage::PublicEventLeave(PublicEventLeave { public_event_id: 667, reason: 0 }));
    assert_eq!(active(), "MultiValue([Boolean(false)])");
}
