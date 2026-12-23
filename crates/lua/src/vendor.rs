//! The vendor window: a vendor's stock from 0x090B VendorItems, the player's buyback list, the `Unit` methods the
//! stock Vendor addon lists them with, and the buy, sell, buyback and repair requests (`spec/rules/ui-events.md` §7,
//! `spec/protocol/0x090B-VendorItems.md`).
//!
//! Acting on a vendor sends 0x07EA `{unit, 0x31}` ([`crate::interaction`]); the server answers with 0x090B
//! (`FUN_1403db9a0`), which is ignored unless its unit is the player's interaction. Opening fires
//! `InvokeVendorWindow(unit)`; then the price multipliers, the stock and the categories are kept with the unit
//! (`unit + 0x36c0` on) and `VendorItemsUpdated()` fires. The window closes with the interaction: `CloseVendorWindow`
//! on 0x0237, when the player walks off, or from `Event_CancelVending`.
//!
//! The natives, all but one globals of the in-game environment ([`crate::ingame`]):
//!
//! - `BuyItemFromVendor(idUnique, nCount)` (`FUN_14050cd10` -> `FUN_1403c2580`): 0x00BE.
//! - `BuybackItemFromVendor(idUnique)` (`FUN_14050ce20` -> `FUN_1403c2850`): 0x00BB.
//! - `SellItemToVendor(nSlot, nCount)` / `SellItemToVendorById(idLocation, nCount)` (`FUN_14050cd50` /
//!   `FUN_14050cdb0` -> `FUN_1403c2630`): 0x0166, or 0x00D7 at an NPC whose creature has a resource conversion group.
//! - `SellJunkToVendor()` (`FUN_14050ce40`): 0x0167.
//! - `IsRepairVendor(unit)` (`FUN_14050ce90`), `RepairItemVendor(idLocation)` (`FUN_14050cf00` -> `FUN_1403c28f0`)
//!   and `RepairAllItemsVendor()` (`FUN_14050d070` -> `FUN_1403c2a20`): 0x014C, for less than the player's cash.
//!   `Guild:RepairItemVendor` / `RepairAllItemsVendor` (`FUN_14069c6d0` / `FUN_14069c760`) are the same paid by the
//!   guild, within the player's rank's daily allowance.
//!
//! **PROVISIONAL:**
//! - The test for a plain vendor (`Creature2` `+0x74`, `+0x78`, `+0x148` and `FUN_1403d3950`), which sells nothing to
//!   any other, is not made.
//! - An item still in its return window sells whatever its price; the client also wants it to have cost something
//!   (`FUN_1403d8cb0`).
//! - An empty price has money type 0 and no currency keys, and the item's own price in a currency type 1 is truncated
//!   after the multiplier.
//! - An allowance of a guild rank past `i64::MAX` (unlimited) is `i64::MAX`.

use std::collections::HashMap;

use mlua::{Function, Lua, MultiValue, Table, UserDataMethods, Value};
use openstar_wire::{
    ItemLocation, VendorBuy, VendorBuyback, VendorBuybackItem, VendorCategory, VendorItem, VendorItemCost, VendorItems,
    VendorRepair, VendorSell, VendorSellJunk,
};

use crate::activation::{rows, ACTIVATION_TABLE};
use crate::buff::LuaSpell;
use crate::item::{
    data, def_of, instance_of, item_id_of, ItemDef, ItemInstance, LuaItem, EQUIPPED_LOCATION, INVENTORY_LOCATION,
};
use crate::money::{currency_type, Money};
use crate::repair::damaged;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// `VendorItem.item_type`: `Item.CodeEnumLootItemType.StaticItem`, `AdventureSpell` and `Cash`.
const STOCK_ITEM: u8 = 0;
const STOCK_SPELL: u8 = 4;
const STOCK_CURRENCY: u8 = 5;

/// `VendorItem.flags`.
const HIDE_WITHOUT_PREREQUISITE: u32 = 0x1;
const IS_SPECIAL: u32 = 0x2;
const FUTURE_STOCK: u32 = 0x4;

