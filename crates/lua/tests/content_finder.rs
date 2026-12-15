//! `ContentFinderLib.GetSuggestedContent` (`FUN_140765b00`) over `MatchingGameMap.tbl` / `MatchingGameType.tbl`,
//! and the `Game.MatchMakingEntry` it returns.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::content_finder::{
    ContentFinderData, MatchWorldRow, MatchingGameMapRow, MatchingGameTypeRow, VeteranTierRow,
};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::{ContentFinderLib, LuaRuntime, MatchMakingEntryLib, Units};

const PLAYER: u32 = 0x10;

fn game_type(id: u32, match_type: u32, flags: u32, min_level: u32, max_level: u32) -> MatchingGameTypeRow {
    MatchingGameTypeRow {
        id,
        name: format!("Type{id}"),
        description: format!("TypeDesc{id}"),
        match_type,
        flags,
        team_size: 5,
        min_level,
        max_level,
    }
}

fn map(id: u32, game_type_id: u32, recommended_item_level: u32, prerequisite_id: u32) -> MatchingGameMapRow {
    MatchingGameMapRow {
        id,
        flags: 1,
        name: format!("Map{id}"),
        description: format!("Desc{id}"),
        game_type_id,
        world_id: 1000 + id,
        recommended_item_level,
        prerequisite_id,
    }
}

fn data() -> ContentFinderData {
    let types = [
        // Dungeon L10-50, Dungeon L20-50, Expedition L6-50, Adventure (not offered), veteran Dungeon L5-50.
        game_type(1, 1, 0x83, 10, 50),
        game_type(2, 1, 0x83, 20, 50),
        game_type(3, 8, 0x83, 6, 50),
        game_type(4, 2, 0x82, 1, 50),
        game_type(5, 1, 0xa1, 5, 50),
        // Battleground L6-14 and L15-29, Warplot L15-50, Arena L15-50.
        game_type(10, 0, 1, 6, 14),
        game_type(11, 0, 1, 15, 29),
        game_type(12, 4, 1, 15, 50),
        game_type(13, 3, 1, 15, 50),
    ];
    let mut not_offered = map(6, 1, 1, 0);
    not_offered.flags = 0;
    ContentFinderData {
        maps: vec![
            map(1, 1, 10, 0),
            map(2, 2, 20, 0),
            map(3, 3, 6, 0),
            map(4, 4, 1, 0),
            map(5, 5, 5, 0),
            not_offered,
            // Gated behind level 30.
            map(7, 2, 1, 77),
            map(10, 10, 0, 0),
            map(11, 11, 0, 0),
            map(12, 12, 0, 0),
            map(13, 13, 0, 0),
        ],
        types: types.into_iter().map(|t| (t.id, t)).collect(),
        worlds: HashMap::from([(1005, MatchWorldRow { veteran_tier_scaling_type: 2, reward_rotation_content_id: 17 })]),
        veteran_tiers: vec![
            VeteranTierRow { prime_level: 1, scaling_type: 2, menace: 100 },
            VeteranTierRow { prime_level: 1, scaling_type: 3, menace: 999 },
            VeteranTierRow { prime_level: 2, scaling_type: 2, menace: 200 },
        ],
        texts: HashMap::new(),
    }
}

