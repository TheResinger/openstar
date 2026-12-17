//! `GameLib.GetReputationLevels`, and the local player's reputations: 0x025E's reputation block, 0x01A5 ReputationChange and its events,
//! `GameLib.GetReputationInfo`, and the reputations in the dispositions and the communicator's conditions.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::communicator::{CommRow, CommunicatorData};
use openstar_lua::galactic_archive::{ArchiveTables, ArticleRow};
use openstar_lua::openstar_rules::{Factions, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, CharacterInitialize, IdPairList, IdValue32, ReputationChange};
use openstar_lua::quest_log::{QuestData, RewardFaction};
use openstar_lua::reputation::{FACTION_FLOATER_TEXT, REPUTATION_LEVEL_TEXTS};
use openstar_lua::{EventArg, GameInfo, GameLib, LuaRuntime, LuaUnit, UnitState, Units};

const PLAYER: u32 = 1;
const DOMINION: u32 = 166;
const EXILES: u32 = 167;
const LABEL: u32 = 600;
const CHILD: u32 = 601;
const HIDDEN: u32 = 602;
const RIVAL: u32 = 603;
const BONUS: u32 = 604;

fn faction(name: &str, flags: u32, order: u32, archive_article: u32) -> RewardFaction {
    RewardFaction { flags, name: name.into(), name_id: 1, order, archive_article }
}

fn units(rows: Vec<CommRow>) -> Rc<Units> {
    // Faction2 rows: Dominion and Exiles under 165, hostile (level 0); a label (flags 0x2 | 0x4) with a child; a
    // hidden faction; a rival the Exiles hate; one that ignores bonuses.
    let factions = Factions::from_rows(
        [(165, 0), (DOMINION, 165), (EXILES, 165), (LABEL, 0), (CHILD, LABEL), (HIDDEN, 0), (RIVAL, 0), (BONUS, 0)],
        [(DOMINION, EXILES, 0), (RIVAL, EXILES, 1)],
    );
    let factions_rows = HashMap::from([
        (165, faction("Nexus", 0, 0, 0)),
        (DOMINION, faction("Dominion", 0, 0, 0)),
        (EXILES, faction("Exiles", 0, 0, 0)),
        (LABEL, faction("Label", 0x2 | 0x4, 1, 42)),
        (CHILD, faction("Child", 0, 3, 0)),
        (HIDDEN, faction("Hidden", 0x1, 0, 0)),
        (RIVAL, faction("Rival", 0, 0, 0)),
        (BONUS, faction("Bonus", 0x10, 2, 0)),
    ]);
    let quests = QuestData { factions: factions_rows, ..Default::default() };
    let archive = ArchiveTables { articles: HashMap::from([(42, ArticleRow::default())]), ..Default::default() };
    let mut texts: HashMap<u32, String> = REPUTATION_LEVEL_TEXTS
        .iter()
        .zip(["Reviled", "Hated", "Shunned", "Disliked", "Wary", "Neutral", "Liked", "Accepted", "Popular", "Esteemed", "Beloved"])
        .map(|(&id, name)| (id, name.to_string()))
        .collect();
    texts.insert(FACTION_FLOATER_TEXT, "$1n $2n ($3n)".into());
    let units = Units::new(Formulas::from_rows([]))
        .with_factions(factions)
        .with_quest_data(quests)
        .with_archive_tables(archive)
        .with_ui_texts(texts)
        .with_communicator(CommunicatorData::new(rows, HashMap::new(), HashMap::new()));
    let player = UnitState { kind: 20, initial_faction: EXILES, faction: EXILES, name: "P".into(), ..Default::default() };
    units.insert(PLAYER, player);
    units.set_player(Some(PLAYER));
    Rc::new(units)
}

fn initialize(units: &Units, pairs: &[(u32, f32)]) {
    let pairs = pairs.iter().map(|&(id, v)| IdValue32 { id: id as u16, value: v.to_bits() }).collect();
    let m = CharacterInitialize { record_b0: IdPairList { id: EXILES as u16, pairs }, ..Default::default() };
    units.apply(&AnyMessage::CharacterInitialize(m));
    drop(units.drain_ui_events());
}

