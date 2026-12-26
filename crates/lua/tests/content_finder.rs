//! `ContentFinderLib.GetSuggestedContent` (`FUN_140765b00`) over `MatchingGameMap.tbl` / `MatchingGameType.tbl`,
//! and the `Game.MatchMakingEntry` it returns.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::content_finder::{
    ContentFinderData, MatchWorldRow, MatchingGameMapRow, MatchingGameTypeRow, VeteranTierRow,
};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::map_zone::{hex_at, MapZoneRow, MapZones};
use openstar_lua::path_episode::{PathData, WorldLocation};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::quest_log::{EpisodeQuestRow, QuestData, QuestGates, QuestHubRow, QuestRow};
use openstar_lua::{ContentFinderLib, LuaRuntime, MatchMakingEntryLib, MatchMakingLib, UnitState, Units};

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
        ..Default::default()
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
        worlds: HashMap::from([(
            1005,
            MatchWorldRow { veteran_tier_scaling_type: 2, reward_rotation_content_id: 17, ..Default::default() },
        )]),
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
    rt.register(MatchMakingLib).unwrap();
    rt.eval("t", "require 'ContentFinderLib' require 'MatchMakingEntry' require 'MatchMakingLib'").unwrap();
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

/// `GetMatchMakingEntries`' entries as names, "random" for the random entry.
fn entries(rt: &LuaRuntime, args: &str) -> String {
    let code = format!(
        "local l = MatchMakingLib.GetMatchMakingEntries({args}) if l == nil then return 'nil' end \
         local s = {{}} for _, e in ipairs(l) do s[#s + 1] = e:IsRandom() and 'random' or e:GetInfo().strName end \
         return table.concat(s, ' ')"
    );
    rt.eval("t", &code).unwrap().iter().map(|v| v.to_string().unwrap_or_default()).collect()
}

#[test]
fn match_making_entries_list_the_maps_of_a_type() {
    let (rt, units) = runtime(true);
    units.update(PLAYER, |u| u.level = 25);
    // Two non-veteran Dungeons in range (map 7 is gated) offer a random entry first.
    assert_eq!(entries(&rt, "1"), "random Map1 Map2");
    assert_eq!(entries(&rt, "1, false, false"), "random Map1 Map2");
    // One veteran Dungeon: no random entry.
    assert_eq!(entries(&rt, "1, true"), "Map5");
    // Arena lists its game types, not maps; a type past 15 is nil, an unknown one empty.
    assert_eq!(entries(&rt, "3"), "Type13");
    assert_eq!(entries(&rt, "16"), "nil");
    assert_eq!(entries(&rt, "9"), "");
    // Below every range: nothing, unless every level is asked for (the prerequisite still applies).
    units.update(PLAYER, |u| u.level = 3);
    assert_eq!(entries(&rt, "1"), "");
    assert_eq!(entries(&rt, "1, false, true"), "Map1 Map2");
    assert_eq!(entries(&rt, "3, nil, 1"), "Type13");
}

#[test]
fn the_highest_prime_level_of_a_world() {
    let mut d = data();
    let world = |offset, max| MatchWorldRow {
        veteran_tier_scaling_type: 2,
        prime_level_offset: offset,
        prime_level_max: max,
        ..Default::default()
    };
    d.worlds.insert(1, world(1, 5));
    // The offset past the highest tier wraps, so the cap applies.
    d.worlds.insert(2, world(3, 5));
    d.worlds.insert(3, MatchWorldRow { veteran_tier_scaling_type: 9, prime_level_max: 5, ..Default::default() });
    let units = Units::new(Formulas::from_rows([])).with_content_finder(d);
    assert_eq!([1, 2, 3, 4].map(|w| units.max_prime_level(w)), [1, 5, 0, 0]);
}

