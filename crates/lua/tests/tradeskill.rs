//! The profession manager (0x0856, 0x0860, 0x085F, 0x085E, 0x0861, 0x0854, 0x0853) and the `CraftingLib` natives
//! built on it: `GetKnownTradeskills`, `GetTradeskillInfo`, `GetSchematicInfo`, `GetCurrentCraft`,
//! `LearnTradeskill`, `CraftItem`.

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CraftingCurrentCraft, CraftingFinish, ItemAdd, ItemLocation, ItemRecord, ProfessionUpdate,
    ProfessionsLoad, SchematicAddLearned, SchematicCoordinate, SchematicRemoveLearned, TradeskillRecord,
    TradeskillRelearnCooldown,
};
use openstar_lua::tradeskill::{SchematicRow, TalentTierRow, TierRow, TradeskillDef, TradeskillTables};
use openstar_lua::{ClientRequest, CraftingLib, ItemData, ItemDef, LuaRuntime, Units};

const COOKING: u32 = 2;
const ROOT: u32 = 100;
const HIDDEN: u32 = 101;
const OPEN: u32 = 102;
const TIER2: u32 = 103;
const MATERIAL: u32 = 600;

fn tables() -> TradeskillTables {
    let tier = |required_xp, relearn_cost| TierRow {
        required_xp,
        learn_xp: 5,
        craft_xp: 10,
        fail_xp: 2,
        max_additives: 0,
        relearn_cost,
    };
    let mut t = TradeskillTables::default();
    t.tradeskills.insert(
        COOKING,
        TradeskillDef {
            name: "Cooking".into(),
            description: "Cook".into(),
            flags: 9,
            max_additives: 3,
            axis_names: ["N".into(), "E".into(), "S".into(), "W".into()],
            tiers: vec![tier(0, 0), tier(270, 10000), tier(1710, 50000)],
            talent_tiers: vec![16],
        },
    );
    t.talent_tiers.insert(16, TalentTierRow { points_to_unlock: 1, bonuses: [115, 999, 0, 0, 0] });
    t.bonuses.insert(115);
    let row = |output, tier, flags, parent, vector: (f32, f32), radius| SchematicRow {
        tradeskill: COOKING,
        output,
        output_count: 2,
        tier,
        flags,
        materials: [MATERIAL, 0, 0, 0, 0],
        costs: [3, 0, 0, 0, 0],
        parent,
        vector_x: vector.0,
        vector_y: vector.1,
        radius,
        discoverable_quadrant: 1,
        ..SchematicRow::default()
    };
    t.index_schematics([
        (ROOT, row(500, 1, 1, 0, (0.0, 0.0), 1.0)),
        (HIDDEN, row(501, 1, 2, ROOT, (5.0, 6.0), 1.5)),
        (OPEN, row(502, 1, 0, ROOT, (-3.0, 0.0), 2.0)),
        (TIER2, row(503, 2, 1, 0, (0.0, 0.0), 1.0)),
    ]);
    t
}

fn items() -> ItemData {
    let mut d = ItemData::default();
    for (id, name) in [(500, "Soup"), (501, "Spicy Soup"), (502, "Cold Soup"), (503, "Stew"), (MATERIAL, "Meat")] {
        d.items.insert(id, ItemDef { id, name_text: id, ..ItemDef::default() });
        d.texts.insert(id, name.into());
    }
    d
}

fn setup() -> (Rc<Units>, LuaRuntime) {
    let tables = CraftingTables { tradeskill: tables(), ..CraftingTables::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items()));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::ItemLib).unwrap();
    rt.register(openstar_lua::MoneyLib).unwrap();
    (units, rt)
}

