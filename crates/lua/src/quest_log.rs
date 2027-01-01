//! The local player's quest log (`CQuestManager`, `*DAT_140c65b80`), the episodes the client derives from it
//! (`CEpisodeManager`, `DAT_140c665d8`), `QuestLib.GetTrackedEpisodes`, and the `Game.Episode` object
//! (`spec/rules/quests.md` §1.2, §4.1).
//!
//! The quest log has the containers of `spec/rules/quests.md` §1.2: the active quests (`mgr + 0x08`, each with its
//! state, flag word `entry + 0x44` and recently-accepted deadline `entry + 0x48`), the inactive states
//! (`mgr + 0x28`) and the completed set (`mgr + 0x60`). 0x035F QuestInit (`FUN_1405fb350`) and 0x035C QuestState
//! (`FUN_1405fb670`) set states through `FUN_1405fbdc0`.
//!
//! Episodes have no message of their own. At startup `FUN_140723ce0` makes one `CEpisode` per `Episode.tbl` row and
//! hangs every `EpisodeQuest.tbl` row's quest on its episode (`FUN_140787bd0`, kept sorted by `orderIdx`); a quest
//! the log names that no row links goes to episode 1 when its state is first set (`FUN_1407241f0`). Each state
//! change recomputes the quest's episodes (`FUN_140553410` -> `FUN_140724340` -> `FUN_140787d10`): an episode keeps
//! a state per quest category (`Quest2.questCategoryId`, 1 for none), and its own state is the highest category
//! state below 3, or 3 when every category is complete. The manager keeps a list per episode state; an episode
//! whose state changes moves to the end of its new state's list and `EpisodeStateChanged` fires. The active list
//! (state 2, `mgr + 0x38`) is what `GetTrackedEpisodes` walks. 0x025E CharacterInitialize computes every episode
//! first (`FUN_140724100`), so one the character has not touched reads 0, not complete.
//!
//! Quest categories (`QuestCategory.tbl`, the manager's list at `mgr + 0x58` and map at `mgr + 0x68`): at startup
//! each `EpisodeQuest` row whose quest exists adds its episode once to the category of its quest
//! (`Quest2.questCategoryId`, 1 for none; `FUN_14077d790`, `category + 0x10`). The category's known episodes
//! (`category + 0x20`) are those whose state for the category (vtable `+0xc8`) is not 0 and which hold a quest of
//! the category that has a state and is not a contract (vtable `+0xa0`, `FUN_140788910`); `FUN_14077d8b0` keeps that
//! list when an episode's category state changes. `QuestLib.GetKnownCategories` (`FUN_14074a7e0` ->
//! `FUN_1405a94b0`) lists the categories with a known episode as `Game.QuestCategory` objects (`FUN_14069f380`),
//! whose `GetId` (`FUN_14069f410`), `GetTitle` (`FUN_14069f470`, `localizedTextIdTitle`), `GetCategoryType`
//! (`FUN_14069f610`, `questCategoryTypeEnum`) and `GetEpisodes` (`FUN_14069f510`, the known episodes) read it.
//!
//! `QuestLib.GetAllEpisodes(bShowCompleted, bShowUnstarted)` (`FUN_140749e70`) lists the state-2 episodes, then the
//! state-1 ones, then with the first argument the state-3 ones, then with the second the state-0 list's episodes
//! with a quest hub for the player's faction (vtable `+0x80`, `0x140787ce0`: `questHubIdDominion` for 166,
//! `questHubIdExile` for 167, 0 for any other). An episode leaves only its old state's list (`FUN_140724340`), and
//! a new one starts on the state-0 list while its state reads 3, so the state-0 list keeps every episode that has
//! not been through state 0 and an episode can be listed twice. **PROVISIONAL**: the faction (`world + 0x1bf0`,
//! vtable `+0x18`) is taken to be the player's initial faction, as `path_episode` does.
//!
//! `Episode:GetTrackedQuests` (`FUN_14072e210`) and `Episode:GetVisibleQuests` (`FUN_14072dc90`) filter the episode's
//! stated quests (vtable `+0xa0`); `GetTrackedEpisodes(true)` and `GetTrackedQuests(c, true)` sort nearest first by
//! the distances vtable `+0xe0` (`FUN_1407887c0`) measures to where each quest leads ([`Units::quest_location`]).
//!
//! The timers (`spec/rules/quests.md` §6.1): the quest's (`Quest2.maxTimeAllowedMS`) runs from when it became Accepted
//! (`entry + 0x4c`), an objective's (`QuestObjective.maxTimeAllowedMS`) from when it opened (`entry + 0x50`): with the
//! quest, or when 0x0361 completes the one before it. 0x035F restores both from what is left of them. Nothing happens
//! when one runs out: the server says that the quest failed.
//!
//! The PvP quests (`Quest2.type` 3): `QuestLib.GetActivePvPQuestCount` (`FUN_14074a980` -> `FUN_1405fd420`) counts
//! the active quests with a quest object, that type and a state other than Achieved (2), and
//! `QuestLib.AbandonAllPvPQuests` (`FUN_14074a960` -> `FUN_1405fd320`) walks the same quests in ascending ID and sends
//! 0x035A QuestAbandon for each one `Quest:CanAbandon` (`FUN_140552930`) allows, as `Quest:Abandon`
//! (`FUN_140665210`) does for its quest. Nothing changes until the server's 0x035C.
//!
//! The categories come out in the order of the hash set `FUN_1405a94b0` fills ([`hash_set_order`], checked against the
//! real client on 2026-12-29), a category's episodes in the order they became known: one goes to the end, keeps
//! its place while it stays known and is taken off otherwise (`FUN_14077d8b0`).
//!
//! 0x035C fires `QuestStateChanged`; 0x0361 keeps an objective's counter and completion bit, announces it
//! ([`Units::announce_progress`]) and fires `QuestObjectiveUpdated`. Both raise the quests' tutorials
//! ([`crate::tutorial`]) and can show the quest's hint arrow (`FUN_140553890`), each by a console variable without a name
//! (`0x140c4df40`, `0x140c4df80`, `0x140c4dfc0`) that is off, so neither does here. **PROVISIONAL**: the communicator's
//! callback map (`mgr + 0x48`) is not kept. Periodic quest groups
//! (`FUN_14048a0f0`, `FUN_14048a1f0`) are not tracked. The episode lists of the states other than 2 are not kept.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use mlua::{Lua, MetaMethod, MultiValue, UserData, UserDataMethods, Value};
use openstar_wire::{ContextSpellShortcut, QuestIgnore, QuestInit, QuestObjectiveLocationUpdate, QuestObjectiveProgress, QuestState};

use crate::periodic::{PeriodicData, PeriodicPools};
use crate::module::ApiModule;
use crate::tutorial::raised;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};
use crate::world_state::NavArrow;

/// The `Quest2.tbl` columns the log reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestRow {
    /// `flags` (`+0x0c`).
    pub flags: u32,
    /// `objective0..05` (`+0x78..+0x8c`), `QuestObjective.tbl` IDs.
    pub objectives: [u32; 6],
    /// `questCategoryId` (`+0x1a4`).
    pub category: u32,
    /// `questRepeatPeriodEnum` (`+0x1b4`).
    pub repeat_period: u32,
    /// `conLevel` (`+0x10`).
    pub con_level: u32,
    /// `type` (`+0x14`): 3 PvP, 6 breadcrumb.
    pub kind: u32,
    /// `preq_level` (`+0x18`).
    pub min_level: u32,
    /// `quest2SubTypeId` (`+0x134`).
    pub sub_type: u32,
    /// `virtualItemIdPushed00..03` (`+0x160`), `virtualItemPushedCount00..03` (`+0x170`) and
    /// `virtualItemPushedObjectiveFlagsEnum00..03` (`+0x180`).
    pub virtual_items: [(u32, u32, u32); 4],
    /// `reward_cashOverride` (`+0x44`).
    pub cash_override: u32,
    /// `quest2DifficultyId` (`+0x11c`).
    pub difficulty: u32,
    /// `reward_xpOverride` (`+0x40`).
    pub xp_override: u32,
    /// `faction2IdRewardReputation00` / `01`, 0 for none, each with its `rewardReputationOverride`.
    pub reputation: [(u32, u32); 2],
    /// `questShareEnum` (`+0x128`): 0 when the quest cannot be shared.
    pub share: u32,
    /// What the player must be or have done to take it.
    pub gates: QuestGates,
    /// `questContentFinderTypeEnum` (`+0x1b8`): the content finder suggests only quests with 0.
    pub content_finder_type: u32,
    /// `groupSize` (`+0x1bc`).
    pub group_size: u32,
    /// `periodicQuestGroupId` (`+0x1ac`), 0 for none.
    pub periodic_group: u32,
    /// `periodicQuestWeight` (`+0x1b0`): its chance in that group.
    pub periodic_weight: u32,
    /// `maxTimeAllowedMS` (`+0x120`), 0 for a quest without a time limit.
    pub max_time: u32,
    /// `WorldLocation2IdReceiver` (`+0xe8`): where it is turned in, 0 for none.
    pub receiver_location: u32,
    /// `worldLocation2IdAltReceiver00..02` (`+0xec`), each with its `prerequisiteIdAltReceiver00..02` (`+0xf8`).
    pub alt_receivers: [(u32, u32); 3],
    /// `questDirectionIdAltReceiver00..02` (`+0x104`): the way to each of those.
    pub alt_directions: [u32; 3],
    /// `questDirectionIdCompletion` (`+0x190`): the way to its turn-in.
    pub completion_direction: u32,
}

/// The `Quest2.tbl` columns `FUN_140552550`'s checks read ([`Units::quest_accept_check`], `quests.md` §1.3). The
/// default gates nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestGates {
    /// `preq_flags` (`+0x1c`): 0x1 any of the quests is enough, 0x2 the level or the quests are enough, 0x20 only all
    /// of the exclusions together exclude.
    pub flags: u32,
    /// `preq_quest0..02` (`+0x20..+0x28`), 0 for none.
    pub quests: [u32; 3],
    /// `preq_race` (`+0x2c`), 0 for any.
    pub race: u32,
    /// `questPlayerFactionEnum` (`+0x34`): 0 Exile, 1 Dominion, 2 both.
    pub faction: u32,
    /// `preq_class` (`+0xa8`), 0 for any.
    pub class: u32,
    /// `prerequisiteId` (`+0x124`), 0 for none.
    pub prerequisite: u32,
    /// `subMissionPathType` (`+0x12c`): the path it needs, 4 and up for any. `QuestTrackedChanged`'s third argument
    /// is whether it is below 4.
    pub path: u32,
    /// `preq_item` (`+0x30`): an item to wear or carry, 0 for none.
    pub item: u32,
    /// `factionIdPreq0..02`, `factionLevelPreq0..02` and `factionLevelCompPreq0..02` (`+0xb0..+0xd0`).
    pub reputations: [ReputationGate; 3],
    /// `questIdExclusionPreq0..2` (`+0xd4..+0xdc`), 0 for none.
    pub exclusions: [u32; 3],
}

/// A reputation level a quest needs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReputationGate {
    /// 0 for no gate.
    pub faction: u32,
    /// A reputation level, 0..10.
    pub level: u32,
    /// The player's level must be at most `level`, not at least.
    pub at_most: bool,
}

impl Default for QuestGates {
    fn default() -> Self {
        QuestGates {
            flags: 0,
            quests: [0; 3],
            race: 0,
            faction: 2,
            class: 0,
            prerequisite: 0,
            path: u32::MAX,
            item: 0,
            reputations: [ReputationGate::default(); 3],
            exclusions: [0; 3],
        }
    }
}

/// A `Quest2Reward.tbl` row (the quest's reward list, `quest + 0x50`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestRewardRow {
    pub id: u32,
    /// `quest2RewardTypeId` (`+0x08`): 1 item, 2 reputation, 3 money, 4 tradeskill XP, 5 tradeskill, 7 account
    /// currency, 8 / 9 unlocks, 10 a bonus account currency.
    pub kind: u32,
    /// `objectId` (`+0x0c`).
    pub object: u32,
    /// `objectAmount` (`+0x10`).
    pub amount: u32,
    /// `flags` (`+0x14`): 0x1 a choice, 0x2 offered whoever the player is.
    pub flags: u32,
}

/// A `Quest2Difficulty.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QuestDifficultyRow {
    /// `xpMultiplier` (`+0x04`).
    pub xp: f32,
    /// `cashRewardMultiplier` (`+0x08`).
    pub cash: f32,
    /// `repRewardMultiplier` (`+0x0c`).
    pub rep: f32,
}

/// A `LevelDifferentialAttribute.tbl` row, as `FUN_1404ccce0` keeps it (`DAT_140c65a10`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LevelDifferentialRow {
    pub id: u32,
    /// `levelDifferentialValue`: a quest's `conLevel` minus the player's level.
    pub value: i32,
    /// `questXpMultiplier`.
    pub quest_xp: f32,
}

/// What the quest rewards and the reputations (`crate::reputation`) read of a `Faction2.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RewardFaction {
    /// `flags` (`+0x08`): 0x1 keeps a reputation reward out of the fixed rewards and the faction out of the
    /// reputations, 0x2 a label in the reputation list, 0x4 its standing shown, 0x10 `bIgnoresBonuses`.
    pub flags: u32,
    /// `localizedTextIdName` (`+0x0c`) as text.
    pub name: String,
    /// `localizedTextIdName` (`+0x0c`): 0x01A5 shows nothing for a faction without one.
    pub name_id: u32,
    /// `orderIndex` (`+0x14`).
    pub order: u32,
    /// `archiveArticleId` (`+0x18`).
    pub archive_article: u32,
}

/// A `Quest2.tbl` row's texts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestText {
    /// `localizedTextIdTitle` (`+0x04`).
    pub title: String,
    /// `localizedTextIdText` (`+0x08`).
    pub summary: String,
    /// `localizedTextIdCompletedSummary` (`+0x110`).
    pub completed_summary: String,
    /// `localizedTextIdCompletionOverride` (`+0x3c`).
    pub completion_override: String,
    /// `localizedTextIdCompletedObjectiveShort` (`+0x130`).
    pub completed_objective_short: String,
    /// `localizedTextIdMoreInfoSay00..04` / `localizedTextIdMoreInfoText00..04` (`+0x138..` / `+0x14c..`), paired.
    pub more_info: [(String, String); 5],
}

/// The `QuestObjective.tbl` columns the log reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestObjectiveRow {
    /// `type` (`+0x04`).
    pub kind: u32,
    /// `flags` (`+0x08`).
    pub flags: u32,
    /// `data` (`+0x0c`): for type 32, the `VirtualItem` it counts.
    pub data: u32,
    /// `count`: how many it needs.
    pub count: u32,
    /// `worldLocationsIdIndicator00..03` (`+0x18`): the `WorldLocation2` rows the map marks for it, 0 for none.
    pub locations: [u32; 4],
    /// `maxTimeAllowedMS` (`+0x28`), 0 for one without a time limit.
    pub max_time: u32,
    /// `targetGroupIdRewardPane` (`+0x30`): the `TargetGroup` whose units it marks whatever its type, 0 for none.
    pub marked_group: u32,
    /// `questDirectionId` (`+0x34`): the way to it.
    pub direction: u32,
}

impl QuestObjectiveRow {
    /// Whether the server counts it in thousandths: one of the kill types (the mask `0x400000018104`) without flag
    /// 0x200.
    fn scaled(&self) -> bool {
        matches!(self.kind, 2 | 8 | 15 | 16 | 46) && self.flags & 0x200 == 0
    }

    /// `FUN_140553750`: whether its progress is shown as a percentage, not as a count.
    pub(crate) fn as_percentage(&self) -> bool {
        self.count > 1 && self.flags & OBJECTIVE_AS_COUNT == 0
    }

    /// `FUN_140551840`: the count that completes it, 100 for the types that count a percentage.
    pub(crate) fn needed(&self) -> u32 {
        if self.scaled() && self.count > 1 { 100 } else { self.count }
    }
}

/// What `Quest:GetVisibleObjectiveData` (`FUN_1406652e0`) says of an objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisibleObjective {
    /// Its slot from 0; the number of objectives for the turn-in.
    pub index: u32,
    pub needed: u32,
    pub completed: u32,
    /// The turn-in, which follows the objectives.
    pub is_reward: bool,
    /// Not optional (flag 0x20); false for the turn-in.
    pub is_required: bool,
}

