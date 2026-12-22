//! The profession manager (0x0856, 0x0860, 0x085F, 0x085E, 0x0861, 0x0854, 0x0853) and the `CraftingLib` natives
//! built on it: `GetKnownTradeskills`, `GetTradeskillInfo`, `GetSchematicInfo`, `GetSchematicList`,
//! `GetCurrentCraft`, `LearnTradeskill`, `CraftItem`.

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CraftingCurrentCraft, CraftingFinish, ItemAdd, ItemLocation, ItemRecord, ProfessionUpdate,
    ProfessionsLoad, SchematicAddLearned, SchematicCoordinate, SchematicRemoveLearned, SupplySatchelCount,
    TradeskillRecord, TradeskillRelearnCooldown,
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
            achievement_category: 0,
            max_additives: 3,
            axis_names: ["N".into(), "E".into(), "S".into(), "W".into()],
            tiers: vec![tier(0, 0), tier(270, 10000), tier(1710, 50000)],
            talent_tiers: vec![16],
        },
    );
    t.talent_tiers.insert(16, TalentTierRow { points_to_unlock: 1, bonuses: [115, 999, 0, 0, 0], ..Default::default() });
    t.bonuses.insert(115, Default::default());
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
    rt.eval("t", &format!("local CraftingLib = require('CraftingLib') local Item = require('Item') {code}")).unwrap()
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
    // No station is in range, so nothing is crafted: no results, and `CraftingInterrupted`.
    units.drain_ui_events();
    assert_eq!(eval(&rt, "return CraftingLib.CraftItem(100)"), "MultiValue([])");
    let names: Vec<&str> = units.drain_ui_events().iter().map(|e| e.name).collect();
    assert_eq!(names, ["CraftingInterrupted"]);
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

fn add_item(units: &Units, guid: u64, item_id: u32, location: u16, stack_count: u32) {
    let item = ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot: guid as u32 },
        stack_count,
        durability: 1.0,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

fn satchel(units: &Units, material_id: u16, count: u16) {
    assert!(units.apply(&AnyMessage::SupplySatchelCount(SupplySatchelCount { material_id, count })));
}

#[test]
fn materials_count_the_inventory_the_satchel_and_both_banks() {
    let mut t = tables();
    t.materials = vec![(6, MATERIAL), (7, 999)];
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_crafting_tables(CraftingTables { tradeskill: t, ..CraftingTables::default() }),
    );
    add_item(&units, 1, MATERIAL, 1, 4);
    add_item(&units, 2, MATERIAL, 2, 0);
    add_item(&units, 3, MATERIAL, 10, 2);
    // The tradeskill overflow container (location 5) is not in scan mask 0x406.
    add_item(&units, 4, MATERIAL, 5, 50);
    assert_eq!(units.crafting_material_count(MATERIAL), 4 + 1 + 2);
    satchel(&units, 6, 5);
    // An id without a TradeskillMaterial row is ignored.
    satchel(&units, 8, 9);
    assert_eq!(units.satchel_count(8), 0);
    assert_eq!(units.crafting_material_count(MATERIAL), 4 + 1 + 2 + 5);
}

const CIRCUIT: u32 = 7;
const BOARD: u32 = 200;
const BLUEPRINT: u32 = 650;
const OUTPUT: u32 = 700;

