//! `Game.CommodityOrder`, the Commodities Exchange's buy and sell orders (`spec/protocol/_STRUCTS.md`
//! `CommodityOrderRecord`), the `CommodityOrder` library's `newBuyOrder` / `newSellOrder`, and the player's posted
//! orders from 0x064C OwnedCommodityOrders.
//!
//! An order is the 0x38-byte record (`+0x00` order id, `+0x08` item id, `+0x0c` count, `+0x10` price per unit,
//! `+0x18` reserve price per unit, `+0x20` is-buy, `+0x24` force-immediate, `+0x28` list time and `+0x30`
//! expiration, both `FILETIME`s) behind a reference-counted object (`FUN_140433640` wraps one). An order is posted
//! once it has an order id.
//!
//! - `CommodityOrder.newBuyOrder(item)` / `newSellOrder(item)` (`0x1406a0a30` / `0x1406a0a40` -> `FUN_1406a0940`):
//!   the item is an `Item` or an item id (`FUN_140417bf0`; anything else raises "Item or item id expected, got
//!   ..."); the order has count 1, both prices 1 and nothing else set.
//! - 0x064C OwnedCommodityOrders (`FUN_14042b610`) fires `OwnedCommodityOrders(arOrders)`, one new object per
//!   record, in wire order.
//!
//! The class (`table 0x140c5d370`): `__eq` (`FUN_14069ffe0`: two unposted orders compare their whole record,
//! others their order ids), `GetItem` (`FUN_1406a0a50`, the item's data, nil for an unknown item), `GetCount`
//! (`FUN_1406a0ad0`), `GetPricePerUnit` (`FUN_1406a0b50`, credits), `IsBuy` / `IsForceImmediate` (`FUN_1406a0c50` /
//! `FUN_1406a0cd0`), `GetListTime` / `GetExpirationTime` (`FUN_1406a0d50` / `FUN_1406a0dc0`: a `Time`, nil while
//! unposted), `GetTax` (`FUN_1406a0e30`: nil once posted; for a buy order `FUN_1403e0290`, the reserve price times
//! the count times `GameFormula` 0x46a `datafloat0` (0.02 without the row), at least its `dataint0` (500); 0 for a
//! sell order), `SetCount` (`FUN_1406a0ec0`: false once posted; 1..`GameFormula` 0x439 `dataint02` (200 without the
//! row), else "count must be between 1 and N" for argument 2), `SetPrices` (`FUN_1406a0fe0`: false once posted or
//! without a `Money`; credits only, above 0, else an argument error; sets both prices), `SetForceImmediate`
//! (`FUN_1406a10e0`: false once posted, else sets the flag to the argument's truth), `IsPosted` (`FUN_1406a11a0`),
//! `CanPost` (`FUN_1406a1200` -> `FUN_1406a04f0`: unposted, a count from 1 to the cap and a price above 0) and
//! `Cancel` (`FUN_1406a1270`: 0x0093 with the order id, item and side; "Error canceling: commodity order is not
//! posted" for an unposted one). `CommodityOrder.is` (`FUN_1406a00b0`) tells one apart.
//!
//! Not yet: posting (the `MarketplaceCommoditiesSubmit` action-confirm button sends 0x06DA), 0x06DB's result,
//! 0x024A / 0x024B, and `GetReservePricePerUnit`, which the class table at `0x140c5d370` does not list.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, UserData, UserDataMethods, Value};
use openstar_wire::{CancelCommodityOrder, CommodityOrderRecord};

use crate::catalog::CatalogLib;
use crate::item::LuaItem;
use crate::money::Money;
use crate::unit::{units, ClientRequest, Units};
use crate::wall_clock::LuaTime;

/// `GameFormula.tbl` row whose `dataint02` caps an order's count (`FUN_1406a04f0`, `FUN_1406a0ec0`).
pub const MAX_COUNT_FORMULA: u32 = 0x439;
/// The cap without the row.
pub const MAX_COUNT_FALLBACK: u32 = 200;
/// `GameFormula.tbl` row of a buy order's tax: `datafloat0` the rate, `dataint0` the minimum (`FUN_1403e0290`).
pub const TAX_FORMULA: u32 = 0x46a;

