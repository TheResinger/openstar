//! `Money` (preloaded, `FUN_140500a10`) and the `Game.Money` userdata, and the local player's wallet they read.
//!
//! A `Game.Money` is 0x18 bytes: the amount (`+0x00`, i64), the money type (`+0x08`, a `CodeEnumCurrencyType`), the
//! alt type (`+0x0c`, a `CodeEnumGroupCurrencyType`), an exchange item (`+0x10`, an item id) and an account currency
//! (`+0x14`, a `CodeEnumAccountCurrency`). Type 15 (`GroupCurrency`) means "one of the last three": war coins
//! (alt type 1), an item, or an account currency.
//!
//! How an amount splits into denominations (`FUN_140503600`): credits have four, copper to platinum (1, 100,
//! 10 000 and 1 000 000 copper); every other currency has one, worth 1, named and drawn from its `CurrencyType.tbl`
//! or `AccountCurrencyType.tbl` row. Those rows and the strings come from the game data through [`CurrencyData`].
//!
//! The wallet (`world + 0x15f0`, `mgr + 0xd0`) is kept in [`Units`]: 0x025E CharacterInitialize and 0x0919
//! PlayerCounterUpdate set the character's currencies, 0x0966 AccountCurrencyList and 0x0967 AccountCurrencyUpdate
//! the account's, 0x096F AccountWeeklyOmnibits the OmniBits of the week.
//!
//! Not here: `AddToTooltip` / `AppendToTooltip` (tooltip windows), and an exchange item's denomination, name and
//! count (the item's icon and name, and how many the player holds).

use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::AnyMessage;

use crate::item::{self, LuaItem};
use crate::module::ApiModule;
use crate::ui_throttle::Throttled;
use crate::unit::{units, Units};

/// `Money.CodeEnumCurrencyType`.
pub mod currency_type {
    pub const CREDITS: i32 = 1;
    pub const GROUP_CURRENCY: i32 = 15;
}

/// `Money.CodeEnumGroupCurrencyType.WarCoins`.
pub const WAR_COINS: i32 = 1;

/// The value of a getter on something that is not a `Game.Money` (`0x7fffffff`, e.g. `FUN_140501db0`).
const NOT_MONEY: i32 = i32::MAX;

/// `LocalizedText` ids `FUN_140503600` and `FUN_140505290` use.
pub mod text {
    /// Copper, Silver, Gold, Platinum.
    pub const DENOMINATIONS: [u32; 4] = [0x9aca8, 0x9aca9, 0x9acaa, 0x9acab];
    /// "War Coin".
    pub const WAR_COIN: u32 = 0x8054f;
    /// "$c(denomination) $(denomination.name)": one denomination of a money string.
    pub const DENOMINATION_FORMAT: u32 = 0xa6d4f;
    /// ", ": between denominations.
    pub const SEPARATOR: u32 = 0xa6d50;
    /// Every fixed id, for the host to look up.
    pub const ALL: [u32; 7] = [
        DENOMINATIONS[0],
        DENOMINATIONS[1],
        DENOMINATIONS[2],
        DENOMINATIONS[3],
        WAR_COIN,
        DENOMINATION_FORMAT,
        SEPARATOR,
    ];
}

/// The sprites of the credit denominations and of war coins (`FUN_140503600`).
const CREDIT_SPRITES: [&str; 4] = ["sprCashCopper", "sprCashSilver", "sprCashGold", "sprCashPlatinum"];
const WAR_COIN_SPRITE: &str = "Icon_Windows_UI_CRB_Coin_War";

/// A `CurrencyType.tbl` or `AccountCurrencyType.tbl` row, as the denominations read it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurrencyRow {
    /// `localizedTextId`.
    pub text_id: u32,
    /// `iconName`.
    pub icon: String,
    /// `capAmount` (`CurrencyType.tbl` only; row `+ 0x20`).
    pub cap: u64,
}

/// What the money strings and denominations read of the game data.
#[derive(Debug, Clone, Default)]
pub struct CurrencyData {
    /// `CurrencyType.tbl` by id (`FUN_1401fa4a0`).
    pub currencies: HashMap<u32, CurrencyRow>,
    /// `AccountCurrencyType.tbl` by id (`FUN_140505820`, `FUN_1405057d0`).
    pub account_currencies: HashMap<u32, CurrencyRow>,
    /// The `LocalizedText` strings: [`text::ALL`] and the rows' `localizedTextId`s.
    pub texts: HashMap<u32, String>,
}

