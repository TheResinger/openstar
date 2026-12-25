//! A unit's name, race, class, sex, kind name and premium tier from its 0x0262 body (`FUN_140456960`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountTier, AnyMessage, RegisterUnitCreature, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::{LuaRuntime, LuaUnit, UnitState, Units, UNKNOWN_NAME_TEXT};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let names = HashMap::from([(100, "Bloodwing Swooper".to_string()), (101, String::new())]);
    let texts = HashMap::from([(UNKNOWN_NAME_TEXT, "Unknown".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_creature_names(names).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn register(units: &Units, id: u32, kind: RegisterUnitKindBody) {
    let m = RegisterWorldUnit { unit_id: id, kind_body_08: kind, ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
}

fn creature(id: u32) -> RegisterUnitKindBody {
    RegisterUnitKindBody::NonPlayer(RegisterUnitCreature { creature_record_id: id, ..Default::default() })
}

fn identity(rt: &LuaRuntime, id: u32) -> Vec<String> {
    rt.lua().globals().set("U", LuaUnit(id)).unwrap();
    eval(rt, "return U:GetName(), U:GetRaceId(), U:GetClassId(), U:GetGender(), U:GetType(), U:GetPremiumTier()")
}

#[test]
fn a_player_is_who_its_body_says() {
    let (rt, units) = runtime();
    let body = RegisterUnitKind20 {
        character_key_08: 7,
        unknown_10: 1,
        name_18: "Tessa".into(),
        race: 3,
        class: 7,
        sex: 1,
        unknown_74: 1,
        unknown_78: 42,
        ..Default::default()
    };
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(body));
    assert_eq!(
        identity(&rt, 0x10),
        ["String(\"Tessa\")", "Integer(3)", "Integer(7)", "Integer(1)", "String(\"Player\")", "Integer(1)"]
    );
    assert_eq!(units.get(0x10).unwrap().title, 42);
}

#[test]
fn a_premium_tier_of_255_is_stored_as_0_and_account_tier_updates_the_player() {
    let (rt, units) = runtime();
    let body = RegisterUnitKind20 { name_18: "Tessa".into(), unknown_74: 0xff, ..Default::default() };
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(body));
    units.set_player(Some(0x10));
    assert_eq!(identity(&rt, 0x10)[5], "Integer(0)");
    units.apply(&AnyMessage::AccountTier(AccountTier { tier: 1 }));
    assert_eq!(identity(&rt, 0x10)[5], "Integer(1)");
}

#[test]
fn a_creature_takes_its_creature2_name() {
    let (rt, units) = runtime();
    register(&units, 0x20, creature(100));
    // No display info is resolved: race 0, sex 2, class 0 (module docs).
    assert_eq!(
        identity(&rt, 0x20),
        ["String(\"Bloodwing Swooper\")", "Integer(0)", "Integer(0)", "Integer(2)", "String(\"NonPlayer\")", "Integer(0)"]
    );
    // A row with no name is "Unknown"; a creature the tables do not have keeps no name.
    register(&units, 0x21, creature(101));
    register(&units, 0x22, creature(999));
    assert_eq!(identity(&rt, 0x21)[0], "String(\"Unknown\")");
    assert_eq!(identity(&rt, 0x22)[..2], ["String(\"\")", "Integer(1)"]);
}

#[test]
fn creature_get_name_reads_the_row_without_a_unit() {
    let (rt, _) = runtime();
    openstar_lua::ingame::install_ingame_globals(rt.lua()).unwrap();
    assert_eq!(
        eval(&rt, "return Creature_GetName(100), Creature_GetName('100'), Creature_GetName(101)"),
        ["String(\"Bloodwing Swooper\")", "String(\"Bloodwing Swooper\")", "String(\"\")"]
    );
    // An unknown row, 0 and a non-number return no values.
    assert_eq!(
        eval(
            &rt,
            "return select('#', Creature_GetName(999)), select('#', Creature_GetName(0)), \
             select('#', Creature_GetName({}))"
        ),
        ["Integer(0)", "Integer(0)", "Integer(0)"]
    );
}

#[test]
fn a_missing_unit_answers_as_the_client_does() {
    let (rt, _) = runtime();
    rt.lua().globals().set("U", LuaUnit(0x99)).unwrap();
    assert_eq!(
        eval(
            &rt,
            "return U:GetName(), U:GetRaceId(), select('#', U:GetClassId()), select('#', U:GetGender()), U:GetType()"
        ),
        ["String(\"\")", "Nil", "Integer(0)", "Integer(0)", "String(\"\")"]
    );
}

// FUN_14045ba60: a unit without a creature record (a player, or a creature whose Creature2 row is not known) ranks 1;
// a missing unit raises.
#[test]
fn a_unit_without_a_creature_record_ranks_1() {
    let (rt, units) = runtime();
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    register(&units, 0x20, creature(100));
    for id in [0x10, 0x20] {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        assert_eq!(eval(&rt, "return U:GetRank()"), ["Integer(1)"]);
    }
    rt.lua().globals().set("U", LuaUnit(0x99)).unwrap();
    let err = rt.eval("t", "return U:GetRank()").unwrap_err().to_string();
    assert!(err.contains("invalid unit"), "{err}");
}

// FUN_1406568b0 / FUN_14064a260 without a creature record: not rare, no archetype; a missing unit raises / nil.
#[test]
fn rarity_and_archetype_without_a_record() {
    let (rt, units) = runtime();
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    rt.lua().globals().set("U", LuaUnit(0x10)).unwrap();
    assert_eq!(eval(&rt, "return U:IsRare(), U:IsElite(), U:GetArchetype()"), ["Boolean(false)", "Boolean(false)", "Nil"]);
    rt.lua().globals().set("U", LuaUnit(0x99)).unwrap();
    assert_eq!(eval(&rt, "return U:GetArchetype()"), ["Nil"]);
    for call in ["return U:IsRare()", "return U:IsElite()"] {
        let err = rt.eval("t", call).unwrap_err().to_string();
        assert!(err.contains("invalid unit"), "{err}");
    }
}

#[test]
fn certain_death_against_the_players_level() {
    use openstar_lua::openstar_rules::FormulaRow;
    // GameFormula 1317 pulling the player's item level all the way to its level.
    let pull = FormulaRow { floats: [1.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([(1317, pull)])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    register(&units, 0x20, creature(100));
    let check = |id| {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        eval(&rt, "return U:IsCertainDeath()")
    };
    // No local player yet.
    assert_eq!(check(0x20), ["Nil"]);
    units.set_player(Some(0x10));
    // A player-controlled unit and a missing one: nil.
    assert_eq!(check(0x10), ["Nil"]);
    assert_eq!(check(0x99), ["Nil"]);
    // No items and no creature tables: the player's level against the creature's.
    units.update(0x10, |u| u.level = 10);
    units.update(0x20, |u| u.level = 10);
    assert_eq!(check(0x20), ["Boolean(true)"]);
    units.update(0x20, |u| u.level = 9);
    assert_eq!(check(0x20), ["Boolean(false)"]);
}

#[test]
fn a_pet_names_its_owner() {
    use openstar_lua::openstar_wire::RegisterUnitScanBot;
    let (rt, units) = runtime();
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    let bot = |owner| RegisterUnitKindBody::ScanBot(RegisterUnitScanBot { owner_unit_id: owner, ..Default::default() });
    register(&units, 0x20, bot(0x10));
    register(&units, 0x21, bot(0x99));
    let owner = |id| {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        eval(&rt, "local o = U:GetUnitOwner() return o and o:GetName()")
    };
    assert_eq!(owner(0x20), ["String(\"Unknown\")"]);
    // An unknown owner, a unit of another kind, a missing unit.
    assert_eq!(owner(0x21), ["Nil"]);
    assert_eq!(owner(0x10), ["Nil"]);
    assert_eq!(owner(0x77), ["Nil"]);
}

#[test]
fn player_character_level_and_ride_queries() {
    let (rt, units) = runtime();
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    register(&units, 0x20, creature(100));
    register(&units, 0x30, creature(100));
    units.set_player(Some(0x10));
    units.update(0x10, |u| u.level = 10);
    units.update(0x20, |u| {
        u.level = 12;
        u.scaled_level = 14;
    });
    // 0x30 is a mount the player rides.
    units.update(0x30, |u| u.kind = 7);
    units.update(0x10, |u| u.riding = (0x30, 0, 0));
    let g = rt.lua().globals();
    g.set("P", LuaUnit(0x10)).unwrap();
    g.set("C", LuaUnit(0x20)).unwrap();
    g.set("M", LuaUnit(0x30)).unwrap();
    g.set("X", LuaUnit(0x99)).unwrap();
    assert_eq!(
        eval(&rt, "return P:IsThePlayer(), C:IsThePlayer(), P:IsACharacter(), C:IsACharacter(), X:IsACharacter()"),
        ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
    // The other's effective level minus this one's; nil with a missing unit.
    assert_eq!(
        eval(&rt, "return P:GetLevelDifferential(C), C:GetLevelDifferential(P), P:GetLevelDifferential(X)"),
        ["Integer(4)", "Integer(-4)", "Nil"]
    );
    assert_eq!(eval(&rt, "return P:GetVehicle() == M, P:GetUnitMount() == M, C:GetVehicle()"), [
        "Boolean(true)",
        "Boolean(true)",
        "Nil"
    ]);
    // A vehicle (kind 3) is no mount.
    units.update(0x30, |u| u.kind = 3);
    assert_eq!(eval(&rt, "return P:GetVehicle() == M, P:GetUnitMount()"), ["Boolean(true)", "Nil"]);
    // No creature tables: no group value, soft kill, not scaled; no group: not in yours.
    assert_eq!(
        eval(&rt, "return C:GetGroupValue(), C:IsSoftKill(), C:IsScaled(), C:IsInYourGroup(), X:IsSoftKill()"),
        ["Integer(0)", "Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn the_effective_item_level_is_the_players_average() {
    use openstar_lua::openstar_rules::creature::average_item_level;
    let (rt, units) = runtime();
    register(&units, 0x10, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    register(&units, 0x20, creature(100));
    units.set_player(Some(0x10));
    units.update(0x10, |u| u.level = 12);
    let read = |id| {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        eval(&rt, "return U:GetEffectiveItemLevel()")
    };
    // Nothing equipped: the average FUN_1403a7c50 gives with no items.
    let expected = average_item_level(Vec::new(), &HashMap::new(), 12);
    rt.lua().globals().set("U", LuaUnit(0x10)).unwrap();
    rt.lua().globals().set("X", f64::from(expected)).unwrap();
    assert_eq!(eval(&rt, "return U:GetEffectiveItemLevel() == X"), ["Boolean(true)"]);
    // Any other unit reads 0; a missing one nil.
    assert_eq!(read(0x20), ["Integer(0)"]);
    assert_eq!(read(0x99), ["Nil"]);
}

#[test]
fn a_name_is_a_string_whatever_the_unit() {
    let units = std::rc::Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(std::rc::Rc::clone(&units));
    units.insert(7, UnitState::default());
    // One without a name (a drop of account currency under the mouse) and one that has gone: the tooltip formats both.
    for id in [7, 8] {
        rt.lua().globals().set("U", LuaUnit(id)).unwrap();
        assert_eq!(rt.lua().load("return string.format('%s.', U:GetName())").eval::<String>().unwrap(), ".");
    }
}
