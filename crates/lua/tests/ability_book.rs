//! `AbilityBook.GetAbilitiesList` over the Ability Book.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AbilityBook, AbilityBookEntry, AnyMessage, CharacterInitialize, SpecChanged};
use openstar_lua::{AbilityBookLib, AmpRow, AmpTable, ClientRequest, LuaRuntime, Units};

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
    units.drain_ui_events();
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
    // Assault: the combat entry, with the raw tier.
    rt.eval("t", "S = A.GetAbilitiesList(1)[1]").unwrap();
    assert_eq!(
        ask(&rt, "S.nId, S.nMaxTiers, S.nCurrentTier, S.bIsActive, S.bCanUseOnSecondaryBars, #S.tTiers"),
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
fn an_entry_tells_the_levels_and_the_prerequisite() {
    use openstar_lua::openstar_wire::RegisterWorldUnit;
    let mut spells = SpellCasts::from_spells([(5001, spell(STRIKE, 1, 1, 0)), (5002, spell(STRIKE, 2, 1, 3))]);
    spells.add_tier(STRIKE, 1, 5001);
    spells.add_tier(STRIKE, 2, 5002);
    spells.add_spell_level_with_prerequisite(3, 5001, 8, 77);
    spells.set_tier_level(2, 10);
    let failures = HashMap::from([(77, "(Unlocked through AMPs)".to_owned())]);
    let units = Units::new(Formulas::from_rows([])).with_spells(spells).with_prerequisite_failure_texts(failures);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
    units.set_player(Some(1));
    units.update(1, |u| (u.class_id, u.level) = (3, 10));
    let entry = AbilityBookEntry { spell4_base_id: STRIKE, tier: 0, spec_index: 4 };
    units.apply(&AnyMessage::AbilityBook(AbilityBook { entries: vec![entry] }));
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AbilityBookLib).unwrap();
    rt.eval("t", "A = require 'AbilityBook' T = A.GetAbilitiesList(1)[1].tTiers").unwrap();
    // The first tier has the class's level and prerequisite, which locks the whole ability; the second its tier's level.
    assert_eq!(
        ask(&rt, "T[1].nLevelReq, T[1].bCanPurchase, T[1].bPrereqLocked, T[1].strPrereqFailure"),
        "MultiValue([Integer(8), Boolean(false), Boolean(true), String(\"(Unlocked through AMPs)\")])"
    );
    assert_eq!(ask(&rt, "T[2].nLevelReq, T[2].bCanPurchase, T[2].bPrereqLocked"), "MultiValue([Integer(10), Boolean(true), Boolean(true)])");
    units.update(1, |u| u.level = 9);
    assert_eq!(ask(&rt, "A.GetAbilitiesList(1)[1].tTiers[2].bCanPurchase"), "MultiValue([Boolean(false)])");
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
        Units::new(Formulas::from_rows([])).with_amp_table(AmpTable::new(
            [(10, AmpRow { power_cost: 2, ..Default::default() }), (11, AmpRow { power_cost: 3, ..Default::default() })],
            [],
        )),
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
fn the_amp_tables_outlive_a_world_change() {
    let (rt, units) = respec_runtime(20);
    let amps = "local t = A.GetEldanAugmentationData(1) \
        return t.tCategories[2].nId, t.tCategories[2].tUnlockedCategories[1].nUnlockCategoryId, #t.tAugments";
    let before = format!("{:?}", rt.eval("t", amps).unwrap());
    units.change_world(1);
    units.apply(&AnyMessage::RegisterWorldUnit(openstar_lua::openstar_wire::RegisterWorldUnit {
        unit_id: 1,
        ..Default::default()
    }));
    units.set_player(Some(1));
    assert_eq!(format!("{:?}", rt.eval("t", amps).unwrap()), before);
    assert_eq!(before, "MultiValue([Integer(2), Integer(2), Integer(4)])");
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

/// AMPs 10 <- 11 <- 12 (each requires the one before) in category 1, 1, 2, and 13 in category 2, all committed in
/// spec 0, for a level `level` player.
fn respec_runtime(level: u32) -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::openstar_wire::{AmpList, RegisterWorldUnit};
    let row =
        |power_cost, category_id, required_id| AmpRow { power_cost, category_id, required_id, ..Default::default() };
    let table = AmpTable::new([(10, row(2, 1, 0)), (11, row(3, 1, 10)), (12, row(4, 2, 11)), (13, row(5, 2, 0))], [1, 2]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_amp_table(table));
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
    units.set_player(Some(1));
    units.update(1, |u| u.level = level);
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![10, 11, 12, 13] }));
    // The registration's `UnitCreated`.
    units.drain_ui_events();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AbilityBookLib).unwrap();
    rt.eval("t", "A = require 'AbilityBook'").unwrap();
    (rt, units)
}

