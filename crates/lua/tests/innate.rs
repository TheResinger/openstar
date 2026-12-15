//! `GameLib.GetClassInnateAbilitySpells` over `Class.tbl`'s innate tiers and the level prerequisites that gate them.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::innate::ClassInnate;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, SpellGo, SpellStart, SpellTargetInfo,
    StanceChanged,
};
use openstar_lua::prerequisite::{compare, PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 0x10;
const STALKER: u32 = 5;

fn level_at_least(level: u32) -> PrerequisiteRow {
    let e = PrerequisiteEntry { kind: 1, comparison: 4, object: 0, value: level };
    PrerequisiteRow { flags: 0, entries: [e, PrerequisiteEntry::default(), PrerequisiteEntry::default()] }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let innate = ClassInnate::from_row([46073, 46074, 38782], [45057, 45058, 46059], [0, 39778, 39779]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_class_innates(HashMap::from([(STALKER, innate), (3, ClassInnate::from_row([58586, 0, 0], [0; 3], [0; 3]))]))
            .with_prerequisites(HashMap::from([(39778, level_at_least(6)), (39779, level_at_least(10))])),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

// Spells the store has no data for answer nil to `GetId`, so the test counts them and checks their type.
const GET: &str = "require 'GameLib' local r = GameLib.GetClassInnateAbilitySpells() local n = 0 \
     for _, s in ipairs(r.tSpells) do if type(s) == 'userdata' then n = n + 1 end end return r.nSpellCount, n";

#[test]
fn innate_tiers_follow_the_level_prerequisites() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, GET), ["Integer(0)", "Integer(0)"]);

    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| {
        u.class_id = STALKER;
        u.level = 5;
    });
    assert_eq!(eval(&rt, GET), ["Integer(1)", "Integer(2)"]);
    units.update(PLAYER, |u| u.level = 6);
    assert_eq!(eval(&rt, GET), ["Integer(2)", "Integer(4)"]);
    units.update(PLAYER, |u| u.level = 50);
    assert_eq!(eval(&rt, GET), ["Integer(3)", "Integer(6)"]);

    // One tier and no passive: the passive is still a spell, of id 0.
    units.update(PLAYER, |u| u.class_id = 3);
    assert_eq!(eval(&rt, GET), ["Integer(1)", "Integer(2)"]);
}

#[test]
fn comparisons() {
    let table = [(1, 5, 5, true), (2, 5, 5, false), (3, 6, 5, true), (4, 5, 5, true), (5, 4, 5, true), (6, 6, 5, false), (7, 5, 5, false)];
    for (c, a, v, want) in table {
        assert_eq!(compare(c, a, v), want, "comparison {c}: {a} vs {v}");
    }
}

/// A cast of `spell` by the player with a target node on it.
fn cast_on_player(units: &Units, casting_id: u32, spell: u32) {
    units.apply(&AnyMessage::SpellStart(SpellStart {
        casting_id,
        spell4_id: spell,
        caster_unit_id: PLAYER,
        target_unit_id: PLAYER,
        ..Default::default()
    }));
    units.apply(&AnyMessage::SpellGo(SpellGo {
        casting_id,
        targets: vec![SpellTargetInfo { unit_id: PLAYER, ..Default::default() }],
        ..Default::default()
    }));
}

#[test]
fn current_innate_follows_the_stance() {
    let (rt, units) = runtime();
    const ACTIVE: &str = "require 'GameLib' return GameLib.IsCurrentInnateAbilityActive()";
    assert_eq!(eval(&rt, ACTIVE), ["Boolean(false)"], "no player");
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| {
        u.class_id = STALKER;
        u.level = 6;
    });

    // Unselected (index 4) reads the second passive.
    cast_on_player(&units, 1, 45058);
    assert_eq!(eval(&rt, ACTIVE), ["Boolean(true)"]);

    drop(units.drain_ui_events());
    let stance = |i| units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: i }));
    stance(1);
    assert_eq!(eval(&rt, ACTIVE), ["Boolean(false)"], "tier 1's active 46074 is not on the player");
    cast_on_player(&units, 2, 46074);
    assert_eq!(eval(&rt, ACTIVE), ["Boolean(true)"]);
    // Tier 2 needs level 10: ignored, no event.
    stance(2);
    assert_eq!(eval(&rt, ACTIVE), ["Boolean(true)"]);
    let names: Vec<_> = units.drain_ui_events().iter().map(|e| e.name).collect();
    assert_eq!(names, ["StanceChanged"]);
}