/// An `EpisodeQuest.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EpisodeQuestRow {
    /// `episodeId` (`+0x04`).
    pub episode: u32,
    /// `questId` (`+0x08`).
    pub quest: u32,
    /// `orderIdx` (`+0x0c`).
    pub order: u32,
    /// `flags` (`+0x10`): 0x1 the quest is optional for the episode.
    pub flags: u32,
}

/// An `Episode.tbl` row's texts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EpisodeText {
    /// `localizedTextIdName` (`+0x04`, vtable `+0x28`).
    pub name: String,
    /// `localizedTextIdBriefing` (`+0x08`, vtable `+0x30`).
    pub briefing: String,
    /// `localizedTextIdEndSummary` (`+0x0c`, vtable `+0x38`).
    pub end_summary: String,
}

/// A `QuestCategory.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestCategoryRow {
    /// `localizedTextIdTitle` (`+0x10`), as text.
    pub title: String,
    /// `questCategoryTypeEnum` (`+0x14`).
    pub kind: u32,
}

/// The static quest data: `Quest2.tbl`, `QuestObjective.tbl`, `Episode.tbl`, `EpisodeQuest.tbl` and
/// `QuestCategory.tbl`.
#[derive(Debug, Clone, Default)]
pub struct QuestData {
    /// `QuestCategory.tbl` rows by ID.
    pub categories: BTreeMap<u32, QuestCategoryRow>,
    pub quests: HashMap<u32, QuestRow>,
    pub objectives: HashMap<u32, QuestObjectiveRow>,
    /// `Episode.tbl` IDs.
    pub episodes: BTreeSet<u32>,
    /// `Episode.tbl` `flags` (`+0x10`) by ID.
    pub episode_flags: HashMap<u32, u32>,
    /// `Episode.tbl` `worldZoneId` (`+0x14`) by ID.
    pub episode_zones: HashMap<u32, u32>,
    /// `Episode.tbl` `questHubIdExile` / `questHubIdDominion` (`+0x1c` / `+0x20`) by ID.
    pub episode_hubs: HashMap<u32, (u32, u32)>,
    /// `QuestHub.tbl` rows by ID (`FUN_14022bfc0`).
    pub hubs: HashMap<u32, QuestHubRow>,
    /// `EpisodeQuest.tbl` rows in table order.
    pub episode_quests: Vec<EpisodeQuestRow>,
    /// `Quest2.tbl` texts by ID.
    pub texts: HashMap<u32, QuestText>,
    /// `QuestObjective.tbl` `localizedTextIdFull` (`+0x14`) as text by ID, without the empty ones.
    pub objective_texts: HashMap<u32, String>,
    /// `localizedTextIdShort` (`+0x2c`) the same way.
    pub objective_short_texts: HashMap<u32, String>,
    /// `TargetGroup.tbl` rows by ID ([`crate::quest_target`]).
    pub target_groups: HashMap<u32, crate::quest_target::TargetGroupRow>,
    /// `TargetGroup.tbl` `localizedTextIdDisplayString` (`+0x04`) as text by ID, without the empty ones.
    pub target_group_names: HashMap<u32, String>,
    /// `Episode.tbl` texts by ID.
    pub episode_texts: HashMap<u32, EpisodeText>,
    /// Text `0xb8529` ("[PvP] "), the prefix `Quest:GetTitle` gives a PvP quest.
    pub pvp_prefix: String,
    /// `Quest2Reward.tbl` rows by `quest2Id`, in table order.
    pub rewards: HashMap<u32, Vec<QuestRewardRow>>,
    /// `Quest2Difficulty.tbl` rows by ID.
    pub difficulties: HashMap<u32, QuestDifficultyRow>,
    /// `Faction2.tbl` rows by ID, for the reputation rewards.
    pub factions: HashMap<u32, RewardFaction>,
    /// `XpPerLevel.tbl`'s `baseRepRewardPerLevel` by ID (the level).
    pub quest_rep_per_level: HashMap<u32, u32>,
    /// `XpPerLevel.tbl`'s `baseQuestXpPerLevel` (`+0x08`) by ID (the level).
    pub quest_xp_per_level: HashMap<u32, u32>,
    /// `LevelDifferentialAttribute.tbl` in table order.
    pub level_differentials: Vec<LevelDifferentialRow>,
    /// Every `ItemImbuement.tbl` row's `quest2Id00..14`, each row's up to its first 0 (`FUN_1405a7c90`: the sorted
    /// set at quest store `+0x88`, `Quest:IsImbuementQuest`).
    pub imbuement_quests: BTreeSet<u32>,
    /// The `PeriodicQuest*.tbl` tables ([`crate::periodic`]).
    pub periodic: PeriodicData,
}

/// A `QuestHub.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestHubRow {
    /// `worldLocation2Id` (`+0x04`).
    pub location: u32,
    /// `localizedTextIdName` (`+0x08`), as text.
    pub name: String,
}

/// The text ID of [`QuestData::pvp_prefix`].
pub const QUEST_PVP_PREFIX_TEXT: u32 = 0xb8529;

/// The factions episode vtable `+0x80` (`0x140787ce0`) answers for: `questHubIdDominion` / `questHubIdExile`.
const FACTION_DOMINION: u32 = 166;
const FACTION_EXILE: u32 = 167;

/// `Quest2.flags` 0x80000: a contract.
const QUEST_CONTRACT: u32 = 0x8_0000;
/// `Quest2.flags` 0x8: it is turned in over the communicator.
const QUEST_COMM_RECEIVED: u32 = 0x8;
/// `Quest2.flags` 0x4: the communicator offers it.
const QUEST_OFFER: u32 = 0x4;
/// `Quest2.flags` 0x2: its turn-in is not listed after its objectives.
const QUEST_NO_TURN_IN_ROW: u32 = 0x2;
/// `QuestObjective.flags` 0x400: shown as a count, not as a percentage.
const OBJECTIVE_AS_COUNT: u32 = 0x400;
/// `QuestObjective.flags` 0x8: its progress is not announced.
const OBJECTIVE_SILENT: u32 = 0x8;
/// The floaters of a quest that failed and of one that was abandoned (`FUN_140551170`).
const FAILED_TEXT: u32 = 0x100b;
const ABANDONED_TEXT: u32 = 0x1008;
/// Text 0x1d8: "Completed".
pub const COMPLETED_TEXT: u32 = 0x1d8;
/// The `SoundContext` rows of an objective's progress (types 4, 32 and 34 only) and of its completion: one of type 5's,
/// a quest's with a time limit and any other's (`FUN_1405512f0`).
const SOUND_PROGRESS: u32 = 0x19;
const SOUND_COMPLETED: u32 = 0x1a;
const SOUND_COMPLETED_TYPE_5: u32 = 0x1b;
const SOUND_COMPLETED_TIMED: u32 = 0x7a;
/// `QuestObjective.flags` 0x20: optional.
const OBJECTIVE_OPTIONAL: u32 = 0x20;
/// `QuestObjective.type` 31: the slot a dynamic objective replaces (`FUN_14054f290`).
const OBJECTIVE_DYNAMIC: u32 = 31;
/// The tutorial a quest's first spell button raises.
const TUTORIAL_QUEST_SPELL: u32 = 0x7e;
/// `QuestObjective.type` 38: a work order, whose `data` is an item.
const OBJECTIVE_WORK_ORDER: u32 = 38;
/// `Episode.flags` 0x10: a task-only episode.
const EPISODE_TASK_ONLY: u32 = 0x10;
/// `EpisodeQuest.flags` 0x1: optional for the episode.
const LINK_OPTIONAL: u32 = 0x1;
/// The active entry's flag word bit 0x2: tracked (`Quest:IsTracked`).
const ENTRY_TRACKED: u32 = 0x2;
/// The episode `FUN_1407241f0` gives a quest no `EpisodeQuest` row links.
const TASK_EPISODE: u32 = 1;
/// How long an accepted quest stays tracked unasked (`FUN_1406111a0` / `FUN_140611310`: `entry + 0x48`).
const RECENT_ACCEPT_MS: u32 = 10_000;

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// An entry of the active quests (`mgr + 0x08`, the entry at `node + 0x28`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActiveQuest {
    /// `entry + 0x08`: 1 Accepted or 2 Achieved.
    pub state: u32,
    /// `entry + 0x44`: 0x2 tracked, `1 << (idx + 2)` objective `idx` complete.
    pub flags: u32,
    /// `entry + 0x48`: the clock until which a just-accepted quest counts as tracked, 0 for none.
    pub recent_until: u32,
    /// Each objective's progress (the entry's objective objects, vtable `+0x40`), from 0x035F and 0x0361.
    pub objective_counts: [u32; 6],
    /// `entry + 0x4c`: the clock when it became Accepted.
    pub started: u32,
    /// `entry + 0x50`: the clock when each objective opened, 0 for one that has not.
    pub objective_started: [u32; 6],
    /// Where each objective is now (its object's `+0x38`, from 0x012C), 0 for where its row has it.
    pub objective_locations: [u32; 6],
    /// `entry + 0x70`: the clock its tracker blinks until (`FUN_14054f560`), 0 while it never did.
    pub blink_until: u32,
}

/// What is left at `clock` of a time limit of `max` ms that started at `started` (`FUN_140553630`, `FUN_1405536c0`).
fn time_left(clock: u32, started: u32, max: u32) -> u32 {
    clock.checked_sub(started).and_then(|run| max.checked_sub(run)).unwrap_or(0)
}

/// A quest on an episode's list (`episode + 0x28`): the quest and its `EpisodeQuest` row, none for a quest
/// `FUN_1407241f0` added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EpisodeQuest {
    quest: u32,
    link: Option<EpisodeQuestRow>,
}

impl EpisodeQuest {
    /// The order `FUN_140787bd0` sorts by: the row's `orderIdx`, 1 without one.
    fn order(&self) -> u32 {
        self.link.map_or(1, |l| l.order)
    }
}

/// The quest log and the episodes derived from it.
#[derive(Debug, Clone, Default)]
pub struct QuestLog {
    /// `mgr + 0x94`: set once 0x035F has been handled.
    pub initialized: bool,
    /// The active quests by ID.
    pub active: BTreeMap<u32, ActiveQuest>,
    /// The inactive quests' states (`mgr + 0x28`, `node + 0x24`): 4..7.
    pub inactive: BTreeMap<u32, u32>,
    /// The completed quests (`mgr + 0x60`).
    pub completed: BTreeSet<u32>,
    /// Dynamic objectives that replaced a quest's type-31 slot (`quest + 0x18 + slot * 8`), by quest.
    dynamic: HashMap<u32, u32>,
    /// Each episode's quests in list order.
    episode_quests: HashMap<u32, Vec<EpisodeQuest>>,
    /// Each quest's episodes (`quest + 0x58`, by episode ID).
    quest_episodes: HashMap<u32, BTreeSet<u32>>,
    /// Each episode's state per quest category (`episode + 0x48`).
    categories: HashMap<u32, BTreeMap<u32, u32>>,
    /// The episode list of each state (`FUN_140724340`): 0 `mgr + 0x68`, 1 `+0x58`, 2 `+0x38` (the active episodes, in
    /// the order they became active), 3 `+0x48`.
    state_lists: [Vec<u32>; 4],
    /// Each category's known episodes (`category + 0x20`), in the order they became known.
    known_episodes: BTreeMap<u32, Vec<u32>>,
    /// The highlighted ("active") quest (`DAT_140c65c38`), 0 for none, and the character that set it
    /// (`DAT_140c7e820`, a copy of `world + 0x88`). Only the `Quest` natives set them.
    active_quest: u32,
    active_owner: String,
    /// The context spell shortcuts from 0x0176 (`world + 0x1480`), in the order they were added.
    context_spells: Vec<ContextSpell>,
    /// The arrow `Quest:ShowHintArrow` last made for a quest (`quest + 0x00`), for the host to draw.
    pub hint_arrow: Option<QuestArrow>,
    /// The daily, weekly and contract quests on offer ([`crate::periodic`]).
    pub periodic: PeriodicPools,
}

/// A hint arrow `Quest:ShowHintArrow` made (`FUN_140553890`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestArrow {
    pub quest: u32,
    /// The objective asked for, or without one the first that has a way; `None` for an Achieved quest's turn-in.
    pub objective: Option<u32>,
    /// The `WorldLocation2` row it points to.
    pub location: u32,
    pub model: crate::world_state::NavArrow,
}

/// A 0x0176 ContextSpellShortcut entry: a spell button its owner (a path mission, quest, quest objective, public
/// event objective or challenge) offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextSpell {
    pub spell: u32,
    /// 0 path mission, 1 quest, 2 quest objective, 3 public event objective, 4 challenge.
    pub owner_type: u8,
    pub owner_id: u32,
}

impl QuestLog {
    /// `FUN_140723ce0`'s links: each `EpisodeQuest` row whose episode and quest exist puts the quest on the
    /// episode's list, before the first entry of the same or a higher order, and the episode in the quest's set.
    fn linked(data: &QuestData) -> QuestLog {
        let mut log = QuestLog::default();
        // Every episode starts on the state-0 list, though its state reads 3 until a quest gives it a category.
        log.state_lists[0] = data.episodes.iter().copied().collect();
        for row in &data.episode_quests {
            if !data.episodes.contains(&row.episode) || !data.quests.contains_key(&row.quest) {
                continue;
            }
            log.quest_episodes.entry(row.quest).or_default().insert(row.episode);
            log.add_to_episode(row.episode, EpisodeQuest { quest: row.quest, link: Some(*row) });
        }
        log
    }

    /// `FUN_140787bd0`.
    fn add_to_episode(&mut self, episode: u32, q: EpisodeQuest) {
        let list = self.episode_quests.entry(episode).or_default();
        let at = list.iter().position(|e| q.order() <= e.order()).unwrap_or(list.len());
        list.insert(at, q);
    }
}

/// Episode vtable `+0xa0` (`FUN_140788910`): the episode's quests, in list order, that have a state, are not
/// contracts and are in `category` (any for 0).
fn stated_quests(data: &QuestData, log: &QuestLog, episode: u32, category: u32) -> Vec<u32> {
    let Some(quests) = log.episode_quests.get(&episode) else { return Vec::new() };
    quests
        .iter()
        .map(|q| q.quest)
        .filter(|&q| quest_state(data, log, q) != 0)
        .filter(|q| data.quests.get(q).is_some_and(|r| r.flags & QUEST_CONTRACT == 0))
        .filter(|&q| category == 0 || category_of(data, q) == category)
        .collect()
}

/// A quest's category: `Quest2.questCategoryId`, 1 for none (or no row).
fn category_of(data: &QuestData, quest: u32) -> u32 {
    match data.quests.get(&quest).map_or(0, |r| r.category) {
        0 => 1,
        c => c,
    }
}

/// `FUN_1405fbc40`: a quest's state. An active entry stored as Accepted reads as Achieved once every required
/// objective has its completion bit.
fn quest_state(data: &QuestData, log: &QuestLog, quest: u32) -> u32 {
    let Some(entry) = log.active.get(&quest) else {
        if log.completed.contains(&quest) {
            return 3;
        }
        return log.inactive.get(&quest).copied().unwrap_or(0);
    };
    if entry.state != 1 {
        return entry.state;
    }
    let Some(row) = data.quests.get(&quest) else { return 1 };
    for (idx, obj) in objectives(data, log, quest, row).into_iter().enumerate() {
        if obj.is_some_and(|o| o.flags & OBJECTIVE_OPTIONAL == 0) && entry.flags & (1 << (idx + 2)) == 0 {
            return 1;
        }
    }
    2
}

/// `FUN_14054f290`: the quest's objectives, its `objective0..05` that name a row, in order. A dynamic objective
/// replaces the last type-31 one (`quest + 0x98`); one the table lacks leaves the slot empty (`FUN_14022d0c0`
/// returns null), which the state check skips.
fn objectives(data: &QuestData, log: &QuestLog, quest: u32, row: &QuestRow) -> Vec<Option<QuestObjectiveRow>> {
    let mut out: Vec<Option<QuestObjectiveRow>> =
        row.objectives.iter().filter(|&&id| id != 0).filter_map(|id| data.objectives.get(id).copied()).map(Some).collect();
    if let Some(&dynamic) = log.dynamic.get(&quest) {
        if let Some(slot) = out.iter().rposition(|o| o.is_some_and(|o| o.kind == OBJECTIVE_DYNAMIC)) {
            out[slot] = data.objectives.get(&dynamic).copied();
        }
    }
    out
}