#[test]
fn amp_respec_costs() {
    let (rt, _units) = respec_runtime(50);
    // GameFormula 1118's defaults at level 50.
    let mult = ((50.0f32 - 4.6).powf(4.0) * 0.117_692 / 45.0) as i64;
    let cost = |e: &str| ask(&rt, &format!("A.GetEldanAugmentationRespecCost({e})"));
    let num = |n: i64| format!("MultiValue([Integer({n})])");
    assert_eq!(cost("0, 0"), num(14 * mult));
    assert_eq!(cost("1, 1"), num(5 * mult));
    assert_eq!(cost("1, 2"), num(9 * mult));
    // An unknown category or AMP, or an AMP not committed: 0.
    assert_eq!(cost("1, 3"), num(0));
    assert_eq!(cost("2, 99"), num(0));
    // Single: the AMP and its dependents 11 and 12, scaled by GameFormula 1190 (1.1).
    assert_eq!(cost("2, 10"), num((mult as f32 * 1.1 * 9.0) as i64));
    assert_eq!(cost("2, 12"), num((mult as f32 * 1.1 * 4.0) as i64));
    // A type past 2: false.
    assert_eq!(cost("3, 0"), "MultiValue([Boolean(false)])");
}

#[test]
fn amp_respec_cost_multiplier_is_at_least_one() {
    let (rt, _units) = respec_runtime(1);
    assert_eq!(ask(&rt, "A.GetEldanAugmentationRespecCost(0, 0)"), "MultiValue([Integer(14)])");
}

#[test]
fn amp_respec_natives_need_a_player() {
    let (rt, units) = respec_runtime(50);
    units.set_player(None);
    assert_eq!(
        ask(&rt, "A.GetEldanAugmentationRespecCost(0, 0), A.RespecEldanAugmentations(0, 0), A.ClearCachedEldanAugmentationSpec()"),
        "MultiValue([Boolean(false), Boolean(false), Boolean(false)])"
    );
    assert!(units.drain_requests().is_empty());
}

#[test]
fn paid_respec_sends_0x0151() {
    use openstar_lua::openstar_wire::RespecAmps;
    let (rt, units) = respec_runtime(50);
    // An unknown category or AMP, a type past 2: refused.
    assert_eq!(
        ask(&rt, "A.RespecEldanAugmentations(1, 3), A.RespecEldanAugmentations(2, 99), A.RespecEldanAugmentations(3, 0)"),
        "MultiValue([Boolean(false), Boolean(false), Boolean(false)])"
    );
    assert!(units.drain_requests().is_empty());
    assert_eq!(ask(&rt, "A.RespecEldanAugmentations(1, 2)"), "MultiValue([Boolean(true)])");
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::RespecAmps(RespecAmps { spec_index: 0, respec_type: 1, id: 2 })]
    );
    assert!(units.drain_ui_events().is_empty());
    // In combat: refused.
    units.update(1, |u| u.in_combat = true);
    assert_eq!(
        ask(&rt, "A.RespecEldanAugmentations(0, 0), A.ClearCachedEldanAugmentationSpec()"),
        "MultiValue([Boolean(false), Boolean(false)])"
    );
    assert!(units.drain_requests().is_empty());
}

