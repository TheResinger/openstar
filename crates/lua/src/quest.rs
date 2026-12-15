//! `Quest` (preloaded, `FUN_1406625d0`): the library beside the `Game.Quest` class, with `Quest.is`,
//! `Quest.GetActiveQuest`, `Quest.GetCallbackList` and the quest constants the addons index (`Quest.QuestState_Accepted`,
//! `Quest.QuestRepeatPeriod.Daily`, ...).
//!
//! The quest log is kept (`quest_log`), but neither the active quest nor the communicator's callback map is. These
//! natives behave as the client does with none: `GetActiveQuest` returns nil and `GetCallbackList` an empty table.
//! [`LuaQuest`] is the class's handle, with the getters the quest log window reads.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::module::ApiModule;
use crate::quest_log::QuestRow;
use crate::unit::units;

/// `Quest2.flags` 0x800000: hidden from the quest log (`Quest:ShouldHideFromQuestLog`).
const QUEST_HIDE_FROM_LOG: u32 = 0x80_0000;
/// `Quest2.type` 3: PvP (`Quest:GetTitle`, `Quest:IsPvPQuest`).
const QUEST_TYPE_PVP: u32 = 3;
/// `Quest2.type` 6: a breadcrumb (`Quest:IsBreadcrumb`).
const QUEST_TYPE_BREADCRUMB: u32 = 6;

fn text(lua: &Lua, quest: u32, pick: impl Fn(&crate::quest_log::QuestText) -> String) -> String {
    units(lua).and_then(|u| u.quest_data.texts.get(&quest).map(pick)).unwrap_or_default()
}

fn inactive(lua: &Lua, quest: u32) -> Option<u32> {
    units(lua).and_then(|u| u.quest_inactive_state(quest))
}

