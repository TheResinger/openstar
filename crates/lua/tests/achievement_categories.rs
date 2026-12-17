//! `AchievementsLib.GetAchievementCategoryTree` over `AchievementCategory.tbl` and the achievement manager's entries.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AchievementList, AchievementRecord, AnyMessage};
use openstar_lua::{AchievementCategoryRow, AchievementRow, AchievementsLib, LuaRuntime, Units};

fn category(id: u32, name: &str, parent: u32) -> AchievementCategoryRow {
    AchievementCategoryRow { id, name: name.into(), parent }
}

fn row(category: u32, flags: u32, perc_to_show: f32) -> AchievementRow {
    AchievementRow { category, flags, perc_to_show, ..Default::default() }
}

#[test]
fn the_tree_lists_the_categories_with_achievements_of_the_kind() {
    let rows = HashMap::from([
        // Shown from the start, under General > Zones > Algoroc.
        (1, row(12, 0, 0.0)),
        // Hidden until the server sends it, under General > Quests.
        (2, row(11, 0, 50.0)),
        // A guild achievement under Guild.
        (3, row(20, 4, 0.0)),
        // Flag 2: never listed.
        (4, row(21, 2, 0.0)),
        // Under root 5: left out.
        (5, row(5, 0, 0.0)),
    ]);
    let categories = vec![
        // A child before its parent: the parent's node is made first, then the child appended.
        category(12, "Algoroc", 10),
        category(1, "General", 0),
        category(10, "Zones", 1),
        category(11, "Quests", 1),
        category(20, "Guild", 0),
        category(21, "Secret", 20),
        category(5, "Hidden", 0),
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_achievements(rows).with_achievement_categories(categories));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    rt.eval("t", "A = require 'AchievementsLib'").unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap());

    rt.eval("t", "T = A.GetAchievementCategoryTree(false)").unwrap();
    assert_eq!(
        ask("#T, T[1].nCategoryId, T[1].strCategoryName, #T[1].tGroups, T[1].tGroups[1].nGroupId, T[1].tGroups[1].strGroupName"),
        r#"MultiValue([Integer(1), Integer(1), String("General"), Integer(1), Integer(10), String("Zones")])"#
    );
    assert_eq!(
        ask("#T[1].tGroups[1].tSubGroups, T[1].tGroups[1].tSubGroups[1].nSubGroupId, T[1].tGroups[1].tSubGroups[1].strSubGroupName"),
        r#"MultiValue([Integer(1), Integer(12), String("Algoroc")])"#
    );

    // Once the server sends achievement 2, Quests is listed after Zones.
    units.apply(&AnyMessage::AchievementList(AchievementList {
        achievements: vec![AchievementRecord { achievement_id: 2, ..Default::default() }],
        ..Default::default()
    }));
    assert_eq!(
        ask("#A.GetAchievementCategoryTree()[1].tGroups, A.GetAchievementCategoryTree()[1].tGroups[2].nGroupId"),
        "MultiValue([Integer(2), Integer(11)])"
    );

    // Guild: only Guild, without the flag-2 Secret group.
    rt.eval("t", "G = A.GetAchievementCategoryTree(true)").unwrap();
    assert_eq!(ask("#G, G[1].nCategoryId, #G[1].tGroups"), "MultiValue([Integer(1), Integer(20), Integer(0)])");
}

