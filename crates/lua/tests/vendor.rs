//! The vendor window: 0x090B, the lists the Vendor addon reads and the requests its buttons send
//! (`openstar_lua::vendor`, `spec/protocol/0x090B-VendorItems.md`).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use mlua::Value;
use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::dialog::DialogData;
use openstar_lua::item::{Item2Row, ItemData, ItemKindRow};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::*;
use openstar_lua::resource_conversion::{ResourceConversionRow, ResourceConversions};
use openstar_lua::{ClientRequest, GameInfo, GameLib, GuildLib, ItemLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const VENDOR: u32 = 2;
/// Bought in fives, worth 20 credits (a price curve of 1 per level, level 20).
const POTION: u32 = 100;
/// A weapon with a price of its own in currency 5, and durability.
const SWORD: u32 = 101;

fn formulas() -> Formulas {
    let row = |ints, floats| FormulaRow { ints, floats };
    Formulas::from_rows([
        (1078, row([0; 5], [0.0, 0.0, 1.0, 1.0, 0.0])),
        (1026, row([0; 5], [0.5, 0.0, 0.0, 0.0, 0.0])),
        (559, row([0; 5], [0.0, 0.0, 0.0, 0.25, 0.0])),
    ])
}

fn items() -> ItemData {
    let sellable = ItemKindRow { flags: 0x24, vendor_multiplier: 1.0, ..ItemKindRow::default() };
    let gear = ItemKindRow { flags: 0x420, vendor_multiplier: 1.0, ..ItemKindRow::default() };
    let kinds = HashMap::from([(1, sellable), (2, gear)]);
    let plain = HashMap::from([(1, ItemKindRow { vendor_multiplier: 1.0, ..ItemKindRow::default() })]);
    let family = HashMap::from([(2, ItemKindRow { vendor_multiplier: 1.0, ..ItemKindRow::default() })]);
    let rows = [
        Item2Row {
            id: POTION,
            family: 2,
            category: 1,
            item_type: 1,
            power_level: 20,
            max_stack: 50,
            buy_stack: 5,
            name_text: 1,
            ..Item2Row::default()
        },
        Item2Row {
            id: SWORD,
            family: 2,
            category: 1,
            item_type: 2,
            power_level: 40,
            budget: 1,
            buy_currency: [5, 0],
            buy_amount: [7, 0],
            ..Item2Row::default()
        },
    ];
    let mut d = ItemData::from_rows(&rows, kinds, plain, family, HashMap::new());
    d.texts.insert(1, "Potion".into());
    d
}

fn store(c: CreatureActivation) -> Units {
    let tables = ActivationTables { creatures: HashMap::from([(10, c)]), ..Default::default() };
    let text = Arc::new(|id: u32| (id == 9).then(|| "Drinks".to_string()));
    let u = Units::new(formulas())
        .with_activation_tables(tables)
        .with_dialog_data(DialogData { text: Some(text), ..DialogData::default() });
    u.insert(PLAYER, UnitState { kind: 20, ..Default::default() });
    u.insert(VENDOR, UnitState { creature_id: 10, vendor: Some(0), ..Default::default() });
    u.set_player(Some(PLAYER));
    u.set_player_position([0.0; 3]);
    u.set_unit_positions([(VENDOR, [0.0, 0.0, -2.0])].into_iter());
    u
}

fn runtime(u: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(u);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items()));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(ItemLib).unwrap();
    rt.register(GuildLib).unwrap();
    openstar_lua::ingame::install_ingame_globals(rt.lua()).unwrap();
    rt.eval("t", "GameLib = require 'GameLib' GuildLib = require 'GuildLib' V = GameLib.GetUnitById(2)").unwrap();
    (rt, units)
}

/// Opens the vendor as acting on it and its answer do, and drops what that sent and fired.
fn open(u: &Units) {
    assert!(u.act_on(VENDOR));
    u.apply(&AnyMessage::VendorItems(stock()));
    u.drain_requests();
    u.drain_ui_events();
}

fn entry(index: u32, item_type: u8, item_id: u32) -> VendorItem {
    VendorItem { index, item_type, item_id, ..VendorItem::default() }
}

