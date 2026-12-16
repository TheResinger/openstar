//! `AbilityBook.GetAbilitiesList` over the Ability Book.

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AbilityBook, AbilityBookEntry, AnyMessage, CharacterInitialize, SpecChanged};
use openstar_lua::{AbilityBookLib, LuaRuntime, Units};

const STRIKE: u32 = 500; // Assault, two tiers
const RECALL: u32 = 600; // Misc, one tier
const LASER: u32 = 700; // Assault, but kept off the secondary bars

fn spell(base_id: u32, tier: u8, tag: u32, point_cost: u32) -> SpellCast {
    SpellCast { base_id, tier, tags: [tag, 0, 0, 0, 0], ability_point_cost: point_cost, ..Default::default() }
}

fn runtime(player: bool) -> (LuaRuntime, Rc<Units>) {
    let mut laser = spell(LASER, 1, 1, 0);
    laser.ui_flags = 1;
    let mut spells = SpellCasts::from_spells([
        (5001, spell(STRIKE, 1, 1, 0)),
        (5002, spell(STRIKE, 2, 1, 3)),
        (6001, spell(RECALL, 1, 4, 0)),
        (7001, laser),
    ]);
    for (base, tier, id) in [(STRIKE, 1, 5001), (STRIKE, 2, 5002), (RECALL, 1, 6001), (LASER, 1, 7001)] {
        spells.add_tier(base, tier, id);
    }
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    if player {
        units.set_player(Some(1));
    }
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: [(STRIKE, 2), (RECALL, 0), (LASER, 1)]
            .into_iter()
            .map(|(spell4_base_id, tier)| AbilityBookEntry { spell4_base_id, tier, spec_index: 4 })
            .collect(),
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AbilityBookLib).unwrap();
    rt.eval("t", "A = require 'AbilityBook'").unwrap();
    (rt, units)
}

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap())
}

#[test]
fn abilities_by_tag() {
    let (rt, _units) = runtime(true);
    // Tag 0 keeps every combat-listable ability; the laser is kept off.
    assert_eq!(ask(&rt, "#A.GetAbilitiesList(0), A.GetAbilitiesList(0)[1].nId"), "MultiValue([Integer(2), Integer(500)])");
    // Assault: the combat entry, with nMaxTier and the raw tier.
    rt.eval("t", "S = A.GetAbilitiesList(1)[1]").unwrap();
    assert_eq!(
        ask(&rt, "S.nId, S.nMaxTier, S.nCurrentTier, S.bIsActive, S.bCanUseOnSecondaryBars, #S.tTiers"),
        "MultiValue([Integer(500), Integer(2), Integer(2), Boolean(true), Boolean(false), Integer(2)])"
    );
    assert_eq!(
        ask(&rt, "S.tTiers[2].nTier, S.tTiers[2].nTierPointCost, S.tTiers[2].bIsActive, S.tTiers[2].splObject:GetId(), S.tTiers[2].nTierSpellId"),
        "MultiValue([Integer(2), Integer(3), Boolean(true), Integer(5002), Nil])"
    );
    // Misc: the other entry, with nMaxTiers, the tier promoted to 1 and the tier's spell id.
    rt.eval("t", "M = A.GetAbilitiesList(4)").unwrap();
    assert_eq!(
        ask(&rt, "#M, M[1].nId, M[1].nMaxTiers, M[1].nCurrentTier, M[1].bIsActive, M[1].bCanUseOnSecondaryBars"),
        "MultiValue([Integer(1), Integer(600), Integer(1), Integer(1), Boolean(false), Boolean(true)])"
    );
    // The per-tier flag still reads the unpromoted tier.
    assert_eq!(ask(&rt, "M[1].tTiers[1].nTierSpellId, M[1].tTiers[1].bIsActive"), "MultiValue([Integer(6001), Boolean(false)])");
    // Path: none.
    assert_eq!(ask(&rt, "#A.GetAbilitiesList(3)"), "MultiValue([Integer(0)])");
}