/// `VendorItemCost.kind`.
const COST_ITEM: u8 = 1;
const COST_CURRENCY: u8 = 2;
const COST_ACCOUNT_CURRENCY: u8 = 3;

/// `GameLib.CodeEnumGenericError`s `FUN_1403d3a60` and `FUN_1403d6a10` refuse a sale with.
mod sale {
    pub const PLAYER_DEAD: u32 = 2;
    pub const STACK_SIZE: u32 = 0xb;
    pub const TOO_FAR: u32 = 0x11;
    pub const NOT_ENOUGH: u32 = 0x13;
    pub const WONT_BUY: u32 = 0x17;
    pub const NO_QUANTITY: u32 = 0x18;
    pub const BAG_NOT_EMPTY: u32 = 0x19;
    pub const PLAYER_CC: u32 = 0x3c;
    pub const VENDOR_CC: u32 = 0x3d;
}

/// `Money.CodeEnumCurrencyType.ElderGems`, what gear with a restocking fee costs.
const ELDER_GEMS: i32 = 5;

/// What a vendor sells (`unit + 0x36c0` on).
#[derive(Debug, Clone, PartialEq)]
pub struct VendorStock {
    pub items: Vec<VendorItem>,
    pub categories: Vec<VendorCategory>,
    /// `unit + 0x36dc`: scales what the vendor asks in credits.
    pub buy_multiplier: f32,
    /// `unit + 0x36e0`: scales what it pays in credits.
    pub sell_multiplier: f32,
}

impl Default for VendorStock {
    fn default() -> VendorStock {
        VendorStock { items: Vec::new(), categories: Vec::new(), buy_multiplier: 1.0, sell_multiplier: 1.0 }
    }
}

/// The vendors' stock by unit, and the buyback entries (`world + 0x6330`).
#[derive(Debug, Clone, Default)]
pub struct Vending {
    pub stock: HashMap<u32, VendorStock>,
    pub buyback: Vec<VendorBuybackItem>,
}

impl VendorStock {
    /// `FUN_14047b160`: a single entry's update. One with no stock and type 0 leaves; else it takes its place or is
    /// added.
    fn update(&mut self, item: &VendorItem) {
        let at = self.items.iter().position(|i| i.index == item.index);
        if item.stock_count == 0 && item.item_type == STOCK_ITEM {
            at.map(|i| self.items.remove(i));
        } else if let Some(i) = at {
            self.items[i] = item.clone();
        } else {
            self.items.push(item.clone());
        }
    }
}

impl Units {
    /// 0x090B (`FUN_1403db9a0`).
    pub(crate) fn vendor_items(&self, m: &VendorItems) {
        if m.unit_id == 0 || self.interaction().0 != m.unit_id {
            return;
        }
        if m.open_window {
            if m.cancel_open {
                self.end_interaction();
                return;
            }
            self.fire("InvokeVendorWindow", vec![EventArg::Unit(m.unit_id)]);
        }
        {
            let mut vending = self.vending.borrow_mut();
            let stock = vending.stock.entry(m.unit_id).or_default();
            stock.buy_multiplier = m.buy_price_multiplier;
            stock.sell_multiplier = m.sell_price_multiplier;
            match &m.items[..] {
                [item] if !m.full_list && !m.open_window => stock.update(item),
                items if m.full_list || m.open_window => stock.items = items.to_vec(),
                // PROVISIONAL: what a partial list of any other length does was not read; each entry is applied.
                items => items.iter().for_each(|i| stock.update(i)),
            }
            if !m.categories.is_empty() {
                stock.categories = m.categories.clone();
            }
        }
        self.fire("VendorItemsUpdated", Vec::new());
    }

    /// A vendor's stock; empty with multipliers of 1 for a unit that sent none.
    pub fn vendor_stock(&self, unit: u32) -> VendorStock {
        self.vending.borrow().stock.get(&unit).cloned().unwrap_or_default()
    }

    /// The buyback entries, oldest first.
    pub fn buyback(&self) -> Vec<VendorBuybackItem> {
        self.vending.borrow().buyback.clone()
    }