fn stock() -> VendorItems {
    let cost = |kind, amount, id| VendorItemCost { kind, amount, id };
    VendorItems {
        unit_id: VENDOR,
        categories: vec![VendorCategory { group_id: 3, name_text_id: 9 }],
        items: vec![
            VendorItem { group_id: 3, stock_count: 4, ..entry(1, 0, POTION) },
            entry(2, 0, SWORD),
            VendorItem { costs: [cost(1, 2, POTION), cost(3, 6, 9)], flags: 0x6, ..entry(3, 0, SWORD) },
            VendorItem { currency_price_type: 1, currency_price_amount: 50, ..entry(4, 5, 2) },
            // No such item.
            entry(5, 0, 999),
        ],
        buy_price_multiplier: 1.5,
        sell_price_multiplier: 0.5,
        open_window: true,
        full_list: true,
        cancel_open: false,
    }
}

fn item(guid: u64, item_id: u32, slot: u32, durability: f32) -> AnyMessage {
    AnyMessage::ItemAdd(ItemAdd {
        item: ItemRecord {
            item_guid: guid,
            item_id: item_id as _,
            location: ItemLocation { location: 1, slot },
            stack_count: 3,
            durability,
            ..ItemRecord::default()
        },
        ..ItemAdd::default()
    })
}

fn credits(u: &Units, amount: u64) {
    u.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type: 0, value: amount, ..Default::default() }));
    u.drain_ui_events();
}

fn names(u: &Units) -> Vec<&'static str> {
    u.drain_ui_events().into_iter().map(|e| e.name).collect()
}