impl CurrencyData {
    /// The text ids the host should fill [`CurrencyData::texts`] with.
    pub fn text_ids(&self) -> Vec<u32> {
        let rows = self.currencies.values().chain(self.account_currencies.values());
        text::ALL.iter().copied().chain(rows.map(|r| r.text_id)).collect()
    }

    /// A string, "" when unknown (`FUN_14034bdd0` returns an empty string for a missing id).
    fn text(&self, id: u32) -> &str {
        self.texts.get(&id).map_or("", String::as_str)
    }
}

/// One denomination (`FUN_140503600`, 0x58 bytes from `+0x28`).
#[derive(Debug, Clone, PartialEq)]
pub struct Denomination {
    /// `+0x28`: what one of it is worth.
    pub rate: i32,
    /// `+0x2c`: the digits a cash window leaves for it.
    pub text_width: i32,
    /// `+0x50`: the most of it a cash window takes.
    pub cap: u64,
    pub sprite: String,
    pub name: String,
}

fn row(rows: &HashMap<u32, CurrencyRow>, id: i32) -> Option<&CurrencyRow> {
    u32::try_from(id).ok().and_then(|id| rows.get(&id))
}

/// A `Game.Money`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Money {
    pub amount: i64,
    pub money_type: i32,
    pub alt_type: i32,
    pub exchange_item: u32,
    pub account_currency: i32,
}

impl Money {
    /// `Money.new(eType)`: an empty amount of `eType` (1, credits, by default).
    pub fn new(money_type: i32) -> Money {
        Money { money_type, ..Money::default() }
    }

    /// Credits, in copper.
    pub fn credits(amount: i64) -> Money {
        Money { amount, ..Money::new(currency_type::CREDITS) }
    }

    /// An account currency (`SetAccountCurrencyType`).
    pub fn account(currency: i32, amount: i64) -> Money {
        Money { amount, money_type: currency_type::GROUP_CURRENCY, account_currency: currency, ..Money::default() }
    }

    /// `IsAltType` (`FUN_140502f90`).
    pub fn is_alt_type(&self) -> bool {
        self.money_type == currency_type::GROUP_CURRENCY && self.exchange_item == 0 && self.alt_type != 0
    }

    /// `IsExchangeType` (`FUN_140503010`).
    pub fn is_exchange_type(&self) -> bool {
        self.money_type == currency_type::GROUP_CURRENCY && self.exchange_item != 0
    }

    /// `IsAccountCurrencyType` (`FUN_140503080`).
    pub fn is_account_currency_type(&self) -> bool {
        self.money_type == currency_type::GROUP_CURRENCY
            && self.exchange_item == 0
            && self.alt_type == 0
            && self.account_currency != 0
    }

    /// The denominations, smallest first (`FUN_140503600`). Empty when the currency is unknown, or an item.
    pub fn denominations(&self, data: &CurrencyData) -> Vec<Denomination> {
        let single = |sprite: &str, name: &str, cap: u64| {
            vec![Denomination { rate: 1, text_width: 6, cap, sprite: sprite.to_owned(), name: name.to_owned() }]
        };
        if self.money_type == currency_type::CREDITS {
            let rates = [1, 100, 10_000, 1_000_000];
            let widths = [3, 3, 3, 4];
            let caps = [99, 99, 99, 0x7fff_ffff];
            return (0..4)
                .map(|i| Denomination {
                    rate: rates[i],
                    text_width: widths[i],
                    cap: caps[i],
                    sprite: CREDIT_SPRITES[i].to_owned(),
                    name: data.text(text::DENOMINATIONS[i]).to_owned(),
                })
                .collect();
        }
        if self.money_type == currency_type::GROUP_CURRENCY {
            if self.alt_type == WAR_COINS {
                return single(WAR_COIN_SPRITE, data.text(text::WAR_COIN), 0x7fff_ffff);
            }
            if self.exchange_item != 0 {
                // An item's icon and name (`FUN_1402096e0`): items are not modelled.
                return Vec::new();
            }
            if self.account_currency != 0 {
                // A missing row still gives a denomination, with no icon or name.
                let r = row(&data.account_currencies, self.account_currency).cloned().unwrap_or_default();
                return single(&r.icon, data.text(r.text_id), 0x7fff_ffff);
            }
        }
        match row(&data.currencies, self.money_type) {
            Some(r) => single(&r.icon, data.text(r.text_id), r.cap),
            None => Vec::new(),
        }
    }

