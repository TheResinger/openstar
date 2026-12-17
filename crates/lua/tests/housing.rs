//! `HousingLib`'s edit and control modes, dyes, decor lists and plug items with no housing plot (`housing.rs`).

use std::rc::Rc;

use openstar_lua::{HousingLib, LuaRuntime, Units};
use openstar_rules::formula::Formulas;

#[test]
fn edit_mode_fires_only_on_change() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let r = rt
        .eval(
            "t",
            "local H = require('HousingLib')
             H.SetEditMode(false)
             H.SetEditMode(true)
             H.SetEditMode(1)
             H.SetEditMode(nil)
             return H.GetControlMode() == H.DecorControlMode.Local and next(H.GetDecorColorOptions()) == nil",
        )
        .unwrap();
    assert_eq!(format!("{:?}", r[0]), "Boolean(true)");
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(
        events,
        [
            ("HousingEditModeChanged", "[Bool(true)]".to_string()),
            ("HousingEditModeChanged", "[Bool(false)]".to_string()),
        ]
    );
}

#[test]
fn housing_identifiers_set_the_owned_residence() {
    use openstar_lua::openstar_wire::{AnyMessage, HousingIdentifiers};
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let owner = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return require('HousingLib').IsResidenceOwner()").unwrap()[0]);
    assert_eq!(owner(&rt), "Boolean(false)");
    let ids = |id, flags| AnyMessage::HousingIdentifiers(HousingIdentifiers { owned_residence_id: id, unknown_8: 0, flags });
    units.apply(&ids(42, 0));
    assert_eq!(owner(&rt), "Boolean(true)");
    // HousingPrivacyUpdated only when bit 0x1 changes.
    units.apply(&ids(42, 0x1));
    units.apply(&ids(0, 0x3));
    assert_eq!(owner(&rt), "Boolean(false)");
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(
        events,
        ["HousingBasicsUpdated", "HousingBasicsUpdated", "HousingPrivacyUpdated", "HousingBasicsUpdated"]
    );
}