/// One order: the wire record.
pub type CommodityOrder = CommodityOrderRecord;

/// A `Game.CommodityOrder`: its own copy of the record.
#[derive(Debug, Clone)]
pub struct LuaCommodityOrder(pub Rc<RefCell<CommodityOrder>>);

impl LuaCommodityOrder {
    fn new(order: CommodityOrder) -> Self {
        LuaCommodityOrder(Rc::new(RefCell::new(order)))
    }
}

/// `FUN_1406a0940`: a new unposted order.
pub fn new_order(item_id: u32, is_buy: bool) -> CommodityOrder {
    CommodityOrder { item_id, count: 1, price_per_unit: 1, reserve_price_per_unit: 1, is_buy, ..Default::default() }
}

/// The count cap (`FUN_1406a04f0`).
fn max_count(u: Option<&Units>) -> u32 {
    u.map_or(MAX_COUNT_FALLBACK, |u| u.formulas().int(MAX_COUNT_FORMULA, 2, MAX_COUNT_FALLBACK))
}

/// `FUN_1406a04f0`.
pub fn can_post(order: &CommodityOrder, max_count: u32) -> bool {
    order.order_id == 0 && (1..=max_count).contains(&order.count) && order.price_per_unit as i64 > 0
}

/// `FUN_1403e0290`: a buy order's tax, the reserve price times the count at the formula's rate, at least its minimum.
pub fn buy_tax(units: Option<&Units>, reserve_price: u64, count: u32) -> i64 {
    let (minimum, rate) = units.map_or((500, 0.02), |u| {
        let f = u.formulas();
        (f.int(TAX_FORMULA, 0, 500) as i32 as i64, f.float(TAX_FORMULA, 0, 0.02))
    });
    let tax = ((count as u64).wrapping_mul(reserve_price) as i64 as f32 * rate) as i64;
    tax.max(minimum)
}

