//! `Unit:GetMiniMapMarkers` (`FUN_1406586f0`) and what fires `UnitMiniMapMarkerChanged`
//! (`spec/rules/minimap-markers.md`).

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation, Harvest};
use openstar_lua::datacube::{DatacubeRow, DatacubeTables};
use openstar_lua::openstar_rules::{Factions, Formulas};
use openstar_lua::openstar_wire::*;
use openstar_lua::{LuaRuntime, LuaUnit, UnitState, Units};

const PLAYER: u32 = 1;
const UNIT: u32 = 2;
const CREATURE: u32 = 10;

const EXILES: u32 = 167;
const DOMINION: u32 = 166;
const CRITTER: u32 = 219;

/// Unit kinds (`unit + 0x80`).
const HARVEST: u32 = 5;
const MOUNT: u32 = 7;
const SIMPLE: u32 = 10;
const TURRET: u32 = 13;
const PORTAL: u32 = 14;
const PERSON: u32 = 20;

const MINING: u32 = 13;

/// A store with an Exile player and `UNIT` of the creature row `c`, a neutral creature of kind 0.
fn store(f: impl FnOnce(&mut CreatureActivation)) -> Units {
    let mut c = CreatureActivation::default();
    f(&mut c);
    let markers = [(3, "IronNode"), (62, "PvPExileCarry"), (74, "VendorArmor")].map(|(id, n)| (id, n.to_string()));
    let tables = ActivationTables {
        creatures: HashMap::from([(CREATURE, c)]),
        bind_point_factions: HashMap::from([(7, 0)]),
        minimap_markers: HashMap::from(markers),
        ..Default::default()
    };
    let datacubes = BTreeMap::from([(1, DatacubeRow::default()), (2, DatacubeRow { kind: 1, ..Default::default() })]);
    let factions = Factions::from_rows([(165, 0), (166, 165), (167, 165), (219, 0)], [(166, 167, 0)]);
    let u = Units::new(Formulas::from_rows([]))
        .with_factions(factions)
        .with_datacube_tables(DatacubeTables { datacubes, ..Default::default() })
        .with_activation_tables(tables);
    u.insert(PLAYER, UnitState { kind: PERSON, faction: EXILES, ..Default::default() });
    u.insert(UNIT, UnitState { creature_id: CREATURE, faction: CRITTER, ..Default::default() });
    u.set_player(Some(PLAYER));
    u
}

fn markers(u: &Units) -> String {
    u.activations_changed();
    u.minimap_markers(UNIT).unwrap().join(" ")
}

fn take_path(u: &Units, active_path: u8) {
    let m = PathInitialization { active_path, path_xp: [0; 4], unlocked_paths: 0xf, last_change_days: 0.0 };
    u.apply(&AnyMessage::PathInitialization(m));
}

fn professions(u: &Units, active: bool) {
    let mining = TradeskillRecord { tradeskill_id: MINING, flags: active.into(), ..Default::default() };
    u.apply(&AnyMessage::ProfessionsLoad(ProfessionsLoad { tradeskills: vec![mining], ..Default::default() }));
}

fn marker_events(u: &Units) -> usize {
    u.drain_ui_events().iter().filter(|e| e.name == "UnitMiniMapMarkerChanged").count()
}

#[test]
fn a_creature_is_neutral_or_hostile_and_a_friendly_one_is_nothing() {
    let u = store(|_| {});
    assert_eq!(markers(&u), "Neutral");
    u.update(UNIT, |s| s.faction = DOMINION);
    assert_eq!(markers(&u), "Hostile");
    u.update(UNIT, |s| s.faction = EXILES);
    assert_eq!(markers(&u), "");
    // Creatures and turrets only, and none that hides its nameplate.
    u.update(UNIT, |s| (s.faction, s.kind) = (DOMINION, TURRET));
    assert_eq!(markers(&u), "Hostile");
    for kind in [SIMPLE, MOUNT, PERSON] {
        u.update(UNIT, |s| s.kind = kind);
        assert_eq!(markers(&u), "", "kind {kind}");
    }
    u.update(UNIT, |s| (s.kind, s.ui_flags) = (0, 0x20));
    assert_eq!(markers(&u), "");
    // Without a creature row the flag is not read.
    u.update(UNIT, |s| s.creature_id = 0);
    assert_eq!(markers(&u), "Hostile");
}