#[test]
fn recent_completions_come_newest_first_as_achievement_objects() {
    let tier = |category, parent_tier, texts: [u32; 3]| AchievementRow {
        category,
        point_enum: 2,
        perc_to_show: 50.0,
        parent_tier,
        texts,
        type_id: 7,
        ..Default::default()
    };
    // In table order: 2 names 1 as its parent tier first, so it is 1's child tier.
    let rows = vec![
        (1, tier(10, 0, [100, 101, 102])),
        (2, tier(10, 1, [200, 0, 0])),
        (3, tier(10, 1, [0, 0, 0])),
        (4, AchievementRow { category: 10, flags: 4, ..Default::default() }),
        (5, AchievementRow { category: 5, ..Default::default() }),
    ];
    let texts = HashMap::from([(100, "Tier One".to_string()), (101, "Do it".into()), (102, "0/1".into()), (200, "Tier Two".into())]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_achievements(rows)
            .with_achievement_texts(texts)
            .with_achievement_categories(vec![category(10, "General", 0), category(5, "Tradeskills", 0)]),
    );
    let done = |id: u16, time: u64| AchievementRecord { achievement_id: id, value_c: time, ..Default::default() };
    units.apply(&AnyMessage::AchievementList(AchievementList {
        achievements: vec![done(1, 100), done(2, 300), done(3, 0), done(4, 200), done(5, 400)],
        ..Default::default()
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    rt.eval("t", "A = require 'AchievementsLib'").unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap());

    // 5 is under root 5 and never listed, 3 is not complete, 4 is the guild's.
    rt.eval("t", "R = A.GetRecentCompletedAchievements()").unwrap();
    assert_eq!(ask("#R, R[1]:GetId(), R[2]:GetId()"), "MultiValue([Integer(2), Integer(2), Integer(1)])");
    assert_eq!(ask("#A.GetRecentCompletedAchievements(1)"), "MultiValue([Integer(1)])");
    assert_eq!(ask("A.GetRecentCompletedAchievements(5, true)[1]:GetId()"), "MultiValue([Integer(4)])");

    let one = "R[2]";
    assert_eq!(
        ask(&format!("{one}:GetName(), {one}:GetDescription(), {one}:GetProgressText(), {one}:GetPoints(), {one}:IsComplete()")),
        r#"MultiValue([String("Tier One"), String("Do it"), String("0/1"), Integer(25), Boolean(true)])"#
    );
    assert_eq!(
        ask(&format!("{one}:GetChildTier():GetId(), {one}:GetParentTier(), R[1]:GetParentTier() == {one}, {one}:IsChecklist()")),
        "MultiValue([Integer(2), Nil, Boolean(true), Boolean(true)])"
    );
    assert_eq!(ask(&format!("{one}:IsGuildAchievement(), {one}:IsCurrencyShown(), {one}:GetCategoryId()")), "MultiValue([Boolean(false), Boolean(false), Integer(10)])");
    assert!(rt.eval("t", "return R[1]:GetNumNeeded()").unwrap_err().to_string().contains("not implemented"));
}

#[test]
fn achievements_for_a_category_and_under_it() {
    let rows = vec![
        (3, row(12, 0, 0.0)),
        (1, row(11, 0, 0.0)),
        (2, row(12, 4, 0.0)),
        (4, row(12, 2, 0.0)),
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_achievements(rows).with_achievement_categories(vec![
        category(1, "General", 0),
        category(11, "Quests", 1),
        category(12, "Algoroc", 11),
    ]));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    rt.eval("t", "A = require 'AchievementsLib'").unwrap();
    let ids = |args: &str| {
        let v = rt
            .eval("t", &format!("local r = {{}} for _, a in ipairs(A.GetAchievementsForCategory({args})) do r[#r+1] = a:GetId() end return table.concat(r, ',')"))
            .unwrap();
        format!("{v:?}")
    };
    assert_eq!(ids("12"), r#"MultiValue([String("3")])"#);
    assert_eq!(ids("11, false"), r#"MultiValue([String("1")])"#);
    assert_eq!(ids("11, true"), r#"MultiValue([String("1,3")])"#);
    assert_eq!(ids("1, true, true"), r#"MultiValue([String("2")])"#);
}

#[test]
fn guild_points_and_category_parents() {
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_achievement_categories(vec![category(1, "General", 0), category(10, "Zones", 1)]),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("A = require 'AchievementsLib' return {e}")).unwrap());
    // A category's parent (0 at the top), nil without a row.
    assert_eq!(
        ask("A.GetCategoryParent(10), A.GetCategoryParent(1), A.GetCategoryParent(99), A.GetCategoryParent()"),
        "MultiValue([Integer(1), Integer(0), Nil, Nil])"
    );
    assert_eq!(ask("A.GetGuildAchievementPoints()"), "MultiValue([Integer(0)])");
}

#[test]
fn the_category_of_a_matching_game() {
    use openstar_lua::content_finder::{ContentFinderData, MatchEntry, MatchingGameMapRow, MatchingGameTypeRow};
    let map = |id, game_type_id, achievement_category| MatchingGameMapRow {
        id,
        game_type_id,
        achievement_category,
        ..Default::default()
    };
    let dungeon = MatchingGameTypeRow { id: 7, match_type: 1, ..Default::default() };
    let mut data = ContentFinderData { maps: vec![map(1, 7, 0), map(2, 7, 999), map(3, 7, 71), map(4, 7, 72)], ..Default::default() };
    data.types.insert(7, dungeon.clone());
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_content_finder(data).with_achievement_categories(vec![
            category(0x41, "Dungeons", 0),
            category(0x16b, "Other", 0),
            category(71, "Stormtalon", 0x41),
            category(72, "Kel Voreth", 0x41),
        ]),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    let entry = |match_type, map: Option<MatchingGameMapRow>, game_type: Option<MatchingGameTypeRow>| MatchEntry {
        match_type,
        veteran: 0,
        max_prime_level: 0,
        map,
        game_type,
    };
    let g = rt.lua().globals();
    g.set("Random", entry(1, None, None)).unwrap();
    g.set("RandomOther", entry(3, None, None)).unwrap();
    g.set("Map", entry(1, Some(map(4, 7, 72)), Some(dungeon.clone()))).unwrap();
    g.set("NoCategory", entry(1, Some(map(1, 7, 0)), Some(dungeon.clone()))).unwrap();
    g.set("Missing", entry(1, Some(map(2, 7, 999)), Some(dungeon.clone()))).unwrap();
    g.set("TypeOnly", entry(1, None, Some(dungeon))).unwrap();
    let ask = |e: &str| {
        format!(
            "{:?}",
            rt.eval(
                "t",
                &format!(
                    "A = require 'AchievementsLib' local t = A.GetCategoryForMatchingGame({e}) \
                     if type(t) ~= 'table' then return tostring(t) end \
                     return tostring(t.nCategoryId) .. '/' .. tostring(t.strCategoryName)"
                )
            )
            .unwrap()
        )
    };
    // A random queue goes by its MatchType; one the switch does not name falls back to 363.
    assert_eq!(ask("Random"), r#"MultiValue([String("65/Dungeons")])"#);
    assert_eq!(ask("RandomOther"), r#"MultiValue([String("363/Other")])"#);
    // A map's own category; an empty table for none; nil for an id without a row.
    assert_eq!(ask("Map"), r#"MultiValue([String("72/Kel Voreth")])"#);
    assert_eq!(ask("NoCategory"), r#"MultiValue([String("nil/nil")])"#);
    assert_eq!(ask("Missing"), r#"MultiValue([String("nil")])"#);
    // A game type without a map: the first map of that type whose category has a row.
    assert_eq!(ask("TypeOnly"), r#"MultiValue([String("71/Stormtalon")])"#);
    // Not an entry.
    assert_eq!(ask("{}"), r#"MultiValue([String("nil")])"#);
}
