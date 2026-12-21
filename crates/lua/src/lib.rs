//! Lua scripting host for the WildStar UI addons.
//!
//! The real client embeds Lua and exposes a native API (`Apollo`, `Window`,
//! `GameLib`, `CharacterScreenLib`, ...) that the shipped UI addons call. This
//! crate hosts that interpreter: it owns the Lua state, installs the native
//! libraries ([`ApiModule`]) and runs addon source.
//!
//! The client embeds stock Lua 5.1.4 (`docs/LUA_API.md` section 1); mlua's `lua51`
//! feature (5.1.5, a bug-fix release) matches. The library set is reproduced in
//! [`stdlib`](crate::stdlib).
//!
//! Like `protocol` and `vfs`, this crate has no networking or GPU dependencies:
//! modules that need game state receive it from the client.

pub mod ability;
pub mod account_inventory;
pub mod innate;
pub mod prerequisite;
pub mod account_item;
pub mod entitlement;
pub mod confirm;
pub mod escape;
pub mod targeting;
pub mod buff;
pub mod addon;
mod apollo;
pub mod cast;
pub mod cluster;
pub mod catalog;
pub mod combat_floater;
pub mod combat_log;
pub mod combat_state;
pub mod death;
pub mod disposition;
pub mod dialog;
pub mod group;
pub mod matching;
pub mod pvp_rating;
pub mod public_event;
pub mod storefront;
pub mod alienfx;
pub mod sound;
pub mod callouts;
pub mod interface;
pub mod ability_book;
pub mod action_set;
pub mod action_bar;
pub mod character_flags;
pub mod cvars;
pub mod player_info;
pub mod preference;
pub mod recall;
pub mod repair;
pub mod reputation;
pub mod duel;
pub mod shortcut;
pub mod taxi;
pub mod game_command;
pub mod gc_bar;
pub mod user_text;
pub mod spell_tokens;
pub mod weasel;
pub mod vehicle;
pub mod tooltip;
pub mod housing;
pub mod collectibles;
pub mod challenge;
pub mod credd;
pub mod decor;
pub mod contracts;
pub mod crafting;
pub mod runecrafting;
pub mod tradeskill;
pub mod datacube;
pub mod galactic_archive;
pub mod window_class;
pub mod achievement;
pub mod character_title;
pub mod csi;
pub mod marketplace;
pub mod friendship;
pub mod commodity_order;
pub mod incident_report;
pub mod communicator;
pub mod customer_survey;
pub mod hazard;
pub mod leaderboard;
pub mod macros;
pub mod chat;
pub mod chat_inbound;
pub mod chat_text;
pub mod word_filter;
pub mod costume;
pub mod guild;
pub mod resource_conversion;
pub mod reward_track;
pub mod mail;
pub mod settler_hub;
pub mod soldier_event;
mod stored;
pub mod live_event;
pub mod content_finder;
pub mod tutorial;
mod gamelib;
pub mod generic_unlock;
pub mod item;
pub mod item_tooltip;
pub mod money;
mod ccolor;
mod color;
mod error;
mod generated;
mod host;
pub mod ingame;
pub mod options;
mod module;
pub mod level_up;
pub mod reward_rotation;
pub mod wall_clock;
pub mod zone;
pub mod zone_completion;
pub mod world_state;
pub mod input_dispatch;
pub mod keybinding;
pub mod map_zone;
pub mod path_episode;
pub mod quest_direction;
pub mod quest_log;
pub mod path;
pub mod pet;
pub mod primal_matrix;
mod pregame;
pub mod quest;
pub mod profiler;
mod runtime;
pub mod saved_data;
mod stdlib;
mod spell_lib;
pub mod spell_threshold;
mod stub;
mod trading;
pub mod unit;
mod unit_identity;
pub mod unit_property;
mod unit_lib;
mod unit_stats;
mod unit_sync;
pub mod unit_tooltip;
pub mod ui_event;
mod vector;
pub mod window;
mod window_methods;
pub mod bug_report;
pub mod reward_property;
pub mod loot;
pub mod game_exit;
pub mod daily_login;
pub mod privilege;
pub mod target_marker;
pub mod dye;
pub mod relationship;
pub mod xp;