    /// The vendor the player is dealing with (interaction 0x31), if the unit is still there.
    pub fn open_vendor(&self) -> Option<u32> {
        let (unit, kind) = self.interaction();
        (kind == rows::VENDOR && self.get(unit).is_some()).then_some(unit)
    }

    /// `FUN_14050ce90`: `unit + 0x36d8`, which registering a unit sets whatever it is (`FUN_140456960`, at
    /// `0x140457871`) and nothing clears, so every vendor repairs.
    pub fn is_repair_vendor(&self, unit: u32) -> bool {
        self.get(unit).is_some()
    }

    fn vending_cc(&self, player: u32) -> bool {
        self.has_cc_flag(player, openstar_rules::cc_state::CC_NO_DEALING)
    }

    /// The open vendor, when the player is alive and free to act.
    fn vendor_to_deal_with(&self) -> Option<u32> {
        let player = self.player()?;
        if self.get(player).is_none_or(|p| p.dead) || self.vending_cc(player) {
            return None;
        }
        self.open_vendor()
    }

    /// `FUN_1403c2580`: buys `count` purchase units of the stock entry `index`.
    pub fn buy_from_vendor(&self, index: u32, count: u32) {
        if self.vendor_to_deal_with().is_some() {
            self.push_request(ClientRequest::VendorBuy(VendorBuy { item_index: index, count }));
        }
    }

    /// `FUN_1403c2850`.
    pub fn buy_back(&self, buyback_id: u32) {
        if self.vendor_to_deal_with().is_some() {
            self.push_request(ClientRequest::VendorBuyback(VendorBuyback { buyback_id }));
        }
    }

    /// `FUN_1403d3a60`: why the player cannot sell `count` of `item` to `vendor` now, its own tests in between
    /// (`FUN_1403d6a10`).
    fn sell_refusal(&self, player: u32, vendor: u32, def: Option<&ItemDef>, item: &ItemInstance, count: u32) -> Option<u32> {
        if self.vending_cc(player) {
            Some(sale::PLAYER_CC)
        } else if self.get(player).is_none_or(|p| p.dead) {
            Some(sale::PLAYER_DEAD)
        } else if self.get(vendor).is_none_or(|v| v.dead) {
            Some(sale::WONT_BUY)
        } else if self.vending_cc(vendor) {
            Some(sale::VENDOR_CC)
        } else if count == 0 {
            Some(sale::NO_QUANTITY)
        } else {
            let reach = ACTIVATION_TABLE[rows::VENDOR as usize].reach();
            let far = || self.distance_to(vendor).is_some_and(|d| d > reach).then_some(sale::TOO_FAR);
            def.and_then(|def| self.item_sale_refusal(def, item, count)).or_else(far)
        }
    }

    /// `FUN_1403d6a10`: why `count` of `item` cannot be sold at all.
    fn item_sale_refusal(&self, def: &ItemDef, item: &ItemInstance, count: u32) -> Option<u32> {
        if item.stack_count.max(1) < count {
            Some(sale::NOT_ENOUGH)
        } else if item.flags & 0x20 != 0 {
            Some(sale::WONT_BUY)
        } else if def.kind_flags & 4 == 0 && count > 1 {
            Some(sale::STACK_SIZE)
        } else if matches!(item.location, 2 | 3) {
            Some(sale::WONT_BUY)
        } else if def.kind_flags & 0x100 != 0 && item.location == EQUIPPED_LOCATION {
            Some(sale::BAG_NOT_EMPTY)
        } else {
            let priced = item.return_left_ms(self.clock()) != 0 || def.sell_price(self.formulas()).1 != 0;
            (!priced).then_some(sale::WONT_BUY)
        }
    }

    /// `FUN_1403c2630`: sells `count` of the item at `location` / `slot`. `def` is its data, when the caller has it.
    /// Whether it was asked for; a refusal shows as a generic error.
    pub fn sell_to_vendor(&self, location: u16, slot: u32, count: u32, def: Option<&ItemDef>) -> bool {
        let Some((player, vendor)) = self.player().zip(self.open_vendor()) else { return false };
        let Some(item) = self.item_at(location, slot) else { return false };
        if self.creature_activation(vendor).conversion_group != 0 {
            self.convert_item(vendor, &item, count);
            return true;
        }
        if let Some(error) = self.sell_refusal(player, vendor, def, &item, count) {
            self.generic_error(error);
            return false;
        }
        let item_location = ItemLocation { location, slot };
        self.push_request(ClientRequest::VendorSell(VendorSell { item_location, count }));
        true
    }