    /// How many of each denomination the amount makes, smallest first (`FUN_140503ca0`): the largest takes what
    /// it can and passes on the rest. The client asserts and leaves them all 0 unless the smallest is worth 1 and
    /// each is worth more than the one before.
    pub fn split(&self, denoms: &[Denomination]) -> Vec<u64> {
        let mut counts = vec![0; denoms.len()];
        let ordered = denoms.first().is_some_and(|d| d.rate == 1) && denoms.windows(2).all(|w| w[1].rate > w[0].rate);
        if !ordered {
            return counts;
        }
        let mut rest = self.amount as u64;
        for (i, d) in denoms.iter().enumerate().rev() {
            if d.rate > 0 {
                counts[i] = rest / d.rate as u64;
                rest %= d.rate as u64;
            }
        }
        counts
    }

    /// `GetMoneyString(bSkipZero)` (`FUN_140501a20` -> `FUN_140505290`): each denomination, largest first, as
    /// "<count> <name>", joined by ", "; with `skip_zero` (the default) those it has none of are left out.
    /// PROVISIONAL: `$c(...)` is written as plain digits; how the client's text formatter groups them is not read.
    pub fn money_string(&self, data: &CurrencyData, skip_zero: bool) -> String {
        let denoms = self.denominations(data);
        let counts = self.split(&denoms);
        let mut out = String::new();
        for (d, &n) in denoms.iter().zip(&counts).rev() {
            if skip_zero && n == 0 {
                continue;
            }
            if !out.is_empty() {
                out.push_str(data.texts.get(&text::SEPARATOR).map_or(", ", String::as_str));
            }
            let n = n.min(i32::MAX as u64);
            out.push_str(&format!("{n} {}", d.name));
        }
        out
    }

    /// `GetTypeString` (`FUN_140501c00`): the currency's name, `None` when there is none.
    pub fn type_string(&self, data: &CurrencyData) -> Option<String> {
        let id = if self.money_type == currency_type::GROUP_CURRENCY && self.exchange_item != 0 {
            // The item's name: items are not modelled.
            return None;
        } else if self.money_type == currency_type::GROUP_CURRENCY && self.alt_type == WAR_COINS {
            text::WAR_COIN
        } else if self.money_type == currency_type::GROUP_CURRENCY && self.account_currency != 0 {
            data.account_currencies.get(&(self.account_currency as u32)).map_or(0, |r| r.text_id)
        } else {
            u32::try_from(self.money_type).ok().and_then(|t| data.currencies.get(&t))?.text_id
        };
        data.texts.get(&id).cloned()
    }

    /// `CanAfford` (`FUN_140503100`): whether the wallet holds at least the amount. Items count as none held;
    /// war coins need a group entry the client has (not modelled), so they are never affordable.
    pub fn can_afford(&self, wallet: &Wallet) -> bool {
        let held = if self.money_type == currency_type::GROUP_CURRENCY {
            if self.exchange_item != 0 {
                0
            } else if self.alt_type == WAR_COINS {
                return false;
            } else if self.account_currency != 0 {
                wallet.account_currency(self.account_currency)
            } else {
                wallet.currency(self.money_type)
            }
        } else {
            wallet.currency(self.money_type)
        };
        held as i64 >= self.amount
    }
}

/// The local player's currencies.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Wallet {
    /// `world + 0x15f0 + type * 8`, types 1..=15.
    currencies: [u64; 16],
    /// `mgr + 0xd0 + type * 8`, `AccountCurrencyType` 1..=18; each bound account item of one counts 1 (`account_inventory`).
    account: [u64; 19],
    /// `mgr + 0x168`: the OmniBits the account has earned this week (0x096F).
    pub weekly_omnibits: u32,
    /// `world + 0x1670`: the remaining cash-trade allowance (0x025E `+0x88`, 0x0919 type 30).
    pub trade_limit: u64,
}