#[test]
fn free_respec_undoes_pending_amps() {
    let (rt, units) = respec_runtime(50);
    // Spec 1 has nothing committed, so every respec there is free.
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 1, result: 0 }));
    units.drain_ui_events();
    let fired = |units: &Units| units.drain_ui_events().iter().map(|e| e.name).collect::<Vec<_>>();
    units.set_pending_amps(vec![10, 11, 12, 13]);
    assert_eq!(ask(&rt, "A.RespecEldanAugmentations(1, 1)"), "MultiValue([Boolean(true)])");
    assert_eq!(units.pending_amps(), vec![12, 13]);
    assert_eq!(fired(&units), vec!["CharacterEldanAugmentationsUpdated"]);
    units.set_pending_amps(vec![10, 11, 12, 13]);
    // Single on a pending AMP: it and its dependents.
    assert_eq!(ask(&rt, "A.RespecEldanAugmentations(2, 10)"), "MultiValue([Boolean(true)])");
    assert_eq!(units.pending_amps(), vec![13]);
    assert_eq!(ask(&rt, "A.RespecEldanAugmentations(0, 0)"), "MultiValue([Boolean(true)])");
    assert!(units.pending_amps().is_empty());
    assert!(units.drain_requests().is_empty());
    // ClearCachedEldanAugmentationSpec empties the pending list too.
    units.set_pending_amps(vec![13]);
    assert_eq!(ask(&rt, "A.ClearCachedEldanAugmentationSpec()"), "MultiValue([Boolean(true)])");
    assert!(units.pending_amps().is_empty());
}

/// Unlocks the action sets in `sets` (0x019D with `set_flags` bit 0).
fn unlock(units: &Units, sets: &[u8]) {
    use openstar_lua::openstar_wire::ActionSet;
    for &action_set_index in sets {
        let m = ActionSet { action_set_index, set_flags: 1, result: 1, entries: Vec::new() };
        units.apply(&AnyMessage::ActionSet(m));
    }
}

fn spec_events(units: &Units) -> Vec<String> {
    units.drain_ui_events().iter().map(|e| format!("{} {:?}", e.name, e.args)).collect()
}

#[test]
fn set_current_spec_sends_0x0174_or_refuses() {
    use openstar_lua::openstar_wire::SetSpec;
    let (rt, units) = runtime(false);
    // No player: false.
    assert_eq!(ask(&rt, "A.SetCurrentSpec(2), A.NextSpec(), A.PrevSpec()"), "MultiValue([Boolean(false), Boolean(false), Boolean(false)])");
    units.set_player(Some(1));
    unlock(&units, &[0, 2]);
    // A locked or out-of-range spec: false, nothing sent.
    assert_eq!(ask(&rt, "A.SetCurrentSpec(2), A.SetCurrentSpec(5), A.SetCurrentSpec(-1)"), "MultiValue([Boolean(false), Boolean(false), Boolean(false)])");
    assert!(units.drain_requests().is_empty());
    // Spec 3 (index 2): sent, nothing returned.
    assert_eq!(ask(&rt, "A.SetCurrentSpec(3)"), "MultiValue([])");
    assert_eq!(units.drain_requests(), vec![ClientRequest::SetSpec(SetSpec { spec_index: 2 })]);
    // The current spec (0 reads as the first): SpecChanged(1, NoChange) locally.
    assert_eq!(ask(&rt, "A.SetCurrentSpec(0)"), "MultiValue([])");
    assert!(units.drain_requests().is_empty());
    assert_eq!(spec_events(&units), ["SpecChanged [Int(1), Int(2)]"]);
    // The controlled unit in combat: SpecChanged(3, InCombat).
    use openstar_lua::openstar_wire::RegisterWorldUnit;
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
    units.update(1, |u| u.in_combat = true);
    units.drain_ui_events();
    ask(&rt, "A.SetCurrentSpec(3)");
    assert!(units.drain_requests().is_empty());
    assert_eq!(spec_events(&units), ["SpecChanged [Int(3), Int(3)]"]);
}

#[test]
fn next_and_prev_spec_skip_locked_sets_and_wrap() {
    use openstar_lua::openstar_wire::SetSpec;
    let (rt, units) = runtime(true);
    unlock(&units, &[0, 2]);
    let sent = |units: &Units| units.drain_requests();
    assert_eq!(ask(&rt, "A.NextSpec()"), "MultiValue([])");
    assert_eq!(sent(&units), vec![ClientRequest::SetSpec(SetSpec { spec_index: 2 })]);
    // Back from spec 0 wraps to 3, which is locked, then 2.
    ask(&rt, "A.PrevSpec()");
    assert_eq!(sent(&units), vec![ClientRequest::SetSpec(SetSpec { spec_index: 2 })]);
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 2, result: 0 }));
    ask(&rt, "A.NextSpec()");
    assert_eq!(sent(&units), vec![ClientRequest::SetSpec(SetSpec { spec_index: 0 })]);
    // Only the current set unlocked: it comes back to itself, NoChange.
    let (rt, units) = runtime(true);
    unlock(&units, &[0]);
    ask(&rt, "A.NextSpec()");
    assert!(units.drain_requests().is_empty());
    assert_eq!(spec_events(&units), ["SpecChanged [Int(1), Int(2)]"]);
}

