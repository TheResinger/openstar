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
