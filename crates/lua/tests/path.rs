//! The local player's paths (0x06BC, 0x01AA, 0x06BE, 0x06B3, 0x06B4), a unit's path (0x08B8), the premium tier
//! (0x097F) and the `PlayerPathLib` / `AccountItemLib` natives that read them.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AccountTier, AnyMessage, PathChangeResult, PathInitialization, PathRefresh, PathUnlockResult, PathXp,
    RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, ScanBotState, UnitPath,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::path::{PATH_LEVEL_TEXT, PATH_XP_TEXT};
use openstar_lua::{AccountItemLib, LuaRuntime, LuaUnit, PlayerPathLib, UnitLib, Units};

const PLAYER: u32 = 0x10;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // Settler (1) levels: 1 at 0, 2 at 30, 3 at 120.
    let levels = HashMap::from([(1, vec![(0, 1), (30, 2), (120, 3)]), (3, vec![(0, 1), (30, 2)])]);
    let texts = HashMap::from([(PATH_XP_TEXT, "+$c(XP) Path XP".to_string()), (PATH_LEVEL_TEXT, "Path Level $c(level)".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_path_levels(levels).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.register(AccountItemLib::default()).unwrap();
    rt.register(UnitLib).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn register(units: &Units, id: u32, kind: RegisterUnitKindBody) {
    let m = RegisterWorldUnit { unit_id: id, kind_body_08: kind, entries_88: alive(), ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
}

fn player(units: &Units) {
    register(units, PLAYER, RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()));
    units.set_player(Some(PLAYER));
}

/// Settler, 150 Settler XP, Settler and Explorer unlocked.
fn init(units: &Units) {
    let m = PathInitialization { active_path: 1, path_xp: [0, 150, 0, 40], unlocked_paths: 0b1010, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
}

/// Records every path event in `Log` as `name:arg1:arg2`.
const LOG_EVENTS: &str = "require 'PlayerPathLib' Log = {} Obj = {} \
     for _, e in ipairs({'PlayerPathRefresh', 'UpdatePathXp', 'PathLevelUp', 'PathUnlockResult', 'PathChangeResult', \
     'PremiumTierChanged'}) do \
       Obj['On' .. e] = function(self, ...) local a = {e} for i = 1, select('#', ...) do a[#a + 1] = tostring(select(i, ...)) end \
         Log[#Log + 1] = table.concat(a, ':') end \
       Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end";

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ' ') Log = {} return s").join("")
}

#[test]
fn without_a_manager_the_getters_answer_as_the_client_does() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "require 'PlayerPathLib' local p = PlayerPathLib \
             return p.GetPlayerPathType(), p.GetPathXP(), p.GetPathLevel(1), select('#', p.IsPathUnlocked(1))"
        ),
        ["Nil", "Integer(1)", "Integer(1)", "Integer(0)"]
    );
}

#[test]
fn path_initialization_builds_the_manager() {
    let (rt, units) = runtime();
    player(&units);
    rt.eval("t", LOG_EVENTS).unwrap();
    init(&units);
    assert_eq!(log(&rt), "String(\"PlayerPathRefresh\")");
    assert_eq!(
        eval(
            &rt,
            "local p = PlayerPathLib \
             return p.GetPlayerPathType(), p.GetPathXP(), p.GetPathLevel(), p.GetPathXP(3), p.GetPathLevel(3), \
             p.GetPathLevel(0), p.GetPathXP(7), p.IsPathUnlocked(1), p.IsPathUnlocked(0), p.IsPathUnlocked(3)"
        ),
        // Soldier (0) has no `PathLevel` rows here, so its level stays 0.
        ["Integer(1)", "Integer(150)", "Integer(3)", "Integer(40)", "Integer(2)", "Integer(0)", "Integer(0)", "Boolean(true)",
         "Boolean(false)", "Boolean(true)"]
    );
}

