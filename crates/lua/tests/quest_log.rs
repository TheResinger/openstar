//! The quest log (0x035F, 0x035C), the episodes derived from it, `QuestLib.GetTrackedEpisodes` and the
//! `Game.Episode` object.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, QuestInit, QuestInitActive, QuestInitCompleted, QuestInitInactive, QuestState,
};
use openstar_lua::quest_log::{EpisodeQuestRow, QuestData, QuestObjectiveRow, QuestRow};
use openstar_lua::{EpisodeLib, LuaRuntime, QuestLogLib, Units};

fn quest(objectives: &[u32], category: u32) -> QuestRow {
    let mut o = [0; 6];
    o[..objectives.len()].copy_from_slice(objectives);
    QuestRow { objectives: o, category, ..QuestRow::default() }
}

fn link(episode: u32, quest: u32, order: u32, flags: u32) -> EpisodeQuestRow {
    EpisodeQuestRow { episode, quest, order, flags }
}

/// Episodes 1 (tasks), 5, 6 and 7. Episode 5 has quests 100 (objectives 900 and 901, 901 optional) and 101;
/// episode 6 quest 102 and optional quest 103; episode 7 the contract 104. Quest 105 has no episode; quest 106 is
/// repeatable. Quest 107 has a dynamic slot (objective 903, type 31) after objective 900.
fn data() -> QuestData {
    let mut d = QuestData::default();
    d.quests.insert(100, quest(&[900, 901], 0));
    d.quests.insert(101, quest(&[], 2));
    d.quests.insert(102, quest(&[], 0));
    d.quests.insert(103, quest(&[], 0));
    d.quests.insert(104, QuestRow { flags: 0x8_0000, ..quest(&[], 0) });
    d.quests.insert(105, quest(&[], 0));
    d.quests.insert(106, QuestRow { repeat_period: 1, ..quest(&[], 0) });
    d.quests.insert(107, quest(&[900, 903], 0));
    d.objectives.insert(900, QuestObjectiveRow { kind: 2, flags: 0 });
    d.objectives.insert(901, QuestObjectiveRow { kind: 2, flags: 0x20 });
    d.objectives.insert(902, QuestObjectiveRow { kind: 38, flags: 0 });
    d.objectives.insert(903, QuestObjectiveRow { kind: 31, flags: 0 });
    d.episodes = [1, 5, 6, 7].into_iter().collect();
    d.episode_quests = vec![
        link(5, 101, 2, 0),
        link(5, 100, 1, 0),
        link(6, 102, 1, 0),
        link(6, 103, 2, 1),
        link(7, 104, 1, 0),
        link(9, 102, 1, 0),
        link(6, 999, 1, 0),
        link(6, 106, 3, 0),
        link(6, 107, 3, 1),
    ];
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(data()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(QuestLogLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    rt.eval(
        "t",
        "require 'QuestLib' require 'Episode' Log = {} Obj = {} \
         function Obj:OnQuestInit() Log[#Log + 1] = 'init' end \
         function Obj:OnEpisodeStateChanged(id, old, new) Log[#Log + 1] = id .. ':' .. old .. '>' .. new end \
         Apollo.RegisterEventHandler('QuestInit', 'OnQuestInit', Obj) \
         Apollo.RegisterEventHandler('EpisodeStateChanged', 'OnEpisodeStateChanged', Obj) \
         function Tracked(...) local t = {} for _, e in ipairs(QuestLib.GetTrackedEpisodes(...)) do \
         t[#t + 1] = e:GetId() end return table.concat(t, ' ') end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    rt.lua().load("local s = table.concat(Log, ' ') Log = {} return s").eval().unwrap()
}

fn tracked(rt: &LuaRuntime) -> String {
    rt.lua().load("return Tracked()").eval().unwrap()
}

fn active(quest_id: u16, state: u8, flags: u32) -> QuestInitActive {
    QuestInitActive { quest_id, state, flags, ..QuestInitActive::default() }
}

fn init(units: &Units, completed: &[(u16, bool)], inactive: &[(u16, u8)], act: Vec<QuestInitActive>) {
    let m = QuestInit {
        completed: completed.iter().map(|&(quest_id, counts_for_period)| QuestInitCompleted { quest_id, counts_for_period }).collect(),
        inactive: inactive.iter().map(|&(quest_id, state)| QuestInitInactive { quest_id, state }).collect(),
        active: act,
        periodic_reset_time: 0,
    };
    units.apply(&AnyMessage::QuestInit(m));
}

fn state(units: &Units, quest_id: u16, state: u32) {
    units.apply(&AnyMessage::QuestState(QuestState { quest_id, state, dynamic_objective_id: 0 }));
}

#[test]
fn a_tracked_quest_lists_its_episode() {
    let (rt, units) = runtime();
    assert_eq!(tracked(&rt), "");
    assert!(!units.quest_log().initialized);
    assert_eq!(eval(&rt, "return QuestLib.IsInitialized()"), ["Boolean(false)"]);
    init(&units, &[], &[], vec![active(100, 1, 0x2), active(102, 2, 0x2)]);
    assert!(units.quest_log().initialized);
    assert_eq!(eval(&rt, "return QuestLib.IsInitialized()"), ["Boolean(true)"]);
    // A fresh episode reads 3 (no category states yet), so its first change is from 3.
    assert_eq!(log(&rt), "5:3>2 6:3>2 init");
    assert_eq!(tracked(&rt), "5 6");
    assert_eq!(
        eval(&rt, "local e = QuestLib.GetTrackedEpisodes() \
                   return e[1]:GetState(), Episode.is(e[1]), Episode.is({}), e[1] == e[1], e[1] == e[2]"),
        ["Integer(2)", "Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );
    let err = rt.eval("t", "return QuestLib.GetTrackedEpisodes()[1]:GetTrackedQuests()").unwrap_err().to_string();
    assert!(err.contains("Episode:GetTrackedQuests is not implemented (client FUN_14072e210)"), "{err}");
    let err = rt.eval("t", "return QuestLib.GetTrackedEpisodes(true)").unwrap_err().to_string();
    assert!(err.contains("by distance is not implemented"), "{err}");
}

#[test]
fn untracked_quests_list_only_while_just_accepted_or_botched() {
    let (rt, units) = runtime();
    units.set_clock(1000);
    init(&units, &[], &[], vec![active(102, 2, 0)]);
    assert_eq!(tracked(&rt), "");
    // By distance with nothing to list: an empty table, no error.
    assert_eq!(eval(&rt, "return #QuestLib.GetTrackedEpisodes(true)"), ["Integer(0)"]);
    // A change to Accepted keeps the entry's flags and lists it for 10 s.
    state(&units, 102, 1);
    assert_eq!(tracked(&rt), "6");
    units.set_clock(1000 + 9_999);
    assert_eq!(tracked(&rt), "6");
    units.set_clock(1000 + 10_000);
    assert_eq!(tracked(&rt), "");
    // Botched leaves the log but stays listed.
    state(&units, 102, 4);
    assert_eq!(units.quest_state(102), 4);
    assert_eq!(tracked(&rt), "6");
}

#[test]
fn contracts_are_left_out() {
    let (rt, units) = runtime();
    init(&units, &[], &[], vec![active(104, 1, 0x2)]);
    assert_eq!(units.episode_state(7), 2);
    assert_eq!(tracked(&rt), "");
}

#[test]
fn episodes_list_in_the_order_they_became_active() {
    let (rt, units) = runtime();
    init(&units, &[], &[], vec![]);
    state(&units, 102, 1);
    state(&units, 100, 1);
    assert_eq!(tracked(&rt), "6 5");
    log(&rt);
    // A completed quest keeps its category at 2 while required quest 106 is not done: episode 6 stays active but
    // has no quest to list.
    state(&units, 102, 3);
    assert_eq!(units.episode_state(6), 2);
    assert_eq!(log(&rt), "");
    assert_eq!(tracked(&rt), "5");
    // With 106 done (103 and 107 are optional) the episode completes and leaves the active list.
    state(&units, 106, 3);
    assert_eq!(log(&rt), "6:2>3");
    // Taking 102 up again makes it active once more, now after episode 5.
    state(&units, 102, 1);
    assert_eq!(log(&rt), "6:3>2");
    assert_eq!(tracked(&rt), "5 6");
}

#[test]
fn categories_and_optional_quests_make_the_episode_state() {
    let (_rt, units) = runtime();
    init(&units, &[(100, false)], &[(101, 5)], vec![]);
    // Quest 100 (category 1) complete, 101 (category 2) mentioned: the highest state below 3.
    assert_eq!(units.episode_state(5), 1);
    state(&units, 101, 3);
    assert_eq!(units.episode_state(5), 3);
    // Episode 6: 102 and 106 complete, 103 and 107 optional.
    init(&units, &[(102, false), (106, true)], &[], vec![]);
    assert_eq!(units.episode_state(6), 3);
    // A repeatable quest whose record does not count for the period joins the completed set without its episode
    // being recomputed (it would read 3 if it were).
    state(&units, 106, 0);
    assert_eq!(units.episode_state(6), 2);
    init(&units, &[(106, false)], &[], vec![]);
    assert_eq!(units.quest_state(106), 3);
    assert_eq!(units.episode_state(6), 2);
}

#[test]
fn an_unlinked_quest_goes_to_episode_one() {
    let (rt, units) = runtime();
    init(&units, &[], &[], vec![active(105, 1, 0x2)]);
    assert_eq!(units.episode_state(1), 2);
    assert_eq!(tracked(&rt), "1");
}

#[test]
fn achieved_needs_every_required_objective() {
    let (_rt, units) = runtime();
    // Objective 0 (900) required, 1 (901) optional.
    init(&units, &[], &[], vec![active(100, 1, 0x2)]);
    assert_eq!(units.quest_state(100), 1);
    init(&units, &[], &[], vec![active(100, 1, 0x2 | 1 << 2)]);
    assert_eq!(units.quest_state(100), 2);
    // Quest 107: the dynamic objective 902 takes slot 1 (bit 3), and is required.
    let m = QuestInit {
        active: vec![QuestInitActive { dynamic_objective_id: 902, ..active(107, 1, 1 << 2) }],
        ..QuestInit::default()
    };
    units.apply(&AnyMessage::QuestInit(m));
    assert_eq!(units.quest_state(107), 1);
    init(&units, &[], &[], vec![active(107, 1, 1 << 2 | 1 << 3)]);
    assert_eq!(units.quest_state(107), 2);
}

#[test]
fn an_unknown_quest_ends_quest_init() {
    let (rt, units) = runtime();
    log(&rt);
    init(&units, &[], &[(102, 5), (4000, 5)], vec![active(100, 1, 0x2)]);
    assert_eq!(units.quest_state(102), 5);
    assert_eq!(units.quest_state(100), 0);
    assert!(!units.quest_log().initialized);
    assert_eq!(eval(&rt, "return QuestLib.IsInitialized()"), ["Boolean(false)"]);
    assert_eq!(log(&rt), "6:3>1");
    // 0x035C for an unknown quest changes nothing.
    state(&units, 4000, 1);
    assert_eq!(units.quest_state(4000), 0);
}

#[test]
fn the_count_leaves_out_contracts_and_quests_without_a_row() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return QuestLib.GetCount()"), ["Integer(0)"]);
    // 104 is a contract and 555 has no row.
    init(&units, &[], &[], vec![active(100, 1, 0), active(104, 1, 0), active(105, 1, 0), active(555, 1, 0)]);
    assert_eq!(eval(&rt, "return QuestLib.GetCount()"), ["Integer(2)"]);
}

#[test]
fn categories_are_known_through_their_stated_episodes() {
    use openstar_lua::quest_log::QuestCategoryRow;
    use openstar_lua::QuestCategoryLib;
    let mut d = data();
    d.categories.insert(1, QuestCategoryRow { title: "Tasks".into(), kind: 0 });
    d.categories.insert(2, QuestCategoryRow { title: "Story".into(), kind: 1 });
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(d));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(QuestLogLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    rt.register(QuestCategoryLib).unwrap();
    rt.eval(
        "t",
        "require 'QuestLib' QC = require 'QuestCategory' \
         function Known() local t = {} for _, c in ipairs(QuestLib.GetKnownCategories()) do \
           local e = {} for _, ep in ipairs(c:GetEpisodes()) do e[#e + 1] = ep:GetId() end \
           t[#t + 1] = c:GetId() .. '/' .. c:GetTitle() .. '/' .. c:GetCategoryType() .. '/' .. table.concat(e, ',') \
         end return table.concat(t, ' ') end",
    )
    .unwrap();
    let known = |rt: &LuaRuntime| -> String { rt.lua().load("return Known()").eval().unwrap() };
    assert_eq!(known(&rt), "");
    // The contract makes episode 7's category state 2 but is no quest to know it by.
    init(&units, &[], &[], vec![active(104, 1, 0)]);
    assert_eq!(known(&rt), "");
    // Quest 100 (no category: 1) is stated; episode 5's category 2 (quest 101) has no state yet.
    state(&units, 100, 1);
    assert_eq!(known(&rt), "1/Tasks/0/5");
    state(&units, 101, 5);
    state(&units, 102, 1);
    assert_eq!(known(&rt), "1/Tasks/0/5,6 2/Story/1/5");
    assert_eq!(
        eval(&rt, "local c = QuestLib.GetKnownCategories() return QC.is(c[1]), QC.is(1), c[1] == QuestLib.GetKnownCategories()[1], c[1] == c[2]"),
        ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );
}

#[test]
fn all_episodes_lists_by_state_then_the_unstarted_with_a_hub() {
    use openstar_lua::UnitState;
    let mut d = data();
    // Episode 5 has a Dominion hub, 6 none, 7 an Exile hub.
    d.episode_hubs = [(5, (0, 3)), (6, (0, 0)), (7, (4, 0))].into_iter().collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(d));
    units.insert(1, UnitState { kind: 20, initial_faction: 166, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(QuestLogLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    rt.eval(
        "t",
        "require 'QuestLib' function All(...) local t = {} for _, e in ipairs(QuestLib.GetAllEpisodes(...)) do \
         t[#t + 1] = e:GetId() end return table.concat(t, ' ') end",
    )
    .unwrap();
    let all = |args: &str| -> String { rt.lua().load(format!("return All({args})")).eval().unwrap() };
    init(&units, &[], &[], vec![]);
    assert_eq!(all(""), "");
    assert_eq!(all("false, true"), "5");
    state(&units, 100, 1);
    state(&units, 102, 3);
    state(&units, 106, 3);
    // Episode 5 is active, 6 complete; both stay on the state-0 list they started on.
    assert_eq!(all(""), "5");
    assert_eq!(all("true"), "5 6");
    assert_eq!(all("true, true"), "5 6 5");
}

#[test]
fn story_kinds_are_the_episode_flags() {
    let mut d = data();
    d.episode_flags = [(5, 0x20), (6, 0xc0)].into_iter().collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(d));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(QuestLogLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    rt.eval("t", "require 'QuestLib' E = {} for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do E[e:GetId()] = e end").unwrap();
    // No player: the unstarted list is filtered out, so start the episodes first.
    init(&units, &[], &[], vec![]);
    state(&units, 100, 1);
    state(&units, 102, 1);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes()) do E[e:GetId()] = e end").unwrap();
    let flags = "local s = {} for _, id in ipairs({5, 6}) do local e = E[id] \
        s[#s + 1] = tostring(e:IsWorldStory()) .. tostring(e:IsZoneStory()) .. tostring(e:IsRegionalStory()) end \
        return table.concat(s, ' ')";
    assert_eq!(eval(&rt, flags), [r#"String("truefalsefalse falsetruetrue")"#]);
    assert_eq!(eval(&rt, "return E[5].IsWorldStory(1)"), ["Boolean(false)"]);
}

#[test]
fn an_episodes_quests_are_its_stated_ones_less_the_abandoned() {
    let (rt, units) = runtime();
    init(&units, &[], &[], vec![active(104, 1, 0)]);
    state(&units, 102, 1);
    state(&units, 103, 6);
    state(&units, 106, 3);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true)) do if e:GetId() == 6 then E6 = e end end").unwrap();
    let quests = |arg: &str| -> String {
        rt.lua()
            .load(format!("local t = {{}} for _, q in ipairs(E6:GetAllQuests({arg})) do t[#t + 1] = q:GetId() end return table.concat(t, ' ')"))
            .eval()
            .unwrap()
    };
    // 103 is abandoned and lacks Quest2 flag 0x4; 107 has no state.
    assert_eq!(quests(""), "102 106");
    assert_eq!(quests("1"), "102 106");
    assert_eq!(quests("'1'"), "102 106");
    assert_eq!(quests("2"), "");
}
