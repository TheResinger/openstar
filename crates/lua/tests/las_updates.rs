//! The Limited Action Set edits: `AbilityBook.UpdateSpellTier` / `ClearCachedLASUpdates` /
//! `UpdateEldanAugmentationSpec` and `ActionSetLib.RequestActionSetChanges` with the 0x00B1 it queues.

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityBookEntry, AbilityPoints, ActionSetTierRequest, AmpList, AnyMessage, CharacterInitialize,
    RegisterWorldUnit, RequestActionSetChanges,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::{
    AbilityBookLib, ActionSetLib, AmpCategory, AmpRow, AmpTable, ClientRequest, GameInfo, GameLib, LuaRuntime, Units,
};

/// Assault, tiers 1..=4 costing 0, 1, 2, 3 points; a class ability.
const STRIKE: u32 = 500;
/// Misc (tag 4): not a tiered LAS ability.
const RECALL: u32 = 510;
/// Assault, in the book but not active.
const UNKNOWN: u32 = 520;
/// A gadget (spell type 30).
const GADGET: u32 = 800;
const CLASS: u32 = 2;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn spell(base_id: u32, tier: u8, tag: u32, ability_point_cost: u32, spell_type: u32) -> SpellCast {
    SpellCast { base_id, tier, tags: [tag, 0, 0, 0, 0], ability_point_cost, spell_type, ..Default::default() }
}

fn amp(power_cost: u32, category_id: u32, category_tier: u32) -> AmpRow {
    AmpRow { power_cost, category_id, category_tier, class_id: CLASS, ..Default::default() }
}

/// AMPs in category 1 (tier 2 at 3 power, tier 3 at 7) and the hybrid category 3 (over categories 1 and 2, tier 2
/// at 1 power in each).
fn amp_table() -> AmpTable {
    let rows = [
        (10, amp(2, 1, 0)),
        (11, amp(2, 1, 0)),
        (12, amp(2, 1, 1)),
        (13, amp(2, 1, 2)),
        (20, AmpRow { class_id: 3, ..amp(1, 1, 0) }),
        (21, AmpRow { unlock_item_id: 999, ..amp(1, 1, 0) }),
        (26, AmpRow { unlock_item_id: 998, ..amp(1, 1, 0) }),
        (22, amp(1, 99, 0)),
        (23, amp(1, 1, 3)),
        (24, AmpRow { required_id: 25, ..amp(1, 1, 0) }),
        (25, amp(1, 1, 0)),
        (30, amp(100, 1, 0)),
        (40, amp(1, 3, 0)),
        (41, amp(1, 3, 1)),
        (42, amp(1, 3, 0)),
    ];
    let cat = |categories, tier2_costs, tier3_costs| AmpCategory { categories, tier2_costs, tier3_costs };
    let categories =
        [(1, cat([1, 0], [3, 0], [7, 0])), (2, cat([2, 0], [0, 0], [0, 0])), (3, cat([1, 2], [1, 1], [0, 0]))];
    AmpTable::with_categories(rows, categories)
}

/// A level 30 player of class 2 (24 AMP power) with 4 of 10 points unspent, STRIKE and RECALL at tier 1 in every
/// spec and AMP 21 unlocked.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let mut spells = SpellCasts::from_spells([
        (5001, spell(STRIKE, 1, 1, 0, 5)),
        (5002, spell(STRIKE, 2, 1, 1, 5)),
        (5003, spell(STRIKE, 3, 1, 2, 5)),
        (5004, spell(STRIKE, 4, 1, 3, 5)),
        (5101, spell(RECALL, 1, 4, 0, 5)),
        (5201, spell(UNKNOWN, 1, 1, 0, 5)),
        (8001, spell(GADGET, 1, 0, 0, 30)),
    ]);
    let tiers = [(STRIKE, 1, 5001), (STRIKE, 2, 5002), (STRIKE, 3, 5003), (STRIKE, 4, 5004)];
    for (base, tier, id) in tiers.into_iter().chain([(RECALL, 1, 5101), (UNKNOWN, 1, 5201), (GADGET, 1, 8001)]) {
        spells.add_tier(base, tier, id);
    }
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_amp_table(amp_table()));
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, entries_88: alive(), ..Default::default() }));
    units.set_player(Some(1));
    units.update(1, |u| {
        u.level = 30;
        u.class_id = CLASS;
    });
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { words_e8: vec![21], ..Default::default() }));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: [(STRIKE, 1), (RECALL, 1), (UNKNOWN, 0)]
            .into_iter()
            .map(|(spell4_base_id, tier)| AbilityBookEntry { spell4_base_id, tier, spec_index: 4 })
            .collect(),
    }));
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 4, total_points: 10 }));
    // 0x025E also asks for the keyset, and the registration raises `UnitCreated`.
    units.drain_requests();
    units.drain_ui_events();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AbilityBookLib).unwrap();
    rt.register(ActionSetLib).unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "A = require 'AbilityBook'; L = require 'ActionSetLib'; G = require 'GameLib'").unwrap();
    rt.eval("t", "function N(...) return select('#', ...), ... end").unwrap();
    units.drain_ui_events();
    (rt, units)
}

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap())
}