#[test]
fn queued_entries_list_each_queue() {
    use openstar_lua::openstar_wire::{MatchJoined, QueueJoined};
    let (mut rt, units) = runtime(true);
    rt.register(openstar_lua::MatchingGameLib).unwrap();
    let names = |rt: &LuaRuntime, arg: &str| {
        eval(
            rt,
            &format!(
                "local t = MatchMakingLib.GetQueuedEntries({arg}) local r = {{}} \
                 for i = 1, 4 do r[i] = t[i] and t[i]:GetInfo().strName or '-' end return table.concat(r, ' ')"
            ),
        )
    };
    assert_eq!(names(&rt, ""), [r#"String("- - - -")"#]);
    // Battleground maps 10, an unknown row and 11; an Arena queue by its game type 13.
    let joined = |match_type, game_type, maps: Vec<u32>| QueueJoined {
        match_type,
        unknown_14: game_type,
        game_map_ids: maps,
        ..Default::default()
    };
    units.apply(&AnyMessage::QueueJoined(joined(0, 0, vec![10, 99, 11])));
    units.apply(&AnyMessage::QueueJoined(joined(3, 13, vec![])));
    // The unknown row leaves a hole at its index.
    assert_eq!(names(&rt, ""), [r#"String("Map10 - Map11 Type13")"#]);
    assert_eq!(names(&rt, "16"), [r#"String("Map10 - Map11 Type13")"#]);
    assert_eq!(names(&rt, "3"), [r#"String("Type13 - - -")"#]);
    assert_eq!(names(&rt, "1"), [r#"String("- - - -")"#]);
    assert_eq!(eval(&rt, "return MatchMakingLib.GetQueuedEntries(0)[1]:IsPvpGame()"), ["Boolean(true)"]);

    // The current match: a Battleground map is a PvP game, a Dungeon map or an unknown row is not.
    let pvp = |rt: &LuaRuntime| eval(rt, "return require('MatchingGameLib').IsInPvpGame()");
    assert_eq!(pvp(&rt), ["Boolean(false)"]);
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 10 }));
    assert_eq!(pvp(&rt), ["Boolean(true)"]);
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 1 }));
    assert_eq!(pvp(&rt), ["Boolean(false)"]);
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 99 }));
    assert_eq!(pvp(&rt), ["Boolean(false)"]);
}

const EXILE: u32 = 167;
const DOMINION: u32 = 166;

/// Episode 10 * n with quest n at `con_level`, and Exile hub n at (100 n, 0, 0); Dominion has none.
fn quest_data(quests: &[(u32, QuestRow)]) -> (QuestData, PathData) {
    let mut d = QuestData::default();
    let mut path = PathData::default();
    for &(n, row) in quests {
        d.quests.insert(n, row);
        d.episodes.insert(10 * n);
        d.episode_quests.push(EpisodeQuestRow { episode: 10 * n, quest: n, order: 0, flags: 0 });
        d.episode_hubs.insert(10 * n, (n, 0));
        d.hubs.insert(n, QuestHubRow { location: 500 + n, name: format!("Hub{n}") });
        let position = [100.0 * n as f32, 0.0, 0.0];
        path.world_locations.insert(500 + n, WorldLocation { position, world: 7, zone: 30, ..Default::default() });
    }
    (d, path)
}

/// A level 3 Exile Human (race 1) Esper (class 3) at the origin.
fn quest_units(quests: &[(u32, QuestRow)]) -> Units {
    let (d, path) = quest_data(quests);
    let hex = hex_at(100.0, 0.0);
    let zone = MapZoneRow {
        id: 44,
        world_zone: 30,
        hex_min: hex,
        hex_lim: hex,
        continent: 1,
        worlds: vec![7],
        ..Default::default()
    };
    let zones = MapZones::new(vec![zone], HashMap::from([(1, 0)]), HashMap::from([(7, 0)]));
    let units = Units::new(Formulas::from_rows([])).with_quest_data(d).with_path_data(path).with_map_zones(zones);
    let player = UnitState { kind: 20, level: 3, initial_faction: EXILE, race: 1, class_id: 3, ..Default::default() };
    units.insert(PLAYER, player);
    units.set_player(Some(PLAYER));
    units
}

fn at_level(con_level: u32) -> QuestRow {
    QuestRow { con_level, min_level: con_level, ..QuestRow::default() }
}

#[test]
fn suggests_the_nearest_hub_with_a_quest_for_the_player() {
    let units = quest_units(&[
        // Hub 1 is the nearest, but too high a level; 2 is another content finder type; 3 is for the Dominion.
        (1, at_level(6)),
        (2, QuestRow { content_finder_type: 1, ..at_level(3) }),
        (3, QuestRow { gates: QuestGates { faction: 1, ..Default::default() }, ..at_level(3) }),
        // Within the margin of two levels.
        (4, QuestRow { group_size: 5, ..at_level(5) }),
        (5, at_level(3)),
    ]);
    let picked = |units: &Units| units.suggested_quest().map(|s| (s.hub, s.episode, s.quest));
    assert_eq!(picked(&units), Some((4, 40, 4)));
    units.set_player_position([600.0, 0.0, 0.0]);
    assert_eq!(picked(&units), Some((5, 50, 5)));
    // The Dominion's episodes have no hub, and no one's have at level 20.
    units.update(PLAYER, |u| u.initial_faction = DOMINION);
    assert_eq!(picked(&units), None);
    units.update(PLAYER, |u| (u.initial_faction, u.level) = (EXILE, 20));
    assert_eq!(picked(&units), None);
}

#[test]
fn the_suggested_quest_reaches_lua() {
    use openstar_lua::{EpisodeLib, QuestLib};
    let units = Rc::new(quest_units(&[(1, QuestRow { group_size: 5, ..at_level(3) })]));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ContentFinderLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    rt.register(QuestLib).unwrap();
    rt.eval("t", "require 'ContentFinderLib' require 'Episode' require 'Quest'").unwrap();
    assert_eq!(
        eval(
            &rt,
            "local t = ContentFinderLib.GetSuggestedContent().tQuestInfo \
             return t.hubSuggested:GetName(), t.epiSuggested:GetId(), t.queSuggested:GetId(), t.bInProgress, \
             t.nRecommendedGroupSize",
        ),
        [r#"String("Hub1")"#, "Integer(10)", "Integer(1)", "Boolean(false)", "Integer(5)"]
    );
    // `QuestHub:GetSubZoneId`: the map zone at the hub, for `GameLib.SetNavPoint`.
    assert_eq!(
        eval(&rt, "return ContentFinderLib.GetSuggestedContent().tQuestInfo.hubSuggested:GetSubZoneId()"),
        ["Integer(44)"]
    );
}

#[test]
fn the_accept_checks_read_the_quests_gates() {
    let gated = |gates: QuestGates| QuestRow { min_level: 3, gates, ..QuestRow::default() };
    let open = QuestGates::default();
    let units = quest_units(&[
        (1, gated(open)),
        (2, gated(QuestGates { faction: 0, ..open })),
        (3, gated(QuestGates { faction: 1, ..open })),
        (4, gated(QuestGates { race: 1, class: 3, ..open })),
        (5, gated(QuestGates { race: 2, ..open })),
        (6, gated(QuestGates { class: 1, ..open })),
        // Needs quests 1 and 2, either of them, and either them or the level.
        (7, gated(QuestGates { quests: [1, 2, 0], ..open })),
        (8, gated(QuestGates { quests: [1, 2, 0], flags: 0x1, ..open })),
        (9, gated(QuestGates { quests: [1, 2, 0], flags: 0x2, ..open })),
    ]);
    let codes = |units: &Units| (1..=9).map(|q| units.quest_accept_check(q, !0)).collect::<Vec<_>>();
    assert_eq!(codes(&units), [0, 0, 14, 0, 4, 5, 8, 8, 0]);
    // Below the level: 9 has neither.
    units.update(PLAYER, |u| u.level = 2);
    assert_eq!(codes(&units), [3, 3, 14, 3, 4, 5, 3, 3, 3]);
    units.update(PLAYER, |u| u.level = 3);
    let done = |quest_id: u16| {
        let m = openstar_lua::openstar_wire::QuestState { quest_id, state: 3, dynamic_objective_id: 0 };
        units.apply(&AnyMessage::QuestState(m));
    };
    // A quest in the list is not done, not even with its objectives met.
    let achieved = openstar_lua::openstar_wire::QuestState { quest_id: 1, state: 2, dynamic_objective_id: 0 };
    units.apply(&AnyMessage::QuestState(achieved));
    assert_eq!(codes(&units)[6..], [8, 8, 0]);
    done(2);
    assert_eq!(codes(&units)[6..], [8, 0, 0]);
    done(1);
    assert_eq!(codes(&units)[6..], [0, 0, 0]);
    // The mask leaves a check out.
    assert_eq!(units.quest_accept_check(3, !0x1000), 0);
}
