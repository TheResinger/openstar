//! `ContractsLib` (`FUN_140762f10`, `FUN_140762ac0`, `FUN_140762620`, `FUN_140762ed0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RewardProperties, RewardPropertyEntry};
use openstar_lua::{ContractsLib, LuaRuntime, Units};

#[test]
fn the_contract_limit_is_reward_property_37() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ContractsLib).unwrap();
    let max = |rt: &LuaRuntime| {
        format!(
            "{:?}",
            rt.eval("t", "return require('ContractsLib').GetMaxActiveContracts()")
                .unwrap()
        )
    };
    assert_eq!(max(&rt), "MultiValue([Integer(0)])");
    let m = RewardProperties {
        entries: vec![RewardPropertyEntry {
            property_id: 37,
            object_id: 0,
            value_type: 1,
            value: 3,
            ..Default::default()
        }],
    };
    units.apply(&AnyMessage::RewardProperties(m));
    assert_eq!(max(&rt), "MultiValue([Integer(3)])");
}

#[test]
fn the_contract_lists_are_per_type_and_empty() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(ContractsLib).unwrap();
    let v = rt
        .eval(
            "t",
            "local C = require('ContractsLib') local a, p = C.GetActiveContracts(), C.GetPeriodicContracts() \
             return #a[1], #a[2], #p[1], #p[2], a[3], C.IsAtContractBoard(), C.ContractType.Pve",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Integer(0), Integer(0), Integer(0), Integer(0), Nil, Boolean(false), Integer(2)])"
    );
}