pub use addon::{AddonSource, AddonsXml, LoadContext, Toc};
pub use apollo::{Apollo, ApolloTimerLib, NavTextAnchor};
pub use color::{ApolloColor, ApolloColorLib};
pub use error::{Error, Result};
pub use host::{addon_status, new_console_variables, AddonRecord, AddonStatus, CVar, ConsoleVariables, KeyMods, LinkedTable};
pub use module::ApiModule;
pub use pregame::{PreGameLib, PreGameRequest};
pub use stub::stub_object;
pub use ccolor::CColorLib;
pub use vector::Vector3Lib;
pub use profiler::{AddonStats, FrameSample, Profiler, ProfilerConfig};
pub use runtime::{AddonEntry, LuaRuntime, SavedFile};
pub use saved_data::{SaveIdentity, SaveLevel};
pub use ability::{Ability, AmpCategory, AmpCategoryData, AmpData, AmpRow, AmpTable};
pub use buff::{Buff, LuaSpell};
pub use combat_state::Cooldown;
pub use death::{rez_type, DeathState};
pub use gamelib::{GameInfo, GameLib};
pub use item::{Item2Row, ItemData, ItemDef, ItemInstance, ItemKindRow, ItemLib, LuaItem};
pub use money::{CurrencyData, CurrencyRow, Money, MoneyLib, Wallet};
pub use cast::{Cast, CastEffect, CastState, CastTarget, CombatEvent};
pub use ui_event::{CastResultRow, CcStateNames, EventArg, UiEvent};
pub use unit::{stat, ClientRequest, LuaUnit, UnitState, Units};
pub use unit_sync::creature_id as registered_creature_id;
pub use path_episode::PathEpisodeLib;
pub use quest_log::{EpisodeLib, QuestCategoryLib, QuestLogLib};
pub use trading::{P2PTradingLib, PathMissionLib, Trade};
pub use spell_lib::SpellLib;
pub use combat_floater::CombatFloaterLib;
pub use dialog::DialogSysLib;
pub use account_item::AccountItemLib;
pub use account_inventory::{AccountItemRow, AccountItemTables, EntitlementRow};
pub use path::PlayerPathLib;
pub use group::GroupLib;
pub use matching::{MatchMakingLib, MatchingGameLib, PenalizedParty, SurrenderCooldown};
pub use public_event::{PublicEventLib, PublicEventsLib};
pub use storefront::StorefrontLib;
pub use ability_book::AbilityBookLib;
pub use action_set::ActionSetLib;
pub use challenge::{ChallengesLib, ChallengesTypeLib};
pub use credd::{CreddExchangeLib, CreddOrder, LuaCreddOrder};
pub use decor::LuaDecor;
pub use contracts::ContractsLib;
pub use crafting::CraftingLib;
pub use datacube::DatacubeLib;
pub use galactic_archive::{GalacticArchiveArticleLib, GalacticArchiveEntryLib};
pub use achievement::{Achievement, AchievementCategoryRow, AchievementRow, AchievementsLib};
pub use character_title::{CharacterTitleLib, TitleRow};
pub use csi::CsisLib;
pub use marketplace::MarketplaceLib;
pub use friendship::FriendshipLib;
pub use communicator::CommunicatorLib;
pub use customer_survey::{CustomerSurveyLib, CustomerSurveyTypeLib};
pub use hazard::HazardsLib;
pub use leaderboard::LeaderboardLib;
pub use macros::MacrosLib;
pub use chat::ChatSystemLib;
pub use costume::{CostumeLib, CostumesLib};
pub use guild::{GuildLib, GuildTypeLib};
pub use reward_track::{RewardTrackLib, RewardTrackTypeLib};
pub use mail::MailSystemLib;
pub use live_event::LiveEventsLib;
pub use content_finder::{ContentFinderLib, MatchMakingEntryLib};
pub use tooltip::TooltipLib;
pub use housing::HousingLib;
pub use collectibles::{
    CollectiblesLib, LuaPetCustomization, LuaPetFlair, MountData, MountEffect, PetCustomizationLib, PetFlairRow,
    PetFlairs,
};
pub use alienfx::AlienFxLib;
pub use sound::{SoundLib, SoundRequest};
pub use unit_identity::UNKNOWN_NAME_TEXT;
pub use catalog::CatalogLib;
pub use quest::{LuaQuest, QuestLib};
pub use unit_lib::{class_vital_names, UnitLib, CLASS_RESOURCES};
pub use window::{UiHost, WindowLib, WindowLocation, WindowLocationLib, Wnd, XmlDoc, XmlDocLib};

/// Re-exported: the window system the `Window` API drives.
pub use openstar_ui;

/// Re-exported: the combat formulas the `Unit` stat methods compute with.
pub use openstar_rules;
pub use openstar_wire;

/// Re-exported so API modules can be written without a direct `mlua` dependency.
pub use mlua;