/// `UpdateSpellTier`'s returns as (count, first value), and the points `GetAbilityPoints` then shows.
fn tier(rt: &LuaRuntime, base: u32, tier: u32) -> String {
    let lua = format!("local n, v = N(A.UpdateSpellTier({base}, {tier})) return n, v, G.GetAbilityPoints()");
    format!("{:?}", rt.eval("t", &lua).unwrap())
}

const NOTHING: &str = "MultiValue([Integer(0), Nil, Integer({})])";

fn nothing(points: u32) -> String {
    NOTHING.replace("{}", &points.to_string())
}

#[test]
fn staging_tiers_moves_the_points() {
    let (rt, units) = runtime();
    // Up to 4 costs 1 + 2 + 3 with 4 points: staged as far as tier 3, 1 point left.
    assert_eq!(tier(&rt, STRIKE, 4), nothing(1));
    assert_eq!(units.staged_tier(STRIKE), Some(3));
    // The same tier: false.
    assert_eq!(tier(&rt, STRIKE, 3), "MultiValue([Integer(1), Boolean(false), Integer(1)])");
    // Down to 2 refunds tier 3.
    assert_eq!(tier(&rt, STRIKE, 2), nothing(3));
    assert_eq!(units.staged_tier(STRIKE), Some(2));
    // Back to the record's tier 1 drops the entry and refunds tier 2; the staged count stays.
    assert_eq!(tier(&rt, STRIKE, 1), nothing(4));
    assert_eq!(units.staged_tier(STRIKE), None);
    // Down to 0 refunds nothing (tier 1 is never refunded) and is staged.
    assert_eq!(tier(&rt, STRIKE, 0), nothing(4));
    assert_eq!(units.staged_tier(STRIKE), Some(0));
    // A staged 0 reads as the record's tier; up from a staged 0 costs nothing (FUN_1403bb2b0 needs a non-zero tier).
    assert_eq!(tier(&rt, STRIKE, 2), nothing(4));
    assert_eq!(units.staged_tier(STRIKE), Some(2));
    // The tier is read as a byte: 258 is 2, the current tier.
    assert_eq!(tier(&rt, STRIKE, 258), "MultiValue([Integer(1), Boolean(false), Integer(4)])");
    // A tier the ability does not have: false.
    assert_eq!(tier(&rt, STRIKE, 5), "MultiValue([Integer(1), Boolean(false), Integer(4)])");
    assert!(units.drain_ui_events().is_empty());
    assert!(units.drain_requests().is_empty());
}

#[test]
fn the_entries_read_the_staged_tier() {
    let (rt, units) = runtime();
    let entry = "(function() local a, s = A.GetAbilitiesList(1)[1], '' for _, t in ipairs(a.tTiers) do s = s .. (t.bIsActive and 'X' or 'o') end return a.nCurrentTier, a.bIsActive, s end)()";
    assert_eq!(ask(&rt, entry), "MultiValue([Integer(1), Boolean(true), String(\"Xooo\")])");
    rt.eval("t", "A.UpdateSpellTier(500, 3)").unwrap();
    assert_eq!(ask(&rt, entry), "MultiValue([Integer(3), Boolean(true), String(\"XXXo\")])");
    // A set the server sends drops what is staged.
    units.apply(&AnyMessage::ActionSet(openstar_lua::openstar_wire::ActionSet { result: 1, ..Default::default() }));
    assert_eq!(ask(&rt, entry), "MultiValue([Integer(1), Boolean(true), String(\"Xooo\")])");
    assert_eq!(ask(&rt, "G.GetAbilityPoints()"), "MultiValue([Integer(4)])");
}