#[test]
fn get_residence_returns_nothing_without_a_plot() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let r = rt.eval("t", "return select('#', require('HousingLib').GetResidence())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    let r = rt.eval("t", "return select('#', require('HousingLib').GetPlot(1))").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    // RequestVendorList sends nothing with no residence.
    let r = rt.eval("t", "return select('#', require('HousingLib').RequestVendorList())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    assert!(units.drain_requests().is_empty());
    let r = rt.eval("t", "return require('HousingLib').IsOnMyResidence()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false)])");
    // SetControlMode changes nothing with no plot.
    let r = rt.eval("t", "local H = require('HousingLib'); H.SetControlMode(2); H.SetControlMode('x'); return H.GetControlMode()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(1)])");
    let r = rt.eval("t", "return require('HousingLib').IsOnMyCommunity()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false)])");
}

#[test]
fn refresh_ui_closes_the_housing_panels_without_a_plot() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(1, openstar_lua::UnitState { kind: 20, ..Default::default() });
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    // No controlled unit: nothing.
    let r = rt.eval("t", "return select('#', require('HousingLib').RefreshUI())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    assert!(units.drain_ui_events().is_empty());
    units.set_player(Some(1));
    rt.eval("t", "require('HousingLib').RefreshUI()").unwrap();
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(events, ["HousingPanelControlClose", "WarPartyBattleClose"]);
}

#[test]
fn is_housing_world_by_world_type() {
    use openstar_lua::map_zone::MapZones;
    use openstar_lua::{GameInfo, GameLib};
    let types = std::collections::HashMap::from([(10, 5), (11, 3), (12, 7), (13, 2), (14, 8)]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_map_zones(MapZones::new(vec![], Default::default(), types)));
    let info = Rc::new(GameInfo::default());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.register(HousingLib).unwrap();
    for (world, expect) in [(10, true), (11, false), (12, true), (13, true), (14, false), (99, false)] {
        info.world_id.set(world);
        let r = rt.eval("t", "return require('HousingLib').IsHousingWorld()").unwrap();
        assert_eq!(format!("{r:?}"), format!("MultiValue([Boolean({expect})])"), "world {world}");
    }
}

#[test]
fn community_natives_follow_the_guild_list() {
    use openstar_lua::openstar_rules::FormulaRow;
    use openstar_lua::openstar_wire::{AnyMessage, GuildInfo, GuildSnapshot};
    let formulas = Formulas::from_rows([(0x95b, FormulaRow { ints: [50000, 600, 0, 0, 0], ..Default::default() })]);
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let code = "local H = require('HousingLib')
        local c = H.GetCommunityRenameCosts()
        local s = tostring(H.HasCommunity()) .. ',' .. tostring(H.GetCommunityPrivacyLevel())
        if c then
            s = s .. ',' .. c.monCreditCost:GetAmount() .. '/' .. c.monCreditCost:GetMoneyType()
                .. ',' .. c.monServiceTokenCost:GetAmount() .. '/' .. c.monServiceTokenCost:GetAccountCurrencyType()
        end
        return s";
    let eval = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", code).unwrap()[0]);
    // No community: `Public` (0).
    assert_eq!(eval(&rt), r#"String("false,0")"#);
    let guild = |id, kind, flags| GuildInfo { guild_id: id, guild_type: kind, flags, ..Default::default() };
    let snap = |guilds| AnyMessage::GuildSnapshot(GuildSnapshot { nameplate_index: u32::MAX, guilds, ..Default::default() });
    units.apply(&snap(vec![guild(1, 1, 0x10)]));
    assert_eq!(eval(&rt), r#"String("false,0")"#);
    units.apply(&snap(vec![guild(1, 1, 0), guild(4, 7, 0)]));
    assert_eq!(eval(&rt), r#"String("true,0,50000/1,600/9")"#);
    units.apply(&snap(vec![guild(4, 7, 0x10)]));
    assert_eq!(eval(&rt), r#"String("true,3,50000/1,600/9")"#);
}

#[test]
fn visit_requests_need_a_name() {
    use openstar_lua::ClientRequest;
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    rt.eval(
        "t",
        "local H = require('HousingLib')
         H.RequestVisitPlayer('')
         H.RequestVisitCommunityByName(nil)
         H.RequestVisitPlayer('Somebody')
         H.RequestVisitCommunityByName('Hilltop')",
    )
    .unwrap();
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(
        events,
        [
            ("HousingResult", r#"[Str(""), Int(3)]"#.to_string()),
            ("HousingResult", r#"[Str(""), Int(62)]"#.to_string()),
        ]
    );
    let visits: Vec<_> = units
        .drain_requests()
        .into_iter()
        .filter_map(|r| match r {
            ClientRequest::VisitHousingResidence(m) => Some((m.character_name.to_string_lossy(), m.community_name.to_string_lossy())),
            _ => None,
        })
        .collect();
    assert_eq!(visits, [("Somebody".to_string(), String::new()), (String::new(), "Hilltop".to_string())]);
}

mod decor {
    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::housing::{
        ColorShiftRow, ContributionInfoRow, DecorInfoRow, HousingTables, PlugItemRow, WarplotPlugInfoRow,
    };
    use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
    use openstar_lua::openstar_wire::{
        AnyMessage, CharacterInitialize, HousingPlugCatalog, HousingPlugCatalogEntry, ItemAdd, ItemLocation, ItemRecord,
    };
    use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
    use openstar_lua::{ClientRequest, HousingLib, Item2Row, ItemData, LuaRuntime, UnitState, Units};

    const PLAYER: u32 = 1;
    /// Passes at level 10 or more.
    const LEVEL_10: u32 = 500;
    /// Passes at level 50 or more.
    const LEVEL_50: u32 = 501;

    fn level_at_least(value: u32) -> PrerequisiteRow {
        let e = PrerequisiteEntry { kind: 1, comparison: 4, object: 0, value };
        PrerequisiteRow { flags: 0, entries: [e, PrerequisiteEntry::default(), PrerequisiteEntry::default()] }
    }

    fn decor(id: u32, hook_type: u32, name: &str, flags: u32) -> DecorInfoRow {
        DecorInfoRow { id, hook_type, name: name.into(), flags, ..Default::default() }
    }

    fn tables() -> HousingTables {
        let swatch = ColorShiftRow { name: "Rust".into(), preview_swatch: "Swatch3".into() };
        let color_shifts = HashMap::from([(3, swatch)]);
        let decor = vec![
            DecorInfoRow {
                id: 10,
                decor_type: 4,
                hook_type: 63,
                name: "Red Roof".into(),
                flags: 0x40,
                hook_asset_id: 77,
                cost: 1200,
                currency_type: 1,
                prerequisite_unlock: 0,
                interior_buff: 900,
            },
            decor(11, 63, "Hidden Roof", 1),
            decor(12, 63, "Warplot Roof", 8),
            decor(13, 22, "Red Door", 0),
            DecorInfoRow { prerequisite_unlock: LEVEL_50, ..decor(14, 63, "Locked Roof", 0) },
            DecorInfoRow { prerequisite_unlock: LEVEL_10, interior_buff: 901, ..decor(15, 63, "Blue Roof", 0) },
            decor(16, 12, "Red Chair", 0),
            decor(17, 54, "Lamp", 0),
        ];
        let plug = PlugItemRow {
            plot_type: 2,
            name: "Garden".into(),
            tooltip: "Grows things".into(),
            flags: 0x4 | 0x10 | 0x2,
            screenshots: ["Shot0".into(), String::new(), "Shot2".into(), String::new(), String::new()],
            upkeep_type: 5,
            contributions: [40, 41, 42, 99, 43],
            upkeep_contributions: [44, 0, 0, 0, 0],
            prerequisites: [LEVEL_10, 0, LEVEL_50],
            prerequisite_tooltips: ["Be level 10".into(), String::new(), "Be level 50".into()],
            ..Default::default()
        };
        let contributions = HashMap::from([
            // Credits: 1000 / 4 with upkeep type 5.
            (40, ContributionInfoRow { kind: 1, point_requirement: 1000, item: 0, point_value: 4 }),
            // An item the player holds 3 of; needs 6 / 2 = 3.
            (41, ContributionInfoRow { kind: 2, point_requirement: 6, item: 700, point_value: 2 }),
            // An item that does not exist: left out.
            (42, ContributionInfoRow { kind: 2, point_requirement: 1, item: 999, point_value: 0 }),
            // Currency type 2; no point value, so the cost is unchanged.
            (43, ContributionInfoRow { kind: 3, point_requirement: 50, item: 0, point_value: 0 }),
            (44, ContributionInfoRow { kind: 1, point_requirement: 7, item: 0, point_value: 0 }),
        ]);
        let warplot_plugs = vec![
            WarplotPlugInfoRow { plug_item: 8, maintenance_cost: 1, ..Default::default() },
            WarplotPlugInfoRow { plug_item: 30, maintenance_cost: 250, upgrade_costs: [1, 2, 3], abilities: [4, 5, 6] },
            WarplotPlugInfoRow { plug_item: 30, maintenance_cost: 999, ..Default::default() },
        ];
        let plug_items = HashMap::from([
            (30, plug),
            (31, PlugItemRow { name: "Bare".into(), ..Default::default() }),
            (33, PlugItemRow { name: "Locked".into(), prerequisite_unlock: LEVEL_50, ..Default::default() }),
        ]);
        HousingTables { color_shifts, decor, plug_items, contributions, warplot_plugs, ..Default::default() }
    }

    fn runtime(units: &Rc<Units>) -> LuaRuntime {
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(units));
        let rows = [
            Item2Row { id: 700, ..Default::default() },
            Item2Row { id: 701, housing_decor: 16, ..Default::default() },
            Item2Row { id: 702, housing_decor: 99, ..Default::default() },
        ];
        let data = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        rt.attach_items(Rc::new(data));
        rt.register(HousingLib).unwrap();
        rt.register(openstar_lua::ItemLib).unwrap();
        rt
    }

    fn units(formulas: Formulas) -> Rc<Units> {
        let spells = SpellCasts::from_spells([(900, SpellCast::default())]);
        let prereqs = HashMap::from([(LEVEL_10, level_at_least(10)), (LEVEL_50, level_at_least(50))]);
        Rc::new(
            Units::new(formulas).with_spells(spells).with_prerequisites(prereqs).with_housing_tables(tables()),
        )
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        format!("{:?}", rt.eval("t", code).unwrap())
    }

    #[test]
    fn decor_color_info_and_price() {
        let row = FormulaRow { ints: [25000, 15, 0, 0, 0], ..Default::default() };
        let rt = runtime(&units(Formulas::from_rows([(0x941, row)])));
        let info = "local i = require('HousingLib').GetDecorColorInfo(3)
            return i.id, i.strName, i.strPreviewSwatch, select('#', require('HousingLib').GetDecorColorInfo(4))";
        assert_eq!(eval(&rt, info), r#"MultiValue([Integer(3), String("Rust"), String("Swatch3"), Integer(0)])"#);
        let price = "local H = require('HousingLib')
            local function f(p) return p.monPrice1:GetAmount() .. '/' .. p.monPrice1:GetMoneyType() .. '/'
                .. p.monPrice1:GetAccountCurrencyType() .. '/' .. tostring(p.monPrice2) end
            return f(H.GetDecorColorPrice(3)), f(H.GetDecorColorPrice(3, false)), f(H.GetDecorColorPrice(3, true)),
                f(H.GetDecorColorPrice(3, 0))";
        assert_eq!(
            eval(&rt, price),
            r#"MultiValue([String("25000/1/0/nil"), String("25000/1/0/nil"), String("15/15/9/nil"), String("15/15/9/nil")])"#
        );
        // No formula row: 10000 credits or 1 Service Token.
        let rt = runtime(&units(Formulas::from_rows([])));
        let price = "local H = require('HousingLib')
            return H.GetDecorColorPrice(3).monPrice1:GetAmount(), H.GetDecorColorPrice(3, 1).monPrice1:GetAmount()";
        assert_eq!(eval(&rt, price), "MultiValue([Integer(10000), Integer(1)])");
        let err = rt.eval("t", "return require('HousingLib').GetDecorColorPrice(4)").unwrap_err().to_string();
        assert!(err.contains("bad argument #1 to 'GetDecorColorPrice' (Not a valid color shift)"), "{err}");
    }

    #[test]
    fn remodel_lists_without_a_residence() {
        let rt = runtime(&units(Formulas::from_rows([])));
        for name in [
            "GetRemodelWallpaperInteriorList(1)",
            "GetRemodelWallpaperExteriorList()",
            "GetRemodelSkyExteriorList()",
            "GetRemodelMusicExteriorList('x')",
            "GetRemodelGroundList()",
        ] {
            let n = eval(&rt, &format!("return select('#', require('HousingLib').{name})"));
            assert_eq!(n, "MultiValue([Integer(0)])", "{name}");
        }
        assert_eq!(eval(&rt, "return require('HousingLib').GetWarplotMaintenanceCost()"), "MultiValue([Integer(0)])");
    }

    #[test]
    fn decor_lists_filter_by_hook_type_flags_name_and_prerequisite() {
        let units = units(Formulas::from_rows([]));
        let rt = runtime(&units);
        let ids = |list: &str| {
            let code = "local s = '' for _, e in ipairs(require('HousingLib').LIST) do s = s .. e.nId .. ',' end return s";
            eval(&rt, &code.replace("LIST", list))
        };
        // No player: the rows with an unlock prerequisite are skipped; flags 1 and 8 and other hook types too.
        for list in ["GetRemodelRoofList()", "GetRemodelEntryList('')", "GetRemodelDoorList(nil)"] {
            assert_eq!(ids(list), r#"MultiValue([String("10,")])"#, "{list}");
        }
        units.insert(PLAYER, UnitState { kind: 20, level: 12, ..Default::default() });
        units.set_player(Some(PLAYER));
        assert_eq!(ids("GetRemodelRoofList()"), r#"MultiValue([String("10,15,")])"#);
        // The name filter is a case-sensitive substring.
        assert_eq!(ids("GetRemodelDoorList('Blue')"), r#"MultiValue([String("15,")])"#);
        assert_eq!(ids("GetRemodelDoorList('roof')"), r#"MultiValue([String("")])"#);
        assert_eq!(ids("GetRemodelEntryList('Door')"), r#"MultiValue([String("")])"#);
        let entry = "local e = require('HousingLib').GetRemodelRoofList('Red')[1]
            return e.nId, e.nCost, e.eCurrencyType, e.eGroupCurrencyType, e.nHookAssetId, e.nFlags, e.strName,
                e.eHookType, e.eDecorType, e.splBuff:GetId()";
        assert_eq!(
            eval(&rt, entry),
            r#"MultiValue([Integer(10), Integer(1200), Integer(1), Integer(0), Integer(77), Integer(64), String("Red Roof"), Integer(5), Integer(4), Integer(900)])"#
        );
        // A spell that does not exist leaves `splBuff` out.
        let buff = eval(&rt, "return require('HousingLib').GetRemodelRoofList('Blue')[1].splBuff");
        assert_eq!(buff, "MultiValue([Nil])");
    }

    #[test]
    fn decor_hook_types() {
        use openstar_lua::housing::decor_hook_type;
        let got: Vec<u32> = [2, 3, 4, 9, 13, 14, 22, 53, 54, 62, 63, 0].into_iter().map(decor_hook_type).collect();
        assert_eq!(got, [2, 7, 1, 1, 1, 3, 9, 6, 10, 2, 5, 5]);
    }

    #[test]
    fn plug_item_fields() {
        let units = units(Formulas::from_rows([]));
        let rt = runtime(&units);
        assert_eq!(eval(&rt, "return select('#', require('HousingLib').GetPlugItem(32))"), "MultiValue([Integer(0)])");
        let top = "local p = require('HousingLib').GetPlugItem(30)
            local f = p.tFlags
            return p.nId, p.nCost, p.eType, p.strName, p.strTooltip, p.kUpsellLink, f.bIsUnique, f.bIsUniqueHarvest,
                f.bIsUniqueGarden, f.bIsRotatable, #p.tScreenshots, p.tScreenshots[1].strSprite,
                p.tScreenshots[2].strSprite, p.bAreRepairRequirementsMet";
        assert_eq!(
            eval(&rt, top),
            r#"MultiValue([Integer(30), Integer(0), Integer(2), String("Garden"), String("Grows things"), Integer(0), Boolean(true), Boolean(false), Boolean(false), Boolean(true), Integer(2), String("Shot0"), String("Shot2"), Boolean(true)])"#
        );
        let warplot = "local w = require('HousingLib').GetPlugItem(30).tWarplotPlugInfo
            return w.nMaintenanceCost, table.concat(w.tUpgradeCost, ','), table.concat(w.tSpell4IdAbility, ','),
                require('HousingLib').GetPlugItem(31).tWarplotPlugInfo";
        assert_eq!(eval(&rt, warplot), r#"MultiValue([Integer(250), String("1,2,3"), String("4,5,6"), Nil])"#);

        let costs = "local p = require('HousingLib').GetPlugItem(30)
            local s = ''
            for _, c in ipairs(p.tCostRequirements) do
                s = s .. c.eType .. ':' .. c.strName .. ':' .. c.nRequiredCost
                if c.itemCostReq then s = s .. ':' .. c.itemCostReq:GetItemId() .. 'x' .. c.nAvailableCount end
                s = s .. ';'
            end
            s = s .. '|'
            for _, c in ipairs(p.tRepairRequirements) do
                s = s .. c.eType .. ':' .. c.nRequiredCost
                if c.itemRepairReq then s = s .. ':' .. c.itemRepairReq:GetItemId() .. 'x' .. c.nAvailableCount end
                s = s .. ';'
            end
            s = s .. '|'
            for _, r in ipairs(p.tPrerequisites) do
                s = s .. tostring(r.bPrerequisiteMet) .. ':' .. r.strTooltip .. ';'
            end
            return s, p.bAreCostRequirementsMet";
        // No player, no credits, no items: nothing is met.
        assert_eq!(
            eval(&rt, costs),
            r#"MultiValue([String("1:Garden:250;2:Garden:3:700x0;3:Garden:50;|1:1000;2:6:700x0;3:50;|false:Be level 10;false:Be level 50;"), Boolean(false)])"#
        );
        // A level 12 player with 3 of the item, 250 credits and 50 of currency 2 meets all but the level 50
        // prerequisite.
        units.insert(PLAYER, UnitState { kind: 20, level: 12, ..Default::default() });
        units.set_player(Some(PLAYER));
        let set_totals = |currency_totals| {
            units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { currency_totals, ..Default::default() }));
        };
        let met = || eval(&rt, "return require('HousingLib').GetPlugItem(30).bAreCostRequirementsMet");
        let mut totals = [0u64; 15];
        totals[0] = 250;
        totals[1] = 50;
        set_totals(totals);
        let item = ItemRecord {
            item_guid: 5,
            item_id: 700,
            location: ItemLocation { location: 1, slot: 0 },
            stack_count: 3,
            ..ItemRecord::default()
        };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
        assert_eq!(
            eval(&rt, costs),
            r#"MultiValue([String("1:Garden:250;2:Garden:3:700x3;3:Garden:50;|1:1000;2:6:700x3;3:50;|true:Be level 10;false:Be level 50;"), Boolean(false)])"#
        );
        units.insert(PLAYER, UnitState { kind: 20, level: 50, ..Default::default() });
        assert_eq!(met(), "MultiValue([Boolean(true)])");
        // One credit short.
        totals[0] = 249;
        set_totals(totals);
        assert_eq!(met(), "MultiValue([Boolean(false)])");
    }

    #[test]
    fn decor_catalog_and_type_lists() {
        let units = units(Formulas::from_rows([]));
        let rt = runtime(&units);
        units.insert(PLAYER, UnitState { kind: 20, level: 12, ..Default::default() });
        units.set_player(Some(PLAYER));
        let ids = |filter: &str| {
            let code = "local s = '' for _, e in ipairs(require('HousingLib').GetDecorCatalogList(F)) do
                s = s .. e.nId .. ',' end return s";
            eval(&rt, &code.replace('F', filter))
        };
        // Hook type 0xc, then 0x36, then 0x16.
        assert_eq!(ids("nil"), r#"MultiValue([String("16,17,13,")])"#);
        assert_eq!(ids("'Red'"), r#"MultiValue([String("16,13,")])"#);
        // No residence: no value at all.
        assert_eq!(eval(&rt, "return select('#', require('HousingLib').GetDecorTypeList())"), "MultiValue([Integer(0)])");
    }

    #[test]
    fn vendor_list_comes_from_the_plug_catalog() {
        let units = units(Formulas::from_rows([]));
        let rt = runtime(&units);
        let ids = || {
            let code = "local s = '' for _, p in ipairs(require('HousingLib').GetVendorList()) do
                s = s .. p.nId .. ':' .. p.kUpsellLink .. ',' end return s";
            eval(&rt, code)
        };
        assert_eq!(ids(), r#"MultiValue([String("")])"#);
        let catalog = |ids: &[u32], selector| {
            let entries = ids.iter().map(|&plug_item_id| HousingPlugCatalogEntry { plug_item_id, ..Default::default() });
            AnyMessage::HousingPlugCatalog(HousingPlugCatalog { entries: entries.collect(), selector })
        };
        assert!(units.apply(&catalog(&[30, 31, 33, 99], 0)));
        let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
        assert_eq!(events, ["HousingVendorListRecieved"]);
        // 30 is hidden (flag 2), 33 needs level 50 and has no store offer, 99 has no row.
        assert_eq!(ids(), r#"MultiValue([String("31:0,")])"#);
        units.insert(PLAYER, UnitState { kind: 20, level: 50, ..Default::default() });
        units.set_player(Some(PLAYER));
        assert_eq!(ids(), r#"MultiValue([String("31:0,33:0,")])"#);
        // Only selector 0 is handled.
        assert!(units.apply(&catalog(&[], 1)));
        assert!(units.drain_ui_events().is_empty());
        assert_eq!(ids(), r#"MultiValue([String("31:0,33:0,")])"#);
        assert!(units.apply(&catalog(&[], 0)));
        assert_eq!(ids(), r#"MultiValue([String("")])"#);
    }

    #[test]
    fn crate_natives_without_a_residence() {
        let units = units(Formulas::from_rows([]));
        let rt = runtime(&units);
        let add = |guid, item_id, slot| {
            let item = ItemRecord {
                item_guid: guid,
                item_id,
                location: ItemLocation { location: 1, slot },
                stack_count: 1,
                ..ItemRecord::default()
            };
            assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
        };
        add(5, 701, 3);
        add(6, 702, 4);
        add(7, 700, 5);
        // Location 1 slot 3 holds a decor item: 0x04E7 with its guid. Slot 4's decor id has no row, slot 5's item
        // places none, slot 9 is empty and 0 does nothing.
        rt.eval("t", "local H = require('HousingLib')
            H.AddItemToCrate(0x103) H.AddItemToCrate(0x104) H.AddItemToCrate(0x105) H.AddItemToCrate(0x109)
            H.AddItemToCrate(0) H.AddItemToCrate('x')").unwrap();
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::DepositDecorItem(m) => m.item_location,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(sent, [5]);
        let r = eval(&rt, "local H = require('HousingLib')
            H.ShowMoveControls(true) H.ShowRotateControls(false) H.CrateAllDecor() H.PurchaseDecorIntoCrate(16, 1)
            return H.CanCrateAllDecor()");
        assert_eq!(r, "MultiValue([Boolean(false)])");
        assert!(units.drain_requests().is_empty());
    }
}

mod neighbors {
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{
        AnyMessage, CharacterIdentity, GuildInfo, GuildSnapshot, HousingNeighborEntry, HousingNeighborRecords,
        HousingNeighborUpdate,
    };
    use openstar_lua::{ClientRequest, GameInfo, GameLib, HousingLib, LuaRuntime, UnitState, Units};

    const PLAYER: u32 = 1;
    const REALM: u16 = 7;
    const ME: u64 = 900;

    fn entry(record: u64, character: u64, permission: u32) -> HousingNeighborEntry {
        HousingNeighborEntry {
            id_0: record,
            unknown_8: 0,
            character: CharacterIdentity { realm_id: REALM, character_id: character },
            permission,
        }
    }

    fn records(entries: Vec<HousingNeighborEntry>) -> AnyMessage {
        AnyMessage::HousingNeighborRecords(HousingNeighborRecords { entries })
    }

    fn update(entry: HousingNeighborEntry, op: u8) -> AnyMessage {
        AnyMessage::HousingNeighborUpdate(HousingNeighborUpdate { entry, op })
    }

    fn setup() -> (Rc<Units>, Rc<GameInfo>, LuaRuntime) {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        let info = Rc::new(GameInfo::default());
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(GameLib::new(Rc::clone(&info))).unwrap();
        rt.register(HousingLib).unwrap();
        (units, info, rt)
    }

    fn with_player(units: &Units) {
        units.insert(PLAYER, UnitState { kind: 20, character: Some((REALM, ME)), ..Default::default() });
        units.set_player(Some(PLAYER));
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        format!("{:?}", rt.eval("t", code).unwrap())
    }

    fn events(units: &Units) -> Vec<(&'static str, String)> {
        units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect()
    }

    /// `nId:ePermissionNeighbor` for each listed neighbor.
    const LIST: &str = "local s = '' for _, n in ipairs(require('HousingLib').GetNeighborList()) do
            s = s .. n.nId .. ':' .. n.ePermissionNeighbor .. ',' end return s";

    #[test]
    fn records_skip_the_player_and_duplicates_and_list_newest_first() {
        let (units, _, rt) = setup();
        with_player(&units);
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("")])"#);
        units.apply(&records(vec![entry(10, 100, 0), entry(11, ME, 0), entry(12, 101, 1), entry(13, 100, 2)]));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("2:1,1:0,")])"#);
        // The fields the constructor sets; the character details are not built.
        let fields = "local n = require('HousingLib').GetNeighborList()[2]
            return n.nId, n.nClassId, n.nPathId, n.fLastOnline, n.strWorldZone, n.strCharacterName, n.strRealmName,
                n.nLevel, n.nFactionId, n.ePermissionNeighbor";
        assert_eq!(
            eval(&rt, fields),
            "MultiValue([Integer(1), Nil, Nil, Integer(0), Nil, Nil, Nil, Integer(0), Integer(0), Integer(0)])"
        );
        // A new list replaces the old one; the local ids keep counting; an empty list still fires.
        units.apply(&records(vec![entry(20, 102, 0)]));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("3:0,")])"#);
        units.apply(&records(vec![]));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("")])"#);
        let names: Vec<_> = events(&units).into_iter().map(|e| e.0).collect();
        assert_eq!(names, ["HousingNeighborsLoaded"; 3]);
    }

    #[test]
    fn updates_add_change_remove_and_refresh() {
        let (units, _, rt) = setup();
        units.apply(&records(vec![entry(10, 100, 0)]));
        units.drain_ui_events();
        // Op 0 adds a new pair, not one already listed.
        units.apply(&update(entry(11, 101, 0), 0));
        units.apply(&update(entry(12, 100, 2), 0));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("2:0,1:0,")])"#);
        // Op 1 sets the permission.
        units.apply(&update(entry(10, 100, 1), 1));
        units.apply(&update(entry(10, 555, 1), 1));
        // Op 3 refreshes without a change.
        units.apply(&update(entry(10, 101, 2), 3));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("2:0,1:1,")])"#);
        // Op 2 removes; ops 4..7 are ignored.
        units.apply(&update(entry(10, 100, 0), 2));
        units.apply(&update(entry(10, 101, 0), 5));
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("2:0,")])"#);
        assert_eq!(
            events(&units),
            [
                ("HousingNeighborUpdate", "[Int(2)]".to_string()),
                ("HousingNeighborUpdate", "[Int(1)]".to_string()),
                ("HousingNeighborUpdate", "[Int(2)]".to_string()),
                ("HousingNeighborsLoaded", "[]".to_string()),
            ]
        );
    }

    #[test]
    fn neighbor_requests() {
        let (units, _, rt) = setup();
        units.apply(&records(vec![entry(10, 100, 0)]));
        units.drain_ui_events();
        rt.eval(
            "t",
            "local H = require('HousingLib')
             H.NeighborInviteByName('Friend')
             H.NeighborInviteByName(nil)
             H.NeighborInviteByName(12)
             H.NeighborSetPermission(1, 1)
             H.NeighborSetPermission('1', 3)
             H.NeighborSetPermission(1, -1)
             H.NeighborSetPermission(2, 1)",
        )
        .unwrap();
        // Not found: HousingResult("", 3).
        assert_eq!(events(&units), [("HousingResult", r#"[Str(""), Int(3)]"#.to_string())]);
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .filter_map(|r| match r {
                ClientRequest::InviteHousingNeighbor(m) => {
                    Some(format!("invite {} {}", m.character.character_id, m.name.to_string_lossy()))
                }
                ClientRequest::SetNeighborPermission(m) => Some(format!(
                    "permission {}/{} {} '{}'",
                    m.character.realm_id,
                    m.character.character_id,
                    m.permission,
                    m.name.to_string_lossy()
                )),
                _ => None,
            })
            .collect();
        assert_eq!(sent, ["invite 0 Friend", "invite 0 ", "invite 0 12", "permission 7/100 1 ''"]);
        // The local permission waits for the server.
        assert_eq!(eval(&rt, LIST), r#"MultiValue([String("1:0,")])"#);
        let err = rt.eval("t", "require('HousingLib').NeighborSetPermission({}, 1)").unwrap_err().to_string();
        assert!(err.contains("bad argument #1 to 'NeighborSetPermission'"), "{err}");
    }

    #[test]
    fn random_lists_are_rate_limited_and_need_a_player() {
        let (units, _, rt) = setup();
        let count = |units: &Units| {
            let mut n = (0, 0);
            for r in units.drain_requests() {
                match r {
                    ClientRequest::RequestRandomResidenceList(_) => n.0 += 1,
                    ClientRequest::RequestRandomCommunityList(_) => n.1 += 1,
                    _ => {}
                }
            }
            n
        };
        let both = "local H = require('HousingLib') H.RequestRandomResidenceList() H.RequestRandomCommunityList()";
        // No player: nothing, but the call still starts the window.
        units.set_clock(5000);
        rt.eval("t", both).unwrap();
        assert_eq!(count(&units), (0, 0));
        with_player(&units);
        units.set_clock(5999);
        rt.eval("t", both).unwrap();
        assert_eq!(count(&units), (0, 0));
        units.set_clock(6000);
        rt.eval("t", both).unwrap();
        rt.eval("t", both).unwrap();
        assert_eq!(count(&units), (1, 1));
        // Each native has its own limiter.
        units.set_clock(7000);
        rt.eval("t", "require('HousingLib').RequestRandomCommunityList()").unwrap();
        rt.eval("t", both).unwrap();
        assert_eq!(count(&units), (1, 1));
        // A player unit of another kind sends nothing.
        units.insert(PLAYER, UnitState { kind: 21, ..Default::default() });
        units.set_clock(9000);
        rt.eval("t", both).unwrap();
        assert_eq!(count(&units), (0, 0));
    }

    #[test]
    fn community_requests_need_a_community() {
        let (units, info, rt) = setup();
        info.realm_id.set(REALM);
        let calls = "local H = require('HousingLib')
            H.ReserveCommunityPlot(2) H.ReserveCommunityPlot('4') H.ReserveCommunityPlot('x')
            H.SetCommunityPrivacyLevel(0) H.SetCommunityPrivacyLevel(1) H.SetCommunityPrivacyLevel('3')
            return H.GetCommunityPrivacyLevel(), H.IsMyResidenceOnCommunity()";
        assert_eq!(eval(&rt, calls), "MultiValue([Integer(0), Boolean(false)])");
        assert!(units.drain_requests().is_empty());
        let guild = |id, kind, flags| GuildInfo { guild_id: id, guild_type: kind, flags, ..Default::default() };
        let snap = AnyMessage::GuildSnapshot(GuildSnapshot {
            nameplate_index: u32::MAX,
            guilds: vec![guild(3, 1, 0), guild(44, 7, 0x10)],
            ..Default::default()
        });
        units.apply(&snap);
        assert_eq!(eval(&rt, calls), "MultiValue([Integer(3), Boolean(false)])");
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .filter_map(|r| match r {
                ClientRequest::GuildOperation(m) => Some(format!(
                    "op {:#x} {}/{} {} {} '{}'",
                    m.op,
                    m.guild.realm_id,
                    m.guild.guild_id,
                    m.arg_u32,
                    m.arg_u64,
                    m.arg_str.to_string_lossy()
                )),
                ClientRequest::SetCommunityPrivacy(m) => {
                    Some(format!("privacy {}/{} {}", m.community.realm_id, m.community.id, m.private))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            sent,
            [
                "op 0x29 7/44 0 2 ''",
                "op 0x29 7/44 0 4 ''",
                "op 0x29 7/44 0 0 ''",
                "privacy 7/44 false",
                "privacy 7/44 true",
            ]
        );
    }

    #[test]
    fn community_permissions_reservation_and_visits() {
        use openstar_lua::openstar_wire::{GuildJoined, GuildMemberEntry, GuildRankData};
        let (units, info, rt) = setup();
        info.realm_id.set(REALM);
        const CHECKS: &str = "local H = require('HousingLib') local r = H.GetReservedCommunityPlotIndex()
            return H.CanRenameCommunity(), H.CanReserveCommunityPlot(), H.CanRevokeCommunityPlotReservations(),
                H.CanSetCommunityPrivacyLevel(), r.bHasReservation, r.nPlotIndex";
        assert_eq!(
            eval(&rt, CHECKS),
            "MultiValue([Boolean(false), Boolean(false), Boolean(false), Boolean(false), Boolean(false), Nil])"
        );
        const REQUESTS: &str = "local H = require('HousingLib') H.RequestCommunityVisit()
            H.RemoveCommunityPlotReservation('Ann') H.RequestCommunityPlacedResidencesList()
            H.RequestCommunityPlacement(1) H.RequestCommunityRemoveResidence()";
        rt.eval("t", REQUESTS).unwrap();
        assert!(units.drain_requests().is_empty());
        // Rank 1 has bits 1 and 31; rank 0 (the leader) all three.
        let joined = |rank, plot| {
            let mut info = GuildInfo { guild_id: 44, guild_type: 7, ..Default::default() };
            info.ranks = std::array::from_fn(|i| GuildRankData {
                permissions: [0xffff_ffff, 1 << 1 | 1 << 31][..].get(i).copied().unwrap_or(0),
                ..Default::default()
            });
            let self_member =
                GuildMemberEntry { rank_index: rank, community_reserved_plot_index: plot, ..Default::default() };
            AnyMessage::GuildJoined(GuildJoined { info, self_member, ..Default::default() })
        };
        units.apply(&joined(1, u32::MAX));
        assert_eq!(
            eval(&rt, CHECKS),
            "MultiValue([Boolean(false), Boolean(true), Boolean(false), Boolean(true), Boolean(false), Nil])"
        );
        units.apply(&joined(0, 3));
        assert_eq!(
            eval(&rt, CHECKS),
            "MultiValue([Boolean(true), Boolean(true), Boolean(true), Boolean(true), Boolean(true), Integer(3)])"
        );
        // A rank past the tenth has no permissions.
        units.apply(&joined(12, 3));
        assert_eq!(
            eval(&rt, "return require('HousingLib').CanReserveCommunityPlot()"),
            "MultiValue([Boolean(false)])"
        );
        rt.eval("t", REQUESTS).unwrap();
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::VisitHousingResidence(m) => format!("visit {}/{}", m.community.realm_id, m.community.id),
                ClientRequest::GuildOperation(m) => {
                    format!("op {:#x} {}/{} '{}'", m.op, m.guild.realm_id, m.guild.guild_id, m.arg_str.to_string_lossy())
                }
                other => panic!("unexpected request {other:?}"),
            })
            .collect();
        // The placed residences list needs a player unit of kind 20.
        assert_eq!(sent, ["visit 7/44", "op 0x2a 7/44 'Ann'"]);
        with_player(&units);
        rt.eval("t", "require('HousingLib').RequestCommunityPlacedResidencesList()").unwrap();
        assert!(matches!(units.drain_requests()[..], [ClientRequest::RequestHousingPlacedResidences(_)]));
    }

    fn visits(units: &Units) -> Vec<String> {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::VisitHousingResidence(m) => format!(
                    "visit {}/{} {}/{}",
                    m.character.realm_id, m.character.character_id, m.community.realm_id, m.community.id
                ),
                ClientRequest::EvictHousingNeighbor(m) => {
                    format!("evict {}/{} '{}'", m.character.realm_id, m.character.character_id, m.name.to_string_lossy())
                }
                ClientRequest::AnswerNeighborInvite(m) => format!("answer {}", m.accept),
                ClientRequest::RequestReturnHome(_) => "home".to_string(),
                other => panic!("unexpected request {other:?}"),
            })
            .collect()
    }

    #[test]
    fn random_visits_take_the_listed_entry() {
        use openstar_lua::openstar_wire::{
            HousingCommunitySearchRecords, HousingIdentity, HousingResidenceSearchRecords, HousingSearchRecord,
        };
        let (units, _, rt) = setup();
        let rec = |realm, id, name: &str, owner: &str| HousingSearchRecord {
            ident: HousingIdentity { realm_id: realm, id },
            name: name.into(),
            owner_name: owner.into(),
        };
        const LISTS: &str = "local H = require('HousingLib') local s = {} \
            for _, e in ipairs(H.GetRandomResidenceList()) do s[#s + 1] = e.nId .. e.strCharacterName .. '/' .. e.strResidenceName end \
            for _, e in ipairs(H.GetRandomCommunityList()) do s[#s + 1] = e.nId .. e.strResidenceName .. '/' .. e.strCommunityLeader end \
            return table.concat(s, ',')";
        assert_eq!(eval(&rt, LISTS), r#"MultiValue([String("")])"#);
        // Not listed: HousingResult("", 3) and nothing sent.
        rt.eval("t", "local H = require('HousingLib') H.RequestRandomVisit(1) H.RequestRandomCommunityVisit(0)").unwrap();
        let not_found = ("HousingResult", r#"[Str(""), Int(3)]"#.to_string());
        assert_eq!(events(&units), [not_found.clone(), not_found]);
        assert!(visits(&units).is_empty());
        let residences = vec![rec(7, 100, "Ann", "Ann's Place"), rec(7, 101, "Bob", "Bobville")];
        units.apply(&AnyMessage::HousingResidenceSearchRecords(HousingResidenceSearchRecords { records: residences }));
        let communities = vec![rec(7, 55, "Hilltop", "Cleo")];
        units.apply(&AnyMessage::HousingCommunitySearchRecords(HousingCommunitySearchRecords { records: communities }));
        let names: Vec<_> = events(&units).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["HousingRandomResidenceListRecieved", "HousingRandomCommunityListReceived"]);
        assert_eq!(eval(&rt, LISTS), r#"MultiValue([String("1Ann/Ann's Place,2Bob/Bobville,1Hilltop/Cleo")])"#);
        rt.eval("t", "local H = require('HousingLib') H.RequestRandomVisit(2) H.RequestRandomCommunityVisit(1)").unwrap();
        assert_eq!(visits(&units), ["visit 7/101 0/0", "visit 0/0 7/55"]);
    }

    #[test]
    fn neighbor_visits_evictions_and_invite_answers() {
        let (units, _, rt) = setup();
        units.apply(&records(vec![entry(10, 100, 0)]));
        units.drain_ui_events();
        rt.eval(
            "t",
            "local H = require('HousingLib')
             H.VisitNeighborResidence(1) H.NeighborEvict(1) H.NeighborEvict(2)
             H.NeighborInviteAccept() H.NeighborInviteDecline() H.RequestTakeMeHome()",
        )
        .unwrap();
        assert_eq!(events(&units), [("HousingResult", r#"[Str(""), Int(3)]"#.to_string())]);
        // Going home needs a player unit of kind 20.
        assert_eq!(visits(&units), ["visit 7/100 0/0", "evict 7/100 ''", "answer true", "answer false"]);
        units.insert(PLAYER, UnitState { kind: 20, ..Default::default() });
        units.set_player(Some(PLAYER));
        rt.eval("t", "require('HousingLib').RequestTakeMeHome()").unwrap();
        assert_eq!(visits(&units), ["home"]);
    }

    #[test]
    fn mannequin_poses_come_from_the_table() {
        use openstar_lua::housing::HousingTables;
        let tables = HousingTables { mannequin_poses: vec![(1, "Stand".into(), 7740), (2, "Flex".into(), 7741)], ..Default::default() };
        let units = Rc::new(Units::new(Formulas::from_rows([])).with_housing_tables(tables));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(HousingLib).unwrap();
        let got = eval(
            &rt,
            "local H = require('HousingLib') H.SetMannequinPose(2) local l = H.GetMannequinPoseList() \
             return #l, l[2].nId, l[2].strPoseName, l[2].nModelSequence, H.GetMannequinPose()",
        );
        assert_eq!(got, r#"MultiValue([Integer(2), Integer(2), String("Flex"), Integer(7741), Integer(0)])"#);
        assert!(units.drain_requests().is_empty());
    }
}

#[test]
fn previews_are_decor_no_method_finds_without_a_plot() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    rt.register_catalog().unwrap();
    let r = rt
        .eval(
            "t",
            "local H, Decor = require('HousingLib'), require('Decor')
             local v, c = H.PreviewVendorDecor(12), H.PreviewCrateDecor(3, 0)
             local lo, hi = v:GetId()
             return Decor.is(v), Decor.is({}), v == c, v:GetHandle(), v:GetName(), lo, hi, v:GetDecorInfoId(),
                 v:GetHookType(), v:GetDecorIconInfo() == nil, v:GetParent() == nil, v:IsPreview(), v:IsChair(),
                 v:ValidatePlacement(), v:IsChild(), select('#', v:Place()), select('#', v:SetColor(4))",
        )
        .unwrap();
    assert_eq!(
        format!("{r:?}"),
        "MultiValue([Boolean(true), Boolean(false), Boolean(true), Integer(0), String(\"\"), Integer(0), \
         Integer(0), Integer(0), Integer(0), Boolean(true), Boolean(true), Boolean(true), Boolean(false), \
         Boolean(false), Boolean(false), Integer(0), Integer(0)])"
    );
    assert!(units.drain_requests().is_empty());
}