    /// `FUN_14050ce40`.
    pub fn sell_junk(&self) {
        if self.open_vendor().is_some() {
            self.push_request(ClientRequest::VendorSellJunk(VendorSellJunk {}));
        }
    }
}

/// A repair at the open vendor, of one item or of all of them. `guild` pays with its id and what is left of the
/// player's allowance. The player's own cash must be more than the cost (`FUN_1403c28f0`, `FUN_1403c2a20`);
/// PROVISIONAL: the guild's allowance must cover it.
pub(crate) fn repair(lua: &Lua, location: Option<i32>, guild: Option<(u64, i64)>) {
    let Some(u) = units(lua) else { return };
    if u.open_vendor().is_none_or(|v| !u.is_repair_vendor(v)) {
        return;
    }
    let items = damaged(lua);
    let chosen: Vec<_> = items.iter().filter(|d| location.is_none_or(|l| d.instance.inventory_id() == l)).collect();
    let cost = chosen.iter().fold(0u32, |sum, d| sum.wrapping_add(d.cost as u32));
    let funds = guild.map_or_else(|| u.wallet().currency(currency_type::CREDITS) as i64, |(_, left)| left);
    let affordable = if guild.is_some() { i64::from(cost) <= funds } else { i64::from(cost) < funds };
    if chosen.is_empty() || !affordable {
        return;
    }
    u.push_request(ClientRequest::VendorRepair(VendorRepair {
        item_guid: location.map_or(0, |_| chosen[0].instance.guid),
        guild_id: guild.map_or(0, |(id, _)| id),
        available_funds: if location.is_none() { funds as u64 } else { 0 },
    }));
}

/// A Lua number argument as the client's `lua_tonumber` cast to an integer, 0 for anything else.
fn number(v: Option<f64>) -> u32 {
    v.unwrap_or(0.0) as i64 as u32
}

/// [`Units::sell_to_vendor`] with the item's data.
pub(crate) fn sell(lua: &Lua, location: u16, slot: u32, count: u32) -> bool {
    let Some(u) = units(lua) else { return false };
    let d = data(lua);
    let def = u.item_at(location, slot).and_then(|i| d.items.get(&i.item_id));
    u.sell_to_vendor(location, slot, count, def)
}

/// The vendor globals ([`crate::ingame`]).
pub(crate) fn global(lua: &Lua, name: &str) -> mlua::Result<Option<Function>> {
    let f = match name {
        "BuyItemFromVendor" => lua.create_function(|lua, (index, count): (Option<f64>, Option<f64>)| {
            units(lua).iter().for_each(|u| u.buy_from_vendor(number(index), number(count)));
            Ok(())
        })?,
        "BuybackItemFromVendor" => lua.create_function(|lua, id: Option<f64>| {
            units(lua).iter().for_each(|u| u.buy_back(number(id)));
            Ok(())
        })?,
        "SellItemToVendor" => lua.create_function(|lua, (slot, count): (Option<f64>, Option<f64>)| {
            sell(lua, INVENTORY_LOCATION, number(slot), number(count));
            Ok(())
        })?,
        "SellItemToVendorById" => lua.create_function(|lua, (id, count): (Option<f64>, Option<f64>)| {
            let id = number(id);
            let (location, slot) = ((id >> 8 & 0xff) as u16, id & 0xff);
            sell(lua, location, slot, number(count));
            Ok(())
        })?,
        "SellJunkToVendor" => lua.create_function(|lua, ()| {
            units(lua).iter().for_each(|u| u.sell_junk());
            Ok(())
        })?,
        "IsRepairVendor" => lua.create_function(|lua, v: Value| {
            let unit = v.as_userdata().and_then(|ud| ud.borrow::<LuaUnit>().ok().map(|u| u.0));
            Ok(unit.is_some_and(|id| units(lua).is_some_and(|u| u.is_repair_vendor(id))))
        })?,
        "RepairItemVendor" => lua.create_function(|lua, id: Option<f64>| {
            repair(lua, Some(number(id) as i32), None);
            Ok(())
        })?,
        "RepairAllItemsVendor" => lua.create_function(|lua, ()| {
            repair(lua, None, None);
            Ok(())
        })?,
        _ => return Ok(None),
    };
    Ok(Some(f))
}