#[test]
fn commit_sends_the_committed_and_staged_amps() {
    use openstar_lua::openstar_wire::CommitAmpSpec;
    let (rt, units) = respec_runtime(50);
    assert_eq!(ask(&rt, "A.IsLASChangeActive()"), "MultiValue([Boolean(false)])");
    // Nothing staged: true, nothing sent.
    assert_eq!(ask(&rt, "A.CommitEldanAugmentationSpec()"), "MultiValue([Boolean(true)])");
    assert!(units.drain_requests().is_empty());
    units.set_pending_amps(vec![14]);
    assert_eq!(ask(&rt, "A.CommitEldanAugmentationSpec()"), "MultiValue([Boolean(true)])");
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::CommitAmpSpec(CommitAmpSpec { amp_ids: vec![10, 11, 12, 13, 14] })]
    );
    assert!(units.pending_amps().is_empty());
    // In combat: false, the staged AMPs stay.
    units.set_pending_amps(vec![13]);
    units.update(1, |u| u.in_combat = true);
    assert_eq!(ask(&rt, "A.CommitEldanAugmentationSpec()"), "MultiValue([Boolean(false)])");
    assert_eq!(units.pending_amps(), vec![13]);
}

const BOLT: u32 = 800; // Assault, not in the book, costs 100 credits to train
const SCAN: u32 = 900; // Path

/// The book of [`runtime`] plus BOLT (tier 0 in every spec) and a path ability, for a registered level 10 player of
/// class 2 holding `credits`.
fn activate_runtime(credits: u64) -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::openstar_wire::RegisterWorldUnit;
    use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
    let mut bolt = spell(BOLT, 1, 1, 0);
    bolt.training_cost = 100;
    let mut spells = SpellCasts::from_spells([
        (5001, spell(STRIKE, 1, 1, 0)),
        (5002, spell(STRIKE, 2, 1, 3)),
        (5011, spell(STRIKE, 11, 1, 0)),
        (6001, spell(RECALL, 1, 4, 0)),
        (8001, bolt),
        (9001, spell(SCAN, 1, 3, 0)),
    ]);
    for (base, tier, id) in [(STRIKE, 1, 5001), (STRIKE, 2, 5002), (STRIKE, 11, 5011), (RECALL, 1, 6001), (BOLT, 1, 8001), (SCAN, 1, 9001)] {
        spells.add_tier(base, tier, id);
    }
    // Class 2: tier 1 at level 5, tier 2 at level 20 behind prerequisite 77 (level 30); class 3 needs level 40.
    spells.add_spell_level(2, 5001, 5);
    spells.add_spell_level_with_prerequisite(2, 5002, 20, 77);
    spells.add_spell_level(3, 5001, 40);
    let level_30 = PrerequisiteEntry { kind: 1, comparison: 4, object: 0, value: 30 };
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_spells(spells)
            .with_prerequisites(HashMap::from([(77, PrerequisiteRow { flags: 0, entries: [level_30, Default::default(), Default::default()] })]))
            .with_prerequisite_failure_texts(HashMap::from([(77, "Reach level 30".to_string())])),
    );
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
    units.set_player(Some(1));
    units.update(1, |u| {
        u.level = 10;
        u.class_id = 2;
    });
    let mut totals = [0u64; 15];
    totals[0] = credits;
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { currency_totals: totals, ..Default::default() }));
    // 0x025E also asks for the key sets.
    units.drain_requests();
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: [(STRIKE, 2), (RECALL, 0), (BOLT, 0)]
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