fn text(rt: &LuaRuntime, code: &str) -> String {
    match rt.eval("t", code).unwrap().into_iter().next() {
        Some(Value::String(s)) => s.to_string_lossy(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_vendor_opens_its_window_with_the_servers_answer() {
    let u = store(CreatureActivation::default());
    // Not the player's interaction: ignored.
    u.apply(&AnyMessage::VendorItems(stock()));
    assert_eq!(names(&u), [""; 0]);
    assert!(u.act_on(VENDOR));
    assert_eq!(
        u.drain_requests(),
        [ClientRequest::SetInteraction(SetInteraction { unit_id: VENDOR, interaction_type: 0x31 })]
    );
    u.drain_ui_events();
    u.apply(&AnyMessage::VendorItems(stock()));
    assert_eq!(names(&u), ["InvokeVendorWindow", "VendorItemsUpdated"]);
    assert_eq!(u.vendor_stock(VENDOR).items.len(), 5);

    // Closed by the server: no answer to it.
    u.apply(&AnyMessage::InteractionClose(InteractionClose { unit_id: VENDOR }));
    assert_eq!(names(&u), ["CloseVendorWindow"]);
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn a_cancelled_opening_ends_the_interaction() {
    let u = store(CreatureActivation::default());
    u.act_on(VENDOR);
    u.drain_requests();
    u.drain_ui_events();
    u.apply(&AnyMessage::VendorItems(VendorItems { cancel_open: true, ..stock() }));
    assert_eq!(names(&u), ["CloseVendorWindow"]);
    assert_eq!(u.drain_requests(), [ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: 0x65 })]);
    assert!(u.vendor_stock(VENDOR).items.is_empty());
}

#[test]
fn walking_away_closes_the_window() {
    let u = store(CreatureActivation::default());
    open(&u);
    u.set_unit_positions([(VENDOR, [0.0, 0.0, -40.0])].into_iter());
    u.set_clock(100);
    assert!(names(&u).contains(&"CloseVendorWindow"));
    assert_eq!(u.open_vendor(), None);
}

#[test]
fn a_single_entry_is_updated_added_or_removed() {
    let u = store(CreatureActivation::default());
    open(&u);
    let one = |i: VendorItem| {
        u.apply(&AnyMessage::VendorItems(VendorItems {
            unit_id: VENDOR,
            items: vec![i],
            buy_price_multiplier: 1.0,
            sell_price_multiplier: 1.0,
            ..VendorItems::default()
        }));
        assert_eq!(names(&u), ["VendorItemsUpdated"]);
        u.vendor_stock(VENDOR).items.iter().map(|i| (i.index, i.stock_count)).collect::<Vec<_>>()
    };
    assert_eq!(one(VendorItem { stock_count: 1, ..entry(1, 0, POTION) })[0], (1, 1));
    assert_eq!(one(entry(1, 0, POTION))[0], (2, 0));
    assert_eq!(one(VendorItem { stock_count: 8, ..entry(6, 0, POTION) }).last(), Some(&(6, 8)));
    // The categories stay when none are sent.
    assert_eq!(u.vendor_stock(VENDOR).categories.len(), 1);
}

#[test]
fn the_stock_is_listed_with_its_prices() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    open(&u);
    let code = "local out = {} \
        for _, i in ipairs(V:GetVendorItems()) do local p = i.tPriceInfo \
            out[#out + 1] = table.concat({ i.idUnique, i.eType, i.idItem, i.nStackSize, i.nStockCount, i.idGroup, \
                p.nAmount1, tostring(p.eCurrencyType1), p.nAmount2, tostring(p.eCurrencyType2) }, ' ') end \
        return table.concat(out, '; ')";
    // The potion costs its own value times 1.5, the sword its row's price in its own currency.
    assert_eq!(text(&rt, code), "1 0 100 5 4 3 30 1 0 nil; 2 0 101 1 0 0 7 5 0 nil; 3 0 101 1 0 0 2 nil 6 nil; 4 5 2 1 0 0 50 1 0 nil");
    let code = "local i, g = V:GetVendorItems(), V:GetVendorGroups()[1] \
        return table.concat({ i[1].strName, i[1].itemData:GetItemId(), tostring(i[1].bMeetsPreq), \
            i[3].tPriceInfo.itemExchange1:GetItemId(), i[3].tPriceInfo.eAccountCurrencyType2, tostring(i[3].bIsSpecial), \
            tostring(i[3].bFutureStock), tostring(i[2].bIsSpecial), g.idGroup, g.strName, \
            i[1].itemData:GetBuyPrice():GetAmount(), i[1].itemData:GetSellPrice():GetAmount() }, ' ')";
    // It sells for half its value, times 0.5.
    assert_eq!(text(&rt, code), "Potion 100 true 100 9 true true false 3 Drinks 30 5");
}

#[test]
fn buying_and_selling_need_the_vendor_open() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    u.apply(&item(77, POTION, 4, 1.0));
    let run = |code: &str| {
        u.drain_ui_events();
        rt.eval("t", code).unwrap();
        u.drain_requests()
    };
    let all = "BuyItemFromVendor(1, 2) BuybackItemFromVendor(8) SellItemToVendor(4, 3) SellItemToVendorById(260, 1) \
        SellJunkToVendor()";
    assert_eq!(run(all), []);
    open(&u);
    let sell = |count| {
        ClientRequest::VendorSell(VendorSell { item_location: ItemLocation { location: 1, slot: 4 }, count })
    };
    assert_eq!(
        run(all),
        [
            ClientRequest::VendorBuy(VendorBuy { item_index: 1, count: 2 }),
            ClientRequest::VendorBuyback(VendorBuyback { buyback_id: 8 }),
            sell(3),
            sell(1),
            ClientRequest::VendorSellJunk(VendorSellJunk {}),
        ]
    );
    // An empty slot.
    assert_eq!(run("SellItemToVendor(5, 1)"), []);
    // The dead cannot buy, and are told why they cannot sell.
    u.update(PLAYER, |p| p.dead = true);
    assert_eq!(run("BuyItemFromVendor(1, 1) SellItemToVendor(4, 1)"), []);
    let e = u.drain_ui_events();
    assert_eq!((e[0].name, format!("{:?}", e[0].args[0])), ("GenericError", "Int(2)".to_string()));
}