#[test]
fn the_activation_rows_come_first_and_the_affiliation_last() {
    // Bank (66) and the tradeskill trainer (43), in the table's order.
    let u = store(|c| (c.flags, c.tradeskill_trainer, c.affiliation_marker) = (0x1, 4, 74));
    assert_eq!(markers(&u), "Bank Neutral VendorArmor");
    // The trainer serves from level 10.
    u.update(PLAYER, |p| p.level = 10);
    assert_eq!(markers(&u), "TradeskillTrainer Bank Neutral VendorArmor");
    let unknown = store(|c| c.affiliation_marker = 999);
    assert_eq!(markers(&unknown), "Neutral");
}

#[test]
fn a_path_row_has_the_players_path_behind_it() {
    // 34 ExplorerInterest is on for the Explorer only.
    let u = store(|c| c.flags = 0x20);
    take_path(&u, 3);
    assert_eq!(markers(&u), "ExplorerInterestExplorer Neutral");
    // A datacube is a path row for the Scientist when its type is 0.
    for (datacube, path, expected) in [(1, 2, "DatacubeScientist"), (1, 0, "Datacube"), (2, 2, "Datacube")] {
        let u = store(|c| c.datacube = datacube);
        take_path(&u, path);
        assert_eq!(markers(&u), format!("{expected} Neutral"));
    }
}

#[test]
fn a_bind_point_shows_until_the_player_is_bound_to_it() {
    let u = store(|c| c.bind_point = 7);
    assert_eq!(markers(&u), "BindPoint Neutral");
    // FUN_14045b830 turns the row off at the player's own bind point, so `BindPointCurrent` has no row to stand on.
    u.apply(&AnyMessage::BindPointSet(BindPointSet { bind_point_id: 7 }));
    assert_eq!(markers(&u), "Neutral");
}

#[test]
fn a_portal_is_named_once_and_only_as_a_portal() {
    for portal_type in 0..4 {
        let u = store(|c| (c.instance_portal, c.instance_portal_type) = (3, Some(portal_type)));
        assert_eq!(markers(&u), "Neutral", "type {portal_type}");
        u.update(UNIT, |s| s.kind = PORTAL);
        assert_eq!(markers(&u), "InstancePortal", "type {portal_type}");
    }
    let none = store(|_| {});
    none.update(UNIT, |s| s.kind = PORTAL);
    assert_eq!(markers(&none), "");
}

#[test]
fn a_harvest_node_needs_its_tradeskill() {
    let u = store(|c| {
        c.harvest = Some(Harvest { tradeskill: MINING, marker: 3, ..Default::default() });
        c.affiliation_marker = 74;
    });
    u.update(UNIT, |s| s.kind = HARVEST);
    assert_eq!(markers(&u), "TradeskillNode VendorArmor");
    professions(&u, false);
    assert_eq!(markers(&u), "TradeskillNode VendorArmor");
    // The node's own marker stands alone.
    professions(&u, true);
    assert_eq!(markers(&u), "IronNode");
    // 0x08AC hides it, and tells the addons.
    u.drain_ui_events();
    u.apply(&AnyMessage::UnitVisibility(UnitVisibility { unit_id: UNIT, hidden: true }));
    assert_eq!(marker_events(&u), 1);
    assert_eq!(markers(&u), "TradeskillNode VendorArmor");
    u.apply(&AnyMessage::UnitVisibility(UnitVisibility { unit_id: UNIT, hidden: false }));
    assert_eq!(markers(&u), "IronNode");
}

#[test]
fn hiding_another_unit_is_not_a_marker_change() {
    let u = store(|_| {});
    u.apply(&AnyMessage::UnitVisibility(UnitVisibility { unit_id: UNIT, hidden: true }));
    u.apply(&AnyMessage::UnitVisibility(UnitVisibility { unit_id: 99, hidden: true }));
    assert_eq!(marker_events(&u), 0);
    assert_eq!(markers(&u), "Neutral");
}