/// `FUN_1405510d0`: whether the quest's objective `idx` is complete: always for a Completed quest, else its bit
/// (`1 << (idx + 2)`, only for the first 6) in the active entry's flags.
fn objective_done(log: &QuestLog, state: u32, quest: u32, idx: usize, count: usize) -> bool {
    if idx >= count {
        return false;
    }
    if state == 3 {
        return true;
    }
    idx < 6 && log.active.get(&quest).is_some_and(|e| e.flags & (1 << (idx + 2)) != 0)
}

/// `FUN_140553790`: whether objective `idx` is open. One of type 0 is; with flag 0x2 when every earlier
/// non-optional (0x20) objective is complete; with flag 0x1 when each earlier one, back to the first, is complete
/// or open itself; otherwise it is.
fn objective_open(objs: &[Option<QuestObjectiveRow>], idx: usize, done: &dyn Fn(usize) -> bool) -> bool {
    let Some(Some(o)) = objs.get(idx) else { return false };
    if o.kind == 0 {
        return true;
    }
    if o.flags & 2 != 0 {
        return (0..idx).all(|j| objs[j].is_none_or(|p| p.flags & OBJECTIVE_OPTIONAL != 0) || done(j));
    }
    if o.flags & 1 != 0 {
        return (0..idx).rev().all(|j| done(j) || objective_open(objs, j, done));
    }
    true
}

/// `FUN_140550f70` for an objective slot: whether it can be worked on. It needs a type, and when `strict` no flag
/// 0x8; with flag 0x1 the earlier ones must be reachable (strictly, skipping typeless and 0x8 ones), or with 0x1 and
/// 0x2 the earlier non-optional ones complete.
fn objective_reachable(objs: &[Option<QuestObjectiveRow>], idx: usize, strict: bool, done: &dyn Fn(usize) -> bool) -> bool {
    let Some(Some(o)) = objs.get(idx) else { return false };
    if o.kind == 0 || (strict && o.flags & 8 != 0) {
        return false;
    }
    if o.flags & 1 != 0 {
        if o.flags & 2 == 0 {
            return (0..idx).all(|j| match objs[j] {
                Some(p) if p.kind != 0 && p.flags & 8 == 0 => objective_reachable(objs, j, true, done),
                _ => true,
            });
        }
        return (0..idx).all(|j| objs[j].is_none_or(|p| p.flags & OBJECTIVE_OPTIONAL != 0) || done(j));
    }
    true
}

/// Whether `Quest:GetVisibleObjectiveData` (`FUN_1406652e0`) lists slot `idx`, as `FUN_140550f70(quest, idx, 1)` says:
/// an objective that is [`objective_reachable`], strictly; for the slot past them, the turn-in, a quest without
/// `Quest2.flags` 0x2 whose every objective with a type and without flag 0x8 is.
fn objective_visible(quest: &QuestRow, objs: &[Option<QuestObjectiveRow>], idx: usize, done: &dyn Fn(usize) -> bool) -> bool {
    if idx < objs.len() {
        return objective_reachable(objs, idx, true, done);
    }
    idx == objs.len()
        && quest.flags & QUEST_NO_TURN_IN_ROW == 0
        && (0..idx).all(|j| match objs[j] {
            Some(o) if o.kind != 0 && o.flags & 8 == 0 => objective_reachable(objs, j, true, done),
            _ => true,
        })
}

/// [`objectives`] by `QuestObjective` ID.
fn objective_ids(data: &QuestData, log: &QuestLog, quest: u32, row: &QuestRow) -> Vec<Option<u32>> {
    let mut out: Vec<Option<u32>> =
        row.objectives.iter().filter(|&&id| id != 0).filter(|id| data.objectives.contains_key(id)).map(|&id| Some(id)).collect();
    if let Some(&dynamic) = log.dynamic.get(&quest) {
        let kinds: Vec<u32> = out.iter().map(|o| o.and_then(|id| data.objectives.get(&id)).map_or(0, |o| o.kind)).collect();
        if let Some(slot) = kinds.iter().rposition(|&k| k == OBJECTIVE_DYNAMIC) {
            out[slot] = data.objectives.contains_key(&dynamic).then_some(dynamic);
        }
    }
    out
}

/// The episode's state (vtable `+0xc0`): the highest category state below 3, or 3 when none is below 3.
fn episode_state(log: &QuestLog, episode: u32) -> u32 {
    log.categories.get(&episode).and_then(|c| c.values().filter(|&&s| s != 3).max().copied()).unwrap_or(3)
}

/// `FUN_140787d10`: recompute the episode's category states from its quests.
fn recompute_episode(data: &QuestData, log: &mut QuestLog, episode: u32) {
    let quests = log.episode_quests.get(&episode).cloned().unwrap_or_default();
    let before = log.categories.remove(&episode).unwrap_or_default();
    let mut states: BTreeMap<u32, u32> = before.keys().map(|&c| (c, 0)).collect();
    // Whether every required quest of the category is complete.
    let mut done: BTreeMap<u32, bool> = BTreeMap::new();
    for q in &quests {
        let category = data.quests.get(&q.quest).map_or(0, |r| r.category);
        let category = if category == 0 { 1 } else { category };
        let s = states.entry(category).or_insert(0);
        let d = done.entry(category).or_insert(true);
        let required = !q.link.is_some_and(|l| l.flags & LINK_OPTIONAL != 0);
        match quest_state(data, log, q.quest) {
            0 => *d &= !required,
            1 | 2 | 4 => {
                *d &= !required;
                *s = (*s).max(2);
            }
            3 => *s = (*s).max(2),
            5..=7 => {
                *d &= !required;
                *s = (*s).max(1);
            }
            _ => {}
        }
    }
    for (category, done) in done {
        if done {
            states.insert(category, 3);
        }
    }
    // FUN_14077d8b0, for each category the episode's state changed in.
    for (&category, &state) in states.iter().filter(|(c, s)| before.get(c) != Some(s)) {
        let known = state != 0
            && data.categories.contains_key(&category)
            && !stated_quests(data, log, episode, category).is_empty();
        let list = log.known_episodes.entry(category).or_default();
        if !known {
            list.retain(|&e| e != episode);
        } else if !list.contains(&episode) {
            list.push(episode);
        }
    }
    log.categories.insert(episode, states);
}

/// The buckets of the hash set `QuestLib.GetKnownCategories` puts the categories in: the fewest its table has, enough
/// for every row of `QuestCategory.tbl`, so it never grows.
const CATEGORY_BUCKETS: u32 = 53;

/// The order `FUN_14074a7e0` walks its hash set in: by bucket, the ID modulo their number. `FUN_1405a94b0` puts each ID, in
/// row order, at the front of its bucket.
fn hash_set_order(mut ids: Vec<u32>) -> Vec<u32> {
    ids.reverse();
    ids.sort_by_key(|id| id % CATEGORY_BUCKETS);
    ids
}

impl Units {
    /// The same store with this quest data, its episodes linked (`FUN_140723ce0`).
    pub fn with_quest_data(mut self, data: QuestData) -> Units {
        *self.quest_log.get_mut() = QuestLog::linked(&data);
        self.quest_data = data;
        self
    }

    /// The quest log.
    pub fn quest_log(&self) -> QuestLog {
        self.quest_log.borrow().clone()
    }

    /// Whether the client has a quest object for `quest` (`FUN_1405a8a40`): a `Quest2.tbl` row. PROVISIONAL: the
    /// registry at `DAT_140c65b80 + 0x10` is taken to hold every row.
    pub fn quest_known(&self, quest: u32) -> bool {
        self.quest_data.quests.contains_key(&quest)
    }

    /// `FUN_1405fd420`: whether an active quest (`mgr + 0x08`) is a PvP one and not Achieved.
    pub(crate) fn on_pvp_quest(&self) -> bool {
        let log = self.quest_log.borrow();
        let is_pvp = |quest: &u32| self.quest_data.quests.get(quest).is_some_and(|r| r.kind == crate::quest::QUEST_TYPE_PVP);
        log.active.keys().any(|q| is_pvp(q) && quest_state(&self.quest_data, &log, *q) != 2)
    }

    /// `FUN_1405fbc40` for the quest.
    pub fn quest_state(&self, quest: u32) -> u32 {
        quest_state(&self.quest_data, &self.quest_log.borrow(), quest)
    }

    /// `Episode:GetProgress` (`FUN_14072e500`): over the episode's quests in `category` (any for 0; vtable `+0x98`,
    /// `FUN_1407886f0`) that are not contracts and whose `EpisodeQuest` row, if any, has neither flag 0x1 nor 0x2,
    /// how many there are and how many are Completed.
    pub fn episode_progress(&self, episode: u32, category: u32) -> (u32, u32) {
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let Some(quests) = log.episode_quests.get(&episode) else { return (0, 0) };
        let mut total = 0;
        let mut completed = 0;
        for q in quests {
            if category != 0 && category_of(data, q.quest) != category {
                continue;
            }
            if q.link.is_some_and(|l| l.flags & 0x3 != 0) || data.quests.get(&q.quest).is_some_and(|r| r.flags & QUEST_CONTRACT != 0) {
                continue;
            }
            total += 1;
            if quest_state(data, &log, q.quest) == 3 {
                completed += 1;
            }
        }
        (total, completed)
    }

    /// The quest manager's virtual items (`FUN_1405fcd70`), as `(VirtualItem ID, count, quest)` in quest order.
    ///
    /// For each active quest, first each `virtualItemIdPushed` with a count: while the quest is Achieved when its
    /// flags have 0x40, else when a flagged objective (bit `idx`) is neither complete nor waiting on an earlier
    /// one ([`objective_open`]). Then its type-32 objectives from the last back, with the objective's `data` and
    /// progress, when [`objective_reachable`]; a completed objective with flag 0x800 ends that scan.
    /// The progress is what 0x035F gave and 0x0361 has changed since.
    pub fn quest_virtual_items(&self) -> Vec<(u32, u32, u32)> {
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let mut out = Vec::new();
        for (&quest, entry) in &log.active {
            let Some(row) = data.quests.get(&quest) else { continue };
            let objs = objectives(data, &log, quest, row);
            let ids = objective_ids(data, &log, quest, row);
            let state = quest_state(data, &log, quest);
            let done = |idx: usize| objective_done(&log, state, quest, idx, objs.len());
            for &(item, count, flags) in &row.virtual_items {
                if item == 0 || count == 0 {
                    continue;
                }
                let pushed = if state == 2 {
                    flags & 0x40 != 0
                } else {
                    (0..objs.len().min(32)).any(|u| flags >> u & 1 != 0 && !done(u) && objective_open(&objs, u, &done))
                };
                if pushed {
                    out.push((item, count, quest));
                }
            }
            for idx in (0..objs.len()).rev() {
                let Some(o) = objs[idx] else { continue };
                if done(idx) && o.flags & 0x800 != 0 {
                    break;
                }
                if o.kind == 32 && objective_reachable(&objs, idx, o.flags & 0x100 == 0, &done) {
                    let object = ids[idx].and_then(|id| data.objectives.get(&id)).map_or(0, |r| r.data);
                    out.push((object, entry.objective_counts.get(idx).copied().unwrap_or(0), quest));
                }
            }
        }
        out
    }

    /// The level differential table's lookup (`DAT_140c65a10` vtable `+0x10`, `0x1404cd1b0`): `con - level`,
    /// clamped to the least and greatest `levelDifferentialValue`, names the `LevelDifferentialAttribute.tbl` row
    /// with that value; its ID, 1 when none has it.
    pub fn level_differential(&self, level: u32, con: u32) -> u32 {
        let rows = &self.quest_data.level_differentials;
        let (min, max) = rows.iter().fold((i32::MAX, i32::MIN), |(lo, hi), r| (lo.min(r.value), hi.max(r.value)));
        let mut diff = (con as i32).wrapping_sub(level as i32);
        if diff >= min {
            diff = diff.min(max);
        } else {
            diff = min;
        }
        rows.iter().find(|r| r.value == diff).map_or(1, |r| r.id)
    }

    /// `Quest:CalcRewardXP` (`FUN_1405534b0`): the XP the quest gives the player.
    ///
    /// The level differential (`DAT_140c65a10` vtable `+0x10`) is the quest's `conLevel` minus the player's level
    /// (`unit + 0x3c`, else `+0x38`), clamped to the table's least and greatest `levelDifferentialValue`; it names
    /// the `LevelDifferentialAttribute` row with that value (ID 1 when none has it), used only when its ID is under
    /// 10. With that row, the `XpPerLevel` row of `conLevel` and the `Quest2Difficulty` row, the XP is
    /// `reward_xpOverride` when set, else `baseQuestXpPerLevel * xpMultiplier * questXpMultiplier` truncated; 0
    /// when any is missing.
    pub fn quest_reward_xp(&self, quest: u32) -> i64 {
        let data = &self.quest_data;
        let Some(row) = data.quests.get(&quest) else { return 0 };
        let Some(player) = self.player().and_then(|p| self.get(p)) else { return 0 };
        let level = if player.scaled_level != 0 { player.scaled_level } else { player.level };
        let Some(&base) = data.quest_xp_per_level.get(&row.con_level) else { return 0 };
        let rows = &data.level_differentials;
        let id = self.level_differential(level, row.con_level);
        if id >= 10 {
            return 0;
        }
        let Some(attr) = rows.iter().find(|r| r.id == id) else { return 0 };
        let Some(difficulty) = data.difficulties.get(&row.difficulty) else { return 0 };
        if row.xp_override != 0 {
            return (row.xp_override as i32).into();
        }
        (base as f32 * difficulty.xp * attr.quest_xp) as i32 as i64
    }

    /// `FUN_1405510d0` for the quest: whether its objective `idx` is complete ([`objective_done`]).
    pub fn quest_objective_done(&self, quest: u32, idx: usize) -> bool {
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let Some(row) = data.quests.get(&quest) else { return false };
        let count = objectives(data, &log, quest, row).len();
        objective_done(&log, quest_state(data, &log, quest), quest, idx, count)
    }

    /// Whether the quest is active (`FUN_140552f50`) and its objective in slot `idx` is not complete (`FUN_1405510d0`)
    /// and is open (`FUN_140553790`).
    pub fn quest_objective_open(&self, quest: u32, idx: u32) -> bool {
        self.quest_active(quest)
            && self.open_quest_objectives(&self.quest_log.borrow(), quest).iter().any(|&(i, _)| i == idx as usize)
    }

    /// `FUN_140551730` (`FUN_140611680`): whether the quest is active, its objective in slot `idx` is a checklist
    /// ([`Units::is_checklist`]) and bit `bit`, below 32, of its counter is set.
    pub(crate) fn quest_checklist_bit(&self, quest: u32, idx: u32, bit: i32) -> bool {
        let Some((_, o)) = self.quest_objective(quest, idx).filter(|_| (0..32).contains(&bit)) else { return false };
        let log = self.quest_log.borrow();
        let counter = log.active.get(&quest).and_then(|e| e.objective_counts.get(idx as usize)).copied().unwrap_or(0);
        self.is_checklist(&o) && counter >> bit & 1 != 0
    }

    /// `FUN_1405517a0`: whether the objective's counter is a bit mask: types 10, 13, 14 and 18, and 27 and 28 whose
    /// `PathSoldierActivate.tbl` row has `soldierActivateModeEnum` 1 or 2.
    pub(crate) fn is_checklist(&self, o: &QuestObjectiveRow) -> bool {
        match o.kind {
            10 | 13 | 14 | 18 => true,
            27 | 28 => matches!(self.path_data.soldier_activate.get(&o.data), Some(1 | 2)),
            _ => false,
        }
    }

    /// `FUN_1405515c0`: how much of the objective `counter` is: the set bits of a checklist's, and for a kill
    /// objective counted in thousandths that share of [`QuestObjectiveRow::needed`] (a counter of 1 as it is).
    fn objective_progress(&self, o: &QuestObjectiveRow, counter: u32) -> u32 {
        let value = if self.is_checklist(o) { counter.count_ones() } else { counter };
        if value > 1 && o.scaled() { (o.needed() as f32 * value as f32 * 0.001) as u32 } else { value }
    }

