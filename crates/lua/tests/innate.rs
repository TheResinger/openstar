//! `GameLib.GetClassInnateAbilitySpells` over `Class.tbl`'s innate tiers and the level prerequisites that gate them.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::innate::ClassInnate;
use openstar_lua::openstar_rules::cast::{SpellCast, SpellCasts};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, SpellCooldown, SpellGo, SpellStart,
    SpellTargetInfo, StanceChanged,
};
use openstar_lua::ClientRequest;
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
            .with_prerequisites(HashMap::from([(39778, level_at_least(6)), (39779, level_at_least(10))]))
            // Tier 1's passive waits on the global cooldown (`globalCooldownEnum` 0), tier 2's does not.
            .with_spells(SpellCasts::from_spells([
                (45058, SpellCast::default()),
                (46059, SpellCast { global_cooldown: 1, ..Default::default() }),
            ])),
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

#[test]
fn current_innate_index_and_selecting_a_tier() {
    let (rt, units) = runtime();
    const GET: &str = "require 'GameLib' return GameLib.GetNumClassInnateAbilitySpells(), \
        GameLib.GetCurrentClassInnateAbilityIndex(), GameLib.GetCurrentClassInnateAbilitySpell():GetId()";
    let set = |n: &str| eval(&rt, &format!("require 'GameLib' return GameLib.SetCurrentClassInnateAbilityIndex({n})"));
    // No record: no tiers, index 1, spell 0 (which the store does not know, so its id is nil).
    assert_eq!(eval(&rt, GET), ["Integer(0)", "Integer(1)", "Nil"]);
    assert_eq!(set("2"), ["Integer(2)"]);
    assert!(units.drain_requests().is_empty());

    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| {
        u.class_id = STALKER;
        u.level = 50;
    });
    // Unselected: index 4 (shown as 5) reads tier 1's passive.
    assert_eq!(eval(&rt, GET), ["Integer(3)", "Integer(5)", "Integer(45058)"]);

    let sent = |units: &Units| -> Vec<u8> {
        units
            .drain_requests()
            .into_iter()
            .filter_map(|r| match r {
                ClientRequest::SetInnateIndex(m) => Some(m.innate_index),
                _ => None,
            })
            .collect()
    };
    // Past the tiers, and 0 or a negative (0 stays 0, which is tier 0; -1 reads as past the tiers).
    set("4");
    set("-1");
    assert_eq!(sent(&units), Vec::<u8>::new());
    set("'1'");
    assert_eq!(sent(&units), [0]);
    assert_eq!(eval(&rt, GET)[1], "Integer(1)");
    // The current tier sends nothing.
    set("1");
    assert_eq!(sent(&units), Vec::<u8>::new());

    // While the global cooldown runs, tier 1 (its passive uses it) is refused and tier 2 is not.
    units.set_clock(0);
    let gcd = SpellCooldown { r#type: 0, spell4_id: 0, cooldown_id: 0, duration_ms: 1000 };
    units.apply(&AnyMessage::SpellCooldown(gcd));
    set("2");
    assert_eq!(sent(&units), Vec::<u8>::new());
    set("3");
    assert_eq!(sent(&units), [2]);
    units.set_clock(1000);
    set(2.9.to_string().as_str());
    assert_eq!(sent(&units), [1]);
    // Tier 1's active, 46074, is not in the store: its id is nil.
    assert_eq!(eval(&rt, GET)[1..], ["Integer(2)", "Nil"]);
}

/// A player of `class` (mechanic `mechanic`, one innate tier) with the surge and overdrive rows as `formulas`.
fn mechanic_runtime(mechanic: u32, formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
    let innate = ClassInnate::from_row([100, 0, 0], [101, 0, 0], [0; 3]).with_mechanic(mechanic);
    let units = Rc::new(Units::new(formulas).with_class_innates(HashMap::from([(7, innate)])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| u.class_id = 7);
    (rt, units)
}

const SURGE_OVERDRIVE: &str = "require 'GameLib' return GameLib.IsSpellSurgeActive(), GameLib.IsOverdriveActive()";

#[test]
fn spell_surge_is_mechanic_4_holding_the_formula_spell() {
    // Without GameFormula 0x391 the spell is 0x863f.
    let (rt, units) = mechanic_runtime(4, Formulas::from_rows([]));
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(false)"]);
    cast_on_player(&units, 1, 0x863f);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(true)", "Boolean(false)"]);

    let mut row = openstar_lua::openstar_rules::FormulaRow::default();
    row.ints[0] = 4000;
    let (rt, units) = mechanic_runtime(4, Formulas::from_rows([(0x391, row)]));
    cast_on_player(&units, 1, 0x863f);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(false)"], "the row names another spell");
    cast_on_player(&units, 2, 4000);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(true)", "Boolean(false)"]);
}

#[test]
fn overdrive_is_mechanic_5_holding_the_formula_spell() {
    let (rt, units) = mechanic_runtime(5, Formulas::from_rows([]));
    cast_on_player(&units, 1, 0xb4c9);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(true)"]);

    // The row's dataint02 (`+0xc`), not its dataint0.
    let mut row = openstar_lua::openstar_rules::FormulaRow::default();
    row.ints[0] = 5000;
    row.ints[2] = 5002;
    let (rt, units) = mechanic_runtime(5, Formulas::from_rows([(0x2a0, row)]));
    cast_on_player(&units, 1, 5000);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(false)"]);
    cast_on_player(&units, 2, 5002);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(true)"]);
}

#[test]
fn other_mechanics_and_no_record_answer_false() {
    for mechanic in [0, 1, 2, 6] {
        let (rt, units) = mechanic_runtime(mechanic, Formulas::from_rows([]));
        cast_on_player(&units, 1, 0x863f);
        cast_on_player(&units, 2, 0xb4c9);
        assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(false)"], "mechanic {mechanic}");
    }
    // A class with no innate record.
    let (rt, units) = mechanic_runtime(5, Formulas::from_rows([]));
    units.update(PLAYER, |u| u.class_id = 8);
    cast_on_player(&units, 1, 0xb4c9);
    assert_eq!(eval(&rt, SURGE_OVERDRIVE), ["Boolean(false)", "Boolean(false)"]);
}
