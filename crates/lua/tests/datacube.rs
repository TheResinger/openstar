//! The datacube manager (0x00E0, 0x00E1, 0x00E2) and `DatacubeLib`.

use std::rc::Rc;

use openstar_lua::datacube::{DatacubeRow, DatacubeTables, VolumeRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ZoneCompletionEntry, ZoneCompletionJournalUpdate, ZoneCompletionSnapshot, ZoneCompletionUpdate,
};
use openstar_lua::{DatacubeLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const EXILE: u32 = 167;
const ZONE: u32 = 35;
const CUBE: u32 = 4;
const DOMINION_CUBE: u32 = 5;
const TALE: u32 = 6;
const PAGE1: u32 = 7;
const PAGE2: u32 = 8;
const VOLUME: u32 = 34;

fn tables() -> DatacubeTables {
    let row = |kind, faction, unlock_count| DatacubeRow {
        kind,
        title: format!("Title {kind}"),
        text: vec!["One. ".into(), "Two.".into()],
        sound: 45839,
        zone: ZONE,
        unlock_count,
        image: "img".into(),
        faction,
        ..DatacubeRow::default()
    };
    let mut t = DatacubeTables { locked_text: "Locked".into(), ..DatacubeTables::default() };
    t.datacubes.insert(CUBE, row(0, 1, 0));
    t.datacubes.insert(DOMINION_CUBE, row(0, 2, 0));
    t.datacubes.insert(TALE, row(1, 0, 3));
    t.datacubes.insert(PAGE1, row(2, 0, 0));
    t.datacubes.insert(PAGE2, row(2, 0, 0));
    t.volumes.insert(VOLUME, VolumeRow { name: "Journal".into(), image: "vol".into(), children: vec![PAGE1, PAGE2] });
    t.zones.insert(ZONE, "Everstar Grove".into());
    t
}

fn setup() -> (Rc<Units>, LuaRuntime) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_datacube_tables(tables()));
    units.insert(PLAYER, UnitState { kind: 20, initial_faction: EXILE, ..Default::default() });
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(DatacubeLib).unwrap();
    (units, rt)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", &format!("local D = require('DatacubeLib') {code}")).unwrap())
}

fn entry(id: u32, mask: u32) -> ZoneCompletionEntry {
    ZoneCompletionEntry { entry_id: id as u16, checklist_bitmask: mask }
}

#[test]
fn a_snapshot_files_the_faction_s_datacubes_and_the_volumes() {
    let (units, rt) = setup();
    assert!(units.apply(&AnyMessage::ZoneCompletionSnapshot(ZoneCompletionSnapshot {
        datacube_entries: vec![entry(CUBE, 1), entry(DOMINION_CUBE, 1), entry(TALE, 0b11)],
        volume_entries: vec![entry(VOLUME, 1)],
    })));
    let p = units.datacube_progress();
    assert_eq!(p.complete.iter().copied().collect::<Vec<_>>(), [CUBE]);
    assert_eq!(p.partial.get(&TALE), Some(&0b11));
    assert!(units.is_datacube_complete(PAGE1) && !units.is_datacube_complete(PAGE2));

    let r = eval(&rt, "local l = D.GetDatacubesForZone(35) return #l, l[1].nDatacubeId, l[1].strText, l[1].bHasSound, l[1].strZoneName");
    assert_eq!(r, "MultiValue([Integer(1), Integer(4), String(\"One. Two.\"), Boolean(true), String(\"Everstar Grove\")])");
    assert_eq!(eval(&rt, "return D.GetTotalDatacubesForZone(35)"), "MultiValue([Integer(1)])");
    // The partial chronicle shows its title and piece count but not its text.
    let r = eval(&rt, "local t = D.GetTalesForZone(35)[1] return t.bIsComplete, t.strTitle, t.strText, t.nNumCompleted, t.nNumTotal");
    assert_eq!(r, "MultiValue([Boolean(false), String(\"Title 1\"), String(\"Locked\"), Integer(2), Integer(3)])");
    let r = eval(&rt, "local v = D.GetJournalsForZone(35)[1] return v.nDatacubeId, v.strTitle, v.bIsComplete, v.nNumCompleted, v.nNumTotal");
    assert_eq!(r, "MultiValue([Integer(34), String(\"Journal\"), Boolean(false), Integer(1), Integer(2)])");
    let r = eval(&rt, "local l = D.GetDatacubesForVolume(34) return #l, l[1].nDatacubeId, l[1].nVolumeId");
    assert_eq!(r, "MultiValue([Integer(1), Integer(7), Integer(34)])");
    let r = eval(&rt, "local z = D.GetZonesWithJournals() return #z, z[1].nZoneId, z[1].strName");
    assert_eq!(r, "MultiValue([Integer(1), Integer(35), String(\"Everstar Grove\")])");
}

#[test]
fn updates_complete_a_tale_and_a_volume_and_fire_their_events() {
    let (units, rt) = setup();
    assert!(units.apply(&AnyMessage::ZoneCompletionUpdate(ZoneCompletionUpdate { datacube_id: TALE as u16, progress_bitmask: 0b111 })));
    assert!(units.is_datacube_complete(TALE));
    assert!(units.apply(&AnyMessage::ZoneCompletionJournalUpdate(ZoneCompletionJournalUpdate {
        volume_id: VOLUME as u16,
        progress_bitmask: 0b11,
    })));
    let names: Vec<&str> = units.drain_ui_events().iter().map(|e| e.name).collect();
    assert_eq!(names, ["CombatLogDatacube", "DatacubeUpdated", "CombatLogDatacube", "DatacubeUpdated"]);
    // The last page of the volume is the last updated.
    let r = eval(&rt, "local t = D.GetLastUpdatedDatacube(34, true) return t.nDatacubeId, t.eDatacubeType, t.bIsComplete");
    assert_eq!(r, "MultiValue([Integer(8), Integer(2), Boolean(true)])");
    let r = eval(&rt, "local t = D.GetLastUpdatedDatacube(6, false) return t.bIsComplete, t.strText, t.strAsset");
    assert_eq!(r, "MultiValue([Boolean(true), String(\"One. Two.\"), String(\"img\")])");
    // The other faction's datacube is not seen.
    assert_eq!(eval(&rt, "return D.GetLastUpdatedDatacube(5, false)"), "MultiValue([Nil])");
}