    /// `FUN_140551630`: the same as a percentage. The count of the objectives that are not in thousandths comes from
    /// `FUN_1406113b0`, which counts as [`Units::objective_progress`] does.
    fn objective_percent(&self, o: &QuestObjectiveRow, counter: u32) -> u32 {
        if o.scaled() && o.count > 1 {
            return (counter as f32 * 0.1) as u32;
        }
        match o.needed() {
            0 => 100,
            needed => (self.objective_progress(o, counter) as f32 * (100.0 / needed as f32)) as u32,
        }
    }

    /// `Quest:GetVisibleObjectiveData` (`FUN_1406652e0`): the quest's objectives the player can see, and its turn-in
    /// once every one of them shows ([`objective_visible`]).
    ///
    /// An objective that needs more than one, without flag 0x400, is given as a percentage: 100 needed and
    /// [`Units::objective_percent`] of it done. Any other has its own count and [`Units::objective_progress`], and
    /// the turn-in 0 of 0. Nothing is done of a quest that is not active, a completed one included.
    pub fn quest_visible_objectives(&self, quest: u32) -> Vec<VisibleObjective> {
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let Some(row) = data.quests.get(&quest) else { return Vec::new() };
        let objs = objectives(data, &log, quest, row);
        let state = quest_state(data, &log, quest);
        let done = |idx: usize| objective_done(&log, state, quest, idx, objs.len());
        let entry = log.active.get(&quest);
        (0..=objs.len())
            .filter(|&idx| objective_visible(row, &objs, idx, &done))
            .map(|idx| {
                let (index, is_reward) = (idx as u32, idx == objs.len());
                let Some(o) = objs.get(idx).copied().flatten() else {
                    return VisibleObjective { index, needed: 0, completed: 0, is_reward, is_required: false };
                };
                let percent = o.as_percentage();
                let counter = entry.map(|e| e.objective_counts.get(idx).copied().unwrap_or(0));
                let completed = counter.map_or(0, |c| {
                    if percent { self.objective_percent(&o, c) } else { self.objective_progress(&o, c) }
                });
                VisibleObjective {
                    index,
                    needed: if percent { 100 } else { o.needed() },
                    completed,
                    is_reward,
                    is_required: o.flags & OBJECTIVE_OPTIONAL == 0,
                }
            })
            .collect()
    }

    /// How many objective slots the quest has (`quest + 0x10`).
    pub(crate) fn quest_objective_slots(&self, quest: u32) -> u32 {
        let row = self.quest_data.quests.get(&quest);
        row.map_or(0, |r| objectives(&self.quest_data, &self.quest_log.borrow(), quest, r).len() as u32)
    }

    /// The quest's objectives that are open and not complete, with their slots.
    pub(crate) fn open_quest_objectives(&self, log: &QuestLog, quest: u32) -> Vec<(usize, QuestObjectiveRow)> {
        let Some(row) = self.quest_data.quests.get(&quest) else { return Vec::new() };
        let objs = objectives(&self.quest_data, log, quest, row);
        let done = |idx: usize| objective_done(log, 1, quest, idx, objs.len());
        let open = |idx: &usize| !done(*idx) && objective_open(&objs, *idx, &done);
        (0..objs.len()).filter(open).filter_map(|idx| Some((idx, objs[idx]?))).collect()
    }

    /// The quest's objective in slot `idx` ([`objectives`]), with its `QuestObjective` ID.
    pub(crate) fn quest_objective(&self, quest: u32, idx: u32) -> Option<(u32, QuestObjectiveRow)> {
        let data = &self.quest_data;
        let ids = objective_ids(data, &self.quest_log.borrow(), quest, data.quests.get(&quest)?);
        let id = ids.get(idx as usize).copied().flatten()?;
        Some((id, *data.objectives.get(&id)?))
    }

    /// The `WorldLocation2` rows in `world` that `Quest:GetMapRegions` (`FUN_140669350`) marks, in order.
    ///
    /// For an active quest, the four `worldLocationsIdIndicator` of each objective that is not complete
    /// (`FUN_1405510d0`) and is open (`FUN_140553790`); one hidden by flag 0x8 counts too. For an Achieved quest
    /// whose turn-in shows ([`objective_visible`]), then where it is turned in (`FUN_14054f5e0`): the receiver's
    /// location, and each alternative one that has no prerequisite or whose prerequisite the player meets. All only
    /// when [`Units::location_in_world`]. **PROVISIONAL**: a prerequisite with a condition not built is not met.
    pub fn quest_map_locations(&self, quest: u32, world: u32) -> Vec<u32> {
        self.quest_indicators(quest, world).into_iter().map(|(_, l)| l).collect()
    }

    /// The same, each with the slot of the objective it is for, one past the last for the turn-in: what
    /// `MiniMapWindow:AddQuestIndicator` (`FUN_1406c1640`) goes through, by the same tests.
    pub(crate) fn quest_indicators(&self, quest: u32, world: u32) -> Vec<(u32, u32)> {
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let Some(row) = data.quests.get(&quest) else { return Vec::new() };
        let objs = objectives(data, &log, quest, row);
        let state = quest_state(data, &log, quest);
        let done = |idx: usize| objective_done(&log, state, quest, idx, objs.len());
        let mut out = Vec::new();
        if log.active.contains_key(&quest) {
            for (idx, o) in objs.iter().enumerate() {
                if let Some(o) = o.filter(|_| !done(idx) && objective_open(&objs, idx, &done)) {
                    out.extend(o.locations.map(|l| (idx as u32, l)));
                }
            }
        }
        if state == 2 && objective_visible(row, &objs, objs.len(), &done) {
            let turn_in = objs.len() as u32;
            out.push((turn_in, row.receiver_location));
            let others = row.alt_receivers.iter().filter(|&&(_, prerequisite)| self.quest_prerequisite_met(prerequisite));
            out.extend(others.map(|&(l, _)| (turn_in, l)));
        }
        out.retain(|&(_, l)| self.location_in_world(world, l));
        out
    }

    /// `FUN_140551840`, `FUN_1406113b0`: how many the quest's objective in slot `idx` needs and how many are done.
    pub(crate) fn quest_objective_count(&self, quest: u32, idx: u32) -> Option<(u32, u32)> {
        let (_, o) = self.quest_objective(quest, idx)?;
        let entry = self.quest_log.borrow().active.get(&quest).copied();
        let counter = entry.and_then(|e| e.objective_counts.get(idx as usize).copied()).unwrap_or(0);
        Some((o.needed(), self.objective_progress(&o, counter)))
    }

    /// `FUN_14054f560`: has the quest's tracker blink for `ms`; nothing for a quest without an active entry.
    pub(crate) fn blink_quest(&self, quest: u32, ms: u32) {
        let until = self.clock().wrapping_add(ms);
        if let Some(e) = self.quest_log.borrow_mut().active.get_mut(&quest) {
            e.blink_until = until;
        }
    }

    /// How far the quest's objective in slot `idx` is in percent ([`Units::objective_percent`]).
    pub(crate) fn quest_objective_percent(&self, quest: u32, idx: u32) -> u32 {
        let Some((_, o)) = self.quest_objective(quest, idx) else { return 0 };
        let entry = self.quest_log.borrow().active.get(&quest).copied();
        let counter = entry.and_then(|e| e.objective_counts.get(idx as usize).copied());
        counter.map_or(0, |c| self.objective_percent(&o, c))
    }

    /// `Quest:GetQuestTimeRemaining` (`FUN_140553630`): the ms left of the quest's time limit; 0 without one, once it
    /// has run out and for a quest that is not active.
    pub fn quest_time_left(&self, quest: u32) -> u32 {
        let max = self.quest_data.quests.get(&quest).map_or(0, |r| r.max_time);
        self.quest_log.borrow().active.get(&quest).map_or(0, |e| time_left(self.clock(), e.started, max))
    }

    /// `Quest:GetObjectiveTimeRemaining` (`FUN_1405536c0`): the same of the objective in slot `idx`, which counts from
    /// when it opened.
    pub fn quest_objective_time_left(&self, quest: u32, idx: u32) -> u32 {
        let max = self.quest_objective(quest, idx).map_or(0, |(_, o)| o.max_time);
        let started = self.quest_log.borrow().active.get(&quest).and_then(|e| e.objective_started.get(idx as usize).copied());
        started.map_or(0, |s| time_left(self.clock(), s, max))
    }

    /// Where the open objective in slot `idx` leads (`FUN_140553bd0`, `0x140553ab4`): where 0x012C last put it, else
    /// where its quest direction leads, with its counter as the goals passed and its indicators as candidates.
    fn objective_location(&self, entry: &ActiveQuest, idx: usize, o: &QuestObjectiveRow) -> u32 {
        let moved = entry.objective_locations.get(idx).copied().unwrap_or(0);
        if moved != 0 {
            return moved;
        }
        // FUN_140487750 with its last argument set: an id the table lacks is the empty object, 0.
        let way = if self.quest_directions.directions.contains_key(&o.direction) { o.direction } else { 0 };
        let counter = entry.objective_counts.get(idx).copied().unwrap_or(0);
        self.resolve_quest_direction(way, self.current_world(), counter, false, &o.locations, true).location
    }

    /// The quest's callbacks (`mgr + 0x48`), in id order: its inactive quests (`FUN_1405fbdc0` keeps the two in step for
    /// states 4 to 7) that the communicator offers.
    pub fn quest_callbacks(&self) -> Vec<u32> {
        let offered = |q: &u32| self.quest_data.quests.get(q).is_some_and(|r| r.flags & QUEST_OFFER != 0);
        self.quest_log.borrow().inactive.keys().copied().filter(offered).collect()
    }

    /// `Quest:ToggleIgnored` (`FUN_140664ea0` -> `FUN_1405fcad0`): asks the server to ignore the quest, or no longer
    /// to; its 0x035C changes the state.
    pub fn toggle_quest_ignored(&self, quest: u32) {
        if self.quest_known(quest) {
            let ignore = self.quest_inactive_state(quest) != Some(7);
            self.push_request(ClientRequest::QuestIgnore(QuestIgnore { quest_id: quest as u16, ignore }));
        }
    }

    /// `Quest:CanCompleteObjective` (`FUN_140668c10` -> `FUN_140553790`): whether the objective in slot `idx` is open.
    pub fn quest_objective_unlocked(&self, quest: u32, idx: u32) -> bool {
        let Some(row) = self.quest_data.quests.get(&quest) else { return false };
        let log = self.quest_log.borrow();
        let objs = objectives(&self.quest_data, &log, quest, row);
        let state = quest_state(&self.quest_data, &log, quest);
        let done = |i: usize| objective_done(&log, state, quest, i, objs.len());
        objective_open(&objs, idx as usize, &done)
    }

    /// `Quest:ShowHintArrow([nObjective])` (`FUN_140553890`): replaces the quest's arrow with one to where the
    /// objective leads, or without one the quest ([`Units::quest_location`]). Nothing in a world with `World.flags` 0x10.
    /// A quest that is not Achieved fires `WorkOrderLocate(nItem)` instead for an objective of type 38, the one asked for
    /// or its dynamic one. The arrow is the destination's when the player is at the place, else the explorer's
    /// (`FUN_140485fa0`), and is kept as [`QuestLog::hint_arrow`]; [`crate::hint_arrow`] moves it on with the quest.
    pub fn show_quest_hint_arrow(&self, quest: u32, objective: Option<u32>) {
        let world = self.current_world();
        if self.content_finder.worlds.get(&world).is_some_and(|w| w.flags & 0x10 != 0) {
            return;
        }
        if self.quest_state(quest) != 2 {
            let slot = objective.or_else(|| {
                let log = self.quest_log.borrow();
                log.dynamic.get(&quest)?;
                let ids = &self.quest_data.quests.get(&quest)?.objectives;
                let dynamic = |id: &u32| self.quest_data.objectives.get(id).is_some_and(|o| o.kind == OBJECTIVE_DYNAMIC);
                ids.iter().position(dynamic).map(|i| i as u32)
            });
            let asked = slot.and_then(|i| self.quest_objective(quest, i));
            if let Some((_, o)) = asked.filter(|(_, o)| o.kind == OBJECTIVE_WORK_ORDER) {
                self.fire("WorkOrderLocate", vec![EventArg::Int(o.data.into())]);
                return;
            }
        }
        {
            let mut log = self.quest_log.borrow_mut();
            log.hint_arrow = log.hint_arrow.filter(|a| a.quest != quest);
        }
        if self.controlled_unit().is_none() || !self.quest_active(quest) {
            return;
        }
        let (objective, location) = match objective {
            None => self.quest_way(quest),
            Some(idx) => (Some(idx), self.quest_objective_location(quest, idx).unwrap_or(0)),
        };
        if location == 0 {
            return;
        }
        let model = if self.player_at_location(location) { NavArrow::Destination } else { NavArrow::Explorer };
        self.quest_log.borrow_mut().hint_arrow = Some(QuestArrow { quest, objective, location, model });
        self.arrow_made(crate::hint_arrow::ArrowOf::Quest);
    }

    /// `FUN_140485e90`: whether the player is within the place's radius, and its height range if it has one.
    pub(crate) fn player_at_location(&self, location: u32) -> bool {
        self.path_data.world_locations.get(&location).is_some_and(|l| l.holds(self.player_position.get()))
    }

    /// Where the quest's objective in slot `idx` leads, 0 for nowhere; `None` for one that is not open or is done
    /// (`FUN_140550c00`).
    pub(crate) fn quest_objective_location(&self, quest: u32, idx: u32) -> Option<u32> {
        if self.quest_objective_done(quest, idx as usize) || !self.quest_objective_unlocked(quest, idx) {
            return None;
        }
        let (_, o) = self.quest_objective(quest, idx)?;
        let entry = self.quest_log.borrow().active.get(&quest).copied()?;
        Some(self.objective_location(&entry, idx as usize, &o))
    }

    /// The `WorldLocation2` row the quest leads the player to, 0 for none: where an Achieved quest is turned in
    /// (`FUN_14054f710`), else the first of its objectives that has a way (`FUN_140553bd0`).
    ///
    /// An objective that is open and not complete is where 0x012C last put it, else where its quest direction
    /// ([`crate::quest_direction`]) leads, with its counter as the goals passed and its indicators as candidates.
    ///
    /// The turn-in is the first way that one of the alternative receivers' directions has, without the zones' exits,
    /// for those whose prerequisite the player meets. Without one it is where the completion's direction leads, with the
    /// receivers that had no way as candidates, else the nearest of them.
    pub fn quest_location(&self, quest: u32) -> u32 {
        self.quest_way(quest).1
    }

    /// [`Self::quest_location`] with the slot of the objective it is of, `None` for the turn-in.
    fn quest_way(&self, quest: u32) -> (Option<u32>, u32) {
        if self.player().and_then(|p| self.get(p)).is_none() {
            return (None, 0);
        }
        let data = &self.quest_data;
        let log = self.quest_log.borrow();
        let Some(row) = data.quests.get(&quest) else { return (None, 0) };
        let world = self.current_world();
        // FUN_140487750 with its last argument set: an id the table lacks is the empty object, 0.
        let way = |id: u32| if self.quest_directions.directions.contains_key(&id) { id } else { 0 };
        if quest_state(data, &log, quest) != 2 {
            let Some(entry) = log.active.get(&quest) else { return (None, 0) };
            for (idx, o) in self.open_quest_objectives(&log, quest) {
                let to = self.objective_location(entry, idx, &o);
                if to != 0 {
                    return (Some(idx as u32), to);
                }
            }
            return (None, 0);
        }
        let mut places: Vec<u32> = Some(row.receiver_location).filter(|&l| l != 0).into_iter().collect();
        for (&(place, prerequisite), &direction) in row.alt_receivers.iter().zip(&row.alt_directions) {
            if place == 0 || !self.quest_prerequisite_met(prerequisite) {
                continue;
            }
            let to = self.resolve_quest_direction(way(direction), world, 0, false, &[], false);
            if to.location != 0 {
                return (None, to.location);
            }
            places.push(place);
        }
        let to = self.resolve_quest_direction(way(row.completion_direction), world, 0, false, &places, true);
        (None, if to.location != 0 { to.location } else { self.nearest_location(world, &places) })
    }

    /// Whether the player meets a quest's prerequisite, or it has none.
    fn quest_prerequisite_met(&self, id: u32) -> bool {
        id == 0 || self.check_prerequisite(self.player().unwrap_or(0), id) == Some(true)
    }