#[test]
fn the_answers_to_an_edit_fire_their_events() {
    use openstar_lua::openstar_wire::{ActionSet, AmpRespecResult, SpecChanged};
    let (rt, units) = runtime();
    let events = |units: &Units| -> Vec<String> { units.drain_ui_events().iter().map(|e| e.name.to_string()).collect() };
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![10] }));
    assert_eq!(events(&units), ["CharacterEldanAugmentationsUpdated"]);
    units.apply(&AnyMessage::AmpRespecResult(AmpRespecResult { spec_indexes: vec![0], results: vec![1] }));
    assert_eq!(events(&units), ["CharacterEldanAugmentationsReset"]);
    assert_eq!(ask(&rt, "A.GetAvailablePower()"), ask(&rt, "A.GetTotalPower()"));
    units.apply(&AnyMessage::ActionSet(ActionSet { result: 1, ..Default::default() }));
    assert!(events(&units).is_empty());
    units.apply(&AnyMessage::ActionSet(ActionSet { result: 39, ..Default::default() }));
    assert_eq!(events(&units), ["ActionSetError"]);
    // Only a change that went through drops what is staged.
    rt.eval("t", "A.UpdateSpellTier(500, 2)").unwrap();
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 1, result: 3 }));
    assert_eq!(ask(&rt, "A.GetCurrentSpec(), G.GetAbilityPoints()"), "MultiValue([Integer(1), Integer(3)])");
    units.apply(&AnyMessage::SpecChanged(SpecChanged { spec_index: 1, result: 0 }));
    assert_eq!(ask(&rt, "A.GetCurrentSpec(), G.GetAbilityPoints()"), "MultiValue([Integer(2), Integer(4)])");
    assert_eq!(events(&units), ["SpecChanged", "SpecChanged"]);
}

#[test]
fn staged_amps_come_off_the_available_power() {
    let (rt, _units) = runtime();
    rt.eval("t", "assert(A.UpdateEldanAugmentationSpec(10) == 1)").unwrap();
    assert_eq!(ask(&rt, "A.GetTotalPower() - A.GetAvailablePower(), A.GetTotalPower() - A.GetAvailableLockedInPower()"), "MultiValue([Integer(2), Integer(0)])");
}

#[test]
fn no_points_left_is_false() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 0, total_points: 10 }));
    assert_eq!(tier(&rt, STRIKE, 2), "MultiValue([Integer(1), Boolean(false), Integer(0)])");
    // One point pays for tier 2 only.
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 1, total_points: 10 }));
    assert_eq!(tier(&rt, STRIKE, 4), nothing(0));
    assert_eq!(units.staged_tier(STRIKE), Some(2));
    assert_eq!(tier(&rt, STRIKE, 3), "MultiValue([Integer(1), Boolean(false), Integer(0)])");
}

#[test]
fn ability_points_move_the_staged_count() {
    let (rt, units) = runtime();
    assert_eq!(tier(&rt, STRIKE, 3), nothing(1));
    // Two more points: the staged count gains them.
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 6, total_points: 10 }));
    assert_eq!(ask(&rt, "G.GetAbilityPoints(), G.GetTotalAbilityPoints()"), "MultiValue([Integer(3), Integer(10)])");
    // Losing them all clamps it to 0.
    units.apply(&AnyMessage::AbilityPoints(AbilityPoints { available_points: 0, total_points: 10 }));
    assert_eq!(ask(&rt, "G.GetAbilityPoints()"), "MultiValue([Integer(0)])");
}

