//! The tradeskill achievement trees: `AchievementsLib.GetTradeskillAchievementCategoryTree`,
//! `GetTradeskillAchievementLayout` and `Game.Achievement:GetTradeskillLayout`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::achievement::TradeskillLayout;
use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AchievementList, AchievementRecord, AnyMessage};
use openstar_lua::tradeskill::{TradeskillDef, TradeskillTables};
use openstar_lua::{AchievementCategoryRow, AchievementRow, AchievementsLib, LuaRuntime, Units};

const ARMORER: u32 = 1;
const COOKING: u32 = 2;
const NO_GROUP: u32 = 3;

fn category(id: u32, name: &str, parent: u32) -> AchievementCategoryRow {
    AchievementCategoryRow { id, name: name.into(), parent }
}

fn row(category: u32, flags: u32) -> AchievementRow {
    AchievementRow { category, flags, perc_to_show: 50.0, ..Default::default() }
}

fn layout(achievement: u32, parents: [u32; 5], x: u32, y: u32) -> TradeskillLayout {
    TradeskillLayout { achievement, parents, x, y }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let mut tradeskill = TradeskillTables::default();
    for (id, achievement_category) in [(ARMORER, 13), (COOKING, 50), (NO_GROUP, 99)] {
        tradeskill.tradeskills.insert(id, TradeskillDef { achievement_category, ..TradeskillDef::default() });
    }
    let categories = vec![
        category(5, "Tradeskills", 0),
        category(13, "Armorer", 5),
        category(14, "Novice", 13),
        category(15, "Apprentice", 13),
        category(46, "More Tradeskills", 0),
        category(50, "Cooking", 46),
        category(1, "General", 0),
        // Under a root other than 5 and 46: never found.
        category(99, "Elsewhere", 1),
    ];
    let units = Units::new(Formulas::from_rows([]))
        .with_crafting_tables(CraftingTables { tradeskill, ..Default::default() })
        .with_achievements(HashMap::from([
            (10, row(14, 0)),
            (11, row(14, 0)),
            (12, row(14, 0)),
            // Flag 2 (hidden) and flag 4 (guild) are never listed.
            (13, row(14, 2)),
            (14, row(14, 4)),
            // Another category.
            (15, row(15, 0)),
            // No layout row: not listed. Achievement 10's child tier, to reach it.
            (16, AchievementRow { parent_tier: 10, ..row(14, 0) }),
        ]))
        .with_achievement_categories(categories)
        .with_tradeskill_layouts(vec![
            layout(10, [0; 5], 1, 2),
            // Parents 10 and 11 have layouts; 99 has none and is left out.
            layout(12, [10, 0, 99, 11, 0], 3, 4),
            layout(11, [0; 5], 5, 6),
            // A second row for 10: the first is kept.
            layout(10, [0; 5], 9, 9),
            layout(13, [0; 5], 0, 0),
            layout(14, [0; 5], 0, 0),
            layout(15, [0; 5], 0, 0),
        ]);
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    rt.eval("t", "A = require 'AchievementsLib'").unwrap();
    (rt, units)
}

fn ask(rt: &LuaRuntime, e: &str) -> String {
    format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap())
}

#[test]
fn the_category_tree_is_the_tradeskills_group_under_root_5_or_46() {
    let (rt, _) = runtime();
    rt.eval("t", &format!("T = A.GetTradeskillAchievementCategoryTree({ARMORER})")).unwrap();
    assert_eq!(
        ask(&rt, "T.nGroupId, T.strGroupName, #T.tSubGroups, T.tSubGroups[1].nSubGroupId, T.tSubGroups[2].strSubGroupName"),
        r#"MultiValue([Integer(13), String("Armorer"), Integer(2), Integer(14), String("Apprentice")])"#
    );
    assert_eq!(
        ask(&rt, &format!("A.GetTradeskillAchievementCategoryTree({COOKING}).strGroupName")),
        r#"MultiValue([String("Cooking")])"#
    );
    // A group outside the tradeskill roots, or a tradeskill with no row: nothing.
    assert_eq!(ask(&rt, &format!("select('#', A.GetTradeskillAchievementCategoryTree({NO_GROUP}))")), "MultiValue([Integer(0)])");
    assert_eq!(ask(&rt, "select('#', A.GetTradeskillAchievementCategoryTree(77))"), "MultiValue([Integer(0)])");
}

#[test]
fn the_layout_lists_the_categorys_entries_placed_in_a_tree() {
    let (rt, units) = runtime();
    // Nothing is in the progress map until the server sends it.
    assert_eq!(ask(&rt, "#A.GetTradeskillAchievementLayout(14)"), "MultiValue([Integer(0)])");
    let records = [12, 10, 11, 13, 14, 15, 16]
        .map(|id| AchievementRecord { achievement_id: id, ..Default::default() })
        .to_vec();
    units.apply(&AnyMessage::AchievementList(AchievementList { achievements: records }));
    rt.eval("t", "L = A.GetTradeskillAchievementLayout(14)").unwrap();
    assert_eq!(ask(&rt, "#L, L[1]:GetId(), L[2]:GetId(), L[3]:GetId()"), "MultiValue([Integer(3), Integer(10), Integer(11), Integer(12)])");

    rt.eval("t", "P = L[3]:GetTradeskillLayout()").unwrap();
    assert_eq!(
        ask(&rt, "P.x, P.y, #P.arParents, P.arParents[1].x, P.arParents[1].y, P.arParents[2].x, P.arParents[2].y"),
        "MultiValue([Integer(3), Integer(4), Integer(2), Integer(1), Integer(2), Integer(5), Integer(6)])"
    );
    assert_eq!(ask(&rt, "#L[1]:GetTradeskillLayout().arParents"), "MultiValue([Integer(0)])");
    // An achievement without a layout row has none.
    assert_eq!(ask(&rt, "L[1]:GetChildTier():GetId(), L[1]:GetChildTier():GetTradeskillLayout()"), "MultiValue([Integer(16), Nil])");
}
