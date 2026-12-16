//! `MatrixWindow:GetResourceConversions` (`FUN_1406ecd40`) over the conversion store (`FUN_1404ab490`), and the
//! pending costs (`FUN_1406eb390`, `FUN_1406eb570`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{AnyMessage, CharacterInitialize};
use openstar_lua::resource_conversion::{ResourceConversionRow, ResourceConversions};
use openstar_lua::{CurrencyData, CurrencyRow, LuaRuntime, Units};

struct Files(HashMap<String, String>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.iter().find(|(k, _)| k.eq_ignore_ascii_case(path)).map(|(_, v)| v.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" RAnchorOffset="300" BAnchorOffset="300">
    <Control Class="MatrixWindow" Name="Matrix" RAnchorOffset="200" BAnchorOffset="200"/>
  </Form>
</Forms>"#;

fn conversion(id: u32, kind: u32, source: (u32, u32), target: (u32, u32), surcharge: (u32, u32)) -> ResourceConversionRow {
    ResourceConversionRow {
        id,
        kind,
        source_id: source.0,
        source_count: source.1,
        target_id: target.0,
        target_count: target.1,
        surcharge_id: surcharge.0,
        surcharge_count: surcharge.1,
    }
}

#[test]
fn lists_the_matrix_groups_currency_conversions_with_a_surcharge() {
    let store = ResourceConversions::new(
        vec![
            conversion(87, 4, (11, 200), (14, 10), (9, 5)),
            conversion(85, 4, (11, 200), (13, 200), (9, 5)),
            // No surcharge: built, but not listed.
            conversion(86, 4, (11, 200), (12, 200), (0, 0)),
            // An item conversion (type 1): the group is of type 1 and lists nothing.
            conversion(88, 1, (11, 200), (12, 200), (9, 5)),
            // No source count: not stored, so its group is dropped.
            conversion(89, 4, (11, 0), (12, 200), (9, 5)),
        ],
        vec![(66, [85, 86, 87, 0, 0, 0]), (67, [88, 0, 0, 0, 0, 0]), (68, [89, 0, 0, 0, 0, 0]), (66, [88, 0, 0, 0, 0, 0])],
    );
    let mut groups = FormulaRow::default();
    groups.ints[..4].copy_from_slice(&[66, 67, 68, 0]);
    let units = Rc::new(Units::new(Formulas::from_rows([(0x955, groups)])).with_resource_conversions(store));
    let mut totals = [0u64; 15];
    totals[10] = 450; // currency 11
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { currency_totals: totals, ..Default::default() }));

    let mut data = CurrencyData::default();
    data.account_currencies.insert(9, CurrencyRow { text_id: 77, icon: "IconSurcharge".into(), cap: 0 });
    data.texts.insert(77, "Omnibits".into());

    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_currencies(Rc::new(data));
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    rt.attach_ui(tree, res, Rc::new(Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]))));
    rt.exec("Test", "t.lua", br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})"#)
        .unwrap();

    let r = rt
        .eval(
            "t",
            "local l = W:FindChild('Matrix'):GetResourceConversions() local out = { #l } \
             for _, c in ipairs(l) do out[#out + 1] = string.format('%d %d:%d>%d:%d %s %s %d/%d/%d %d %d %d %d', \
               c.idConversion, c.idSource, c.monSource:GetAmount(), c.idTarget, c.monTarget:GetAmount(), \
               c.surchargeSprite, c.surchargeTooltip, c.monSurcharge:GetAmount(), c.monSurcharge:GetMoneyType(), \
               c.monSurcharge:GetAccountCurrencyType(), c.nSourceCount, c.nAvailableCount, c.eType, c.nTargetCount) end \
             return table.concat(out, ' | '), c, select('#', W:GetResourceConversions())",
        )
        .unwrap();
    assert_eq!(
        format!("{r:?}"),
        "MultiValue([String(\"2 | 85 11:200>13:200 IconSurcharge Omnibits 5/1/9 200 400 4 200 | \
         87 11:200>14:10 IconSurcharge Omnibits 5/1/9 200 400 4 10\"), Nil, Integer(1)])"
    );
}

#[test]
fn nothing_is_pending_while_no_node_is_allocated() {
    let mut rt = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    let res = Rc::new(RefCell::new(UiResources::empty()));
    rt.attach_ui(tree, res, Rc::new(Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]))));
    rt.exec("Test", "t.lua", br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/Test/Test.xml"), "Main", nil, {})"#)
        .unwrap();
    let r = rt
        .eval(
            "t",
            "local m = W:FindChild('Matrix') local c = m:GetTotalPendingCosts() \
             return c.nRed, c.nGreen, c.nBlue, c.nPurple, m:HasPendingChanges(), \
             m:GetAllocationCount(), m:GetPendingAllocationCount(), m:GetTotalAllocationCount()",
        )
        .unwrap();
    assert_eq!(
        format!("{r:?}"),
        "MultiValue([Integer(0), Integer(0), Integer(0), Integer(0), Boolean(false), Integer(0), Integer(0), Integer(0)])"
    );
}