fn record(xp: u32, active: bool) -> TradeskillRecord {
    TradeskillRecord {
        tradeskill_id: COOKING,
        xp,
        flags: active.into(),
        talent_points: 1,
        talent_ids: [115, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..TradeskillRecord::default()
    }
}

fn load(units: &Units, xp: u32) {
    assert!(units.apply(&AnyMessage::ProfessionsLoad(ProfessionsLoad {
        tradeskills: vec![record(xp, true)],
        schematic_ids: vec![HIDDEN],
        coordinates: vec![SchematicCoordinate { schematic_id: HIDDEN, x: 4.0, y: 4.5 }],
        ..ProfessionsLoad::default()
    })));
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", run(rt, code))
}

fn run(rt: &LuaRuntime, code: &str) -> mlua::MultiValue {
    rt.eval("t", &format!("local CraftingLib = require('CraftingLib') {code}")).unwrap()
}

#[test]
fn a_load_learns_the_auto_learn_schematics_of_the_tier_and_the_listed_ones() {
    let (units, rt) = setup();
    load(&units, 300);
    let p = units.profession(COOKING).unwrap();
    assert_eq!(p.tier, 2);
    assert_eq!(p.known, vec![ROOT, TIER2, HIDDEN]);
    assert_eq!(p.coords.get(&HIDDEN), Some(&(4.0, 4.5)));
    let r = eval(&rt, "local l = CraftingLib.GetKnownTradeskills() return #l, l[1].eId, l[1].strName");
    assert_eq!(r, "MultiValue([Integer(1), Integer(2), String(\"Cooking\")])");
}

#[test]
fn an_update_on_a_new_tier_learns_its_auto_learn_schematics() {
    let (units, _rt) = setup();
    assert!(units.apply(&AnyMessage::ProfessionUpdate(ProfessionUpdate { record: record(10, true) })));
    assert_eq!(units.profession(COOKING).unwrap().known, vec![ROOT]);
    assert!(units.apply(&AnyMessage::ProfessionUpdate(ProfessionUpdate { record: record(2000, true) })));
    let p = units.profession(COOKING).unwrap();
    assert_eq!((p.tier, p.known), (3, vec![ROOT, TIER2]));
}

#[test]
fn tradeskill_info_reads_the_entry_and_the_profession() {
    let (units, rt) = setup();
    let r = eval(&rt, "local t = CraftingLib.GetTradeskillInfo(2) return t.nTierMax, t.nXpMax, t.bIsActive, t.nXp, t.bIsCoordinateCrafting, t.bIsHobby");
    assert_eq!(r, "MultiValue([Integer(3), Integer(1710), Boolean(false), Integer(0), Boolean(true), Boolean(true)])");
    assert_eq!(eval(&rt, "return CraftingLib.GetTradeskillInfo(7)"), "MultiValue([Nil])");
    load(&units, 300);
    let r = eval(
        &rt,
        "local t = CraftingLib.GetTradeskillInfo(2) \
         return t.eTier, t.nXpForTier, t.nXpForNextTier, t.monRelearnCost:GetAmount(), #t.tXpTiers, t.tAxisNames[2], \
         #t.tTalentTiers, t.tTalentTiers[1].nPointsNeeded, #t.tTalentTiers[1], t.tTalentTiers[1][1].bIsActive",
    );
    assert_eq!(
        r,
        "MultiValue([Integer(2), Integer(270), Integer(1710), Integer(10000), Integer(3), String(\"E\"), Integer(1), \
         Integer(1), Integer(1), Boolean(true)])"
    );
    assert_eq!(eval(&rt, "return CraftingLib.GetTradeskillTierXp(2, 9)"), "MultiValue([Integer(1710)])");
}

#[test]
fn the_relearn_cost_and_cooldown_need_an_inactive_profession() {
    let (units, rt) = setup();
    load(&units, 300);
    assert_eq!(eval(&rt, "return CraftingLib.GetRelearnCost(2):GetAmount()"), "MultiValue([Integer(0)])");
    assert!(units.apply(&AnyMessage::ProfessionUpdate(ProfessionUpdate { record: record(300, false) })));
    assert_eq!(eval(&rt, "return CraftingLib.GetRelearnCost(2):GetAmount()"), "MultiValue([Integer(10000)])");
    // ceil(4.2 * ln(2 + 0.7) - 2.9) = ceil(1.27) = 2 days.
    assert_eq!(eval(&rt, "return CraftingLib.GetTradeskillInfo(2).nRelearnCooldownDays"), "MultiValue([Integer(2)])");
    assert_eq!(eval(&rt, "return CraftingLib.GetRelearnCooldown()"), "MultiValue([Integer(0)])");
    assert!(units.apply(&AnyMessage::TradeskillRelearnCooldown(TradeskillRelearnCooldown { seconds: 86400 })));
    let r = run(&rt, "return CraftingLib.GetRelearnCooldown()");
    let days: f64 = rt.lua().unpack(r.into_iter().next().unwrap()).unwrap();
    assert!((days - 1.0).abs() < 1e-3, "{days}");
}

#[test]
fn schematic_info_lists_the_materials_and_the_sub_recipes() {
    let (units, rt) = setup();
    assert_eq!(eval(&rt, "return CraftingLib.GetSchematicInfo(999)"), "MultiValue([Nil])");
    load(&units, 300);
    let add = ItemRecord {
        item_guid: 1,
        item_id: MATERIAL,
        location: ItemLocation { location: 1, slot: 0 },
        stack_count: 4,
        durability: 1.0,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item: add, reason: 49 })));
    let r = eval(
        &rt,
        "local t = CraftingLib.GetSchematicInfo(100) \
         return t.strName, t.bIsKnown, t.nCraftXp, t.nCreateCount, #t.arMaterials, t.arMaterials[1].nNeeded, \
         t.arMaterials[1].nOwned, t.nMaxAdditives, t.fRadius, #t.tSubRecipes",
    );
    assert_eq!(
        r,
        "MultiValue([String(\"Soup\"), Boolean(true), Integer(10), Integer(2), Integer(1), Integer(3), Integer(4), \
         Integer(3), Integer(1), Integer(2)])"
    );
    // The known discoverable child shows the revealed coordinate; the other child is plain.
    let r = eval(
        &rt,
        "local s = CraftingLib.GetSchematicInfo(100).tSubRecipes \
         return s[1].nSchematicId, s[1].bIsKnown, s[1].bIsUndiscovered, s[1].fVectorX, s[2].strName, s[2].bIsKnown",
    );
    assert_eq!(
        r,
        "MultiValue([Integer(101), Boolean(true), Boolean(false), Integer(4), String(\"Cold Soup\"), Boolean(false)])"
    );
    // Forgotten, the discoverable child shows its search band instead.
    assert!(units.apply(&AnyMessage::SchematicRemoveLearned(SchematicRemoveLearned {
        tradeskill_id: COOKING,
        schematic_id: HIDDEN,
    })));
    let r = eval(
        &rt,
        "local s = CraftingLib.GetSchematicInfo(100).tSubRecipes[1] \
         return s.bIsUndiscovered, s.fDiscoveryAngle, s.fDiscoveryDistanceMin, s.fDiscoveryDistanceMax",
    );
    assert_eq!(r, "MultiValue([Boolean(true), Integer(135), Number(3.5), Number(7.5)])");
}