#[test]
fn path_xp_fires_the_gain_and_a_level_up() {
    let (rt, units) = runtime();
    player(&units);
    let m = PathInitialization { active_path: 1, path_xp: [0, 20, 0, 0], unlocked_paths: 0b0010, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    rt.eval("t", LOG_EVENTS).unwrap();
    log(&rt);
    units.apply(&AnyMessage::PathXp(PathXp { xp: 25 }));
    assert_eq!(log(&rt), "String(\"UpdatePathXp:5:+5 Path XP\")");
    units.apply(&AnyMessage::PathXp(PathXp { xp: 130 }));
    assert_eq!(log(&rt), "String(\"UpdatePathXp:105:+105 Path XP PathLevelUp:3:Path Level 3\")");
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathLevel(), PlayerPathLib.GetPathXP()"), ["Integer(3)", "Integer(130)"]);
}

#[test]
fn unlock_and_change_results() {
    let (rt, units) = runtime();
    player(&units);
    init(&units);
    rt.eval("t", LOG_EVENTS).unwrap();
    log(&rt);
    units.apply(&AnyMessage::PathUnlockResult(PathUnlockResult { result: 163, unlocked_mask: 0b1111 }));
    assert_eq!(eval(&rt, "return PlayerPathLib.IsPathUnlocked(0)"), ["Boolean(false)"]);
    units.apply(&AnyMessage::PathUnlockResult(PathUnlockResult { result: 0, unlocked_mask: 0b1111 }));
    assert_eq!(eval(&rt, "return PlayerPathLib.IsPathUnlocked(0)"), ["Boolean(true)"]);
    units.apply(&AnyMessage::PathChangeResult(PathChangeResult { result: 166 }));
    units.apply(&AnyMessage::PathRefresh(PathRefresh::default()));
    assert_eq!(
        log(&rt),
        "String(\"PathUnlockResult:163 PathUnlockResult:0 PathChangeResult:166 PlayerPathRefresh\")"
    );
    // A change result does not change the active path.
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPlayerPathType()"), ["Integer(1)"]);
}

#[test]
fn unit_path_is_a_players_own() {
    let (rt, units) = runtime();
    player(&units);
    register(&units, 0x20, RegisterUnitKindBody::default());
    rt.lua().globals().set("Me", LuaUnit(PLAYER)).unwrap();
    rt.lua().globals().set("Other", LuaUnit(0x20)).unwrap();
    let path = |rt: &LuaRuntime, who: &str| eval(rt, &format!("return {who}:GetPlayerPathType()"));
    assert_eq!(path(&rt, "Me"), ["Integer(2147483647)"]);
    units.apply(&AnyMessage::UnitPath(UnitPath { unit_id: PLAYER, path: 3 }));
    units.apply(&AnyMessage::UnitPath(UnitPath { unit_id: 0x20, path: 2 }));
    assert_eq!(path(&rt, "Me"), ["Integer(3)"]);
    // Not a player: nil, whatever 0x08B8 set.
    assert_eq!(path(&rt, "Other"), ["Nil"]);
}

#[test]
fn the_premium_system_is_the_west_builds_and_the_tier_comes_from_account_tier() {
    let (rt, units) = runtime();
    player(&units);
    rt.eval("t", LOG_EVENTS).unwrap();
    assert_eq!(
        eval(
            &rt,
            "require 'AccountItemLib' local a = AccountItemLib \
             return a.GetPremiumSystem(), a.GetPremiumTierMax(), a.GetPremiumCurrency(), a.GetAlternativeCurrency(), \
             a.GetPremiumTier(), a.CodeEnumPremiumSystem.Hybrid"
        ),
        ["Integer(1)", "Integer(1)", "Integer(11)", "Integer(6)", "Integer(255)", "Integer(1)"]
    );
    units.apply(&AnyMessage::AccountTier(AccountTier { tier: 1 }));
    assert_eq!(log(&rt), "String(\"PremiumTierChanged:1:1\")");
    rt.lua().globals().set("Me", LuaUnit(PLAYER)).unwrap();
    assert_eq!(eval(&rt, "return AccountItemLib.GetPremiumTier(), Me:GetPremiumTier()"), ["Integer(1)", "Integer(1)"]);
}

#[test]
fn path_xp_at_level_reads_the_paths_level_rows() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "require 'PlayerPathLib' return PlayerPathLib.GetPathXPAtLevel(2)"), ["Integer(1)"]);
    player(&units);
    init(&units);
    assert_eq!(
        eval(
            &rt,
            "local p = PlayerPathLib \
             return p.GetPathXPAtLevel(2), p.GetPathXPAtLevel(3), p.GetPathXPAtLevel(2, 3), p.GetPathXPAtLevel(0), \
             p.GetPathXPAtLevel(4), p.GetPathXPAtLevel(1, 0)"
        ),
        ["Integer(30)", "Integer(120)", "Integer(30)", "Integer(0)", "Integer(0)", "Integer(0)"]
    );
}