#[test]
fn activate_spell_sends_0x017a_or_refuses() {
    use openstar_lua::openstar_wire::ActivateToggledSpell;
    let sent = |spell_or_slot_id, activate| vec![ClientRequest::ActivateToggledSpell(ActivateToggledSpell { spell_or_slot_id, activate })];
    let (rt, units) = activate_runtime(99);
    // No tier-1 spell, or none of the tags 1, 2, 7: false.
    assert_eq!(ask(&rt, "A.ActivateSpell(1234, true), A.ActivateSpell(600, true), A.ActivateSpell(600, false)"), "MultiValue([Boolean(false), Boolean(false), Boolean(false)])");
    // Off: only an ability active in the current spec.
    assert_eq!(ask(&rt, "A.ActivateSpell(800, false), A.ActivateSpell(800)"), "MultiValue([Boolean(false), Boolean(false)])");
    assert!(units.drain_requests().is_empty());
    assert_eq!(ask(&rt, "A.ActivateSpell(500, false)"), "MultiValue([])");
    assert_eq!(units.drain_requests(), sent(STRIKE, false));
    // On: only one not active, within the credits (any value but nil and false is on).
    assert_eq!(ask(&rt, "A.ActivateSpell(500, true), A.ActivateSpell(800, true)"), "MultiValue([Boolean(false), Boolean(false)])");
    assert!(units.drain_requests().is_empty());
    let (rt, units) = activate_runtime(100);
    assert_eq!(ask(&rt, "A.ActivateSpell(800, 0)"), "MultiValue([])");
    assert_eq!(units.drain_requests(), sent(BOLT, true));
    // The controlled unit (here the player) in combat: false.
    units.update(1, |u| u.in_combat = true);
    assert_eq!(ask(&rt, "A.ActivateSpell(800, true), A.ActivateSpell(500, false)"), "MultiValue([Boolean(false), Boolean(false)])");
    assert!(units.drain_requests().is_empty());
    // No player: false.
    units.set_player(None);
    assert_eq!(ask(&rt, "A.ActivateSpell(500, false)"), "MultiValue([Boolean(false)])");
}

#[test]
fn spell_activate_requirements() {
    let (rt, units) = activate_runtime(0);
    let flags = "R.strPrereqFailure, R.bPrereq, R.bLevelReq, R.bTierLevelReq, R.bPathLevelReq";
    let check = |call: &str| {
        rt.eval("t", &format!("R = {call}")).unwrap();
        ask(&rt, flags)
    };
    // Tier 1 (and tier 0, which resolves to it): level 5, no prerequisite.
    let all_met = "MultiValue([Nil, Boolean(true), Boolean(true), Boolean(true), Boolean(true)])";
    assert_eq!(check("A.CheckSpellActivateRequirements(500, 1)"), all_met);
    assert_eq!(check("A.CheckSpellActivateRequirements(500, 0)"), all_met);
    // Tier 2: level 20 and prerequisite 77 (level 30), with its failure text.
    assert_eq!(
        check("A.CheckSpellActivateRequirements(500, 2)"),
        "MultiValue([String(\"Reach level 30\"), Boolean(false), Boolean(false), Boolean(true), Boolean(true)])"
    );
    units.update(1, |u| u.level = 30);
    assert_eq!(check("A.CheckSpellActivateRequirements(500, 2)"), all_met);
    // Tier index 11 is past the tier level table.
    assert_eq!(
        check("A.CheckSpellActivateRequirements(500, 11)"),
        "MultiValue([Nil, Boolean(true), Boolean(true), Boolean(false), Boolean(true)])"
    );
    // No `SpellLevel` row for the class, and a path ability.
    assert_eq!(check("A.CheckSpellActivateRequirements(800, 1)"), all_met);
    assert_eq!(check("A.CheckSpellActivateRequirements(900, 1)"), all_met);
    // Another class's row.
    units.update(1, |u| u.class_id = 3);
    assert_eq!(
        check("A.CheckSpellActivateRequirements(500, 1)"),
        "MultiValue([Nil, Boolean(true), Boolean(false), Boolean(true), Boolean(true)])"
    );
    // Base 0, no spell at the tier, a tier out of range: nil.
    assert_eq!(
        ask(&rt, "A.CheckSpellActivateRequirements(0, 1), A.CheckSpellActivateRequirements(500, 3), A.CheckSpellActivateRequirements(500, -1)"),
        "MultiValue([Nil, Nil, Nil])"
    );
    units.set_player(None);
    assert_eq!(ask(&rt, "A.CheckSpellActivateRequirements(500, 1)"), "MultiValue([Nil])");
}