#[test]
fn the_current_craft_finds_the_sub_recipe_under_the_marker() {
    let (units, rt) = setup();
    load(&units, 300);
    assert_eq!(eval(&rt, "return CraftingLib.GetCurrentCraft()"), "MultiValue([Nil])");
    let craft = |x, y| {
        AnyMessage::CraftingCurrentCraft(CraftingCurrentCraft {
            schematic_id: ROOT as u16,
            schematic_count: 1,
            additive_count: 2,
            vector_x: x,
            vector_y: y,
            radius_multiplier: 1.0,
            discovery_multiplier: 1.0,
            ..CraftingCurrentCraft::default()
        })
    };
    // At the revealed coordinate of the known child.
    assert!(units.apply(&craft(4.5, 4.5)));
    let r = eval(&rt, "local c = CraftingLib.GetCurrentCraft() return c.nSchematicId, c.nSubSchematicId, c.nAdditiveCount");
    assert_eq!(r, "MultiValue([Integer(100), Integer(101), Integer(2)])");
    // At the unknown child's coordinate: nothing.
    assert!(units.apply(&craft(-3.0, 0.0)));
    assert_eq!(eval(&rt, "return CraftingLib.GetCurrentCraft().nSubSchematicId"), "MultiValue([Integer(0)])");
    // The completion fires its event with the craft's schematic and clears it.
    assert!(units.apply(&AnyMessage::CraftingFinish(CraftingFinish {
        passed: true,
        crafted_schematic_id: ROOT as u16,
        crafted_item_id: 500,
        earned_xp: 10,
        returned_item_ids: vec![0, MATERIAL],
        ..CraftingFinish::default()
    })));
    assert_eq!(units.current_craft().schematic, 0);
    let names: Vec<&str> = units.drain_ui_events().iter().map(|e| e.name).collect();
    assert!(names.contains(&"CraftingUpdateCurrent") && names.contains(&"CraftingSchematicComplete"), "{names:?}");
}

#[test]
fn learning_sends_0x0857_unless_the_profession_is_active() {
    let (units, rt) = setup();
    run(&rt, "CraftingLib.LearnTradeskill(2, 13)");
    let r = units.drain_requests();
    assert!(matches!(&r[..], [ClientRequest::TradeskillLearn(m)] if m.learn_tradeskill_id == 2 && m.drop_tradeskill_id == 13));
    load(&units, 300);
    run(&rt, "CraftingLib.LearnTradeskill(2, 0)");
    assert!(units.drain_requests().is_empty());
    // No station is in range, so nothing is crafted.
    assert_eq!(eval(&rt, "return CraftingLib.CraftItem(100)"), "MultiValue([Boolean(false)])");
}

#[test]
fn a_learned_schematic_fires_its_event() {
    let (units, _rt) = setup();
    load(&units, 0);
    units.drain_ui_events();
    assert!(units.apply(&AnyMessage::SchematicAddLearned(SchematicAddLearned {
        tradeskill_id: COOKING,
        schematic_id: OPEN,
        x: 1.0,
        y: 2.0,
    })));
    assert!(units.profession(COOKING).unwrap().known.contains(&OPEN));
    let names: Vec<&str> = units.drain_ui_events().iter().map(|e| e.name).collect();
    assert_eq!(names, ["CraftingSchematicLearned"]);
}