/// A circuit board tradeskill whose schematic makes an item taking cores up to level 20 in slot bit 2, and the
/// cores: one that fits, one above the level, one for another slot, and one kept in the supply satchel.
fn power_core_setup() -> (Rc<Units>, LuaRuntime) {
    let mut t = tables();
    t.tradeskills.insert(CIRCUIT, TradeskillDef { name: "Armorer".into(), flags: 4, ..TradeskillDef::default() });
    t.materials = vec![(5, 803), (6, 804)];
    let row = SchematicRow { tradeskill: CIRCUIT, output: OUTPUT, tier: 1, ..SchematicRow::default() };
    let universal =
        SchematicRow { tradeskill: CIRCUIT, output: OUTPUT, tier: 0, flags: 4, materials: [BLUEPRINT, 0, 0, 0, 0], ..row };
    t.index_schematics([(BOARD, row), (BOARD + 1, universal)]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_crafting_tables(CraftingTables { tradeskill: t, ..CraftingTables::default() }),
    );
    let mut d = items();
    let core = |id, power_level, slot_flags| ItemDef { id, category: 143, power_level, slot_flags, ..ItemDef::default() };
    d.items.insert(OUTPUT, ItemDef { id: OUTPUT, required_item_level: 20, slot_flags: 2, ..ItemDef::default() });
    d.items.insert(BLUEPRINT, ItemDef { id: BLUEPRINT, ..ItemDef::default() });
    for c in [core(800, 10, 0), core(801, 30, 0), core(802, 10, 4), core(803, 15, 2), core(804, 15, 2)] {
        d.items.insert(c.id, c);
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::ItemLib).unwrap();
    add_item(&units, 1, 800, 1, 3);
    add_item(&units, 2, 801, 2, 1);
    add_item(&units, 3, 802, 10, 1);
    add_item(&units, 4, BLUEPRINT, 1, 1);
    satchel(&units, 5, 7);
    (units, rt)
}

#[test]
fn power_cores_fit_the_output_item_and_include_the_satchel() {
    let (_units, rt) = power_core_setup();
    let r = eval(
        &rt,
        "local t = CraftingLib.GetAvailablePowerCores(200) \
         return #t, t[1]:GetItemId(), t[1]:GetStackCount(), t[2]:GetItemId(), t[2]:GetStackCount()",
    );
    assert_eq!(r, "MultiValue([Integer(2), Integer(800), Integer(3), Integer(803), Integer(7)])");
    // Not a circuit board schematic, an unknown one, and no current craft.
    assert_eq!(
        eval(&rt, "return CraftingLib.GetAvailablePowerCores(100), CraftingLib.GetAvailablePowerCores(999), \
             CraftingLib.GetAvailablePowerCores()"),
        "MultiValue([Nil, Nil, Nil])"
    );
}

#[test]
fn a_schematic_argument_may_be_its_item() {
    let (units, rt) = power_core_setup();
    // The blueprint's item names its one-use schematic, the first keyed by it.
    let r = eval(&rt, "local i = Item.GetDataFromId(650) return #CraftingLib.GetAvailablePowerCores(i)");
    assert_eq!(r, "MultiValue([Integer(2)])");
    assert_eq!(eval(&rt, "return CraftingLib.GetSchematicInfo(Item.GetDataFromId(650)).nSchematicId"), "MultiValue([Integer(201)])");
    // An item that keys no schematic is schematic 0.
    assert_eq!(eval(&rt, "return CraftingLib.GetSchematicInfo(Item.GetDataFromId(800))"), "MultiValue([Nil])");
    assert!(rt.eval("t", "require('CraftingLib').GetSchematicInfo({})").is_err());
    drop(units);
}

/// A one-use schematic taught by item 700, and the Stew (503) at a higher power level than the Soup.
fn list_setup() -> (Rc<Units>, LuaRuntime) {
    let mut t = tables();
    let one_use = SchematicRow {
        tradeskill: COOKING,
        output: 502,
        tier: 1,
        flags: 4,
        materials: [700, 0, 0, 0, 0],
        costs: [1, 0, 0, 0, 0],
        ..SchematicRow::default()
    };
    t.index_schematics([(ONE_USE, one_use)]);
    let mut d = items();
    d.items.get_mut(&503).unwrap().power_level = 50;
    d.items.get_mut(&500).unwrap().category = 7;
    let tables = CraftingTables { tradeskill: t, ..Default::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::ItemLib).unwrap();
    (units, rt)
}

const ONE_USE: u32 = 104;

