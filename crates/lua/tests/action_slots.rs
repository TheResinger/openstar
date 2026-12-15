//! `ActionSetLib.IsSlotUnlocked` over `ActionSlotPrereq.tbl` and the type 177 level prerequisites.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::{ActionSetLib, LuaRuntime, Units};

const PLAYER: u32 = 0x10;

fn own_level_at_least(level: u32) -> PrerequisiteRow {
    let e = PrerequisiteEntry { kind: 177, comparison: 4, object: 0, value: level };
    PrerequisiteRow { flags: 0, entries: [e, PrerequisiteEntry::default(), PrerequisiteEntry::default()] }
}

#[test]
fn slots_unlock_with_level() {
    // Three rows: slot 0 needs level 1, slot 2 level 4, slot 1 nothing; a row past the list's size is dropped.
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_prerequisites(HashMap::from([(8235, own_level_at_least(1)), (8237, own_level_at_least(4))]))
            .with_action_slot_prerequisites(&[(0, 8235), (2, 8237), (7, 8235)]),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ActionSetLib).unwrap();
    let ask = |code: &str| -> Vec<String> {
        rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
    };
    const Q: &str = "local A = require 'ActionSetLib' \
        return A.IsSlotUnlocked(0), A.IsSlotUnlocked(1), A.IsSlotUnlocked(2), A.IsSlotUnlocked(3)";
    // No player: InvalidUnit.
    assert_eq!(ask(Q), ["Integer(23)", "Integer(23)", "Integer(23)", "Integer(23)"]);
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| u.level = 3);
    assert_eq!(ask(Q), ["Integer(1)", "Integer(1)", "Integer(2)", "Integer(24)"]);
    units.update(PLAYER, |u| u.level = 4);
    assert_eq!(ask(Q), ["Integer(1)", "Integer(1)", "Integer(1)", "Integer(24)"]);
}
