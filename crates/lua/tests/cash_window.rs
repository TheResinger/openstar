//! The `CashWindow` class: amounts, limits, currency and `GetDisplayWidth` (`FUN_140508000`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::money::text;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::{CurrencyData, CurrencyRow, LuaRuntime, MoneyLib};

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)).map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

// As XPBar's `AltCashWindow`.
const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="40">
    <Control Class="CashWindow" Name="AltCashWindow" Font="CRB_Header9" SkipZeroes="1" DT_RIGHT="1"
             DT_VCENTER="1" RAnchorOffset="200" BAnchorOffset="20"/>
    <Control Class="CashWindow" Name="AllCash" RAnchorOffset="200" BAnchorOffset="20"/>
    <Control Class="Window" Name="Plain"/>
  </Form>
</Forms>"#;

fn runtime() -> LuaRuntime {
    runtime_with_tree().0
}

fn runtime_with_tree() -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
    rt.attach_ui(Rc::clone(&tree), res, Rc::new(files));
    let mut d = CurrencyData::default();
    for (id, name) in text::DENOMINATIONS.iter().zip(["Copper", "Silver", "Gold", "Platinum"]) {
        d.texts.insert(*id, name.into());
    }
    d.currencies.insert(5, CurrencyRow { text_id: 0, icon: String::new(), cap: 12_000 });
    rt.attach_currencies(Rc::new(d));
    rt.register(MoneyLib).unwrap();
    rt.exec(
        "Test",
        "t.lua",
        br#"
        Money = require 'Money'
        local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
        W = Apollo.LoadForm(xml, "Main", nil, {})
        C = W:FindChild("AltCashWindow")
        A = W:FindChild("AllCash")
        "#,
    )
    .unwrap();
    (rt, tree)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn num(rt: &LuaRuntime, code: &str) -> f64 {
    match rt.eval("t", code).unwrap().into_iter().next().unwrap() {
        mlua::Value::Number(n) => n,
        mlua::Value::Integer(i) => i as f64,
        v => panic!("not a number: {v:?}"),
    }
}

#[test]
fn amounts_and_limits() {
    let rt = runtime();
    // A number, a numeric string and a Game.Money (which also sets the currency).
    assert_eq!(
        eval(
            &rt,
            "C:SetAmount(1234) local a = C:GetAmount() C:SetAmount('77', true) local b = C:GetAmount() \
             local m = Money.new(5) m:SetAmount(40) C:SetAmount(m) \
             return a, b, C:GetAmount(), C:GetCurrency():GetMoneyType(), C:GetCurrency():GetAmount(), \
             C:GetAmount(2), C:GetAmount(1)"
        ),
        ["Integer(1234)", "Integer(77)", "Integer(40)", "Integer(5)", "Integer(40)", "Nil", "Integer(0)"]
    );
    // The limit holds the amount; nil lifts it.
    assert_eq!(
        eval(
            &rt,
            "C:SetAmountLimit(25) local a = C:GetAmount() C:SetAmount(100) local b = C:GetAmount() \
             C:SetAmountLimit(nil) C:SetAmount(100) return a, b, C:GetAmount(), C:GetAmountLimit() == 2^64"
        ),
        ["Integer(25)", "Integer(25)", "Integer(100)", "Boolean(true)"]
    );
    // A table fills both amounts; SetMoneySystem sets the currency and clears the second.
    assert_eq!(
        eval(
            &rt,
            "local p = Money.new(5) p:SetAmount(3) C:SetAmount({ Money.new(1), p }) \
             local b = C:GetAmount(1) C:SetMoneySystem(1) return b, C:GetAmount(1), C:GetCurrency():GetMoneyType()"
        ),
        ["Integer(3)", "Integer(0)", "Integer(1)"]
    );
    // Other classes keep the no-op.
    assert_eq!(eval(&rt, "return W:FindChild('Plain'):GetAmount()"), ["Nil"]);
}

#[test]
fn display_width() {
    let rt = runtime();
    // Each shown denomination is at least 2 + 1 + the 16-pixel coin.
    let zero = num(&rt, "C:SetAmount(0) return C:GetDisplayWidth()");
    assert!(zero >= 19.0, "{zero}");
    // Skipping zeroes: 1 gold and 1 copper shows two denominations, all four without SkipZeroes.
    let two = num(&rt, "C:SetAmount(10001) return C:GetDisplayWidth()");
    let four = num(&rt, "A:SetAmount(10001) return A:GetDisplayWidth()");
    assert!(two >= zero + 19.0, "{two} {zero}");
    assert!(four >= two + 38.0, "{four} {two}");
    // A second amount adds its own width.
    let both = num(&rt, "local p = Money.new(1) p:SetAmount(1) C:SetAmount({ Money.new(1), p }) return C:GetDisplayWidth()");
    assert!(both >= zero * 2.0 - 1.0, "{both} {zero}");
    assert!(num(&rt, "return type(C:GetDisplayWidth()) == 'number' and 1 or 0") == 1.0);
}

/// The counts of the coins the window named `name` draws, one list per amount.
fn coins(tree: &RefCell<WindowTree>, name: &str) -> [Vec<u64>; 2] {
    let mut out = Default::default();
    tree.borrow_mut().for_each_window_mut(|_, w| {
        if let Some(c) = w.cash.as_ref().filter(|_| w.name == name) {
            out = c.coins.clone().map(|a| a.iter().map(|coin| coin.count).collect());
        }
    });
    out
}

#[test]
fn coins_follow_the_amounts() {
    let (rt, tree) = runtime_with_tree();
    let set = |code: &str| {
        rt.eval("t", code).unwrap();
    };
    assert_eq!(coins(&tree, "AltCashWindow"), [vec![], vec![]]);
    // A zero amount still shows the smallest coin with SkipZeroes, as the bag bar's counters do.
    set("C:SetAmount(0)");
    assert_eq!(coins(&tree, "AltCashWindow"), [vec![0], vec![]]);
    set("C:SetAmount(10001)");
    assert_eq!(coins(&tree, "AltCashWindow"), [vec![1, 1], vec![]]);
    // Without SkipZeroes, every denomination, largest first.
    set("A:SetAmount(10001)");
    assert_eq!(coins(&tree, "AllCash"), [vec![0, 1, 0, 1], vec![]]);
    set("local p = Money.new(5) p:SetAmount(3) C:SetAmount({ Money.new(1), p })");
    assert_eq!(coins(&tree, "AltCashWindow"), [vec![0], vec![3]]);
    set("C:SetMoneySystem(5)");
    assert_eq!(coins(&tree, "AltCashWindow"), [vec![0], vec![]]);
}