/// 0x0669 sets the Scientist's scanbot (`ScientistHasScanBot`, `FUN_1406ef240`) and fires its events; another
/// active path ignores it and the native answers nothing.
#[test]
fn scan_bot_state_follows_0x0669() {
    let (rt, units) = runtime();
    player(&units);
    rt.eval(
        "t",
        "require 'PlayerPathLib' Log = {} Obj = {} \
         for _, e in ipairs({'PlayerPathScientistScanBotDeployed', 'PlayerPathScientistScanBotDespawned', \
         'PlayerPathScientistScanBotCooldown'}) do \
           Obj['On' .. e] = function(self, ...) local a = {e} for i = 1, select('#', ...) do a[#a + 1] = tostring(select(i, ...)) end \
             Log[#Log + 1] = table.concat(a, ':') end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    let has = |rt: &LuaRuntime| eval(rt, "return select('#', PlayerPathLib.ScientistHasScanBot()), PlayerPathLib.ScientistHasScanBot()");
    // Settler: ignored, and nothing returned.
    init(&units);
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 1, cooldown_ms: 0 }));
    assert_eq!(has(&rt), ["Integer(0)"]);
    log(&rt);
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b0100, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    log(&rt);
    assert_eq!(has(&rt), ["Integer(1)", "Boolean(false)"]);
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 1, cooldown_ms: 0 }));
    assert_eq!(log(&rt), r#"String("PlayerPathScientistScanBotDeployed")"#);
    assert_eq!(has(&rt), ["Integer(1)", "Boolean(true)"]);
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 0, cooldown_ms: 1500 }));
    assert_eq!(log(&rt), r#"String("PlayerPathScientistScanBotDespawned PlayerPathScientistScanBotCooldown:1.5")"#);
    assert_eq!(has(&rt), ["Integer(1)", "Boolean(false)"]);
}

#[test]
fn path_statuses_list_each_path_and_the_swap_cooldown() {
    use openstar_lua::openstar_rules::FormulaRow;
    // GameFormula 2366: 1800 s, 10 Service Tokens.
    let formulas = Formulas::from_rows([(0x93e, FormulaRow { ints: [1800, 10, 0, 0, 0], ..Default::default() })]);
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.eval("t", "PlayerPathLib = require('PlayerPathLib')").unwrap();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathStatuses()"), ["Nil"]);
    // A change 1350 s (1/64 day) before 0x06BC arrives at clock 5000, then 300 s more.
    units.set_clock(5_000);
    let m =
        PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b0011, last_change_days: -1.0 / 64.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    units.set_clock(305_000);
    assert_eq!(
        eval(
            &rt,
            "local s = PlayerPathLib.GetPathStatuses() local p = s.tPaths \
             return p[0].bUnlocked, p[0].bActive, p[1].bActive, p[2].bUnlocked, p[3].bActive, \
             s.fCooldownRemaining, s.monCooldownBypassCost:GetAmount(), \
             s.monCooldownBypassCost:GetAccountCurrencyType()"
        ),
        [
            "Boolean(true)",
            "Boolean(false)",
            "Boolean(true)",
            "Boolean(false)",
            "Boolean(false)",
            "Integer(150)",
            "Integer(10)",
            "Integer(9)"
        ]
    );
    // Past the cooldown.
    units.set_clock(1_000_000);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathStatuses().fCooldownRemaining"), ["Integer(0)"]);
}