    /// `Quest:GetDistance` (`FUN_14066a040`): how far [`Units::quest_location`] is, when it is in the player's world.
    pub fn quest_distance(&self, quest: u32) -> Option<f32> {
        if self.quest_state(quest) == 0 {
            return None;
        }
        let l = self.path_data.world_locations.get(&self.quest_location(quest))?;
        (l.world == self.current_world()).then(|| distance(self.player_position.get(), l.position))
    }

    /// The con colour of something of level `con` to the player: [`Units::level_differential`] of the player's level
    /// (`unit + 0x3c`, else `+0x38`); `None` without a player.
    pub(crate) fn colored_difficulty(&self, con: u32) -> Option<u32> {
        let player = self.player().and_then(|p| self.get(p))?;
        let level = if player.scaled_level != 0 { player.scaled_level } else { player.level };
        Some(self.level_differential(level, con))
    }

    /// `FUN_140552f50`: whether the quest has an active entry (`mgr + 0x08`).
    pub fn quest_active(&self, quest: u32) -> bool {
        self.quest_log.borrow().active.contains_key(&quest)
    }

    /// The quest's entry in the inactive map (`mgr + 0x28`, `node + 0x24`), which `FUN_140552fd0` (any),
    /// `FUN_14054f3a0` (not 7) and `FUN_14054f410` (7, Ignored) test.
    pub fn quest_inactive_state(&self, quest: u32) -> Option<u32> {
        self.quest_log.borrow().inactive.get(&quest).copied()
    }

    /// `FUN_14054f480`: whether the quest's active entry has the tracked bit (`entry + 0x44` & 2).
    pub fn quest_tracked(&self, quest: u32) -> bool {
        self.quest_log.borrow().active.get(&quest).is_some_and(|e| e.flags & ENTRY_TRACKED != 0)
    }

    /// `Quest:CanAbandon` (`FUN_140552930`): in the log (Accepted, Achieved or Botched: 1, 2, 4), unless it is not
    /// Botched and `Quest2.flags` has 0x4000, or it is Achieved and the flags have 0x8000.
    pub fn quest_can_abandon(&self, quest: u32) -> bool {
        let state = self.quest_state(quest);
        let flags = self.quest_data.quests.get(&quest).map_or(0, |r| r.flags);
        if state != 4 && (flags & 0x4000 != 0 || (state == 2 && flags & 0x8000 != 0)) {
            return false;
        }
        matches!(state, 1 | 2 | 4)
    }

    /// The active PvP quests `FUN_1405fd420` counts and `FUN_1405fd320` abandons: the active entries (`mgr + 0x08`,
    /// in ascending quest ID) with a quest object (`FUN_1405a8a40`), `Quest2.type` 3 and a state (`FUN_1405fbc40`)
    /// other than Achieved (2).
    pub fn active_pvp_quests(&self) -> Vec<u32> {
        let ids: Vec<u32> = self.quest_log.borrow().active.keys().copied().collect();
        ids.into_iter()
            .filter(|&q| self.quest_data.quests.get(&q).is_some_and(|r| r.kind == crate::quest::QUEST_TYPE_PVP))
            .filter(|&q| self.quest_state(q) != 2)
            .collect()
    }

    /// Sends 0x035A QuestAbandon for the quest when [`Self::quest_can_abandon`] holds (`Quest:Abandon`,
    /// `FUN_140665210`, and each quest of `FUN_1405fd320`). Nothing changes locally: the server answers with 0x035C.
    pub fn abandon_quest(&self, quest: u32) {
        if self.quest_can_abandon(quest) {
            self.push_request(crate::unit::ClientRequest::QuestAbandon(openstar_wire::QuestAbandon {
                quest_id: quest as u16,
            }));
        }
    }

    /// `Quest:GetEpisode` (`FUN_140668e70`): the first of the quest's episodes by ID (`quest + 0x60`), if any.
    pub fn quest_episode(&self, quest: u32) -> Option<u32> {
        self.quest_log.borrow().quest_episodes.get(&quest).and_then(|e| e.first().copied())
    }

    /// `Quest:IsOptionalForEpisode` (`FUN_140668ed0`): whether the quest's link to the episode is an
    /// `EpisodeQuest` row with flag 0x1. A quest `FUN_1407241f0` put on episode 1 has no row.
    pub fn quest_optional_for(&self, quest: u32, episode: u32) -> bool {
        let log = self.quest_log.borrow();
        if !log.quest_episodes.get(&quest).is_some_and(|e| e.contains(&episode)) {
            return false;
        }
        log.episode_quests
            .get(&episode)
            .and_then(|l| l.iter().find(|q| q.quest == quest))
            .and_then(|q| q.link)
            .is_some_and(|l| l.flags & LINK_OPTIONAL != 0)
    }

    /// `FUN_1407241f0`, which 0x035F and 0x035C run for a quest with no episode: it goes on episode 1's list.
    fn give_task_episode(&self, quest: u32) {
        let mut log = self.quest_log.borrow_mut();
        if log.quest_episodes.get(&quest).is_some_and(|e| !e.is_empty()) || !self.quest_data.episodes.contains(&TASK_EPISODE)
        {
            return;
        }
        log.quest_episodes.entry(quest).or_default().insert(TASK_EPISODE);
        log.add_to_episode(TASK_EPISODE, EpisodeQuest { quest, link: None });
    }

    /// `FUN_140552d80`: whether the quest's lowest-ID episode lets it be taken (`quests.md` §1.3.3): it does unless
    /// every required quest of the episode is completed and this quest is not one of them.
    pub(crate) fn episode_allows(&self, quest: u32) -> bool {
        let log = self.quest_log.borrow();
        let Some(&episode) = log.quest_episodes.get(&quest).and_then(|e| e.first()) else { return true };
        if self.quest_data.episode_flags.get(&episode).is_some_and(|f| f & EPISODE_TASK_ONLY != 0) {
            return true;
        }
        log.episode_quests.get(&episode).is_some_and(|list| {
            list.iter()
                .filter(|q| !q.link.is_some_and(|l| l.flags & LINK_OPTIONAL != 0))
                .any(|q| q.quest == quest || quest_state(&self.quest_data, &log, q.quest) != 3)
        })
    }

    /// `FUN_1405fbdc0`: set a quest's state, then recompute its episodes.
    pub(crate) fn set_quest_state(&self, quest: u32, state: u32, dynamic_objective: u32) {
        // `0x1405fbf98`, `0x1405fc201`: before the state is set.
        match state {
            1 => {
                self.show_tutorial(raised::QUEST_ACCEPTED);
                if !self.quest_log.borrow().active.is_empty() {
                    self.show_tutorial(raised::SECOND_QUEST);
                }
            }
            2 => self.show_achieved_tutorials(quest),
            4 => self.show_tutorial(raised::QUEST_BOTCHED),
            _ => {}
        }
        {
            let mut log = self.quest_log.borrow_mut();
            let clock = self.clock();
            if dynamic_objective != 0 {
                let has_slot = self.quest_data.quests.get(&quest).is_some_and(|r| {
                    r.objectives
                        .iter()
                        .filter_map(|id| self.quest_data.objectives.get(id))
                        .any(|o| o.kind == OBJECTIVE_DYNAMIC)
                });
                if has_slot {
                    log.dynamic.insert(quest, dynamic_objective);
                }
            }
            match state {
                0 => {
                    log.active.remove(&quest);
                    log.inactive.remove(&quest);
                    log.completed.remove(&quest);
                }
                1 | 2 => {
                    // A new entry starts tracked (`entry + 0x44` = 2, `FUN_1405fbdc0`); `FUN_1406111a0` /
                    // `FUN_140611310` set the state, and on a change to Accepted the 10 s deadline.
                    let entry = log.active.entry(quest).or_insert(ActiveQuest { flags: ENTRY_TRACKED, ..ActiveQuest::default() });
                    if entry.state != state {
                        entry.state = state;
                        if state == 1 {
                            entry.recent_until = clock.wrapping_add(RECENT_ACCEPT_MS);
                            entry.started = clock;
                            self.start_objectives(&mut log, quest, 0, |_| true);
                        }
                    }
                    log.inactive.remove(&quest);
                    log.completed.remove(&quest);
                }
                3 => {
                    log.active.remove(&quest);
                    log.inactive.remove(&quest);
                    log.completed.insert(quest);
                }
                4..=7 => {
                    log.active.remove(&quest);
                    log.inactive.insert(quest, state);
                    log.completed.remove(&quest);
                }
                _ => {}
            }
        }
        self.periodic_state_changed(quest, state);
        self.recompute_quest_episodes(quest);
    }

    /// The tutorials of a quest that is Achieved.
    fn show_achieved_tutorials(&self, quest: u32) {
        self.show_tutorial(raised::QUEST_ACHIEVED);
        if self.quest_data.quests.get(&quest).is_some_and(|r| r.flags & QUEST_COMM_RECEIVED != 0) {
            self.show_tutorial(raised::QUEST_ACHIEVED_COMM);
        }
    }

    /// Starts the timers of the quest's open objectives from slot `from` on whose present start `restart` accepts
    /// (`FUN_1406111a0`, `FUN_1405fb830`).
    fn start_objectives(&self, log: &mut QuestLog, quest: u32, from: usize, restart: impl Fn(u32) -> bool) {
        let Some(row) = self.quest_data.quests.get(&quest) else { return };
        let objs = objectives(&self.quest_data, log, quest, row);
        let open: Vec<bool> = {
            let done = |idx: usize| objective_done(log, 1, quest, idx, objs.len());
            (0..objs.len()).map(|idx| idx >= from && objective_open(&objs, idx, &done)).collect()
        };
        let clock = self.clock();
        let Some(entry) = log.active.get_mut(&quest) else { return };
        for (started, open) in entry.objective_started.iter_mut().zip(open) {
            if open && restart(*started) {
                *started = clock;
            }
        }
    }

    /// `FUN_140724100`, which 0x025E CharacterInitialize (`FUN_1403b5f80`) runs: empties the state 1..3 lists and
    /// recomputes every episode, listing none again. An episode with a required quest the character has not started
    /// reads 0 afterwards, not the 3 of one that was never computed.
    pub(crate) fn rebuild_episodes(&self) {
        let mut log = self.quest_log.borrow_mut();
        log.state_lists.iter_mut().skip(1).for_each(Vec::clear);
        let episodes: Vec<u32> = log.episode_quests.keys().copied().collect();
        for episode in episodes {
            recompute_episode(&self.quest_data, &mut log, episode);
        }
    }

    /// `FUN_140553410`: for each of the quest's episodes in ID order, `FUN_140724340` recomputes it and, when its
    /// state changed, moves it to the end of its new state's list and fires `EpisodeStateChanged`.
    fn recompute_quest_episodes(&self, quest: u32) {
        let mut changes = Vec::new();
        {
            let mut log = self.quest_log.borrow_mut();
            let episodes: Vec<u32> = log.quest_episodes.get(&quest).into_iter().flatten().copied().collect();
            for episode in episodes {
                let old = episode_state(&log, episode);
                recompute_episode(&self.quest_data, &mut log, episode);
                let new = episode_state(&log, episode);
                if old == new {
                    continue;
                }
                // FUN_140724340: off the old state's list only, onto the end of the new one's.
                if let Some(list) = log.state_lists.get_mut(old as usize) {
                    list.retain(|&e| e != episode);
                }
                if let Some(list) = log.state_lists.get_mut(new as usize) {
                    list.push(episode);
                }
                changes.push((episode, old, new));
            }
        }
        for (episode, old, new) in changes {
            self.fire(
                "EpisodeStateChanged",
                vec![EventArg::Int(i64::from(episode)), EventArg::Int(i64::from(old)), EventArg::Int(i64::from(new))],
            );
        }
    }

    /// 0x035F (`FUN_1405fb350`): clears `mgr + 0x94`, sets each completed, inactive and active quest's state
    /// (a repeatable completed quest whose record does not count for the period only joins the completed set), writes
    /// the active entries' flag words and clears their deadlines, fires `QuestInit` and sets `mgr + 0x94`. A quest
    /// `Quest2.tbl` lacks ends the handling there.
    pub(crate) fn quest_init(&self, m: &QuestInit) {
        {
            let mut log = self.quest_log.borrow_mut();
            log.initialized = false;
            log.periodic.stamp = m.periodic_reset_time;
            log.periodic.done.clear();
        }
        // Before the states, with the daily period (`0x1405fb37d`).
        self.roll_periodic_quests(1);
        let known = |id: u32| self.quest_data.quests.get(&id).copied();
        for c in &m.completed {
            let id = u32::from(c.quest_id);
            let Some(row) = known(id) else { return };
            self.give_task_episode(id);
            if row.repeat_period == 0 || c.counts_for_period {
                self.set_quest_state(id, 3, 0);
            } else {
                self.quest_log.borrow_mut().completed.insert(id);
            }
        }
        for i in &m.inactive {
            let id = u32::from(i.quest_id);
            if known(id).is_none() {
                return;
            }
            self.give_task_episode(id);
            self.set_quest_state(id, u32::from(i.state), 0);
        }
        for a in &m.active {
            let id = u32::from(a.quest_id);
            if known(id).is_none() {
                return;
            }
            self.give_task_episode(id);
            self.set_quest_state(id, u32::from(a.state), a.dynamic_objective_id);
            let limit = self.quest_data.quests.get(&id).map_or(0, |r| r.max_time);
            let limits: [u32; 6] = std::array::from_fn(|i| self.quest_objective(id, i as u32).map_or(0, |(_, o)| o.max_time));
            if let Some(entry) = self.quest_log.borrow_mut().active.get_mut(&id) {
                entry.flags = a.flags;
                entry.recent_until = 0;
                for (slot, &count) in entry.objective_counts.iter_mut().zip(&a.objective_counts) {
                    *slot = count;
                }
                // FUN_1406118a0: a timer that ran before the login goes on from what is left of it.
                let clock = self.clock();
                let restore = |started: &mut u32, limit: u32, left: u32| {
                    if limit != 0 && left != 0 {
                        *started = clock.wrapping_sub(limit).wrapping_add(left);
                    }
                };
                restore(&mut entry.started, limit, a.time_remaining_ms);
                for ((started, limit), &left) in
                    entry.objective_started.iter_mut().zip(limits).zip(&a.objective_time_remaining_ms)
                {
                    restore(started, limit, left);
                }
            }
        }
        self.withdraw_unoffered_callbacks();
        self.fire("QuestInit", Vec::new());
        self.quest_log.borrow_mut().initialized = true;
        self.documents_at.set(crate::ui_event::DocumentsAt::Last);
    }

    /// 0x0176 ContextSpellShortcut (`FUN_1403b9fb0`): adds the shortcut or removes it; one that is there already, or is
    /// not there to be removed, changes nothing. Then `AddSpellShortcut` or `RemoveSpellShortcut` `(splShortcut,
    /// eOwnerType, idOwner)`, for a quest's or an objective's new one the tutorial 0x7e, and the owner is refreshed:
    /// `PlayerPathMissionUpdate` for a path mission, `QuestStateChanged` for a quest, `QuestObjectiveUpdated` for an
    /// objective. Nothing without a player.
    pub(crate) fn context_spell_shortcut(&self, m: &ContextSpellShortcut) {
        if self.player().is_none() {
            return;
        }
        let entry = ContextSpell { spell: m.spell4_id, owner_type: m.owner_type, owner_id: m.owner_id };
        {
            let spells = &mut self.quest_log.borrow_mut().context_spells;
            if spells.contains(&entry) == m.add {
                return;
            }
            if m.add {
                spells.push(entry);
            } else {
                spells.retain(|s| *s != entry);
            }
        }
        let spell = self.spell_arg(m.spell4_id);
        if spell != EventArg::Nil {
            let name = if m.add { "AddSpellShortcut" } else { "RemoveSpellShortcut" };
            self.fire(name, vec![spell, EventArg::Int(m.owner_type.into()), EventArg::Int(m.owner_id.into())]);
        }
        if m.add && matches!(m.owner_type, 1 | 2) {
            self.show_tutorial(TUTORIAL_QUEST_SPELL);
        }
        match m.owner_type {
            0 if self.path_data.mission(m.owner_id).is_some() => {
                self.fire("PlayerPathMissionUpdate", vec![EventArg::PathMission(m.owner_id)]);
            }
            1 => self.fire_quest_state(m.owner_id, self.quest_state(m.owner_id)),
            2 => {
                if let Some((quest, index)) = self.active_objective(m.owner_id) {
                    self.fire_objective_updated(quest, index);
                }
            }
            _ => {}
        }
    }

