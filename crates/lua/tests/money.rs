//! The `Money` library, the `Game.Money` methods and the wallet `GameLib.GetPlayerCurrency` and `CanAfford` read.

use std::rc::Rc;

use openstar_lua::money::text;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountCurrencyEntry, AccountCurrencyList, AccountCurrencyUpdate, AnyMessage, CharacterInitialize,
    PlayerCounterUpdate,
};
use openstar_lua::{AccountItemLib, CurrencyData, CurrencyRow, GameInfo, GameLib, LuaRuntime, MoneyLib, Units};

fn data() -> CurrencyData {
    let mut d = CurrencyData::default();
    for (id, name) in text::DENOMINATIONS.iter().zip(["Copper", "Silver", "Gold", "Platinum"]) {
        d.texts.insert(*id, name.into());
    }
    d.texts.insert(text::SEPARATOR, ", ".into());
    d.texts.insert(text::WAR_COIN, "War Coin".into());
    d.texts.insert(100, "Credits".into());
    d.texts.insert(105, "Prestige".into());
    d.texts.insert(209, "Service Token".into());
    d.currencies.insert(1, CurrencyRow { text_id: 100, icon: String::new(), cap: 0 });
    d.currencies.insert(5, CurrencyRow { text_id: 105, icon: "Icon_Prestige".into(), cap: 12_000 });
    d.account_currencies.insert(9, CurrencyRow { text_id: 209, icon: "Icon_ServiceToken".into(), cap: 0 });
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_currencies(Rc::new(data()));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(MoneyLib).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'; Money = require 'Money'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn new_and_types() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() local p = Money.new(Money.CodeEnumCurrencyType.Prestige) \
             return m:GetMoneyType(), m:GetAmount(), m:IsZero(), p:GetMoneyType(), Money.is(m), Money.is({}), \
             Money.CodeEnumGroupCurrencyType.WarCoins"
        ),
        ["Integer(1)", "Integer(0)", "Boolean(true)", "Integer(5)", "Boolean(true)", "Boolean(false)", "Integer(1)"]
    );
    // Setting a kind of group currency clears the others; the amount stays.
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() m:SetAmount(7) m:SetAltType() \
             local a = m:GetMoneyType(), m:GetAltType(), m:IsAltType(), m:GetAmount() \
             m:SetAccountCurrencyType(9) \
             return m:GetMoneyType(), m:GetAltType(), m:GetAccountCurrencyType(), m:IsAccountCurrencyType(), \
                m:IsAltType(), m:IsExchangeType(), m:GetAmount()"
        ),
        ["Integer(15)", "Integer(0)", "Integer(9)", "Boolean(true)", "Boolean(false)", "Boolean(false)", "Integer(7)"]
    );
    // Getters on something that is not money.
    assert_eq!(
        eval(&rt, "local m = Money.new() return m.GetMoneyType({}), m.GetAmount(nil), m.IsZero(5)"),
        ["Integer(2147483647)", "Integer(0)", "Boolean(true)"]
    );
}