/// `FUN_14069ffe0`.
fn orders_equal(a: &CommodityOrder, b: &CommodityOrder) -> bool {
    if a.order_id == 0 && b.order_id == 0 { a == b } else { a.order_id == b.order_id }
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

impl UserData for LuaCommodityOrder {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let order = |v: &Value| match v {
                Value::UserData(ud) => ud.borrow::<LuaCommodityOrder>().ok().map(|o| o.0.borrow().clone()),
                _ => None,
            };
            Ok(matches!((order(&a), order(&b)), (Some(a), Some(b)) if orders_equal(&a, &b)))
        });
        m.add_method("GetItem", |lua, this, ()| {
            let id = this.0.borrow().item_id;
            Ok(crate::item::data(lua).items.contains_key(&id).then_some(LuaItem::Data(id)))
        });
        m.add_method("GetCount", |_, this, ()| Ok(this.0.borrow().count as i32));
        m.add_method("GetPricePerUnit", |_, this, ()| Ok(Money::credits(this.0.borrow().price_per_unit as i64)));
        m.add_method("IsBuy", |_, this, ()| Ok(this.0.borrow().is_buy));
        m.add_method("IsForceImmediate", |_, this, ()| Ok(this.0.borrow().force_immediate));
        m.add_method("GetListTime", |_, this, ()| {
            let o = this.0.borrow();
            Ok((o.order_id != 0).then_some(LuaTime(o.list_time_filetime)))
        });
        m.add_method("GetExpirationTime", |_, this, ()| {
            let o = this.0.borrow();
            Ok((o.order_id != 0).then_some(LuaTime(o.expiration_filetime)))
        });
        m.add_method("GetTax", |lua, this, ()| {
            let o = this.0.borrow().clone();
            if o.order_id != 0 {
                return Ok(None);
            }
            let u = units(lua);
            let tax = if o.is_buy { buy_tax(u.as_deref(), o.reserve_price_per_unit, o.count) } else { 0 };
            Ok(Some(Money::credits(tax)))
        });
        m.add_method("SetCount", |lua, this, count: Value| {
            if this.0.borrow().order_id != 0 {
                return Ok(false);
            }
            let max = max_count(units(lua).as_deref());
            let n = crate::chat::check_integer(&count, 2, "SetCount")? as i32;
            if n < 1 || n as u32 > max {
                return Err(mlua::Error::runtime(format!(
                    "bad argument #2 to 'SetCount' (count must be between 1 and {max})"
                )));
            }
            this.0.borrow_mut().count = n as u32;
            Ok(true)
        });
        m.add_method("SetPrices", |_, this, price: Value| {
            if this.0.borrow().order_id != 0 {
                return Ok(false);
            }
            let Some(money) = crate::money::money_of(&price) else { return Ok(false) };
            if money.money_type != crate::money::currency_type::CREDITS {
                return Err(mlua::Error::runtime("bad argument #2 to 'SetPrices' (price must be in credits)"));
            }
            if money.amount < 1 {
                return Err(mlua::Error::runtime("bad argument #2 to 'SetPrices' (price must be greater than zero)"));
            }
            let mut o = this.0.borrow_mut();
            o.price_per_unit = money.amount as u64;
            o.reserve_price_per_unit = money.amount as u64;
            Ok(true)
        });
        m.add_method("SetForceImmediate", |_, this, on: Value| {
            if this.0.borrow().order_id != 0 {
                return Ok(false);
            }
            this.0.borrow_mut().force_immediate = truthy(&on);
            Ok(true)
        });
        m.add_method("IsPosted", |_, this, ()| Ok(this.0.borrow().order_id != 0));
        m.add_method("CanPost", |lua, this, ()| Ok(can_post(&this.0.borrow(), max_count(units(lua).as_deref()))));
        m.add_method("Cancel", |lua, this, ()| {
            let o = this.0.borrow().clone();
            if o.order_id == 0 {
                return Err(mlua::Error::runtime("Error canceling: commodity order is not posted"));
            }
            if let Some(u) = units(lua) {
                u.push_request(ClientRequest::CancelCommodityOrder(CancelCommodityOrder {
                    order_id: o.order_id,
                    item_id: o.item_id,
                    is_buy: o.is_buy,
                }));
            }
            Ok(())
        });
    }
}

/// `FUN_1406a0940`: the order for `item`, an `Item` or an item id the item data knows.
fn new_for(lua: &Lua, item: Value, is_buy: bool, name: &str) -> mlua::Result<LuaCommodityOrder> {
    let id = crate::item::item_id_of(lua, &item).filter(|id| crate::item::data(lua).items.contains_key(id));
    let Some(id) = id else {
        let got = match item {
            Value::Nil => "no value",
            Value::Integer(_) | Value::Number(_) => "number",
            _ => item.type_name(),
        };
        return Err(mlua::Error::runtime(format!(
            "bad argument #1 to '{name}' (Item or item id expected, got {got})"
        )));
    };
    Ok(LuaCommodityOrder::new(new_order(id, is_buy)))
}

/// The `CommodityOrder` library's natives on its catalogue entry.
pub(crate) fn add_natives(lib: CatalogLib) -> CatalogLib {
    lib.native("newBuyOrder", |lua| lua.create_function(|lua, item: Value| new_for(lua, item, true, "newBuyOrder")))
        .native("newSellOrder", |lua| {
            lua.create_function(|lua, item: Value| new_for(lua, item, false, "newSellOrder"))
        })
}

/// A posted order as an event argument: a new object over its own copy (`FUN_14042b610`).
pub(crate) fn order_value(lua: &Lua, order: CommodityOrder) -> mlua::Result<Value> {
    Ok(Value::UserData(lua.create_userdata(LuaCommodityOrder::new(order))?))
}

impl Units {
    /// 0x064C OwnedCommodityOrders (`FUN_14042b610`).
    pub(crate) fn owned_commodity_orders(&self, orders: &[CommodityOrderRecord]) {
        let list = orders.iter().map(|o| crate::ui_event::EventArg::CommodityOrder(Box::new(o.clone()))).collect();
        self.fire("OwnedCommodityOrders", vec![crate::ui_event::EventArg::List(list)]);
    }
}