#[test]
fn the_schematic_list_is_the_professions_top_level_schematics_sorted() {
    let (units, rt) = list_setup();
    // No profession: an empty list.
    assert_eq!(eval(&rt, &format!("return #CraftingLib.GetSchematicList({COOKING})")), "MultiValue([Integer(0)])");
    load(&units, 300);
    // Known: Root and Tier2 (Hidden is a child). The higher power level first.
    let r = eval(
        &rt,
        &format!(
            "local l = CraftingLib.GetSchematicList({COOKING}) \
             return #l, l[1].nSchematicId, l[1].strName, l[1].eTier, l[1].bIsKnown, l[2].nSchematicId, \
             #l[2].tSubRecipes, l[2].tSubRecipes[1].nSchematicId, l[2].tSubRecipes[1].bIsKnown, l[2].bIsOneUse, l[2].bIsUniversal"
        ),
    );
    assert_eq!(
        r,
        format!(
            "MultiValue([Integer(2), Integer({TIER2}), String(\"Stew\"), Integer(2), Boolean(true), Integer({ROOT}), \
             Integer(1), Integer({HIDDEN}), Boolean(true), Boolean(false), Boolean(false)])"
        )
    );
    // The tier and category filters.
    let ids = |args: &str| {
        let list = format!("CraftingLib.GetSchematicList({args})");
        eval(&rt, &format!("local r = {{}} for _, e in ipairs({list}) do r[#r + 1] = e.nSchematicId end return table.concat(r, ',')"))
    };
    assert_eq!(ids(&format!("{COOKING}, nil, 1")), format!("MultiValue([String(\"{ROOT}\")])"));
    assert_eq!(ids(&format!("{COOKING}, 7")), format!("MultiValue([String(\"{ROOT}\")])"));
    // Holding the one-use schematic's item adds it.
    add_item(&units, 1, 700, 1, 1);
    assert_eq!(ids(&format!("{COOKING}")), format!("MultiValue([String(\"{TIER2},{ROOT},{ONE_USE}\")])"));
}

#[test]
fn the_whole_schematic_list_takes_every_top_level_schematic_and_sub_recipe() {
    let (units, rt) = list_setup();
    // Tier 1 only: Tier2 stays out of the known list, but the whole list has it.
    load(&units, 10);
    let r = eval(
        &rt,
        &format!(
            "local l = CraftingLib.GetSchematicList({COOKING}, nil, nil, true) \
             local root = l[2] \
             return #l, l[1].nSchematicId, root.nSchematicId, #root.tSubRecipes, root.tSubRecipes[2].nSchematicId, \
             root.tSubRecipes[2].strName, root.tSubRecipes[2].bIsKnown, l[3].nSchematicId, l[3].bIsKnown"
        ),
    );
    assert_eq!(
        r,
        format!(
            "MultiValue([Integer(3), Integer({TIER2}), Integer({ROOT}), Integer(2), Integer({OPEN}), \
             String(\"Cold Soup\"), Boolean(false), Integer({ONE_USE}), Boolean(false)])"
        )
    );
    assert_eq!(eval(&rt, &format!("return #CraftingLib.GetSchematicList({COOKING})")), "MultiValue([Integer(1)])");
}

#[test]
fn available_properties_group_the_crafting_properties_for_a_circuit_board() {
    use openstar_lua::runecrafting::RuneProperty;
    let mut t = tables();
    t.tradeskills.insert(CIRCUIT, TradeskillDef { flags: 4, ..TradeskillDef::default() });
    let board = SchematicRow { tradeskill: CIRCUIT, output: OUTPUT, tier: 1, ..SchematicRow::default() };
    t.index_schematics([(BOARD, board)]);
    let prop = |id, flags, group_mask, proficiency_flags, slot_flags| RuneProperty {
        id,
        flags,
        group_mask,
        proficiency_flags,
        slot_flags,
        ..RuneProperty::default()
    };
    let mut crafting = CraftingTables { tradeskill: t, ..CraftingTables::default() };
    crafting.runes.properties = vec![
        prop(29, 0x254, 2, 0, 0),
        // No 0x200 flag: in no group.
        prop(42, 0x54, 4, 0, 0),
        prop(32, 0x254, 1, 0, 0),
        prop(33, 0x254, 1, 0, 0),
        // A slot the output does not take, and a proficiency the profession lacks: in the groups, filtered out.
        prop(34, 0x254, 8, 0, 4),
        prop(37, 0x254, 0x10, 1, 0),
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(crafting));
    let mut d = items();
    d.items.insert(OUTPUT, ItemDef { id: OUTPUT, slot_flags: 2, ..ItemDef::default() });
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::ItemLib).unwrap();

    let groups = |e: &str| {
        let code = format!(
            "local r = {{}} for _, g in ipairs(CraftingLib.GetAvailableProperties({e})) do \
             r[#r + 1] = g.eCraftingGroup .. '=' .. table.concat(g.arProperties, ',') end return table.concat(r, ' ')"
        );
        eval(&rt, &code)
    };
    // Groups 1, 2, 8, 16 and Fusion (64, every bit); 4 and 32 have no property and are left out.
    assert_eq!(groups(&BOARD.to_string()), "MultiValue([String(\"1=32,33 2=29 8= 16= 64=29,32,33\")])");
    // A coordinate schematic, or none: nil.
    assert_eq!(eval(&rt, &format!("return CraftingLib.GetAvailableProperties({ROOT})")), "MultiValue([Nil])");
    assert_eq!(eval(&rt, "return CraftingLib.GetAvailableProperties(0)"), "MultiValue([Nil])");
}