    /// The active quest with objective `id`, and the objective's index in it.
    pub(crate) fn active_objective(&self, id: u32) -> Option<(u32, u32)> {
        let log = self.quest_log.borrow();
        log.active.keys().find_map(|&quest| {
            let ids = objective_ids(&self.quest_data, &log, quest, self.quest_data.quests.get(&quest)?);
            Some((quest, ids.iter().position(|&o| o == Some(id))? as u32))
        })
    }

    /// The `QuestObjective` id in slot `index` of `quest`.
    pub(crate) fn quest_objective_id(&self, quest: u32, index: u32) -> Option<u32> {
        let row = self.quest_data.quests.get(&quest)?;
        *objective_ids(&self.quest_data, &self.quest_log.borrow(), quest, row).get(index as usize)?
    }

    /// The shortcuts in the order of the client's tree: by spell, owner type and owner.
    pub(crate) fn context_spells(&self) -> Vec<ContextSpell> {
        let mut spells = self.quest_log.borrow().context_spells.clone();
        spells.sort_by_key(|s| (s.spell, s.owner_type, s.owner_id));
        spells
    }

    /// Whether the shortcut is a quest's or a quest objective's whose quest is in the log and not tracked
    /// (`FUN_14039b930`: `FUN_1405a8a40` or `FUN_1405a8ad0` finds the quest, `FUN_14054f480` its tracked bit). Such a
    /// spell waits behind the others when it is cast on the player or at a reticle.
    pub(crate) fn context_owner_untracked(&self, s: &ContextSpell) -> bool {
        let quest = match s.owner_type {
            1 => Some(s.owner_id),
            2 => self.active_objective(s.owner_id).map(|(quest, _)| quest),
            _ => None,
        };
        quest.is_some_and(|q| self.quest_log.borrow().active.contains_key(&q) && !self.quest_tracked(q))
    }

    /// The spell of the first shortcut the owner has (`FUN_1403ba420`), 0 for none.
    pub(crate) fn context_spell(&self, owner_type: u8, owner_id: u32) -> u32 {
        let log = self.quest_log.borrow();
        log.context_spells.iter().find(|s| s.owner_type == owner_type && s.owner_id == owner_id).map_or(0, |s| s.spell)
    }

    /// `Quest:GetSpell([nObjective])` (`FUN_140668cc0`): with an objective index, the shortcut of the quest's
    /// objective in that slot (`quest + 0x18`, [`objectives`]), none while the quest is Achieved; without one, the
    /// quest's own shortcut, none while it is Achieved unless `Quest2.flags` has 0x2000. 0 for none.
    pub fn quest_spell(&self, quest: u32, objective: Option<u32>) -> u32 {
        let Some(row) = self.quest_data.quests.get(&quest) else { return 0 };
        let achieved = self.quest_state(quest) == 2;
        match objective {
            Some(index) => {
                if achieved {
                    return 0;
                }
                let ids = objective_ids(&self.quest_data, &self.quest_log.borrow(), quest, row);
                match ids.get(index as usize) {
                    Some(&Some(id)) => self.context_spell(2, id),
                    _ => 0,
                }
            }
            None => {
                if achieved && row.flags & 0x2000 == 0 {
                    return 0;
                }
                self.context_spell(1, quest)
            }
        }
    }

    /// 0x035C (`FUN_1405fb670`): sets one quest's state; an unknown quest changes nothing. Unless the quest was
    /// Mentioned and stays so, its pending call goes ([`Units::prune_calls`]), the callbacks are checked, the
    /// communicator offers the rows under the quest and an open dialog follows. `QuestStateChanged` fires last.
    pub(crate) fn quest_state_message(&self, m: &QuestState) {
        let id = u32::from(m.quest_id);
        if !self.quest_data.quests.contains_key(&id) {
            return;
        }
        self.give_task_episode(id);
        let old = self.quest_state(id);
        self.set_quest_state(id, m.state, m.dynamic_objective_id);
        if old != m.state {
            self.announce_failure(id, m.state);
        }
        if (old, m.state) != (5, 5) {
            // `0x1405fb701`: the quest's spam may play again once it is neither accepted, completed nor mentioned.
            self.prune_calls(id, matches!(m.state, 0 | 4 | 6));
            self.withdraw_unoffered_callbacks();
            self.communicator_quest_changed(id);
            self.dialog_quest_changed(id, m.state);
        }
        // The message's own state (`0x1405fb80b`): a quest without objectives is Achieved as soon as it is accepted, but
        // is told of as Accepted first.
        self.fire_quest_state(id, m.state);
    }

    /// `QuestStateChanged(queQuest, eState, bFromPath)` (`FUN_1404261e0`, `"Qib"`), the last whether `subMissionPathType` is
    /// below 4. For a contract `ContractStateChanged(contract, eState)` (`0x1405fb788`, `"Bi"`).
    fn fire_quest_state(&self, quest: u32, state: u32) {
        self.fire_quest_event(["QuestStateChanged", "ContractStateChanged"], quest, state);
    }

    /// `QuestObjectiveUpdated(queQuest, nObjective, bFromPath)` (`FUN_140426240`, `"Qib"`), for a contract
    /// `ContractObjectiveUpdated(contract, nObjective)` (`0x1405fb8a0`, `"Bi"`).
    fn fire_objective_updated(&self, quest: u32, index: u32) {
        self.fire_quest_event(["QuestObjectiveUpdated", "ContractObjectiveUpdated"], quest, index);
    }

    /// The first event for a quest, the second for a contract.
    fn fire_quest_event(&self, [name, contract]: [&'static str; 2], quest: u32, value: u32) {
        let Some(row) = self.quest_data.quests.get(&quest) else { return };
        let value = EventArg::Int(value.into());
        if row.flags & QUEST_CONTRACT == 0 {
            self.fire(name, vec![EventArg::Quest(quest), value, EventArg::Bool(row.gates.path < 4)]);
        } else {
            self.fire(contract, vec![EventArg::Contract(quest), value]);
        }
    }

    /// Whether the quest is a contract (`Quest2.flags` 0x80000).
    pub(crate) fn is_contract(&self, quest: u32) -> bool {
        self.quest_data.quests.get(&quest).is_some_and(|r| r.flags & QUEST_CONTRACT != 0)
    }

    /// 0x0361 (`FUN_1405fb830` -> `FUN_1406115a0`): an active quest's objective counter and its completion bit, the
    /// timers of the ones that a completed objective opened, then [`Units::fire_objective_updated`]. **PROVISIONAL**: an
    /// index past the quest's objectives is ignored.
    pub(crate) fn quest_objective_progress(&self, m: &QuestObjectiveProgress) {
        let quest = u32::from(m.quest_id);
        let index = m.objective_index as usize;
        {
            let mut log = self.quest_log.borrow_mut();
            let Some(row) = self.quest_data.quests.get(&quest) else { return };
            let objective = objectives(&self.quest_data, &log, quest, row).get(index).copied();
            let (Some(objective), Some(entry)) = (objective, log.active.get_mut(&quest)) else { return };
            let Some(slot) = entry.objective_counts.get_mut(index) else { return };
            *slot = m.count;
            let bit = 1 << (index + 2);
            if objective.is_some_and(|o| self.objective_progress(&o, m.count) >= o.needed()) {
                entry.flags |= bit;
                self.start_objectives(&mut log, quest, index + 1, |started| started == 0);
            } else {
                entry.flags &= !bit;
            }
        }
        self.announce_progress(quest, m.objective_index);
        if self.quest_state(quest) == 2 {
            self.show_achieved_tutorials(quest);
        }
        self.fire_objective_updated(quest, m.objective_index);
    }

    /// `FUN_140551170`: the floater of a quest that failed (4) or was abandoned (6), its title in the text.
    fn announce_failure(&self, quest: u32, state: u32) {
        let text = match state {
            4 => FAILED_TEXT,
            6 => ABANDONED_TEXT,
            _ => return,
        };
        let (Some(row), Some(player)) = (self.quest_data.quests.get(&quest), self.player()) else { return };
        let title = self.quest_data.texts.get(&quest).map_or("", |t| t.title.as_str());
        let text = self.dialog_text(text).replacen("%s", title, 1);
        let name = if row.flags & QUEST_CONTRACT != 0 { "ContractFloater" } else { "QuestFloater" };
        self.fire(name, vec![self.unit_arg(player), EventArg::Str(text), EventArg::Quest(quest)]);
    }

    /// `FUN_1405512f0`: tells how far an objective is, unless its flag 0x8 is set: `QuestFloater(unitPlayer, strText,
    /// queQuest)` (`FUN_140430b90`, `"USQ"`), for a contract `ContractFloater` with the same (`0x1409e9544`). The text is the
    /// objective's short one with its count, its percentage (as [`Units::quest_visible_objectives`] tells them apart) or
    /// "Completed" in brackets; without a text nothing is told. **PROVISIONAL**: the sound of one without a text is
    /// played.
    fn announce_progress(&self, quest: u32, index: u32) {
        let (Some((_, o)), Some(row)) = (self.quest_objective(quest, index), self.quest_data.quests.get(&quest)) else {
            return;
        };
        if o.flags & OBJECTIVE_SILENT != 0 {
            return;
        }
        let entry = self.quest_log.borrow().active.get(&quest).copied().unwrap_or_default();
        let counter = entry.objective_counts.get(index as usize).copied().unwrap_or(0);
        let (done, needed) = (self.objective_progress(&o, counter), o.needed());
        let (progress, sound) = if done >= needed {
            let sound = match o.kind {
                5 => SOUND_COMPLETED_TYPE_5,
                _ if row.max_time > 0 => SOUND_COMPLETED_TIMED,
                _ => SOUND_COMPLETED,
            };
            (self.dialog_text(COMPLETED_TEXT), Some(sound))
        } else {
            let progress = if o.as_percentage() {
                format!("{}%", self.objective_percent(&o, counter))
            } else {
                format!("{done}/{needed}")
            };
            (progress, matches!(o.kind, 4 | 32 | 34).then_some(SOUND_PROGRESS))
        };
        if let Some(sound) = sound {
            self.play_context_sound(sound);
        }
        let Some(player) = self.player() else { return };
        let name = if row.flags & QUEST_CONTRACT != 0 { "ContractFloater" } else { "QuestFloater" };
        let text = EventArg::ObjectiveProgress { quest, index, progress };
        self.fire(name, vec![self.unit_arg(player), text, EventArg::Quest(quest)]);
    }

    /// 0x012C (`FUN_1403b9620`): where an active quest's objective is now, when that is in this world and phase. Nothing
    /// is fired.
    pub(crate) fn quest_objective_moved(&self, m: &QuestObjectiveLocationUpdate) {
        let (quest, index) = (u32::from(m.quest_id), m.objective_index);
        if !self.location_in_world(self.current_world(), m.world_location_id) || self.quest_objective(quest, index).is_none() {
            return;
        }
        if let Some(entry) = self.quest_log.borrow_mut().active.get_mut(&quest) {
            if let Some(slot) = entry.objective_locations.get_mut(index as usize) {
                *slot = m.world_location_id;
            }
        }
    }

    /// `QuestLib.GetTrackedEpisodes`'s list (`FUN_14074a270`, before its distance sort): the active episodes, in
    /// list order, with a quest (in the episode's order) that is Accepted, Achieved or Botched, not a contract, and
    /// tracked, accepted in the last 10 s, or Botched.
    pub fn tracked_episodes(&self) -> Vec<u32> {
        let log = self.quest_log.borrow();
        let clock = self.clock();
        let mut out = Vec::new();
        for &episode in &log.state_lists[2] {
            for q in log.episode_quests.get(&episode).into_iter().flatten() {
                let state = quest_state(&self.quest_data, &log, q.quest);
                if !matches!(state, 1 | 2 | 4) {
                    continue;
                }
                if self.quest_data.quests.get(&q.quest).is_some_and(|r| r.flags & QUEST_CONTRACT != 0) {
                    continue;
                }
                let entry = log.active.get(&q.quest);
                let tracked = entry.is_some_and(|e| e.flags & ENTRY_TRACKED != 0);
                let recent =
                    entry.is_some_and(|e| e.recent_until != 0 && (e.recent_until.wrapping_sub(clock) as i32) > 0);
                if tracked || recent || state == 4 {
                    out.push(episode);
                    break;
                }
            }
        }
        out
    }

    /// An episode's state (vtable `+0xc0`).
    pub fn episode_state(&self, episode: u32) -> u32 {
        episode_state(&self.quest_log.borrow(), episode)
    }

    /// Whether the quest counts as tracked (`FUN_14074a270`, `FUN_14072e210`): its active entry's tracked flag
    /// (`FUN_14054f480`, `entry + 0x44` bit 0x2), a recently-accepted deadline still ahead of the clock
    /// (`FUN_14054f4f0`, `entry + 0x48`), or state Botched.
    fn quest_counts_tracked(&self, log: &QuestLog, quest: u32, state: u32) -> bool {
        let clock = self.clock();
        let entry = log.active.get(&quest);
        entry.is_some_and(|e| e.flags & ENTRY_TRACKED != 0)
            || entry.is_some_and(|e| e.recent_until != 0 && (e.recent_until.wrapping_sub(clock) as i32) > 0)
            || state == 4
    }

    /// `FUN_1405fcb80`: sets an active quest's tracked flag, clearing its recently-accepted deadline when the flag
    /// changes, sends 0x0364 QuestTrack and fires `QuestTrackedChanged(quest, bTracked, subMissionPathType < 4)`.
    /// Nothing happens for a quest with no active entry, or when untracking one that is not tracked; tracking one
    /// that is already tracked still sends and fires.
    pub fn set_quest_tracked(&self, quest: u32, tracked: bool) {
        {
            let mut log = self.quest_log.borrow_mut();
            let Some(entry) = log.active.get_mut(&quest) else { return };
            let was = entry.flags & ENTRY_TRACKED != 0;
            if !tracked && !was {
                return;
            }
            if tracked != was {
                entry.flags ^= ENTRY_TRACKED;
                entry.recent_until = 0;
            }
        }
        self.push_request(crate::unit::ClientRequest::QuestTrack(openstar_wire::QuestTrack {
            quest_id: quest as u16,
            tracked,
        }));
        if let Some(row) = self.quest_data.quests.get(&quest) {
            let from_path = row.gates.path < 4;
            self.fire("QuestTrackedChanged", vec![EventArg::Quest(quest), EventArg::Bool(tracked), EventArg::Bool(from_path)]);
        }
    }

    /// The highlighted quest (`DAT_140c65c38`), 0 for none.
    pub fn active_quest(&self) -> u32 {
        self.quest_log.borrow().active_quest
    }

    /// `FUN_140426190`: `QuestHighlightChanged(quest, bHighlighted)` for a quest the client has a record for
    /// (`FUN_1405a8a40`), highlighted when it is the active quest.
    fn fire_highlight(&self, quest: u32) {
        if self.quest_data.quests.contains_key(&quest) {
            let on = self.active_quest() == quest;
            self.fire("QuestHighlightChanged", vec![EventArg::Quest(quest), EventArg::Bool(on)]);
        }
    }

    /// Clears the highlight (`DAT_140c65c38` and the owner string).
    fn clear_highlight(&self) {
        let mut log = self.quest_log.borrow_mut();
        log.active_quest = 0;
        log.active_owner.clear();
    }

    /// `Quest:IsActiveQuest` (`FUN_1406644b0`): the quest is tracked, the highlight's owner is `character` and the
    /// highlighted quest is this one.
    pub fn is_active_quest(&self, quest: u32, character: &str) -> bool {
        if !self.quest_tracked(quest) {
            return false;
        }
        let log = self.quest_log.borrow();
        log.active_owner == character && log.active_quest == quest
    }

    /// `Quest:SetActiveQuest(bActive)` (`FUN_1406646c0`): with `active` the quest becomes the highlight, owned by
    /// `character`; without, the highlight is cleared, but only when `character` owns it and it is this quest. A
    /// change fires `QuestHighlightChanged` for the new quest, then the old one.
    pub fn set_active_quest(&self, quest: u32, active: bool, character: &str) {
        let old = self.active_quest();
        let new = if active {
            self.quest_log.borrow_mut().active_owner = character.to_owned();
            quest
        } else {
            let log = self.quest_log.borrow();
            if log.active_owner != character || old != quest {
                return;
            }
            drop(log);
            self.quest_log.borrow_mut().active_owner.clear();
            0
        };
        self.quest_log.borrow_mut().active_quest = new;
        if old != new {
            self.fire_highlight(new);
            self.fire_highlight(old);
        }
    }

    /// `Quest:ToggleActiveQuest` (`FUN_140664ad0`): clears the highlight when `character` owns it and it is this
    /// quest, else makes this quest the highlight, owned by `character`. `QuestHighlightChanged` fires for the quest
    /// the highlight now names, so not on clearing (no record has ID 0).
    pub fn toggle_active_quest(&self, quest: u32, character: &str) {
        let owned = {
            let log = self.quest_log.borrow();
            log.active_owner == character && log.active_quest == quest
        };
        let new = if owned {
            self.clear_highlight();
            0
        } else {
            let mut log = self.quest_log.borrow_mut();
            log.active_owner = character.to_owned();
            log.active_quest = quest;
            quest
        };
        self.fire_highlight(new);
    }

    /// `Quest:SetTracked(bTracked)` (`FUN_140664c70`): untracking the highlighted quest clears the highlight when
    /// `character` owns it; then [`Units::set_quest_tracked`].
    pub fn set_tracked(&self, quest: u32, tracked: bool, character: &str) {
        if !tracked {
            let owned = {
                let log = self.quest_log.borrow();
                log.active_quest == quest && log.active_owner == character
            };
            if owned {
                self.clear_highlight();
            }
        }
        self.set_quest_tracked(quest, tracked);
    }

    /// `Quest:ToggleTracked` (`FUN_140664d80`): flips the tracked flag; when the quest is then not tracked (or has no
    /// entry) the highlight is cleared, whichever quest it names.
    pub fn toggle_tracked(&self, quest: u32) {
        self.set_quest_tracked(quest, !self.quest_tracked(quest));
        if !self.quest_tracked(quest) {
            self.clear_highlight();
        }
    }

    /// `Quest:IsImbuementQuest` (`FUN_1406643e0`): the quest is in an `ItemImbuement.tbl` row.
    pub fn is_imbuement_quest(&self, quest: u32) -> bool {
        self.quest_data.imbuement_quests.contains(&quest)
    }

    /// Episode vtable `+0xe0` (`FUN_1407887c0`): the distance from the player (`unit + 0x11e0`) to each stated
    /// quest's position, and the episode's own, the least of them (`episode + 0x30`, `FLT_MAX` when none has a
    /// position). Nothing is measured without a player; the episode is then as far as can be.
    fn episode_distances(&self, episode: u32) -> (f32, HashMap<u32, f32>) {
        let mut each = HashMap::new();
        if self.player().and_then(|p| self.get(p)).is_none() {
            return (f32::MAX, each);
        }
        let at = self.player_position.get();
        let mut least = f32::MAX;
        let quests = self.quest_log.borrow().episode_quests.get(&episode).cloned().unwrap_or_default();
        for q in quests {
            if self.quest_state(q.quest) == 0 {
                continue;
            }
            // The client does not ask here whether the location is in this world.
            let Some(l) = self.path_data.world_locations.get(&self.quest_location(q.quest)) else { continue };
            let d = distance(at, l.position);
            each.insert(q.quest, d);
            least = least.min(d);
        }
        (least, each)
    }

    /// `Episode:GetTrackedQuests(idQuestCategory, bSortByDistance)` (`FUN_14072e210`): the episode's stated quests
    /// of the category (vtable `+0xa0`, `FUN_140788910`) that count as tracked, in list order, or with
    /// `by_distance` nearest first (`FUN_140788c30`, a stable sort on the quests' distances, `LAB_1407887b0`).
    pub fn episode_tracked_quests(&self, episode: u32, category: u32, by_distance: bool) -> Vec<u32> {
        let mut quests = stated_quests(&self.quest_data, &self.quest_log.borrow(), episode, category);
        if by_distance {
            let (_, each) = self.episode_distances(episode);
            let far = |q: &u32| each.get(q).copied().unwrap_or(f32::MAX);
            quests.sort_by(|a, b| far(a).partial_cmp(&far(b)).unwrap_or(std::cmp::Ordering::Equal));
        }
        let log = self.quest_log.borrow();
        quests.retain(|&q| self.quest_counts_tracked(&log, q, quest_state(&self.quest_data, &log, q)));
        quests
    }

    /// `Episode:GetVisibleQuests(bShowCompleted, bShowOutLeveled, bSortByName, idQuestCategory)` (`FUN_14072dc90`).
    ///
    /// The floor is the player's level (`unit + 0x3c`, else `+0x38`) less 10, 0 with `show_outleveled` or no
    /// player. A story episode (not task-only, vtable `+0x60`) whose con level is below the floor lists nothing; a
    /// task-only one lists nothing unless `show_completed` or one of its stated quests is Accepted, Achieved or
    /// Botched. Then each stated quest of the category that is not inactive (or is Botched) is listed: a story
    /// episode's in list order; a task-only one's without the Completed ones (unless `show_completed`) and the ones
    /// whose `conLevel` is below the floor, each placed before the first listed quest with a higher `conLevel`, or
    /// with `sort_by_name` before the first one whose title it sorts before (UTF-16 order, `FUN_14018e220`; a quest
    /// with no title goes first).
    pub fn episode_visible_quests(
        &self,
        episode: u32,
        show_completed: bool,
        show_outleveled: bool,
        sort_by_name: bool,
        category: u32,
    ) -> Vec<u32> {
        let log = self.quest_log.borrow();
        let data = &self.quest_data;
        if !log.episode_quests.get(&episode).is_some_and(|q| !q.is_empty()) {
            return Vec::new();
        }
        let stated = stated_quests(data, &log, episode, category);
        let mut any = false;
        let mut botched = false;
        for &q in &stated {
            match quest_state(data, &log, q) {
                1 | 2 => any = true,
                4 => {
                    any = true;
                    botched = true;
                }
                _ => {}
            }
        }
        let task_only = data.episode_flags.get(&episode).is_some_and(|f| f & 0x10 != 0);
        let floor = match self.player().and_then(|p| self.get(p)) {
            Some(_) if show_outleveled => 0,
            Some(u) => (if u.scaled_level != 0 { u.scaled_level } else { u.level }) as i32 - 10,
            None => 0,
        };
        if !task_only {
            if (self.episode_con_level(episode) as i32) < floor {
                return Vec::new();
            }
        } else if !show_completed && !any && !botched {
            return Vec::new();
        }
        let title = |q: u32| data.texts.get(&q).map(|t| t.title.as_str()).unwrap_or_default();
        let con = |q: u32| data.quests.get(&q).map_or(0, |r| r.con_level);
        let mut out: Vec<u32> = Vec::new();
        for q in stated {
            let state = quest_state(data, &log, q);
            if log.inactive.contains_key(&q) && state != 4 {
                continue;
            }
            if !task_only {
                out.push(q);
                continue;
            }
            if (!show_completed && state == 3) || (!show_outleveled && (con(q) as i32) < floor) {
                continue;
            }
            let at = if sort_by_name {
                let name = title(q);
                if name.is_empty() {
                    Some(0)
                } else {
                    out.iter().position(|&o| {
                        let other = title(o);
                        !other.is_empty() && name.encode_utf16().cmp(other.encode_utf16()).is_lt()
                    })
                }
            } else {
                out.iter().position(|&o| con(q) < con(o))
            };
            out.insert(at.unwrap_or(out.len()), q);
        }
        out
    }
}

impl Units {
    /// The category's known episodes (module docs), in the order they became known.
    pub fn known_category_episodes(&self, category: u32) -> Vec<u32> {
        self.quest_log.borrow().known_episodes.get(&category).cloned().unwrap_or_default()
    }

