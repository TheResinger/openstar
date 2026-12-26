//! The quest log (0x035F, 0x035C), the episodes derived from it, `QuestLib.GetTrackedEpisodes`, the PvP quest
//! natives and `Quest:Abandon` (0x035A), and the `Game.Episode` object.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterInitialize, QuestInit, QuestInitActive, QuestInitCompleted, QuestInitInactive,
    QuestObjectiveLocationUpdate, QuestObjectiveProgress, QuestState,
};
use openstar_lua::quest_direction::{QuestDirectionEntryRow, QuestDirectionRow, QuestDirectionTables};
use openstar_lua::quest_log::{EpisodeQuestRow, EpisodeText, QuestCategoryRow, QuestData, QuestObjectiveRow, QuestRow, QuestText};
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
    d.objectives.insert(900, QuestObjectiveRow { kind: 2, flags: 0, data: 0, count: 1, ..Default::default() });
    d.objectives.insert(901, QuestObjectiveRow { kind: 2, flags: 0x20, data: 0, count: 1, ..Default::default() });
    d.objectives.insert(902, QuestObjectiveRow { kind: 38, flags: 0, data: 0, count: 3, ..Default::default() });
    d.objectives.insert(903, QuestObjectiveRow { kind: 31, flags: 0, data: 0, count: 1, ..Default::default() });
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
    runtime_with(data())
}

fn runtime_with(data: QuestData) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(data));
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
fn character_initialize_computes_every_episode() {
    let (rt, units) = runtime();
    // Never computed: no category states, which reads complete.
    assert_eq!(units.episode_state(5), 3);
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize::default()));
    // Required quests not started: 0.
    assert_eq!([units.episode_state(5), units.episode_state(6)], [0, 0]);
    init(&units, &[(101, false)], &[], vec![active(100, 1, 0x2), active(102, 2, 0x2)]);
    assert_eq!([units.episode_state(5), units.episode_state(6)], [2, 2]);
    assert_eq!(log(&rt), "5:0>2 6:0>2 init");
}

#[test]
fn a_quest_without_objectives_is_told_of_as_accepted_first() {
    let (rt, units) = runtime();
    rt.eval(
        "t",
        "function Obj:OnQuestStateChanged(que, eState) Log[#Log + 1] = que:GetId() .. '=' .. eState end \
         Apollo.RegisterEventHandler('QuestStateChanged', 'OnQuestStateChanged', Obj)",
    )
    .unwrap();
    // Quest 105 is Achieved the moment it is taken; the event has the message's state.
    for s in [1, 2, 3] {
        state(&units, 105, s);
    }
    assert!(log(&rt).split(' ').filter(|l| l.starts_with("105=")).eq(["105=1", "105=2", "105=3"]));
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
    // By distance: no quest has a position yet, so every episode is as far as can be and the order stays.
    assert_eq!(rt.lua().load("return Tracked(true)").eval::<String>().unwrap(), "5 6");
}

/// The quests of an episode as their IDs, space-separated.
fn quest_ids(rt: &LuaRuntime, call: &str) -> String {
    rt.lua()
        .load(format!("local t = {{}} for _, q in ipairs({call}) do t[#t + 1] = q:GetId() end return table.concat(t, ' ')"))
        .eval()
        .unwrap()
}

#[test]
fn tracked_quests_are_the_stated_ones_that_count_as_tracked() {
    let (rt, units) = runtime();
    units.set_clock(1000);
    // Episode 6 (list order 102 103 107 106: 107 goes before 106 at the same order): 102 tracked, 103 not, 106
    // untracked but accepted again by 0x035C (its 10 s deadline), 107 botched.
    init(&units, &[], &[], vec![active(102, 1, 0x2), active(103, 2, 0), active(106, 1, 0)]);
    state(&units, 106, 2);
    state(&units, 106, 1);
    state(&units, 107, 4);
    rt.eval("t", "E = QuestLib.GetTrackedEpisodes()[1]").unwrap();
    assert_eq!(eval(&rt, "return E:GetId()"), ["Integer(6)"]);
    assert_eq!(quest_ids(&rt, "E:GetTrackedQuests()"), "102 107 106");
    assert_eq!(quest_ids(&rt, "E:GetTrackedQuests(0, true)"), "102 107 106");
    // A category filters; a numeric string converts.
    assert_eq!(quest_ids(&rt, "E:GetTrackedQuests(2)"), "");
    assert_eq!(quest_ids(&rt, "E:GetTrackedQuests('1')"), "102 107 106");
    units.set_clock(1000 + 10_000);
    assert_eq!(quest_ids(&rt, "E:GetTrackedQuests()"), "102 107");
    assert_eq!(units.quest_state(103), 2);
}

#[test]
fn visible_quests_of_a_story_episode_are_its_stated_ones_not_inactive() {
    let (rt, units) = runtime();
    // Episode 6: 102 active, 103 completed, 106 abandoned (inactive 6), 107 botched (inactive, but listed).
    init(&units, &[(103, false)], &[(106, 6), (107, 4)], vec![active(102, 1, 0)]);
    let e = "Episode6():GetVisibleQuests";
    rt.eval("t", "function Episode6() for _, e in ipairs(QuestLib.GetAllEpisodes(true)) do                   if e:GetId() == 6 then return e end end end").unwrap();
    assert_eq!(quest_ids(&rt, &format!("{e}()")), "102 103 107");
    assert_eq!(quest_ids(&rt, &format!("{e}(false, false, true, 2)")), "");
}