/// `FUN_14047aba0`: a cost as the client's price record.
fn cost_price(c: &VendorItemCost) -> Money {
    let amount = i64::from(c.amount);
    match c.kind {
        COST_ITEM => Money { amount, exchange_item: c.id, ..Money::new(currency_type::GROUP_CURRENCY) },
        COST_CURRENCY => Money { amount, ..Money::new(c.id as i32) },
        COST_ACCOUNT_CURRENCY => Money::account(c.id as i32, amount),
        _ => Money::new(0),
    }
}

/// Credits times a vendor's multiplier; other money as it is.
fn scaled(m: Money, multiplier: f32) -> Money {
    if m.money_type != currency_type::CREDITS {
        return m;
    }
    Money { amount: (m.amount as f64 * f64::from(multiplier)) as i64, ..m }
}

/// The open vendor's multipliers, `(buy, sell)`; 1 each with none open.
fn multipliers(u: &Units) -> (f32, f32) {
    u.open_vendor().map_or((1.0, 1.0), |v| {
        let s = u.vendor_stock(v);
        (s.buy_multiplier, s.sell_multiplier)
    })
}

/// `FUN_140659eb0`: `tPriceInfo`, each price's `nAmount`, its `Game.Money` and what it is in.
fn price_info(lua: &Lua, prices: [Money; 2]) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for (n, p) in [1, 2].into_iter().zip(prices) {
        t.set(format!("nAmount{n}"), p.amount)?;
        t.set(format!("monPrice{n}"), p)?;
        if p.is_exchange_type() {
            t.set(format!("itemExchange{n}"), LuaItem::Data(p.exchange_item))?;
        } else if p.is_account_currency_type() {
            t.set(format!("eAccountCurrencyType{n}"), p.account_currency)?;
        } else if p.money_type != 0 {
            t.set(format!("eCurrencyType{n}"), p.money_type)?;
            t.set(format!("eAltType{n}"), p.alt_type)?;
        }
    }
    Ok(t)
}

/// The keys every listed entry has.
fn entry_table(lua: &Lua, id: i64, kind: u8, item: u32, stack: u32, prices: [Money; 2]) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("idUnique", id)?;
    t.set("eType", kind)?;
    t.set("idItem", item)?;
    t.set("nStackSize", stack)?;
    t.set("nStockCount", 0)?;
    t.set("idPrereq", 0)?;
    t.set("bMeetsPreq", true)?;
    t.set("idGroup", 0)?;
    t.set("bIsSpecial", false)?;
    t.set("bFutureStock", false)?;
    t.set("tPriceInfo", price_info(lua, prices)?)?;
    Ok(t)
}

/// An item's `strName` and `strIcon`, with `itemData`.
fn name_item(lua: &Lua, t: &Table, item: LuaItem) -> mlua::Result<()> {
    let item = lua.create_userdata(item)?;
    if let Some((d, id)) = def_of(lua, &Value::UserData(item.clone())) {
        let def = &d.items[&id];
        t.set("strName", crate::weasel::plain_name(d.text(def.name_text)))?;
        t.set("strIcon", def.icon.as_str())?;
    }
    t.set("itemData", item)
}