#[test]
fn complete_craft_needs_a_craft_and_a_station() {
    let (units, rt) = setup();
    assert_eq!(eval(&rt, "return CraftingLib.CompleteCraft()"), "MultiValue([Boolean(false)])");
    assert!(units.apply(&AnyMessage::CraftingCurrentCraft(CraftingCurrentCraft {
        schematic_id: ROOT as u16,
        schematic_count: 1,
        ..CraftingCurrentCraft::default()
    })));
    // A craft runs, but no crafting station is in range.
    assert_eq!(eval(&rt, "return CraftingLib.CompleteCraft()"), "MultiValue([Boolean(false)])");
}

#[test]
fn the_preview_is_the_output_item_short_of_a_circuit_board() {
    let (_units, rt) = power_core_setup();
    assert_eq!(eval(&rt, &format!("return CraftingLib.GetPreviewInfo({ROOT}):GetName()")), "MultiValue([String(\"Soup\")])");
    // A circuit board's stat simulation is not built: nil, as when it fails.
    assert_eq!(eval(&rt, &format!("return CraftingLib.GetPreviewInfo({BOARD})")), "MultiValue([Nil])");
    assert_eq!(eval(&rt, "return CraftingLib.GetPreviewInfo(999)"), "MultiValue([Nil])");
}

#[test]
fn no_master_craftsman_station_and_a_silent_tutorial() {
    let (units, rt) = setup();
    load(&units, 0);
    let r = rt.eval("t", "local c = require('CraftingLib') c.ShowTradeskillTutorial() return c.IsAtMasterCraftsman()");
    assert_eq!(format!("{:?}", r.unwrap()), "MultiValue([Boolean(false)])");
}

mod additives_and_catalysts {
    use super::*;
    use openstar_lua::tradeskill::{AdditiveRow, CatalystRow};

    const COORD: u32 = 3;
    /// A tier 2 schematic of the coordinate tradeskill.
    const SCHEMATIC: u32 = 200;

