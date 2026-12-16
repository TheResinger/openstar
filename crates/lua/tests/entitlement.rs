//! The account's and the character's entitlements (0x0968, 0x0973, 0x0918, 0x025E) and
//! `AccountItemLib.GetEntitlementCount`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountEntitlement, AccountEntitlementUpdate, AccountEntitlements, AnyMessage, CharacterEntitlementUpdate,
    CharacterInitialize, IdValue32, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::{AccountItemLib, AccountItemTables, EntitlementRow, LuaRuntime, Units};

const PLAYER: u32 = 0x10;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let tables = AccountItemTables {
        entitlements: HashMap::from([
            (27, EntitlementRow { max_count: 4, name: "Bank Slots".into(), ..Default::default() }),
            (49, EntitlementRow { max_count: 0, flags: 2, name: "Hidden".into(), ..Default::default() }),
        ]),
        ..Default::default()
    };
    let texts = HashMap::from([(0xb2c93, "Entitlement Unlocked: $1n".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_account_item_tables(tables).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AccountItemLib::default()).unwrap();
    (rt, units)
}

fn count(rt: &LuaRuntime, id: &str) -> String {
    let v = rt.eval("t", &format!("require 'AccountItemLib' return AccountItemLib.GetEntitlementCount({id})")).unwrap();
    format!("{:?}", v[0])
}

fn player(units: &Units) {
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(PLAYER));
}

fn account(id: u32, count: u32) -> AnyMessage {
    AnyMessage::AccountEntitlementUpdate(AccountEntitlementUpdate { entitlement_id: id, count })
}

#[test]
fn counts_before_and_in_the_world() {
    let (rt, units) = runtime();
    assert_eq!(count(&rt, "27"), "Integer(0)");

    // Before the world: the account's count alone, unclamped, and no events.
    let load = AccountEntitlements {
        entries: vec![
            AccountEntitlement { entitlement_id: 27, count: 3 },
            AccountEntitlement { entitlement_id: 49, count: 9 },
        ],
    };
    assert!(units.apply_pregame(&AnyMessage::AccountEntitlements(load)));
    assert!(units.drain_ui_events().is_empty());
    assert_eq!(count(&rt, "27"), "Integer(3)");
    assert_eq!(count(&rt, "49"), "Integer(9)");

    // In the world the character's count is added, at most `maxCount` (none for 0).
    player(&units);
    let init = CharacterInitialize { records_500: vec![IdValue32 { id: 27, value: 2 }], ..Default::default() };
    assert!(units.apply(&AnyMessage::CharacterInitialize(init)));
    assert_eq!(count(&rt, "27"), "Integer(4)");
    assert_eq!(count(&rt, "'27'"), "Integer(4)");
    assert_eq!(count(&rt, "49"), "Integer(9)");
    assert_eq!(count(&rt, "nil"), "Integer(0)");
    assert_eq!(units.account_entitlement(27), 3);
    assert_eq!(units.entitlements().character, [(27, 2)]);

    // The load fires `CharacterEntitlementUpdate` with no announcement.
    let events = units.drain_ui_events();
    let e = events.iter().find(|e| e.name == "CharacterEntitlementUpdate").unwrap();
    assert_eq!(format!("{:?}", e.args[1..].to_vec()), r#"[Str(""), Bool(true)]"#);
}

#[test]
fn updates_announce_a_raised_count() {
    let (_rt, units) = runtime();
    player(&units);
    let _ = units.drain_ui_events();

    assert!(units.apply(&account(27, 1)));
    let ev = units.drain_ui_events();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].name, "AccountEntitlementUpdate");
    assert_eq!(
        format!("{:?}", ev[0].args),
        r#"[Table([("nEntitlementId", Int(27)), ("nCount", Int(1))]), Str("Entitlement Unlocked: Bank Slots"), Bool(false)]"#
    );

    // A lowered count and a hidden entitlement are not announced.
    assert!(units.apply(&account(27, 0)));
    assert!(units.apply(&account(49, 5)));
    for e in units.drain_ui_events() {
        assert_eq!(format!("{:?}", e.args[1]), r#"Str("")"#);
    }

    // 0x0918 changes the character's count.
    let m = CharacterEntitlementUpdate { entitlement_id: 27, count: 2 };
    assert!(units.apply(&AnyMessage::CharacterEntitlementUpdate(m)));
    let ev = units.drain_ui_events();
    assert_eq!(ev[0].name, "CharacterEntitlementUpdate");
    assert_eq!(units.entitlement_count(27), 2);
}

#[test]
fn max_entitlement_count_is_the_rows_max_or_no_limit() {
    let (rt, _units) = runtime();
    let max = |id: &str| {
        let code = format!(
            "local n = require('AccountItemLib').GetMaxEntitlementCount({id}) \
             return n == 4294967295 and 'none' or tostring(n)"
        );
        format!("{:?}", rt.eval("t", &code).unwrap()[0])
    };
    // A row's maxCount, without a world; a numeric string is converted.
    assert_eq!(max("27"), r#"String("4")"#);
    assert_eq!(max("'27'"), r#"String("4")"#);
    assert_eq!(max("27.9"), r#"String("4")"#);
    // A row with 0, no row, and a non-number (id 0): the unsigned "no limit", not -1.
    assert_eq!(max("49"), r#"String("none")"#);
    assert_eq!(max("99"), r#"String("none")"#);
    assert_eq!(max("'x'"), r#"String("none")"#);
    assert_eq!(max(""), r#"String("none")"#);

    // With no store attached: no tables, so no limit.
    let mut bare = LuaRuntime::new().unwrap();
    bare.register(AccountItemLib::default()).unwrap();
    let v = bare.eval("t", "return require('AccountItemLib').GetMaxEntitlementCount(27) == 4294967295").unwrap();
    assert_eq!(format!("{:?}", v[0]), "Boolean(true)");
}
