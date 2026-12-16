//! `Unit:GetDispositionTo` (`FUN_140654830` -> `FUN_14045a950`): threat, PvP flag, group and the factions.

use std::rc::Rc;

use openstar_lua::openstar_rules::{Factions, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitCreature, RegisterUnitKind20, RegisterUnitKindBody, RegisterUnitMount, RegisterWorldUnit,
    UnitGroupChanged, UnitPvpFlagsUpdate, UnitThreatEntry,
};
use openstar_lua::{LuaRuntime, LuaUnit, Units};

const DOMINION: u16 = 166;
const EXILES: u16 = 167;
const NEUTRAL_CRITTER: u16 = 219;
const FRIEND: u16 = 300;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // Faction2 / Faction2Relationship rows: Dominion and Exiles hostile (level 0); 300 under the Exiles, friendly
    // to 219 (level 9).
    let factions = Factions::from_rows(
        [(165, 0), (166, 165), (167, 165), (219, 0), (300, 167)],
        [(166, 167, 0), (300, 219, 9)],
    );
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_factions(factions));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    (rt, units)
}

fn register(units: &Units, id: u32, faction: u16, kind: RegisterUnitKindBody) {
    let m = RegisterWorldUnit { unit_id: id, field_d4: faction, field_d8: faction, kind_body_08: kind, ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
}

fn player() -> RegisterUnitKindBody {
    RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20 { name_18: "P".into(), ..Default::default() })
}

fn creature() -> RegisterUnitKindBody {
    RegisterUnitKindBody::NonPlayer(RegisterUnitCreature { creature_record_id: 1, ..Default::default() })
}

fn disposition(rt: &LuaRuntime, a: u32, b: u32) -> i64 {
    rt.lua().globals().set("A", LuaUnit(a)).unwrap();
    rt.lua().globals().set("B", LuaUnit(b)).unwrap();
    rt.eval("t", "return A:GetDispositionTo(B)").unwrap()[0].as_i64().unwrap()
}

#[test]
fn factions_decide_by_default() {
    let (rt, units) = runtime();
    register(&units, 1, EXILES, player());
    units.set_player(Some(1));
    register(&units, 2, DOMINION, creature());
    register(&units, 3, NEUTRAL_CRITTER, creature());
    register(&units, 4, EXILES, creature());
    register(&units, 5, FRIEND, creature());
    assert_eq!(disposition(&rt, 1, 2), 0);
    assert_eq!(disposition(&rt, 1, 3), 1);
    assert_eq!(disposition(&rt, 1, 4), 2);
    // 300's relationship to 219 makes it friendly; 219 has none toward 300, so it walks 300's chain the same way.
    assert_eq!(disposition(&rt, 5, 3), 2);
    assert_eq!(disposition(&rt, 3, 5), 2);
}

#[test]
fn unknown_units_and_units_without_a_faction() {
    let (rt, units) = runtime();
    register(&units, 1, EXILES, player());
    // Faction 999 has no Faction2 row, so the unit has no faction object.
    register(&units, 2, 999, creature());
    assert_eq!(disposition(&rt, 2, 1), 1);
    assert_eq!(disposition(&rt, 1, 0x99), 3);
    assert_eq!(rt.eval("t", "return A:GetDispositionTo(nil)").unwrap()[0].as_i64(), Some(3));
}

#[test]
fn threat_makes_a_unit_hostile() {
    let (rt, units) = runtime();
    register(&units, 1, EXILES, player());
    units.set_player(Some(1));
    register(&units, 2, NEUTRAL_CRITTER, creature());
    assert_eq!(disposition(&rt, 1, 2), 1);
    // The creature's threat map holds the player: asked either way round, from the player's side.
    let m = UnitThreatEntry { unit_id: 2, other_unit_id: 1, aggro_value: 10 };
    units.apply(&AnyMessage::UnitThreatEntry(m));
    assert_eq!(disposition(&rt, 1, 2), 0);
    assert_eq!(disposition(&rt, 2, 1), 0);
}

#[test]
fn group_members_are_friendly_unless_flagged() {
    let (rt, units) = runtime();
    register(&units, 1, EXILES, player());
    units.set_player(Some(1));
    register(&units, 2, DOMINION, player());
    // Player 2's mount is owned by it, so the mount counts as player 2.
    let mount = RegisterUnitKindBody::Mount(RegisterUnitMount { owner_unit_id: 2, ..Default::default() });
    register(&units, 3, DOMINION, mount);
    assert_eq!(disposition(&rt, 1, 2), 0);
    for id in [1, 2] {
        units.apply(&AnyMessage::UnitGroupChanged(UnitGroupChanged { unit_id: id, group_id: 77 }));
    }
    assert_eq!(disposition(&rt, 1, 2), 2);
    assert_eq!(disposition(&rt, 1, 3), 2);
    // A PvP-flagged player goes by the factions.
    units.apply(&AnyMessage::UnitPvpFlagsUpdate(UnitPvpFlagsUpdate { unit_id: 1, pvp_flags: 1 }));
    assert_eq!(disposition(&rt, 1, 2), 0);
}

#[test]
fn the_base_faction_is_the_initial_one_with_a_faction2_row() {
    let (rt, units) = runtime();
    let m = RegisterWorldUnit { unit_id: 1, field_d4: DOMINION, field_d8: EXILES, kind_body_08: creature(), ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    register(&units, 2, 999, creature());
    rt.lua().globals().set("A", LuaUnit(1)).unwrap();
    rt.lua().globals().set("B", LuaUnit(2)).unwrap();
    rt.lua().globals().set("C", LuaUnit(0x99)).unwrap();
    let got = rt.eval("t", "return A:GetBaseFaction(), B:GetBaseFaction(), C:GetBaseFaction()").unwrap();
    assert_eq!(got.iter().map(|v| v.as_i64()).collect::<Vec<_>>(), [Some(EXILES.into()), Some(0), None]);
}

#[test]
fn a_vehicle_is_flagged_with_its_driver() {
    let (rt, units) = runtime();
    register(&units, 1, EXILES, player());
    register(&units, 2, EXILES, creature());
    units.update(2, |u| u.kind = 3);
    register(&units, 3, EXILES, creature());
    let flagged = |id| {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        rt.eval("t", "return U:IsPvpFlagged()").unwrap()[0].as_boolean().unwrap()
    };
    assert!(!flagged(1));
    units.update(1, |u| u.pvp_flags = 1);
    assert!(flagged(1));
    // The vehicle's driver (seat type 0, index 0) is flagged; another seat's rider would not count.
    assert!(!flagged(2));
    units.update(2, |u| u.seats.push((1, 0, 1)));
    assert!(!flagged(2));
    units.update(2, |u| u.seats.push((0, 0, 1)));
    assert!(flagged(2));
    // Only vehicles and mounts ask their driver; a missing unit is not flagged.
    units.update(3, |u| u.seats.push((0, 0, 1)));
    assert!(!flagged(3));
    assert!(!flagged(0x99));
}