/// A Scientist runtime: GameFormula 1158 names prerequisite 35491 (type 240, not checked here, so met), and profiles
/// 1 and 3 have the shipped scan and processing times.
fn scientist_runtime() -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::openstar_rules::FormulaRow;
    use openstar_lua::path::ScanBotProfileRow;
    use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
    let formulas = Formulas::from_rows([(1158, FormulaRow { ints: [35491, 0, 0, 0, 0], ..Default::default() })]);
    let e = PrerequisiteEntry { kind: 240, comparison: 2, object: 3, value: 1888 };
    let prereqs =
        HashMap::from([(35491, PrerequisiteRow { flags: 0, entries: [e, Default::default(), Default::default()] })]);
    let row = ScanBotProfileRow { scan_time_ms: 3200, processing_time_ms: 2600, socket_count: 1 };
    let profiles = HashMap::from([(1, row), (3, row)]);
    let units = Rc::new(Units::new(formulas).with_prerequisites(prereqs).with_scanbot_profiles(profiles));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.eval("t", "PlayerPathLib = require('PlayerPathLib')").unwrap();
    (rt, units)
}

fn scientist(units: &Units) {
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b0100, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
}

fn requests(units: &Units) -> Vec<String> {
    units.drain_requests().iter().map(|r| format!("{r:?}")).collect()
}

const SUMMON_1: &str = "ScanBotSummon(ScanBotSummon { profile_id: 1, flag: false })";
const SUMMON_3: &str = "ScanBotSummon(ScanBotSummon { profile_id: 3, flag: false })";
const SUMMON_3_ACTION: &str = "ScanBotSummon(ScanBotSummon { profile_id: 3, flag: true })";
const DISMISS: &str = "ScanBotDismiss(ScanBotDismiss)";
const SCAN: &str = "ScanBotAction(ScanBotAction)";

/// `ScientistGetScanBotProfile` (`FUN_1406ef450`): the row of `path.scientistScanbotProfile` for a Scientist, with
/// `GetScanTime` (`FUN_1406842b0`) the scan and processing times; nothing for another path or a missing row.
#[test]
fn the_scanbot_profile_is_the_console_variables_row() {
    let (rt, units) = scientist_runtime();
    let get = "return select('#', PlayerPathLib.ScientistGetScanBotProfile())";
    assert_eq!(eval(&rt, get), ["Integer(0)"]);
    player(&units);
    init(&units);
    assert_eq!(eval(&rt, get), ["Integer(0)"]);
    scientist(&units);
    assert_eq!(eval(&rt, "return Apollo.GetConsoleVariable('path.scientistScanbotProfile')"), ["Integer(1)"]);
    assert_eq!(eval(&rt, "return PlayerPathLib.ScientistGetScanBotProfile():GetScanTime()"), ["Integer(5800)"]);
    rt.eval("t", "Apollo.SetConsoleVariable('path.scientistScanbotProfile', 2)").unwrap();
    assert_eq!(eval(&rt, get), ["Integer(0)"]);
}

/// `ScientistToggleScanBot` (`FUN_1406ef1f0` -> `FUN_1405712a0`): a nonzero id becomes the profile; with the
/// scanbot out 0x00F0, else 0x0180 once the cooldown has passed (`FUN_140571350`).
#[test]
fn toggling_the_scanbot_deploys_or_dismisses_it() {
    let (rt, units) = scientist_runtime();
    player(&units);
    // Not a Scientist: nothing.
    init(&units);
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot(3)").unwrap();
    assert!(requests(&units).is_empty());
    assert_eq!(eval(&rt, "return Apollo.GetConsoleVariable('path.scientistScanbotProfile')"), ["Integer(1)"]);
    scientist(&units);
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot()").unwrap();
    assert_eq!(requests(&units), [SUMMON_1]);
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot(3)").unwrap();
    assert_eq!(requests(&units), [SUMMON_3]);
    assert_eq!(eval(&rt, "return Apollo.GetConsoleVariable('path.scientistScanbotProfile')"), ["Integer(3)"]);
    // Out: dismissed.
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 1, cooldown_ms: 0 }));
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot('0')").unwrap();
    assert_eq!(requests(&units), [DISMISS]);
    // Despawned with a 1.5 s cooldown: no deploy until it passes.
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 0, cooldown_ms: 1500 }));
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot()").unwrap();
    assert!(requests(&units).is_empty());
    units.set_clock(1500);
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot()").unwrap();
    assert_eq!(requests(&units), [SUMMON_3]);
}

