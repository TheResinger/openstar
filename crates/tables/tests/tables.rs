//! Fixture tests always run. Client-table tests need WS_TBL_DIR (the client's .tbl directory) and skip without it.
//! Spot values for client tables need the typed modules, which exist only when the crate was built with WS_TBL_DIR set.
use std::path::PathBuf;
use openstar_tables::format::{ColType, Tbl};

fn fixture() -> Tbl {
    Tbl::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/FixtureThing.tbl")).unwrap()
}

#[test]
fn fixture_reads_typed() {
    let t = openstar_tables::generated::fixture_thing::Table::from_tbl(fixture()).unwrap();
    assert_eq!(t.len(), 3);
    let r = t.get(4).unwrap();
    assert_eq!((r.id(), r.name().as_str(), r.weight(), r.enabled(), r.big_value(), r.type_()), (4, "", -2.25, false, 5, 0));
    let r = t.get(1).unwrap();
    assert_eq!((r.name().as_str(), r.weight(), r.enabled(), r.big_value(), r.type_()), ("alpha", 1.5, true, 1 << 40, 7));
    assert_eq!(t.get(9).unwrap().big_value(), u64::MAX);
    assert!(t.get(2).is_none() && t.get(10).is_none());
    assert_eq!(t.iter().map(|r| r.id()).collect::<Vec<_>>(), [1, 4, 9]);
    assert_eq!(openstar_tables::generated::schema_matches(&fixture()), Some(true));
}

#[test]
fn fixture_roundtrips() {
    let t = fixture();
    assert_eq!(t.decode().to_bytes(), t.bytes());
    assert_eq!(t.columns[4].ty, ColType::U64);
    assert_eq!(t.columns[4].offset, 24); // 8-aligned after id, name(8..16), weight, enabled
}

fn client_dir() -> Option<PathBuf> {
    match std::env::var_os("WS_TBL_DIR") {
        Some(d) if !d.is_empty() => Some(PathBuf::from(d)),
        _ => {
            eprintln!("WS_TBL_DIR unset: skipping client-table test");
            None
        }
    }
}

fn client_files() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(client_dir().unwrap()).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "tbl")).collect();
    v.sort();
    v
}