/// `Unit:GetVendorItems` (`FUN_14065a560`): the vendor's stock, less the entries hidden while their prerequisite fails.
/// An entry whose item is unknown, or of another type than an item, a spell or a currency, is left out.
fn vendor_items(lua: &Lua, unit: u32) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    let stock = u.vendor_stock(unit);
    let d = data(lua);
    for i in &stock.items {
        let meets = i.prerequisite_id == 0
            || u.check_prerequisite(u.player().unwrap_or(0), i.prerequisite_id) != Some(false);
        if !meets && i.flags & HIDE_WITHOUT_PREREQUISITE != 0 {
            continue;
        }
        let mut prices = [cost_price(&i.costs[0]), cost_price(&i.costs[1])];
        let mut stack = 1;
        match i.item_type {
            STOCK_ITEM => {
                let Some(def) = d.items.get(&i.item_id) else { continue };
                stack = def.buy_stack.max(1);
                if i.costs.iter().all(|c| c.kind == 0) {
                    prices = def.buy_prices(u.formulas()).map(|p| scaled(p, stock.buy_multiplier));
                }
            }
            STOCK_SPELL => {}
            STOCK_CURRENCY => {
                let price = Money::new(i.currency_price_type as i32);
                prices = [Money { amount: i64::from(i.currency_price_amount), ..price }, Money::new(0)];
            }
            _ => continue,
        }
        let t = entry_table(lua, i.index.into(), i.item_type, i.item_id, stack, prices)?;
        match i.item_type {
            STOCK_ITEM => name_item(lua, &t, LuaItem::Data(i.item_id))?,
            STOCK_SPELL => {
                let name = u.spells.get(i.item_id).map_or("", |s| u.spell_text(s.name_text_id));
                t.set("strName", name)?;
                t.set("strIcon", u.spells.icon(i.item_id))?;
                t.set("splData", LuaSpell(i.item_id))?;
            }
            _ => {
                let money = crate::money::currency_data(lua);
                let row = money.currencies.get(&i.item_id);
                t.set("strName", row.and_then(|r| money.texts.get(&r.text_id)).map_or("", String::as_str))?;
                t.set("strIcon", row.map_or("", |r| r.icon.as_str()))?;
            }
        }
        t.set("nStockCount", i.stock_count)?;
        t.set("idPrereq", i.prerequisite_id)?;
        t.set("bMeetsPreq", meets)?;
        t.set("idGroup", i.group_id)?;
        t.set("bIsSpecial", i.flags & IS_SPECIAL != 0)?;
        t.set("bFutureStock", i.flags & FUTURE_STOCK != 0)?;
        list.raw_push(t)?;
    }
    Ok(list)
}

/// The vendor window's `Unit` methods.
pub(crate) fn add_unit_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    m.add_method("GetVendorItems", |lua, this, ()| vendor_items(lua, this.0));
    // FUN_14065a310: the categories, each `{ idGroup, strName }`.
    m.add_method("GetVendorGroups", |lua, this, ()| {
        let list = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(list) };
        for c in u.vendor_stock(this.0).categories {
            let t = lua.create_table()?;
            t.set("idGroup", c.group_id)?;
            let name = u.dialog_data.text.as_ref().and_then(|text| text(c.name_text_id));
            t.set("strName", name.unwrap_or_default())?;
            list.raw_push(t)?;
        }
        Ok(list)
    });
    // FUN_14065b2b0: the player's buyback list, whichever unit is asked, less the entries whose item is unknown.
    m.add_method("GetBuybackItems", |lua, _, ()| {
        let list = lua.create_table()?;
        let Some(u) = units(lua) else { return Ok(list) };
        let d = data(lua);
        for b in &u.vending.borrow().buyback {
            let item = b.item_id;
            if !d.items.contains_key(&item) {
                continue;
            }
            let price = |amount: u64, kind: u8| Money { amount: amount as i64, ..Money::new(kind.into()) };
            let first = price(b.price1_amount, b.price1_currency_type);
            let prices = [first, price(b.price2_amount, b.price2_currency_type)];
            let t = entry_table(lua, b.buyback_id.into(), STOCK_ITEM, item, b.quantity, prices)?;
            name_item(lua, &t, LuaItem::Stack(item, b.quantity))?;
            list.raw_push(t)?;
        }
        Ok(list)
    });
    // FUN_14065f740: the player's damaged items, by `idLocation`, priced at their repair. PROVISIONAL: the keys are
    // the ones the addon reads.
    m.add_method("GetRepairableItems", |lua, _, ()| {
        let list = lua.create_table()?;
        for d in damaged(lua) {
            let id = d.instance.inventory_id();
            let prices = [Money::credits(d.cost as i64), Money::new(0)];
            let t = entry_table(lua, id.into(), STOCK_ITEM, d.instance.item_id, 1, prices)?;
            t.set("idLocation", id)?;
            name_item(lua, &t, LuaItem::Instance(d.instance.guid))?;
            list.raw_push(t)?;
        }
        Ok(list)
    });
}