#[test]
fn visible_quests_of_a_task_episode_are_filtered_and_sorted() {
    let mut d = QuestData::default();
    d.episodes = [2].into_iter().collect();
    d.episode_flags.insert(2, 0x10);
    for (id, con, title) in [(200u32, 9u32, "Beta"), (201, 3, "alpha"), (202, 6, ""), (203, 1, "Alpha"), (204, 6, "Gamma")] {
        d.quests.insert(id, QuestRow { con_level: con, ..quest(&[], 0) });
        d.texts.insert(id, QuestText { title: title.into(), ..QuestText::default() });
        d.episode_quests.push(link(2, id, id - 199, 0));
    }
    let (rt, units) = runtime_with(d);
    use openstar_lua::UnitState;
    let player = UnitState { level: 14, ..UnitState::default() };
    units.insert(1, player);
    units.set_player(Some(1));
    // Quest 203 is completed; the rest are active.
    init(&units, &[(203, false)], &[], vec![active(200, 1, 0), active(201, 1, 0), active(202, 1, 0), active(204, 1, 0)]);
    rt.eval("t", "E = QuestLib.GetAllEpisodes(true)[1]").unwrap();
    assert_eq!(eval(&rt, "return E:GetId(), E:IsTaskOnly()"), ["Integer(2)", "Boolean(true)"]);
    // Floor 14 - 10 = 4: 201 (3) and 203 (1) are out-levelled, 203 also completed. By con level, stable.
    assert_eq!(quest_ids(&rt, "E:GetVisibleQuests()"), "202 204 200");
    // Every level and the completed one; by con level.
    assert_eq!(quest_ids(&rt, "E:GetVisibleQuests(true, true)"), "203 201 202 204 200");
    // By title in UTF-16 order (upper case first); the untitled quest goes first.
    assert_eq!(quest_ids(&rt, "E:GetVisibleQuests(true, true, true)"), "202 203 200 204 201");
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

#[test]
fn a_quests_getters_read_its_row_and_its_log_entry() {
    let mut d = data();
    d.quests.insert(102, QuestRow { con_level: 12, kind: 3, ..quest(&[], 0) });
    d.quests.insert(105, QuestRow { flags: 0x80_0000, ..quest(&[], 2) });
    d.texts.insert(102, QuestText {
        title: "Spy".into(),
        summary: "Go spy.".into(),
        completed_summary: "Spied.".into(),
        completion_override: "Report back.".into(),
        more_info: [
            ("Why?".into(), "Because.".into()),
            ("Who?".into(), "Them.".into()),
            ("Where?".into(), String::new()),
            ("When?".into(), "Now.".into()),
            Default::default(),
        ],
        ..QuestText::default()
    });
    d.texts.insert(103, QuestText {
        title: "Look".into(),
        more_info: [("A".into(), "B".into()), Default::default(), Default::default(), Default::default(), Default::default()],
        ..QuestText::default()
    });
    d.pvp_prefix = "[PvP] ".into();
    d.categories.insert(1, QuestCategoryRow { title: "Zone".into(), kind: 0 });
    let (rt, units) = runtime_with(d);
    init(&units, &[], &[(105, 7)], vec![active(102, 1, 2), active(103, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true)) do if e:GetId() == 6 then E6 = e end end \
                  for _, q in ipairs(E6:GetAllQuests()) do if q:GetId() == 102 then Q102 = q else Q103 = q end end")
        .unwrap();
    assert_eq!(
        eval(&rt, "return Q102:GetState(), Q102:IsKnown(), Q102:IsInLog(), Q102:IsTracked(), Q103:IsTracked(), Q102:IsIgnored()"),
        ["Integer(2)", "Boolean(true)", "Boolean(true)", "Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
    // 102 is PvP (type 3); its first episode is 6 (9 has no Episode row); 103 is optional for 6.
    assert_eq!(
        eval(&rt, "return Q102:GetTitle(), Q102:GetSummary(), Q102:GetConLevel(), Q102:GetEpisode():GetId(), \
                   Q102:IsOptionalForEpisode(6), Q103:IsOptionalForEpisode('6'), Q103:IsOptionalForEpisode(5), Q103:GetTitle()"),
        [
            "String(\"[PvP] Spy\")",
            "String(\"Go spy.\")",
            "Integer(12)",
            "Integer(6)",
            "Boolean(false)",
            "Boolean(true)",
            "Boolean(false)",
            "String(\"Look\")"
        ]
    );
    // The more-info pairs stop at the first with an empty text; 105 has no active entry and is not completed.
    assert_eq!(
        eval(&rt, "local t = Q102:GetMoreInfoText() return #t, t[1].strSay, t[2].strResponse, Q102:GetCompletedSummary(), \
                   Q102:GetCompletionObjectiveText(), Q102:GetCompletionObjectiveShortText(), #Q103:GetMoreInfoText()"),
        ["Integer(2)", "String(\"Why?\")", "String(\"Them.\")", "String(\"Spied.\")", "String(\"Report back.\")", "String(\"\")", "Integer(1)"]
    );
    // Category 0 reads as 1; category 2 has no row.
    assert_eq!(eval(&rt, "return Q102:GetCategory():GetId(), Q102:ShouldHideFromQuestLog()"), ["Integer(1)", "Boolean(false)"]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do if e:GetId() == 1 then E1 = e end end").unwrap();
    // 105 sits on the task episode, ignored, and hidden from the log.
    assert_eq!(
        eval(&rt, "local q = E1:GetAllQuests()[1] return q:GetId(), q:GetState(), q:IsIgnored(), q:IsInLog(), \
                   q:ShouldHideFromQuestLog(), q:GetCategory(), q:GetEpisode():GetId()"),
        ["Integer(105)", "Integer(7)", "Boolean(true)", "Boolean(false)", "Boolean(true)", "Nil", "Integer(1)"]
    );
}

#[test]
fn progress_counts_the_required_quests_and_the_completed() {
    let (rt, units) = runtime();
    init(&units, &[(106, false)], &[], vec![active(102, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true)) do if e:GetId() == 6 then E6 = e end end").unwrap();
    // Episode 6: 102, 999 (no Quest2 row, never linked), 106 (completed); 103 and 107 are optional.
    assert_eq!(
        eval(&rt, "local p, q = E6:GetProgress(), E6:GetProgress(2) return p.nTotal, p.nCompleted, q.nTotal, q.nCompleted"),
        ["Integer(2)", "Integer(1)", "Integer(0)", "Integer(0)"]
    );
}

#[test]
fn an_episodes_texts_and_task_flag_read_its_row() {
    let mut d = data();
    d.episode_texts.insert(6, EpisodeText { name: "Six".into(), briefing: "Go.".into(), end_summary: "Done.".into() });
    d.episode_flags.insert(6, 0x10);
    let (rt, units) = runtime_with(d);
    init(&units, &[], &[], vec![active(102, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do if e:GetId() == 6 then E6 = e end end")
        .unwrap();
    assert_eq!(
        eval(&rt, "return E6:GetTitle(), E6:GetDesc(), E6:GetSummary(), E6:IsTaskOnly()"),
        ["String(\"Six\")", "String(\"Go.\")", "String(\"Done.\")", "Boolean(true)"]
    );
}

#[test]
fn row_and_inactive_getters() {
    let mut d = data();
    d.quests.insert(102, QuestRow { kind: 6, min_level: 4, sub_type: 9, repeat_period: 2, flags: 0x8000, ..quest(&[], 0) });
    d.quests.insert(103, QuestRow { flags: 0x4000, ..quest(&[], 0) });
    let (rt, units) = runtime_with(d);
    // 102 Achieved (no objectives), 103 Accepted, 106 Mentioned (5).
    init(&units, &[], &[(106, 5)], vec![active(102, 2, 0), active(103, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true)) do if e:GetId() == 6 then E6 = e end end \
                  for _, q in ipairs(E6:GetAllQuests()) do Q = Q or {} Q[q:GetId()] = q end")
        .unwrap();
    assert_eq!(
        eval(&rt, "local q = Q[102] return q:GetType(), q:GetMinLevel(), q:GetSubType(), q:GetRepeatPeriod(), q:IsBreadcrumb(), \
                   q:IsPvPQuest(), q:IsContract(), q:CanAbandon(), q:GetContactInfo()"),
        ["Integer(6)", "Integer(4)", "Integer(9)", "Integer(2)", "Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)", "Nil"]
    );
    // 103 has flag 0x4000; 106 is Mentioned.
    assert_eq!(
        eval(&rt, "return Q[103]:CanAbandon(), Q[106]:IsMentioned(), Q[106]:IsInactive(), Q[106]:IsIgnored(), Q[103]:IsInactive()"),
        ["Boolean(false)", "Boolean(true)", "Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
    let err = rt.eval("t", "return Q[103]:GetGroup()").unwrap_err().to_string();
    assert!(err.contains("Quest:GetGroup is not implemented"), "{err}");
}

/// `Quest:GetRewardData` as `"choices | fixed"`, each entry `idReward:eType:...`.
const DESCRIBE_REWARDS: &str = "function Describe(q) \
    local function one(e) local s = (e.idReward or '-') .. ':' .. e.eType \
      if e.itemReward then s = s .. ':item' .. e.itemReward:GetItemId() end \
      if e.strFactionName then s = s .. ':' .. e.strFactionName end \
      if e.idObject then s = s .. ':obj' .. e.idObject end \
      if e.eCurrencyType then s = s .. ':cur' .. e.eCurrencyType end \
      return s .. ':' .. e.nAmount end \
    local d = q:GetRewardData() local c, f = {}, {} \
    for _, e in ipairs(d.arRewardChoices) do c[#c + 1] = one(e) end \
    for _, e in ipairs(d.arFixedRewards) do f[#f + 1] = one(e) end \
    return table.concat(c, ' ') .. ' | ' .. table.concat(f, ' ') end";

#[test]
fn reward_data_offers_the_choices_the_player_can_use_and_sums_reputation() {
    use openstar_lua::item::{Item2Row, ItemData};
    use openstar_lua::openstar_rules::FormulaRow;
    use openstar_lua::quest_log::{QuestDifficultyRow, QuestRewardRow, RewardFaction};
    use openstar_lua::{LuaQuest, UnitState};
    use std::collections::HashMap;

    let mut d = QuestData::default();
    d.quests.insert(200, QuestRow { con_level: 3, difficulty: 1, ..QuestRow::default() });
    d.quests.insert(201, QuestRow { cash_override: 77, ..QuestRow::default() });
    d.difficulties.insert(1, QuestDifficultyRow { cash: 10.0, ..QuestDifficultyRow::default() });
    d.factions.insert(50, RewardFaction { flags: 0, name: "Dominion".into(), ..Default::default() });
    d.factions.insert(51, RewardFaction { flags: 1, name: "Hidden".into(), ..Default::default() });
    let reward = |id, kind, object, amount, flags| QuestRewardRow { id, kind, object, amount, flags };
    d.rewards.insert(
        200,
        vec![
            reward(1, 1, 500, 1, 1), // class 2 only: not offered
            reward(2, 1, 501, 2, 1),
            reward(3, 1, 500, 1, 3), // flag 0x2: offered anyway
            reward(4, 2, 50, 100, 0),
            reward(5, 2, 50, 25, 0),
            reward(6, 2, 51, 10, 0), // faction flag 0x1
            reward(7, 3, 2, 40, 0),
            reward(8, 4, 9, 5, 0), // tradeskill XP: no tradeskills kept
            reward(9, 1, 999, 1, 0), // no such item
        ],
    );
    d.rewards.insert(201, vec![reward(10, 1, 500, 1, 1), reward(11, 1, 500, 2, 1)]);
    let rows = [
        Item2Row { id: 500, class_required: 0b10, ..Item2Row::default() },
        Item2Row { id: 501, race_required: 0b1, ..Item2Row::default() },
    ];
    let items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    let cash = FormulaRow { floats: [2.0, 0.0, 0.0, 0.0, 0.0], ..FormulaRow::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([(0x212, cash)])).with_quest_data(d));
    units.insert(1, UnitState { class_id: 1, race: 1, ..UnitState::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items));
    rt.eval("t", DESCRIBE_REWARDS).unwrap();
    let g = rt.lua().globals();
    g.set("Q200", LuaQuest(200)).unwrap();
    g.set("Q201", LuaQuest(201)).unwrap();
    g.set("Q202", LuaQuest(202)).unwrap();
    // Money: 3^2 * 10 + 0.5, truncated.
    assert_eq!(
        eval(&rt, "return Describe(Q200)"),
        ["String(\"2:1:item501:2 3:1:item500:1 | 0:3:cur1:90 7:3:obj2:cur2:40 9:1:1 -:2:Dominion:obj50:125\")"]
    );
    // No choice is offered: the first one is. The override is the money.
    assert_eq!(eval(&rt, "return Describe(Q201)"), ["String(\"10:1:item500:1 | 0:3:cur1:77\")"]);
    assert_eq!(eval(&rt, "return Describe(Q202)"), ["String(\" | \")"]);
}

#[test]
fn reward_xp_scales_by_difficulty_and_level_differential() {
    use openstar_lua::quest_log::{LevelDifferentialRow, QuestDifficultyRow};
    use openstar_lua::{LuaQuest, UnitState};

    let mut d = QuestData::default();
    d.quests.insert(300, QuestRow { con_level: 10, difficulty: 2, ..QuestRow::default() });
    d.quests.insert(301, QuestRow { con_level: 10, difficulty: 2, xp_override: 55, ..QuestRow::default() });
    d.quests.insert(302, QuestRow { con_level: 11, difficulty: 2, ..QuestRow::default() });
    d.quests.insert(303, QuestRow { con_level: 10, difficulty: 9, xp_override: 55, ..QuestRow::default() });
    d.difficulties.insert(2, QuestDifficultyRow { xp: 1.5, ..QuestDifficultyRow::default() });
    d.quest_xp_per_level.insert(10, 1000);
    // Differentials -1 (ID 1), 0 (ID 2) and 1 (ID 3); a quest further above clamps to 1.
    d.level_differentials = vec![
        LevelDifferentialRow { id: 1, value: -1, quest_xp: 0.5 },
        LevelDifferentialRow { id: 2, value: 0, quest_xp: 1.0 },
        LevelDifferentialRow { id: 3, value: 1, quest_xp: 1.25 },
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(d));
    units.insert(1, UnitState { level: 5, ..UnitState::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let g = rt.lua().globals();
    for q in [300, 301, 302, 303] {
        g.set(format!("Q{q}"), LuaQuest(q)).unwrap();
    }
    // Level 5: +5 clamps to 1 (x1.25); the override wins; con level 11 has no XpPerLevel row; no difficulty row.
    assert_eq!(
        eval(&rt, "return Q300:CalcRewardXP(), Q301:CalcRewardXP(), Q302:CalcRewardXP(), Q303:CalcRewardXP()"),
        ["Integer(1875)", "Integer(55)", "Integer(0)", "Integer(0)"]
    );
    // Scaled to level 10: differential 0 (x1.0); at 11, -1 (x0.5).
    units.update(1, |u| u.scaled_level = 10);
    assert_eq!(eval(&rt, "return Q300:CalcRewardXP()"), ["Integer(1500)"]);
    units.update(1, |u| u.scaled_level = 11);
    assert_eq!(eval(&rt, "return Q300:CalcRewardXP()"), ["Integer(750)"]);
}

#[test]
fn context_spells_answer_get_spell_and_a_group_lets_a_quest_be_shared() {
    use openstar_lua::openstar_wire::{CharacterIdentity, ContextSpellShortcut, GroupInfo, GroupJoined};
    use openstar_lua::LuaQuest;

    let mut d = data();
    d.quests.insert(100, QuestRow { share: 1, ..quest(&[900, 901], 0) });
    d.quests.insert(102, QuestRow { flags: 0x2000, ..quest(&[], 0) });
    let (rt, units) = runtime_with(d);
    // 100 Accepted, 101 Accepted, 102 Achieved.
    init(&units, &[], &[], vec![active(100, 1, 0), active(101, 1, 0), active(102, 2, 0)]);
    let shortcut = |spell4_id, owner_type, owner_id, add| {
        units.apply(&AnyMessage::ContextSpellShortcut(ContextSpellShortcut { spell4_id, owner_type, owner_id, add }));
    };
    shortcut(4001, 1, 100, true);
    shortcut(4002, 2, 901, true);
    shortcut(4003, 1, 102, true);
    shortcut(4004, 1, 101, true);
    shortcut(4004, 1, 101, false);
    let g = rt.lua().globals();
    for q in [100, 101, 102] {
        g.set(format!("Q{q}"), LuaQuest(q)).unwrap();
    }
    let spells = |code: &str| -> Vec<u32> {
        rt.eval("t", code)
            .unwrap()
            .iter()
            .map(|v| v.as_userdata().map_or(0, |u| u.borrow::<openstar_lua::buff::LuaSpell>().unwrap().0))
            .collect()
    };
    assert_eq!(
        spells("return Q100:GetSpell(), Q100:GetSpell(0), Q100:GetSpell(1), Q100:GetSpell(2), Q100:GetSpell(-1), \
                Q101:GetSpell(), Q102:GetSpell(), Q102:GetSpell(0)"),
        [4001, 0, 4002, 0, 4001, 0, 4003, 0]
    );
    assert_eq!(eval(&rt, "return Q100:CanShare(), Q101:CanShare()"), ["Boolean(false)", "Boolean(false)"]);
    let me = CharacterIdentity { realm_id: 1, character_id: 1 };
    let group = GroupInfo { group_id: 7, max_size: 5, leader: me.clone(), ..Default::default() };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: me, group }));
    assert_eq!(eval(&rt, "return Q100:CanShare(), Q101:CanShare()"), ["Boolean(true)", "Boolean(false)"]);
}

#[test]
fn virtual_items_come_from_the_active_quests_pushes_and_token_objectives() {
    use openstar_lua::item::VirtualItemRow;
    use openstar_lua::{ItemData, ItemKindRow, ItemLib};
    use std::collections::HashMap;

    let mut d = QuestData::default();
    let token = |item, count, flags| (item, count, flags);
    let mut q400 = quest(&[910, 911], 0);
    q400.virtual_items = [token(70, 3, 0b10), token(71, 2, 0b01), token(0, 1, 1), token(73, 0, 0b10)];
    d.quests.insert(400, q400);
    let mut q401 = quest(&[], 0);
    q401.virtual_items = [token(72, 1, 0x40), (0, 0, 0), (0, 0, 0), (0, 0, 0)];
    d.quests.insert(401, q401);
    d.objectives.insert(910, QuestObjectiveRow { kind: 2, flags: 0, data: 0, count: 1, ..Default::default() });
    d.objectives.insert(911, QuestObjectiveRow { kind: 32, flags: 0, data: 77, count: 5, ..Default::default() });
    let (mut rt, units) = runtime_with(d);
    let mut items = ItemData::from_rows(&[], HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    items.types.insert(5, ItemKindRow { text_id: 500, ..ItemKindRow::default() });
    items.texts.insert(500, "Quest Item".into());
    for (id, name) in [(70, 1), (71, 2), (72, 3), (77, 4)] {
        let row = VirtualItemRow { icon: format!("icon{id}"), item_type: 5, name_text: name, flavor_text: 0 };
        items.texts.insert(name, format!("Token{id}"));
        items.virtual_items.insert(id, row);
    }
    rt.attach_items(Rc::new(items));
    rt.register(ItemLib).unwrap();
    rt.eval("t", "Item = require 'Item'").unwrap();
    // 400 Accepted with objective 0 complete and 5 of objective 1's tokens; 401 Achieved.
    let mut a400 = active(400, 1, 1 << 2);
    a400.objective_counts = vec![0, 5];
    init(&units, &[], &[], vec![a400, active(401, 2, 0)]);
    assert_eq!(
        eval(
            &rt,
            "local t = {} for _, v in ipairs(Item.GetVirtualItems()) do \
             t[#t + 1] = v.strName .. ':' .. v.nCount .. ':' .. v.strIcon .. ':' .. v.eType .. ':' .. v.queOwner:GetId() end \
             return table.concat(t, ' ')"
        ),
        ["String(\"Token70:3:icon70:Quest Item:400 Token77:5:icon77:Quest Item:400 Token72:1:icon72:Quest Item:401\")"]
    );
}

#[test]
fn an_episode_hub_reads_its_location_and_zones() {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    use openstar_lua::quest_log::QuestHubRow;
    use openstar_lua::zone::ZoneRow;
    use openstar_lua::UnitState;
    let mut d = data();
    // Episode 5 has Dominion hub 3 and Exile hub 4 (no `QuestHub.tbl` row); 6 has none.
    d.episode_hubs = [(5, (4, 3)), (6, (0, 0))].into_iter().collect();
    d.hubs = [(3, QuestHubRow { location: 70, name: "Camp".into() })].into_iter().collect();
    let mut path = PathData::default();
    path.world_locations.insert(70, WorldLocation { position: [1.0, 2.0, 3.0], zone: 12, ..Default::default() });
    let zone = |name: &str, parent: u32| ZoneRow { name: name.into(), parent, ..Default::default() };
    let zones = [(12, zone("Hollow", 11)), (11, zone("Glade", 10)), (10, zone("Algoroc", 0))].into_iter().collect();
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_quest_data(d).with_path_data(path).with_world_zones(zones),
    );
    units.insert(1, UnitState { kind: 20, initial_faction: 166, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(QuestLogLib).unwrap();
    rt.register(EpisodeLib).unwrap();
    init(&units, &[], &[], vec![]);
    rt.eval("t", "require 'QuestLib' E = {} for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do E[e:GetId()] = e end")
        .unwrap();
    assert_eq!(
        eval(&rt, "local h = E[5]:GetHub() local p = h:GetLocation() \
                   return h:GetName(), h:GetSubZoneName(), h:GetWorldZoneName(), h:GetWorldZoneId(), p.x, p.y, p.z, \
                   h == E[5]:GetHub()"),
        [
            "String(\"Camp\")",
            "String(\"Hollow\")",
            "String(\"Algoroc\")",
            "Integer(10)",
            "Integer(1)",
            "Integer(2)",
            "Integer(3)",
            "Boolean(true)"
        ]
    );
    // An Exile player gets hub 4, which has no row: nil.
    units.update(1, |u| u.initial_faction = 167);
    assert_eq!(eval(&rt, "return E[5]:GetHub()"), ["Nil"]);
}

#[test]
fn an_episodes_con_level_is_the_lowest_of_its_quests() {
    let mut d = data();
    // Episode 6 links 102 (0, taken first), 103 (12, replaces the 0), 106 (9) and 107 (15); 999 has no row.
    d.quests.insert(103, QuestRow { con_level: 12, ..quest(&[], 0) });
    d.quests.insert(106, QuestRow { con_level: 9, repeat_period: 1, ..quest(&[], 0) });
    d.quests.insert(107, QuestRow { con_level: 15, ..quest(&[900, 903], 0) });
    let (rt, units) = runtime_with(d);
    assert_eq!(units.episode_con_level(6), 9);
    assert_eq!(units.episode_con_level(9), 0);
    init(&units, &[], &[], vec![active(102, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do if e:GetId() == 6 then E6 = e end end")
        .unwrap();
    assert_eq!(eval(&rt, "return E6:GetConLevel()"), ["Integer(9)"]);
}

#[test]
fn an_episodes_colored_difficulty_is_its_level_differential_row() {
    use openstar_lua::quest_log::LevelDifferentialRow;
    use openstar_lua::UnitState;

    let mut d = data();
    d.quests.insert(102, QuestRow { con_level: 7, ..quest(&[], 0) });
    d.quests.insert(103, QuestRow { con_level: 9, ..quest(&[], 0) });
    d.quests.insert(106, QuestRow { con_level: 8, repeat_period: 1, ..quest(&[], 0) });
    d.quests.insert(107, QuestRow { con_level: 8, ..quest(&[900, 903], 0) });
    d.level_differentials = vec![
        LevelDifferentialRow { id: 4, value: -1, quest_xp: 0.5 },
        LevelDifferentialRow { id: 5, value: 0, quest_xp: 1.0 },
        LevelDifferentialRow { id: 6, value: 2, quest_xp: 1.25 },
    ];
    let (rt, units) = runtime_with(d);
    init(&units, &[], &[], vec![active(102, 1, 0)]);
    rt.eval("t", "for _, e in ipairs(QuestLib.GetAllEpisodes(true, true)) do if e:GetId() == 6 then E6 = e end end")
        .unwrap();
    // No player: nil.
    assert_eq!(eval(&rt, "return E6:GetColoredDifficulty()"), ["Nil"]);
    // Con level 7 at level 7 is 0 (ID 5); at 1, +6 clamps to 2 (ID 6); scaled to 8, -1 (ID 4).
    units.insert(1, UnitState { level: 7, ..UnitState::default() });
    units.set_player(Some(1));
    assert_eq!(eval(&rt, "return E6:GetColoredDifficulty()"), ["Integer(5)"]);
    units.update(1, |u| u.level = 1);
    assert_eq!(eval(&rt, "return E6:GetColoredDifficulty()"), ["Integer(6)"]);
    units.update(1, |u| u.scaled_level = 8);
    assert_eq!(eval(&rt, "return E6:GetColoredDifficulty()"), ["Integer(4)"]);
    // A value between the rows (+1 at level 6) names none: ID 1.
    units.update(1, |u| u.scaled_level = 6);
    assert_eq!(eval(&rt, "return E6:GetColoredDifficulty()"), ["Integer(1)"]);
}

/// The events queued since the last call, as `name(args)`.
fn events(units: &Units) -> Vec<String> {
    units.drain_ui_events().into_iter().map(|e| format!("{}{:?}", e.name, e.args)).collect()
}

#[test]
fn the_highlight_and_the_tracked_flag() {
    use openstar_lua::openstar_wire::QuestTrack;
    use openstar_lua::unit::ClientRequest;
    use openstar_lua::{GameInfo, GameLib, LuaQuest, QuestLib};
    let mut d = data();
    d.quests.get_mut(&100).unwrap().gates.path = 0;
    let (mut rt, units) = runtime_with(d);
    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = "Aurin".into();
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.register(QuestLib).unwrap();
    let g = rt.lua().globals();
    g.set("Q100", LuaQuest(100)).unwrap();
    g.set("Q102", LuaQuest(102)).unwrap();
    // 100 tracked, 102 not; 105 has no entry.
    init(&units, &[], &[], vec![active(100, 1, 0x2), active(102, 1, 0)]);
    events(&units);
    rt.eval("t", "require 'Quest'").unwrap();
    assert_eq!(eval(&rt, "return Quest.GetActiveQuest(), Q100:IsActiveQuest(), Q100.IsActiveQuest({})"), ["Nil", "Boolean(false)", "Boolean(false)"]);

    rt.eval("t", "Q100:SetActiveQuest(true)").unwrap();
    assert_eq!(events(&units), ["QuestHighlightChanged[Quest(100), Bool(true)]"]);
    assert_eq!(eval(&rt, "return Q100:IsActiveQuest(), Quest.GetActiveQuest() == Q100"), ["Boolean(true)", "Boolean(true)"]);
    // Another character does not own it.
    *info.character_name.borrow_mut() = "Other".into();
    assert_eq!(eval(&rt, "return Q100:IsActiveQuest()"), ["Boolean(false)"]);
    rt.eval("t", "Q100:SetActiveQuest(false)").unwrap();
    assert_eq!(units.active_quest(), 100);
    *info.character_name.borrow_mut() = "Aurin".into();
    // Switching fires for the new quest, then the old; an untracked quest is highlighted but not "active".
    rt.eval("t", "Q102:SetActiveQuest(true)").unwrap();
    assert_eq!(
        events(&units),
        ["QuestHighlightChanged[Quest(102), Bool(true)]", "QuestHighlightChanged[Quest(100), Bool(false)]"]
    );
    assert_eq!(eval(&rt, "return Q102:IsActiveQuest()"), ["Boolean(false)"]);
    // Toggling off clears without an event; toggling on fires.
    rt.eval("t", "Q102:ToggleActiveQuest()").unwrap();
    assert_eq!(units.active_quest(), 0);
    assert!(events(&units).is_empty());
    rt.eval("t", "Q100:ToggleActiveQuest()").unwrap();
    assert_eq!(events(&units), ["QuestHighlightChanged[Quest(100), Bool(true)]"]);

    // Tracking 102 sends 0x0364 and fires; its third argument is subMissionPathType < 4.
    units.drain_requests();
    rt.eval("t", "Q102:SetTracked(true)").unwrap();
    assert!(units.quest_tracked(102));
    assert_eq!(units.drain_requests(), [ClientRequest::QuestTrack(QuestTrack { quest_id: 102, tracked: true })]);
    assert_eq!(events(&units), ["QuestTrackedChanged[Quest(102), Bool(true), Bool(false)]"]);
    // Untracking the highlighted quest clears the highlight.
    rt.eval("t", "Q100:SetTracked(false)").unwrap();
    assert!(!units.quest_tracked(100));
    assert_eq!(units.active_quest(), 0);
    assert_eq!(events(&units), ["QuestTrackedChanged[Quest(100), Bool(false), Bool(true)]"]);
    assert_eq!(units.drain_requests(), [ClientRequest::QuestTrack(QuestTrack { quest_id: 100, tracked: false })]);
    // Untracking an untracked quest does nothing; a quest with no entry does nothing.
    rt.eval("t", "Q100:SetTracked(false) Q100.SetTracked(LuaQuestNone)").unwrap();
    rt.lua().globals().set("Q105", LuaQuest(105)).unwrap();
    rt.eval("t", "Q105:SetTracked(true) Q105:ToggleTracked()").unwrap();
    assert!(units.drain_requests().is_empty());
    assert!(events(&units).is_empty());
    // Toggling flips; once untracked the highlight is cleared, whichever quest it names.
    rt.eval("t", "Q102:SetActiveQuest(true) Q100:ToggleTracked()").unwrap();
    assert!(units.quest_tracked(100));
    assert_eq!(units.active_quest(), 102);
    rt.eval("t", "Q100:ToggleTracked()").unwrap();
    assert_eq!(units.active_quest(), 0);
    assert_eq!(units.drain_requests().len(), 2);
}

/// PvP quests (`type` 3) 201..206 beside the non-PvP 100: 201 and 204 Accepted, 202 Botched with flag 0x4000 (so in
/// the inactive map, not the active tree), 203 Achieved, 205 Accepted with flag 0x4000, 206 with no state. Each has
/// the open objective 900, so Accepted stays Accepted.
fn pvp_runtime() -> (LuaRuntime, Rc<Units>) {
    let mut d = data();
    for id in 201..=206 {
        d.quests.insert(id, QuestRow { kind: 3, ..quest(&[900], 0) });
    }
    d.quests.get_mut(&202).unwrap().flags = 0x4000;
    d.quests.get_mut(&205).unwrap().flags = 0x4000;
    let (mut rt, units) = runtime_with(d);
    rt.register(openstar_lua::QuestLib).unwrap();
    init(
        &units,
        &[],
        &[],
        vec![active(205, 1, 0), active(204, 1, 0), active(203, 2, 0), active(100, 1, 0), active(202, 4, 0), active(201, 1, 0)],
    );
    units.drain_requests();
    (rt, units)
}

fn abandoned(units: &Units) -> Vec<u16> {
    use openstar_lua::unit::ClientRequest;
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::QuestAbandon(m) => m.quest_id,
            r => panic!("unexpected request {r:?}"),
        })
        .collect()
}

#[test]
fn the_active_pvp_quest_count_leaves_out_achieved_and_other_types() {
    let (rt, units) = pvp_runtime();
    // 201, 204 and 205; not 203 (Achieved), 100 (not PvP), 202 (Botched, no active entry) or 206 (no state).
    assert_eq!(eval(&rt, "return QuestLib.GetActivePvPQuestCount()"), ["Integer(3)"]);
    state(&units, 203, 1);
    assert_eq!(eval(&rt, "return QuestLib.GetActivePvPQuestCount()"), ["Integer(4)"]);
}

#[test]
fn abandon_all_pvp_quests_sends_one_abandon_per_abandonable_quest_in_id_order() {
    let (rt, units) = pvp_runtime();
    // 205's 0x4000 stops it; 203 is Achieved; 202 has no active entry.
    assert_eq!(eval(&rt, "return QuestLib.AbandonAllPvPQuests()"), Vec::<String>::new());
    assert_eq!(abandoned(&units), [201, 204]);
    // Nothing changes until the server answers.
    assert_eq!(eval(&rt, "return QuestLib.GetActivePvPQuestCount()"), ["Integer(3)"]);
}

#[test]
fn quest_abandon_sends_when_the_quest_can_be_abandoned() {
    use openstar_lua::LuaQuest;
    let (rt, units) = pvp_runtime();
    let g = rt.lua().globals();
    for id in [100, 202, 203, 205, 206] {
        g.set(format!("Q{id}"), LuaQuest(id)).unwrap();
    }
    // 100 (any type), 202 (Botched, so its 0x4000 does not stop it) and 203 (Achieved without 0x8000) can; 205
    // (0x4000) and 206 (no state) cannot; nothing for a value that is not a quest.
    assert_eq!(eval(&rt, "return Q100:Abandon()"), Vec::<String>::new());
    rt.eval("t", "Q203:Abandon() Q202:Abandon() Q205:Abandon() Q206:Abandon() Q100.Abandon({}) Q100.Abandon()").unwrap();
    assert_eq!(abandoned(&units), [100, 203, 202]);
}

#[test]
fn imbuement_quests_come_from_the_imbuement_table() {
    use openstar_lua::LuaQuest;
    let mut d = data();
    d.imbuement_quests = [101, 106].into_iter().collect();
    let (rt, _units) = runtime_with(d);
    rt.lua().globals().set("Q101", LuaQuest(101)).unwrap();
    rt.lua().globals().set("Q102", LuaQuest(102)).unwrap();
    assert_eq!(
        eval(&rt, "return Q101:IsImbuementQuest(), Q102:IsImbuementQuest(), Q101.IsImbuementQuest(1)"),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
}

/// `QuestLib.GetEpisode` (`FUN_140749e10`): a known episode whose state is not 0, nil otherwise.
#[test]
fn get_episode_by_id() {
    let (rt, units) = runtime();
    // Quest 100 (category 1) complete, 101 (category 2) unknown: episode 5's state is 0.
    init(&units, &[(100, false)], &[], vec![]);
    let get = |id: u32| eval(&rt, &format!("local e = QuestLib.GetEpisode({id}) return e and e:GetId() or false"));
    // Episode 1 has no quests (state 3); 9 is not in Episode.tbl.
    assert_eq!(get(1), ["Integer(1)"]);
    assert_eq!(get(9), ["Boolean(false)"]);
    assert_eq!(units.episode_state(5), 0);
    assert_eq!(get(5), ["Boolean(false)"]);
}

/// Quest 3480's rows and texts, with a level 3 Exile Esper as the player: Commander Durek (11061) gives it and
/// Deadeye Brightland (11063) receives it.
fn reporting_for_duty() -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::communicator::CommunicatorData;
    use openstar_lua::item::{Item2Row, ItemData};
    use openstar_lua::openstar_rules::faction::Factions;
    use openstar_lua::player_info::ClassNames;
    use openstar_lua::quest::TALK_TO_TEXT;
    use openstar_lua::{LuaQuest, UnitState};
    use std::collections::HashMap;

    let mut d = QuestData::default();
    d.quests.insert(3480, QuestRow { flags: 0x4, ..quest(&[], 0) });
    d.quests.insert(3481, QuestRow { flags: 0x8, ..quest(&[], 0) });
    d.texts.insert(3480, QuestText {
        summary: "$(creature=11061) has asked you to assist with rescuing survivors from yeti in the woods. Afterwards, \
                  report to $(creature=11063) at the base camp near the <text Link=\"Location:19398\">Ancient Tower</text>."
            .into(),
        completed_summary: "$1n thanked $(player.name), $i(player.class).".into(),
        more_info: [
            ("$(self.visual=131)I am $n(self).".into(), "$^$2n here.".into()),
            ("$(creature=99)".into(), "Unreached".into()),
            ("After".into(), "After".into()),
            Default::default(),
            Default::default(),
        ],
        completed_objective_short: "Find $(creature=11063)".into(),
        ..QuestText::default()
    });
    let names = HashMap::from([(11061, "Commander Durek".to_owned()), (11063, "Deadeye Brightland".to_owned())]);
    let contacts = |c: u32| HashMap::from([(3480, vec![c]), (3481, vec![c])]);
    let factions = Factions::from_rows([(166, 0), (171, 0), (218, 0)], [(166, 171, 8), (218, 171, 0)]);
    let texts = [(TALK_TO_TEXT, "Talk to $^$1n"), (7, "Esper"), (8, "Esper")].map(|(id, t)| (id, t.to_owned()));
    let units = Units::new(Formulas::from_rows([]))
        .with_quest_data(d)
        .with_creature_names(names)
        .with_creature_factions(HashMap::from([(11061, 171), (11063, 171)]))
        .with_communicator(CommunicatorData::new([], contacts(11061), contacts(11063)))
        .with_class_names(HashMap::from([(3, ClassNames { name: 7, female: 8 })]))
        .with_ui_texts(HashMap::from(texts))
        .with_factions(factions);
    let units = Rc::new(units);
    let player = UnitState { name: "Tess".into(), class_id: 3, level: 3, faction: 166, initial_faction: 166, ..UnitState::default() };
    units.insert(1, player);
    units.set_player(Some(1));
    let rows = [Item2Row { id: 500, name_text: 9, ..Item2Row::default() }];
    let warmers = "Outrider's Hand Warmers{p:Outrider's Hand Warmers}".to_owned();
    let mut items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    items.texts.insert(9, warmers);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items));
    rt.lua().globals().set("Q", LuaQuest(3480)).unwrap();
    rt.lua().globals().set("R", LuaQuest(3481)).unwrap();
    (rt, units)
}

#[test]
fn quest_texts_name_their_creatures_and_the_player() {
    let (rt, units) = reporting_for_duty();
    init(&units, &[], &[], vec![active(3480, 1, 0)]);
    let string = |s: &str| format!("String({s:?})");
    assert_eq!(
        eval(&rt, "return Q:GetSummary(), Q:GetCompletedSummary(), Q:GetCompletionObjectiveText(), Q:GetCompletionObjectiveShortText()"),
        [
            string(
                "Commander Durek has asked you to assist with rescuing survivors from yeti in the woods. Afterwards, \
                 report to Deadeye Brightland at the base camp near the <text Link=\"Location:19398\">Ancient Tower</text>."
            ),
            string("Deadeye Brightland thanked Tess, an Esper."),
            string("Talk to Deadeye Brightland"),
            string("Find Deadeye Brightland"),
        ]
    );
    // The giver speaks; a pair whose text comes out empty ends the list.
    assert_eq!(
        eval(&rt, "local t = Q:GetMoreInfoText() return #t, t[1].strSay, t[1].strResponse"),
        ["Integer(1)".to_owned(), string("I am Commander Durek."), string("Tess here.")]
    );
}

#[test]
fn the_contact_follows_the_quests_state_and_the_creatures_faction() {
    let (rt, units) = reporting_for_duty();
    let contact = "local function c(q) local t = q:GetContactInfo() \
                   return t and t.idUnit .. ' ' .. t.strName .. ' ' .. t.strSprite or 'none' end return c(Q), c(R)";
    let read = |rt: &LuaRuntime| rt.lua().load(contact).eval::<(String, String)>().unwrap();
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    // Unknown quests have no contact.
    assert_eq!(read(&rt), pair("none", "none"));
    // Mentioned (5), as on the test character: the giver offers it. 3481 is not offered by communicator.
    init(&units, &[], &[(3480, 5), (3481, 5)], vec![]);
    assert_eq!(read(&rt), pair("11061 Commander Durek Icon_QuestNewEpisode", "none"));
    // Achieved: 3481 (flag 0x8) can be turned in by communicator, to its receiver.
    init(&units, &[], &[], vec![active(3480, 1, 0), active(3481, 2, 0)]);
    let done = "11063 Deadeye Brightland Icon_QuestComplete";
    assert_eq!(read(&rt).1, done);
    // A player whose faction the creatures' is hostile to has none.
    units.update(1, |u| {
        u.faction = 218;
        u.initial_faction = 218;
    });
    assert_eq!(read(&rt).1, "none");
}

#[test]
fn an_items_name_drops_its_plural_note() {
    let (rt, _) = reporting_for_duty();
    rt.lua().globals().set("Hands", openstar_lua::LuaItem::Data(500)).unwrap();
    assert_eq!(eval(&rt, "return Hands:GetName()"), ["String(\"Outrider's Hand Warmers\")"]);
}

/// A quest's rows for the objective and map natives: a runtime with its handle as `Q` (quest 200) and `T` (201).
fn quest_200(row: QuestRow, objectives: &[QuestObjectiveRow]) -> QuestData {
    let mut d = data();
    let ids: Vec<u32> = (0..objectives.len() as u32).map(|i| 920 + i).collect();
    d.objectives.extend(ids.iter().copied().zip(objectives.iter().copied()));
    d.quests.insert(200, QuestRow { objectives: quest(&ids, 0).objectives, ..row });
    d
}

fn handles(rt: &LuaRuntime) {
    rt.lua().globals().set("Q", openstar_lua::LuaQuest(200)).unwrap();
    rt.lua().globals().set("T", openstar_lua::LuaQuest(201)).unwrap();
}

/// `Q:GetVisibleObjectiveData()` as `index completed/needed`, with `r` for a required objective and `!` for the
/// turn-in.
fn visible(rt: &LuaRuntime) -> String {
    let code = "local out = {} for i, o in ipairs(Q:GetVisibleObjectiveData()) do \
                assert(type(o.strDescription) == 'string') \
                out[i] = o.nIndex .. ' ' .. o.nCompleted .. '/' .. o.nNeeded .. (o.bIsRequired and 'r' or '') .. \
                (o.bIsReward and '!' or '') end return table.concat(out, ', ')";
    rt.lua().load(code).eval().unwrap()
}

fn counted(state: u8, flags: u32, counts: &[u32]) -> QuestInitActive {
    QuestInitActive { objective_counts: counts.to_vec(), ..active(200, state, flags) }
}

#[test]
fn a_quest_is_timed_by_its_time_limit() {
    let mut d = quest_200(QuestRow { max_time: 60_000, ..QuestRow::default() }, &[]);
    d.quests.insert(201, QuestRow::default());
    let (rt, _units) = runtime_with(d);
    handles(&rt);
    assert_eq!(
        eval(&rt, "return Q:IsQuestTimed(), T:IsQuestTimed(), Q.IsQuestTimed(1)"),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn a_quests_colored_difficulty_is_its_level_differential_row() {
    use openstar_lua::quest_log::LevelDifferentialRow;
    use openstar_lua::UnitState;

    let mut d = quest_200(QuestRow { con_level: 7, ..QuestRow::default() }, &[]);
    d.level_differentials = vec![
        LevelDifferentialRow { id: 4, value: -1, quest_xp: 0.5 },
        LevelDifferentialRow { id: 5, value: 0, quest_xp: 1.0 },
        LevelDifferentialRow { id: 6, value: 2, quest_xp: 1.25 },
    ];
    let (rt, units) = runtime_with(d);
    handles(&rt);
    let get = "return Q:GetColoredDifficulty(), Q.GetColoredDifficulty(1)";
    assert_eq!(eval(&rt, get), ["Nil", "Nil"]);
    units.insert(1, UnitState { level: 7, ..UnitState::default() });
    units.set_player(Some(1));
    assert_eq!(eval(&rt, get), ["Integer(5)", "Nil"]);
    units.update(1, |u| u.level = 1);
    assert_eq!(eval(&rt, get), ["Integer(6)", "Nil"]);
    // The scaled level counts before the level.
    units.update(1, |u| u.scaled_level = 8);
    assert_eq!(eval(&rt, get), ["Integer(4)", "Nil"]);
}

#[test]
fn visible_objectives_are_counted_by_their_type() {
    let o = |kind, flags, count| QuestObjectiveRow { kind, flags, count, ..Default::default() };
    // A single talk, a kill counted in thousandths, the same shown as a count (0x400), a kill with its own count
    // (0x200), an optional checklist of three shown as a count, and a collect of four.
    let objs = [o(3, 0, 1), o(2, 0, 8), o(2, 0x400, 8), o(2, 0x200, 8), o(10, 0x420, 3), o(4, 0, 4)];
    let (rt, units) = runtime_with(quest_200(QuestRow::default(), &objs));
    handles(&rt);
    // Not active: nothing done.
    assert_eq!(visible(&rt), "0 0/1r, 1 0/100r, 2 0/100r, 3 0/100r, 4 0/3, 5 0/100r, 6 0/0!");
    init(&units, &[], &[], vec![counted(1, 0, &[1, 375, 375, 2, 0b101, 3])]);
    assert_eq!(visible(&rt), "0 1/1r, 1 37/100r, 2 37/100r, 3 25/100r, 4 2/3, 5 75/100r, 6 0/0!");
    // Completed: listed, with no counts left.
    init(&units, &[(200, false)], &[], vec![]);
    assert_eq!(visible(&rt), "0 0/1r, 1 0/100r, 2 0/100r, 3 0/100r, 4 0/3, 5 0/100r, 6 0/0!");
    assert_eq!(eval(&rt, "return Q.GetVisibleObjectiveData(1)"), ["Integer(0)"]);
}

#[test]
fn objectives_show_in_turn_and_the_turn_in_after_them() {
    let o = |flags| QuestObjectiveRow { kind: 3, flags, count: 1, ..Default::default() };
    // The second waits for the first (0x3), the third is hidden (0x8).
    let objs = [o(0), o(3), o(8)];
    let (rt, units) = runtime_with(quest_200(QuestRow::default(), &objs));
    handles(&rt);
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    assert_eq!(visible(&rt), "0 0/1r");
    init(&units, &[], &[], vec![counted(1, 0x4, &[1])]);
    assert_eq!(visible(&rt), "0 1/1r, 1 0/1r, 3 0/0!");
    // Quest2.flags 0x2 lists no turn-in; a quest without objectives has only that.
    let (rt, units) = runtime_with(quest_200(QuestRow { flags: 0x2, ..QuestRow::default() }, &objs));
    handles(&rt);
    init(&units, &[], &[], vec![counted(1, 0x4, &[1])]);
    assert_eq!(visible(&rt), "0 1/1r, 1 0/1r");
    let (rt, _units) = runtime_with(quest_200(QuestRow::default(), &[]));
    handles(&rt);
    assert_eq!(visible(&rt), "0 0/0!");
}

#[test]
fn an_objective_without_a_text_is_described_by_its_type() {
    use openstar_lua::quest::{OBJECTIVE_TEXTS, TALK_TO_TEXT};
    use openstar_lua::UnitState;
    use std::collections::HashMap;

    let o = |kind, data, count| QuestObjectiveRow { kind, data, count, ..Default::default() };
    let objs = [o(2, 11063, 1), o(3, 11061, 1), o(12, 11061, 1), o(8, 30, 5), o(38, 1, 1)];
    let mut d = quest_200(QuestRow::default(), &objs);
    d.objective_texts.insert(921, "Ask $(creature=11061), $(target.name)".into());
    d.target_group_names.insert(30, "Yeti".into());
    d.texts.insert(200, QuestText { completion_override: "Return to $(creature=11063)".into(), ..QuestText::default() });
    let [kill, collect, use_, visit] = OBJECTIVE_TEXTS;
    let texts = [
        (kill, "Kill $^$1# "),
        (collect, "Collect $^$1# "),
        (use_, "Use $^$1n"),
        (visit, "Visit $^$1n"),
        (TALK_TO_TEXT, "Talk to $^$1n"),
    ];
    let names = HashMap::from([(11061, "Commander Durek".to_owned()), (11063, "Deadeye Brightland".to_owned())]);
    let units = Units::new(Formulas::from_rows([]))
        .with_quest_data(d)
        .with_creature_names(names)
        .with_ui_texts(texts.into_iter().map(|(id, t)| (id, t.to_owned())).collect());
    let units = Rc::new(units);
    units.insert(1, UnitState { name: "Tess".into(), ..UnitState::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    handles(&rt);
    let texts: Vec<String> = rt
        .lua()
        .load("local t = {} for i, o in ipairs(Q:GetVisibleObjectiveData()) do t[i] = o.strDescription end return t")
        .eval()
        .unwrap();
    // `#` is the plural for the objective's count; type 38 has no text of its own.
    let expected = [
        "Kill Deadeye Brightland ",
        "Ask Commander Durek, Tess",
        "Use Commander Durek",
        "Kill Yetis ",
        "",
        "Return to Deadeye Brightland",
    ];
    assert_eq!(texts, expected);
}

/// Locations 501..=506 in world 7 (zone 22) one hex apart, 507 in world 8; `Regions()` gives each region's column.
fn mapped(d: QuestData) -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    use openstar_lua::{GameInfo, GameLib};
    let mut paths = PathData::default();
    for id in 501..=507 {
        // The centre of hex (683 + 2n, 591): column 48 m apart, half-rows of 27.7 m.
        let (x, z) = ((683 + 2 * (id - 501)) as f32 * 48.0 - 32768.0, 1183.0f32 * 32.0 * 0.866_025_4 - 32768.0);
        let world = if id == 507 { 8 } else { 7 };
        paths.world_locations.insert(id, WorldLocation { radius: 1.0, position: [x, 5.0, z], world, zone: 22, phases: 1, ..Default::default() });
    }
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(d).with_path_data(paths));
    units.set_player_zone(22);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(info)).unwrap();
    handles(&rt);
    rt.eval(
        "t",
        "function Regions() local t = {} for i, r in ipairs(Q:GetMapRegions()) do \
         assert(#r.tRegions == 1 and r.tRegions[1].y == 591 and Vector3.Is(r.tIndicator) and r.tIndicator.y == 5) \
         assert(r.nWorldZoneId == 22 and r.nWorldId == 7) \
         t[i] = 501 + (r.tRegions[1].x - 683) / 2 end return table.concat(t, ' ') end",
    )
    .unwrap();
    (rt, units)
}

fn regions(rt: &LuaRuntime) -> String {
    rt.lua().load("return Regions()").eval().unwrap()
}

#[test]
fn a_quests_map_regions_are_its_open_objectives_locations() {
    let o = |flags, locations| QuestObjectiveRow { kind: 3, flags, count: 1, locations, ..Default::default() };
    // 507 is in another world. The second objective waits for the first; the third is hidden but still marked.
    let objs = [o(0, [501, 507, 0, 502]), o(3, [503, 0, 0, 0]), o(8, [504, 0, 0, 0])];
    let row = QuestRow { receiver_location: 505, ..QuestRow::default() };
    let (rt, units) = mapped(quest_200(row, &objs));
    // Not active: none.
    assert_eq!(regions(&rt), "");
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    assert_eq!(regions(&rt), "501 502 504");
    init(&units, &[], &[], vec![counted(1, 0x4, &[1])]);
    assert_eq!(regions(&rt), "503 504");
    assert_eq!(eval(&rt, "return type(Q.GetMapRegions(1)), #Q.GetMapRegions(1)"), ["String(\"table\")", "Integer(0)"]);
}

/// `MiniMapWindow:AddQuestIndicator` (`FUN_1406c1640`).
#[test]
fn a_quests_indicators_stand_on_the_minimap_where_its_open_objectives_are() {
    use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
    use std::cell::RefCell;

    struct Files;
    impl UiFiles for Files {
        fn read(&self, _path: &str) -> Option<Vec<u8>> {
            let form = r#"<Forms><Form Class="MiniMapWindow" Name="Map" RAnchorOffset="400" BAnchorOffset="400"/></Forms>"#;
            Some(form.as_bytes().to_vec())
        }
        fn list(&self, _dir: &str) -> Vec<String> {
            Vec::new()
        }
    }

    let o = |flags, locations| QuestObjectiveRow { kind: 3, flags, count: 1, locations, ..Default::default() };
    let mut d = quest_200(QuestRow::default(), &[o(0, [501, 507, 0, 502]), o(3, [503, 0, 0, 0])]);
    d.objective_texts.insert(920, "Look around".into());
    let (mut rt, units) = mapped(d);
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    units.set_player(Some(1));
    units.set_player_position([683.0 * 48.0 - 32768.0, 5.0, 1183.0f32 * 32.0 * 0.866_025_4 - 32768.0]);
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
    rt.exec("Test", "t.lua", b"M = Apollo.LoadForm(XmlDoc.CreateFromFile('a.xml'), 'Map', nil, {})").unwrap();
    rt.eval("t", "M:AddQuestIndicator(Q, '3', { strIcon = 'Icon' }, { bAboveOverlay = true })").unwrap();
    let marks = || {
        rt.update(0.01);
        let tree = tree.borrow();
        let map = tree.get(tree.shown_mini_maps()[0]).unwrap().mini_map.as_ref().unwrap();
        let marks = &map.view.as_ref().unwrap().marks_above;
        marks.iter().map(|m| (m.at.0.round(), m.at.1.round(), m.text.clone())).collect::<Vec<_>>()
    };
    // The first objective's two places in this world, 96 m apart.
    assert_eq!(marks(), [(200.0, 200.0, "3".to_owned()), (296.0, 200.0, "3".to_owned())]);
    rt.eval("t", "M:RemoveObjectsByUserData(3, Q)").unwrap();
    assert!(marks().is_empty());
}

#[test]
fn an_achieved_quests_map_regions_are_where_it_is_turned_in() {
    let objs = [QuestObjectiveRow { kind: 3, count: 1, locations: [501, 0, 0, 0], ..Default::default() }];
    // The second alternative's prerequisite has no row, so it is not met.
    let row = QuestRow { receiver_location: 505, alt_receivers: [(506, 0), (504, 99), (0, 0)], ..QuestRow::default() };
    let (rt, units) = mapped(quest_200(row, &objs));
    init(&units, &[], &[], vec![counted(2, 0x4, &[1])]);
    assert_eq!(regions(&rt), "505 506");
    // Quest2.flags 0x2: the turn-in does not show.
    let (rt, units) = mapped(quest_200(QuestRow { flags: 0x2, ..row }, &objs));
    init(&units, &[], &[], vec![counted(2, 0x4, &[1])]);
    assert_eq!(regions(&rt), "");
}

/// A runtime with the player at the origin of world 51, the quest as `Q`, and `WorldLocation2` rows at 100, 200, 300 and
/// 400 m to the east (501..504), the last in world 22, for quests that lead somewhere.
fn leading(d: QuestData, directions: QuestDirectionTables) -> (LuaRuntime, Rc<Units>) {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    let at = |n: u32, world| WorldLocation { position: [n as f32 * 100.0, 0.0, 0.0], world, phases: 1, ..Default::default() };
    let world_locations = (1..=4).map(|n| (500 + n, at(n, if n == 4 { 22 } else { 51 }))).collect();
    let mut rt = LuaRuntime::new().unwrap();
    let units = Units::new(Formulas::from_rows([]))
        .with_quest_data(d)
        .with_path_data(PathData { world_locations, ..Default::default() })
        .with_quest_directions(directions)
        .with_world_zones([(7, Default::default())].into());
    units.set_current_world(51);
    units.set_player_zone(7);
    units.insert(1, openstar_lua::UnitState::default());
    units.set_player(Some(1));
    let units = Rc::new(units);
    rt.attach_units(Rc::clone(&units));
    rt.register(openstar_lua::QuestLogLib).unwrap();
    handles(&rt);
    (rt, units)
}

fn distance(rt: &LuaRuntime) -> f32 {
    rt.lua().load("return Q:GetDistance()").eval().unwrap()
}

/// Directions with one entry each: direction `id` leads to `location` from anywhere.
fn leads(to: &[(u32, u32)]) -> QuestDirectionTables {
    let mut t = QuestDirectionTables::default();
    for &(id, location) in to {
        t.entries.insert(id, QuestDirectionEntryRow { location, ..Default::default() });
        t.directions.insert(id, QuestDirectionRow { entries: vec![id], ..Default::default() });
    }
    t
}

#[test]
fn a_quest_is_as_far_as_its_first_open_objective() {
    let o = |flags, locations, direction| QuestObjectiveRow { kind: 3, flags, count: 1, locations, direction, ..Default::default() };
    let objs = [o(0, [503, 502, 504, 0], 0), o(3, [501, 0, 0, 0], 60)];
    let (rt, units) = leading(quest_200(QuestRow::default(), &objs), leads(&[(60, 503)]));
    // Not in the log: as far as can be.
    assert_eq!(distance(&rt), f32::MAX);
    // The nearest of its indicators in this world.
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    assert_eq!(distance(&rt), 200.0);
    // 0x012C moves it, not to another world.
    let moved = |objective_index, world_location_id| {
        let m = QuestObjectiveLocationUpdate { quest_id: 200, objective_index, world_location_id };
        units.apply(&AnyMessage::QuestObjectiveLocationUpdate(m));
    };
    moved(0, 504);
    assert_eq!(distance(&rt), 200.0);
    moved(0, 501);
    assert_eq!(distance(&rt), 100.0);
    // The next objective's direction leads elsewhere than its indicator.
    init(&units, &[], &[], vec![counted(1, 0x6, &[1])]);
    assert_eq!(distance(&rt), 300.0);
    // The episodes measure the same way.
    let nearest = "require 'QuestLib' return #QuestLib.GetTrackedEpisodes(true)";
    assert_eq!(eval(&rt, nearest), ["Integer(1)"]);
    assert_eq!(rt.lua().load("return Q.GetDistance(1)").eval::<f32>().unwrap(), f32::MAX);
}

#[test]
fn an_achieved_quest_is_as_far_as_where_it_is_turned_in() {
    let row = QuestRow { receiver_location: 503, alt_receivers: [(502, 0), (501, 99), (0, 0)], ..QuestRow::default() };
    let achieved = |row, directions| {
        let (rt, units) = leading(quest_200(row, &[]), directions);
        init(&units, &[], &[], vec![active(200, 2, 0)]);
        distance(&rt)
    };
    // The nearest receiver whose prerequisite is met.
    assert_eq!(achieved(row, leads(&[])), 200.0);
    // The completion's direction leads there first, and an alternative receiver's before that.
    let row = QuestRow { completion_direction: 61, ..row };
    assert_eq!(achieved(row, leads(&[(61, 503)])), 300.0);
    let row = QuestRow { alt_directions: [62, 0, 0], ..row };
    assert_eq!(achieved(row, leads(&[(61, 503), (62, 501)])), 100.0);
    // One in another world has no distance.
    assert_eq!(achieved(row, leads(&[(62, 504)])), f32::MAX);
}

#[test]
fn the_timers_count_down_from_when_the_quest_and_its_objectives_open() {
    let o = |flags, max_time| QuestObjectiveRow { kind: 3, flags, count: 1, max_time, ..Default::default() };
    let objs = [o(0, 30_000), o(3, 20_000), o(0, 0)];
    let (rt, units) = runtime_with(quest_200(QuestRow { max_time: 60_000, ..QuestRow::default() }, &objs));
    handles(&rt);
    let left = || -> String {
        let code = "return table.concat({ Q:GetQuestTimeRemaining(), Q:GetObjectiveTimeRemaining(0), \
                    Q:GetObjectiveTimeRemaining(1), Q:GetObjectiveTimeRemaining(2) }, ' ')";
        rt.lua().load(code).eval().unwrap()
    };
    let timed = "return Q:IsObjectiveTimed(0), Q:IsObjectiveTimed(2), Q:IsObjectiveTimed(3), Q:IsObjectiveTimed(-1)";
    assert_eq!(eval(&rt, timed), ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]);
    units.set_clock(100_000);
    assert_eq!(left(), "0 0 0 0");
    units.apply(&AnyMessage::QuestState(QuestState { quest_id: 200, state: 1, ..Default::default() }));
    units.set_clock(105_000);
    assert_eq!(left(), "55000 25000 0 0");
    // Completing the first opens the second, whose time starts then; telling it again does not start it over.
    let progress = QuestObjectiveProgress { quest_id: 200, objective_index: 0, count: 1, ..Default::default() };
    units.apply(&AnyMessage::QuestObjectiveProgress(progress.clone()));
    units.set_clock(110_000);
    units.apply(&AnyMessage::QuestObjectiveProgress(progress));
    assert_eq!(left(), "50000 20000 15000 0");
    // Nothing is left after the end.
    units.set_clock(161_000);
    assert_eq!(left(), "0 0 0 0");
    // A login takes them up where the server says they are.
    let mut a = counted(1, 0x4, &[1]);
    a.time_remaining_ms = 9_000;
    a.objective_time_remaining_ms = vec![0, 4_000];
    init(&units, &[], &[], vec![a]);
    units.set_clock(162_000);
    assert_eq!(left(), "8000 0 3000 0");
    assert_eq!(eval(&rt, "return Q.GetQuestTimeRemaining(1), Q.GetObjectiveTimeRemaining(1, 0)"), ["Nil", "Integer(0)"]);
}

#[test]
fn an_objective_has_a_short_text_of_its_own() {
    let o = |kind| QuestObjectiveRow { kind, count: 4, data: 10, ..Default::default() };
    let mut d = quest_200(QuestRow::default(), &[o(2), o(2), o(5)]);
    d.texts.insert(200, QuestText { title: "Wolves".into(), ..Default::default() });
    d.objective_texts.extend([(920, "Kill all the wolves".into()), (921, "Kill more".into()), (922, "Do it".into())]);
    d.objective_short_texts.insert(920, "$1n$n(quest): $c(objective) of $n(objective0)".into());
    let kill = openstar_lua::quest::OBJECTIVE_TEXTS[0];
    let mut rt = LuaRuntime::new().unwrap();
    let units = Units::new(Formulas::from_rows([]))
        .with_quest_data(d)
        .with_creature_names([(10, "Wolf".to_owned())].into())
        .with_ui_texts([(kill, "Kill $^$1# ".to_owned())].into());
    rt.attach_units(Rc::new(units));
    handles(&rt);
    let short = |i: i32| -> String { rt.lua().load(format!("return Q:GetObjectiveShortDescription({i})")).eval().unwrap() };
    // The quest and its objectives are arguments of the text.
    assert_eq!(short(0), "Wolves: 100 of Kill all the wolves");
    // Without one it is the type's text, not the full one; nothing for a type without a text or out of range.
    assert_eq!(short(1), "Kill Wolfs ");
    assert_eq!([short(2), short(3), short(-1)], [""; 3]);
}

/// The quest of [`leading`] in the log as Accepted, with these objectives.
fn led(objs: &[QuestObjectiveRow], to: &[(u32, u32)]) -> (LuaRuntime, Rc<Units>) {
    let (rt, units) = leading(quest_200(QuestRow::default(), objs), leads(to));
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    units.drain_ui_events();
    (rt, units)
}

#[test]
fn a_hint_arrow_points_where_the_quest_or_its_objective_leads() {
    use openstar_lua::quest_log::QuestArrow;
    use openstar_lua::world_state::NavArrow;
    let o = |flags, location| QuestObjectiveRow { kind: 3, flags, count: 1, locations: [location, 0, 0, 0], ..Default::default() };
    let (rt, units) = led(&[o(0, 502), o(0, 503), o(2, 501)], &[]);
    let arrow = |units: &Units| units.quest_log().hint_arrow.map(|a| (a.objective, a.location));
    rt.eval("t", "Q:ShowHintArrow()").unwrap();
    assert_eq!(arrow(&units), Some((Some(0), 502)), "the first objective with a way");
    rt.eval("t", "Q:ShowHintArrow(1)").unwrap();
    let asked = QuestArrow { quest: 200, objective: Some(1), location: 503, model: NavArrow::Explorer };
    assert_eq!(units.quest_log().hint_arrow, Some(asked));
    // An objective that is not open yet has none, and the old arrow is gone.
    assert_eq!(eval(&rt, "return Q:CanCompleteObjective(1), Q:CanCompleteObjective(2), Q:CanCompleteObjective(3), \
        Q:CanCompleteObjective(-1), Q.CanCompleteObjective(5, 0)"),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]);
    rt.eval("t", "Q:ShowHintArrow(2)").unwrap();
    assert_eq!(arrow(&units), None);
    // At the place itself the arrow is the destination's.
    units.set_player_position([200.0, 0.0, 0.0]);
    rt.eval("t", "Q:ShowHintArrow(0)").unwrap();
    assert_eq!(units.quest_log().hint_arrow.map(|a| a.model), Some(NavArrow::Destination));
}

#[test]
fn a_work_order_is_located_instead_of_pointed_at() {
    let order = QuestObjectiveRow { kind: 38, data: 777, count: 1, locations: [501, 0, 0, 0], ..Default::default() };
    let (rt, units) = led(&[order], &[]);
    rt.eval("t", "Obj = {} function Obj:On(n) Got = n end Apollo.RegisterEventHandler('WorkOrderLocate', 'On', Obj)").unwrap();
    assert_eq!(eval(&rt, "Q:ShowHintArrow(0) return Got"), ["Integer(777)"]);
    assert_eq!(units.quest_log().hint_arrow, None);
}

#[test]
fn a_quests_flags_shares_and_link() {
    use openstar_lua::openstar_wire::{QuestIgnore, QuestShare, QuestShareResponse};
    use openstar_lua::ClientRequest;
    let (rt, units) = leading(quest_200(QuestRow { flags: 0x20_0008, ..Default::default() }, &[]), leads(&[]));
    assert_eq!(
        eval(&rt, "return Q:IsCommunicatorReceived(), Q:IsCommunicatorReceivedFromRec(), Q:IgnoreProximityFilter(), \
            Q.IsCommunicatorReceived(5), Q:GetChatLinkString(), Q.GetChatLinkString(5)"),
        ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)", "String(\"<Qc8>\")", "Nil"]
    );
    rt.eval("t", "Q:Share() Q:AcceptShare() Q:RejectShare() Q.Share(5) Q:ToggleIgnored()").unwrap();
    init(&units, &[], &[(200, 7)], Vec::new());
    rt.eval("t", "Q:ToggleIgnored()").unwrap();
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::QuestShare(QuestShare { quest_id: 200 }),
            ClientRequest::QuestShareResponse(QuestShareResponse { quest_id: 0, accept: true }),
            ClientRequest::QuestShareResponse(QuestShareResponse { quest_id: 0, accept: false }),
            ClientRequest::QuestIgnore(QuestIgnore { quest_id: 200, ignore: true }),
            ClientRequest::QuestIgnore(QuestIgnore { quest_id: 200, ignore: false }),
        ]
    );
}

#[test]
fn interact_with_nothing_near_shows_the_kept_objects_arrow() {
    let o = |location| QuestObjectiveRow { kind: 3, count: 1, locations: [location, 0, 0, 0], ..Default::default() };
    let (_rt, units) = led(&[o(502), o(503)], &[]);
    let arrow = |units: &Units| units.quest_log().hint_arrow.map(|a| (a.objective, a.location));
    units.interact(true);
    assert_eq!(arrow(&units), None);
    units.set_hint_arrow(1, 200, 1);
    units.interact(true);
    assert_eq!(arrow(&units), Some((Some(1), 503)));
    units.set_hint_arrow(1, 200, -1);
    units.interact(false);
    assert_eq!(arrow(&units), Some((Some(0), 502)));
}

#[test]
fn a_hint_arrow_follows_its_quest() {
    use openstar_lua::openstar_wire::QuestObjectiveProgress;
    use openstar_lua::world_state::NavArrow;
    let o = |location| QuestObjectiveRow { kind: 3, count: 1, locations: [location, 0, 0, 0], ..Default::default() };
    let (rt, units) = led(&[o(502), o(503)], &[]);
    let views = |units: &Units| units.hint_arrow_views().iter().map(|v| (v.key, v.model)).collect::<Vec<_>>();
    let distances = |units: &Units| {
        let events = units.drain_ui_events().into_iter().filter(|e| e.name == "HintArrowDistanceUpdate");
        events.map(|e| format!("{:?}", e.args[0])).collect::<Vec<_>>()
    };
    rt.eval("t", "Q:ShowHintArrow(0)").unwrap();
    units.drain_ui_events();
    assert_eq!(views(&units), [(1, NavArrow::Explorer)]);
    assert_eq!(distances(&units).len(), 1, "each frame tells how far it is");
    // Asked for again it is another arrow, and the old one's end is told.
    rt.eval("t", "Q:ShowHintArrow(0)").unwrap();
    assert_eq!(views(&units), [(2, NavArrow::Explorer)]);
    assert_eq!(distances(&units)[0], "Float(-1.0)");
    // At the place the destination's takes over, and stays although the player leaves.
    units.set_player_position([200.0, 0.0, 0.0]);
    assert_eq!(views(&units), [(3, NavArrow::Destination)]);
    units.set_player_position([0.0; 3]);
    assert_eq!(views(&units), [(3, NavArrow::Destination)]);
    units.hint_arrow_ended(3);
    assert_eq!(views(&units), []);
    // An objective that is done takes its arrow with it.
    rt.eval("t", "Q:ShowHintArrow(0)").unwrap();
    assert_eq!(views(&units).len(), 1);
    let done = QuestObjectiveProgress { quest_id: 200, objective_index: 0, count: 1 };
    units.apply(&openstar_lua::openstar_wire::AnyMessage::QuestObjectiveProgress(done));
    assert_eq!(views(&units), []);
}

#[test]
fn progress_is_announced_with_the_objectives_text() {
    use openstar_lua::openstar_wire::{AnyMessage, QuestObjectiveProgress};
    let o = |kind, count, flags| QuestObjectiveRow { kind, count, flags, ..Default::default() };
    let mut quest = quest_200(QuestRow::default(), &[o(3, 5, 0x400), o(3, 4, 0), o(3, 1, 0x8), o(99, 2, 0x400)]);
    let ids = quest.quests[&200].objectives;
    for (id, text) in ids.iter().zip(["Kill beasts", "Burn it down", "Quiet"]) {
        quest.objective_short_texts.insert(*id, text.into());
    }
    let dialog = openstar_lua::dialog::DialogData {
        text: Some(std::sync::Arc::new(|id| (id == 0x1d8).then(|| "Completed".to_string()))),
        ..Default::default()
    };
    let units = Units::new(openstar_lua::openstar_rules::Formulas::from_rows([])).with_quest_data(quest).with_dialog_data(dialog);
    units.insert(1, openstar_lua::UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    init(&units, &[], &[], vec![counted(1, 0, &[])]);
    rt.fire_unit_events();
    rt.eval("t", "Got = {} Obj = { On = function(_, u, s, q) Got[#Got + 1] = s .. '/' .. q:GetId() end } \
        Apollo.RegisterEventHandler('QuestFloater', 'On', Obj)").unwrap();
    let progress = |i, n| units.apply(&AnyMessage::QuestObjectiveProgress(QuestObjectiveProgress { quest_id: 200, objective_index: i, count: n }));
    for (i, n) in [(0, 1), (0, 5), (1, 1), (2, 1), (3, 1)] {
        progress(i, n);
    }
    rt.fire_unit_events();
    // A count, "Completed", a percentage; nothing for a silent objective or one without a text.
    let got = rt.eval("t", "return table.concat(Got, ' | ')").unwrap();
    assert_eq!(format!("{got:?}"), r#"MultiValue([String("Kill beasts (1/5)/200 | Kill beasts (Completed)/200 | Burn it down (25%)/200")])"#);
}