impl Wallet {
    /// What the character holds of a `CodeEnumCurrencyType` 1..=14 (`GameLib.GetPlayerCurrency`); 0 otherwise.
    pub fn currency(&self, money_type: i32) -> u64 {
        match money_type {
            1..=14 => self.currencies[money_type as usize],
            _ => 0,
        }
    }

    /// `FUN_140006000` / `FUN_140004c40`: a bound account item of an account currency 1..=18 counts one more or
    /// one less of it.
    pub(crate) fn count_account_item(&mut self, currency: u32, add: bool) {
        if let Some(slot) = self.account.get_mut(currency as usize).filter(|_| currency != 0) {
            *slot = if add { slot.wrapping_add(1) } else { slot.wrapping_sub(1) };
        }
    }

    /// What the account holds of an account currency 1..=18; 0 otherwise.
    pub fn account_currency(&self, currency: i32) -> u64 {
        match currency {
            1..=18 => self.account[currency as usize],
            _ => 0,
        }
    }
}

impl Units {
    /// The local player's wallet.
    pub fn wallet(&self) -> Wallet {
        self.wallet.borrow().clone()
    }

    /// 0x025E `currency_totals` (`+0x10..+0x87` -> `world + 0x15f8..`): types 1..=15.
    pub(crate) fn set_currency_totals(&self, totals: &[u64; 15]) {
        self.wallet.borrow_mut().currencies[1..].copy_from_slice(totals);
    }

    /// 0x025E `money_trade_limit` (`+0x88` -> `world + 0x1670`).
    pub(crate) fn set_trade_limit(&self, limit: u64) {
        self.wallet.borrow_mut().trade_limit = limit;
    }

    /// The account's currencies as they arrive before the world (0x0966, 0x0967), without the in-game event.
    /// Returns whether `msg` was one.
    pub(crate) fn apply_pregame_wallet(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::AccountCurrencyUpdate(m) => {
                if (4..19).contains(&m.currency_type) {
                    self.wallet.borrow_mut().account[usize::from(m.currency_type)] = m.total;
                }
                true
            }
            AnyMessage::AccountWeeklyOmnibits(m) => {
                self.wallet.borrow_mut().weekly_omnibits = m.earned;
                true
            }
            AnyMessage::AccountCurrencyList(_) => self.apply_wallet(msg),
            _ => false,
        }
    }

    /// Applies `msg` if it is a currency message; returns whether it was one.
    pub(crate) fn apply_wallet(&self, msg: &AnyMessage) -> bool {
        match msg {
            // FUN_1403c70e0 (spec 0x0919): types 0..13 are currencies 1..14 (FUN_1403b5730); 29 is the Wake Here
            // cooldown (`world + 0x1b58`), 30 the cash-trade allowance (`world + 0x1670`). The rest feed systems not
            // modelled here.
            AnyMessage::PlayerCounterUpdate(m) => match m.r#type {
                t @ 0..=13 => {
                    self.wallet.borrow_mut().currencies[usize::from(t) + 1] = m.value;
                    self.request_event(Throttled::PlayerCurrencyChanged);
                }
                29 => self.set_wake_here_cooldown(m.value as u32),
                30 => {
                    self.set_trade_limit(m.value);
                    self.request_event(Throttled::MoneyTradeLimitChanged);
                }
                _ => {}
            },
            // FUN_140005600: slots 4..18 are zeroed, then each entry in that range is set.
            AnyMessage::AccountCurrencyList(m) => {
                let mut w = self.wallet.borrow_mut();
                w.account[4..].fill(0);
                for e in &m.entries {
                    if (4..19).contains(&e.currency_type) {
                        w.account[usize::from(e.currency_type)] = e.amount;
                    }
                }
            }
            // FUN_140005730: `AccountCurrencyChanged` fires in the in-game and the store's environment when the amount
            // changed, from the timer it starts here (`crate::ui_throttle`), which joins several changes.
            AnyMessage::AccountCurrencyUpdate(m) => {
                if (4..19).contains(&m.currency_type) {
                    let slot = usize::from(m.currency_type);
                    let before = std::mem::replace(&mut self.wallet.borrow_mut().account[slot], m.total);
                    if before != m.total {
                        self.request_event(Throttled::AccountCurrencyChanged);
                    }
                }
            }
            // FUN_140003fb0 (`0x140004325`): the event is asked for whether or not the number changed. PROVISIONAL: here
            // it reaches the store's environment too, where the client asks the in-game one alone.
            AnyMessage::AccountWeeklyOmnibits(m) => {
                self.wallet.borrow_mut().weekly_omnibits = m.earned;
                self.request_event(Throttled::AccountCurrencyChanged);
            }
            // 0x048D (`FUN_14057cce0`) requests it for a guild the client knows. PROVISIONAL: of what it carries
            // only the bank's credits are kept, and `GuildInfluenceAndMoney` and `GuildWarCoinsChanged` are not fired.
            AnyMessage::GuildCurrencyAndInfluenceUpdate(m) => {
                if self.set_guild_money(m.guild.guild_id, m.bank_money) {
                    self.request_event(Throttled::PlayerCurrencyChanged);
                }
            }
            other => return self.apply_items(other),
        }
        true
    }
}