    /// `Episode:GetAllQuests(category)` (`FUN_14072ea40`): the stated quests (vtable `+0xa0`) less the abandoned
    /// ones (state 6) whose `Quest2.flags` lack 0x4.
    pub fn episode_all_quests(&self, episode: u32, category: u32) -> Vec<u32> {
        let log = self.quest_log.borrow();
        let data = &self.quest_data;
        stated_quests(data, &log, episode, category)
            .into_iter()
            .filter(|q| quest_state(data, &log, *q) != 6 || data.quests.get(q).is_some_and(|r| r.flags & 0x4 != 0))
            .collect()
    }

    /// The episode's con level (`CEpisode + 0x14`, vtable `+0x18`), set as each quest goes on its list
    /// (`FUN_140787bd0`): the first quest's `conLevel`, then the lowest one (a 0 so far is replaced by the next). The
    /// quests of the `EpisodeQuest.tbl` rows whose episode and quest exist come first (`FUN_140723ce0`), then those no
    /// row links, which make up episode 1 (`FUN_1407241f0`; 10 for eight of them in the real client on 2026-12-29).
    pub fn episode_con_level(&self, episode: u32) -> u32 {
        let data = &self.quest_data;
        if !data.episodes.contains(&episode) {
            return 0;
        }
        let log = self.quest_log.borrow();
        let list = log.episode_quests.get(&episode).map_or(&[][..], Vec::as_slice);
        // The newest of the unlinked quests is first on the list.
        let unlinked = list.iter().rev().filter(|q| q.link.is_none()).map(|q| q.quest);
        let linked = data.episode_quests.iter().filter(|r| r.episode == episode).map(|r| r.quest);
        linked
            .chain(unlinked)
            .filter_map(|q| data.quests.get(&q))
            .fold(0, |level, q| if level == 0 { q.con_level } else { level.min(q.con_level) })
    }

    /// Episode vtable `+0x80` (`0x140787ce0`) for the player's faction: `questHubIdDominion` for 166,
    /// `questHubIdExile` for 167, 0 for any other.
    pub(crate) fn episode_hub(&self, episode: u32) -> u32 {
        let faction = self.player().and_then(|id| self.get(id)).map_or(0, |u| u.initial_faction);
        let (exile, dominion) = self.quest_data.episode_hubs.get(&episode).copied().unwrap_or_default();
        match faction {
            FACTION_DOMINION => dominion,
            FACTION_EXILE => exile,
            _ => 0,
        }
    }

    /// The `WorldZone` row of a quest hub's location (`FUN_14022bfc0` -> `FUN_14024b980` `+0x2c` ->
    /// `FUN_14024db80`), with its ID.
    fn hub_zone(&self, hub: u32) -> Option<(u32, &crate::zone::ZoneRow)> {
        let location = self.quest_data.hubs.get(&hub)?.location;
        let zone = self.path_data.world_locations.get(&location)?.zone;
        Some((zone, self.world_zones.get(&zone)?))
    }

    /// The episode's zone (vtable `+0x10`): the root of the `parentZoneId` chain of its `Episode.tbl` `worldZoneId`, 0
    /// without one (checked on the 111 episodes whose own zone has a parent against the real client on
    /// 2026-12-29). **PROVISIONAL**: the last zone there is when the chain breaks.
    fn episode_zone(&self, episode: u32) -> u32 {
        let zone = self.quest_data.episode_zones.get(&episode).copied().unwrap_or(0);
        self.root_zone(zone).unwrap_or_else(|last| last)
    }

    /// `parentZoneId` followed from `zone` to a zone with none, or as an error the last zone before one
    /// `WorldZone.tbl` lacks.
    fn root_zone(&self, mut zone: u32) -> Result<u32, u32> {
        while let Some(row) = self.world_zones.get(&zone) {
            if row.parent == 0 {
                return Ok(zone);
            }
            if !self.world_zones.contains_key(&row.parent) {
                break;
            }
            zone = row.parent;
        }
        Err(zone)
    }

    /// The root of a hub's zone chain (`FUN_140741940` / `FUN_140741800`): `parentZoneId` followed to a zone with
    /// none; `None` when the hub, its location or a zone on the way is missing.
    fn hub_root_zone(&self, hub: u32) -> Option<(u32, &crate::zone::ZoneRow)> {
        let root = self.root_zone(self.hub_zone(hub)?.0).ok()?;
        Some((root, self.world_zones.get(&root)?))
    }

    /// `QuestLib.GetAllEpisodes`' episodes (module docs).
    pub fn all_episodes(&self, completed: bool, unstarted: bool) -> Vec<u32> {
        let log = self.quest_log.borrow();
        let mut out: Vec<u32> = log.state_lists[2].iter().chain(&log.state_lists[1]).copied().collect();
        if completed {
            out.extend(&log.state_lists[3]);
        }
        if unstarted {
            let faction = self.player().and_then(|id| self.get(id)).map_or(0, |u| u.initial_faction);
            let hubs = &self.quest_data.episode_hubs;
            out.extend(log.state_lists[0].iter().copied().filter(|e| {
                let (exile, dominion) = hubs.get(e).copied().unwrap_or_default();
                match faction {
                    FACTION_DOMINION => dominion != 0,
                    FACTION_EXILE => exile != 0,
                    _ => false,
                }
            }));
        }
        out
    }

    /// The episodes the content finder walks (`FUN_140764a20`): the state lists `mgr + 0x38`, `+0x58` and `+0x68`.
    pub(crate) fn suggestable_episodes(&self) -> Vec<u32> {
        let log = self.quest_log.borrow();
        [2, 1, 0].iter().flat_map(|&s: &usize| log.state_lists[s].iter().copied()).collect()
    }

    /// The episode's quests, in its order.
    pub(crate) fn quests_of_episode(&self, episode: u32) -> Vec<u32> {
        let log = self.quest_log.borrow();
        log.episode_quests.get(&episode).map(|l| l.iter().map(|q| q.quest).collect()).unwrap_or_default()
    }

