//! `Quest` (preloaded, `FUN_1406625d0`): the library beside the `Game.Quest` class, with `Quest.is`,
//! `Quest.GetActiveQuest`, `Quest.GetCallbackList` and the quest constants the addons index (`Quest.QuestState_Accepted`,
//! `Quest.QuestRepeatPeriod.Daily`, ...).
//!
//! The client keeps no quests here yet: there is no quest log (`spec/rules/quests.md`), so no `Game.Quest` is ever
//! handed to Lua. The natives behave as the client does with none: `GetActiveQuest` returns nil and
//! `GetCallbackList` an empty table. [`LuaQuest`] is the class's handle, with `__eq` and `GetId`.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::apollo::set_enum;
use crate::module::ApiModule;

/// The constants `FUN_1406625d0` sets on `Quest` itself, in its order.
const CONSTANTS: &[(&str, i64)] = &[
    ("Quest2RewardType_Item", 1),
    ("Quest2RewardType_Reputation", 2),
    ("Quest2RewardType_Money", 3),
    ("Quest2RewardType_TradeSkillXp", 4),
    ("Quest2RewardType_GrantTradeskill", 5),
    ("Quest2RewardType_AccountItem", 6),
    ("Quest2RewardType_AccountCurrency", 7),
    ("Quest2RewardType_GenericUnlockAccount", 8),
    ("Quest2RewardType_GenericUnlockCharacter", 9),
    ("Quest2RewardType_RotationEssence", 10),
    ("QuestState_Unknown", 0),
    ("QuestState_Accepted", 1),
    ("QuestState_Achieved", 2),
    ("QuestState_Completed", 3),
    ("QuestState_Botched", 4),
    ("QuestState_Mentioned", 5),
    ("QuestState_Abandoned", 6),
    ("QuestState_Ignored", 7),
    ("kQuestInvalidChecklistIndex", -1),
    ("kQuestMaxObjective", 6),
    ("kQuestInvalidObjectiveIdx", -1),
    ("kQuestInvalidQuestId", 0),
    ("kQuestShareAcceptTimeoutMs", 10_000),
];

/// `Quest.QuestRepeatPeriod`: the 5 entries of the array at `0x140c2e630`.
const REPEAT_PERIOD: &[(&str, i64)] = &[("None", 0), ("Daily", 1), ("Weekly", 2), ("Monthly", 3), ("Yearly", 4)];

/// A `Game.Quest`: the client pushes a pointer to the quest's record (`FUN_140663030`); here, its `Quest2` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaQuest(pub u32);

impl UserData for LuaQuest {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x14066a3e0: the same quest.
        m.add_meta_method("__eq", |_, a, b: Value| {
            Ok(b.as_userdata().and_then(|u| u.borrow::<LuaQuest>().ok()).is_some_and(|b| b.0 == a.0))
        });
        // 0x1406632c0.
        m.add_method("GetId", |_, q, ()| Ok(q.0));
    }
}

/// `Quest`.
#[derive(Default)]
pub struct QuestLib;

impl ApiModule for QuestLib {
    fn name(&self) -> &'static str {
        "Quest"
    }

    /// `Quest` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_14066a2a0: true for a userdata whose metatable is the registry's `Game.Quest`, false otherwise.
        t.set(
            "is",
            lua.create_function(|_, v: Value| Ok(v.as_userdata().is_some_and(|u| u.is::<LuaQuest>())))?,
        )?;
        // FUN_140664840: nil without an active quest (`DAT_140c65c38`), else the quest, or nothing when the
        // client has no record for its id. No quest is ever active yet (module docs).
        t.set("GetActiveQuest", lua.create_function(|_, _: MultiValue| Ok(Value::Nil))?)?;
        // FUN_140664880: `GetCallbackList(bShowAll)`, a list of the quests in the communicator's callback map
        // (`*DAT_140c65b80 + 0x48`); without `bShowAll` only those at most 10 levels below the player. The map is
        // empty here, so the list is too.
        t.set("GetCallbackList", lua.create_function(|lua, _: MultiValue| lua.create_table())?)?;
        for &(name, value) in CONSTANTS {
            t.set(name, value)?;
        }
        set_enum(lua, &t, "QuestRepeatPeriod", REPEAT_PERIOD)?;
        Ok(t)
    }
}
