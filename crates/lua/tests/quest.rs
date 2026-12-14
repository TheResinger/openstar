//! The `Quest` library: the constants, `Quest.is` and the natives with no quests known.

use openstar_lua::{LuaQuest, LuaRuntime, LuaUnit, QuestLib};

fn runtime() -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(QuestLib).unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn quest_is_preloaded_with_the_clients_constants() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "assert(Quest == nil) require 'Quest' \
             return Quest.QuestState_Accepted, Quest.QuestState_Botched, Quest.QuestState_Ignored, \
             Quest.Quest2RewardType_RotationEssence, Quest.kQuestMaxObjective, Quest.kQuestInvalidObjectiveIdx, \
             Quest.kQuestShareAcceptTimeoutMs, Quest.QuestRepeatPeriod.Weekly"
        ),
        [
            "Integer(1)",
            "Integer(4)",
            "Integer(7)",
            "Integer(10)",
            "Integer(6)",
            "Integer(-1)",
            "Integer(10000)",
            "Integer(2)"
        ]
    );
}

#[test]
fn quest_is_checks_for_a_quest() {
    let rt = runtime();
    rt.lua().globals().set("q", LuaQuest(5)).unwrap();
    rt.lua().globals().set("q2", LuaQuest(5)).unwrap();
    rt.lua().globals().set("u", LuaUnit(5)).unwrap();
    assert_eq!(
        eval(&rt, "require 'Quest' return Quest.is(q), Quest.is(u), Quest.is({}), q == q2, q:GetId()"),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(true)", "Integer(5)"]
    );
}

#[test]
fn no_quests_are_known() {
    let rt = runtime();
    assert_eq!(
        eval(&rt, "require 'Quest' return Quest.GetActiveQuest(), #Quest.GetCallbackList(true), #Quest.GetCallbackList()"),
        ["Nil", "Integer(0)", "Integer(0)"]
    );
}
