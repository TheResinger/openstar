//! The `Spell` library beside the `Game.Spell` class: `Spell.is`, `Spell.ShowFloater` and the enums.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{LuaRuntime, LuaSpell, LuaUnit, SpellLib, Units};

fn runtime() -> LuaRuntime {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(SpellLib).unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn spell_is_preloaded_with_the_clients_enums() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "assert(Spell == nil) require 'Spell' local e = Spell.CodeEnumSpellEffectType \
             return e.Damage, e.Heal, e.DistanceDependentDamage, e.DistributedDamage, e.HealShields, \
             Spell.CodeEnumCastResult.Ok, Spell.CodeEnumCastResult.SpellCooldown, Spell.CodeEnumCastMethod.Multiphase, \
             Spell.CombatMessageType.SpellFailure, Spell.CodeEnumSpellClass.DebuffDispellable, Spell.CodeEnumSpellTag.MTX"
        ),
        [
            "Integer(8)",
            "Integer(10)",
            "Integer(12)",
            "Integer(33)",
            "Integer(118)",
            "Integer(0)",
            "Integer(15)",
            "Integer(8)",
            "Integer(25)",
            "Integer(38)",
            "Integer(11)"
        ]
    );
}

#[test]
fn spell_is_checks_for_a_spell() {
    let rt = runtime();
    rt.lua().globals().set("s", LuaSpell(1234)).unwrap();
    rt.lua().globals().set("u", LuaUnit(1)).unwrap();
    assert_eq!(
        eval(&rt, "require 'Spell' return Spell.is(s), Spell.is(u), Spell.is({}), Spell.is(nil)"),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn show_floater_fires_generic_floater() {
    let rt = runtime();
    rt.lua().globals().set("u", LuaUnit(99)).unwrap();
    rt.eval(
        "t",
        "require 'Spell' Got = {} Obj = {} \
         function Obj:OnGenericFloater(unit, text) Got[#Got + 1] = { unit, text } end \
         Apollo.RegisterEventHandler('GenericFloater', 'OnGenericFloater', Obj) \
         Spell.ShowFloater(nil, u, nil, 'Immune') Spell.ShowFloater(nil, nil, nil, 5) Spell.ShowFloater()",
    )
    .unwrap();
    // Unit 99 is not in the store, so the client passes no unit; the text is empty unless a string or number.
    assert_eq!(
        eval(&rt, "return #Got, Got[1][1], Got[1][2], Got[2][2], Got[3][2]"),
        ["Integer(3)", "Nil", "String(\"Immune\")", "String(\"5\")", "String(\"\")"]
    );
}
