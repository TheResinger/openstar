//! `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0`) and `RequestOwnedCommodityOrders` (`FUN_14075f110`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{ClientRequest, LuaRuntime, MarketplaceLib, Units};

#[test]
fn the_owned_listing_requests_are_sent() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MarketplaceLib).unwrap();
    let v = rt
        .eval("t", "local M = require 'MarketplaceLib'; return select('#', M.RequestOwnedItemAuctions()), \
                    select('#', M.RequestOwnedCommodityOrders())")
        .unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(0), Integer(0)])");
    let sent = units.drain_requests();
    assert!(
        matches!(
            sent.as_slice(),
            [ClientRequest::RequestOwnedItemAuctions(_), ClientRequest::RequestOwnedCommodityOrders(_)]
        ),
        "{sent:?}"
    );
}

mod searches {
    //! `MarketplaceLib.RequestCommodityInfo` (`FUN_14075f0d0`) and `RequestItemAuctionsByItems` (`FUN_140760460` ->
    //! `FUN_14075fd90`).

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{
        AuctionFilterBuyoutMax, AuctionFilterEquippableBy, AuctionFilterPropertyValue, AuctionFilterQualityRange,
        AuctionFilterRuneSlot, AuctionFilterU32Range, AuctionSearchFilterBody, RequestItemAuctions,
    };
    use openstar_lua::{
        ClientRequest, Item2Row, ItemData, ItemKindRow, LuaRuntime, MarketplaceLib, MoneyLib, UnitState, Units,
    };

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        // Auctionable rows (kind flag 0x80), and 99, which is not.
        let mut rows: Vec<Item2Row> = (1..=12).map(|id| Item2Row { id, item_type: 1, ..Item2Row::default() }).collect();
        rows.push(Item2Row { id: 99, ..Item2Row::default() });
        let types = HashMap::from([(1, ItemKindRow { flags: 0x80, ..ItemKindRow::default() })]);
        let items = ItemData::from_rows(&rows, types, HashMap::new(), HashMap::new(), HashMap::new());
        rt.attach_items(Rc::new(items));
        rt.register(MarketplaceLib).unwrap();
        rt.register(MoneyLib).unwrap();
        rt.eval("t", "M = require 'MarketplaceLib'; Money = require 'Money'").unwrap();
        (rt, units)
    }

    fn search(units: &Units) -> RequestItemAuctions {
        match units.drain_requests().as_slice() {
            [ClientRequest::RequestItemAuctions(m)] => m.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// Asserts that `code` raises `message`.
    fn raises(rt: &LuaRuntime, code: &str, message: &str) {
        let e = rt.eval("t", code).unwrap_err().to_string();
        assert!(e.contains(&format!("runtime error: {message}")), "{code}: {e}");
    }

    #[test]
    fn commodity_info_for_a_nonzero_item() {
        let (rt, units) = runtime();
        rt.eval("t", "M.RequestCommodityInfo(0)").unwrap();
        assert!(units.drain_requests().is_empty());
        rt.eval("t", "M.RequestCommodityInfo(28123)").unwrap();
        match units.drain_requests().as_slice() {
            [ClientRequest::RequestCommodityInfo(m)] => assert_eq!(m.item_id, 28123),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_search_by_items() {
        let (rt, units) = runtime();
        // As the stock addon's sale price lookup calls it.
        rt.eval("t", "M.RequestItemAuctionsByItems({ 3 }, 2, M.AuctionSort.Buyout, true, nil, nil, nil, nil)").unwrap();
        let m = search(&units);
        let got = (m.item_ids.as_slice(), m.page, m.sort_type, m.search_flags, m.sort_property);
        assert_eq!(got, (&[3][..], 2, 1, 1, 0));
        assert!(m.filters.is_empty());
        assert_eq!((m.family_id, m.category_id, m.type_id), (0, 0, 0));

        // Args 6 and 7 set flags 2 and 4; a property sort takes the property.
        rt.eval("t", "M.RequestItemAuctionsByItems({ 1, 2 }, 0, M.AuctionSort.Property, false, {}, 1, nil, 0xc4)")
            .unwrap();
        let m = search(&units);
        assert_eq!((m.item_ids.as_slice(), m.sort_type, m.search_flags, m.sort_property), (&[1, 2][..], 3, 2, 0xc4));
        rt.eval("t", "M.RequestItemAuctionsByItems({ 1 }, 0, 0, true, nil, false, true, 9)").unwrap();
        let m = search(&units);
        assert_eq!((m.search_flags, m.sort_property), (5, 0));

        // No ids: nothing is sent.
        rt.eval("t", "M.RequestItemAuctionsByItems({}, 0, 0, false)").unwrap();
        assert!(units.drain_requests().is_empty());
    }

    #[test]
    fn the_filters() {
        let (rt, units) = runtime();
        units.insert(1, UnitState { kind: 20, race: 4, class_id: 2, faction: 167, level: 30, ..Default::default() });
        units.set_player(Some(1));
        let code = "local F = M.ItemAuctionFilterData \
            M.RequestItemAuctionsByItems({ 5 }, 0, M.AuctionSort.TimeLeft, false, { \
              { nType = F.ItemAuctionFilterPropertyMin, eProperty = 7, fMin = 1 }, \
              { nType = F.ItemAuctionFilterLevel, nMin = 10, nMax = 50 }, \
              { nType = F.ItemAuctionFilterQuality, nMin = 2, nMax = 5 }, \
              { nType = F.ItemAuctionFilterRuneSlot, eMicrochipType = 3, nMin = 1 }, \
              { nType = F.ItemAuctionFilterBuyoutMax, monMax = Money.new() }, \
              { nType = F.ItemAuctionFilterEquippableBy, bUsePlayer = true } }, nil, nil, false)";
        rt.eval("t", code).unwrap();
        let bodies: Vec<_> = search(&units).filters.into_iter().map(|f| f.body).collect();
        assert_eq!(
            bodies,
            vec![
                AuctionSearchFilterBody::PropertyMin(AuctionFilterPropertyValue { property_id: 7, value: 1.0 }),
                AuctionSearchFilterBody::Level(AuctionFilterU32Range { min_val: 10, max_val: 50 }),
                AuctionSearchFilterBody::Quality(AuctionFilterQualityRange { min_quality: 2, max_quality: 5 }),
                AuctionSearchFilterBody::RuneSlot(AuctionFilterRuneSlot { microchip_type: 3, min_slots: 1 }),
                AuctionSearchFilterBody::BuyoutMax(AuctionFilterBuyoutMax { max_buyout: 0 }),
                AuctionSearchFilterBody::EquippableBy(AuctionFilterEquippableBy {
                    race_id: 4,
                    class_id: 2,
                    faction_id: 167,
                    max_level: 30
                }),
            ]
        );

        // A money amount and the equippable fields given.
        let code = "local F = M.ItemAuctionFilterData local m = Money.new() m:SetAmount(5000) \
            M.RequestItemAuctionsByItems({ 5 }, 0, 0, false, { { nType = F.ItemAuctionFilterBuyoutMax, monMax = m }, \
              { nType = F.ItemAuctionFilterEquippableBy, eRace = 1, eClass = 3 } })";
        rt.eval("t", code).unwrap();
        let bodies: Vec<_> = search(&units).filters.into_iter().map(|f| f.body).collect();
        assert_eq!(
            bodies,
            vec![
                AuctionSearchFilterBody::BuyoutMax(AuctionFilterBuyoutMax { max_buyout: 5000 }),
                AuctionSearchFilterBody::EquippableBy(AuctionFilterEquippableBy {
                    race_id: 1,
                    class_id: 3,
                    faction_id: 0,
                    max_level: 0
                }),
            ]
        );
    }

    #[test]
    fn the_errors() {
        let (rt, units) = runtime();
        let call = |args: &str| format!("M.RequestItemAuctionsByItems({args})");
        raises(&rt, &call("5, 0, 0"), "must be a table of item ids");
        raises(&rt, &call("{ 3, 99 }, 0, 0"), "invalid item id: 99");
        raises(&rt, &call("{ 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 }, 0, 0"), "number of items may not exceed 10");
        raises(&rt, &call("{ 1 }, 0, 4"), "invalid sort type");
        raises(&rt, &call("{ 1 }, 0, -1"), "invalid sort type");
        raises(&rt, &call("{ 1 }, 0, 0, false, { 1 }"), "must be a table of filter tables");
        raises(&rt, &call("{ 1 }, 0, 0, false, 7"), "must be a table of filter tables");
        let seven = "{ {nType=2}, {nType=2}, {nType=2}, {nType=2}, {nType=2}, {nType=2}, {nType=2} }";
        raises(&rt, &call(&format!("{{ 1 }}, 0, 0, false, {seven}")), "number of filters may not exceed 6");
        let needs = "sort type 'AuctionSort.Property' requires a property to sort by";
        raises(&rt, &call("{ 1 }, 0, 3, false, nil, nil, nil, false"), needs);
        raises(&rt, &call("{ 1 }, 0, 3, false, nil, nil, nil, 0xc5"), needs);
        // Ten ids are allowed; nothing was sent for the errors.
        assert!(units.drain_requests().is_empty());
        rt.eval("t", &call("{ 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 }, 0, 0")).unwrap();
        assert_eq!(search(&units).item_ids.len(), 10);
    }
}

mod by_kind {
    //! `RequestItemAuctionsByFamily` / `ByCategory` / `ByType` (`FUN_140760340` / `FUN_1407603a0` / `FUN_140760400`).

    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::{ClientRequest, LuaRuntime, MarketplaceLib, Units};

    #[test]
    fn each_sets_its_id_and_id_0_sends_nothing() {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(MarketplaceLib).unwrap();
        rt.eval(
            "t",
            "local M = require 'MarketplaceLib' \
             M.RequestItemAuctionsByFamily(0, 0, 0) \
             M.RequestItemAuctionsByFamily(5, 2, 1, true) \
             M.RequestItemAuctionsByCategory(6, 0, 0) \
             M.RequestItemAuctionsByType(7, 0, 0)",
        )
        .unwrap();
        let sent = units.drain_requests();
        let ids: Vec<_> = sent
            .iter()
            .map(|r| match r {
                ClientRequest::RequestItemAuctions(m) => {
                    (m.family_id, m.category_id, m.type_id, m.page, m.sort_type, m.search_flags)
                }
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(ids, [(5, 0, 0, 2, 1, 1), (0, 6, 0, 0, 0, 0), (0, 0, 7, 0, 0, 0)]);
    }
}

mod browse {
    //! The commodity and auctionable trees (`FUN_1404cd630`) and their natives.

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::marketplace::{auctionable, commodity, BrowseTree};
    use openstar_lua::openstar_rules::{FormulaRow, Formulas};
    use openstar_lua::{Item2Row, ItemData, ItemKindRow, LuaRuntime, MarketplaceLib, Units};

    /// Family 1 > category 10 > types 100 (commodities) and 101 (auctionable), and family 2 > category 20 > type
    /// 200 (auctionable). Items: 1..3 commodities, 4 and 5 auctionable, 6 soulbound on pickup, 7 expiring, 8
    /// unnamed, 9 of the unnamed type 102.
    fn data() -> ItemData {
        let item = |id, family, category, item_type, name_text| Item2Row {
            id,
            family,
            category,
            item_type,
            name_text,
            ..Item2Row::default()
        };
        let rows = [
            item(1, 1, 10, 100, 501),
            item(2, 1, 10, 100, 502),
            item(3, 1, 10, 100, 503),
            item(4, 1, 10, 101, 504),
            item(5, 2, 20, 200, 505),
            Item2Row { bind_flags: 8, ..item(6, 1, 10, 101, 506) },
            Item2Row { expiration_minutes: 60, ..item(7, 1, 10, 101, 507) },
            item(8, 1, 10, 101, 0),
            item(9, 1, 10, 102, 509),
        ];
        let kind = |text_id, flags, parent| ItemKindRow { text_id, flags, parent, ..ItemKindRow::default() };
        let types = HashMap::from([
            (100, kind(600, 0x8080, 10)),
            (101, kind(601, 0x80, 10)),
            (102, kind(0, 0x80, 10)),
            (200, kind(602, 0x80, 20)),
        ]);
        let categories = HashMap::from([(10, kind(610, 0, 1)), (20, kind(620, 0, 2))]);
        let families = HashMap::from([(1, kind(630, 0, 0)), (2, kind(631, 0, 0))]);
        let mut d = ItemData::from_rows(&rows, types, categories, families, HashMap::new());
        for (id, s) in [
            (501, "Zinc Ore"),
            (502, "iron ore"),
            (503, "Copper Ore"),
            (504, "Sword"),
            (505, "Shield"),
            (506, "Bound"),
            (507, "Expiring"),
            (509, "Hidden"),
            (600, "Ores"),
            (601, "Swords"),
            (602, "Shields"),
            (610, "Weapons"),
            (620, "Armour"),
            (630, "Gear"),
            (631, "Armour Family"),
        ] {
            d.texts.insert(id, s.into());
        }
        d
    }

    fn runtime(formulas: Formulas) -> LuaRuntime {
        let units = Rc::new(Units::new(formulas));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(units);
        rt.attach_items(Rc::new(data()));
        rt.register(MarketplaceLib).unwrap();
        rt.eval("t", "M = require 'MarketplaceLib' \
                      function ids(t) local o = {} for _, e in ipairs(t) do o[#o + 1] = e.nId .. '=' .. e.strName end \
                        return table.concat(o, ',') end")
            .unwrap();
        rt
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        let v: Vec<String> = rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect();
        v.join(" ")
    }

    #[test]
    fn the_filters() {
        let d = data();
        let pick = |f: fn(&openstar_lua::item::ItemDef) -> bool| {
            let mut v: Vec<u32> = d.items.iter().filter(|(_, i)| f(i)).map(|(&id, _)| id).collect();
            v.sort();
            v
        };
        assert_eq!(pick(commodity), [1, 2, 3]);
        assert_eq!(pick(auctionable), [4, 5, 8, 9]);
        let tree = BrowseTree::build(&d, auctionable);
        // 8 has no name; 9's type has none, so it is listed but under no category.
        assert_eq!(tree.items, [9, 5, 4]);
        assert_eq!(tree.category_types[&10], [101]);
        assert_eq!(tree.families, [2, 1]);
    }

    #[test]
    fn the_tree_natives() {
        let rt = runtime(Formulas::from_rows([]));
        assert_eq!(eval(&rt, "return ids(M.GetCommodityFamilies())"), "String(\"1=Gear\")");
        assert_eq!(
            eval(&rt, "return ids(M.GetAuctionableFamilies())"),
            "String(\"2=Armour Family,1=Gear\")"
        );
        assert_eq!(eval(&rt, "return ids(M.GetCommodityCategories(1))"), "String(\"10=Weapons\")");
        assert_eq!(eval(&rt, "return ids(M.GetAuctionableTypes(10))"), "String(\"101=Swords\")");
        // Sorted by name, case-insensitively.
        assert_eq!(
            eval(&rt, "return ids(M.GetCommodityItems(100))"),
            "String(\"3=Copper Ore,2=iron ore,1=Zinc Ore\")"
        );
        // Id 0 gives nothing, an unknown id an empty table.
        assert_eq!(
            eval(&rt, "return select('#', M.GetCommodityCategories(0)), #M.GetCommodityCategories(9)"),
            "Integer(0) Integer(0)"
        );
    }

    #[test]
    fn searching() {
        let rt = runtime(Formulas::from_rows([]));
        assert_eq!(
            eval(&rt, "local t, more = M.SearchCommodityItems('ORE') return ids(t), more"),
            "String(\"3=Copper Ore,2=iron ore,1=Zinc Ore\") Boolean(false)"
        );
        assert_eq!(eval(&rt, "return ids(M.SearchCommodityItems('in', 0, 0, 100))"), "String(\"1=Zinc Ore\")");
        assert_eq!(eval(&rt, "return ids(M.SearchAuctionableItems('', 2))"), "String(\"5=Shield\")");
        // The filter sees each item; false drops it.
        assert_eq!(
            eval(&rt, "return ids(M.SearchCommodityItems('', 0, 0, 0, function(i) return i:GetItemId() ~= 2 end))"),
            "String(\"3=Copper Ore,1=Zinc Ore\")"
        );
        let e = rt.eval("t", "M.SearchCommodityItems('', 0, 0, 0, 5)").unwrap_err().to_string();
        assert!(e.contains("function expected, got number"), "{e}");
        // GameFormula 1095 caps the results.
        let cap = FormulaRow { ints: [2, 0, 0, 0, 0], ..Default::default() };
        let rt = runtime(Formulas::from_rows([(1095, cap)]));
        assert_eq!(
            eval(&rt, "local t, more = M.SearchCommodityItems() return ids(t), more"),
            "String(\"3=Copper Ore,2=iron ore\") Boolean(true)"
        );
    }
}

mod limits {
    //! `GetMaxAuctions` and its siblings (`FUN_140760cf0` ..), `GetAuctionsLimit` and its siblings
    //! (`FUN_140760d90` ..), `GetItemAuctionCost` (`FUN_140760820`) and `GetItemProperties` (`FUN_140760970`).

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::crafting::CraftingTables;
    use openstar_lua::openstar_rules::{FormulaRow, Formulas};
    use openstar_lua::openstar_wire::{
        AnyMessage, ItemAdd, ItemLocation, ItemRecord, RewardProperties, RewardPropertyEntry,
    };
    use openstar_lua::reward_property::{PremiumModifierRow, StaticRewardTables};
    use openstar_lua::runecrafting::RuneProperty;
    use openstar_lua::{Item2Row, ItemData, ItemKindRow, ItemLib, LuaRuntime, MarketplaceLib, MoneyLib, Units};

    fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
        let row = |property, tier, value_int| PremiumModifierRow {
            system: 1,
            tier,
            property,
            object: 0,
            value_int,
            value_float: 0.0,
            entitlement: 0,
            flags: 0,
        };
        let statics = StaticRewardTables {
            modifiers: vec![row(17, 0, 10), row(17, 1, 40), row(16, 1, 30), row(15, 1, 20)],
            value_types: [(15, 1), (16, 1), (17, 1)].into_iter().collect(),
            ..Default::default()
        };
        let mut crafting = CraftingTables::default();
        let prop = |id, flags, name: &str, tooltip_order| RuneProperty {
            id,
            flags,
            name: name.into(),
            tooltip_order,
            ..RuneProperty::default()
        };
        crafting.runes.properties = vec![
            prop(1, 0x14, "Strength", 3),
            prop(2, 0x1c, "Hidden", 1),
            prop(3, 0x14, "", 1),
            prop(4, 0x14, "Unordered", 0),
            prop(5, 0x04, "Not Shown", 2),
            prop(6, 0x14, "Moxie", 1),
        ];
        let units = Rc::new(
            Units::new(formulas).with_static_reward_tables(statics).with_crafting_tables(crafting),
        );
        // 1: an auctionable item (kind flags 0x80 and sellable 0x20) of base value 1 that sells for credits;
        // 2: one that is not auctionable.
        let rows = [
            Item2Row {
                id: 1,
                item_type: 1,
                name_text: 1,
                sell_currency: [1, 0],
                sell_amount: [1000, 0],
                ..Default::default()
            },
            Item2Row { id: 2, item_type: 2, name_text: 1, ..Default::default() },
        ];
        let types = HashMap::from([
            (1, ItemKindRow { flags: 0xa0, ..ItemKindRow::default() }),
            (2, ItemKindRow { flags: 0x8080, ..ItemKindRow::default() }),
        ]);
        let items = ItemData::from_rows(&rows, types, HashMap::new(), HashMap::new(), HashMap::new());
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(items));
        rt.register(MarketplaceLib).unwrap();
        rt.register(ItemLib).unwrap();
        rt.register(MoneyLib).unwrap();
        rt.eval("t", "M = require 'MarketplaceLib'; Item = require 'Item'; require 'Money'").unwrap();
        (rt, units)
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        let v: Vec<String> = rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect();
        v.join(" ")
    }

    fn add(units: &Units, guid: u64, item_id: u32, stack_count: u32) {
        let item = ItemRecord {
            item_guid: guid,
            item_id,
            location: ItemLocation { location: 0, slot: guid as u32 },
            stack_count,
            durability: 1.0,
            ..ItemRecord::default()
        };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    }

    #[test]
    fn the_limits_are_reward_properties() {
        let (rt, units) = runtime(Formulas::from_rows([]));
        assert_eq!(eval(&rt, "return M.GetMaxAuctions(), M.GetMaxBids()"), "Integer(0) Integer(0)");
        let entry = |property_id, value| RewardPropertyEntry {
            property_id,
            object_id: 0,
            value_type: 1,
            value,
            ..Default::default()
        };
        units.apply(&AnyMessage::RewardProperties(RewardProperties {
            entries: vec![entry(15, 5), entry(16, 6), entry(17, 7)],
        }));
        assert_eq!(
            eval(&rt, "return M.GetMaxCommodityOrders(), M.GetMaxBids(), M.GetMaxAuctions()"),
            "Integer(5) Integer(6) Integer(7)"
        );
        // The static tree: the highest tier by default, and clamped to it.
        assert_eq!(
            eval(&rt, "return M.GetAuctionsLimit(), M.GetAuctionsLimit(0), M.GetAuctionsLimit(9), M.GetBidsLimit(), \
                       M.GetCommodityLimit(0)"),
            "Integer(40) Integer(10) Integer(40) Integer(30) Integer(0)"
        );
    }

    #[test]
    fn the_auction_cost() {
        let (rt, units) = runtime(Formulas::from_rows([]));
        add(&units, 0x10, 1, 3);
        add(&units, 0x11, 2, 1);
        // A quarter of the sell price, 1000, is 250 per item; for three, 750 credits.
        let lua = rt.lua();
        let mk = |guid: u64| openstar_lua::item::LuaItem::Instance(guid);
        lua.globals().set("A", mk(0x10)).unwrap();
        lua.globals().set("B", mk(0x11)).unwrap();
        assert_eq!(
            eval(&rt, "local m = M.GetItemAuctionCost(A) return m:GetAmount(), m:GetMoneyType()"),
            "Integer(750) Integer(1)"
        );
        let e = rt.eval("t", "M.GetItemAuctionCost(B)").unwrap_err().to_string();
        assert!(e.contains("item is not auctionable"), "{e}");
        // Nothing for nil or an item that is not an instance.
        assert_eq!(
            eval(&rt, "return select('#', M.GetItemAuctionCost(nil)), select('#', M.GetItemAuctionCost(Item.GetDataFromId(1)))"),
            "Integer(0) Integer(0)"
        );
        // GameFormula 1049: the minimum per item.
        let row = FormulaRow { ints: [400, 0, 0, 0, 0], floats: [0.25, 0.0, 0.0, 0.0, 0.0] };
        let (rt, units) = runtime(Formulas::from_rows([(1049, row)]));
        add(&units, 0x10, 1, 2);
        rt.lua().globals().set("A", mk(0x10)).unwrap();
        assert_eq!(eval(&rt, "return M.GetItemAuctionCost(A):GetAmount()"), "Integer(800)");
    }

    #[test]
    fn the_item_properties() {
        let (rt, _) = runtime(Formulas::from_rows([]));
        assert_eq!(
            eval(
                &rt,
                "local o = {} for _, p in ipairs(M.GetItemProperties()) do \
                   o[#o + 1] = p.nId .. '=' .. p.strDisplayName .. '@' .. p.nSortOrder end return table.concat(o, ',')"
            ),
            "String(\"1=Strength@3,6=Moxie@1\")"
        );
    }
}
