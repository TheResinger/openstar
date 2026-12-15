//! `Unit:IsRallied` (0x140654160) and `Unit:IsMentoring` (0x1406540c0): the unit's effective level against the
//! current world's `World.tbl` `type`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::map_zone::MapZones;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, LuaUnit, Units};

/// World 870 is open world (`type` 0), 1000 an instance (`type` 2).
fn runtime() -> (LuaRuntime, Rc<Units>, Rc<GameInfo>) {
    let zones = MapZones::new(vec![], HashMap::new(), HashMap::from([(870, 0), (1000, 2)]));
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_map_zones(zones));
    let info = Rc::new(GameInfo::default());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    // Registered but never required: the natives still see the world.
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    rt.lua().globals().set("me", LuaUnit(7)).unwrap();
    rt.lua().globals().set("gone", LuaUnit(8)).unwrap();
    (rt, units, info)
}

fn ask(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", "return me:IsRallied(), me:IsMentoring(), gone:IsRallied(), gone:IsMentoring()").unwrap())
}

#[test]
fn rallied_in_an_instance_and_mentoring_in_the_open_world() {
    let (rt, units, info) = runtime();
    info.world_id.set(1000);
    // No effective level: neither.
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Boolean(false), Boolean(false), Boolean(false)])");
    units.update(7, |u| u.scaled_level = 10);
    assert_eq!(ask(&rt), "MultiValue([Boolean(true), Boolean(false), Boolean(false), Boolean(false)])");
    info.world_id.set(870);
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Boolean(true), Boolean(false), Boolean(false)])");
    // A world with no row reads as no world: mentoring.
    info.world_id.set(5);
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Boolean(true), Boolean(false), Boolean(false)])");
}