/// Without the deploy prerequisite (an unknown GameFormula 1158 row names prerequisite 0, which fails) the
/// scanbot is not deployed, but one that is out is still dismissed.
#[test]
fn the_scanbot_needs_its_prerequisite() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    player(&units);
    scientist(&units);
    rt.eval("t", "require('PlayerPathLib').ScientistToggleScanBot()").unwrap();
    assert!(requests(&units).is_empty());
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 1, cooldown_ms: 0 }));
    rt.eval("t", "require('PlayerPathLib').ScientistToggleScanBot()").unwrap();
    assert_eq!(requests(&units), [DISMISS]);
}

/// `PathAction` (`FUN_1406f0780`): a Scientist with no scanbot out deploys it (`from_action` 0) and then, on foot,
/// asks again from the action (`FUN_140571200`, `from_action` 1); with it out, 0x015F scans. A dead player only
/// gets the deploy; the other paths' actions send nothing.
#[test]
fn the_path_action_deploys_and_scans() {
    let (rt, units) = scientist_runtime();
    rt.eval("t", "PlayerPathLib.PathAction()").unwrap();
    assert!(requests(&units).is_empty());
    player(&units);
    init(&units);
    rt.eval("t", "PlayerPathLib.PathAction()").unwrap();
    assert!(requests(&units).is_empty());
    scientist(&units);
    rt.eval("t", "PlayerPathLib.ScientistToggleScanBot(3)").unwrap();
    requests(&units);
    rt.eval("t", "PlayerPathLib.PathAction()").unwrap();
    assert_eq!(requests(&units), [SUMMON_3, SUMMON_3_ACTION]);
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 1, cooldown_ms: 0 }));
    rt.eval("t", "PlayerPathLib.PathAction()").unwrap();
    assert_eq!(requests(&units), [SCAN]);
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 0, cooldown_ms: 0 }));
    units.update(PLAYER, |u| u.dead = true);
    rt.eval("t", "PlayerPathLib.PathAction()").unwrap();
    assert_eq!(requests(&units), [SUMMON_3]);
}

/// `ScientistGetScanBotUnit` (0x1406ef540): the deployed scanbot as a unit, for a Scientist only.
#[test]
fn scientist_scan_bot_unit() {
    let (rt, units) = runtime();
    player(&units);
    rt.eval("t", "PlayerPathLib = require 'PlayerPathLib'").unwrap();
    let get = |rt: &LuaRuntime| eval(rt, "return PlayerPathLib.ScientistGetScanBotUnit() ~= nil");
    assert_eq!(get(&rt), ["Boolean(false)"]);
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b0100, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 77, cooldown_ms: 0 }));
    // Not a known unit yet.
    assert_eq!(get(&rt), ["Boolean(false)"]);
    register(&units, 77, RegisterUnitKindBody::default());
    assert_eq!(get(&rt), ["Boolean(true)"]);
}

/// `GetPathChangeCooldownBypassCost` (`FUN_1406f11f0`): GameFormula 2366 `dataint01` Service Tokens.
#[test]
fn path_change_bypass_cost() {
    use openstar_lua::openstar_rules::FormulaRow;
    let formulas = Formulas::from_rows([(0x93e, FormulaRow { ints: [1800, 10, 0, 0, 0], ..Default::default() })]);
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.eval("t", "PlayerPathLib = require('PlayerPathLib')").unwrap();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldownBypassCost()"), ["Nil"]);
    init(&units);
    assert_eq!(
        eval(&rt, "local m = PlayerPathLib.GetPathChangeCooldownBypassCost() return m:GetAmount(), m:GetMoneyType()"),
        ["Integer(10)", "Integer(15)"]
    );
}