#[test]
fn a_conversion_vendor_takes_the_item_as_a_conversion() {
    let row = ResourceConversionRow {
        id: 12,
        kind: 1,
        source_id: POTION,
        source_count: 1,
        target_count: 1,
        ..Default::default()
    };
    let u = store(CreatureActivation::default()).with_resource_conversions(ResourceConversions::new(vec![row], vec![(6, [12, 0, 0, 0, 0, 0])]));
    u.apply(&item(77, POTION, 4, 1.0));
    open(&u);
    let converter = CreatureActivation { conversion_group: 6, ..Default::default() };
    let u = u.with_activation_tables(ActivationTables {
        creatures: HashMap::from([(10, converter)]),
        ..Default::default()
    });
    u.sell_to_vendor(1, 4, 2, None);
    let m = ConvertResource { conversion_id: 12, count: 2, item_guid: 77 };
    assert_eq!(u.drain_requests(), [ClientRequest::ConvertResource(m)]);
}

#[test]
fn what_was_sold_can_be_bought_back() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    let sold = VendorBuybackItem {
        buyback_id: 8,
        item_id: POTION as _,
        quantity: 3,
        price1_amount: 15,
        price1_currency_type: 1,
        ..VendorBuybackItem::default()
    };
    u.apply(&AnyMessage::BuybackItemAdded(BuybackItemAdded { item: sold }));
    assert_eq!(names(&u), ["BuybackItemsUpdated"]);
    let code = "local l = V:GetBuybackItems() local i = l[1] \
        return table.concat({ #l, i.idUnique, i.idItem, i.nStackSize, i.strName, i.tPriceInfo.nAmount1, \
            i.tPriceInfo.monPrice1:GetAmount(), i.itemData:GetStackCount(), i.nStockCount }, ' ')";
    assert_eq!(text(&rt, code), "1 8 100 3 Potion 15 15 3 0");
}

#[test]
fn a_vendor_mends_for_less_than_the_players_cash() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    // Level 40 of 40 durability: half gone, a quarter of the value for all of it.
    u.apply(&item(90, SWORD, 2, 0.5));
    open(&u);
    let code = "local l = V:GetRepairableItems() local i = l[1] \
        return table.concat({ tostring(IsRepairVendor(V)), #l, i.idLocation, i.tPriceInfo.nAmount1, \
            i.tPriceInfo.nAmount2, i.itemData:GetRepairCost() }, ' ')";
    assert_eq!(text(&rt, code), "true 1 258 5 0 5");
    credits(&u, 5);
    rt.eval("t", "RepairItemVendor(258) RepairAllItemsVendor()").unwrap();
    assert_eq!(u.drain_requests(), []);
    credits(&u, 6);
    rt.eval("t", "RepairItemVendor(258) RepairAllItemsVendor() RepairItemVendor(259)").unwrap();
    let repair = |item_guid, guild_id, available_funds| {
        ClientRequest::VendorRepair(VendorRepair { item_guid, guild_id, available_funds })
    };
    assert_eq!(u.drain_requests(), [repair(90, 0, 0), repair(0, 0, 6)]);

    // The guild pays within what is left of the rank's allowance.
    let mut info = GuildInfo { guild_id: 55, guild_type: 1, bank_money: 1000, ..GuildInfo::default() };
    info.ranks[2] = GuildRankData { name: "Smith".into(), bank_repair_limit: 100, ..GuildRankData::default() };
    let limits = GuildBankWithdrawLimits { repair_money_used_today: 40, ..Default::default() };
    u.apply(&AnyMessage::GuildJoined(GuildJoined {
        info,
        self_member: GuildMemberEntry { rank_index: 2, ..GuildMemberEntry::default() },
        withdraw_limits: limits,
        is_nameplate: false,
    }));
    let code = "G = GuildLib.GetGuilds()[1] local r = G:GetRanks()[G:GetMyRank()] \
        G:RepairItemVendor(258) G:RepairAllItemsVendor() \
        return table.concat({ tostring(r.bValid), r.strName, r.monBankRepairLimit:GetAmount(), \
            G:GetBankMoneyRepairToday():GetAmount(), G:GetMoney():GetAmount() }, ' ')";
    assert_eq!(text(&rt, code), "true Smith 100 40 1000");
    assert_eq!(u.drain_requests(), [repair(90, 55, 0), repair(0, 55, 60)]);
    u.drain_ui_events();
    let used = GuildBankWithdrawLimits { repair_money_used_today: 98, ..Default::default() };
    u.apply(&AnyMessage::GuildBankWithdrawUpdate(GuildBankWithdrawUpdate {
        guild: GuildIdentity { guild_id: 55, ..Default::default() },
        withdraw_limits: used,
    }));
    assert_eq!(names(&u), ["GuildBankWithdraw"]);
    u.apply(&AnyMessage::GuildCurrencyAndInfluenceUpdate(GuildCurrencyAndInfluenceUpdate {
        guild: GuildIdentity { guild_id: 55, ..Default::default() },
        bank_money: 900,
        ..Default::default()
    }));
    rt.eval("t", "assert(G:GetMoney():GetAmount() == 900)").unwrap();
    rt.eval("t", "G:RepairAllItemsVendor()").unwrap();
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn no_repairs_without_the_vendor_open() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    u.apply(&item(90, SWORD, 2, 0.5));
    credits(&u, 1000);
    rt.eval("t", "assert(IsRepairVendor(V)) RepairItemVendor(258) RepairAllItemsVendor()").unwrap();
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn refused_sales_say_why() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    u.apply(&item(77, POTION, 4, 1.0));
    u.apply(&item(78, SWORD, 5, 1.0));
    open(&u);
    let refused = |code: &str| {
        rt.eval("t", code).unwrap();
        assert_eq!(u.drain_requests(), []);
        u.drain_ui_events().into_iter().map(|e| format!("{} {:?}", e.name, e.args[0])).collect::<Vec<_>>()
    };
    assert_eq!(refused("SellItemToVendor(4, 0)"), ["GenericError Int(24)"]);
    assert_eq!(refused("SellItemToVendor(4, 4)"), ["GenericError Int(19)"]);
    // Swords do not stack.
    assert_eq!(refused("SellItemToVendor(5, 2)"), ["GenericError Int(11)"]);
}