#[test]
fn the_servers_marker_stands_alone() {
    let u = store(|c| c.flags = 0x1);
    let set = |unit_id, minimap_marker_id| {
        u.apply(&AnyMessage::UnitMiniMapMarkerChanged(UnitMiniMapMarkerChanged { unit_id, minimap_marker_id }));
    };
    set(UNIT, 62);
    assert_eq!(marker_events(&u), 1);
    assert_eq!(markers(&u), "PvPExileCarry");
    // A row the table does not have falls back to the usual list, as 0 does.
    set(UNIT, 999);
    assert_eq!(markers(&u), "Bank Neutral");
    set(UNIT, 0);
    assert_eq!(markers(&u), "Bank Neutral");
    assert_eq!(marker_events(&u), 2);
    set(99, 62);
    assert_eq!(marker_events(&u), 0);
}

#[test]
fn a_unit_registers_with_its_marker() {
    let u = store(|_| {});
    u.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: UNIT, field_114: 62, ..Default::default() }));
    assert_eq!(markers(&u), "PvPExileCarry");
}

#[test]
fn other_players_are_group_members_friends_and_rivals() {
    let u = store(|_| {});
    u.update(UNIT, |s| {
        *s = UnitState { kind: PERSON, faction: EXILES, character: Some((1, 5)), group_id: 70, ..Default::default() }
    });
    assert_eq!(markers(&u), "");
    let who = |character_id| CharacterIdentity { realm_id: 1, character_id };
    let join = |flags| {
        let members = vec![
            GroupMember { identity: who(1), ..Default::default() },
            GroupMember { identity: who(5), flags, ..Default::default() },
        ];
        let group = GroupInfo { group_id: 70, max_size: 5, members, leader: who(1), ..Default::default() };
        u.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    };
    let befriend = |friendship_type| {
        let character = ItemCharacterIdentity { realm_id: 1, character_id: 5 };
        let entry = CharacterFriendEntry { friendship_uuid: 9, character, friendship_type, ..Default::default() };
        u.apply(&AnyMessage::FriendshipAdded(FriendshipAdded { entry }));
    };
    join(0);
    assert_eq!(markers(&u), "GroupMember");
    // The unit has to be in the player's group itself.
    u.update(UNIT, |s| s.group_id = 0);
    assert_eq!(markers(&u), "");
    u.update(UNIT, |s| s.group_id = 70);
    for (kind, expected) in [(0, "Friend"), (1, ""), (3, "Rival"), (4, "Friend Rival")] {
        befriend(kind);
        assert_eq!(markers(&u), format!("GroupMember {expected}").trim());
        u.apply(&AnyMessage::FriendshipRemoved(FriendshipRemoved { friendship_uuid: 9 }));
    }
    // A member who has lost the connection is not marked.
    let u = &u;
    u.apply(&AnyMessage::GroupLeft(GroupLeft { group_id: 70, ..Default::default() }));
    join(0x8);
    assert_eq!(markers(u), "");
}

#[test]
fn the_native_gives_a_list_and_raises_for_a_missing_unit() {
    let u = Rc::new(store(|c| c.flags = 0x1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    let ask = |id: u32, code: &str| {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        rt.eval("t", code).map(|v| format!("{v:?}")).map_err(|e| e.to_string())
    };
    let list = ask(UNIT, "local m = U:GetMiniMapMarkers() return #m, m[1], m[2]").unwrap();
    assert_eq!(list, r#"MultiValue([Integer(2), String("Bank"), String("Neutral")])"#);
    assert_eq!(ask(UNIT, "return U:IsVisibleOnCurrentZoneMinimap()").unwrap(), "MultiValue([Boolean(true)])");
    assert!(ask(99, "return U:GetMiniMapMarkers()").unwrap_err().contains("invalid unit"));
    assert_eq!(ask(99, "return U:IsVisibleOnCurrentZoneMinimap()").unwrap(), "MultiValue([Boolean(false)])");
}