/// Whether `def` is gear with an `itemBudgetId` that a vendor asks Elder Gems for: it goes back for less than it cost.
pub(crate) fn has_restocking_fee(def: &ItemDef, f: &openstar_rules::Formulas) -> bool {
    def.budget != 0 && def.buy_prices(f).iter().any(|p| p.money_type == ELDER_GEMS && p.amount > 0)
}

/// The item methods the vendor window reads.
pub(crate) fn add_item_methods<M: UserDataMethods<LuaItem>>(m: &mut M) {
    // FUN_14041bf80: what the open vendor asks for one of it, in the first of its currencies. PROVISIONAL: nil when
    // it has no price.
    m.add_function("GetBuyPrice", |lua, this: Value| {
        let Some((u, (d, id))) = units(lua).zip(def_of(lua, &this)) else { return Ok(None) };
        let [price, _] = d.items[&id].buy_prices(u.formulas());
        Ok((price.amount != 0).then(|| scaled(price, multipliers(&u).0)))
    });
    // FUN_14041bcc0: what the open vendor pays for one of it, credits less the repairs it needs; nil for an item that
    // does not sell.
    m.add_function("GetSellPrice", |lua, this: Value| {
        let Some((u, (d, id))) = units(lua).zip(def_of(lua, &this)) else { return Ok(None) };
        let (def, instance) = (&d.items[&id], instance_of(lua, &this));
        let (currency, amount) = def.sell_price(u.formulas());
        if amount == 0 || instance.as_ref().is_some_and(|i| !crate::item_tooltip::can_sell(def, i)) {
            return Ok(None);
        }
        let mut price = scaled(Money { amount: amount as i64, ..Money::new(currency as i32) }, multipliers(&u).1);
        if price.money_type == currency_type::CREDITS {
            let repair = instance.map_or(0, |i| crate::repair::cost(&u, &d, def, &i));
            price.amount = (price.amount - repair as i64).max(0);
        }
        Ok(Some(price))
    });
    // FUN_14041b0f0: in copper, 0 for anything but one of the player's items.
    m.add_function("GetRepairCost", |lua, this: Value| {
        let Some((u, (d, id))) = units(lua).zip(def_of(lua, &this)) else { return Ok(0.0) };
        Ok(instance_of(lua, &this).map_or(0.0, |i| crate::repair::cost(&u, &d, &d.items[&id], &i) as f64))
    });
    // FUN_140418060: how many the player has in the inventory and the supply satchel.
    m.add_function("GetBackpackCount", |lua, this: Value| {
        Ok(units(lua).zip(item_id_of(lua, &this)).map_or(0, |(u, id)| u.item_count(0x2, id)))
    });
    // FUN_140419b30: one of the player's items has it only until its return window is over.
    m.add_function("HasRestockingFee", |lua, this: Value| {
        let Some((u, (d, id))) = units(lua).zip(def_of(lua, &this)) else { return Ok(false) };
        let def = &d.items[&id];
        let returnable = instance_of(lua, &this).is_none_or(|i| i.return_left_ms(u.clock()) != 0);
        Ok(returnable && has_restocking_fee(def, u.formulas()))
    });
    // FUN_14041cd30: the minutes and seconds left of the return window; nothing for an item that is not the player's.
    m.add_function("GetReturnTimeRemaining", |lua, this: Value| {
        let Some((u, i)) = units(lua).zip(instance_of(lua, &this)) else { return Ok(MultiValue::new()) };
        let secs = i.return_left_ms(u.clock()) / 1000;
        Ok(MultiValue::from_iter([secs / 60, secs % 60].map(|n| Value::Number(n.into()))))
    });
}