fn runtime(with_player: bool) -> (LuaRuntime, Rc<Units>) {
    let gate = PrerequisiteRow {
        flags: 0,
        entries: [
            PrerequisiteEntry { kind: 1, comparison: 4, object: 0, value: 30 },
            PrerequisiteEntry::default(),
            PrerequisiteEntry::default(),
        ],
    };
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_prerequisites(HashMap::from([(77, gate)]))
            .with_content_finder(data()),
    );
    if with_player {
        let m = RegisterWorldUnit {
            unit_id: PLAYER,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
            ..Default::default()
        };
        assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
        units.set_player(Some(PLAYER));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ContentFinderLib).unwrap();
    rt.register(MatchMakingEntryLib).unwrap();
    rt.eval("t", "require 'ContentFinderLib' require 'MatchMakingEntry'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

/// The suggested PvE and PvP maps' names, "-" for none.
fn suggested(rt: &LuaRuntime) -> Vec<String> {
    eval(
        rt,
        "local t = ContentFinderLib.GetSuggestedContent() \
         local function n(e) return e and e:GetInfo().strName or '-' end \
         return n(t.matchPvE), n(t.matchPvP), tostring(t.tQuestInfo)",
    )
}

#[test]
fn picks_the_highest_minimum_level_the_player_meets() {
    let (rt, units) = runtime(true);
    units.update(PLAYER, |u| u.level = 3);
    assert_eq!(suggested(&rt), [r#"String("-")"#, r#"String("-")"#, r#"String("nil")"#]);
    // Level 7: the Expedition (min 6) beats the veteran Dungeon (min 5); Battleground L6-14.
    units.update(PLAYER, |u| u.level = 7);
    assert_eq!(suggested(&rt), [r#"String("Map3")"#, r#"String("Map10")"#, r#"String("nil")"#]);
    // Level 25: Dungeon min 20 (map 7 is still gated); the PvP minimums tie at 15, and Warplot (priority 2)
    // comes before Arena (3) and after the Battleground (0).
    units.update(PLAYER, |u| u.level = 25);
    assert_eq!(suggested(&rt), [r#"String("Map2")"#, r#"String("Map11")"#, r#"String("nil")"#]);
    // Level 30 passes map 7's prerequisite: it ties with map 2 on level and wins on the lower recommended item
    // level (the player's item level reads 0); the Battleground L15-29 drops out, Warplot beats Arena (and is
    // named by its game type).
    units.update(PLAYER, |u| u.level = 30);
    assert_eq!(suggested(&rt), [r#"String("Map7")"#, r#"String("Type12")"#, r#"String("nil")"#]);
}

#[test]
fn nothing_without_a_player_or_store() {
    let (rt, _units) = runtime(false);
    assert_eq!(suggested(&rt), [r#"String("-")"#, r#"String("-")"#, r#"String("nil")"#]);
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(ContentFinderLib).unwrap();
    assert_eq!(eval(&rt, "require 'ContentFinderLib' return next(ContentFinderLib.GetSuggestedContent())"), ["Nil"]);
}

#[test]
fn the_entry_answers_its_info() {
    let (rt, units) = runtime(true);
    units.update(PLAYER, |u| u.level = 5);
    let got = eval(
        &rt,
        "local e = ContentFinderLib.GetSuggestedContent().matchPvE \
         local i = e:GetInfo() local p = '' \
         for _, r in ipairs(i.tPrimeLevels) do p = p .. r.nPrimeLevel .. ':' .. r.nRecommendedHeroism .. ' ' end \
         return MatchMakingEntry.is(e), MatchMakingEntry.is({}), i.strName, i.strDescription, i.nGameId, \
         i.nRewardRotationContentId, i.eMatchType, i.nTeamSize, i.nMinLevel, i.nMaxLevel, i.nRecommendedItemLevel, \
         i.nMaxPrimeLevel, p, e:IsPveGame(), e:IsPvpGame(), e:IsRandom(), e:IsVeteran(), e == e",
    );
    assert_eq!(
        got,
        [
            "Boolean(true)",
            "Boolean(false)",
            r#"String("Map5")"#,
            r#"String("Desc5")"#,
            "Integer(1005)",
            "Integer(17)",
            "Integer(1)",
            "Integer(5)",
            "Integer(5)",
            "Integer(50)",
            "Integer(5)",
            "Integer(0)",
            r#"String("1:100 2:200 ")"#,
            "Boolean(true)",
            "Boolean(false)",
            "Boolean(false)",
            "Boolean(true)",
            "Boolean(true)",
        ]
    );
}

#[test]
fn arena_and_warplot_entries_use_the_game_type_texts() {
    let (rt, units) = runtime(true);
    units.update(PLAYER, |u| u.level = 30);
    let got = eval(&rt, "local i = ContentFinderLib.GetSuggestedContent().matchPvP:GetInfo() return i.strName, i.strDescription, i.eMatchType");
    assert_eq!(got, [r#"String("Type12")"#, r#"String("TypeDesc12")"#, "Integer(4)"]);
}

#[test]
fn unbuilt_entry_methods_name_the_native() {
    let (rt, units) = runtime(true);
    units.update(PLAYER, |u| u.level = 7);
    let err = rt.eval("t", "ContentFinderLib.GetSuggestedContent().matchPvE:CanQueue()").unwrap_err().to_string();
    assert!(err.contains("MatchMakingEntry:CanQueue") && err.contains("14073c570"), "{err}");
}