fn row(lua: &Lua, quest: u32) -> Option<QuestRow> {
    units(lua).and_then(|u| u.quest_data.quests.get(&quest).copied())
}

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
        // FUN_140663320: the state (`FUN_1405fbc40`).
        m.add_method("GetState", |lua, q, ()| Ok(units(lua).map_or(0, |u| u.quest_state(q.0))));
        // FUN_140664200: whether it has a state.
        m.add_method("IsKnown", |lua, q, ()| Ok(units(lua).is_some_and(|u| u.quest_state(q.0) != 0)));
        // FUN_1406650d0: whether the state is Accepted, Achieved or Botched (1, 2, 4).
        m.add_method("IsInLog", |lua, q, ()| {
            Ok(units(lua).is_some_and(|u| matches!(u.quest_state(q.0), 1 | 2 | 4)))
        });
        // FUN_140664290 -> FUN_14054f410: whether the inactive map holds it as Ignored (7).
        m.add_method("IsIgnored", |lua, q, ()| Ok(inactive(lua, q.0) == Some(7)));
        // FUN_140664300 -> FUN_14054f3a0: whether the inactive map holds it as anything but Ignored.
        m.add_method("IsMentioned", |lua, q, ()| Ok(inactive(lua, q.0).is_some_and(|s| s != 7)));
        // FUN_140664560 -> FUN_140552fd0: whether the inactive map holds it.
        m.add_method("IsInactive", |lua, q, ()| Ok(inactive(lua, q.0).is_some()));
        // FUN_140665060 -> FUN_140552930: in the log (1, 2, 4), unless not Botched and `Quest2.flags` has 0x4000,
        // or Achieved with 0x8000.
        m.add_method("CanAbandon", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            let state = u.quest_state(q.0);
            let flags = u.quest_data.quests.get(&q.0).map_or(0, |r| r.flags);
            if state != 4 && (flags & 0x4000 != 0 || (state == 2 && flags & 0x8000 != 0)) {
                return Ok(false);
            }
            Ok(matches!(state, 1 | 2 | 4))
        });
        // FUN_140664370 -> FUN_14054f480: whether its active entry is tracked.
        m.add_method("IsTracked", |lua, q, ()| Ok(units(lua).is_some_and(|u| u.quest_tracked(q.0))));
        // FUN_14066a250: `Quest2.flags` bit 0x800000.
        m.add_method("ShouldHideFromQuestLog", |lua, q, ()| {
            Ok(row(lua, q.0).is_some_and(|r| r.flags & QUEST_HIDE_FROM_LOG != 0))
        });
        // FUN_140665b00: `conLevel`.
        m.add_method("GetConLevel", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.con_level)));
        // FUN_140665b70: `preq_level`.
        m.add_method("GetMinLevel", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.min_level)));
        // FUN_1406682f0 / FUN_140668360: `type` and `quest2SubTypeId`.
        m.add_method("GetType", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.kind)));
        m.add_method("GetSubType", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.sub_type)));
        // FUN_140669fe0: `questRepeatPeriodEnum`.
        m.add_method("GetRepeatPeriod", |lua, q, ()| Ok(row(lua, q.0).map_or(0, |r| r.repeat_period)));
        // FUN_140669ea0: `Quest2.flags` bit 0x80000. FUN_14066a200 / FUN_140669f40: `type` 3 / 6.
        m.add_method("IsContract", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.flags & 0x8_0000 != 0)));
        m.add_method("IsPvPQuest", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.kind == QUEST_TYPE_PVP)));
        m.add_method("IsBreadcrumb", |lua, q, ()| Ok(row(lua, q.0).is_some_and(|r| r.kind == QUEST_TYPE_BREADCRUMB)));
        // FUN_140663eb0: the first of the quest's contacts (`quest + 0x78` / `+0x88`, creature IDs) the player's
        // communicator (`player + 0x118`, vtable `+0x30`) holds, as `{idUnit, strName, ...}`. PROVISIONAL: the
        // communicator's contacts are not kept, so no contact matches and the client's answer for that, nil, is given.
        m.add_method("GetContactInfo", |_, _q, ()| Ok(Value::Nil));
        for &(name, addr) in QUEST_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("Quest:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
        // FUN_140663470: "$1n$2n$3n" with text 0xb8529 ("[PvP] ") for a quest of `type` 3, then the title.
        m.add_method("GetTitle", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(String::new()) };
            let data = &u.quest_data;
            let title = data.texts.get(&q.0).map(|t| t.title.as_str()).unwrap_or_default();
            let pvp = data.quests.get(&q.0).is_some_and(|r| r.kind == QUEST_TYPE_PVP);
            Ok(if pvp { format!("{}{title}", data.pvp_prefix) } else { title.to_owned() })
        });
        // FUN_1406636b0 -> FUN_14054f9e0: the `localizedTextIdText` text. PROVISIONAL: the client formats it with
        // the player, target and quest objectives as arguments; the text is given as stored.
        m.add_method("GetSummary", |lua, q, ()| {
            Ok(units(lua).and_then(|u| u.quest_data.texts.get(&q.0).map(|t| t.summary.clone())).unwrap_or_default())
        });
        // FUN_140663840: the `localizedTextIdCompletedSummary` text (PROVISIONAL: unformatted, as `GetSummary`).
        m.add_method("GetCompletedSummary", |lua, q, ()| Ok(text(lua, q.0, |t| t.completed_summary.clone())));
        // FUN_1406639f0 -> FUN_140550680: with an active entry or Completed, the `MoreInfoSay` / `MoreInfoText`
        // pairs in order as `{strSay, strResponse}`, up to the first pair with either text empty; else `{}`.
        m.add_method("GetMoreInfoText", |lua, q, ()| {
            let t = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(t) };
            if !u.quest_active(q.0) && u.quest_state(q.0) != 3 {
                return Ok(t);
            }
            let Some(texts) = u.quest_data.texts.get(&q.0) else { return Ok(t) };
            for (say, response) in texts.more_info.iter().take_while(|(s, r)| !s.is_empty() && !r.is_empty()) {
                let e = lua.create_table()?;
                e.set("strSay", say.as_str())?;
                e.set("strResponse", response.as_str())?;
                t.raw_push(e)?;
            }
            Ok(t)
        });
        // FUN_140663db0 / FUN_140663cb0 -> FUN_140550860: the `localizedTextIdCompletionOverride` /
        // `localizedTextIdCompletedObjectiveShort` text. PROVISIONAL: without one the client formats text 0x4c3 with
        // the quest's first receiver contact (`quest + 0x88`) as the target; the contacts are not kept, so this is
        // empty, the client's answer for a quest with none.
        m.add_method("GetCompletionObjectiveText", |lua, q, ()| Ok(text(lua, q.0, |t| t.completion_override.clone())));
        m.add_method("GetCompletionObjectiveShortText", |lua, q, ()| {
            Ok(text(lua, q.0, |t| t.completed_objective_short.clone()))
        });
        // FUN_140668e70: the first of its episodes, nothing without one.
        m.add_method("GetEpisode", |lua, q, ()| {
            Ok(units(lua).and_then(|u| u.quest_episode(q.0)).map(crate::quest_log::LuaEpisode))
        });
        // FUN_140668ed0: argument 1 as an episode ID (a numeric string converts, else 0).
        m.add_method("IsOptionalForEpisode", |lua, q, episode: Value| {
            let episode = crate::quest_log::number_arg(&episode);
            Ok(units(lua).is_some_and(|u| u.quest_optional_for(q.0, episode)))
        });
        // FUN_140668ff0: `questCategoryId` (1 for 0) looked up in the manager's categories (`FUN_1405a9420`).
        m.add_method("GetCategory", |lua, q, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let category = match u.quest_data.quests.get(&q.0).map_or(0, |r| r.category) {
                0 => 1,
                c => c,
            };
            Ok(u.quest_data.categories.contains_key(&category).then_some(crate::quest_log::LuaQuestCategory(category)))
        });
    }
}