    fn setup() -> (Rc<Units>, LuaRuntime) {
        let mut t = tables();
        t.tradeskills.insert(COORD, TradeskillDef { name: "Armor".into(), flags: 8, ..TradeskillDef::default() });
        t.index_schematics([(SCHEMATIC, SchematicRow { tradeskill: COORD, output: 500, tier: 2, ..SchematicRow::default() })]);
        let additive = |tradeskill, tier, y: f32, radius| AdditiveRow { tradeskill, tier, vector: (1.0, y), radius };
        t.additives = [
            (1, additive(COORD, 1, 1.0, 1.0)),
            (2, additive(COORD, 2, 2.0, 1.0)),
            (3, additive(COORD, 3, 1.0, 1.0)),
            (4, additive(COORD, 1, 1.0, 1.0)),
            (5, additive(COOKING, 1, 1.0, 1.0)),
            (6, additive(COOKING, 2, 1.0, 1.0)),
            (7, additive(COORD, 1, 3.0, 1.0)),
        ]
        .into();
        let catalyst = |tier| CatalystRow { tradeskill: COORD, tier, kinds: [0; 5] };
        t.catalysts = [(1, catalyst(2)), (2, catalyst(1))].into();
        let mut d = items();
        let mut add = |id: u32, additive, catalyst, power_level| {
            d.items.insert(
                id,
                ItemDef {
                    id,
                    tradeskill_additive: additive,
                    tradeskill_catalyst: catalyst,
                    power_level,
                    ..ItemDef::default()
                },
            );
        };
        add(800, 1, 0, 5);
        add(801, 2, 0, 5);
        add(802, 3, 0, 5);
        add(803, 4, 0, 9);
        add(805, 5, 0, 1);
        add(806, 6, 0, 1);
        // Same tier and power as 800, a larger vectorY: first of the two (the client's length, x_a² + y_b², only
        // weighs the second item's y).
        add(807, 7, 0, 5);
        add(900, 0, 1, 1);
        add(901, 0, 1, 1);
        add(902, 0, 2, 1);
        add(903, 0, 1, 1);
        let units = Rc::new(
            Units::new(Formulas::from_rows([]))
                .with_crafting_tables(CraftingTables { tradeskill: t, ..CraftingTables::default() }),
        );
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(d));
        rt.register(CraftingLib).unwrap();
        rt.register(openstar_lua::ItemLib).unwrap();
        (units, rt)
    }

    fn hold(units: &Units, guid: u64, item_id: u32, slot: u32, stack_count: u32) {
        let item = ItemRecord {
            item_guid: guid,
            item_id,
            location: ItemLocation { location: 1, slot },
            stack_count,
            ..ItemRecord::default()
        };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    }

    #[test]
    fn additives_by_tradeskill_and_tier_in_the_clients_order() {
        let (_units, rt) = setup();
        let ids = |args: &str| {
            eval(&rt, &format!("local s = '' for _, i in ipairs(CraftingLib.GetAvailableAdditives({args})) do
                s = s .. i:GetItemId() .. ',' end return s"))
        };
        // Tier at most 2; tier first, then power level, then vector length.
        assert_eq!(ids(&format!("{COORD}, {SCHEMATIC}")), r#"MultiValue([String("801,803,807,800,")])"#);
        // A hobby tradeskill (flags 1): tier 1 only.
        assert_eq!(ids(&format!("{COOKING}, {TIER2}")), r#"MultiValue([String("805,")])"#);
        // No static entry or no schematic row: empty.
        assert_eq!(ids(&format!("9, {SCHEMATIC}")), r#"MultiValue([String("")])"#);
        assert_eq!(ids(&format!("{COORD}, 999")), r#"MultiValue([String("")])"#);
    }

    #[test]
    fn catalysts_held_of_the_schematics_tier_without_the_crafts_used_ones() {
        let (units, rt) = setup();
        hold(&units, 1, 900, 0, 3);
        hold(&units, 2, 902, 1, 1);
        hold(&units, 3, 903, 2, 1);
        let list = || {
            eval(&rt, &format!("local s = '' for _, e in ipairs(CraftingLib.GetAvailableCatalysts({COORD}, {SCHEMATIC})) do
                s = s .. e.itemCatalyst:GetItemId() .. 'x' .. e.nCount .. ',' end return s"))
        };
        // 901 is not held, 902 is tier 1.
        assert_eq!(list(), r#"MultiValue([String("900x3,903x1,")])"#);
        let craft = |schematic: u32, additive_list_count| {
            AnyMessage::CraftingCurrentCraft(CraftingCurrentCraft {
                schematic_id: schematic as u16,
                schematic_count: 1,
                additive_list_count,
                additive_ids: [0, 903, 0, 0, 0],
                ..CraftingCurrentCraft::default()
            })
        };
        // The first two used ids of the current craft are left out.
        assert!(units.apply(&craft(SCHEMATIC, 2)));
        assert_eq!(list(), r#"MultiValue([String("900x3,")])"#);
        // Only the first one counted.
        assert!(units.apply(&craft(SCHEMATIC, 1)));
        assert_eq!(list(), r#"MultiValue([String("900x3,903x1,")])"#);
        // Another schematic's craft excludes nothing.
        assert!(units.apply(&craft(ROOT, 2)));
        assert_eq!(list(), r#"MultiValue([String("900x3,903x1,")])"#);
    }

    #[test]
    fn add_additive_stops_short_of_a_station() {
        let (units, rt) = setup();
        assert!(units.apply(&AnyMessage::CraftingCurrentCraft(CraftingCurrentCraft {
            schematic_id: SCHEMATIC as u16,
            schematic_count: 1,
            ..CraftingCurrentCraft::default()
        })));
        let r = eval(&rt, "return select('#', CraftingLib.AddAdditive(Item.GetDataFromId(801)))");
        assert_eq!(r, "MultiValue([Integer(0)])");
        run(&rt, "CraftingLib.AddAdditive() CraftingLib.AddAdditive(Item.GetDataFromId(900)) CraftingLib.AddAdditive(5)");
        assert!(units.drain_requests().is_empty());
    }
}

#[test]
fn the_supply_satchel_lists_materials_by_category() {
    use openstar_lua::openstar_wire::{
        RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, RewardProperties, RewardPropertyEntry,
    };
    use openstar_lua::LuaUnit;
    const PLAYER: u32 = 0x10;
    let mut t = tables();
    // Material 9 has category 0; 11's category has no name; 12's item has no record.
    t.materials = vec![(7, 601), (8, 602), (9, 603), (10, 604), (11, 605), (12, 999)];
    t.material_categories = [(7, 1), (8, 1), (9, 0), (10, 2), (11, 3), (12, 2)].into();
    t.material_category_names = [(1, "Metals".to_string()), (2, "Gems".to_string())].into();
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_crafting_tables(CraftingTables { tradeskill: t, ..CraftingTables::default() }),
    );
    let mut d = items();
    for id in 601..=605 {
        d.items.insert(id, ItemDef { id, name_text: id, ..ItemDef::default() });
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(CraftingLib).unwrap();
    let player = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(player)));
    let entry = RewardPropertyEntry { property_id: 25, object_id: 0, value_type: 1, value: 250, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] }));
    for (material, count) in [(7, 3), (9, 2), (10, 1), (11, 5), (12, 4)] {
        satchel(&units, material, count);
    }
    rt.lua().globals().set("U", LuaUnit(PLAYER)).unwrap();
    rt.lua().globals().set("Other", LuaUnit(0x99)).unwrap();
    let list = |call: &str| {
        let code = format!(
            "local out = {{}} for category, list in pairs({call}) do local s = category .. ':' \
             for _, e in ipairs(list) do s = s .. ' ' .. e.itemMaterial:GetItemId() .. '/' .. e.nCount .. '/' \
             .. e.nMaxStackCount .. '/' .. e.idLocation end out[#out + 1] = s end table.sort(out) \
             return table.concat(out, ' | ')"
        );
        format!("{:?}", rt.eval("t", &code).unwrap())
    };
    // Nothing is a player's until the player is known.
    assert_eq!(list("U:GetSupplySatchelItems(0)"), "MultiValue([String(\"\")])");
    units.set_player(Some(PLAYER));
    let held = "Gems: 603/2/250/132617 604/1/250/67082 | Metals: 601/3/250/198151";
    for call in ["U:GetSupplySatchelItems()", "U:GetSupplySatchelItems(nil)", "U:GetSupplySatchelItems(1)"] {
        assert_eq!(list(call), format!("MultiValue([String({held:?})])"));
    }
    assert_eq!(
        list("U:GetSupplySatchelItems(0)"),
        "MultiValue([String(\"Gems: 603/2/250/132617 604/1/250/67082 | Metals: 601/3/250/198151 602/0/250/1544\")])"
    );
    assert_eq!(list("U:GetSupplySatchelItems('3')"), "MultiValue([String(\"Metals: 601/3/250/198151\")])");
    assert_eq!(list("Other:GetSupplySatchelItems(0)"), "MultiValue([String(\"\")])");
}