#[test]
fn the_servers_refusals_have_their_texts() {
    let texts = HashMap::from([(73752, "Not enough cash".to_string())]);
    let u = store(CreatureActivation::default()).with_ui_texts(texts);
    let error = |m: AnyMessage| {
        u.apply(&m);
        u.drain_ui_events().into_iter().map(|e| format!("{} {:?}", e.name, e.args)).collect::<Vec<_>>()
    };
    let generic = |error| AnyMessage::GenericError(GenericError { error });
    assert_eq!(error(generic(20)), [r#"GenericError [Int(20), Str("Not enough cash")]"#]);
    assert_eq!(error(generic(14)), [r#"GenericError [Int(14), Str("")]"#]);
    let unhandled = r#"GenericError [Int(60), Str("(Unlocalized) Unhandled EGenericError Code (60)")]"#;
    assert_eq!(error(generic(60)), [unhandled]);
    // 0x0110 names the unit it is for.
    let for_unit = |unit_id| AnyMessage::GenericErrorForUnit(GenericErrorForUnit { unit_id, error: 20, ..Default::default() });
    assert_eq!(error(for_unit(VENDOR)), [""; 0]);
    assert_eq!(error(for_unit(PLAYER)).len(), 1);
}

#[test]
fn elder_gem_gear_has_a_restocking_fee_while_it_can_go_back() {
    let (rt, u) = runtime(store(CreatureActivation::default()));
    let bought = |guid, item_id, slot, return_time_ms| {
        let location = ItemLocation { location: 1, slot };
        let item = ItemRecord { item_guid: guid, item_id, location, return_time_ms, ..ItemRecord::default() };
        u.apply(&AnyMessage::ItemAdd(ItemAdd { item, ..ItemAdd::default() }));
    };
    bought(80, SWORD, 0, 125_000);
    bought(81, SWORD, 1, 0);
    bought(82, POTION, 2, 125_000);
    rt.eval("t", "Item = require 'Item' function I(n) return Item.GetItemFromInventoryLoc(256 + n) end").unwrap();
    let code = "local a, b, c = I(0), I(1), I(2) local m, s = a:GetReturnTimeRemaining() \
        return table.concat({ tostring(a:HasRestockingFee()), tostring(b:HasRestockingFee()), \
            tostring(c:HasRestockingFee()), m, s, (b:GetReturnTimeRemaining()) }, ' ')";
    assert_eq!(text(&rt, code), "true false false 2 5 0");
}