#[test]
fn amounts_and_strings() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() m:SetAmount(4, 3, 2, 1) \
             local d = m:GetDenomInfo() local a = m:GetDenomAmounts() \
             return m:GetAmount(), m:GetMoneyString(), #d, d[1].strName, d[1].nRate, d[1].nCapAmount, \
                d[4].strSprite, d[4].nAmount, a[1], a[4], m:GetTypeString()"
        ),
        [
            "Integer(1020304)",
            "String(\"1 Platinum, 2 Gold, 3 Silver, 4 Copper\")",
            "Integer(4)",
            "String(\"Platinum\")",
            "Integer(1000000)",
            "Integer(2147483647)",
            "String(\"sprCashCopper\")",
            "Integer(4)",
            "Integer(1)",
            "Integer(4)",
            "String(\"Credits\")"
        ]
    );
    // A negative count stops the sum; zero denominations are skipped unless asked for.
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() m:SetAmount(5, 0, 1, -1) \
             return m:GetAmount(), m:GetMoneyString(), m:GetMoneyString(false)"
        ),
        ["Integer(10005)", "String(\"1 Gold, 5 Copper\")", "String(\"0 Platinum, 1 Gold, 0 Silver, 5 Copper\")"]
    );
    // One denomination for any other currency, from its table row.
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new(5) m:SetAmount(12000) local d = m:GetDenomInfo() \
             local t = Money.new() t:SetAccountCurrencyType(9) t:SetAmount(3) \
             local w = Money.new() w:SetAltType(1) w:SetAmount(2) \
             return m:GetMoneyString(), #d, d[1].nCapAmount, d[1].strSprite, d[1].nTextWidth, \
                t:GetMoneyString(), t:GetTypeString(), w:GetMoneyString(), Money.new(42):GetTypeString()"
        ),
        [
            "String(\"12000 Prestige\")",
            "Integer(1)",
            "Integer(12000)",
            "String(\"Icon_Prestige\")",
            "Integer(6)",
            "String(\"3 Service Token\")",
            "String(\"Service Token\")",
            "String(\"2 War Coin\")",
            "Nil"
        ]
    );
    // Multiply makes a new money; equality compares every field.
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() m:SetAmount(25) local n = m:Multiply(3) local o = Money.new() o:SetAmount(75) \
             return m:GetAmount(), n:GetAmount(), n == o, m == o, Money.new(5) == Money.new(1)"
        ),
        ["Integer(25)", "Integer(75)", "Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn wallet_and_can_afford() {
    let (rt, units) = runtime();
    let mut totals = [0u64; 15];
    totals[0] = 5_000; // credits
    totals[4] = 300; // prestige
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
        currency_totals: totals,
        ..Default::default()
    }));
    assert_eq!(units.wallet().currency(1), 5_000);
    assert_eq!(
        eval(
            &rt,
            "local c = GameLib.GetPlayerCurrency() local p = GameLib.GetPlayerCurrency(5) \
             local cost = Money.new() cost:SetAmount(0, 50) local more = cost:Multiply(2) \
             return c:GetAmount(), c:GetMoneyType(), p:GetAmount(), cost:CanAfford(), more:CanAfford()"
        ),
        ["Integer(5000)", "Integer(1)", "Integer(300)", "Boolean(true)", "Boolean(false)"]
    );
    // 0x0919 type 0 is credits.
    units.apply(&AnyMessage::PlayerCounterUpdate(PlayerCounterUpdate { r#type: 0, value: 10_000, ..Default::default() }));
    assert_eq!(eval(&rt, "return GameLib.GetPlayerCurrency():GetAmount()"), ["Integer(10000)"]);

    // Account currencies: the list replaces slots 4..18, an update sets one.
    units.apply(&AnyMessage::AccountCurrencyList(AccountCurrencyList {
        entries: vec![
            AccountCurrencyEntry { currency_type: 9, amount: 12 },
            AccountCurrencyEntry { currency_type: 2, amount: 99 },
        ],
    }));
    assert_eq!(units.wallet().account_currency(9), 12);
    assert_eq!(units.wallet().account_currency(2), 0);
    assert_eq!(
        eval(&rt, "local t = Money.new() t:SetAccountCurrencyType(9) t:SetAmount(10) return t:CanAfford()"),
        ["Boolean(true)"]
    );
    units.apply(&AnyMessage::AccountCurrencyUpdate(AccountCurrencyUpdate {
        currency_type: 9,
        total: 4,
        ..Default::default()
    }));
    assert_eq!(
        eval(
            &rt,
            "local t = Money.new() t:SetAccountCurrencyType(9) t:SetAmount(10) \
             local w = Money.new() w:SetAltType(1) return t:CanAfford(), w:CanAfford()"
        ),
        ["Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn account_currency_is_the_wallets() {
    let (mut rt, units) = runtime();
    rt.register(AccountItemLib::default()).unwrap();
    units.apply(&AnyMessage::AccountCurrencyUpdate(AccountCurrencyUpdate { currency_type: 9, total: 7, ..Default::default() }));
    assert_eq!(
        eval(
            &rt,
            "local m = require('AccountItemLib').GetAccountCurrency(9) \
             return m:GetAmount(), m:GetMoneyType(), m:GetAccountCurrencyType()"
        ),
        ["Integer(7)", "Integer(15)", "Integer(9)"]
    );
    // Past the 0x13 slots: nothing held.
    assert_eq!(eval(&rt, "return require('AccountItemLib').GetAccountCurrency(40):GetAmount()"), ["Integer(0)"]);
}