/// The attached currency data; empty when none is.
pub(crate) fn currency_data(lua: &Lua) -> Rc<CurrencyData> {
    data(lua)
}

fn data(lua: &Lua) -> Rc<CurrencyData> {
    lua.app_data_ref::<Rc<CurrencyData>>().map(|d| Rc::clone(&d)).unwrap_or_default()
}

/// A Lua integer argument (`FUN_140056d60`, `lua_tointeger`): numbers truncate, numeric strings convert, anything
/// else is 0.
pub(crate) fn to_int(v: &Value) -> i32 {
    match v {
        Value::Integer(i) => *i as i32,
        Value::Number(n) => *n as i64 as i32,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64 as i32),
        _ => 0,
    }
}

/// An optional integer argument: its value when given (anything but none or nil), else `default`.
fn int_or(v: Option<&Value>, default: i32) -> i32 {
    match v {
        None | Some(Value::Nil) => default,
        Some(v) => to_int(v),
    }
}

/// The `Game.Money` a value is (`FUN_140056ab0(L, 1, "Game.Money")`).
pub(crate) fn money_of(v: &Value) -> Option<Money> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<Money>().ok().map(|m| *m)
}

fn doc_of(v: &Value) -> Option<mlua::UserDataRef<crate::window::XmlDoc>> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow().ok()
}

/// The count of each denomination there is some of, largest first, onto the document's last line. PROVISIONAL: the
/// client follows each with its icon; a document holds no images yet (`XmlDoc:AppendImage`), so its name stands in.
fn append_to_tooltip(lua: &Lua, money: &Value, doc: &Value) {
    if let (Some(money), Some(doc)) = (money_of(money), doc_of(doc)) {
        if let Ok(text) = lua.create_string(money.money_string(&data(lua), true)) {
            doc.append_text(lua, &[Value::String(text)]);
        }
    }
}

/// Changes the `Game.Money` a value is; false if it is not one.
fn update(v: &Value, f: impl FnOnce(&mut Money)) -> bool {
    let Value::UserData(ud) = v else { return false };
    match ud.borrow_mut::<Money>() {
        Ok(mut m) => {
            f(&mut m);
            true
        }
        Err(_) => false,
    }
}