/// The `Game.Quest` methods the client registers (table `0x140c5b8c0`) that are not built here.
const QUEST_NOT_BUILT: &[(&str, u64)] = &[
    ("GetGroup", 0x1406633a0),
    ("GetIntroductionText", 0x140663930),
    ("IsMoreInfoNonSequential", 0x140663c50),
    ("IsActiveQuest", 0x1406644b0),
    ("IsCommunicatorReceived", 0x1406645d0),
    ("IsCommunicatorReceivedFromRec", 0x140664620),
    ("IsAbleToAdvanceInRaid", 0x140664670),
    ("SetTracked", 0x140664c70),
    ("SetActiveQuest", 0x1406646c0),
    ("ToggleActiveQuest", 0x140664ad0),
    ("ToggleTracked", 0x140664d80),
    ("ToggleIgnored", 0x140664ea0),
    ("GetTrackBlinkTime", 0x140664f30),
    ("PulseTrackBlinkTime", 0x140664fb0),
    ("IsSelectedInLog", 0x140665170),
    ("GetObjectiveCount", 0x140665270),
    ("GetVisibleObjectiveData", 0x1406652e0),
    ("GetObjectiveDescription", 0x140668890),
    ("GetObjectiveShortDescription", 0x1406689f0),
    ("GetObjectiveNeeded", 0x1406687a0),
    ("GetObjectiveCompleted", 0x140665900),
    ("ObjectiveIsReward", 0x1406659f0),
    ("ObjectiveIsVisible", 0x140668b50),
    ("CanCompleteObjective", 0x140668c10),
    ("GetSpell", 0x140668cc0),
    ("ShowHintArrow", 0x140668e00),
    ("CalcRewardXP", 0x140665a90),
    ("GetColoredDifficulty", 0x140665be0),
    ("GetQuestItemCount", 0x140668570),
    ("GetQuestItemData", 0x140668600),
    ("GetRewardData", 0x140665c80),
    ("Abandon", 0x140665210),
    ("SetSelectedInLog", 0x1406681b0),
    ("IsPathQuest", 0x140668200),
    ("GetPathQuestType", 0x140668270),
    ("IsQuestTimed", 0x140667ea0),
    ("GetQuestTimeRemaining", 0x140667f00),
    ("IsObjectiveTimed", 0x140667f70),
    ("GetObjectiveTimeRemaining", 0x140668040),
    ("GetObjectiveMaxTime", 0x1406680f0),
    ("AcceptShare", 0x1406683d0),
    ("RejectShare", 0x140668420),
    ("CanShare", 0x140668470),
    ("Share", 0x140668520),
    ("GetTradeskillSchematicsRequired", 0x140669050),
    ("DisplayObjectiveProgressBar", 0x1406691b0),
    ("GetChatLinkString", 0x140669290),
    ("GetMapRegions", 0x140669350),
    ("GetZoneId", 0x140669e30),
    ("IsImbuementQuest", 0x1406643e0),
    ("IsOnlyAdvanceInPvp", 0x140669ef0),
    ("IgnoreProximityFilter", 0x140669f90),
    ("GetDistance", 0x14066a040),
];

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
        crate::catalog::set_library_constants(lua, &t, "Quest")?;
        Ok(t)
    }
}