#[test]
fn update_spell_tier_refusals() {
    let (rt, units) = runtime();
    let refused = "MultiValue([Integer(1), Boolean(false), Integer(4)])";
    // Not tagged 1, 2 or 7; not active in the spec; no spell at all.
    assert_eq!(tier(&rt, RECALL, 2), refused);
    assert_eq!(tier(&rt, UNKNOWN, 1), refused);
    assert_eq!(tier(&rt, 999, 1), refused);
    // In combat, or no player.
    units.update(1, |u| u.in_combat = true);
    assert_eq!(tier(&rt, STRIKE, 2), refused);
    units.update(1, |u| u.in_combat = false);
    units.set_player(None);
    assert_eq!(tier(&rt, STRIKE, 2), refused);
    assert_eq!(units.staged_tier(STRIKE), None);
}

#[test]
fn clearing_the_staged_tiers() {
    let (rt, units) = runtime();
    assert_eq!(tier(&rt, STRIKE, 3), nothing(1));
    // In combat: false, nothing cleared.
    units.update(1, |u| u.in_combat = true);
    assert_eq!(ask(&rt, "N(A.ClearCachedLASUpdates())"), "MultiValue([Integer(1), Boolean(false)])");
    assert_eq!(units.staged_tier(STRIKE), Some(3));
    units.update(1, |u| u.in_combat = false);
    let lua = "local n = N(A.ClearCachedLASUpdates()) return n, G.GetAbilityPoints()";
    assert_eq!(format!("{:?}", rt.eval("t", lua).unwrap()), "MultiValue([Integer(0), Integer(4)])");
    assert_eq!(units.staged_tier(STRIKE), None);
    units.set_player(None);
    assert_eq!(ask(&rt, "N(A.ClearCachedLASUpdates())"), "MultiValue([Integer(1), Boolean(false)])");
}

/// The name of `r` in `CodeEnumLimitedActionSetResult`, else `r` itself.
fn result_name(rt: &LuaRuntime, expr: &str) -> String {
    let lua = format!(
        "local r = {expr}
         for k, v in pairs(L.CodeEnumLimitedActionSetResult) do if v == r then return k end end
         return r"
    );
    let code = format!("{:?}", rt.eval("t", &lua).unwrap());
    code.trim_start_matches("MultiValue([String(\"").trim_end_matches("\")])").to_string()
}

/// `UpdateEldanAugmentationSpec(id)`'s result code by name.
fn amp_result(rt: &LuaRuntime, id: u32) -> String {
    result_name(rt, &format!("A.UpdateEldanAugmentationSpec({id})"))
}

#[test]
fn amp_validation_results() {
    let (rt, units) = runtime();
    let fired = |units: &Units| units.drain_ui_events().iter().map(|e| e.name).collect::<Vec<_>>();
    // A tier 2 AMP with no power in its category yet.
    assert_eq!(amp_result(&rt, 12), "EldanAugmentation_LockedCategoryTier");
    assert!(units.pending_amps().is_empty());
    assert!(fired(&units).is_empty());
    assert_eq!(amp_result(&rt, 10), "Ok");
    assert_eq!(fired(&units), vec!["CharacterEldanAugmentationsUpdated"]);
    // 2 power below the tier 2 gate of 3, then 4.
    assert_eq!(amp_result(&rt, 12), "EldanAugmentation_LockedCategoryTier");
    assert_eq!(amp_result(&rt, 11), "Ok");
    assert_eq!(amp_result(&rt, 12), "Ok");
    // The tier 3 gate counts the tier 2 AMP's power too: 6 < 7, then 7.
    assert_eq!(amp_result(&rt, 13), "EldanAugmentation_LockedCategoryTier");
    assert_eq!(amp_result(&rt, 25), "Ok");
    assert_eq!(amp_result(&rt, 13), "Ok");
    assert_eq!(units.pending_amps(), vec![10, 11, 12, 25, 13]);
    // Another class, a locked AMP (21 is unlocked by 0x025E), a missing category, a tier past 2.
    assert_eq!(amp_result(&rt, 20), "UnknownClassId");
    assert_eq!(amp_result(&rt, 26), "EldanAugmentation_LockedInlaid");
    assert_eq!(amp_result(&rt, 21), "Ok");
    assert_eq!(amp_result(&rt, 22), "EldanAugmentation_InvalidCategoryId");
    assert_eq!(amp_result(&rt, 23), "EldanAugmentation_InvalidCategoryTier");
    // Required AMP 25 is in the spec; drop it and 24 is refused.
    assert_eq!(amp_result(&rt, 24), "Ok");
    units.set_pending_amps(vec![10]);
    assert_eq!(amp_result(&rt, 24), "EldanAugmentation_InvalidSeries");
    // More power than the 24 the player has.
    assert_eq!(amp_result(&rt, 30), "EldanAugmentation_NotEnoughPower");
    assert_eq!(units.pending_amps(), vec![10]);
    // An unknown AMP: false, nothing staged.
    assert_eq!(ask(&rt, "A.UpdateEldanAugmentationSpec(9999)"), "MultiValue([Boolean(false)])");
    assert_eq!(units.pending_amps(), vec![10]);
}