impl UserData for Money {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Every method takes self as a plain value, as the client checks it itself and answers a default.
        // FUN_1405033a0: false unless both are money with every field equal.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((money_of(&a), money_of(&b)), (Some(a), Some(b)) if a == b))
        });

        m.add_function("GetAmount", |_, this: Value| Ok(money_of(&this).map_or(0.0, |m| m.amount as f64)));
        m.add_function("GetMoneyType", |_, this: Value| Ok(money_of(&this).map_or(NOT_MONEY, |m| m.money_type)));
        m.add_function("GetAltType", |_, this: Value| Ok(money_of(&this).map_or(NOT_MONEY, |m| m.alt_type)));
        m.add_function("GetAccountCurrencyType", |_, this: Value| {
            Ok(money_of(&this).map_or(NOT_MONEY, |m| m.account_currency))
        });
        m.add_function("IsZero", |_, this: Value| Ok(money_of(&this).is_none_or(|m| m.amount == 0)));
        m.add_function("IsAltType", |_, this: Value| Ok(money_of(&this).is_some_and(|m| m.is_alt_type())));
        m.add_function("IsExchangeType", |_, this: Value| Ok(money_of(&this).is_some_and(|m| m.is_exchange_type())));
        m.add_function("IsAccountCurrencyType", |_, this: Value| {
            Ok(money_of(&this).is_some_and(|m| m.is_account_currency_type()))
        });
        // FUN_140501eb0: the exchange item's `ItemData`, nil when there is none.
        m.add_function("GetExchangeItem", |_, this: Value| {
            Ok(money_of(&this).filter(|m| m.exchange_item != 0).map(|m| LuaItem::Data(m.exchange_item)))
        });

        // FUN_140502070: the type (1 by default), clearing the alt type, item and account currency.
        m.add_function("SetMoneyType", |_, args: MultiValue| {
            let t = int_or(args.get(1), currency_type::CREDITS);
            update(args.front().unwrap_or(&Value::Nil), |m| {
                *m = Money { amount: m.amount, ..Money::new(t) };
            });
            Ok(())
        });
        // FUN_140502100: group currency `a` (1, war coins, by default).
        m.add_function("SetAltType", |_, args: MultiValue| {
            let a = int_or(args.get(1), WAR_COINS);
            update(args.front().unwrap_or(&Value::Nil), |m| {
                *m = Money { amount: m.amount, money_type: currency_type::GROUP_CURRENCY, alt_type: a, ..Money::default() };
            });
            Ok(())
        });
        // FUN_140502190: an item, by its `ItemData` (0 when it is not one).
        m.add_function("SetExchangeItem", |lua, args: MultiValue| {
            let item = args.get(1).map_or(0, |v| item::data_id(lua, v).unwrap_or(0));
            update(args.front().unwrap_or(&Value::Nil), |m| {
                *m = Money {
                    amount: m.amount,
                    money_type: currency_type::GROUP_CURRENCY,
                    exchange_item: item,
                    ..Money::default()
                };
            });
            Ok(())
        });
        // FUN_140502250: account currency `c` (0 by default).
        m.add_function("SetAccountCurrencyType", |_, args: MultiValue| {
            let c = int_or(args.get(1), 0);
            update(args.front().unwrap_or(&Value::Nil), |m| *m = Money::account(c, m.amount));
            Ok(())
        });

        // FUN_140502d90: the amount from one count per denomination, smallest first (`SetAmount(nCopper, nSilver,
        // nGold, nPlatinum)` for credits), up to the first missing or negative one; the products are 32-bit.
        m.add_function("SetAmount", |lua, args: MultiValue| {
            let Some(this) = args.front() else { return Ok(()) };
            let Some(money) = money_of(this) else { return Ok(()) };
            let denoms = money.denominations(&data(lua));
            let mut amount = 0i64;
            for (i, d) in denoms.iter().enumerate() {
                let v = args.get(i + 1).unwrap_or(&Value::Nil);
                if matches!(v, Value::Nil) {
                    break;
                }
                let n = to_int(v);
                if n < 0 {
                    break;
                }
                amount += i64::from(n.wrapping_mul(d.rate));
            }
            update(this, |m| m.amount = amount);
            Ok(())
        });
        // FUN_140502c70: a new money, `n` (1 by default) times this one.
        m.add_function("Multiply", |_, args: MultiValue| {
            let Some(money) = args.front().and_then(money_of) else { return Ok(None) };
            let n = int_or(args.get(1), 1);
            Ok(Some(Money { amount: i64::from(n).wrapping_mul(money.amount), ..money }))
        });

        // FUN_140502a20: the count of each denomination, largest first.
        m.add_function("GetDenomAmounts", |lua, this: Value| {
            let Some(money) = money_of(&this) else { return Ok(Value::Nil) };
            let denoms = money.denominations(&data(lua));
            let counts = money.split(&denoms);
            let t = lua.create_table()?;
            for (i, &n) in counts.iter().rev().enumerate() {
                t.raw_set(i + 1, n as i32)?;
            }
            Ok(Value::Table(t))
        });
        // FUN_1405022c0: each denomination, largest first.
        m.add_function("GetDenomInfo", |lua, this: Value| {
            let Some(money) = money_of(&this) else { return Ok(Value::Nil) };
            let denoms = money.denominations(&data(lua));
            let counts = money.split(&denoms);
            let t = lua.create_table()?;
            for (i, (d, &n)) in denoms.iter().zip(&counts).rev().enumerate() {
                let e = lua.create_table()?;
                e.set("nAmount", n as i32)?;
                e.set("nCapAmount", d.cap as i32)?;
                e.set("strName", d.name.as_str())?;
                e.set("nRate", d.rate)?;
                e.set("nTextWidth", d.text_width)?;
                e.set("strSprite", d.sprite.as_str())?;
                t.raw_set(i + 1, e)?;
            }
            Ok(Value::Table(t))
        });
        // FUN_140501a20: `bSkipZero` is true unless given as false or nil.
        m.add_function("GetMoneyString", |lua, args: MultiValue| {
            let Some(money) = args.front().and_then(money_of) else { return Ok(None) };
            let skip_zero = !matches!(args.get(1), Some(Value::Nil | Value::Boolean(false)));
            Ok(Some(money.money_string(&data(lua), skip_zero)))
        });
        // 0x1405018b0: the amount onto the document's last line; nothing for anything else than money and an `XmlDoc`.
        m.add_function("AppendToTooltip", |lua, (this, doc): (Value, Value)| {
            append_to_tooltip(lua, &this, &doc);
            Ok(())
        });
        // 0x140501380: the same on a line of its own, after a prefix. PROVISIONAL: the line's colour, font and
        // alignment follow the prefix, as in `XmlDoc:AddLine`.
        m.add_function("AddToTooltip", |lua, (this, doc, line): (Value, Value, mlua::Variadic<Value>)| {
            if let (Some(_), Some(xml)) = (money_of(&this), doc_of(&doc)) {
                let mut line = line.to_vec();
                if matches!(line.first(), None | Some(Value::Nil)) {
                    line.splice(..line.len().min(1), [Value::String(lua.create_string("")?)]);
                }
                xml.add_line(lua, &line);
                drop(xml);
                append_to_tooltip(lua, &this, &doc);
            }
            Ok(())
        });
        m.add_function("GetTypeString", |lua, this: Value| {
            Ok(money_of(&this).and_then(|m| m.type_string(&data(lua))))
        });
        m.add_function("CanAfford", |lua, this: Value| {
            let Some(money) = money_of(&this) else { return Ok(false) };
            let wallet = units(lua).map(|u| u.wallet()).unwrap_or_default();
            Ok(money.can_afford(&wallet))
        });
    }
}

