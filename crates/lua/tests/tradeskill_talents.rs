//! The tradeskill talents: `CraftingLib.GetTradeskillTalents`, `GetTradeskillTalentRespecCost`,
//! `PickTradeskillTalent` (0x084E) and `ResetTradeskillTalents` (0x0858).

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, ProfessionsLoad, TradeskillRecord};
use openstar_lua::tradeskill::{BonusRow, TalentTierRow, TradeskillDef, TradeskillTables};
use openstar_lua::{ClientRequest, CraftingLib, LuaRuntime, Units};

const COOKING: u32 = 2;
const MINING: u32 = 13;

fn setup() -> (Rc<Units>, LuaRuntime) {
    let mut t = TradeskillTables::default();
    let def = |flags, talent_tiers| TradeskillDef { flags, talent_tiers, ..TradeskillDef::default() };
    t.tradeskills.insert(COOKING, def(9, vec![16, 17, 0, 18]));
    t.tradeskills.insert(MINING, def(2, vec![]));
    t.talent_tiers.insert(16, TalentTierRow { points_to_unlock: 1, respec_cost: 500, bonuses: [115, 999, 0, 0, 0] });
    t.talent_tiers.insert(17, TalentTierRow { points_to_unlock: 5, respec_cost: 900, bonuses: [116, 117, 0, 0, 0] });
    t.talent_tiers.insert(18, TalentTierRow { points_to_unlock: 9, respec_cost: 1200, bonuses: [118, 0, 0, 0, 0] });
    for (id, name) in [(115, "Thrifty"), (116, "Quick"), (117, "Lucky"), (118, "Past the gap")] {
        let row = BonusRow { icon: format!("Icon_{id}"), name: name.into(), tooltip: format!("{name}!") };
        t.bonuses.insert(id, row);
    }
    let tables = CraftingTables { tradeskill: t, ..CraftingTables::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::MoneyLib).unwrap();
    (units, rt)
}

fn load(units: &Units, active: bool, talent_points: u32, talent_ids: [u32; 10]) {
    let record =
        TradeskillRecord { tradeskill_id: COOKING, flags: active.into(), talent_points, talent_ids, ..Default::default() };
    assert!(units.apply(&AnyMessage::ProfessionsLoad(ProfessionsLoad { tradeskills: vec![record], ..Default::default() })));
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

const PICKS: [u32; 10] = [115, 0, 0, 0, 0, 0, 0, 0, 0, 0];

#[test]
fn the_talent_tiers_stop_at_the_first_gap() {
    let (units, rt) = setup();
    load(&units, true, 3, PICKS);
    let list = "local l = require('CraftingLib').GetTradeskillTalents(2) local out = {} \
        for i, tier in ipairs(l) do for _, t in ipairs(tier.tTalents) do \
        out[#out + 1] = i .. ':' .. tier.nPointsRequired .. ':' .. t.nTalentId .. ':' .. tostring(t.bActive) \
        .. ':' .. t.strIcon .. ':' .. t.strName .. ':' .. t.strTooltip end end return #l, table.concat(out, ',')";
    assert_eq!(
        eval(&rt, list),
        "MultiValue([Integer(2), String(\"1:1:115:true:Icon_115:Thrifty:Thrifty!,\
         2:5:116:false:Icon_116:Quick:Quick!,2:5:117:false:Icon_117:Lucky:Lucky!\")])"
    );
    // No static entry: no values at all.
    assert_eq!(eval(&rt, "return select('#', require('CraftingLib').GetTradeskillTalents(77))"), "MultiValue([Integer(0)])");
}

#[test]
fn the_respec_cost_is_the_last_picked_tiers() {
    let (units, rt) = setup();
    let cost = "local m = require('CraftingLib').GetTradeskillTalentRespecCost(%d) \
        return m:GetAmount(), m:GetMoneyType()";
    load(&units, true, 9, [115, 117, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(eval(&rt, &cost.replace("%d", "2")), "MultiValue([Integer(900), Integer(1)])");
    // Without the bit-0 flag the cost is in crafting vouchers; without a profession it is 0.
    assert_eq!(eval(&rt, &cost.replace("%d", "13")), "MultiValue([Integer(0), Integer(4)])");
    assert_eq!(eval(&rt, &cost.replace("%d", "77")), "MultiValue([Integer(0), Integer(4)])");
}

#[test]
fn a_talent_is_picked_once_per_tier_with_the_points() {
    let (units, rt) = setup();
    load(&units, true, 3, PICKS);
    for call in ["(2, 1, 999)", "(2, 2, 116)", "(2, 3, 118)", "(2, 2, 115)"] {
        // Tier 1 is picked already, tier 2 needs 5 points, tier 3 is a gap, 115 is not one of tier 2's.
        rt.eval("t", &format!("require('CraftingLib').PickTradeskillTalent{call}")).unwrap();
    }
    assert!(units.drain_requests().is_empty());
    load(&units, true, 5, PICKS);
    rt.eval("t", "require('CraftingLib').PickTradeskillTalent(2, 2, 117)").unwrap();
    let sent = units.drain_requests();
    assert!(
        matches!(sent.as_slice(), [ClientRequest::TradeskillPickTalent(m)]
            if (m.tradeskill_id, m.tier_index, m.talent_id) == (COOKING, 1, 117)),
        "{sent:?}"
    );
    load(&units, false, 5, PICKS);
    rt.eval("t", "require('CraftingLib').PickTradeskillTalent(2, 2, 117)").unwrap();
    assert!(units.drain_requests().is_empty());
}

#[test]
fn a_reset_needs_an_active_profession_with_a_pick() {
    let (units, rt) = setup();
    let reset = "require('CraftingLib').ResetTradeskillTalents(2)";
    load(&units, true, 3, [0; 10]);
    rt.eval("t", reset).unwrap();
    load(&units, false, 3, PICKS);
    rt.eval("t", reset).unwrap();
    assert!(units.drain_requests().is_empty());
    load(&units, true, 3, PICKS);
    rt.eval("t", reset).unwrap();
    let sent = units.drain_requests();
    assert!(matches!(sent.as_slice(), [ClientRequest::TradeskillResetTalents(m)] if m.tradeskill_id == COOKING));
}