fn change(units: &Units, faction: u32, delta: f32) -> Vec<(String, Vec<EventArg>)> {
    units.apply(&AnyMessage::ReputationChange(ReputationChange { faction_id: faction as u16, delta }));
    units.drain_ui_events().into_iter().map(|e| (e.name.to_string(), e.args)).collect()
}

fn runtime(units: &Rc<Units>) -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn str(s: &str) -> EventArg {
    EventArg::Str(s.into())
}

#[test]
fn the_list_holds_what_the_player_regards_well() {
    let units = units(Vec::new());
    // Before 0x025E only the label shows: its flag 0x4 lists its standing (0, no relationship).
    assert_eq!(units.reputation_list(), [(LABEL, 0.0)]);
    initialize(&units, &[(CHILD, 2500.0), (HIDDEN, 10.0), (RIVAL, -5000.0), (BONUS, 100.0)]);
    // The hidden faction is kept but never listed; the rival is below Neutral (level 3).
    assert_eq!(units.reputation(HIDDEN), Some(10.0));
    assert_eq!(units.reputation_list(), [(LABEL, 0.0), (CHILD, 2500.0), (BONUS, 100.0)]);

    let rt = runtime(&units);
    let row = |i: u32| {
        format!(
            "local r = GameLib.GetReputationInfo()[{i}] return r.strName, r.nOrder, r.strParent, r.nParentOrder, \
             r.bIsLabel, r.bIgnoresBonuses, r.artFactionEntry ~= nil, r.nLevel, r.nCurrent"
        )
    };
    assert_eq!(eval(&rt, "return #GameLib.GetReputationInfo()"), "Integer(3)");
    assert_eq!(
        eval(&rt, &row(1)),
        "String(\"Label\") Integer(1) String(\"\") Integer(0) Boolean(true) Boolean(false) Boolean(true) Nil Nil"
    );
    assert_eq!(
        eval(&rt, &row(2)),
        "String(\"Child\") Integer(3) String(\"Label\") Integer(1) Boolean(false) Boolean(false) Boolean(false) \
         Integer(2) Integer(2500)"
    );
    assert_eq!(eval(&rt, "return GameLib.GetReputationInfo()[3].bIgnoresBonuses"), "Boolean(true)");
    // The article is a Game.GalacticArchiveArticle.
    assert_eq!(eval(&rt, "return type(GameLib.GetReputationInfo()[1].artFactionEntry)"), "String(\"userdata\")");
}

#[test]
fn reputations_before_the_player_are_dropped() {
    let units = units(Vec::new());
    units.set_player(None);
    initialize(&units, &[(CHILD, 2500.0)]);
    assert_eq!(units.reputation(CHILD), None);
}

#[test]
fn a_change_fires_the_floater_and_the_level_events() {
    let units = units(Vec::new());
    initialize(&units, &[(CHILD, 2500.0), (BONUS, 100.0)]);
    assert_eq!(
        change(&units, CHILD, 600.0),
        [
            (
                "FactionFloater".to_string(),
                vec![EventArg::Unit(PLAYER), str("Child 600 (3100)"), EventArg::Int(600), str("Child"), EventArg::Int(601)]
            ),
            ("ReputationChanged".to_string(), vec![str("Child"), EventArg::Int(3100), EventArg::Float(600.0)]),
        ]
    );
    // 3100 -> 3600 crosses Liked's warning at 3500: the next level's name.
    let e = change(&units, CHILD, 500.0);
    assert_eq!(e[1], ("ReputationBoundryWarning".to_string(), vec![str("Accepted"), str("Child")]));
    // 3600 -> 4100 reaches Accepted.
    let e = change(&units, CHILD, 500.0);
    assert_eq!(e[1], ("ReputationLevel".to_string(), vec![str("Accepted"), str("Child")]));
    assert_eq!(units.reputation_list()[1], (CHILD, 4100.0));

    // Half a point changes no integer part: kept, but nothing fires; the next half does, with `%.1g`.
    assert!(change(&units, BONUS, 0.5).is_empty());
    assert_eq!(units.reputation(BONUS), Some(100.5));
    assert_eq!(change(&units, BONUS, 0.5)[0].1[1], str("Bonus 0.5 (101)"));
}