#[test]
fn every_client_table_parses_and_roundtrips() {
    if client_dir().is_none() {
        return;
    }
    let (mut n, mut rows, mut cols, mut empty) = (0, 0usize, 0usize, 0);
    let mut failures = Vec::new();
    for f in client_files() {
        let t = match Tbl::open(&f) {
            Ok(t) => t,
            Err(e) => {
                failures.push(format!("{}: {e}", f.display()));
                continue;
            }
        };
        let name = t.name.clone();
        n += 1;
        rows += t.row_count;
        cols += t.columns.len();
        empty += (t.row_count == 0) as usize;
        // first column is the id; every row is found by its own id; the lookup holds exactly the rows
        assert!(t.columns[0].name.eq_ignore_ascii_case("id") && t.columns[0].ty == ColType::U32, "{name}");
        let mut present = 0;
        for r in 0..t.row_count {
            if t.row_of_id(t.u32(r, 0)) != Some(r) {
                failures.push(format!("{name}: row {r} not found by id {}", t.u32(r, 0)));
                break;
            }
        }
        for id in 0..t.lookup_count {
            present += (t.lookup_raw(id) != openstar_tables::format::NO_ROW) as usize;
        }
        if present != t.row_count {
            failures.push(format!("{name}: lookup holds {present} ids, header says {} rows", t.row_count));
        }
        // header-declared sizes are what the rows really occupy
        if openstar_tables::generated::schema_matches(&t) == Some(false) {
            failures.push(format!("{name}: generated schema mismatch"));
        }
        let back = t.decode().to_bytes();
        if back != t.bytes() {
            let at = back.iter().zip(t.bytes()).position(|(a, b)| a != b);
            failures.push(format!("{name}: round trip differs (len {} vs {}, first diff {at:?})", back.len(), t.bytes().len()));
        }
    }
    eprintln!("{n} tables, {rows} rows, {cols} columns, {empty} empty; {} failures", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Spot values from the 2026-11-01 spike's pinned rows (themselves cross-checked against an independent reader).
#[cfg(client_tables)]
#[test]
fn client_spot_values() {
    use openstar_tables::generated::{creature2, spell4, world_location2};
    let Some(dir) = client_dir() else { return };
    let wl = world_location2::Table::open(dir.join("WorldLocation2.tbl")).unwrap();
    assert_eq!(wl.len(), 33396);
    let r = wl.get(74).unwrap();
    assert_eq!((r.radius(), r.position0(), r.position1(), r.position2(), r.world_id()), (1.0, 45.0, 12.18798828125, 50.0, 46));
    let s = spell4::Table::open(dir.join("Spell4.tbl")).unwrap();
    assert_eq!(s.len(), 66383);
    assert_eq!(s.get(1).unwrap().description(), "Spell Used by AI for Evasion - Tier 1");
    let c = creature2::Table::open(dir.join("Creature2.tbl")).unwrap();
    assert_eq!(c.len(), 53137);
    assert_eq!(c.get(75999).unwrap().model_scale(), 2.0);
}

#[test]
fn character_creation_rows() {
    let Some(dir) = client_dir() else { return };
    let t = openstar_tables::creation::CreationTable::load(&dir).unwrap();
    assert_eq!(t.len(), 350);
    // row 21: Warrior (class 1), Human (race 1), sex 1, Exile (faction 167), a fresh level-1 start
    let r = t.get(21).unwrap();
    assert_eq!((r.class, r.race, r.sex, r.faction, r.xp, r.level), (1, 1, 1, 167, 0, 1));
    // boosted starts reach their level by XpPerLevel: 340950 xp is level 20, 26360090 level 50
    assert!(t.rows().iter().any(|r| r.xp == 340_950 && r.level == 20));
    assert!(t.rows().iter().any(|r| r.xp == 26_360_090 && r.level == 50));
    assert!(t.get(0).is_none());
}

#[test]
fn appearance_resolves_body_and_gear() {
    let Some(dir) = client_dir() else { return };
    let looks = openstar_tables::appearance::Looks::load(&dir).unwrap();
    // what the unmodified client's create screen sent for an Exile Human female (real-client capture, 2026-11-16): the seven
    // labels this race, sex and faction is customised by, and one value each
    let (labels, values) = ([2, 4, 7, 16, 22, 24, 25], [7, 4, 2, 6, 8, 2, 20]);
    assert_eq!(looks.labels(1, 1, 167), labels);
    let body: Vec<(u8, u16)> = looks.body(1, 1, 167, &labels, &values).iter().map(|v| (v.slot, v.display)).collect();
    assert_eq!(body, [(24, 1424), (25, 8583), (26, 313), (27, 6617), (28, 1498), (70, 7280)]);
    // nothing chosen: every label at its smallest value still gives a whole body
    let plain: Vec<u8> = looks.body(1, 1, 167, &[], &[]).iter().map(|v| v.slot).collect();
    assert_eq!(plain, [24, 25, 26, 27, 28, 70]);
    // a value the rows do not offer is ignored, not trusted
    assert_eq!(looks.body(1, 1, 167, &[2], &[9999]), looks.body(1, 1, 167, &[], &[]));
    // a Cassian (Dominion Human) is customised by the Dominion's labels
    assert_eq!(looks.labels(1, 1, 166), [2, 4, 7, 15, 21, 23, 25]);
    // the Warrior's starting gear has no display of its own: the display source of its level decides
    let v = looks.item(81344).unwrap();
    assert_eq!((v.slot, v.display), (2, 3840));
    let v = looks.item(81346).unwrap();
    assert_eq!((v.slot, v.display), (20, 119));
    let gear: Vec<u8> = looks.gear(&[81344, 81359, 81345, 8534, 81346, 81380, 81381]).iter().map(|v| v.slot).collect();
    assert_eq!(gear, [1, 2, 4, 5, 6, 20], "the shield (item 8534) has no display");
    assert!(looks.item(0).is_none());
    // a creature's display: the one entry of the Virtual Battle Beast's display group, no outfit
    let (display, outfit) = looks.creature(73464, 7);
    assert!(display != 0 && outfit == 0, "{display} {outfit}");
    assert_eq!(looks.creature(73464, 7), looks.creature(73464, 7), "stable for a unit");
    assert_eq!(looks.creature(0, 1), (0, 0));

    // Bug #249: Loftite-Infused Greaves (Item2 28048) resolves to ArmorLegs (slot 2), ItemDisplay 3857, with no
    // collision against Granok (race 3, male & female) CharacterCustomization body slots.
    let greaves = looks.item(28048).expect("Loftite-Infused Greaves display");
    assert_eq!((greaves.slot, greaves.display, greaves.colour_set, greaves.dye), (2, 3857, 0, 0));
    for sex in [0u32, 1] {
        let unit = looks.unit(3, sex, 167, &[], &[], &[28048, 81359, 81345, 8534, 81347, 81380, 81381]);
        let legs = unit.iter().find(|v| v.slot == 2).expect("Granok legs slot present");
        assert_eq!(legs.display, 3857, "Granok sex={sex} wears Loftite-Infused Greaves display 3857");
    }

    // DisguiseOutfit (`effectType 112`): Esper Phantasmal Armor `32823` (`dataBits00 = 9274`), Q8772 `44484`
    // (`dataBits01 = 2192`), Q8825 `45764` (`dataBits01 = 1407`), Engineer ExoSuit (`dataBits02 = 4807` / `7221`).
    let mut phantasmal: Vec<(u8, u16)> = looks.outfit_visuals(9274).into_iter().map(|v| (v.slot, v.display)).collect();
    phantasmal.sort();
    assert_eq!(phantasmal, [(1, 1880), (2, 1936), (3, 1881), (4, 1937), (5, 1934), (6, 1935)]);
    assert_eq!(looks.display_visual(2192, 0).map(|v| (v.slot, v.display)), Some((20, 2192)));
    assert_eq!(looks.display_visual(1407, 0).map(|v| (v.slot, v.display)), Some((20, 1407)));
    assert_eq!(looks.display_visual(4807, 0).map(|v| (v.slot, v.display)), Some((64, 4807)));
    assert_eq!(looks.display_visual(7221, 0).map(|v| (v.slot, v.display)), Some((64, 7221)));
    assert!(looks.display_visual(0, 0).is_none());
}