#[test]
fn amp_validation_of_the_committed_list() {
    let (rt, units) = runtime();
    // A committed AMP the table does not have.
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![77] }));
    assert_eq!(amp_result(&rt, 10), "EldanAugmentation_InvalidId");
    // No power at all (below level 10).
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![] }));
    units.update(1, |u| u.level = 5);
    assert_eq!(amp_result(&rt, 10), "EldanAugmentation_NotEnoughPower");
    // In combat, or no player: false.
    units.update(1, |u| {
        u.level = 30;
        u.in_combat = true;
    });
    assert_eq!(ask(&rt, "A.UpdateEldanAugmentationSpec(10)"), "MultiValue([Boolean(false)])");
    units.update(1, |u| u.in_combat = false);
    units.set_player(None);
    assert_eq!(ask(&rt, "A.UpdateEldanAugmentationSpec(10)"), "MultiValue([Boolean(false)])");
    assert!(units.pending_amps().is_empty());
}

#[test]
fn hybrid_category_splits_the_power() {
    let (rt, units) = runtime();
    // With no GameFormula 942 row the split is 0.5: one power gives each category 0.5, under the gate of 1.
    assert_eq!(amp_result(&rt, 40), "Ok");
    assert_eq!(amp_result(&rt, 41), "EldanAugmentation_LockedCategoryTier");
    assert_eq!(amp_result(&rt, 42), "Ok");
    assert_eq!(amp_result(&rt, 41), "Ok");
    assert_eq!(units.pending_amps(), vec![40, 42, 41]);
}

/// `RequestActionSetChanges(slots)`'s `eResult` by name.
fn set_result(rt: &LuaRuntime, slots: &str) -> String {
    result_name(rt, &format!("L.RequestActionSetChanges({slots}).eResult"))
}

const SET: &str = "{500, 0, 0, 0, 0, 0, 0, 0, 800, 0, 0, 0}";

#[test]
fn request_action_set_changes_results() {
    let (rt, units) = runtime();
    assert_eq!(set_result(&rt, "{500, 0, 0}"), "InvalidActionSetTable");
    assert_eq!(set_result(&rt, "nil"), "InvalidActionSetTable");
    // A gadget on a class slot, a class ability on the gadget slot.
    assert_eq!(set_result(&rt, "{800, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}"), "InvalidSlot");
    assert_eq!(set_result(&rt, "{0, 0, 0, 0, 0, 0, 0, 0, 500, 0, 0, 0}"), "InvalidSlot");
    units.update(1, |u| u.in_combat = true);
    assert_eq!(set_result(&rt, SET), "InCombat");
    units.update(1, |u| {
        u.in_combat = false;
        u.class_id = 0;
    });
    assert_eq!(set_result(&rt, SET), "UnknownClassId");
    units.update(1, |u| {
        u.class_id = CLASS;
        u.dead = true;
    });
    assert_eq!(set_result(&rt, SET), "PlayerIsDead");
    units.update(1, |u| u.dead = false);
    assert!(units.drain_requests().is_empty());
    units.set_player(None);
    assert_eq!(set_result(&rt, SET), "InvalidUnit");
    assert!(units.drain_requests().is_empty());
}