#[test]
fn changes_that_show_nothing() {
    let units = units(Vec::new());
    // The player's own faction and a zero delta are ignored outright.
    assert!(change(&units, EXILES, 50.0).is_empty());
    assert!(change(&units, DOMINION, 0.0).is_empty());
    assert_eq!(units.reputation(EXILES), None);
    assert_eq!(units.reputation(DOMINION), None);
    // A hidden faction keeps the value silently.
    assert!(change(&units, HIDDEN, 50.0).is_empty());
    assert_eq!(units.reputation(HIDDEN), Some(50.0));
    // A new faction starts from the standing: Dominion is level 0 toward the Exiles, -32000.
    let e = change(&units, DOMINION, 100.0);
    assert_eq!(e[0].1[1], str("Dominion 100 (-31900)"));
    assert_eq!(units.reputation(DOMINION), Some(-31900.0));
    assert!(!units.reputation_list().iter().any(|&(f, _)| f == DOMINION));
}

#[test]
fn the_player_faction_asks_the_reputations_first() {
    let units = units(Vec::new());
    let creature = UnitState { kind: 0, initial_faction: DOMINION, faction: DOMINION, ..Default::default() };
    units.insert(2, creature);
    let rt = runtime(&units);
    rt.lua().globals().set("P", LuaUnit(PLAYER)).unwrap();
    rt.lua().globals().set("C", LuaUnit(2)).unwrap();
    assert_eq!(eval(&rt, "return P:GetDispositionTo(C)"), "Integer(0)");
    initialize(&units, &[(DOMINION, 5000.0)]);
    assert_eq!(eval(&rt, "return P:GetDispositionTo(C)"), "Integer(1)");
    // The Lua wrapper asks from the player's side when the argument is the player.
    assert_eq!(eval(&rt, "return C:GetDispositionTo(P)"), "Integer(1)");
    // The creature's own faction object has no callback: it still hates the Exiles.
    assert_eq!(units.disposition(2, PLAYER), 0);
}

#[test]
fn the_communicator_checks_the_range_and_rescans_on_a_change() {
    let row = CommRow { id: 9, text: "Come see me".into(), reputation_faction: CHILD, reputation_min: 3000, ..Default::default() };
    let units = units(vec![row.clone()]);
    initialize(&units, &[(CHILD, 2500.0)]);
    assert!(!units.row_conditions_hold(&row));
    assert!(units.row_conditions_hold(&CommRow { reputation_max: 2500, reputation_min: 0, ..row.clone() }));
    assert!(!units.row_conditions_hold(&CommRow { reputation_max: 2499, reputation_min: 0, ..row.clone() }));
    units.communicator_world_ready();
    drop(units.drain_ui_events());
    // 2500 -> 3100: the row was below its minimum before, so the scan offers it.
    let names: Vec<String> = change(&units, CHILD, 600.0).into_iter().map(|(n, _)| n).collect();
    assert!(names.len() > 2, "{names:?}");
    // From above the minimum a further gain scans nothing (3100 -> 3400, short of the warning at 3500).
    let names: Vec<String> = change(&units, CHILD, 300.0).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["FactionFloater", "ReputationChanged"]);
}

#[test]
fn reputation_levels() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // No world: nil.
    let v = rt.eval("t", "return require('GameLib').GetReputationLevels()").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Nil])");

    let names = ["Neutral", "Liked", "Accepted", "Popular", "Esteemed", "Beloved"];
    let texts: HashMap<u32, String> =
        REPUTATION_LEVEL_TEXTS[5..].iter().zip(names).map(|(&id, n)| (id, n.to_string())).collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local l = require('GameLib').GetReputationLevels() local out = {} \
             for i, e in ipairs(l) do out[#out + 1] = i .. ':' .. e.strName .. ':' .. e.nMin .. ':' .. e.nMax end \
             return #l, table.concat(out, ' ')",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        r#"MultiValue([Integer(6), String("1:Neutral:0:2000 2:Liked:2000:4000 3:Accepted:4000:8000 4:Popular:8000:16000 5:Esteemed:16000:32000 6:Beloved:32000:32000")])"#
    );
}
