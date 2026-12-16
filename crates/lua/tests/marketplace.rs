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
    use openstar_lua::{ClientRequest, Item2Row, ItemData, LuaRuntime, MarketplaceLib, MoneyLib, UnitState, Units};

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        let rows: Vec<Item2Row> = (1..=12).map(|id| Item2Row { id, ..Item2Row::default() }).collect();
        let items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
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