    /// The categories with a known episode (`FUN_1405a94b0`), in the client's order.
    pub fn known_quest_categories(&self) -> Vec<u32> {
        let log = self.quest_log.borrow();
        hash_set_order(log.known_episodes.iter().filter(|(_, list)| !list.is_empty()).map(|(&c, _)| c).collect())
    }
}

/// A `Game.QuestCategory`: a `QuestCategory.tbl` ID (`FUN_14069f380` pushes the category object).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaQuestCategory(pub u32);

fn category_arg(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaQuestCategory>().ok().map(|c| c.0)
}

impl UserData for LuaQuestCategory {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14069ef50: the same category.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((category_arg(&a), category_arg(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_14069f410 / FUN_14069f610: the row's `ID` and `questCategoryTypeEnum`; nothing for anything else.
        m.add_function("GetId", |_, this: Value| Ok(category_arg(&this)));
        m.add_function("GetCategoryType", |lua, this: Value| {
            let Some(id) = category_arg(&this) else { return Ok(None) };
            Ok(Some(units(lua).and_then(|u| u.quest_data.categories.get(&id).map(|r| r.kind)).unwrap_or(0)))
        });
        // FUN_14069f470: the `localizedTextIdTitle` text.
        m.add_function("GetTitle", |lua, this: Value| {
            let Some(id) = category_arg(&this) else { return Ok(None) };
            Ok(Some(units(lua).and_then(|u| u.quest_data.categories.get(&id).map(|r| r.title.clone())).unwrap_or_default()))
        });
        // FUN_14069f510: the known episodes, 1-based.
        m.add_function("GetEpisodes", |lua, this: Value| {
            let Some(id) = category_arg(&this) else { return Ok(None) };
            let t = lua.create_table()?;
            for e in units(lua).map(|u| u.known_category_episodes(id)).unwrap_or_default() {
                t.raw_push(LuaEpisode(e))?;
            }
            Ok(Some(t))
        });
    }
}

/// `QuestCategory` (preloaded, `FUN_14069f140`): `is` and the `QuestCategoryType` constants.
#[derive(Default)]
pub struct QuestCategoryLib;

impl ApiModule for QuestCategoryLib {
    fn name(&self) -> &'static str {
        "QuestCategory"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<mlua::Table> {
        let t = lua.create_table()?;
        // FUN_14069f000: whether the value is a `Game.QuestCategory`.
        t.set("is", lua.create_function(|_, v: Value| Ok(category_arg(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "QuestCategory")?;
        Ok(t)
    }
}

/// A Lua argument as a number, a numeric string converted, else 0 (`FUN_14005ac80`).
pub(crate) fn number_arg(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64 as u32),
        _ => 0,
    }
}

/// A `Game.Episode`: the `Episode.tbl` ID of a `CEpisode` (`FUN_14072d5b0` pushes the pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaEpisode(pub u32);

fn episode_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaEpisode>().ok().map(|e| e.0)
}

impl UserData for LuaEpisode {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14072d0a0: both episodes with the same ID (vtable `+0x08`).
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((episode_of(&a), episode_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_14072d640: the ID (vtable `+0x08`, the `Episode.tbl` row's `ID`); nothing for anything else.
        m.add_function("GetId", |_, this: Value| Ok(episode_of(&this)));
        // FUN_14072d6a0: the state (vtable `+0xc0`).
        m.add_function("GetState", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            Ok(Some(units(lua).map_or(3, |u| u.episode_state(id))))
        });
        // FUN_14072ec40 / FUN_14072eca0 / FUN_14072ed00: the row's `flags` (`+0x10`) bit 0x20, 0x40 and 0x80 (vtable
        // `+0x68` / `+0x70` / `+0x78`); false for anything but an episode.
        // FUN_14072ea40: argument 2 as a number (a numeric string converts), else 0 for every category.
        m.add_function("GetAllQuests", |lua, (this, category): (Value, Value)| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            let category = number_arg(&category);
            let t = lua.create_table()?;
            for q in units(lua).map(|u| u.episode_all_quests(id, category)).unwrap_or_default() {
                t.raw_push(crate::quest::LuaQuest(q))?;
            }
            Ok(Some(t))
        });
        // FUN_14072d700 / FUN_14072d790 / FUN_14072d8c0: the name, briefing and end summary texts (vtable `+0x28` /
        // `+0x30` / `+0x38`), the last two through the text formatter with no arguments (`FUN_1400b7090`).
        for (name, formatted, pick) in [
            ("GetTitle", false, (|t: &EpisodeText| t.name.clone()) as fn(&EpisodeText) -> String),
            ("GetDesc", true, |t| t.briefing.clone()),
            ("GetSummary", true, |t| t.end_summary.clone()),
        ] {
            m.add_function(name, move |lua, this: Value| {
                let Some(id) = episode_of(&this) else { return Ok(None) };
                let text = units(lua).and_then(|u| u.quest_data.episode_texts.get(&id).map(pick)).unwrap_or_default();
                Ok(Some(if formatted { crate::spell_tokens::format(lua, &text, &[]) } else { text }))
            });
        }
        // FUN_14072db10: the row's `flags` bit 0x10 (vtable `+0x60`).
        m.add_function("IsTaskOnly", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(false) };
            Ok(units(lua).is_some_and(|u| u.quest_data.episode_flags.get(&id).is_some_and(|f| f & 0x10 != 0)))
        });
        // FUN_14072e500: `{nTotal, nCompleted}` over the category's quests (argument 2 as in `GetAllQuests`).
        m.add_function("GetProgress", |lua, (this, category): (Value, Value)| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            let (total, completed) = units(lua).map_or((0, 0), |u| u.episode_progress(id, number_arg(&category)));
            let t = lua.create_table()?;
            t.set("nTotal", total)?;
            t.set("nCompleted", completed)?;
            Ok(Some(t))
        });
        for (name, bit) in [("IsWorldStory", 0x20u32), ("IsZoneStory", 0x40), ("IsRegionalStory", 0x80)] {
            m.add_function(name, move |lua, this: Value| {
                let Some(id) = episode_of(&this) else { return Ok(false) };
                Ok(units(lua).is_some_and(|u| u.quest_data.episode_flags.get(&id).is_some_and(|f| f & bit != 0)))
            });
        }
        // FUN_14072d9f0: the con level (vtable `+0x18`); nothing for anything but an episode.
        m.add_function("GetConLevel", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            Ok(Some(units(lua).map_or(0, |u| u.episode_con_level(id))))
        });
        // FUN_14072da50: the level differential (`DAT_140c65a10` vtable `+0x10`) of the player's level
        // (`unit + 0x3c`, else `+0x38`) against the con level; nil without a player.
        m.add_function("GetColoredDifficulty", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            Ok(units(lua).and_then(|u| u.colored_difficulty(u.episode_con_level(id))))
        });
        // FUN_14072db70 / FUN_14072dbd0: the zone (vtable `+0x10`) and its name, "" for a zone without a row.
        m.add_function("GetZoneId", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            Ok(Some(units(lua).map_or(0, |u| u.episode_zone(id))))
        });
        m.add_function("GetZoneName", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            let name = units(lua).and_then(|u| u.world_zones.get(&u.episode_zone(id)).map(|z| z.name.clone()));
            Ok(Some(name.unwrap_or_default()))
        });
        // FUN_14072e480: the quest with the ID in argument 2, when it is the episode's (vtable `+0x88`); else nothing.
        m.add_function("GetQuest", |lua, (this, quest): (Value, Value)| {
            let (Some(id), quest) = (episode_of(&this), number_arg(&quest)) else { return Ok(None) };
            let own = units(lua).is_some_and(|u| u.quests_of_episode(id).contains(&quest));
            Ok(own.then_some(crate::quest::LuaQuest(quest)))
        });
        // FUN_14072e930: a table of the categories on a list of the episode's (`+0x38`, vtable `+0xd0`), which is always
        // empty: the constructor (`FUN_140787970`) makes it so, and neither putting a quest on the episode
        // (`FUN_140787bd0`) nor recomputing it (`FUN_140787d10`) touches it. The real client gave an empty table for each
        // of the 122 episodes asked (2026-12-29).
        m.add_function("GetCategories", |lua, this: Value| episode_of(&this).map(|_| lua.create_table()).transpose());
        // FUN_14072ed60: the hub for the player's faction (vtable `+0x80`) when `QuestHub.tbl` has it, else nil.
        m.add_function("GetHub", |lua, this: Value| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            let Some(u) = units(lua) else { return Ok(None) };
            let hub = u.episode_hub(id);
            Ok(u.quest_data.hubs.contains_key(&hub).then_some(LuaQuestHub(hub)))
        });
        // FUN_14072e210: argument 2 as a number (a numeric string converts), else 0 for every category; argument 3
        // truthy sorts nearest first. An episode with no quests (vtable `+0xa8`) gives an empty table.
        m.add_function("GetTrackedQuests", |lua, (this, category, by_distance): (Value, Value, Value)| {
            let Some(id) = episode_of(&this) else { return Ok(None) };
            let t = lua.create_table()?;
            let quests = units(lua).map(|u| u.episode_tracked_quests(id, number_arg(&category), truthy(&by_distance)));
            for q in quests.unwrap_or_default() {
                t.raw_push(crate::quest::LuaQuest(q))?;
            }
            Ok(Some(t))
        });
        // FUN_14072dc90: arguments 2..4 as booleans, argument 5 as the category (`FUN_1400584e0`).
        m.add_function(
            "GetVisibleQuests",
            |lua, (this, completed, outleveled, by_name, category): (Value, Value, Value, Value, Value)| {
                let Some(id) = episode_of(&this) else { return Ok(None) };
                let t = lua.create_table()?;
                let quests = units(lua).map(|u| {
                    u.episode_visible_quests(
                        id,
                        truthy(&completed),
                        truthy(&outleveled),
                        truthy(&by_name),
                        number_arg(&category),
                    )
                });
                for q in quests.unwrap_or_default() {
                    t.raw_push(crate::quest::LuaQuest(q))?;
                }
                Ok(Some(t))
            },
        );
    }
}

/// A `Game.QuestHub` (`FUN_14072ed60`): `+0x08` the `QuestHub.tbl` ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaQuestHub(pub u32);

fn hub_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaQuestHub>().ok().map(|h| h.0)
}

impl UserData for LuaQuestHub {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140741360: both hubs with the same ID.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((hub_of(&a), hub_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_140741750: the row's `localizedTextIdName` text; nil without the row.
        m.add_function("GetName", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            Ok(hub_of(&this).and_then(|h| u.quest_data.hubs.get(&h)).map(|r| r.name.clone()))
        });
        // FUN_140741a40: the name of the location's `worldZoneId` zone; nil without one.
        m.add_function("GetSubZoneName", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            Ok(hub_of(&this).and_then(|h| u.hub_zone(h)).map(|(_, z)| z.name.clone()))
        });
        // FUN_140741800: the name of the root of that zone's `parentZoneId` chain; nil when it breaks.
        m.add_function("GetWorldZoneName", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            Ok(hub_of(&this).and_then(|h| u.hub_root_zone(h)).map(|(_, z)| z.name.clone()))
        });
        // FUN_140741940: that root's ID; 0 when the chain breaks, nil without the hub's row.
        m.add_function("GetWorldZoneId", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some(h) = hub_of(&this).filter(|h| u.quest_data.hubs.contains_key(h)) else { return Ok(None) };
            Ok(Some(u.hub_root_zone(h).map_or(0, |(id, _)| id)))
        });
        // FUN_140741c40: `{ x, y, z }` from the location's `position0..2` (zeros without the location); nil without
        // the hub's row.
        m.add_function("GetLocation", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            hub_of(&this).filter(|h| u.quest_data.hubs.contains_key(h)).map(|h| hub_location(lua, &u, h)).transpose()
        });
        // FUN_140741b30: a map zone from the map zone search (`FUN_140448be0`, `DAT_140c658f8`). `SuggestedContent.lua`
        // and `MatchMaker.lua` pass it to `GameLib.SetNavPoint` as its map zone id. **PROVISIONAL**: that the search
        // runs at the hub's location, in its world and zone, and 0 when it finds none.
        m.add_function("GetSubZoneId", |lua, this: Value| {
            let Some(u) = units(lua) else { return Ok(None) };
            let Some(hub) = hub_of(&this).and_then(|h| u.quest_data.hubs.get(&h)) else { return Ok(None) };
            Ok(Some(u.location_map_zone(hub.location)))
        });
    }
}

/// A hub's position as `{ x, y, z }`, zeros without its location.
pub(crate) fn hub_location(lua: &Lua, u: &Units, hub: u32) -> mlua::Result<mlua::Table> {
    let location = u.quest_data.hubs.get(&hub).and_then(|h| u.path_data.world_locations.get(&h.location));
    let [x, y, z] = location.map_or([0.0; 3], |l| l.position);
    lua.create_table_from([("x", x), ("y", y), ("z", z)])
}

/// A Lua value as the client's boolean test (`nil` and `false` are false).
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// `QuestLib.GetTrackedEpisodes([bByDistance])` (`FUN_14074a270`): the tracked episodes, 1-based. With a truthy
/// argument each one's distance is measured (vtable `+0xe0`, `FUN_1407887c0`) and the list sorted nearest first
/// (`FUN_14074a9f0`, a stable list sort on vtable `+0xd8`, `FUN_14074a230`).
fn get_tracked_episodes(lua: &Lua, args: MultiValue) -> mlua::Result<mlua::Table> {
    let by_distance = args.front().is_some_and(truthy);
    let mut episodes = units(lua).map(|u| u.tracked_episodes()).unwrap_or_default();
    if by_distance {
        if let Some(u) = units(lua) {
            let far: HashMap<u32, f32> = episodes.iter().map(|&e| (e, u.episode_distances(e).0)).collect();
            episodes.sort_by(|a, b| far[a].partial_cmp(&far[b]).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
    let t = lua.create_table()?;
    for e in episodes {
        t.raw_push(LuaEpisode(e))?;
    }
    Ok(t)
}

/// `QuestLib` (preloaded, `FUN_14074a9c0`): the episode and category getters, the counts, `IsInitialized` and the PvP
/// quest natives so far.
#[derive(Default)]
pub struct QuestLogLib;

impl ApiModule for QuestLogLib {
    fn name(&self) -> &'static str {
        "QuestLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<mlua::Table> {
        let t = lua.create_table()?;
        t.set("GetTrackedEpisodes", lua.create_function(get_tracked_episodes)?)?;
        // FUN_140749e10: the episode with that `Episode.tbl` ID (`FUN_1407242b0`, the manager's map by ID) when its
        // state (vtable `+0xc0`) is not 0; otherwise the client returns no value, given here as nil.
        t.set(
            "GetEpisode",
            lua.create_function(|lua, id: Value| {
                let id = match id {
                    Value::Integer(i) => i as u32,
                    Value::Number(n) => n as i64 as u32,
                    _ => 0,
                };
                let found = units(lua)
                    .is_some_and(|u| u.quest_data.episodes.contains(&id) && u.episode_state(id) != 0);
                Ok(found.then_some(LuaEpisode(id)))
            })?,
        )?;
        // FUN_140749e70 (module docs).
        t.set(
            "GetAllEpisodes",
            lua.create_function(|lua, (completed, unstarted): (Value, Value)| {
                let truthy = |v: &Value| !matches!(v, Value::Nil | Value::Boolean(false));
                let t = lua.create_table()?;
                for e in units(lua).map(|u| u.all_episodes(truthy(&completed), truthy(&unstarted))).unwrap_or_default() {
                    t.raw_push(LuaEpisode(e))?;
                }
                Ok(t)
            })?,
        )?;
        // FUN_14074a7e0: the known categories, 1-based (module docs).
        t.set(
            "GetKnownCategories",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                for c in units(lua).map(|u| u.known_quest_categories()).unwrap_or_default() {
                    t.raw_push(LuaQuestCategory(c))?;
                }
                Ok(t)
            })?,
        )?;
        // FUN_14074a750 -> FUN_1405fc730: the active quest (`mgr + 0x08`, by ID) at a place counted from 0, contracts among
        // them; no value past the last one, before the first or for one without a `Quest2` row, given here as nil. A
        // fraction is rounded down (`FUN_1400f26a0`). PROVISIONAL: 0 without an argument.
        t.set(
            "GetQuest",
            lua.create_function(|lua, at: Option<f64>| {
                let at = at.unwrap_or(0.0).floor();
                let Some(u) = units(lua).filter(|_| at >= 0.0) else { return Ok(None) };
                let quest = u.quest_log.borrow().active.keys().nth(at as usize).copied();
                Ok(quest.filter(|&q| u.quest_known(q)).map(crate::quest::LuaQuest))
            })?,
        )?;
        // 0x140749de0: `mgr + 0x94`, set once 0x035F has been handled; false without a store.
        t.set(
            "IsInitialized",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.quest_log.borrow().initialized)))?,
        )?;
        // FUN_14074a670 -> FUN_1405fc680: the active quests with a `Quest2` row that are not contracts.
        t.set(
            "GetCount",
            lua.create_function(|lua, ()| {
                Ok(units(lua).map_or(0, |u| {
                    let log = u.quest_log.borrow();
                    let rows = &u.quest_data.quests;
                    log.active.keys().filter(|id| rows.get(id).is_some_and(|r| r.flags & QUEST_CONTRACT == 0)).count()
                }))
            })?,
        )?;
        // FUN_14074a700: `GameFormula` row 655's `dataint0`, 40 without the row.
        t.set(
            "GetMaxCount",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(QUEST_MAX_FALLBACK, |u| u.formulas().int(QUEST_MAX_FORMULA, 0, QUEST_MAX_FALLBACK))))?,
        )?;
        // FUN_14074a980 -> FUN_1405fd420: how many active PvP quests are not Achieved (`Units::active_pvp_quests`).
        t.set(
            "GetActivePvPQuestCount",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.active_pvp_quests().len())))?,
        )?;
        // FUN_14074a960 -> FUN_1405fd320: 0x035A for each of those quests that can be abandoned, one message each in
        // ascending quest ID. No local change, no event, no results.
        t.set(
            "AbandonAllPvPQuests",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    for q in u.active_pvp_quests() {
                        u.abandon_quest(q);
                    }
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "QuestLib")?;
        Ok(t)
    }
}

/// `GameFormula.tbl` row whose `dataint0` is the quest log's size (`QuestLib.GetMaxCount`, `0x28f`).
const QUEST_MAX_FORMULA: u32 = 655;
/// The size without that row (`FUN_14074a700`).
const QUEST_MAX_FALLBACK: u32 = 40;

/// `Episode` (preloaded, `FUN_14072d2a0`): `is` alone.
#[derive(Default)]
pub struct EpisodeLib;

impl ApiModule for EpisodeLib {
    fn name(&self) -> &'static str {
        "Episode"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<mlua::Table> {
        let t = lua.create_table()?;
        // FUN_14072d160: whether the value is a `Game.Episode`.
        t.set("is", lua.create_function(|_, v: Value| Ok(episode_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "Episode")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn known_categories_come_out_as_the_clients_hash_set_has_them() {
        // `QuestLib.GetKnownCategories` in the real client on 2026-12-29.
        let order = [53, 60, 65, 77, 33, 45, 48, 49, 50, 52];
        let mut ids = order.to_vec();
        ids.sort_unstable();
        assert_eq!(super::hash_set_order(ids), order);
    }
}
