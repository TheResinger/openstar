//! `CREDDExchangeLib` (preloaded): the C.R.E.D.D. exchange, so far the request for its prices and the player's
//! orders, the history request and the cancel request; and `Game.CREDDExchangeOrder`, with the `CREDDExchangeOrder`
//! library's `newBuyOrder` / `newSellOrder`.
//!
//! `RequestExchangeInfo` (`FUN_1407123c0`) sends the empty 0x0269 through `FUN_1403f4900(DAT_140c65898, 0x269, ..)`
//! unless the game mode (`*(int *)(DAT_140c635f0 + 0x1708)`, from `-gmode`) is not 0; Openstar is the West build
//! (mode 0), so it always sends (`spec/protocol/0x0269-RequestCREDDExchangeInfo.md`). It returns nothing.
//!
//! `GetCREDDHistory` (`FUN_140712490`) sends the empty 0x03E7 (`spec/protocol/0x03E7-RequestCREDDHistory.md`), in mode 0
//! too, when the exchange manager's send limit at `+0x16c` allows it: the constructor (`FUN_140003970`) gives it
//! 1000 ms windows of 5 sends, reset after 5000 ms, begun 5000 ms before the clock (a window begun within the reset
//! time keeps the count, so a burst of 5 is followed by one a second). The limit is made here on the first call,
//! which behaves the same as one made earlier: either way the first call starts a new window. It returns nothing.
//!
//! `CancelOrder(order)` (`FUN_140712400`) sends 0x0267 `{0, 0, order id}` (`spec/protocol/0x0267-CancelCREDDOrder.md`)
//! when its argument is a `Game.CREDDExchangeOrder` and the same limit (`FUN_1400a7fd0` on `+0x16c`) allows it. It
//! does not check that the order is posted (the stock `MarketplaceListings` does, through `IsPosted`). It returns
//! nothing.
//!
//! An order is the 0x28-byte record behind the object (`FUN_1404341e0` copies it into a new one): `+0x00` the order
//! id, `+0x08` the price in credits, `+0x10` is-buy, `+0x18` the list time and `+0x20` the expiration, both
//! `FILETIME`s. It is posted once it has an id. `newBuyOrder` / `newSellOrder` (`FUN_1406f1e00` / `FUN_1406f1e50`)
//! make an empty one with only the side set. The class (`FUN_1406f1c70`): `__eq` (`FUN_1406f25f0`: two unposted
//! orders compare the whole record, others their ids), `GetPrice` (`FUN_1406f1e90`, credits), `IsBuy`
//! (`FUN_1406f1fa0`), `GetListTime` / `GetExpirationTime` (`FUN_1406f2030` / `FUN_1406f20a0`: a `Time`, nil while
//! unposted), `SetPrice` (`FUN_1406f2120`: false once posted or without a `Money`; credits above 0, else an argument
//! error), `IsPosted` (`FUN_1406f2230`), `CanPost` (`FUN_1406f22b0`: unposted with a price above 0), and `Post` /
//! `Cancel` (`FUN_1406f2330` / `FUN_1406f23c0`), which in this build only raise their errors ("Error posting: CREDD
//! exchange order is already posted", "Error posting: invalid CREDD exchange order", "Error canceling: CREDD exchange
//! order is not posted") and send nothing. `CREDDExchangeOrder.is` (`FUN_1406f2430`) tells one apart. Most of them
//! also check for game mode 0, which Openstar always is.
//!
//! Not yet: the exchange's replies (0x026A and the others), which carry the player's orders.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, Table, UserData, UserDataMethods, Value};

use crate::catalog::CatalogLib;
use crate::module::ApiModule;
use crate::money::Money;
use crate::reward_rotation::SendLimit;
use crate::unit::{units, ClientRequest, Units};
use crate::wall_clock::LuaTime;

/// One C.R.E.D.D. exchange order: the client's 0x28-byte record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CreddOrder {
    /// `+0x00`; 0 until posted.
    pub order_id: u64,
    /// `+0x08`, credits.
    pub price: i64,
    /// `+0x10`.
    pub is_buy: bool,
    /// `+0x18`, a `FILETIME`.
    pub list_time: u64,
    /// `+0x20`, a `FILETIME`.
    pub expiration_time: u64,
}

impl CreddOrder {
    pub fn is_posted(&self) -> bool {
        self.order_id != 0
    }

    /// `FUN_1406f22b0`.
    pub fn can_post(&self) -> bool {
        !self.is_posted() && self.price > 0
    }
}

/// `FUN_1406f25f0`.
fn orders_equal(a: &CreddOrder, b: &CreddOrder) -> bool {
    if !a.is_posted() && !b.is_posted() { a == b } else { a.order_id == b.order_id }
}