#[test]
fn request_action_set_changes_sends_0x00b1() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![10] }));
    assert_eq!(tier(&rt, STRIKE, 3), nothing(1));
    assert_eq!(amp_result(&rt, 11), "Ok");
    assert_eq!(set_result(&rt, SET), "Ok");
    let mut slot_ids = vec![0; 12];
    slot_ids[0] = STRIKE;
    slot_ids[8] = GADGET;
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::RequestActionSetChanges(RequestActionSetChanges {
            slot_ids,
            spec_index: 0,
            tiers: vec![ActionSetTierRequest { spell4_base_id: STRIKE, tier: 3 }],
            amp_ids: vec![10, 11],
        })]
    );
    // The pending AMPs are cleared; the staged tiers stay.
    assert!(units.pending_amps().is_empty());
    assert_eq!(units.staged_tier(STRIKE), Some(3));
}

/// `GetEldanAugmentationData(eSpec)` as `id:availability:cached:unlocked:requiredOkay` per AMP, then
/// `id:power:highest:unlockIds` per category.
const AMP_DATA: &str = "local d = A.GetEldanAugmentationData(...) \
    local a, c = {}, {} \
    for _, x in ipairs(d.tAugments) do a[#a + 1] = table.concat({x.nId, x.eEldanAvailability, tostring(x.bIsCached), \
      tostring(x.bUnlocked), tostring(x.bRequiredOkay)}, ':') end \
    for _, x in ipairs(d.tCategories) do local u = {} \
      for _, y in ipairs(x.tUnlockedCategories) do u[#u + 1] = y.nUnlockCategoryId .. '/' .. y.nTier2Amount .. '/' .. y.nTier3Amount end \
      c[#c + 1] = table.concat({x.nId, x.fPowerInCategory, x.nHighestTierUnlocked, x.nCategoriesToUnlock, table.concat(u, ',')}, ':') end \
    return table.concat(a, ' '), table.concat(c, ' ')";

fn amp_data(rt: &LuaRuntime, spec: u32) -> (String, String) {
    let v = rt.eval("t", &format!("local function f(...) {AMP_DATA} end return f({spec})")).unwrap();
    let s = |i: usize| v.get(i).and_then(|x| x.as_string()).map(|x| x.to_string_lossy()).unwrap_or_default();
    (s(0), s(1))
}

#[test]
fn eldan_augmentation_data_lists_the_class_amps_and_the_categories_tiers() {
    let (rt, units) = runtime();
    assert_eq!(ask(&rt, "A.GetEldanAugmentationData(0), A.GetEldanAugmentationData(5)"), "MultiValue([Nil, Nil])");
    units.apply(&AnyMessage::AmpList(AmpList { spec_index: 0, amp_ids: vec![10, 11] }));
    // Category 1 has 4 power: its tier 2 (3) is open, its tier 3 (7) not.
    let (amps, cats) = amp_data(&rt, 1);
    assert_eq!(
        amps,
        "10:3:false:true:true 11:3:false:true:true 12:2:false:true:true 13:1:false:true:true \
         21:2:false:true:true 22:2:false:true:true 23:1:false:true:true 24:2:false:true:false \
         25:2:false:true:true 26:0:false:false:true 30:2:false:true:true 40:2:false:true:true \
         41:2:false:true:true 42:2:false:true:true"
    );
    assert_eq!(cats, "0:0:1:1:0/0/0 2:0:3:1:2/0/0 0:0:1:1:0/0/0 1:4:2:1:1/3/7 0:0:1:1:0/0/0 3:0:3:2:1/1/0,2/1/0");
    // Staging 12 activates it in the current spec only; in spec 2 it is cached but not active.
    assert_eq!(ask(&rt, "A.UpdateEldanAugmentationSpec(12)"), "MultiValue([Integer(1)])");
    let (amps, cats) = amp_data(&rt, 1);
    assert!(amps.contains("12:3:true:true:true"), "{amps}");
    assert!(cats.contains("1:6:2:1:1/3/7"), "{cats}");
    let (amps, cats) = amp_data(&rt, 2);
    assert!(amps.starts_with("10:2:false:true:true 11:2:false:true:true 12:1:true:true:true 13:1:"), "{amps}");
    assert!(cats.contains("1:0:1:1:1/3/7"), "{cats}");
}