#[test]
fn nil_without_a_player() {
    let (rt, _units) = runtime(false);
    assert_eq!(ask(&rt, "A.GetAbilitiesList(1)"), "MultiValue([Nil])");
}

#[test]
fn ability_points_from_the_server() {
    use openstar_lua::openstar_wire::AbilityPoints;
    use openstar_lua::{GameInfo, GameLib};
    let (mut rt, units) = runtime(true);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "G = require 'GameLib'").unwrap();
    assert_eq!(ask(&rt, "G.GetAbilityPoints(), G.GetTotalAbilityPoints()"), "MultiValue([Integer(0), Integer(0)])");
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 3, total_points: 7 }));
    assert_eq!(ask(&rt, "G.GetAbilityPoints(), G.GetTotalAbilityPoints()"), "MultiValue([Integer(3), Integer(7)])");
}

#[test]
fn amp_power() {
    use openstar_lua::openstar_wire::{AmpList, AmpPowerUpdate, RegisterWorldUnit};
    // A fresh store with AMP costs, a level 15 player and two AMPs committed in spec 0.
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_amp_costs([(10u16, 2u32), (11, 3)].into_iter().collect()),
    );
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AbilityBookLib).unwrap();
    rt.eval("t", "A = require 'AbilityBook'").unwrap();
    // Below level 10: none.
    assert_eq!(ask(&rt, "A.GetTotalPower(), A.GetAvailablePower()"), "MultiValue([Integer(0), Integer(0)])");
    units.update(1, |u| u.level = 15);
    units.apply(&AnyMessage::AmpPowerUpdate(AmpPowerUpdate { power_bonus: 2 }));
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![10, 11] }));
    // (15 - 10) * 1.0 + 4 + 2 = 11, less 2 + 3.
    assert_eq!(ask(&rt, "A.GetTotalPower(), A.GetAvailablePower()"), "MultiValue([Integer(11), Integer(6)])");
}

#[test]
fn current_spec_is_one_based_from_0x025e_and_0x0175() {
    let (rt, units) = runtime(true);
    assert_eq!(ask(&rt, "A.GetCurrentSpec()"), "MultiValue([Integer(1)])");
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { unknown_a4: 2, ..Default::default() }));
    assert_eq!(ask(&rt, "A.GetCurrentSpec()"), "MultiValue([Integer(3)])");
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 1, result: 0 }));
    assert_eq!(ask(&rt, "A.GetCurrentSpec()"), "MultiValue([Integer(2)])");
}

#[test]
fn ability_info_from_any_tier_spell() {
    let (rt, _units) = runtime(true);
    // Either tier's Spell4 id names the ability; the entry is the one GetAbilitiesList lists.
    assert_eq!(
        ask(&rt, "A.GetAbilityInfo(5002, 0).nId, A.GetAbilityInfo(5001, 1).nCurrentTier"),
        "MultiValue([Integer(500), Integer(2)])"
    );
    // A tag the ability lacks, an unknown or zero id, a Spell object: nil.
    assert_eq!(
        ask(&rt, "A.GetAbilityInfo(5001, 4), A.GetAbilityInfo(9999, 0), A.GetAbilityInfo(0, 0)"),
        "MultiValue([Nil, Nil, Nil])"
    );
    assert_eq!(ask(&rt, "A.GetAbilityInfo({}, 0)"), "MultiValue([Nil])");
    // A non-combat ability under its own tag; the laser is kept off the combat list here too.
    assert_eq!(ask(&rt, "A.GetAbilityInfo(6001, 4).nId, A.GetAbilityInfo(7001, 0)"), "MultiValue([Integer(600), Nil])");
}

#[test]
fn ability_info_is_nil_with_no_player() {
    let (rt, _units) = runtime(false);
    assert_eq!(ask(&rt, "A.GetAbilityInfo(5001, 0)"), "MultiValue([Nil])");
}