/// A `Game.CREDDExchangeOrder`: its own copy of the record.
#[derive(Debug, Clone)]
pub struct LuaCreddOrder(pub Rc<RefCell<CreddOrder>>);

impl LuaCreddOrder {
    pub fn new(order: CreddOrder) -> Self {
        LuaCreddOrder(Rc::new(RefCell::new(order)))
    }
}

fn order_of(v: &Value) -> Option<CreddOrder> {
    match v {
        Value::UserData(ud) => ud.borrow::<LuaCreddOrder>().ok().map(|o| *o.0.borrow()),
        _ => None,
    }
}

impl UserData for LuaCreddOrder {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((order_of(&a), order_of(&b)), (Some(a), Some(b)) if orders_equal(&a, &b)))
        });
        m.add_method("GetPrice", |_, this, ()| Ok(Money::credits(this.0.borrow().price)));
        m.add_method("IsBuy", |_, this, ()| Ok(this.0.borrow().is_buy));
        m.add_method("GetListTime", |_, this, ()| {
            let o = this.0.borrow();
            Ok(o.is_posted().then_some(LuaTime(o.list_time)))
        });
        m.add_method("GetExpirationTime", |_, this, ()| {
            let o = this.0.borrow();
            Ok(o.is_posted().then_some(LuaTime(o.expiration_time)))
        });
        m.add_method("SetPrice", |_, this, price: Value| {
            if this.0.borrow().is_posted() {
                return Ok(false);
            }
            let Some(money) = crate::money::money_of(&price) else { return Ok(false) };
            if money.money_type != crate::money::currency_type::CREDITS {
                return Err(mlua::Error::runtime("bad argument #2 to 'SetPrice' (price must be in credits)"));
            }
            if money.amount < 1 {
                return Err(mlua::Error::runtime("bad argument #2 to 'SetPrice' (price must be greater than zero)"));
            }
            this.0.borrow_mut().price = money.amount;
            Ok(true)
        });
        m.add_method("IsPosted", |_, this, ()| Ok(this.0.borrow().is_posted()));
        m.add_method("CanPost", |_, this, ()| Ok(this.0.borrow().can_post()));
        m.add_method("Post", |_, this, ()| {
            let o = *this.0.borrow();
            if o.is_posted() {
                return Err(mlua::Error::runtime("Error posting: CREDD exchange order is already posted"));
            }
            if o.price < 1 {
                return Err(mlua::Error::runtime("Error posting: invalid CREDD exchange order"));
            }
            Ok(())
        });
        m.add_method("Cancel", |_, this, ()| {
            if !this.0.borrow().is_posted() {
                return Err(mlua::Error::runtime("Error canceling: CREDD exchange order is not posted"));
            }
            Ok(())
        });
    }
}

/// The `CREDDExchangeOrder` library's constructors on its catalogue entry (its `is` comes from `catalog`).
pub(crate) fn add_order_natives(lib: CatalogLib) -> CatalogLib {
    lib.native("newBuyOrder", |lua| {
        lua.create_function(|_, ()| Ok(LuaCreddOrder::new(CreddOrder { is_buy: true, ..CreddOrder::default() })))
    })
    .native("newSellOrder", |lua| lua.create_function(|_, ()| Ok(LuaCreddOrder::new(CreddOrder::default()))))
}

impl Units {
    /// The exchange manager's send limit at `+0x16c` (`FUN_1400a7fd0`), made on first use.
    fn credd_send_allowed(&self) -> bool {
        let now = self.clock();
        let mut limit = self.credd_send_limit.get().unwrap_or_else(|| SendLimit::with(now, 5000, 5, 1000));
        let allowed = limit.allow(now);
        self.credd_send_limit.set(Some(limit));
        allowed
    }
}

/// `CREDDExchangeLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CreddExchangeLib;

impl ApiModule for CreddExchangeLib {
    fn name(&self) -> &'static str {
        "CREDDExchangeLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CREDDExchangeLib")?;
        t.set(
            "RequestExchangeInfo",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestCreddExchangeInfo(openstar_wire::RequestCREDDExchangeInfo {}));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "GetCREDDHistory",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    if u.credd_send_allowed() {
                        u.push_request(ClientRequest::RequestCreddHistory(openstar_wire::RequestCREDDHistory {}));
                    }
                }
                Ok(())
            })?,
        )?;
        t.set(
            "CancelOrder",
            lua.create_function(|lua, order: Value| {
                if let (Some(order), Some(u)) = (order_of(&order), units(lua)) {
                    if u.credd_send_allowed() {
                        u.push_request(ClientRequest::CancelCreddOrder(openstar_wire::CancelCREDDOrder {
                            unknown_0: 0,
                            unknown_8: 0,
                            order_id: order.order_id,
                        }));
                    }
                }
                Ok(())
            })?,
        )?;
        Ok(t)
    }
}