/// `Money`. The money methods read the currency data attached with `LuaRuntime::attach_currencies`, and the wallet
/// of the attached [`Units`].
#[derive(Default)]
pub struct MoneyLib;

impl ApiModule for MoneyLib {
    fn name(&self) -> &'static str {
        "Money"
    }

    /// `Money` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x1405012a0: the type is the argument when it is a number, else 1.
        t.set(
            "new",
            lua.create_function(|_, v: Value| {
                let t = match v {
                    Value::Integer(_) | Value::Number(_) => to_int(&v),
                    _ => currency_type::CREDITS,
                };
                Ok(Money::new(t))
            })?,
        )?;
        // 0x140503260.
        t.set("is", lua.create_function(|_, v: Value| Ok(money_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "Money")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn credits_data() -> CurrencyData {
        let mut d = CurrencyData::default();
        for (id, name) in text::DENOMINATIONS.iter().zip(["Copper", "Silver", "Gold", "Platinum"]) {
            d.texts.insert(*id, name.into());
        }
        d.texts.insert(text::SEPARATOR, ", ".into());
        d
    }

    #[test]
    fn splits_credits() {
        let d = credits_data();
        let m = Money::credits(1_020_304);
        let denoms = m.denominations(&d);
        assert_eq!(m.split(&denoms), [4, 3, 2, 1]);
        assert_eq!(m.money_string(&d, true), "1 Platinum, 2 Gold, 3 Silver, 4 Copper");
        let m = Money::credits(10_005);
        assert_eq!(m.money_string(&d, true), "1 Gold, 5 Copper");
        assert_eq!(m.money_string(&d, false), "0 Platinum, 1 Gold, 0 Silver, 5 Copper");
        assert_eq!(Money::credits(0).money_string(&d, true), "");
    }

    #[test]
    fn unknown_currency_has_no_denominations() {
        let m = Money { amount: 5, ..Money::new(42) };
        assert!(m.denominations(&CurrencyData::default()).is_empty());
        assert_eq!(m.money_string(&CurrencyData::default(), true), "");
    }
}
