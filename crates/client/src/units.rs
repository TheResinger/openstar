//! The client's unit store ([`Units`]) built from the game data: the `GameFormula.tbl` rows the combat formulas read
//! and the `UnitProperty2.tbl` defaults new units start from. The world session feeds it the server's unit messages
//! (`Units::apply`) and the Lua `Unit` class reads it. `Spell4.tbl`, `Spell4Base.tbl` and `Spell4TargetMechanics.tbl`
//! give the cast and buff rules, `Spell4Effects.tbl` the effects' durations and `en-US.bin` the spells' texts,
//! `Creature2.tbl` the creatures that tag openly, and with `CreatureLevel.tbl`, `Creature2ArcheType.tbl`,
//! `Creature2Difficulty.tbl`, `Creature2Tier.tbl` and `Creature2OverrideProperties.tbl` the base properties of each
//! creature (`spec/rules/creature-stats.md`). `CCStates.tbl` and `Spell4CastResult.tbl` name the crowd-control
//! states and cast results the combat events show. The values in the spells' texts come from these and the tables of
//! [`TooltipData`].

use openstar_lua::openstar_rules::cast_rules::{CastRuleTable, CastRuleTables};
use openstar_lua::openstar_rules::dash::KnockdownLockouts;
use openstar_lua::openstar_rules::forced_move::ForcedMoves;
use openstar_lua::openstar_rules::screen_effect::SpellScreenEffects;
use openstar_lua::openstar_rules::CcFlags;
use openstar_lua::openstar_rules::{
    tooltip_data::{effect_ids, TooltipData, TooltipTbls},
    CreatureStats, CreatureTables, EffectTimings, Factions, Formulas, SpellCasts, UnitProperties,
};
use openstar_lua::{CastResultRow, CcStateNames, CurrencyData, CurrencyRow, Item2Row, ItemData, ItemKindRow, Units};
use openstar_tables::format::{ColType, Tbl};
use openstar_vfs::FileSystem;
use std::collections::{BTreeMap, HashMap};

const GAME_FORMULA: &str = "ClientData://DB/GameFormula.tbl";
const UNIT_PROPERTY: &str = "ClientData://DB/UnitProperty2.tbl";
const SPELL4: &str = "ClientData://DB/Spell4.tbl";
const SPELL4_BASE: &str = "ClientData://DB/Spell4Base.tbl";
const SPELL4_TARGET_MECHANICS: &str = "ClientData://DB/Spell4TargetMechanics.tbl";
const SPELL4_EFFECTS: &str = "ClientData://DB/Spell4Effects.tbl";
const SPELL4_THRESHOLDS: &str = "ClientData://DB/Spell4Thresholds.tbl";
const SPELL_COOL_DOWN: &str = "ClientData://DB/SpellCoolDown.tbl";
/// What the values in the spells' texts read ([`openstar_lua::openstar_rules::tooltip_data`]).
const SPELL4_AOE: &str = "ClientData://DB/Spell4AoeTargetConstraints.tbl";
const SPELL4_STACK_GROUP: &str = "ClientData://DB/Spell4StackGroup.tbl";
const SPELL_PHASE: &str = "ClientData://DB/SpellPhase.tbl";
const SPELL4_CONDITIONS: &str = "ClientData://DB/Spell4Conditions.tbl";
const SPELL4_CC_CONDITIONS: &str = "ClientData://DB/Spell4CCConditions.tbl";
const SPELL4_VALID_TARGETS: &str = "ClientData://DB/Spell4ValidTargets.tbl";
const SPELL4_RUNNER: &str = "ClientData://DB/Spell4Runner.tbl";
const SPELL4_GROUP_LIST: &str = "ClientData://DB/Spell4GroupList.tbl";
const CC_STATE_DATA: &str = "ClientData://DB/CCStateAdditionalData.tbl";
const SPELL4_MODIFICATION: &str = "ClientData://DB/Spell4Modification.tbl";
const SPELL4_EFFECT_MODIFICATION: &str = "ClientData://DB/Spell4EffectModification.tbl";
const SPELL_LEVEL: &str = "ClientData://DB/SpellLevel.tbl";
const SPELL4_TIER_REQUIREMENTS: &str = "ClientData://DB/Spell4TierRequirements.tbl";
const DISPLAY_INFO: &str = "ClientData://DB/Creature2DisplayInfo.tbl";
const XP_PER_LEVEL: &str = "ClientData://DB/XpPerLevel.tbl";
const SPELL4_SERVICE_TOKEN_COST: &str = "ClientData://DB/Spell4ServiceTokenCost.tbl";
const CREATURE2: &str = "ClientData://DB/Creature2.tbl";
const CREATURE_LEVEL: &str = "ClientData://DB/CreatureLevel.tbl";
const ARCHETYPE: &str = "ClientData://DB/Creature2ArcheType.tbl";
const DIFFICULTY: &str = "ClientData://DB/Creature2Difficulty.tbl";
const TIER: &str = "ClientData://DB/Creature2Tier.tbl";
const OVERRIDES: &str = "ClientData://DB/Creature2OverrideProperties.tbl";
const CURRENCY_TYPE: &str = "ClientData://DB/CurrencyType.tbl";
const ACCOUNT_CURRENCY_TYPE: &str = "ClientData://DB/AccountCurrencyType.tbl";
const LANGUAGE: &str = "ClientDataEN://en-US.bin";
const CC_STATES: &str = "ClientData://DB/CCStates.tbl";
const SPELL4_CAST_RESULT: &str = "ClientData://DB/Spell4CastResult.tbl";
const CLIENT_SIDE_INTERACTION: &str = "ClientData://DB/ClientSideInteraction.tbl";
const VITAL: &str = "ClientData://DB/Vital.tbl";
const PATH_LEVEL: &str = "ClientData://DB/PathLevel.tbl";
const ICON_SPRITES: &str = "ClientData://UI/Assets/Docs/Sprites/IconSprites.xml";
const PET_FLAIR: &str = "ClientData://DB/PetFlair.tbl";
const SCANBOT_PROFILE: &str = "ClientData://DB/PathScientistScanBotProfile.tbl";
const PATH_EPISODE: &str = "ClientData://DB/PathEpisode.tbl";
const PATH_MISSION: &str = "ClientData://DB/PathMission.tbl";
const QUEST2: &str = "ClientData://DB/Quest2.tbl";
const QUEST_OBJECTIVE: &str = "ClientData://DB/QuestObjective.tbl";
const TARGET_GROUP: &str = "ClientData://DB/TargetGroup.tbl";
const QUEST2_REWARD: &str = "ClientData://DB/Quest2Reward.tbl";
const ITEM_IMBUEMENT: &str = "ClientData://DB/ItemImbuement.tbl";
const QUEST2_DIFFICULTY: &str = "ClientData://DB/Quest2Difficulty.tbl";
const LEVEL_DIFFERENTIAL: &str = "ClientData://DB/LevelDifferentialAttribute.tbl";
const EPISODE: &str = "ClientData://DB/Episode.tbl";
const EPISODE_QUEST: &str = "ClientData://DB/EpisodeQuest.tbl";
const PERIODIC_QUEST_GROUP: &str = "ClientData://DB/PeriodicQuestGroup.tbl";
const PERIODIC_QUEST_SET: &str = "ClientData://DB/PeriodicQuestSet.tbl";
const PERIODIC_QUEST_SET_CATEGORY: &str = "ClientData://DB/PeriodicQuestSetCategory.tbl";
const QUEST_CATEGORY: &str = "ClientData://DB/QuestCategory.tbl";
const LEVEL_UP_UNLOCK: &str = "ClientData://DB/LevelUpUnlock.tbl";
const LEVEL_UP_UNLOCK_TYPE: &str = "ClientData://DB/LevelUpUnlockType.tbl";
const BIND_POINT: &str = "ClientData://DB/BindPoint.tbl";
const HAZARD: &str = "ClientData://DB/Hazard.tbl";
const CUSTOMER_SURVEY: &str = "ClientData://DB/CustomerSurvey.tbl";
const ACHIEVEMENT: &str = "ClientData://DB/Achievement.tbl";
const ZONE_COMPLETION: &str = "ClientData://DB/ZoneCompletion.tbl";
const RESOURCE_CONVERSION: &str = "ClientData://DB/ResourceConversion.tbl";
const PRIMAL_MATRIX_NODE: &str = "ClientData://DB/PrimalMatrixNode.tbl";
const PRIMAL_MATRIX_REWARD: &str = "ClientData://DB/PrimalMatrixReward.tbl";
const RESOURCE_CONVERSION_GROUP: &str = "ClientData://DB/ResourceConversionGroup.tbl";
const ACHIEVEMENT_CATEGORY: &str = "ClientData://DB/AchievementCategory.tbl";
const ACHIEVEMENT_CHECKLIST: &str = "ClientData://DB/AchievementChecklist.tbl";
const ACHIEVEMENT_GROUP: &str = "ClientData://DB/AchievementGroup.tbl";
const ACHIEVEMENT_SUB_GROUP: &str = "ClientData://DB/AchievementSubGroup.tbl";
const ACHIEVEMENT_TEXT: &str = "ClientData://DB/AchievementText.tbl";
const TRADESKILL_ACHIEVEMENT_LAYOUT: &str = "ClientData://DB/TradeskillAchievementLayout.tbl";
const CHARACTER_TITLE: &str = "ClientData://DB/CharacterTitle.tbl";
const CHARACTER_TITLE_CATEGORY: &str = "ClientData://DB/CharacterTitleCategory.tbl";
const ELDAN_AUGMENTATION: &str = "ClientData://DB/EldanAugmentation.tbl";
const ELDAN_AUGMENTATION_CATEGORY: &str = "ClientData://DB/EldanAugmentationCategory.tbl";
const ACCOUNT_ITEM: &str = "ClientData://DB/AccountItem.tbl";
const CLASS: &str = "ClientData://DB/Class.tbl";
pub(crate) const RACE: &str = "ClientData://DB/Race.tbl";
const DYE_COLOR_RAMP: &str = "ClientData://DB/DyeColorRamp.tbl";
const TARGET_MARKER: &str = "ClientData://DB/TargetMarker.tbl";
const PVP_RATING_FLOOR: &str = "ClientData://DB/PvPRatingFloor.tbl";
const ITEM_DISPLAY: &str = "ClientData://DB/ItemDisplay.tbl";
const PREREQUISITE: &str = "ClientData://DB/Prerequisite.tbl";
const ENTITLEMENT: &str = "ClientData://DB/Entitlement.tbl";
const WORLD_ZONE: &str = "ClientData://DB/WorldZone.tbl";
const WORLD: &str = "ClientData://DB/World.tbl";
const MATCHING_GAME_MAP: &str = "ClientData://DB/MatchingGameMap.tbl";
const MATCHING_GAME_TYPE: &str = "ClientData://DB/MatchingGameType.tbl";
const MATCHING_RANDOM_REWARD: &str = "ClientData://DB/MatchingRandomReward.tbl";
const VETERAN_TIER: &str = "ClientData://DB/VeteranTier.tbl";
const MAP_ZONE: &str = "ClientData://DB/MapZone.tbl";
const MAP_CONTINENT: &str = "ClientData://DB/MapContinent.tbl";
const MAP_ZONE_HEX: &str = "ClientData://DB/MapZoneHex.tbl";
const MAP_ZONE_WORLD_JOIN: &str = "ClientData://DB/MapZoneWorldJoin.tbl";
const MAP_ZONE_POI: &str = "ClientData://DB/MapZonePOI.tbl";
const MAP_ZONE_SPRITE: &str = "ClientData://DB/MapZoneSprite.tbl";
const MAP_ZONE_HEX_GROUP: &str = "ClientData://DB/MapZoneHexGroup.tbl";
const MAP_ZONE_HEX_GROUP_ENTRY: &str = "ClientData://DB/MapZoneHexGroupEntry.tbl";
const MAP_ZONE_NEMESIS_REGION: &str = "ClientData://DB/MapZoneNemesisRegion.tbl";
const MAP_ZONE_LEVEL_BAND: &str = "ClientData://DB/MapZoneLevelBand.tbl";
const SPELL4_TAG: &str = "ClientData://DB/Spell4Tag.tbl";
const STORY_PANEL: &str = "ClientData://DB/StoryPanel.tbl";
const PREREQUISITE_TYPE: &str = "ClientData://DB/PrerequisiteType.tbl";
const TRACKING_SLOT: &str = "ClientData://DB/TrackingSlot.tbl";
const GENERIC_MAP_NODE: &str = "ClientData://DB/GenericMapNode.tbl";
const ITEM2: &str = "ClientData://DB/Item2.tbl";
const ITEM_DISPLAY_SOURCE: &str = "ClientData://DB/ItemDisplaySourceEntry.tbl";
const TRADESKILL_SCHEMATIC2: &str = "ClientData://DB/TradeskillSchematic2.tbl";
const TRADESKILL: &str = "ClientData://DB/Tradeskill.tbl";
const TRADESKILL_HARVESTING_INFO: &str = "ClientData://DB/TradeskillHarvestingInfo.tbl";
const INSTANCE_PORTAL: &str = "ClientData://DB/InstancePortal.tbl";
const MINI_MAP_MARKER: &str = "ClientData://DB/MiniMapMarker.tbl";
const GENERIC_STRING_GROUPS: &str = "ClientData://DB/GenericStringGroups.tbl";
const CREATURE2_AFFILIATION: &str = "ClientData://DB/Creature2Affiliation.tbl";
const TRADESKILL_TIER: &str = "ClientData://DB/TradeskillTier.tbl";
const TRADESKILL_TALENT_TIER: &str = "ClientData://DB/TradeskillTalentTier.tbl";
const TRADESKILL_BONUS: &str = "ClientData://DB/TradeskillBonus.tbl";
const TRADESKILL_ACHIEVEMENT_REWARD: &str = "ClientData://DB/TradeskillAchievementReward.tbl";
const TRADESKILL_MATERIAL: &str = "ClientData://DB/TradeskillMaterial.tbl";
const TRADESKILL_MATERIAL_CATEGORY: &str = "ClientData://DB/TradeskillMaterialCategory.tbl";
const TRADESKILL_ADDITIVE: &str = "ClientData://DB/TradeskillAdditive.tbl";
const TRADESKILL_CATALYST: &str = "ClientData://DB/TradeskillCatalyst.tbl";
const DATACUBE: &str = "ClientData://DB/Datacube.tbl";
const DATACUBE_VOLUME: &str = "ClientData://DB/DatacubeVolume.tbl";
const ARCHIVE_ARTICLE: &str = "ClientData://DB/ArchiveArticle.tbl";
const ARCHIVE_CATEGORY: &str = "ClientData://DB/ArchiveCategory.tbl";
const ARCHIVE_LINK: &str = "ClientData://DB/ArchiveLink.tbl";
const ARCHIVE_ENTRY: &str = "ClientData://DB/ArchiveEntry.tbl";
const ARCHIVE_ENTRY_UNLOCK_RULE: &str = "ClientData://DB/ArchiveEntryUnlockRule.tbl";
const PUBLIC_EVENT: &str = "ClientData://DB/PublicEvent.tbl";
const PUBLIC_EVENT_OBJECTIVE: &str = "ClientData://DB/PublicEventObjective.tbl";
const PUBLIC_EVENT_VOTE: &str = "ClientData://DB/PublicEventVote.tbl";
const LIVE_EVENT: &str = "ClientData://DB/LiveEvent.tbl";
const LIVE_EVENT_ITEM: &str = "ClientData://DB/LiveEventDisplayItem.tbl";
const ITEM2_TYPE: &str = "ClientData://DB/Item2Type.tbl";
const LOOT_PINATA_INFO: &str = "ClientData://DB/LootPinataInfo.tbl";
const LOOT_SPELL: &str = "ClientData://DB/LootSpell.tbl";
const ACCOUNT_ITEM_TABLE: &str = "ClientData://DB/AccountItem.tbl";
const VIRTUAL_ITEM: &str = "ClientData://DB/VirtualItem.tbl";
const INPUT_ACTION: &str = "ClientData://DB/InputAction.tbl";
const INPUT_ACTION_CATEGORY: &str = "ClientData://DB/InputActionCategory.tbl";
const ITEM2_CATEGORY: &str = "ClientData://DB/Item2Category.tbl";
const ITEM2_FAMILY: &str = "ClientData://DB/Item2Family.tbl";
const ITEM_SLOT: &str = "ClientData://DB/ItemSlot.tbl";
const ITEM_RUNE_INSTANCE: &str = "ClientData://DB/ItemRuneInstance.tbl";
const ITEM_QUALITY: &str = "ClientData://DB/ItemQuality.tbl";
const ITEM_SPECIAL: &str = "ClientData://DB/ItemSpecial.tbl";
const ITEM_STAT: &str = "ClientData://DB/ItemStat.tbl";
const ITEM_BUDGET: &str = "ClientData://DB/ItemBudget.tbl";
const SALVAGE: &str = "ClientData://DB/Salvage.tbl";
const SALVAGE_EXCEPTION: &str = "ClientData://DB/SalvageException.tbl";
const ITEM_SET: &str = "ClientData://DB/ItemSet.tbl";
const ITEM_SET_BONUS: &str = "ClientData://DB/ItemSetBonus.tbl";
const ITEM_PROFICIENCY: &str = "ClientData://DB/ItemProficiency.tbl";
const UNIT_VEHICLE: &str = "ClientData://DB/UnitVehicle.tbl";
const SEAT_POSTURES: &str = "ClientData://DB/ModelSequenceBySeatPosture.tbl";
const ACTION_SLOT_PREREQ: &str = "ClientData://DB/ActionSlotPrereq.tbl";
const BUG_CATEGORY: &str = "ClientData://DB/BugCategory.tbl";
const DAILY_LOGIN_REWARD: &str = "ClientData://DB/DailyLoginReward.tbl";
const BUG_SUBCATEGORY: &str = "ClientData://DB/BugSubcategory.tbl";
const TICKET_CATEGORY: &str = "ClientData://DB/TicketCategory.tbl";
const TICKET_SUBCATEGORY: &str = "ClientData://DB/TicketSubCategory.tbl";
const GUILD_PERMISSION: &str = "ClientData://DB/GuildPermission.tbl";
const GUILD_PERK: &str = "ClientData://DB/GuildPerk.tbl";
const GUILD_STANDARD_PART: &str = "ClientData://DB/GuildStandardPart.tbl";
const COLOR_SHIFT: &str = "ClientData://DB/ColorShift.tbl";
const HOUSING_MANNEQUIN_POSE: &str = "ClientData://DB/HousingMannequinPose.tbl";
const HOUSING_DECOR_INFO: &str = "ClientData://DB/HousingDecorInfo.tbl";
const HOUSING_WALLPAPER_INFO: &str = "ClientData://DB/HousingWallpaperInfo.tbl";
const WORLD_SOCKET: &str = "ClientData://DB/WorldSocket.tbl";
const HOUSING_PROPERTY_INFO: &str = "ClientData://DB/HousingPropertyInfo.tbl";
const HOUSING_PLOT_INFO: &str = "ClientData://DB/HousingPlotInfo.tbl";
const HOUSING_RESIDENCE_INFO: &str = "ClientData://DB/HousingResidenceInfo.tbl";
const HOUSING_DECOR_TYPE: &str = "ClientData://DB/HousingDecorType.tbl";
const HOUSING_DECOR_LIMIT_CATEGORY: &str = "ClientData://DB/HousingDecorLimitCategory.tbl";
const HOUSING_PLUG_ITEM: &str = "ClientData://DB/HousingPlugItem.tbl";
const HOUSING_CONTRIBUTION_INFO: &str = "ClientData://DB/HousingContributionInfo.tbl";
const HOUSING_WARPLOT_PLUG_INFO: &str = "ClientData://DB/HousingWarplotPlugInfo.tbl";
const HOUSING_WARPLOT_BOSS_TOKEN: &str = "ClientData://DB/HousingWarplotBossToken.tbl";
const TUTORIAL_LAYOUT: &str = "ClientData://DB/TutorialLayout.tbl";
const TUTORIAL_ANCHOR: &str = "ClientData://DB/TutorialAnchor.tbl";
const TUTORIAL: &str = "ClientData://DB/Tutorial.tbl";
const TUTORIAL_PAGE: &str = "ClientData://DB/TutorialPage.tbl";
pub const EMOTES: &str = "ClientData://DB/Emotes.tbl";
const CHAT_CHANNEL: &str = "ClientData://DB/ChatChannel.tbl";
const WORD_FILTER: &str = "ClientData://DB/WordFilter.tbl";
const REWARD_PROPERTY: &str = "ClientData://DB/RewardProperty.tbl";
const REWARD_PROPERTY_PREMIUM_MODIFIER: &str = "ClientData://DB/RewardPropertyPremiumModifier.tbl";
const REWARD_TRACK: &str = "ClientData://DB/RewardTrack.tbl";
const CHALLENGE: &str = "ClientData://DB/Challenge.tbl";
const CHALLENGE_TIER: &str = "ClientData://DB/ChallengeTier.tbl";
const REWARD_TRACK_REWARDS: &str = "ClientData://DB/RewardTrackRewards.tbl";
/// The reward rotation manager's tables (`crate::reward_rotation` in `openstar-lua`).
const REWARD_ROTATION_CONTENT: &str = "ClientData://DB/RewardRotationContent.tbl";
const REWARD_ROTATION_ITEM: &str = "ClientData://DB/RewardRotationItem.tbl";
const REWARD_ROTATION_ESSENCE: &str = "ClientData://DB/RewardRotationEssence.tbl";
const REWARD_ROTATION_MODIFIER: &str = "ClientData://DB/RewardRotationModifier.tbl";
const MATCH_TYPE_REWARD_ROTATION_CONTENT: &str = "ClientData://DB/MatchTypeRewardRotationContent.tbl";
const PATH_SOLDIER_ACTIVATE: &str = "ClientData://DB/PathSoldierActivate.tbl";
const PATH_SCIENTIST_CREATURE_INFO: &str = "ClientData://DB/PathScientistCreatureInfo.tbl";
const PATH_SCIENTIST_DATACUBE_DISCOVERY: &str = "ClientData://DB/PathScientistDatacubeDiscovery.tbl";
const PATH_EXPLORER_ACTIVATE: &str = "ClientData://DB/PathExplorerActivate.tbl";
const FACTION2: &str = "ClientData://DB/Faction2.tbl";
const FACTION2_RELATIONSHIP: &str = "ClientData://DB/Faction2Relationship.tbl";
const COMMUNICATOR_MESSAGES: &str = "ClientData://DB/CommunicatorMessages.tbl";

/// The creature stat tables, or `None` (with a warning) if one does not load.
fn creature_stats(fs: &FileSystem, creature: &Tbl) -> Option<CreatureStats> {
    let unit_property = table(fs, UNIT_PROPERTY)?;
    let creature_level = table(fs, CREATURE_LEVEL)?;
    let archetype = table(fs, ARCHETYPE)?;
    let difficulty = table(fs, DIFFICULTY)?;
    let tier = table(fs, TIER)?;
    let overrides = table(fs, OVERRIDES)?;
    CreatureStats::from_tbls(CreatureTables {
        unit_property: &unit_property,
        creature,
        creature_level: &creature_level,
        archetype: &archetype,
        difficulty: &difficulty,
        tier: &tier,
        overrides: &overrides,
    })
    .map_err(|e| log::warn!("creature stats: {e}"))
    .ok()
}

/// The faction manager's tables, or `None` (with a warning) if one does not load.
fn factions(fs: &FileSystem) -> Option<Factions> {
    let faction = table(fs, FACTION2)?;
    let relationship = table(fs, FACTION2_RELATIONSHIP)?;
    Factions::from_tbls(&faction, &relationship).map_err(|e| log::warn!("factions: {e}")).ok()
}

/// `Creature2.flags` bit for open tagging (`Unit:IsTagged` reads `creature def + 0x90 & 0x40000000`).
const OPEN_TAG: u32 = 0x4000_0000;

/// The `Creature2` rows that tag openly.
fn open_tag_creatures(t: &Tbl) -> Vec<u32> {
    let (Some(id), Some(flags)) = (t.column_index("ID"), t.column_index("flags")) else {
        log::warn!("{CREATURE2}: no ID / flags column");
        return Vec::new();
    };
    (0..t.row_count).filter(|&r| t.u32(r, flags) & OPEN_TAG != 0).map(|r| t.u32(r, id)).collect()
}

/// What the spells ask of their caster and target, and the prompts of their buttons.
fn cast_rules(fs: &FileSystem, spell4: Option<&Tbl>, base: Option<&Tbl>) -> Option<CastRuleTable> {
    let tables = CastRuleTables {
        spell4: spell4?,
        base: base?,
        conditions: &table(fs, SPELL4_CONDITIONS)?,
        cc_conditions: &table(fs, SPELL4_CC_CONDITIONS)?,
        mechanics: &table(fs, SPELL4_TARGET_MECHANICS)?,
        valid_targets: &table(fs, SPELL4_VALID_TARGETS)?,
        runners: &table(fs, SPELL4_RUNNER)?,
        group_lists: &table(fs, SPELL4_GROUP_LIST)?,
    };
    CastRuleTable::from_tbls(&tables).map_err(|e| log::warn!("the spells' cast rules: {e}")).ok()
}

pub(crate) fn table(fs: &FileSystem, path: &str) -> Option<Tbl> {
    let start = std::time::Instant::now();
    let bytes = fs.read(path).map_err(|e| log::warn!("{path}: {e}")).ok()?;
    let read = start.elapsed();
    let tbl = Tbl::parse(bytes).map_err(|e| log::warn!("{path}: {e}")).ok();
    log::debug!(target: "tables", "{path}: read {read:.1?}, parsed {:.1?}", start.elapsed() - read);
    tbl
}

/// The unit store for this game data. Without data (or with a table that does not load) the formulas fall back to
/// their built-in defaults and units start with every property zero.
pub fn load(fs: Option<&FileSystem>) -> Units {
    let formulas = fs
        .and_then(|fs| table(fs, GAME_FORMULA))
        .and_then(|t| Formulas::from_tbl(&t).map_err(|e| log::warn!("{GAME_FORMULA}: {e}")).ok())
        .unwrap_or_else(|| Formulas::from_rows([]));
    let defaults = fs
        .and_then(|fs| table(fs, UNIT_PROPERTY))
        .and_then(|t| UnitProperties::defaults(&t).map_err(|e| log::warn!("{UNIT_PROPERTY}: {e}")).ok())
        .unwrap_or_else(UnitProperties::zeroed);
    let load = |path| fs.and_then(|fs| table(fs, path));
    let (spell4, spell4_base, spell4_effects) = (load(SPELL4), load(SPELL4_BASE), load(SPELL4_EFFECTS));
    let thresholds = load(SPELL4_THRESHOLDS);
    let mut spells = load(SPELL4_TARGET_MECHANICS)
        .and_then(|m| Some((spell4.as_ref()?, spell4_base.as_ref()?, m)))
        .and_then(|(s, b, m)| SpellCasts::from_tbls(s, b, &m).map_err(|e| log::warn!("{SPELL4}: {e}")).ok())
        .unwrap_or_default();
    if let Some(fs) = fs {
        if let Some(t) = &thresholds {
            spells.read_thresholds(t).unwrap_or_else(|e| log::warn!("{SPELL4_THRESHOLDS}: {e}"));
        }
        if let Some((spell4, t)) = spell4.as_ref().zip(table(fs, SPELL4_CONDITIONS)) {
            spells.read_caster_conditions(spell4, &t).unwrap_or_else(|e| log::warn!("{SPELL4_CONDITIONS}: {e}"));
        }
        if let Some(rules) = cast_rules(fs, spell4.as_ref(), spell4_base.as_ref()) {
            spells.cast_rules = rules;
            if let Some(t) = &spell4_effects {
                spells.cast_rules.read_campfires(t).unwrap_or_else(|e| log::warn!("{SPELL4_EFFECTS}: {e}"));
            }
        }
        if let Some(t) = table(fs, SPELL_COOL_DOWN) {
            spells.read_cooldown_rows(&t).unwrap_or_else(|e| log::warn!("{SPELL_COOL_DOWN}: {e}"));
        }
        if let Some(t) = table(fs, SPELL_LEVEL) {
            spells.read_spell_levels(&t).unwrap_or_else(|e| log::warn!("{SPELL_LEVEL}: {e}"));
        }
        if let Some(t) = table(fs, SPELL4_TIER_REQUIREMENTS) {
            spells.read_tier_requirements(&t).unwrap_or_else(|e| log::warn!("{SPELL4_TIER_REQUIREMENTS}: {e}"));
        }
        if let Some(t) = table(fs, SPELL4_SERVICE_TOKEN_COST) {
            spells.read_service_token_costs(&t).unwrap_or_else(|e| log::warn!("{SPELL4_SERVICE_TOKEN_COST}: {e}"));
        }
    }
    let effect_timings = spell4_effects
        .as_ref()
        .and_then(|t| EffectTimings::from_tbl(t).map_err(|e| log::warn!("{SPELL4_EFFECTS}: {e}")).ok())
        .unwrap_or_default();
    let mut spell_texts = HashMap::new();
    let mut ui_texts = HashMap::new();
    let mut creature_names = HashMap::new();
    let mut creature_affiliations = HashMap::new();
    let mut level_up_unlocks = HashMap::new();
    let mut level_up_unlock_types = None;
    let mut world_zones = HashMap::new();
    let mut city_directions = HashMap::new();
    let mut amp_texts = (HashMap::new(), HashMap::new());
    let mut bind_points = HashMap::new();
    let mut reward_property_names = HashMap::new();
    let mut account_items = openstar_lua::AccountItemTables::default();
    let mut store = openstar_lua::store_offers::StoreTables::default();
    let mut key_bindings = openstar_lua::keybinding::KeyBindings::default();
    let mut map_zones = openstar_lua::map_zone::MapZones::default();
    let mut spell_tags = HashMap::new();
    let mut speech = openstar_lua::speech::SpeechTables::default();
    let mut map_overlays = openstar_lua::map_overlay::MapOverlayTables::default();
    let mut path_data = openstar_lua::path_episode::PathData::default();
    let mut pet_flairs = openstar_lua::PetFlairs::default();
    let mut bug_categories = Vec::new();
    let mut ticket_tables = Default::default();
    let mut guild_tables = openstar_lua::guild::GuildTables::default();
    let mut housing_tables = openstar_lua::housing::HousingTables::default();
    let mut hazards = Vec::new();
    let mut unit_tooltips = openstar_lua::unit_tooltip::UnitTooltipTables::default();
    let mut unit_extras = openstar_lua::unit_extras::UnitExtraTables::default();
    let mut activations = openstar_lua::activation::ActivationTables::default();
    let mut interactions = fs.map(|fs| csi_tables(fs, spell4_base.as_ref(), &|_| String::new())).unwrap_or_default();
    let mut tutorials = BTreeMap::new();
    let mut taxi_nodes = Vec::new();
    let mut generic_unlocks = openstar_lua::generic_unlock::GenericUnlocks::default();
    let mut archive = openstar_lua::galactic_archive::ArchiveTables::default();
    let mut titles = (HashMap::new(), HashMap::new());
    let mut emotes = Vec::new();
    let mut emote_universal = Vec::new();
    let mut emote_targets = Vec::new();
    let mut say_command = String::new();
    let mut chat_channels = Vec::new();
    let mut word_filter = openstar_lua::word_filter::WordFilter::default();
    let mut chat_text: Option<openstar_lua::communicator::TextLookup> = None;
    let mut quest_categories = BTreeMap::new();
    let mut quest_texts = HashMap::new();
    let mut objective_texts = HashMap::new();
    let mut objective_short_texts = HashMap::new();
    let mut target_group_names = HashMap::new();
    let mut quest_hubs = HashMap::new();
    let mut episode_texts = HashMap::new();
    let mut quest_pvp_prefix = String::new();
    let mut reward_factions = HashMap::new();
    let mut property_rows = HashMap::new();
    let mut display_people = HashMap::new();
    let mut content_finder = openstar_lua::content_finder::ContentFinderData::default();
    let mut challenges = openstar_lua::challenge::ChallengeTables::default();
    let mut reward_rotations = openstar_lua::reward_rotation::RewardRotationTables::default();
    let mut crafting = None;
    let mut reward_tracks = None;
    let mut datacubes = openstar_lua::datacube::DatacubeTables::default();
    let mut achievement_categories = Vec::new();
    let mut achievement_details = openstar_lua::achievement::AchievementDetails::default();
    let mut public_event_votes = HashMap::new();
    let mut public_event_texts = openstar_lua::public_event::PublicEventTables::default();
    let mut live_events = openstar_lua::live_event::LiveEventTables::default();
    let mut costume_tables = openstar_lua::costume::CostumeTables::default();
    let mut pvp_rating_floors = fs.map(|fs| pvp_rating_floor_rows(fs, &|_| String::new())).unwrap_or_default();
    let mut communicator = openstar_lua::communicator::CommunicatorData::default();
    let mut prerequisite_failures = HashMap::new();
    let creature2 = fs.and_then(|fs| table(fs, CREATURE2));
    let creature_factions = creature2.as_ref().map(creature_faction_ids).unwrap_or_default();
    let mut dialog = fs.map(|fs| dialog_tables(fs, creature2.as_ref())).unwrap_or_default();
    let achievements = fs.map(achievement_rows).unwrap_or_default();
    let mut achievement_texts = HashMap::new();
    let class_names = fs.map(|fs| name_ids(fs, CLASS)).unwrap_or_default();
    let race_names = fs.map(|fs| name_ids(fs, RACE)).unwrap_or_default();
    let mut class_vitals = HashMap::new();
    let class_columns = fs.map(class_resources).unwrap_or_default();
    let (mut cc_states, mut cast_results, mut vitals) = (CcStateNames::new(), HashMap::new(), BTreeMap::new());
    let mut resource_alerts = HashMap::new();
    if let Some(fs) = fs {
        match language(fs) {
            Ok(lang) => {
                for id in spells.text_ids() {
                    if let Some(s) = lang.get(id) {
                        spell_texts.insert(id, s);
                    }
                }
                let text = |id: u32| if id == 0 { String::new() } else { lang.get(id).unwrap_or_default() };
                cc_states = cc_state_names(fs, &text);
                cast_results = cast_result_rows(fs, &text);
                resource_alerts = class_resource_alerts(fs, &text);
                vitals = vital_names(fs, &text);
                class_vitals = openstar_lua::class_vital_names(&class_columns, &vitals);
                level_up_unlocks = level_up_unlock_rows(fs, &text, &spells);
                level_up_unlock_types = level_up_unlock_type_rows(fs, &text);
                world_zones = world_zone_rows(fs, &text);
                city_directions = city_direction_rows(fs, &text);
                amp_texts = amp_text_rows(fs, &text);
                bind_points = bind_point_names(fs, &text);
                reward_property_names = reward_property_name_rows(fs, &text);
                account_items = account_item_tables(fs, &text);
                store = store_tables(fs, &text);
                key_bindings = input_map(fs, &text);
                map_zones = map_zone_tables(fs, &text);
                map_overlays = map_overlay_tables(fs, &text);
                speech = speech_tables(fs, &text);
                spell_tags = spell_tag_names(fs, &text);
                path_data = path_tables(fs, &text, &dialog.vo);
                pet_flairs = pet_flair_rows(fs, &text);
                bug_categories = bug_category_tables(fs, &text);
                ticket_tables = ticket_category_tables(fs, &text);
                guild_tables = guild_table_rows(fs, &text);
                housing_tables = housing_table_rows(fs, &text);
                hazards = hazard_rows(fs, &text);
                tutorials = tutorial_rows(fs, &text);
                taxi_nodes = taxi_node_rows(fs, &text);
                generic_unlocks = generic_unlock_tables(fs, &text);
                archive = archive_tables(fs, &text);
                public_event_votes = public_event_vote_rows(fs, &text);
                public_event_texts = public_event_text_rows(fs, &text);
                live_events = live_event_tables(fs, &text);
                quest_hubs = quest_hub_rows(fs, &text);
                titles = title_tables(fs, &text);
                emotes = emote_commands(fs, &text);
                emote_universal = emote_universal_commands(fs);
                emote_targets = emote_rows(fs);
                word_filter = word_filter_rows(fs);
                say_command = text(0x65);
                chat_channels = chat_channel_rows(fs, &text);
                quest_categories = quest_category_rows(fs, &text);
                quest_texts = quest_text_rows(fs, &text);
                objective_texts = text_column(fs, QUEST_OBJECTIVE, "localizedTextIdFull", &text);
                objective_short_texts = text_column(fs, QUEST_OBJECTIVE, "localizedTextIdShort", &text);
                target_group_names = text_column(fs, TARGET_GROUP, "localizedTextIdDisplayString", &text);
                episode_texts = episode_text_rows(fs, &text);
                quest_pvp_prefix = text(openstar_lua::quest_log::QUEST_PVP_PREFIX_TEXT);
                reward_factions = reward_faction_rows(fs, &text);
                property_rows = unit_property_rows(fs, &text);
                display_people = display_people_rows(fs);
                content_finder = content_finder_tables(fs, &text);
                challenges = challenge_tables(fs, &text);
                reward_rotations = reward_rotation_tables(fs, &text);
                let mut tables = crafting_tables(fs, &text);
                tables.tradeskill.taught = spell4_effects.as_ref().map(taught_schematics).unwrap_or_default();
                crafting = Some(tables);
                reward_tracks = Some(reward_track_tables(fs, &text));
                unit_tooltips = unit_tooltip_tables(fs, creature2.as_ref(), &text);
                activations = activation_tables(fs, creature2.as_ref(), &text);
                let open = crate::unit_tables::Open {
                    creature2: creature2.as_ref(),
                    spell4: spell4.as_ref(),
                    spell4_base: spell4_base.as_ref(),
                    spell4_effects: spell4_effects.as_ref(),
                };
                unit_extras = crate::unit_tables::load(fs, open, &text);
                interactions = csi_tables(fs, spell4_base.as_ref(), &text);
                datacubes = datacube_tables(fs, &text);
                achievement_categories = achievement_category_rows(fs, &text);
                achievement_details = achievement_detail_tables(fs, &text);
                costume_tables = costume_table_rows(fs, &text);
                pvp_rating_floors = pvp_rating_floor_rows(fs, &text);
                prerequisite_failures = prerequisite_failure_texts(fs, &text);
                for id in achievements.iter().flat_map(|(_, r)| r.texts).filter(|&id| id != 0) {
                    achievement_texts.entry(id).or_insert_with(|| text(id));
                }
                if let Some(c) = &creature2 {
                    creature_names = creature_name_texts(c, &text);
                    creature_affiliations = creature_affiliation_texts(fs, c, &text);
                }
                communicator = communicator_tables(fs, &text, creature2.as_ref());
                for id in [openstar_lua::path::PATH_XP_TEXT, openstar_lua::path::PATH_LEVEL_TEXT, openstar_lua::UNKNOWN_NAME_TEXT, openstar_lua::recall::BIND_POINT_TEXT, openstar_lua::path_episode::SCOUT_PLACE_TEXT] {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::game_command::command_text_ids() {
                    ui_texts.insert(id, text(id));
                }
                let name_texts = class_names.values().chain(race_names.values()).flat_map(|c| [c.name, c.female]);
                let others = [openstar_lua::loot::CASH_TEXT, openstar_lua::player_info::UNKNOWN_CLASS_TEXT, openstar_lua::quest::TALK_TO_TEXT];
                let quest_ids = openstar_lua::quest::PATH_TEXTS.into_iter().chain(openstar_lua::quest::OBJECTIVE_TEXTS);
                for id in name_texts.chain(others).chain(quest_ids).filter(|&id| id != 0) {
                    ui_texts.insert(id, text(id));
                }
                let unknown_command = openstar_lua::chat::UNKNOWN_COMMAND_TEXT;
                ui_texts.insert(unknown_command, text(unknown_command));
                for id in openstar_lua::incident_report::REPORT_TEXTS.into_iter().chain(openstar_lua::pet::PET_COMMAND_TEXTS) {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::reputation::REPUTATION_LEVEL_TEXTS
                    .into_iter()
                    .chain([openstar_lua::reputation::FACTION_FLOATER_TEXT])
                {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::unit_extras::UNIT_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::leaderboard::LEADERBOARD_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::map_zone::ZONE_COMPLETION_TYPE_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::challenge::CHALLENGE_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::generic_unlock::RESULT_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for &id in openstar_lua::matching::QUEUE_RESULT_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                for id in openstar_lua::generic_error::error_text_ids() {
                    ui_texts.insert(id, text(id));
                }
                for (_, id) in openstar_lua::residence::RESULT_TEXTS {
                    ui_texts.insert(id, text(id));
                }
                let guild_texts = openstar_lua::guild::CREATE_RANK_TEXTS.iter().flat_map(|(_, t)| *t);
                let other_texts = [openstar_lua::friendship::UNKNOWN_REALM_TEXT];
                let presence_texts = openstar_lua::friendship::PRESENCE_TEXTS;
                for id in guild_texts.chain(other_texts).chain(presence_texts) {
                    ui_texts.insert(id, text(id));
                }
                // 0x073A's texts name any `LocalizedText` id, so the communicator keeps the language file; the
                // dialog reads its quest and creature texts through it too.
                let lookup: openstar_lua::communicator::TextLookup = std::sync::Arc::new(move |id| lang.get(id));
                communicator = communicator.with_text(std::sync::Arc::clone(&lookup));
                // The server's system lines name any `LocalizedText` id too (0x01C6 / 0x01CA).
                chat_text = Some(std::sync::Arc::clone(&lookup));
                dialog.text = Some(lookup);
            }
            Err(e) => log::warn!("{LANGUAGE}: {e}"),
        }
    }
    let cc_additional = load(CC_STATE_DATA);
    let tooltip_data = {
        let mut effects = std::collections::HashSet::new();
        spell_texts.values().for_each(|t: &String| effect_ids(t, &mut effects));
        let (aoe, stack_groups, phases) = (load(SPELL4_AOE), load(SPELL4_STACK_GROUP), load(SPELL_PHASE));
        let modifications = load(SPELL4_MODIFICATION);
        let effect_modifications = load(SPELL4_EFFECT_MODIFICATION);
        let tables = TooltipTbls {
            spell4: spell4.as_ref(),
            base: spell4_base.as_ref(),
            effects: spell4_effects.as_ref(),
            aoe: aoe.as_ref(),
            stack_groups: stack_groups.as_ref(),
            phases: phases.as_ref(),
            cc: cc_additional.as_ref(),
            modifications: modifications.as_ref(),
            effect_modifications: effect_modifications.as_ref(),
            thresholds: thresholds.as_ref(),
        };
        TooltipData::from_tbls(tables, &effects)
            .map_err(|e| log::warn!("the spell texts' values: {e}"))
            .unwrap_or_default()
    };
    let open_tag = creature2.as_ref().map(open_tag_creatures).unwrap_or_default();
    let creatures = fs.zip(creature2.as_ref()).and_then(|(fs, c)| creature_stats(fs, c));
    let cc_flags = fs.map(cc_flags).unwrap_or_default();
    let knockdown_lockouts = spell4_effects
        .as_ref()
        .zip(cc_additional.as_ref())
        .and_then(|(e, a)| {
            KnockdownLockouts::from_tbls(e, a).map_err(|e| log::warn!("the knockdowns' waits: {e}")).ok()
        })
        .unwrap_or_default();
    let forced_moves = spell4_effects
        .as_ref()
        .and_then(|e| ForcedMoves::from_tbl(e).map_err(|e| log::warn!("the spells' forced moves: {e}")).ok())
        .unwrap_or_default();
    let screen_effects = spell4_effects
        .as_ref()
        .zip(cc_additional.as_ref())
        .and_then(|(e, a)| {
            SpellScreenEffects::from_tbls(e, a).map_err(|e| log::warn!("the spells' full screen effects: {e}")).ok()
        })
        .unwrap_or_default();
    log::info!(
        "unit store: {} spells' cast rules, {} effects, {} spell texts, {} CC states, {} cast results, {} vitals, {} open-tag \
         creatures, creature stats {}",
        spells.len(),
        effect_timings.len(),
        spell_texts.len(),
        cc_states.len(),
        cast_results.len(),
        vitals.len(),
        open_tag.len(),
        if creatures.is_some() { "loaded" } else { "missing" }
    );
    // In stages: each `with_*` moves the ~15 KB `Units`, and a debug build keeps every intermediate copy in the
    // frame, so one chain of them all overflows the 1 MB main-thread stack. Each stage's closure has its own frame.
    let loot = fs.and_then(|fs| loot_tables(fs, &formulas)).unwrap_or_default();
    let units = Units::with_defaults(formulas, defaults);
    let units = stage(units, move |u| {
        u.with_spells(spells)
            .with_effect_timings(effect_timings)
            .with_spell_texts(spell_texts)
            .with_tooltip_data(tooltip_data)
            .with_cc_state_names(cc_states)
            .with_cc_flags(cc_flags)
            .with_knockdown_lockouts(knockdown_lockouts)
            .with_forced_moves(forced_moves)
            .with_spell_screen_effects(screen_effects)
            .with_cast_results(cast_results)
            .with_resource_alerts(resource_alerts)
            .with_vital_names(vitals)
            .with_class_vital_names(class_vitals)
            .with_class_resources(class_columns)
            .with_open_tag_creatures(open_tag)
            .with_ui_texts(ui_texts)
            .with_creature_names(creature_names)
            .with_creature_factions(creature_factions)
            .with_creature_affiliations(creature_affiliations)
            .with_amp_table(fs.map(amp_table).unwrap_or_default().with_texts(amp_texts.0, amp_texts.1))
    });
    let units = stage(units, move |u| {
        u.with_level_up_unlocks(level_up_unlocks)
            .with_level_up_unlock_types(level_up_unlock_types)
            .with_world_zones(world_zones)
            .with_city_directions(city_directions)
            .with_bind_points(bind_points)
            .with_account_item_tables(account_items)
            .with_store_tables(store)
            .with_static_reward_tables(openstar_lua::reward_property::StaticRewardTables {
                names: reward_property_names,
                ..fs.map(static_reward_tables).unwrap_or_default()
            })
            .with_reward_track_tables(reward_tracks.or_else(|| fs.map(|fs| reward_track_tables(fs, &|_| String::new()))).unwrap_or_default())
            .with_reward_rotation_tables(reward_rotations)
            .with_challenge_tables(challenges)
            .with_crafting_tables(crafting.or_else(|| fs.map(|fs| crafting_tables(fs, &|_| String::new()))).unwrap_or_default())
            .with_datacube_tables(datacubes)
    });
    let units = stage(units, move |u| {
        u.with_resource_conversions(fs.map(resource_conversions).unwrap_or_default())
            .with_primal_matrix(fs.map(primal_matrix).unwrap_or_default())
            .with_archive_tables(archive)
            .with_public_event_tables(openstar_lua::public_event::PublicEventTables {
                votes: public_event_votes,
                names: public_event_texts.names,
                end_texts: public_event_texts.end_texts,
                objective_texts: public_event_texts.objective_texts,
                team_names: public_event_texts.team_names,
                custom_stats: public_event_texts.custom_stats,
                ..fs.map(public_event_tables).unwrap_or_default()
            })
            .with_live_event_tables(live_events)
            .with_lua_events(fs.map(lua_events).unwrap_or_default())
            .with_prerequisites(fs.map(prerequisites).unwrap_or_default())
            .with_prerequisite_failure_texts(prerequisite_failures)
            .with_class_innates(fs.map(class_innates).unwrap_or_default())
            .with_costume_tables(costume_tables)
            .with_class_names(class_names)
            .with_race_names(race_names)
            .with_mounts(fs.map(|fs| mount_data(fs, creature2.as_ref())).unwrap_or_default())
            .with_vehicles(fs.map(vehicles).unwrap_or_default())
            .with_action_slot_prerequisites(&fs.map(action_slot_prerequisites).unwrap_or_default())
    });
    let units = stage(units, move |u| {
        u.with_xp_levels(fs.map(xp_levels).unwrap_or_default())
            .with_level_ability_points(fs.map(level_ability_points).unwrap_or_default())
            .with_key_bindings(key_bindings)
            .with_map_zones(map_zones)
            .with_map_overlays(map_overlays)
            .with_speech_tables(speech)
            .with_spell_tag_names(spell_tags)
            .with_path_levels(fs.map(path_levels).unwrap_or_default())
            .with_scanbot_profiles(fs.map(scanbot_profiles).unwrap_or_default())
            .with_path_rewards(fs.map(path_rewards).unwrap_or_default())
            .with_path_data(path_data)
            .with_pet_flairs(pet_flairs)
            .with_bug_categories(bug_categories)
            .with_ticket_tables(ticket_tables)
            .with_guild_tables(guild_tables)
            .with_housing_tables(housing_tables)
            .with_target_markers(fs.map(target_markers).unwrap_or_default())
            .with_pvp_rating_floors(pvp_rating_floors)
            .with_loot_tables(loot)
    });
    let units = stage(units, move |u| {
        u.with_activation_tables(activations)
            .with_csi_tables(interactions)
            .with_taxi_routes(fs.map(taxi_routes).unwrap_or_default())
    });
    let units = stage(units, move |u| u.with_quest_directions(fs.map(quest_direction_tables).unwrap_or_default()));
    let units = stage(units, move |u| {
        u.with_daily_login_rewards(fs.map(daily_login_rewards).unwrap_or_default())
            .with_tutorial_layouts(fs.map(tutorial_layouts).unwrap_or_default())
            .with_tutorial_anchors(fs.map(tutorial_anchors).unwrap_or_default())
            .with_tutorials(tutorials)
            .with_hazards(hazards)
            .with_unit_tooltip_tables(unit_tooltips)
            .with_unit_extras(unit_extras)
            .with_shortcut_sets(fs.map(shortcut_sets).unwrap_or_default())
            .with_taxi_nodes(taxi_nodes)
            .with_generic_unlocks(generic_unlocks)
            .with_customer_surveys(fs.map(customer_surveys).unwrap_or_default())
            .with_achievements(achievements)
            .with_achievement_texts(achievement_texts)
    });
    let units = stage(units, move |u| {
        u.with_achievement_categories(achievement_categories)
            .with_achievement_details(achievement_details)
            .with_tradeskill_layouts(fs.map(tradeskill_achievement_layouts).unwrap_or_default())
            .with_titles(titles.0, titles.1)
            .with_emotes(emotes)
            .with_chat_channels(chat_channels)
            .with_word_filter(word_filter)
            .with_emote_universal_commands(emote_universal)
            .with_emote_rows(emote_targets)
            .with_say_command(say_command)
            .with_chat_text_opt(chat_text)
            .with_quest_data(
                fs.map(|fs| openstar_lua::quest_log::QuestData {
                    categories: quest_categories,
                    texts: quest_texts,
                    objective_texts,
                    objective_short_texts,
                    target_group_names,
                    episode_texts,
                    hubs: quest_hubs,
                    pvp_prefix: quest_pvp_prefix,
                    factions: reward_factions,
                    ..quest_tables(fs)
                })
                    .unwrap_or_default(),
            )
            .with_content_finder(content_finder)
            .with_property_rows(property_rows)
            .with_display_people(display_people)
            .with_communicator(communicator)
            .with_dialog_data(dialog)
            .with_macro_icon_groups(fs.map(macro_icon_groups).unwrap_or_default())
    });
    let units = match fs.and_then(factions) {
        Some(f) => units.with_factions(f),
        None => units,
    };
    match creatures {
        Some(c) => units.with_creature_stats(c),
        None => units,
    }
}

/// The `IconSprites` sprite document's `<Folder Name Path>` groups `MacrosLib.GetMacroIconList` takes
/// (`openstar_lua::macros`), in document order: each `.tex` file directly in `Path`, in the archive's order, is
/// a sprite named `Name` followed by the file's stem (`IconSprites:Icon_ItemMisc_grass` is
/// `ui\icon\Item\Misc\grass.tex`).
fn macro_icon_groups(fs: &FileSystem) -> Vec<openstar_lua::macros::IconGroup> {
    let Ok(bytes) = fs.read(ICON_SPRITES).map_err(|e| log::warn!("{ICON_SPRITES}: {e}")) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let doc = match roxmltree::Document::parse(text.trim_start_matches('\u{feff}')) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("{ICON_SPRITES}: {e}");
            return Vec::new();
        }
    };
    let Some(archive) = fs.archive("ClientData") else { return Vec::new() };
    let mut groups = Vec::new();
    for folder in doc.root_element().children().filter(|n| n.has_tag_name("Folder")) {
        let (Some(name), Some(path)) = (folder.attribute("Name"), folder.attribute("Path")) else { continue };
        if !openstar_lua::macros::is_macro_icon_group(name) {
            continue;
        }
        let sprites = archive
            .list_dir(path)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|f| {
                let (stem, ext) = f.name.rsplit_once('.')?;
                ext.eq_ignore_ascii_case("tex").then(|| format!("{name}{stem}"))
            })
            .collect();
        groups.push(openstar_lua::macros::IconGroup { name: name.to_string(), sprites });
    }
    groups
}

/// What the loot on the ground looks like (`openstar_rules::loot`), without the `Item2` rows.
fn loot_tables(fs: &FileSystem, formulas: &Formulas) -> Option<openstar_lua::openstar_rules::LootTables> {
    let t = [LOOT_PINATA_INFO, LOOT_SPELL, VIRTUAL_ITEM, ACCOUNT_ITEM_TABLE, ITEM_QUALITY].map(|path| table(fs, path));
    let [Some(a), Some(b), Some(c), Some(d), Some(e)] = &t else { return None };
    let tables = openstar_lua::openstar_rules::LootTables::from_tbls([a, b, c, d, e], formulas);
    tables.map_err(|e| log::warn!("loot tables: {e}")).ok()
}

/// Run one stage of [`load`]'s builder chain in a frame of its own.
fn stage(units: Units, f: impl FnOnce(Units) -> Units) -> Units {
    f(units)
}

/// `Spell4Tag.tbl`'s names (`AbilityBook.GetTagsForSpell`).
fn spell_tag_names(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(t) = table(fs, SPELL4_TAG) else { return HashMap::new() };
    let Some([id, name]) = columns(&t, SPELL4_TAG, ["ID", "localizedTextIdName"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// `StoryPanel.tbl` and `PrerequisiteType.tbl`'s texts (`openstar_lua::speech`).
fn speech_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::speech::SpeechTables {
    use openstar_lua::speech::{SpeechTables, StoryPanelRow};
    let mut out = SpeechTables::default();
    if let Some(t) = table(fs, STORY_PANEL) {
        let cols = ["ID", "localizedTextIdBody", "soundEventId", "windowTypeId", "durationMS", "storyPanelStyleEnum"];
        if let Some([id, body, sound, window, duration, style]) = columns(&t, STORY_PANEL, cols) {
            let row = |r| StoryPanelRow {
                text_id: t.u32(r, body),
                sound_event: t.u32(r, sound),
                window_type: t.u32(r, window),
                duration_ms: t.u32(r, duration),
                style: t.u32(r, style),
            };
            out.story_panels = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    if let Some(t) = table(fs, PREREQUISITE_TYPE) {
        if let Some([id, error]) = columns(&t, PREREQUISITE_TYPE, ["ID", "localizedTextIdError"]) {
            let rows = (0..t.row_count).filter(|&r| t.u32(r, error) != 0);
            out.prerequisite_errors = rows.map(|r| (t.u32(r, id), text(t.u32(r, error)))).collect();
        }
    }
    out
}

/// `TrackingSlot.tbl`, `MapZoneHexGroup.tbl` with its hexes, the nemesis regions and level bands, and
/// `GenericMapNode.tbl` (`openstar_lua::map_overlay`).
fn map_overlay_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::map_overlay::MapOverlayTables {
    use openstar_lua::map_overlay::{
        GenericMapNodeRow, HexGroupRow, LevelBandRow, MapOverlayTables, NemesisRegionRow, TrackingSlotRow,
    };
    let mut out = MapOverlayTables::default();
    if let Some(t) = table(fs, TRACKING_SLOT) {
        if let Some([id, label, icon]) = columns(&t, TRACKING_SLOT, ["ID", "localizedTextIdLabel", "iconPath"]) {
            let row = |r| (t.u32(r, id), TrackingSlotRow { label: text(t.u32(r, label)), icon: t.str(r, icon) });
            out.tracking_slots = (0..t.row_count).map(row).collect();
        }
    }
    if let Some(t) = table(fs, MAP_ZONE_HEX_GROUP) {
        if let Some([id, zone]) = columns(&t, MAP_ZONE_HEX_GROUP, ["ID", "mapZoneId"]) {
            let row = |r| (t.u32(r, id), HexGroupRow { map_zone: t.u32(r, zone), hexes: Vec::new() });
            out.hex_groups = (0..t.row_count).map(row).collect();
        }
    }
    if let Some(t) = table(fs, MAP_ZONE_HEX_GROUP_ENTRY) {
        let cols = ["mapZoneHexGroupId", "hexX", "hexY"];
        if let Some([group, x, y]) = columns(&t, MAP_ZONE_HEX_GROUP_ENTRY, cols) {
            for r in 0..t.row_count {
                if let Some(g) = out.hex_groups.get_mut(&t.u32(r, group)) {
                    g.hexes.push((t.u32(r, x) as i32, t.u32(r, y) as i32));
                }
            }
        }
    }
    if let Some(t) = table(fs, MAP_ZONE_NEMESIS_REGION) {
        let cols = ["ID", "mapZoneHexGroupId", "localizedTextIdDescription", "faction2Id"];
        if let Some([id, group, description, faction]) = columns(&t, MAP_ZONE_NEMESIS_REGION, cols) {
            let row = |r| NemesisRegionRow {
                id: t.u32(r, id),
                hex_group: t.u32(r, group),
                description: text(t.u32(r, description)),
                faction: t.u32(r, faction),
            };
            out.nemesis_regions = (0..t.row_count).map(row).collect();
        }
    }
    if let Some(t) = table(fs, MAP_ZONE_LEVEL_BAND) {
        if let Some([id, group]) = columns(&t, MAP_ZONE_LEVEL_BAND, ["ID", "mapZoneHexGroupId"]) {
            out.level_bands = (0..t.row_count).map(|r| LevelBandRow { id: t.u32(r, id), hex_group: t.u32(r, group) }).collect();
        }
    }
    if let Some(t) = table(fs, GENERIC_MAP_NODE) {
        let cols = [
            "ID",
            "genericMapId",
            "worldLocation2Id",
            "localizedTextIdName",
            "localizedTextIdDescription",
            "spritePath",
            "genericMapNodeTypeEnum",
        ];
        if let Some([id, map, location, name, description, sprite, kind]) = columns(&t, GENERIC_MAP_NODE, cols) {
            let row = |r| GenericMapNodeRow {
                map: t.u32(r, map),
                location: t.u32(r, location),
                name: text(t.u32(r, name)),
                description: text(t.u32(r, description)),
                sprite: t.str(r, sprite),
                kind: t.u32(r, kind),
            };
            out.generic_nodes = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    out
}

/// `MapZone.tbl` with its worlds (`MapZoneWorldJoin.tbl`) and hexes (`MapZoneHex.tbl`), the continents' `flags`
/// and the worlds' `type`, for `GameLib.GetCurrentZoneMap` (`openstar_lua::map_zone`).
fn map_zone_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::map_zone::MapZones {
    use openstar_lua::map_zone::{MapContinentRow, MapZonePoi, MapZoneRow, MapZones};
    let Some(t) = table(fs, MAP_ZONE) else { return MapZones::default() };
    let Some([id, name, continent, folder, min_x, min_y, lim_x, lim_y, parent, world_zone, flags, reward, visibility]) = columns(
        &t,
        MAP_ZONE,
        [
            "ID",
            "localizedTextIdName",
            "mapContinentId",
            "folder",
            "hexMinX",
            "hexMinY",
            "hexLimX",
            "hexLimY",
            "mapZoneIdParent",
            "worldZoneId",
            "flags",
            "rewardTrackId",
            "prerequisiteIdVisibility",
        ],
    ) else {
        return MapZones::default();
    };
    let mut zones: HashMap<u32, MapZoneRow> = (0..t.row_count)
        .map(|r| {
            let row = MapZoneRow {
                id: t.u32(r, id),
                name: text(t.u32(r, name)),
                continent: t.u32(r, continent),
                folder: t.str(r, folder),
                hex_min: (t.u32(r, min_x) as i32, t.u32(r, min_y) as i32),
                hex_lim: (t.u32(r, lim_x) as i32, t.u32(r, lim_y) as i32),
                parent: t.u32(r, parent),
                world_zone: t.u32(r, world_zone),
                flags: t.u32(r, flags),
                reward_track: t.u32(r, reward),
                visibility: t.u32(r, visibility),
                ..MapZoneRow::default()
            };
            (row.id, row)
        })
        .collect();
    let mut world_order: HashMap<u32, Vec<u32>> = HashMap::new();
    if let Some(j) = table(fs, MAP_ZONE_WORLD_JOIN) {
        if let Some([zone, world]) = columns(&j, MAP_ZONE_WORLD_JOIN, ["mapZoneId", "worldId"]) {
            for r in 0..j.row_count {
                if let Some(z) = zones.get_mut(&j.u32(r, zone)) {
                    z.worlds.push(j.u32(r, world));
                    world_order.entry(j.u32(r, world)).or_default().push(z.id);
                }
            }
            // A map zone no world has is none to the client: eleven rows (checked against the real client on 2026-12-29).
            zones.retain(|_, z| !z.worlds.is_empty());
        }
    }
    if let Some(h) = table(fs, MAP_ZONE_HEX) {
        if let Some([zone, x, y, flags]) = columns(&h, MAP_ZONE_HEX, ["mapZoneId", "pos0", "pos1", "flags"]) {
            for r in 0..h.row_count {
                if let Some(z) = zones.get_mut(&h.u32(r, zone)) {
                    z.hexes.insert((h.u32(r, x) as i32, h.u32(r, y) as i32), h.u32(r, flags));
                }
            }
        }
    }
    if let Some(p) = table(fs, MAP_ZONE_POI) {
        let sprites: HashMap<u32, String> = table(fs, MAP_ZONE_SPRITE)
            .and_then(|s| {
                let [sid, name] = columns(&s, MAP_ZONE_SPRITE, ["ID", "spriteName"])?;
                Some((0..s.row_count).map(|r| (s.u32(r, sid), s.str(r, name))).collect())
            })
            .unwrap_or_default();
        let cols = ["mapZoneId", "pos0", "pos2", "localizedTextId", "mapZoneSpriteId"];
        if let Some([zone, x, z, name, sprite]) = columns(&p, MAP_ZONE_POI, cols) {
            for r in 0..p.row_count {
                if let Some(row) = zones.get_mut(&p.u32(r, zone)) {
                    row.points.push(MapZonePoi {
                        position: (p.u32(r, x) as i32 as f32, p.u32(r, z) as i32 as f32),
                        name: text(p.u32(r, name)),
                        sprite: sprites.get(&p.u32(r, sprite)).cloned().unwrap_or_default(),
                    });
                }
            }
        }
    }
    let continent_rows: Vec<MapContinentRow> = table(fs, MAP_CONTINENT)
        .and_then(|c| {
            let cols = ["ID", "localizedTextIdName", "imagePath", "imageWidth", "imageHeight", "flags"];
            let [cid, name, image, width, height, flags] = columns(&c, MAP_CONTINENT, cols)?;
            let cols = ["imageOffsetX", "imageOffsetY", "hexMinX", "hexMinY", "hexLimX", "hexLimY"];
            let [off_x, off_y, min_x, min_y, lim_x, lim_y] = columns(&c, MAP_CONTINENT, cols)?;
            let row = |r| MapContinentRow {
                id: c.u32(r, cid),
                name: text(c.u32(r, name)),
                image: c.str(r, image),
                image_size: (c.u32(r, width) as i32, c.u32(r, height) as i32),
                image_offset: (c.u32(r, off_x) as i32, c.u32(r, off_y) as i32),
                hex_min: (c.u32(r, min_x) as i32, c.u32(r, min_y) as i32),
                hex_lim: (c.u32(r, lim_x) as i32, c.u32(r, lim_y) as i32),
                flags: c.u32(r, flags),
            };
            Some((0..c.row_count).map(row).collect())
        })
        .unwrap_or_default();
    let continents = continent_rows.iter().map(|c| (c.id, c.flags)).collect();
    let world_types = table(fs, WORLD)
        .and_then(|w| {
            let [wid, wtype] = columns(&w, WORLD, ["ID", "type"])?;
            Some((0..w.row_count).map(|r| (w.u32(r, wid), w.u32(r, wtype))).collect())
        })
        .unwrap_or_default();
    let mut map_zones = MapZones::new(zones.into_values().collect(), continents, world_types);
    map_zones.continent_rows = continent_rows;
    map_zones.world_order = world_order;
    // `FUN_1404ce7d0`: the zone completion manager's entries.
    if let Some(c) = table(fs, ZONE_COMPLETION) {
        let cols = [
            "mapZoneId",
            "zoneCompletionFactionEnum",
            "episodeQuestCount",
            "taskQuestCount",
            "challengeCount",
            "datacubeCount",
            "taleCount",
            "journalCount",
        ];
        if let Some([zone, faction, episode, task, challenge, datacube, tale, journal]) = columns(&c, ZONE_COMPLETION, cols) {
            map_zones.completion = (0..c.row_count)
                .map(|r| openstar_lua::map_zone::ZoneCompletionRow {
                    map_zone: c.u32(r, zone),
                    faction: c.u32(r, faction),
                    // Category 3 (taxi nodes) has no column; the manager leaves its goal 0.
                    goals: [
                        c.u32(r, episode),
                        c.u32(r, task),
                        c.u32(r, challenge),
                        0,
                        c.u32(r, datacube),
                        c.u32(r, tale),
                        c.u32(r, journal),
                    ],
                })
                .collect();
        }
    }
    map_zones
}

/// The base input map's bindings, named with the client's key texts (`openstar_lua::keybinding`).
fn input_map(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::keybinding::KeyBindings {
    use openstar_lua::keybinding::{KeyBindings, KeyTexts, BASE_INPUT_MAP};
    let texts = KeyTexts::from_lookup(text);
    let xml = match fs.read(BASE_INPUT_MAP) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            log::warn!("{BASE_INPUT_MAP}: {e}");
            return KeyBindings::default();
        }
    };
    let mut bindings = KeyBindings::from_input_map(&xml, texts).unwrap_or_else(|e| {
        log::warn!("{BASE_INPUT_MAP}: {e}");
        KeyBindings::default()
    });
    if let Some(t) = table(fs, INPUT_ACTION) {
        let cols = ["ID", "enumName", "localizedTextId", "inputActionCategoryId", "displayIndex", "canHaveUpDownState"];
        if let Some([id, name, localized, category, display, up_down]) = columns(&t, INPUT_ACTION, cols) {
            bindings.list = (0..t.row_count)
                .map(|r| openstar_lua::keybinding::InputAction {
                    id: t.u32(r, id),
                    name: t.str(r, name),
                    localized: text(t.u32(r, localized)),
                    category: t.u32(r, category),
                    display_index: t.u32(r, display),
                    up_down: t.u32(r, up_down) != 0,
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, INPUT_ACTION_CATEGORY) {
        if let Some([id, name]) = columns(&t, INPUT_ACTION_CATEGORY, ["ID", "localizedTextId"]) {
            bindings.categories = (0..t.row_count)
                .map(|r| openstar_lua::keybinding::InputActionCategory { id: t.u32(r, id), name: text(t.u32(r, name)) })
                .collect();
        }
    }
    bindings
}

/// `WorldZone.tbl` by `ID`: the name (`localizedTextIdName`) as text and `parentZoneId`, which `FUN_14053b190`
/// walks for the zone's name.
/// `CityDirection.tbl`, for `GameLib.MarkCityDirection`.
fn city_direction_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> HashMap<u32, openstar_lua::world_state::CityDirectionRow> {
    const CITY_DIRECTION: &str = "ClientData://DB/CityDirection.tbl";
    let Some(t) = table(fs, CITY_DIRECTION) else { return HashMap::new() };
    let cols = ["ID", "cityDirectionTypeEnum", "localizedTextIdName", "worldZoneId"];
    let Some([id, kind, name, zone]) = columns(&t, CITY_DIRECTION, cols) else { return HashMap::new() };
    let Some(locs) = numbered_columns::<4>(&t, CITY_DIRECTION, "worldLocation2Id") else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::world_state::CityDirectionRow {
                kind: t.u32(r, kind),
                name: text(t.u32(r, name)),
                zone: t.u32(r, zone),
                locations: locs.map(|c| t.u32(r, c)),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

fn world_zone_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, openstar_lua::zone::ZoneRow> {
    let Some(t) = table(fs, WORLD_ZONE) else { return HashMap::new() };
    let cols = ["ID", "localizedTextIdName", "parentZoneId", "zonePvpRulesEnum", "worldLocation2IdExit", "flags"];
    let Some([id, name, parent, pvp, exit, flags]) = columns(&t, WORLD_ZONE, cols)
    else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::zone::ZoneRow {
                name: text(t.u32(r, name)),
                parent: t.u32(r, parent),
                pvp_rules: t.u32(r, pvp),
                exit: t.u32(r, exit),
                flags: t.u32(r, flags),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `QuestDirection.tbl` and `QuestDirectionEntry.tbl` (`FUN_140487570`, `openstar_lua::quest_direction`).
fn quest_direction_tables(fs: &FileSystem) -> openstar_lua::quest_direction::QuestDirectionTables {
    use openstar_lua::quest_direction::{QuestDirectionEntryRow, QuestDirectionRow, QuestDirectionTables};
    let mut out = QuestDirectionTables::default();
    let entry_table = "ClientData://DB/QuestDirectionEntry.tbl";
    if let Some(t) = table(fs, entry_table) {
        let cols = ["ID", "worldLocation2Id", "worldLocation2IdInactive", "worldZoneId", "questDirectionEntryFlags", "questDirectionFactionEnum"];
        if let Some([id, location, inactive, zone, flags, faction]) = columns(&t, entry_table, cols) {
            for r in 0..t.row_count {
                let row = QuestDirectionEntryRow {
                    location: t.u32(r, location),
                    inactive_location: t.u32(r, inactive),
                    zone: t.u32(r, zone),
                    flags: t.u32(r, flags),
                    faction: t.u32(r, faction),
                };
                out.entries.insert(t.u32(r, id), row);
            }
        }
    }
    let direction_table = "ClientData://DB/QuestDirection.tbl";
    if let Some(t) = table(fs, direction_table) {
        let names: [String; 16] = std::array::from_fn(|i| format!("questDirectionEntryId{i:02}"));
        if let (Some([id, flags, excluded]), Some(entries)) = (
            columns(&t, direction_table, ["ID", "questDirectionFlags", "worldZoneIdExcludedZone"]),
            columns(&t, direction_table, names.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let row = QuestDirectionRow {
                    flags: t.u32(r, flags),
                    entries: out.entry_list(entries.map(|c| t.u32(r, c))),
                    excluded_zone: t.u32(r, excluded),
                };
                out.directions.insert(t.u32(r, id), row);
            }
        }
    }
    out
}

/// `EldanAugmentation.tbl` (each AMP's `powerCost`, category, required AMP, class, unlock item and category tier by
/// `ID`) and `EldanAugmentationCategory.tbl` (each category's power categories and tier costs), for `AbilityBook`'s
/// AMP power, respec and spec validation natives.
fn amp_table(fs: &FileSystem) -> openstar_lua::AmpTable {
    use openstar_lua::{AmpCategory, AmpRow, AmpTable};
    let Some(t) = table(fs, ELDAN_AUGMENTATION) else { return AmpTable::default() };
    let Some([id, cost, category, required, class, unlock, tier, row_, column, spell]) = columns(
        &t,
        ELDAN_AUGMENTATION,
        [
            "ID",
            "powerCost",
            "eldanAugmentationCategoryId",
            "eldanAugmentationIdRequired",
            "classId",
            "item2IdUnlock",
            "categoryTier",
            "displayRow",
            "displayColumn",
            "spell4IdAugment",
        ],
    ) else {
        return AmpTable::default();
    };
    let rows = (0..t.row_count).map(|r| {
        let row = AmpRow {
            power_cost: t.u32(r, cost),
            category_id: t.u32(r, category),
            required_id: t.u32(r, required),
            class_id: t.u32(r, class),
            unlock_item_id: t.u32(r, unlock),
            category_tier: t.u32(r, tier),
            display_row: t.u32(r, row_),
            display_column: t.u32(r, column),
            spell4_id: t.u32(r, spell),
        };
        (t.u32(r, id), row)
    });
    let categories = table(fs, ELDAN_AUGMENTATION_CATEGORY)
        .and_then(|c| {
            let [cid, c0, c1, t20, t21, t30, t31] = columns(
                &c,
                ELDAN_AUGMENTATION_CATEGORY,
                [
                    "ID",
                    "eldanAugmentationCategoryIdTier2Category00",
                    "eldanAugmentationCategoryIdTier2Category01",
                    "tier2CostAmount00",
                    "tier2CostAmount01",
                    "tier3CostAmount00",
                    "tier3CostAmount01",
                ],
            )?;
            let rows = (0..c.row_count).map(|r| {
                let row = AmpCategory {
                    categories: [c.u32(r, c0), c.u32(r, c1)],
                    tier2_costs: [c.u32(r, t20), c.u32(r, t21)],
                    tier3_costs: [c.u32(r, t30), c.u32(r, t31)],
                };
                (c.u32(r, cid), row)
            });
            Some(rows.collect::<Vec<_>>())
        })
        .unwrap_or_default();
    AmpTable::with_categories(rows, categories)
}

/// `EldanAugmentation.tbl`'s title and tooltip texts and `EldanAugmentationCategory.tbl`'s names, by `ID`, for
/// `AbilityBook.GetEldanAugmentationData`.
#[allow(clippy::type_complexity)]
fn amp_text_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> (HashMap<u32, (String, String)>, HashMap<u32, String>) {
    let amps = table(fs, ELDAN_AUGMENTATION)
        .and_then(|t| {
            let cols = ["ID", "localizedTextIdTitle", "localizedTextIdTooltip"];
            let [id, title, tooltip] = columns(&t, ELDAN_AUGMENTATION, cols)?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), (text(t.u32(r, title)), text(t.u32(r, tooltip))))).collect())
        })
        .unwrap_or_default();
    let categories = table(fs, ELDAN_AUGMENTATION_CATEGORY)
        .and_then(|t| {
            let [id, name] = columns(&t, ELDAN_AUGMENTATION_CATEGORY, ["ID", "localizedTextIdName"])?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect())
        })
        .unwrap_or_default();
    (amps, categories)
}

/// `Prerequisite.localizedTextIdFailure`'s text by `ID`, for the rows that have one (`strPrereqFailure`).
fn prerequisite_failure_texts(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(t) = table(fs, PREREQUISITE) else { return HashMap::new() };
    let Some([id, failure]) = columns(&t, PREREQUISITE, ["ID", "localizedTextIdFailure"]) else {
        return HashMap::new();
    };
    (0..t.row_count)
        .filter(|&r| t.u32(r, failure) != 0)
        .map(|r| (t.u32(r, id), text(t.u32(r, failure))))
        .filter(|(_, s)| !s.is_empty())
        .collect()
}

/// `Prerequisite.tbl` by `ID`, for the prerequisite checker (`openstar_lua::prerequisite`).
fn prerequisites(fs: &FileSystem) -> openstar_lua::prerequisite::Prerequisites {
    use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
    let Some(t) = table(fs, PREREQUISITE) else { return Default::default() };
    let Some(c) = columns(
        &t,
        PREREQUISITE,
        [
            "ID",
            "flags",
            "prerequisiteTypeId0",
            "prerequisiteTypeId1",
            "prerequisiteTypeId2",
            "prerequisiteComparisonId0",
            "prerequisiteComparisonId1",
            "prerequisiteComparisonId2",
            "objectId0",
            "objectId1",
            "objectId2",
            "value0",
            "value1",
            "value2",
        ],
    ) else {
        return Default::default();
    };
    (0..t.row_count)
        .map(|r| {
            let entry = |i: usize| PrerequisiteEntry {
                kind: t.u32(r, c[2 + i]),
                comparison: t.u32(r, c[5 + i]),
                object: t.u32(r, c[8 + i]),
                value: t.u32(r, c[11 + i]),
            };
            (t.u32(r, c[0]), PrerequisiteRow { flags: t.u32(r, c[1]), entries: [entry(0), entry(1), entry(2)] })
        })
        .collect()
}

/// `Class.tbl`'s or `Race.tbl`'s name text ids by `ID`, for `GameLib.GetClassName` and the quest texts.
fn name_ids(fs: &FileSystem, path: &str) -> HashMap<u32, openstar_lua::player_info::ClassNames> {
    let Some(t) = table(fs, path) else { return HashMap::new() };
    let Some([id, name, female]) = columns(&t, path, ["ID", "localizedTextId", "localizedTextIdNameFemale"]) else {
        return HashMap::new();
    };
    let row = |r| openstar_lua::player_info::ClassNames { name: t.u32(r, name), female: t.u32(r, female) };
    (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect()
}

/// `Class.tbl`'s `vitalEnumResource00`..`07` by `ID`, for `Unit.GetVitalTable`'s names.
/// `Class.tbl` by `ID`: `localizedTextIdResourceAlert00..07` as text, what the client says of a cost the caster
/// cannot pay in that resource (`FUN_1405648a0`, the row's `+0x84..+0xa0`).
fn class_resource_alerts(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, [String; 8]> {
    let Some(t) = table(fs, CLASS) else { return HashMap::new() };
    let cols = [
        "ID",
        "localizedTextIdResourceAlert00",
        "localizedTextIdResourceAlert01",
        "localizedTextIdResourceAlert02",
        "localizedTextIdResourceAlert03",
        "localizedTextIdResourceAlert04",
        "localizedTextIdResourceAlert05",
        "localizedTextIdResourceAlert06",
        "localizedTextIdResourceAlert07",
    ];
    let Some([id, alerts @ ..]) = columns(&t, CLASS, cols) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), alerts.map(|c| text(t.u32(r, c))))).collect()
}

fn class_resources(fs: &FileSystem) -> HashMap<u32, [u32; openstar_lua::CLASS_RESOURCES]> {
    let Some(t) = table(fs, CLASS) else { return HashMap::new() };
    let cols = [
        "ID",
        "vitalEnumResource00",
        "vitalEnumResource01",
        "vitalEnumResource02",
        "vitalEnumResource03",
        "vitalEnumResource04",
        "vitalEnumResource05",
        "vitalEnumResource06",
        "vitalEnumResource07",
    ];
    let Some([id, resources @ ..]) = columns(&t, CLASS, cols) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), resources.map(|c| t.u32(r, c)))).collect()
}

/// `DyeColorRamp.tbl` (`ID`, `localizedTextIdName`, `rampIndex`, `costMultiplier`, `componentMapEnum`, `flags`,
/// `prerequisiteId`) and
/// `ItemDisplay.tbl`'s `dyeChannelFlags` by `ID`, for `Game.Costume` (`openstar_lua::costume`).
fn costume_table_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::costume::CostumeTables {
    use openstar_lua::costume::{CostumeTables, DyeRampRow};
    let mut ramps = HashMap::new();
    if let Some(t) = table(fs, DYE_COLOR_RAMP) {
        let cols =
            ["ID", "localizedTextIdName", "rampIndex", "costMultiplier", "componentMapEnum", "flags", "prerequisiteId"];
        if let Some([id, name, index, cost, map, flags, prerequisite]) = columns(&t, DYE_COLOR_RAMP, cols) {
            for r in 0..t.row_count {
                let row = DyeRampRow {
                    name: text(t.u32(r, name)),
                    ramp_index: t.u32(r, index),
                    cost_multiplier: t.f32(r, cost),
                    component_map: t.u32(r, map),
                    flags: t.u32(r, flags),
                    prerequisite: t.u32(r, prerequisite),
                };
                ramps.insert(t.u32(r, id), row);
            }
        }
    }
    let mut channels = HashMap::new();
    if let Some(t) = table(fs, ITEM_DISPLAY) {
        if let Some([id, flags]) = columns(&t, ITEM_DISPLAY, ["ID", "dyeChannelFlags"]) {
            channels = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect();
        }
    }
    CostumeTables::new(ramps, channels)
}

/// `Class.tbl`'s innate ability tiers and `mechanic` by `ID`, for `GameLib.GetClassInnateAbilitySpells`,
/// `IsSpellSurgeActive` and `IsOverdriveActive`.
/// `PvPRatingFloor.tbl` in table order, with the labels' texts, for `MatchMakingLib.GetPvpRatingByType`.
fn pvp_rating_floor_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> Vec<openstar_lua::pvp_rating::PvpRatingFloorRow> {
    let Some(t) = table(fs, PVP_RATING_FLOOR) else { return Vec::new() };
    let cols = ["ID", "flags", "pvpRatingTypeEnum", "floorValue", "localizedTextIdLabel"];
    let Some([id, flags, kind, floor, label]) = columns(&t, PVP_RATING_FLOOR, cols) else { return Vec::new() };
    (0..t.row_count)
        .map(|r| openstar_lua::pvp_rating::PvpRatingFloorRow {
            id: t.u32(r, id),
            flags: t.u32(r, flags),
            rating_type: t.u32(r, kind),
            floor_value: t.u32(r, floor),
            label: text(t.u32(r, label)),
        })
        .collect()
}

/// `TargetMarker.tbl`'s ids and icons, in table order, for `GameLib`'s target marker natives.
fn target_markers(fs: &FileSystem) -> Vec<openstar_lua::target_marker::TargetMarkerRow> {
    let Some(t) = table(fs, TARGET_MARKER) else { return Vec::new() };
    let Some([id, icon]) = columns(&t, TARGET_MARKER, ["ID", "iconPath"]) else { return Vec::new() };
    (0..t.row_count)
        .map(|r| openstar_lua::target_marker::TargetMarkerRow { id: t.u32(r, id), icon: t.str(r, icon) })
        .collect()
}

fn class_innates(fs: &FileSystem) -> HashMap<u32, openstar_lua::innate::ClassInnate> {
    let Some(t) = table(fs, CLASS) else { return HashMap::new() };
    let Some(c) = columns(
        &t,
        CLASS,
        [
            "ID",
            "spell4IdInnateAbilityActive00",
            "spell4IdInnateAbilityActive01",
            "spell4IdInnateAbilityActive02",
            "spell4IdInnateAbilityPassive00",
            "spell4IdInnateAbilityPassive01",
            "spell4IdInnateAbilityPassive02",
            "prerequisiteIdInnateAbility00",
            "prerequisiteIdInnateAbility01",
            "prerequisiteIdInnateAbility02",
            "mechanic",
            "spell4IdAttackPrimary00",
            "spell4IdAttackUnarmed00",
        ],
    ) else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let three = |at: usize| [t.u32(r, c[at]), t.u32(r, c[at + 1]), t.u32(r, c[at + 2])];
            let innate = openstar_lua::innate::ClassInnate::from_row(three(1), three(4), three(7));
            let attacks = [t.u32(r, c[11]), t.u32(r, c[12])];
            (t.u32(r, c[0]), innate.with_mechanic(t.u32(r, c[10])).with_attacks(attacks))
        })
        .collect()
}

/// `XpPerLevel.abilityPointsPerLevel` by `ID`, for prerequisite type 224 (`FUN_14049efc0`).
fn level_ability_points(fs: &FileSystem) -> HashMap<u32, u32> {
    let Some(t) = table(fs, XP_PER_LEVEL) else { return HashMap::new() };
    let Some([id, points]) = columns(&t, XP_PER_LEVEL, ["ID", "abilityPointsPerLevel"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, points))).collect()
}

/// `ActionSlotPrereq.tbl`'s `(slotIndex, prerequisiteIdUnlock)` rows, for `ActionSetLib.IsSlotUnlocked`. The client
/// refuses a table of more than 12 rows (`FUN_1404aaba0`).
/// `XpPerLevel.tbl` in row order: (`ID`, `minXpForLevel`), for the XP globals (`xp.rs`, `FUN_140029820`).
fn xp_levels(fs: &FileSystem) -> Vec<(u32, u32)> {
    let Some(t) = table(fs, XP_PER_LEVEL) else { return Vec::new() };
    let Some([id, min]) = columns(&t, XP_PER_LEVEL, ["ID", "minXpForLevel"]) else { return Vec::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, min))).collect()
}

fn action_slot_prerequisites(fs: &FileSystem) -> Vec<(u32, u32)> {
    let Some(t) = table(fs, ACTION_SLOT_PREREQ) else { return Vec::new() };
    let Some([slot, prereq]) = columns(&t, ACTION_SLOT_PREREQ, ["slotIndex", "prerequisiteIdUnlock"]) else {
        return Vec::new();
    };
    if t.row_count > 12 {
        log::warn!("{ACTION_SLOT_PREREQ}: {} rows, more than the client's 12", t.row_count);
        return Vec::new();
    }
    (0..t.row_count).map(|r| (t.u32(r, slot), t.u32(r, prereq))).collect()
}

/// `UnitVehicle.tbl` and `ModelSequenceBySeatPosture.tbl`.
fn vehicles(fs: &FileSystem) -> openstar_lua::openstar_rules::Vehicles {
    let (Some(rows), Some(postures)) = (table(fs, UNIT_VEHICLE), table(fs, SEAT_POSTURES)) else {
        return Default::default();
    };
    openstar_lua::openstar_rules::Vehicles::read(&rows, &postures).unwrap_or_else(|e| {
        log::warn!("vehicles: {e}");
        Default::default()
    })
}

/// `CollectiblesLib.GetMountList`'s data (`collectibles.rs`): the base ids of the `Spell4.tbl` rows tagged 5 in
/// row order (`FUN_14055e180`, spell manager `+0x7f0`), the first `effectType` 36 record of each of their spells
/// in `Spell4Effects.tbl` row order, and the `UnitVehicle` type and flags of the creatures those effects name.
fn mount_data(fs: &FileSystem, creature2: Option<&Tbl>) -> openstar_lua::MountData {
    use openstar_lua::{MountData, MountEffect};
    const MOUNT_TAG: u32 = 5;
    const MOUNT_EFFECT: u32 = 36;
    const VANITY_PET_TAG: u32 = 10;
    const VANITY_PET_EFFECT: u32 = 137;
    const PET_FLAIR_EFFECT: u32 = 123;
    let mut out = MountData::default();
    let Some(spell4) = table(fs, SPELL4) else { return out };
    let Some([id, base, t0, t1, t2, t3, t4]) = columns(
        &spell4,
        SPELL4,
        ["ID", "spell4BaseIdBaseSpell", "spell4TagId00", "spell4TagId01", "spell4TagId02", "spell4TagId03", "spell4TagId04"],
    ) else {
        return out;
    };
    let mut mount_spells = std::collections::HashSet::new();
    let mut pet_spells = std::collections::HashSet::new();
    for r in 0..spell4.row_count {
        let tags = [t0, t1, t2, t3, t4].map(|c| spell4.u32(r, c));
        if tags.contains(&MOUNT_TAG) {
            out.bases.push(spell4.u32(r, base));
            mount_spells.insert(spell4.u32(r, id));
        }
        if tags.contains(&VANITY_PET_TAG) {
            out.vanity_pets.push(spell4.u32(r, base));
            pet_spells.insert(spell4.u32(r, id));
        }
    }
    if let Some(e) = table(fs, SPELL4_EFFECTS) {
        if let Some([spell, kind, d0, d3, d4]) =
            columns(&e, SPELL4_EFFECTS, ["spellId", "effectType", "dataBits00", "dataBits03", "dataBits04"])
        {
            for r in 0..e.row_count {
                let s = e.u32(r, spell);
                if e.u32(r, kind) == MOUNT_EFFECT && mount_spells.contains(&s) {
                    out.effects
                        .entry(s)
                        .or_insert(MountEffect { data0: e.u32(r, d0), data3: e.u32(r, d3), data4: e.u32(r, d4) });
                }
                if e.u32(r, kind) == VANITY_PET_EFFECT && pet_spells.contains(&s) {
                    out.pet_creatures.entry(s).or_insert(e.u32(r, d0));
                }
                if e.u32(r, kind) == PET_FLAIR_EFFECT {
                    out.flairs.entry(s).or_insert(e.u32(r, d0));
                }
            }
        }
    }
    let vehicles: HashMap<u32, (u32, u32)> = table(fs, UNIT_VEHICLE)
        .and_then(|v| {
            let [vid, kind, flags] = columns(&v, UNIT_VEHICLE, ["ID", "vehicleTypeEnum", "flags"])?;
            Some((0..v.row_count).map(|r| (v.u32(r, vid), (v.u32(r, kind), v.u32(r, flags)))).collect())
        })
        .unwrap_or_default();
    if let Some(c) = creature2 {
        if let Some([cid, vehicle]) = columns(c, CREATURE2, ["ID", "unitVehicleId"]) {
            let wanted: std::collections::HashSet<u32> = out.effects.values().map(|e| e.data0).collect();
            for r in 0..c.row_count {
                let creature = c.u32(r, cid);
                if wanted.contains(&creature) {
                    if let Some(&v) = vehicles.get(&c.u32(r, vehicle)) {
                        out.vehicles.insert(creature, v);
                    }
                }
            }
        }
    }
    log::info!(
        "mounts: {} tagged spells, {} with a mount effect, {} vehicles; vanity pets: {} tagged spells, {} with a pet effect",
        out.bases.len(),
        out.effects.len(),
        out.vehicles.len(),
        out.vanity_pets.len(),
        out.pet_creatures.len()
    );
    out
}

/// `StoreDisplayInfo.tbl` with its cameras' names and its `StoreKeyword.tbl` rows, and `StoreLink.tbl`, for the store's
/// offers.
fn store_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::store_offers::StoreTables {
    use openstar_lua::store_offers::{StoreDisplayRow, StoreLinkRow, StoreTables};
    const DISPLAY: &str = "ClientData://DB/StoreDisplayInfo.tbl";
    const CAMERA: &str = "ClientData://DB/ModelCamera.tbl";
    const KEYWORD: &str = "ClientData://DB/StoreKeyword.tbl";
    const LINK: &str = "ClientData://DB/StoreLink.tbl";
    let mut out = StoreTables::default();
    let mut cameras = HashMap::new();
    if let Some(t) = table(fs, CAMERA) {
        if let Some([id, name]) = columns(&t, CAMERA, ["ID", "EnumName"]) {
            cameras = (0..t.row_count).map(|r| (t.u32(r, id), t.str(r, name))).collect();
        }
    }
    if let Some(t) = table(fs, DISPLAY) {
        let names = ["ID", "displayType", "displayValue", "modelCameraId", "localizedTextIdName"];
        if let Some([id, kind, value, camera, name]) = columns(&t, DISPLAY, names) {
            for r in 0..t.row_count {
                let row = StoreDisplayRow {
                    kind: t.u32(r, kind),
                    value: t.u32(r, value),
                    camera_id: t.u32(r, camera),
                    camera: cameras.get(&t.u32(r, camera)).cloned().unwrap_or_default(),
                    name: text(t.u32(r, name)),
                    keywords: Vec::new(),
                };
                out.displays.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, KEYWORD) {
        if let Some([display, keyword]) = columns(&t, KEYWORD, ["storeDisplayInfoId", "keyword"]) {
            for r in 0..t.row_count {
                if let Some(row) = out.displays.get_mut(&t.u32(r, display)) {
                    row.keywords.push(t.str(r, keyword).to_lowercase());
                }
            }
        }
    }
    if let Some(t) = table(fs, LINK) {
        if let Some([id, category, item]) = columns(&t, LINK, ["ID", "categoryData", "accountItemId"]) {
            let link = |r| StoreLinkRow { category: t.u32(r, category), account_item: t.u32(r, item) };
            out.links = (0..t.row_count).map(|r| (t.u32(r, id), link(r))).collect();
        }
    }
    // FUN_14044ad50: an account item with a `storeIdentifierUpsell` has a link of its own, by its row's place.
    if let Some(t) = table(fs, ACCOUNT_ITEM) {
        if let Some([id, upsell]) = columns(&t, ACCOUNT_ITEM, ["ID", "storeIdentifierUpsell"]) {
            let named = (0..t.row_count).filter(|&r| !t.str(r, upsell).is_empty());
            out.links.extend(named.map(|r| {
                let link = openstar_lua::store_offers::FIRST_UPSELL_LINK + r as u32;
                (link, StoreLinkRow { category: 0, account_item: t.u32(r, id) })
            }));
        }
    }
    out
}

/// `AccountItem.tbl` and `Entitlement.tbl` by `ID`, for `AccountItemLib.GetPendingAccountItemGroups`.
fn account_item_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::AccountItemTables {
    use openstar_lua::{AccountItemRow, AccountItemTables, EntitlementRow};
    let mut out = AccountItemTables::default();
    if let Some(t) = table(fs, ACCOUNT_ITEM) {
        if let Some([id, flags, item, ent, count, scope, event, currency, amount, icon, prereq, cooldown, display, needs, unlocks]) = columns(
            &t,
            ACCOUNT_ITEM,
            [
                "ID",
                "flags",
                "item2Id",
                "entitlementId",
                "entitlementCount",
                "entitlementScopeEnum",
                "instantEventEnum",
                "accountCurrencyEnum",
                "accountCurrencyAmount",
                "buttonIcon",
                "prerequisiteId",
                "accountItemCooldownGroupId",
                "storeDisplayInfoId",
                "entitlementIdPurchase",
                "genericUnlockSetId",
            ],
        ) {
            out.items = (0..t.row_count)
                .map(|r| {
                    let row = AccountItemRow {
                        flags: t.u32(r, flags),
                        item_id: t.u32(r, item),
                        entitlement_id: t.u32(r, ent),
                        entitlement_count: t.u32(r, count),
                        entitlement_scope: t.u32(r, scope),
                        instant_event: t.u32(r, event),
                        account_currency: t.u32(r, currency),
                        account_currency_amount: t.u64(r, amount),
                        button_icon: t.str(r, icon),
                        prerequisite_id: t.u32(r, prereq),
                        cooldown_group: t.u32(r, cooldown),
                        store_display: t.u32(r, display),
                        purchase_entitlement: t.u32(r, needs),
                        unlock_set: t.u32(r, unlocks),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ENTITLEMENT) {
        if let Some([id, max, flags, name, desc, icon]) = columns(
            &t,
            ENTITLEMENT,
            ["ID", "maxCount", "flags", "localizedTextIdName", "localizedTextIdDescription", "buttonIcon"],
        )
        {
            out.entitlements = (0..t.row_count)
                .map(|r| {
                    let row = EntitlementRow {
                        max_count: t.u32(r, max),
                        flags: t.u32(r, flags),
                        name: text(t.u32(r, name)),
                        description: text(t.u32(r, desc)),
                        button_icon: t.str(r, icon),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    out
}

/// `BindPoint.tbl`: each row's name (`localizedTextId`) by `ID`, for `GameLib.HasBindPoint` / `GetBindPoint`.
fn bind_point_names(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(t) = table(fs, BIND_POINT) else { return HashMap::new() };
    let Some([id, name]) = columns(&t, BIND_POINT, ["ID", "localizedTextId"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// `BugSubcategory.tbl` grouped by `bugCategoryId` (ascending), each category named from `BugCategory.tbl`, as
/// `GameLib.GetErrorCategories` (`FUN_1406ffbf0`) lists them.
fn bug_category_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<openstar_lua::bug_report::BugCategory> {
    let (Some(c), Some(s)) = (table(fs, BUG_CATEGORY), table(fs, BUG_SUBCATEGORY)) else { return Vec::new() };
    let (Some([cid, cname]), Some([sid, scat, sname])) = (
        columns(&c, BUG_CATEGORY, ["ID", "localizedTextId"]),
        columns(&s, BUG_SUBCATEGORY, ["ID", "bugCategoryId", "localizedTextId"]),
    ) else {
        return Vec::new();
    };
    let names: HashMap<u32, u32> = (0..c.row_count).map(|r| (c.u32(r, cid), c.u32(r, cname))).collect();
    let mut groups: BTreeMap<u32, Vec<(u32, String)>> = BTreeMap::new();
    for r in 0..s.row_count {
        groups.entry(s.u32(r, scat)).or_default().push((s.u32(r, sid), text(s.u32(r, sname))));
    }
    groups
        .into_iter()
        .filter_map(|(id, subcategories)| {
            let name = text(*names.get(&id)?);
            Some(openstar_lua::bug_report::BugCategory { id, name, subcategories })
        })
        .collect()
}

/// `GuildPermission.tbl`, `GuildPerk.tbl` and `GuildStandardPart.tbl` in row order with their texts, and the boss tokens'
/// spells, for `GuildLib`.
fn guild_table_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::guild::GuildTables {
    let mut out = openstar_lua::guild::GuildTables::default();
    let names = [
        "ID",
        "luaVariable",
        "localizedTextIdName",
        "localizedTextIdDescription",
        "guildTypeEnumFlags",
        "displayIndex",
        "localizedTextIdCommand",
    ];
    if let Some(t) = table(fs, GUILD_PERMISSION) {
        if let Some([id, lua, name, desc, flags, index, command]) = columns(&t, GUILD_PERMISSION, names) {
            out.permissions = (0..t.row_count)
                .map(|r| openstar_lua::guild::GuildPermission {
                    id: t.u32(r, id),
                    lua_variable: t.str(r, lua),
                    name: text(t.u32(r, name)),
                    description: text(t.u32(r, desc)),
                    type_flags: t.u32(r, flags),
                    display_index: t.u32(r, index),
                    command: text(t.u32(r, command)),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, GUILD_PERK) {
        let names = [
            "ID",
            "localizedTextIdTitle",
            "localizedTextIdDescription",
            "luaSprite",
            "purchaseInfluenceCost",
            "activateInfluenceCost",
            "achievementIdRequired",
            "spell4IdActivate",
        ];
        let required = ["guildPerkIdRequired00", "guildPerkIdRequired01", "guildPerkIdRequired02"];
        if let (Some([id, title, desc, sprite, buy, activate, achievement, activation]), Some(required)) =
            (columns(&t, GUILD_PERK, names), columns(&t, GUILD_PERK, required))
        {
            out.perks = (0..t.row_count)
                .map(|r| openstar_lua::guild::GuildPerkRow {
                    id: t.u32(r, id),
                    title: text(t.u32(r, title)),
                    description: text(t.u32(r, desc)),
                    sprite: t.str(r, sprite),
                    purchase_cost: t.u32(r, buy),
                    activate_cost: t.u32(r, activate),
                    activation: t.u32(r, activation),
                    required: required.map(|c| t.u32(r, c)),
                    achievement: t.u32(r, achievement),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_WARPLOT_BOSS_TOKEN) {
        if let Some([id, spell]) = columns(&t, HOUSING_WARPLOT_BOSS_TOKEN, ["ID", "spell4IdSummon"]) {
            out.boss_tokens = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, spell))).collect();
        }
    }
    if let Some(t) = table(fs, GUILD_STANDARD_PART) {
        let names = ["ID", "guildStandardPartTypeEnum", "localizedTextIdName", "itemDisplayIdStandard"];
        if let Some([id, kind, name, display]) = columns(&t, GUILD_STANDARD_PART, names) {
            out.standard_parts = (0..t.row_count).map(|r| t.u32(r, id)).collect();
            out.standard_part_rows = (0..t.row_count)
                .map(|r| openstar_lua::guild::GuildStandardPartRow {
                    id: t.u32(r, id),
                    part_type: t.u32(r, kind),
                    name: text(t.u32(r, name)),
                    display: t.u32(r, display),
                })
                .collect();
        }
    }
    out
}

/// `ClientSideInteraction.tbl` with its texts, and which row each `Spell4Base` row names.
fn csi_tables(fs: &FileSystem, base: Option<&Tbl>, text: &dyn Fn(u32) -> String) -> openstar_lua::csi::CsiTables {
    use openstar_lua::csi::{CsiKind, CsiRow, CsiTables};
    let mut out = CsiTables::default();
    if let Some((t, [id, row])) =
        base.and_then(|t| Some((t, columns(t, SPELL4_BASE, ["ID", "clientSideInteractionId"])?)))
    {
        out.by_base = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, row))).filter(|&(_, row)| row != 0).collect();
    }
    let path = CLIENT_SIDE_INTERACTION;
    let Some(t) = table(fs, path) else { return out };
    let names = [
        "ID", "interactionType", "threshold", "duration", "incrementValue", "windowSize", "decay", "flags", "tapTime0",
        "tapTime1", "localizedTextIdContext",
    ];
    let own = ["visualEffectId0", "visualEffectId1", "visualEffectId2", "visualEffectId3"];
    let (Some(c), Some(own), Some(target), Some(caster)) = (
        columns(&t, path, names),
        columns(&t, path, own),
        numbered_columns::<5>(&t, path, "visualEffectIdTarget"),
        numbered_columns::<5>(&t, path, "visualEffectIdCaster"),
    ) else {
        return out;
    };
    for r in 0..t.row_count {
        let [id, kind, threshold, duration_ms, increment, window, decay, flags, tap0, tap1, context] = c.map(|c| t.u32(r, c));
        let Some(kind) = CsiKind::new(kind) else { continue };
        let row = CsiRow {
            id,
            kind,
            threshold,
            duration_ms,
            increment,
            window,
            decay,
            flags,
            tap_times: [tap0, tap1],
            effects: own.map(|c| t.u32(r, c)),
            target_effects: target.map(|c| t.u32(r, c)),
            caster_effects: caster.map(|c| t.u32(r, c)),
            context: text(context),
        };
        out.rows.insert(id, std::sync::Arc::new(row));
    }
    out
}

/// The columns `<prefix>00`, `<prefix>01`, ... of `t`, or `None` (with a warning) if one is missing.
fn numbered_columns<const N: usize>(t: &Tbl, path: &str, prefix: &str) -> Option<[usize; N]> {
    let names: [String; N] = std::array::from_fn(|i| format!("{prefix}{i:02}"));
    columns(t, path, names.each_ref().map(String::as_str))
}

/// `ColorShift.tbl` and the housing decor, plug, contribution and warplot plug tables with their texts, for
/// `HousingLib`.
fn housing_table_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::housing::HousingTables {
    use openstar_lua::housing::{ColorShiftRow, ContributionInfoRow, DecorInfoRow, PlugItemRow, WarplotPlugInfoRow};
    let mut out = openstar_lua::housing::HousingTables::default();
    if let Some(t) = table(fs, COLOR_SHIFT) {
        if let Some([id, name, swatch]) = columns(&t, COLOR_SHIFT, ["ID", "localizedTextId", "previewSwatchIcon"]) {
            out.color_shifts = (0..t.row_count)
                .map(|r| (t.u32(r, id), ColorShiftRow { name: text(t.u32(r, name)), preview_swatch: t.str(r, swatch) }))
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_DECOR_INFO) {
        let names = [
            "ID", "housingDecorTypeId", "hookTypeId", "localizedTextIdName", "flags", "hookAssetId", "cost",
            "costCurrencyTypeId", "prerequisiteIdUnlock", "spell4IdInteriorBuff", "housingDecorLimitCategoryId",
            "minScale", "maxScale",
        ];
        if let Some([id, kind, hook, name, flags, asset, cost, currency, prereq, buff, limit, min, max]) =
            columns(&t, HOUSING_DECOR_INFO, names)
        {
            out.decor = (0..t.row_count)
                .map(|r| DecorInfoRow {
                    id: t.u32(r, id),
                    decor_type: t.u32(r, kind),
                    hook_type: t.u32(r, hook),
                    name: text(t.u32(r, name)),
                    flags: t.u32(r, flags),
                    hook_asset_id: t.u32(r, asset),
                    cost: t.u32(r, cost),
                    currency_type: t.u32(r, currency),
                    prerequisite_unlock: t.u32(r, prereq),
                    interior_buff: t.u32(r, buff),
                    limit_category: t.u32(r, limit),
                    min_scale: t.f32(r, min),
                    max_scale: t.f32(r, max),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_PLUG_ITEM) {
        let names = [
            "ID", "housingPlotTypeId", "localizedTextIdName", "localizedTextIdTooltip", "flags",
            "housingUpkeepTypeEnum", "prerequisiteIdUnlock", "accountItemIdUpsell", "housingPlugItemIdNextUpgrade",
        ];
        let p = HOUSING_PLUG_ITEM;
        let shots = numbered_columns::<5>(&t, p, "screenshotSprite");
        let contrib = numbered_columns::<5>(&t, p, "housingContributionInfoId");
        let upkeep = numbered_columns::<5>(&t, p, "housingContributionInfoIdUpkeepCost");
        let prereqs = numbered_columns::<3>(&t, p, "prerequisiteId");
        let tips = numbered_columns::<3>(&t, p, "localizedTextIdPrereqTooltip");
        let numbered = shots.zip(contrib).zip(upkeep).zip(prereqs).zip(tips);
        let provided = numbered_columns::<5>(&t, p, "housingResourceIdProvided");
        let needed = numbered_columns::<3>(&t, p, "housingResourceIdPrerequisite");
        if let (
            Some([id, plot, name, tip, flags, upkeep_type, unlock, upsell, next]),
            Some(((((shots, contrib), upkeep), prereqs), tips)),
            Some((provided, needed)),
        ) = (columns(&t, p, names), numbered, provided.zip(needed))
        {
            out.plug_items = (0..t.row_count)
                .map(|r| {
                    let row = PlugItemRow {
                        plot_type: t.u32(r, plot),
                        name: text(t.u32(r, name)),
                        tooltip: text(t.u32(r, tip)),
                        flags: t.u32(r, flags),
                        screenshots: shots.map(|c| t.str(r, c)),
                        upkeep_type: t.u32(r, upkeep_type),
                        contributions: contrib.map(|c| t.u32(r, c)),
                        upkeep_contributions: upkeep.map(|c| t.u32(r, c)),
                        prerequisites: prereqs.map(|c| t.u32(r, c)),
                        prerequisite_tooltips: tips.map(|c| text(t.u32(r, c))),
                        prerequisite_unlock: t.u32(r, unlock),
                        upsell: t.u32(r, upsell),
                        next_upgrade: t.u32(r, next),
                        resources_provided: provided.map(|c| t.u32(r, c)),
                        resources_needed: needed.map(|c| t.u32(r, c)),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_CONTRIBUTION_INFO) {
        let names = [
            "ID", "housingContributionTypeId", "contributionPointRequirement", "item2IdTier00",
            "contributionPointValueTier00",
        ];
        let items = numbered_columns::<5>(&t, HOUSING_CONTRIBUTION_INFO, "item2IdTier");
        if let (Some([id, kind, points, item, value]), Some(items)) = (columns(&t, HOUSING_CONTRIBUTION_INFO, names), items) {
            out.contributions = (0..t.row_count)
                .map(|r| {
                    let row = ContributionInfoRow {
                        kind: t.u32(r, kind),
                        point_requirement: t.u32(r, points),
                        item: t.u32(r, item),
                        point_value: t.u32(r, value),
                        items: items.map(|c| t.u32(r, c)),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_WARPLOT_PLUG_INFO) {
        let p = HOUSING_WARPLOT_PLUG_INFO;
        let upgrades = numbered_columns::<3>(&t, p, "upgradeCost");
        let spells = numbered_columns::<3>(&t, p, "spell4IdAbility");
        if let (Some([plug, cost]), Some(upgrades), Some(spells)) =
            (columns(&t, p, ["housingPlugItemId", "maintenanceCost"]), upgrades, spells)
        {
            out.warplot_plugs = (0..t.row_count)
                .map(|r| WarplotPlugInfoRow {
                    plug_item: t.u32(r, plug),
                    maintenance_cost: t.u32(r, cost),
                    upgrade_costs: upgrades.map(|c| t.u32(r, c)),
                    abilities: spells.map(|c| t.u32(r, c)),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_MANNEQUIN_POSE) {
        let p = HOUSING_MANNEQUIN_POSE;
        if let Some([id, name, sequence]) = columns(&t, p, ["ID", "localizedTextId", "modelSequenceId"]) {
            out.mannequin_poses =
                (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)), t.u32(r, sequence))).collect();
        }
    }
    residence_table_rows(fs, text, &mut out);
    log::info!(
        "housing: {} colour shifts, {} decor rows, {} plug items, {} contributions, {} warplot plugs",
        out.color_shifts.len(),
        out.decor.len(),
        out.plug_items.len(),
        out.contributions.len(),
        out.warplot_plugs.len()
    );
    out
}

/// The tables the residences read: the wallpapers, the properties with their plots, the houses' default remodels, and the
/// decor's types and limits.
fn residence_table_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String, out: &mut openstar_lua::housing::HousingTables) {
    use openstar_lua::housing::{HouseRow, PropertyRow, WallpaperRow};
    if let Some(t) = table(fs, HOUSING_WALLPAPER_INFO) {
        let names = [
            "ID", "localizedTextId", "cost", "costCurrencyTypeId", "flags", "prerequisiteIdUnlock", "prerequisiteIdUse",
            "unlockIndex", "accountItemIdUpsell",
        ];
        if let Some([id, name, cost, currency, flags, unlock, usage, index, upsell]) =
            columns(&t, HOUSING_WALLPAPER_INFO, names)
        {
            out.wallpapers = (0..t.row_count)
                .map(|r| WallpaperRow {
                    id: t.u32(r, id),
                    name: text(t.u32(r, name)),
                    cost: t.u32(r, cost),
                    currency_type: t.u32(r, currency),
                    flags: t.u32(r, flags),
                    prerequisite_unlock: t.u32(r, unlock),
                    prerequisite_use: t.u32(r, usage),
                    unlock_index: t.u32(r, index),
                    upsell: t.u32(r, upsell),
                })
                .collect();
        }
    }
    let mut main_sockets = HashMap::new();
    if let Some(t) = table(fs, HOUSING_PLOT_INFO) {
        let names = ["ID", "worldSocketId", "plotType", "housingPropertyInfoId", "housingPropertyPlotIndex"];
        if let Some([id, socket, kind, property, index]) = columns(&t, HOUSING_PLOT_INFO, names) {
            out.plots = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
            // A residence's main plot (`FUN_1405a9f40`).
            let mains = (0..t.row_count).filter(|&r| t.u32(r, index) == 0 && matches!(t.u32(r, kind), 42 | 52 | 54));
            main_sockets = mains.map(|r| (t.u32(r, property), t.u32(r, socket))).collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_PROPERTY_INFO) {
        let sockets: HashMap<u32, [u32; 4]> = table(fs, WORLD_SOCKET)
            .and_then(|t| {
                let [id, bounds @ ..] = columns(&t, WORLD_SOCKET, ["ID", "bounds0", "bounds1", "bounds2", "bounds3"])?;
                Some((0..t.row_count).map(|r| (t.u32(r, id), bounds.map(|c| t.u32(r, c)))).collect())
            })
            .unwrap_or_default();
        let names = ["ID", "worldZoneId", "worldLocation2Id", "housingFacingEnum"];
        if let Some([id, zone, location, facing]) = columns(&t, HOUSING_PROPERTY_INFO, names) {
            out.properties = (0..t.row_count)
                .map(|r| {
                    let main_socket = main_sockets.get(&t.u32(r, id)).copied().unwrap_or(0);
                    let row = PropertyRow {
                        zone: t.u32(r, zone),
                        location: t.u32(r, location),
                        main_socket,
                        main_bounds: sockets.get(&main_socket).copied().unwrap_or_default(),
                        facing: t.u32(r, facing),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_RESIDENCE_INFO) {
        let names = [
            "ID", "housingDecorInfoIdDefaultRoof", "housingDecorInfoIdDefaultEntryway", "housingDecorInfoIdDefaultDoor",
            "housingWallpaperInfoIdDefault",
        ];
        if let Some([id, roof, entryway, door, wallpaper]) = columns(&t, HOUSING_RESIDENCE_INFO, names) {
            let row = |r| HouseRow {
                roof: t.u32(r, roof),
                entryway: t.u32(r, entryway),
                door: t.u32(r, door),
                wallpaper: t.u32(r, wallpaper),
            };
            out.houses = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_DECOR_TYPE) {
        if let Some([id, name, key]) = columns(&t, HOUSING_DECOR_TYPE, ["ID", "localizedTextId", "luaString"]) {
            out.decor_types = (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)), t.str(r, key))).collect();
        }
    }
    if let Some(t) = table(fs, HOUSING_DECOR_LIMIT_CATEGORY) {
        if let Some([id, limit]) = columns(&t, HOUSING_DECOR_LIMIT_CATEGORY, ["ID", "decorLimit"]) {
            out.decor_limits = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, limit))).collect();
        }
    }
}

/// `TicketCategory.tbl` and `TicketSubCategory.tbl` with their texts, for the `PlayerTicket_*` globals.
fn ticket_category_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::bug_report::TicketTables {
    let named = |id: u32| Some(text(id)).filter(|s| !s.is_empty());
    let mut out = openstar_lua::bug_report::TicketTables::default();
    if let Some(t) = table(fs, TICKET_CATEGORY) {
        if let Some([id, name]) = columns(&t, TICKET_CATEGORY, ["ID", "localizedTextId"]) {
            out.categories = (0..t.row_count).map(|r| (t.u32(r, id), named(t.u32(r, name)))).collect();
        }
    }
    if let Some(t) = table(fs, TICKET_SUBCATEGORY) {
        if let Some([id, cat, name]) = columns(&t, TICKET_SUBCATEGORY, ["ID", "ticketCategoryId", "localizedTextId"]) {
            out.subcategories =
                (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, cat), named(t.u32(r, name)))).collect();
        }
    }
    out
}

/// `Hazard.tbl`, the fields the hazard manager's records (`FUN_1404a5620`), its name map (`FUN_1404a5bc0`) and
/// `HazardsLib.GetHazardActiveList` / `GetHazardDisplayString` read.
fn hazard_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<openstar_lua::hazard::HazardRow> {
    let Some(t) = table(fs, HAZARD) else { return Vec::new() };
    let Some([id, name, tooltip, flags, kind, t0, t1, t2]) = columns(
        &t,
        HAZARD,
        [
            "ID",
            "localizedTextIdName",
            "localizedTextIdTooltip",
            "flags",
            "hazardTypeEnum",
            "meterThreshold00",
            "meterThreshold01",
            "meterThreshold02",
        ],
    ) else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| openstar_lua::hazard::HazardRow {
            id: t.u32(r, id),
            name: text(t.u32(r, name)),
            tooltip: text(t.u32(r, tooltip)),
            flags: t.u32(r, flags),
            hazard_type: t.u32(r, kind),
            thresholds: [t.f32(r, t0), t.f32(r, t1), t.f32(r, t2)],
        })
        .collect()
}

/// `ActionBarShortcutSet.tbl`: each row's (`shortcutTypeNN`, `objectIdNN`) slots, which 0x016C fills a shortcut bar
/// from (`pet`).
fn shortcut_sets(fs: &FileSystem) -> HashMap<u32, openstar_lua::pet::ShortcutSetRow> {
    const PATH: &str = "ClientData://DB/ActionBarShortcutSet.tbl";
    let Some(t) = table(fs, PATH) else { return HashMap::new() };
    let Some([id]) = columns(&t, PATH, ["ID"]) else { return HashMap::new() };
    let names = |prefix: &str| std::array::from_fn::<String, 12, _>(|i| format!("{prefix}{i:02}"));
    let (types, objects) = (names("shortcutType"), names("objectId"));
    let Some(types) = columns(&t, PATH, types.each_ref().map(String::as_str)) else { return HashMap::new() };
    let Some(objects) = columns(&t, PATH, objects.each_ref().map(String::as_str)) else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| (t.u32(r, id), std::array::from_fn(|i| (t.u32(r, types[i]), t.u32(r, objects[i])))))
        .collect()
}

/// `TaxiNode.tbl`, which `GameLib.GetRapidTransportDestinationsForWorld` (`taxi`) lists.
fn taxi_node_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<openstar_lua::taxi::TaxiNodeRow> {
    const PATH: &str = "ClientData://DB/TaxiNode.tbl";
    let Some(t) = table(fs, PATH) else { return Vec::new() };
    let cols = [
        "ID", "localizedTextId", "taxiNodeTypeEnum", "flags", "flightPathTypeEnum", "taxiNodeFactionEnum",
        "worldLocation2Id", "contentTier", "autoUnlockLevel", "recommendedMinLevel", "recommendedMaxLevel",
    ];
    let Some([id, name, kind, flags, flight, faction, location, tier, unlock, min, max]) = columns(&t, PATH, cols)
    else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| openstar_lua::taxi::TaxiNodeRow {
            id: t.u32(r, id),
            name: text(t.u32(r, name)),
            node_type: t.u32(r, kind),
            flags: t.u32(r, flags),
            flight_path_type: t.u32(r, flight),
            faction: t.u32(r, faction),
            world_location: t.u32(r, location),
            content_tier: t.u32(r, tier),
            auto_unlock_level: t.u32(r, unlock),
            min_level: t.u32(r, min),
            max_level: t.u32(r, max),
        })
        .collect()
}

/// `GenericUnlockEntry.tbl`, `GenericUnlockSet.tbl` and `Item2.tbl`'s `genericUnlockSetId`, which the generic
/// unlock manager (`generic_unlock`) is built from.
fn generic_unlock_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::generic_unlock::GenericUnlocks {
    use openstar_lua::generic_unlock::{GenericUnlockEntryRow, GenericUnlockSetRow, GenericUnlocks};
    const ENTRY: &str = "ClientData://DB/GenericUnlockEntry.tbl";
    const SET: &str = "ClientData://DB/GenericUnlockSet.tbl";
    let mut entries = Vec::new();
    if let Some(t) = table(fs, ENTRY) {
        let cols = [
            "ID", "localizedTextIdDescription", "spriteIcon", "spritePreview", "genericUnlockTypeEnum",
            "unlockObject",
        ];
        if let Some([id, desc, icon, preview, kind, object]) = columns(&t, ENTRY, cols) {
            entries = (0..t.row_count)
                .map(|r| GenericUnlockEntryRow {
                    id: t.u32(r, id),
                    description: text(t.u32(r, desc)),
                    sprite_icon: t.str(r, icon),
                    sprite_preview: t.str(r, preview),
                    unlock_type: t.u32(r, kind) as i32,
                    unlock_object: t.u32(r, object),
                })
                .collect();
        }
    }
    let mut sets = Vec::new();
    if let Some(t) = table(fs, SET) {
        let cols = [
            "ID", "genericUnlockScopeEnum", "genericUnlockEntryId00", "genericUnlockEntryId01",
            "genericUnlockEntryId02", "genericUnlockEntryId03", "genericUnlockEntryId04", "genericUnlockEntryId05",
        ];
        if let Some(c) = columns(&t, SET, cols) {
            sets = (0..t.row_count)
                .map(|r| GenericUnlockSetRow {
                    id: t.u32(r, c[0]),
                    scope: t.u32(r, c[1]),
                    entries: std::array::from_fn(|i| t.u32(r, c[2 + i])),
                })
                .collect();
        }
    }
    let mut item_sets = HashMap::new();
    if let Some(t) = table(fs, ITEM2) {
        if let Some([id, set]) = columns(&t, ITEM2, ["ID", "genericUnlockSetId"]) {
            item_sets = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, set))).filter(|&(_, s)| s != 0).collect();
        }
    }
    GenericUnlocks::new(entries, sets, item_sets)
}

/// `CharacterTitle.tbl` and `CharacterTitleCategory.tbl`'s name texts, which the player's titles
/// (`character_title`) read.
fn title_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> (HashMap<u32, openstar_lua::TitleRow>, HashMap<u32, String>) {
    let mut rows = HashMap::new();
    if let Some(t) = table(fs, CHARACTER_TITLE) {
        if let Some([id, category, name, title, lifetime, flags, schedule, spell]) = columns(
            &t,
            CHARACTER_TITLE,
            [
                "ID",
                "characterTitleCategoryId",
                "localizedTextIdName",
                "localizedTextIdTitle",
                "lifeTimeSeconds",
                "playerTitleFlagsEnum",
                "scheduleId",
                "spell4IdActivate",
            ],
        ) {
            for r in 0..t.row_count {
                let row = openstar_lua::TitleRow {
                    category: t.u32(r, category),
                    name: text(t.u32(r, name)),
                    title: text(t.u32(r, title)),
                    lifetime_seconds: t.u32(r, lifetime),
                    flags: t.u32(r, flags),
                    schedule: t.u32(r, schedule),
                    spell: t.u32(r, spell),
                };
                rows.insert(t.u32(r, id), row);
            }
        }
    }
    let mut categories = HashMap::new();
    if let Some(t) = table(fs, CHARACTER_TITLE_CATEGORY) {
        if let Some([id, name]) = columns(&t, CHARACTER_TITLE_CATEGORY, ["ID", "localizedTextId"]) {
            for r in 0..t.row_count {
                categories.insert(t.u32(r, id), text(t.u32(r, name)));
            }
        }
    }
    (rows, categories)
}

/// `Achievement.tbl` by `ID`: what the achievement points (`FUN_140643f00`) and the category set (`FUN_1406449a0`)
/// read.
fn achievement_rows(fs: &FileSystem) -> Vec<(u32, openstar_lua::AchievementRow)> {
    let Some(t) = table(fs, ACHIEVEMENT) else { return Vec::new() };
    let cols = [
        "ID",
        "flags",
        "achievementPointEnum",
        "achievementCategoryId",
        "percCompletionToShow",
        "prerequisiteId",
        "achievementTypeId",
        "objectId",
        "achievementIdParentTier",
        "localizedTextIdTitle",
        "localizedTextIdDesc",
        "localizedTextIdProgress",
    ];
    let more = [
        "worldZoneId", "value", "characterTitleId", "achievementGroupId", "achievementSubGroupId", "objectIdAlt",
        "prerequisiteIdObjective",
    ];
    let (
        Some([id, flags, points, category, perc, prerequisite, type_id, object, parent, title, desc, progress]),
        Some([zone, value, character_title, group, sub_group, object_alt, objective]),
    ) = (columns(&t, ACHIEVEMENT, cols), columns(&t, ACHIEVEMENT, more))
    else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::AchievementRow {
                flags: t.u32(r, flags),
                point_enum: t.u32(r, points),
                category: t.u32(r, category),
                perc_to_show: t.f32(r, perc),
                prerequisite: t.u32(r, prerequisite),
                type_id: t.u32(r, type_id),
                object_id: t.u32(r, object),
                object_alt: t.u32(r, object_alt),
                prerequisite_objective: t.u32(r, objective),
                parent_tier: t.u32(r, parent),
                texts: [t.u32(r, title), t.u32(r, desc), t.u32(r, progress)],
                zone: t.u32(r, zone),
                value: t.u32(r, value),
                character_title: t.u32(r, character_title),
                group: t.u32(r, group),
                sub_group: t.u32(r, sub_group),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// The achievements' checklists, groups and sub groups (`openstar_lua::achievement`).
fn achievement_detail_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::achievement::AchievementDetails {
    use openstar_lua::achievement::{AchievementDetails, ChecklistRow};
    let mut out = AchievementDetails {
        checklist_texts: text_column(fs, ACHIEVEMENT_TEXT, "localizedTextId", text),
        groups: text_column(fs, ACHIEVEMENT_GROUP, "localizedTextId", text),
        sub_groups: text_column(fs, ACHIEVEMENT_SUB_GROUP, "localizedTextId", text),
        ..AchievementDetails::default()
    };
    if let Some(t) = table(fs, ACHIEVEMENT_CHECKLIST) {
        if let Some([achievement, bit, object, preq]) =
            columns(&t, ACHIEVEMENT_CHECKLIST, ["achievementId", "bit", "objectId", "prerequisiteId"])
        {
            for r in 0..t.row_count {
                let row = ChecklistRow { bit: t.u32(r, bit), object: t.u32(r, object), prerequisite: t.u32(r, preq) };
                out.checklists.entry(t.u32(r, achievement)).or_default().push(row);
            }
        }
    }
    out
}

/// `AchievementCategory.tbl` in table order, named, for the category tree (`FUN_1406431b0`).
fn achievement_category_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<openstar_lua::AchievementCategoryRow> {
    let Some(t) = table(fs, ACHIEVEMENT_CATEGORY) else { return Vec::new() };
    let cols = ["ID", "localizedTextId", "achievementCategoryIdParent"];
    let Some([id, name, parent]) = columns(&t, ACHIEVEMENT_CATEGORY, cols) else { return Vec::new() };
    (0..t.row_count)
        .map(|r| openstar_lua::AchievementCategoryRow {
            id: t.u32(r, id),
            name: text(t.u32(r, name)),
            parent: t.u32(r, parent),
        })
        .collect()
}

/// `TradeskillAchievementLayout.tbl` in table order, the tradeskill trees' positions (`FUN_1406431b0`).
fn tradeskill_achievement_layouts(fs: &FileSystem) -> Vec<openstar_lua::achievement::TradeskillLayout> {
    let Some(t) = table(fs, TRADESKILL_ACHIEVEMENT_LAYOUT) else { return Vec::new() };
    let parents: [String; 5] = std::array::from_fn(|i| format!("achievementIdParent{i:02}"));
    let (Some([achievement, x, y]), Some(parents)) = (
        columns(&t, TRADESKILL_ACHIEVEMENT_LAYOUT, ["achievementId", "gridX", "gridY"]),
        columns(&t, TRADESKILL_ACHIEVEMENT_LAYOUT, parents.each_ref().map(String::as_str)),
    ) else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| openstar_lua::achievement::TradeskillLayout {
            achievement: t.u32(r, achievement),
            parents: parents.map(|c| t.u32(r, c)),
            x: t.u32(r, x),
            y: t.u32(r, y),
        })
        .collect()
}

/// `CustomerSurvey.tbl` by `ID`, which the `Game.CustomerSurvey` objects read (`FUN_140240700`).
fn customer_surveys(fs: &FileSystem) -> HashMap<u32, openstar_lua::customer_survey::SurveyRow> {
    let Some(t) = table(fs, CUSTOMER_SURVEY) else { return HashMap::new() };
    let names = [
        "ID",
        "customerSurveyTypeEnum",
        "localizedTextIdOverrideTitle",
        "localizedTextIdQuestion00",
        "localizedTextIdQuestion01",
        "localizedTextIdQuestion02",
    ];
    let Some([id, kind, title, questions @ ..]) = columns(&t, CUSTOMER_SURVEY, names) else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| {
            let questions = questions.map(|c| t.u32(r, c));
            (t.u32(r, id), openstar_lua::customer_survey::SurveyRow { kind: t.u32(r, kind), title: t.u32(r, title), questions })
        })
        .collect()
}

/// `Emotes.tbl`'s `localizedTextIdCommand` texts in row order, as the chat manager's setup (`FUN_1404050c0`) lists
/// them for `ChatSystemLib.GetEmotes`.
fn emote_commands(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<String> {
    let Some(t) = table(fs, EMOTES) else { return Vec::new() };
    let Some([command]) = columns(&t, EMOTES, ["localizedTextIdCommand"]) else { return Vec::new() };
    (0..t.row_count).map(|r| text(t.u32(r, command))).collect()
}

/// `Emotes.tbl` in row order, for what a row's command sends and its line in the chat (`FUN_140405e90`, `FUN_1404739b0`).
fn emote_rows(fs: &FileSystem) -> Vec<openstar_lua::chat::EmoteRow> {
    let Some(t) = table(fs, EMOTES) else { return Vec::new() };
    let names = [
        "ID",
        "ChangesStandState",
        "localizedTextIdNoArgToSelf",
        "localizedTextIdNoArgToAll",
        "localizedTextIdArgToSelf",
        "localizedTextIdArgToArg",
        "localizedTextIdArgToAll",
        "localizedTextIdSelfToSelf",
        "localizedTextIdSelfToAll",
        "localizedTextIdNotFoundToSelf",
        "localizedTextIdNotFoundToAll",
    ];
    let Some(columns) = columns(&t, EMOTES, names) else { return Vec::new() };
    let row = |r| {
        let [id, stands, none_self, none_all, arg_self, arg_arg, arg_all, self_self, self_all, lost_self, lost_all] =
            columns.map(|c| t.u32(r, c));
        openstar_lua::chat::EmoteRow {
            id,
            stands: stands != 0,
            alone: (none_self, none_all),
            at: (arg_self, arg_arg, arg_all),
            at_self: (self_self, self_all),
            not_found: (lost_self, lost_all),
        }
    };
    (0..t.row_count).map(row).collect()
}

/// `WordFilter.tbl`'s English rows as the client's word filter loads them (`FUN_1403e0b60`,
/// `openstar_lua::word_filter`).
fn word_filter_rows(fs: &FileSystem) -> openstar_lua::word_filter::WordFilter {
    use openstar_lua::word_filter::{WordFilter, WordFilterRow, ENGLISH};
    let Some(t) = table(fs, WORD_FILTER) else { return WordFilter::default() };
    let Some([word, class, language, kind]) =
        columns(&t, WORD_FILTER, ["filter", "userTextFilterClassEnum", "languageId", "wordFilterTypeEnum"])
    else {
        return WordFilter::default();
    };
    let rows: Vec<WordFilterRow> = (0..t.row_count)
        .map(|r| WordFilterRow {
            word: t.str(r, word),
            class: t.u32(r, class),
            language: t.u32(r, language),
            kind: t.u32(r, kind),
        })
        .collect();
    WordFilter::from_rows(&rows, ENGLISH)
}

/// `Emotes.tbl`'s `universalCommand00/01` strings in row order, which the chat manager's setup (`FUN_1404050c0`)
/// registers as slash commands with the row's command. A column the table does not have reads as empty.
fn emote_universal_commands(fs: &FileSystem) -> Vec<[String; 2]> {
    let Some(t) = table(fs, EMOTES) else { return Vec::new() };
    let cols = ["universalCommand00", "universalCommand01"].map(|c| t.column_index(c));
    (0..t.row_count).map(|r| cols.map(|c| c.map(|c| t.str(r, c)).unwrap_or_default())).collect()
}

/// `RewardProperty.tbl`: each row's `localizedTextId` text by `ID`, for `AccountItemLib.GetRewardPropertyName`.
fn reward_property_name_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(t) = table(fs, REWARD_PROPERTY) else { return HashMap::new() };
    let Some([id, name]) = columns(&t, REWARD_PROPERTY, ["ID", "localizedTextId"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// A store with only what the character screen's `AccountItemLib` reads (the static reward properties), for a sample
/// roster without a session.
pub fn account_only(fs: Option<&FileSystem>) -> Units {
    Units::new(Formulas::from_rows([])).with_static_reward_tables(fs.map(static_reward_tables).unwrap_or_default())
}

/// `RewardPropertyPremiumModifier.tbl` and `RewardProperty.tbl`'s value types, which the static per-tier reward
/// properties are built from (`FUN_140436310`).
fn static_reward_tables(fs: &FileSystem) -> openstar_lua::reward_property::StaticRewardTables {
    use openstar_lua::reward_property::{PremiumModifierRow, StaticRewardTables};
    let mut out = StaticRewardTables::default();
    if let Some(t) = table(fs, REWARD_PROPERTY) {
        if let Some([id, kind]) = columns(&t, REWARD_PROPERTY, ["ID", "rewardModifierValueTypeEnum"]) {
            out.value_types = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
        }
    }
    let Some(t) = table(fs, REWARD_PROPERTY_PREMIUM_MODIFIER) else { return out };
    let Some([id, system, tier, property, object, int, float, entitlement, flags]) = columns(
        &t,
        REWARD_PROPERTY_PREMIUM_MODIFIER,
        [
            "ID",
            "premiumSystemEnum",
            "tier",
            "rewardPropertyId",
            "rewardPropertyData",
            "modifierValueInt",
            "modifierValueFloat",
            "entitlementIdModifierCount",
            "flags",
        ],
    ) else {
        return out;
    };
    out.modifiers = (0..t.row_count)
        .map(|r| PremiumModifierRow {
            id: t.u32(r, id),
            system: t.u32(r, system),
            tier: t.u32(r, tier),
            property: t.u32(r, property),
            object: t.u32(r, object),
            value_int: t.u32(r, int),
            value_float: t.f32(r, float),
            entitlement: t.u32(r, entitlement),
            flags: t.u32(r, flags),
        })
        .collect();
    out
}

/// `PublicEvent.tbl`'s ids (`DAT_140c65988 + 0x10`), each with whether its `liveEventIdLifetime` is a
/// `LiveEvent.tbl` row with flag 0x8, which `GetActivePublicEventList` (`FUN_140762360`) leaves out, and their
/// `worldLocation2Id` for `PublicEvent:GetMapRegions` and `publicEventTypeEnum` for `PublicEvent:GetEventType`. With
/// them the numbers the `PublicEvent` and `PublicEventObjective` objects read; [`public_event_text_rows`] has the texts.
fn public_event_tables(fs: &FileSystem) -> openstar_lua::public_event::PublicEventTables {
    let mut out = openstar_lua::public_event::PublicEventTables::default();
    let live_flags: HashMap<u32, u32> = table(fs, LIVE_EVENT)
        .and_then(|t| {
            let [id, flags] = columns(&t, LIVE_EVENT, ["ID", "flags"])?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect())
        })
        .unwrap_or_default();
    let flagged = |live: u32| live_flags.get(&live).is_some_and(|f| f & 8 != 0);
    let Some(t) = table(fs, PUBLIC_EVENT) else { return out };
    let names = ["ID", "liveEventIdLifetime", "worldLocation2Id", "publicEventTypeEnum", "minPlayerLevel"];
    let Some([id, live, loc, kind, level]) = columns(&t, PUBLIC_EVENT, names) else { return out };
    out.events = (0..t.row_count).map(|r| (t.u32(r, id), flagged(t.u32(r, live)))).collect();
    out.live_events = (0..t.row_count)
        .map(|r| (t.u32(r, id), t.u32(r, live)))
        .filter(|(_, live)| live_flags.contains_key(live))
        .collect();
    out.locations =
        (0..t.row_count).filter(|&r| t.u32(r, loc) != 0).map(|r| (t.u32(r, id), t.u32(r, loc))).collect();
    out.types = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
    out.min_levels = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, level))).collect();
    if let Some([flags, failure]) = columns(&t, PUBLIC_EVENT, ["publicEventFlags", "failureTimeMs"]) {
        out.flags = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect();
        out.failure_times = (0..t.row_count)
            .filter(|&r| t.u32(r, failure) != 0)
            .map(|r| (t.u32(r, id), t.u32(r, failure)))
            .collect();
    }
    if let Some([world, zone]) = columns(&t, PUBLIC_EVENT, ["worldId", "worldZoneId"]) {
        out.places = (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, world), t.u32(r, zone)))).collect();
    }
    if let Some([parent]) = columns(&t, PUBLIC_EVENT, ["publicEventIdParent"]) {
        out.parents =
            (0..t.row_count).filter(|&r| t.u32(r, parent) != 0).map(|r| (t.u32(r, id), t.u32(r, parent))).collect();
    }
    out.stat_displays = public_event_stat_displays(fs);
    let Some(t) = table(fs, PUBLIC_EVENT_OBJECTIVE) else { return out };
    let names = [
        "ID", "publicEventId", "publicEventObjectiveFlags", "publicEventObjectiveTypeSpecificFlags", "publicEventTeamId",
        "publicEventObjectiveTypeEnum", "count", "objectId", "targetGroupIdRewardPane", "liveEventIdCounter",
    ];
    let shown = [
        "worldLocation2Id", "failureTimeMs", "publicEventObjectiveCategoryEnum", "displayOrder", "publicEventObjectiveIdParent",
        "medalPointValue",
    ];
    let (Some(cols), Some(shown)) =
        (columns(&t, PUBLIC_EVENT_OBJECTIVE, names), columns(&t, PUBLIC_EVENT_OBJECTIVE, shown))
    else {
        return out;
    };
    for r in 0..t.row_count {
        let [id, event, flags, type_flags, team, kind, count, object, marked_group, live_event] = cols.map(|c| t.u32(r, c));
        let [location, failure_time_ms, category, display_order, parent, medal_points] = shown.map(|c| t.u32(r, c));
        let row = openstar_lua::public_event::PublicEventObjectiveRow {
            event, flags, type_flags, team, kind, count, object, marked_group, live_event, location, failure_time_ms,
            category, display_order, parent, medal_points,
        };
        out.objectives.insert(id, row);
    }
    out
}

/// `PublicEventStatDisplay.tbl`: the columns of the events' stats windows.
fn public_event_stat_displays(fs: &FileSystem) -> Vec<openstar_lua::public_event_stats::StatDisplayRow> {
    let path = "ClientData://DB/PublicEventStatDisplay.tbl";
    let Some(t) = table(fs, path) else { return Vec::new() };
    let Some([event_type, event, flags]) = columns(&t, path, ["publicEventTypeEnum", "publicEventId", "flags"]) else {
        return Vec::new();
    };
    let row = |r| openstar_lua::public_event_stats::StatDisplayRow {
        event_type: t.u32(r, event_type),
        event: t.u32(r, event),
        flags: t.u32(r, flags),
    };
    (0..t.row_count).map(row).collect()
}

/// `PublicEventCustomStat.tbl` with the stats' names.
fn public_event_custom_stats(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> Vec<openstar_lua::public_event_stats::CustomStatRow> {
    let path = "ClientData://DB/PublicEventCustomStat.tbl";
    let Some(t) = table(fs, path) else { return Vec::new() };
    let cols = ["publicEventTypeEnum", "publicEventId", "statIndex", "localizedTextIdStatName", "iconPath"];
    let Some([event_type, event, index, name, icon]) = columns(&t, path, cols) else { return Vec::new() };
    let row = |r| openstar_lua::public_event_stats::CustomStatRow {
        event_type: t.u32(r, event_type),
        event: t.u32(r, event),
        index: t.u32(r, index),
        name: text(t.u32(r, name)),
        icon: t.str(r, icon),
    };
    (0..t.row_count).map(row).collect()
}

/// The texts of `PublicEvent.tbl` (name, end), its teams and custom stats and `PublicEventObjective.tbl`, by id.
fn public_event_text_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::public_event::PublicEventTables {
    use openstar_lua::public_event::{ObjectiveText, PublicEventTables};
    let mut out = PublicEventTables {
        names: text_column(fs, PUBLIC_EVENT, "localizedTextIdName", text),
        end_texts: text_column(fs, PUBLIC_EVENT, "localizedTextIdEnd", text),
        team_names: text_column(fs, "ClientData://DB/PublicEventTeam.tbl", "localizedTextIdName", text),
        custom_stats: public_event_custom_stats(fs, text),
        ..Default::default()
    };
    let Some(t) = table(fs, PUBLIC_EVENT_OBJECTIVE) else { return out };
    let names = [
        "ID", "localizedTextId", "localizedTextIdOtherTeam", "localizedTextIdShort", "localizedTextIdOtherTeamShort",
        "localizedTextIdParticipantAdd", "localizedTextIdStart",
    ];
    let Some(cols) = columns(&t, PUBLIC_EVENT_OBJECTIVE, names) else { return out };
    for r in 0..t.row_count {
        let [id, description, other_description, short, other_short, join, start] = cols.map(|c| t.u32(r, c));
        let row = ObjectiveText {
            description: text(description),
            other_description: text(other_description),
            short: text(short),
            other_short: text(other_short),
            join: text(join),
            start: text(start),
        };
        out.objective_texts.insert(id, row);
    }
    out
}

/// `LuaEvent.tbl`: the events the server fires by name (0x0359, `openstar_lua::server_event`).
pub(crate) fn lua_events(fs: &FileSystem) -> openstar_lua::server_event::LuaEvents {
    use openstar_lua::server_event::LuaEventRow;
    let path = "ClientData://DB/LuaEvent.tbl";
    let Some(t) = table(fs, path) else { return Default::default() };
    let Some([id, name, parameters]) = columns(&t, path, ["ID", "eventName", "parameters"]) else {
        return Default::default();
    };
    let row = |r| (t.u32(r, id), LuaEventRow::new(t.str(r, name), t.str(r, parameters)));
    (0..t.row_count).map(row).collect()
}

/// `LiveEvent.tbl` with its texts, and each event's `LiveEventDisplayItem.tbl` items.
fn live_event_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::live_event::LiveEventTables {
    use openstar_lua::live_event::{LiveEventRow, LiveEventTables};
    let mut out = LiveEventTables::default();
    let Some(t) = table(fs, LIVE_EVENT) else { return out };
    let numbers = ["ID", "liveEventTypeEnum", "maxValue", "flags", "liveEventCategoryEnum", "liveEventIdParent"];
    let texts = ["localizedTextIdName", "localizedTextIdSummary", "localizedTextIdCurrencyEarnedTooltip"];
    let paths = ["iconPath", "iconPathButton", "spritePathTitle", "spritePathBackground"];
    let places = ["currencyTypeIdEarned", "worldLocation2IdExile", "worldLocation2IdDominion"];
    let (Some(numbers), Some(texts), Some(paths), Some(places)) = (
        columns(&t, LIVE_EVENT, numbers),
        columns(&t, LIVE_EVENT, texts),
        columns(&t, LIVE_EVENT, paths),
        columns(&t, LIVE_EVENT, places),
    ) else {
        return out;
    };
    for r in 0..t.row_count {
        let [id, kind, max_value, flags, category, parent] = numbers.map(|c| t.u32(r, c));
        let [name, summary, currency_tooltip] = texts.map(|c| text(t.u32(r, c)));
        let [icon, button_icon, title_sprite, background] = paths.map(|c| t.str(r, c));
        let [currency, exile, dominion] = places.map(|c| t.u32(r, c));
        let row = LiveEventRow {
            kind,
            max_value,
            flags,
            category,
            parent,
            name,
            summary,
            icon,
            button_icon,
            title_sprite,
            background,
            currency,
            currency_tooltip,
            locations: [exile, dominion],
            items: Vec::new(),
        };
        out.rows.insert(id, row);
    }
    if let Some(t) = table(fs, LIVE_EVENT_ITEM) {
        if let Some([event, item]) = columns(&t, LIVE_EVENT_ITEM, ["liveEventId", "item2Id"]) {
            for r in 0..t.row_count {
                if let Some(row) = out.rows.get_mut(&t.u32(r, event)).filter(|_| t.u32(r, item) != 0) {
                    row.items.push(t.u32(r, item));
                }
            }
        }
    }
    out
}

/// `PublicEventVote.tbl` by id, with its texts, for the public event votes (`FUN_1405f5170` looks a row up).
fn public_event_vote_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> HashMap<u32, openstar_lua::public_event::VoteRow> {
    let Some(t) = table(fs, PUBLIC_EVENT_VOTE) else { return HashMap::new() };
    let option_names: [String; 5] = std::array::from_fn(|i| format!("localizedTextIdOption{i:02}"));
    let label_names: [String; 5] = std::array::from_fn(|i| format!("localizedTextIdLabel{i:02}"));
    let names = ["ID", "localizedTextIdTitle", "localizedTextIdDescription", "durationMS", "assetPathSprite"];
    let Some([id, title, description, duration, sprite]) = columns(&t, PUBLIC_EVENT_VOTE, names) else {
        return HashMap::new();
    };
    let Some(options) = columns(&t, PUBLIC_EVENT_VOTE, option_names.each_ref().map(String::as_str)) else {
        return HashMap::new();
    };
    let Some(labels) = columns(&t, PUBLIC_EVENT_VOTE, label_names.each_ref().map(String::as_str)) else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::public_event::VoteRow {
                title: text(t.u32(r, title)),
                description: text(t.u32(r, description)),
                options: options.map(|c| text(t.u32(r, c))),
                labels: labels.map(|c| Some(t.u32(r, c)).filter(|&id| id != 0).map(text)),
                duration_ms: t.u32(r, duration),
                sprite: t.str(r, sprite),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// The texts of `ids` up to the first id with none, as the archive's text getters join them (`FUN_14066a9b0`).
fn archive_texts(ids: impl IntoIterator<Item = u32>, text: &dyn Fn(u32) -> String) -> Vec<String> {
    ids.into_iter().map(text).take_while(|s| !s.is_empty()).collect()
}

/// `ArchiveArticle.tbl` (`DAT_140c65998`), `ArchiveEntry.tbl` and `ArchiveCategory.tbl`, for the Galactic
/// Archive's articles, entries and `GalacticArchiveArticle.GetAllCategories`.
fn archive_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::galactic_archive::ArchiveTables {
    use openstar_lua::galactic_archive::{ArchiveTables, ArticleRow, EntryRow, LinkRow, UnlockRule};
    let mut out = ArchiveTables::default();
    if let Some(t) = table(fs, ARCHIVE_ARTICLE) {
        let entry_names: [String; 16] = std::array::from_fn(|i| format!("archiveEntryId{i:02}"));
        let text_names: [String; 6] = std::array::from_fn(|i| format!("localizedTextIdText{i:02}"));
        let cat_names: [String; 3] = std::array::from_fn(|i| format!("archiveCategoryId{i:02}"));
        let cols = [
            "ID",
            "creature2IdPortrait",
            "iconAssetPath",
            "localizedTextIdTitle",
            "worldZoneId",
            "characterTitleIdReward",
            "archiveArticleFlags",
            "linkName",
        ];
        if let (Some([id, creature, icon, title, zone, reward, flags, link_name]), Some(entries), Some(texts), Some(cats)) = (
            columns(&t, ARCHIVE_ARTICLE, cols),
            columns(&t, ARCHIVE_ARTICLE, entry_names.each_ref().map(String::as_str)),
            columns(&t, ARCHIVE_ARTICLE, text_names.each_ref().map(String::as_str)),
            columns(&t, ARCHIVE_ARTICLE, cat_names.each_ref().map(String::as_str)),
        ) {
            out.articles = (0..t.row_count)
                .map(|r| {
                    let row = ArticleRow {
                        entries: entries.map(|c| t.u32(r, c)),
                        title: text(t.u32(r, title)),
                        text: archive_texts(texts.map(|c| t.u32(r, c)), text),
                        creature: t.u32(r, creature),
                        icon: t.str(r, icon),
                        categories: cats.map(|c| t.u32(r, c)),
                        world_zone: t.u32(r, zone),
                        title_reward: t.u32(r, reward),
                        flags: t.u32(r, flags),
                        link_name: t.str(r, link_name),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ARCHIVE_ENTRY) {
        let text_names: [String; 6] = std::array::from_fn(|i| format!("localizedTextIdText{i:02}"));
        let sci_names: [String; 6] = std::array::from_fn(|i| format!("localizedTextIdTextScientist{i:02}"));
        let cols = [
            "ID",
            "localizedTextIdHeading",
            "archiveEntryFlags",
            "creature2IdPortrait",
            "iconAssetPath",
            "inlineAssetPath",
            "archiveEntryTypeEnum",
            "archiveEntryHeaderEnum",
            "characterTitleIdReward",
        ];
        if let (Some([id, heading, flags, creature, icon, image, body, header, reward]), Some(texts), Some(sci)) = (
            columns(&t, ARCHIVE_ENTRY, cols),
            columns(&t, ARCHIVE_ENTRY, text_names.each_ref().map(String::as_str)),
            columns(&t, ARCHIVE_ENTRY, sci_names.each_ref().map(String::as_str)),
        ) {
            out.entries = (0..t.row_count)
                .map(|r| {
                    let row = EntryRow {
                        heading: text(t.u32(r, heading)),
                        text: archive_texts(texts.map(|c| t.u32(r, c)), text),
                        scientist_text: archive_texts(sci.map(|c| t.u32(r, c)), text),
                        flags: t.u32(r, flags),
                        creature: t.u32(r, creature),
                        icon: t.str(r, icon),
                        image: t.str(r, image),
                        body_style: t.u32(r, body),
                        header_style: t.u32(r, header),
                        title_reward: t.u32(r, reward),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ARCHIVE_CATEGORY) {
        if let Some([id, name]) = columns(&t, ARCHIVE_CATEGORY, ["ID", "localizedTextId"]) {
            out.categories = (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect();
        }
    }
    if let Some(t) = table(fs, ARCHIVE_ENTRY_UNLOCK_RULE) {
        let object_names: [String; 6] = std::array::from_fn(|i| format!("object{i:02}"));
        let cols = ["archiveEntryId", "archiveEntryUnlockRuleEnum", "archiveEntryUnlockRuleFlags"];
        if let (Some([entry, kind, flags]), Some(objects)) = (
            columns(&t, ARCHIVE_ENTRY_UNLOCK_RULE, cols),
            columns(&t, ARCHIVE_ENTRY_UNLOCK_RULE, object_names.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let objects = objects.map(|c| t.u32(r, c));
                let rule = UnlockRule { kind: t.u32(r, kind), flags: t.u32(r, flags), objects };
                out.rules.entry(t.u32(r, entry)).or_default().push(rule);
            }
        }
    }
    if let Some(t) = table(fs, ARCHIVE_LINK) {
        let cols = ["archiveArticleIdParent", "archiveArticleIdChild", "archiveLinkFlags"];
        if let Some([parent, child, flags]) = columns(&t, ARCHIVE_LINK, cols) {
            let row = |r| LinkRow { parent: t.u32(r, parent), child: t.u32(r, child), flags: t.u32(r, flags) };
            out.links = (0..t.row_count).map(row).collect();
        }
    }
    out
}

/// `QuestHub.tbl` by `ID`: the location and name `Episode:GetHub`'s `Game.QuestHub` reads.
fn quest_hub_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, openstar_lua::quest_log::QuestHubRow> {
    let path = "ClientData://DB/QuestHub.tbl";
    let Some(t) = table(fs, path) else { return HashMap::new() };
    let Some([id, location, name]) = columns(&t, path, ["ID", "worldLocation2Id", "localizedTextIdName"]) else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::quest_log::QuestHubRow { location: t.u32(r, location), name: text(t.u32(r, name)) };
            (t.u32(r, id), row)
        })
        .collect()
}


/// The one-use schematics `FUN_1405bcf90` keeps by `item2IdMaterial00` (`DAT_140c65b90 + 0xB0`), reduced to the
/// materials with a `tier` 0 (universal) schematic, which is all `GetUniversalSchematicsOwned` asks of them. Rows
/// whose output or crit output costs a currency other than Credits are left out, as the loader skips them.
/// `ResourceConversion.tbl` and `ResourceConversionGroup.tbl`, for the store `FUN_1404ab490` builds.
fn resource_conversions(fs: &FileSystem) -> openstar_lua::resource_conversion::ResourceConversions {
    use openstar_lua::resource_conversion::{ResourceConversionRow, ResourceConversions};
    let rows = table(fs, RESOURCE_CONVERSION)
        .and_then(|t| {
            let cols = [
                "ID",
                "resourceConversionTypeEnum",
                "sourceId",
                "sourceCount",
                "targetId",
                "targetCount",
                "surchargeId",
                "surchargeCount",
                "flags",
            ];
            let [id, kind, sid, scount, tid, tcount, xid, xcount, flags] = columns(&t, RESOURCE_CONVERSION, cols)?;
            Some(
                (0..t.row_count)
                    .map(|r| ResourceConversionRow {
                        id: t.u32(r, id),
                        kind: t.u32(r, kind),
                        source_id: t.u32(r, sid),
                        source_count: t.u32(r, scount),
                        target_id: t.u32(r, tid),
                        target_count: t.u32(r, tcount),
                        surcharge_id: t.u32(r, xid),
                        surcharge_count: t.u32(r, xcount),
                        flags: t.u32(r, flags),
                    })
                    .collect(),
            )
        })
        .unwrap_or_default();
    let mut flags = HashMap::new();
    let groups = table(fs, RESOURCE_CONVERSION_GROUP)
        .and_then(|t| {
            let cols = [
                "ID",
                "flags",
                "resourceConversionId00",
                "resourceConversionId01",
                "resourceConversionId02",
                "resourceConversionId03",
                "resourceConversionId04",
                "resourceConversionId05",
            ];
            let [id, flag, c0, c1, c2, c3, c4, c5] = columns(&t, RESOURCE_CONVERSION_GROUP, cols)?;
            flags = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flag))).collect();
            Some((0..t.row_count).map(|r| (t.u32(r, id), [c0, c1, c2, c3, c4, c5].map(|c| t.u32(r, c)))).collect())
        })
        .unwrap_or_default();
    ResourceConversions::new(rows, groups).with_flags(flags)
}

/// The schematic each `Spell4` teaches: `dataBits00` of its first effect, in table order, when that is of type 38.
fn taught_schematics(effects: &Tbl) -> HashMap<u32, u32> {
    const LEARN_SCHEMATIC: u32 = 38;
    let Some([spell, kind, schematic]) = columns(effects, SPELL4_EFFECTS, ["spellId", "effectType", "dataBits00"]) else {
        return HashMap::new();
    };
    let mut first = HashMap::new();
    for r in 0..effects.row_count {
        let taught = if effects.u32(r, kind) == LEARN_SCHEMATIC { effects.u32(r, schematic) } else { 0 };
        first.entry(effects.u32(r, spell)).or_insert(taught);
    }
    first.retain(|_, taught| *taught != 0);
    first
}

fn crafting_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::crafting::CraftingTables {
    let mut out = openstar_lua::crafting::CraftingTables::default();
    let off_credits: std::collections::HashSet<u32> = table(fs, ITEM2)
        .and_then(|t| {
            let [id, type0, type1, amount0, amount1] =
                columns(&t, ITEM2, ["ID", "currencyTypeId0", "currencyTypeId1", "currencyAmount0", "currencyAmount1"])?;
            Some(
                (0..t.row_count)
                    .filter(|&r| {
                        (t.u32(r, amount0) != 0 && t.u32(r, type0) != 1) || (t.u32(r, amount1) != 0 && t.u32(r, type1) != 1)
                    })
                    .map(|r| t.u32(r, id))
                    .collect(),
            )
        })
        .unwrap_or_default();
    tradeskill_defs(fs, text, &mut out.tradeskill);
    let Some(t) = table(fs, TRADESKILL_SCHEMATIC2) else { return out };
    let Some([id, tradeskill, output, count, crit, tier, flags, parent, max_additives, quadrant]) = columns(
        &t,
        TRADESKILL_SCHEMATIC2,
        [
            "ID", "tradeSkillId", "item2IdOutput", "outputCount", "item2IdOutputCrit", "tier", "flags",
            "tradeskillSchematic2IdParent", "maxAdditives", "discoverableQuadrant",
        ],
    ) else {
        return out;
    };
    let Some([vector_x, vector_y, radius, angle]) =
        columns(&t, TRADESKILL_SCHEMATIC2, ["vectorX", "vectorY", "radius", "discoverableAngle"])
    else {
        return out;
    };
    let material_names: [String; 5] = std::array::from_fn(|i| format!("item2IdMaterial{i:02}"));
    let cost_names: [String; 5] = std::array::from_fn(|i| format!("materialCost{i:02}"));
    let (Some(materials), Some(costs)) = (
        columns(&t, TRADESKILL_SCHEMATIC2, material_names.each_ref().map(String::as_str)),
        columns(&t, TRADESKILL_SCHEMATIC2, cost_names.each_ref().map(String::as_str)),
    ) else {
        return out;
    };
    let mut rows = Vec::new();
    let mut all_rows = Vec::new();
    for r in 0..t.row_count {
        let row = openstar_lua::tradeskill::SchematicRow {
            tradeskill: t.u32(r, tradeskill),
            output: t.u32(r, output),
            output_count: t.u32(r, count),
            tier: t.u32(r, tier),
            flags: t.u32(r, flags),
            materials: materials.map(|c| t.u32(r, c)),
            costs: costs.map(|c| t.u32(r, c)),
            parent: t.u32(r, parent),
            vector_x: t.f32(r, vector_x),
            vector_y: t.f32(r, vector_y),
            radius: t.f32(r, radius),
            max_additives: t.u32(r, max_additives),
            discoverable_quadrant: t.u32(r, quadrant),
            discoverable_angle: t.f32(r, angle),
        };
        all_rows.push((t.u32(r, id), row));
        if off_credits.contains(&t.u32(r, output)) || off_credits.contains(&t.u32(r, crit)) {
            continue;
        }
        if row.flags & 4 != 0 && row.materials[0] != 0 && row.tier == 0 {
            out.universal_materials.insert(row.materials[0]);
        }
        rows.push((t.u32(r, id), row));
    }
    out.tradeskill.index_schematics(rows);
    if let Some(name) = t.column_index("localizedTextIdName") {
        let names = (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name))));
        out.tradeskill.schematic_names = names.filter(|(_, n)| !n.is_empty()).collect();
    }
    // FUN_1405be7d0 reads TradeskillSchematic2.tbl again, every row in table order.
    out.runes = rune_tables(fs, text);
    out.runes.index_schematics(all_rows);
    out
}

/// What the units' activation rows (`openstar_lua::activation`) read of `Creature2.tbl`, `BindPoint.tbl`,
/// `TradeskillHarvestingInfo.tbl`, `TradeskillTier.tbl` and `UnitVehicle.tbl`, with the prompts' texts
/// (`GenericStringGroups.tbl`), and what the minimap markers read of `MiniMapMarker.tbl`, `InstancePortal.tbl` and `Creature2Affiliation.tbl`.
fn activation_tables(
    fs: &FileSystem,
    creature2: Option<&Tbl>,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::activation::ActivationTables {
    use openstar_lua::activation::{ActivationTables, CreatureActivation, Harvest, PROMPT_TEXTS};
    let mut out = ActivationTables::default();
    let pairs = |path: &str, value: &str| -> HashMap<u32, u32> {
        table(fs, path)
            .and_then(|t| {
                let [id, value] = columns(&t, path, ["ID", value])?;
                Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, value))).collect())
            })
            .unwrap_or_default()
    };
    out.bind_point_factions = pairs(BIND_POINT, "bindPointFactionEnum");
    let harvest_tiers = pairs(TRADESKILL_HARVESTING_INFO, "tradeSkillTierId");
    let harvest_prerequisites = pairs(TRADESKILL_HARVESTING_INFO, "prerequisiteId");
    let harvest_markers = pairs(TRADESKILL_HARVESTING_INFO, "miniMapMarkerId");
    let tier_skills = pairs(TRADESKILL_TIER, "tradeSkillId");
    let portal_types = pairs(INSTANCE_PORTAL, "instancePortalTypeEnum");
    let affiliation_markers = pairs(CREATURE2_AFFILIATION, "miniMapMarkerId");
    let prompts = pairs(GENERIC_STRING_GROUPS, "localizedTextId");
    if let Some(t) = table(fs, CREATURE2_AFFILIATION) {
        if let Some([id, icon]) = columns(&t, CREATURE2_AFFILIATION, ["ID", "overheadIconAssetPath"]) {
            let icons = (0..t.row_count).map(|r| (t.u32(r, id), t.str(r, icon)));
            out.affiliation_icons = icons.filter(|(_, icon)| !icon.is_empty()).collect();
        }
    }
    if let Some(t) = table(fs, MINI_MAP_MARKER) {
        if let Some([id, name]) = columns(&t, MINI_MAP_MARKER, ["ID", "luaName"]) {
            out.minimap_markers = (0..t.row_count).map(|r| (t.u32(r, id), t.str(r, name))).collect();
        }
    }
    let seats = ["numberPilots", "numberPassengers", "numberGunners"].map(|column| pairs(UNIT_VEHICLE, column));

    let Some(t) = creature2 else { return out };
    let cols = [
        "ID", "activationFlags", "genericStringGroupsIdInteractContext", "tradeSkillIdTrainer",
        "tradeSkillIdStation", "questAnimStateId", "questAnimObjectiveIndex", "prerequisiteIdAnimState", "bindPointId",
        "resourceConversionGroupId", "taxiNodeId", "pathScientistExperimentationId", "datacubeId", "datacubeVolumeId",
        "instancePortalId", "pathMissionIdSoldier", "unitRaceId", "archiveArticleIdInteractUnlock",
        "tradeskillHarvestingInfoId", "unitVehicleId", "creature2AffiliationId", "spell4VisualGroupIdAttached",
        "activateSpellCastTime", "localizedTextIdActivateSpellText", "spell4VisualGroupIdActivateSpell",
    ];
    let ranges = ["activateSpellMinRange", "activateSpellMaxRange", "donutDrawDistance"];
    let (Some(c), Some([min_range, max_range, callout_range]), Some(spells), Some(prerequisites), Some(keys), Some(sequences), Some(priorities)) = (
        columns(t, CREATURE2, cols),
        columns(t, CREATURE2, ranges),
        numbered_columns::<4>(t, CREATURE2, "spell4IdActivate"),
        numbered_columns::<4>(t, CREATURE2, "prerequisiteIdActivateSpell"),
        numbered_columns::<2>(t, CREATURE2, "item2IdMTXKey"),
        numbered_columns::<5>(t, CREATURE2, "modelSequenceIdAnimationPriority"),
        numbered_columns::<5>(t, CREATURE2, "prerequisiteIdPriority"),
    ) else {
        return out;
    };
    for r in 0..t.row_count {
        let [
            id, flags, prompt, tradeskill_trainer, tradeskill_station, quest, objective, anim_preq, bind_point,
            conversion_group, taxi_node, experimentation, datacube, datacube_volume, instance_portal, soldier_mission,
            unit_race, archive_article, harvest, vehicle, affiliation, attached_visuals,
            cast_time_ms, cast_text, cast_visuals,
        ] = c.map(|col| t.u32(r, col));
        let row = CreatureActivation {
            flags,
            spells: std::array::from_fn(|i| (t.u32(r, spells[i]), t.u32(r, prerequisites[i]))),
            spell_range: (t.f32(r, min_range), t.f32(r, max_range)),
            cast_time_ms,
            cast_text,
            cast_visuals,
            prompt: prompts.get(&prompt).copied().unwrap_or(0),
            tradeskill_trainer,
            tradeskill_station,
            quest_anim: (quest, objective),
            anim_prerequisite: anim_preq,
            sequences: std::array::from_fn(|i| (t.u32(r, sequences[i]), t.u32(r, priorities[i]))),
            bind_point,
            conversion_group,
            taxi_node,
            experimentation,
            soldier_mission,
            datacube,
            datacube_volume,
            instance_portal,
            instance_portal_type: portal_types.get(&instance_portal).copied(),
            affiliation_marker: affiliation_markers.get(&affiliation).copied().unwrap_or(0),
            affiliation,
            attached_visuals,
            callout_range: Some(t.f32(r, callout_range)).filter(|&range| range > -0.999_99),
            archive_article,
            key_items: keys.map(|col| t.u32(r, col)),
            harvest: harvest_tiers.get(&harvest).filter(|_| harvest != 0).map(|tier| Harvest {
                tradeskill: tier_skills.get(tier).copied().unwrap_or(0),
                prerequisite: harvest_prerequisites.get(&harvest).copied().unwrap_or(0),
                marker: harvest_markers.get(&harvest).copied().unwrap_or(0),
            }),
            seats: seats.iter().map(|m| m.get(&vehicle).copied().unwrap_or(0)).sum(),
        };
        if row != CreatureActivation::default() {
            out.creatures.insert(id, row);
        }
        if unit_race != 0 {
            out.unit_races.insert(id, unit_race);
        }
    }
    let used: std::collections::HashSet<u32> =
        out.creatures.values().flat_map(|c| [c.prompt, c.cast_text]).chain(PROMPT_TEXTS).filter(|&id| id != 0).collect();
    out.prompts = used.into_iter().map(|id| (id, text(id))).collect();
    out
}

/// `TaxiRoute.tbl`'s legs: `ID`, `taxiNodeIdSource`, `taxiNodeIdDestination`.
fn taxi_routes(fs: &FileSystem) -> Vec<(u32, u32, u32)> {
    const PATH: &str = "ClientData://DB/TaxiRoute.tbl";
    let Some(t) = table(fs, PATH) else { return Vec::new() };
    let cols = ["ID", "taxiNodeIdSource", "taxiNodeIdDestination"];
    let Some([id, from, to]) = columns(&t, PATH, cols) else { return Vec::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, from), t.u32(r, to))).collect()
}

/// The instance portals and the harvestables among the creatures (`openstar_lua::unit_tooltip`).
fn unit_tooltip_tables(
    fs: &FileSystem,
    creature2: Option<&Tbl>,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::unit_tooltip::UnitTooltipTables {
    use openstar_lua::unit_tooltip::{HarvestRequirement, InstancePortalRow, UnitTooltipTables};
    let mut out = UnitTooltipTables::default();
    let Some(c) = creature2 else { return out };
    let names = ["ID", "instancePortalId", "tradeskillHarvestingInfoId"];
    let Some([id, portal, harvest]) = columns(c, CREATURE2, names) else { return out };

    let mut portals = HashMap::new();
    if let Some(t) = table(fs, INSTANCE_PORTAL) {
        let names = ["ID", "minLevel", "maxLevel", "expectedCompletionTime"];
        if let Some([id, min, max, time]) = columns(&t, INSTANCE_PORTAL, names) {
            let row = |r| InstancePortalRow {
                min_level: t.u32(r, min),
                max_level: t.u32(r, max),
                completion_time: t.u32(r, time),
            };
            portals = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    let pairs = |path: &str, value: &str| -> HashMap<u32, u32> {
        table(fs, path)
            .and_then(|t| {
                let [id, value] = columns(&t, path, ["ID", value])?;
                Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, value))).collect())
            })
            .unwrap_or_default()
    };
    let infos = pairs(TRADESKILL_HARVESTING_INFO, "tradeSkillTierId");
    let skills = pairs(TRADESKILL_TIER, "tradeSkillId");
    let tiers = pairs(TRADESKILL_TIER, "tier");
    let skill_names = pairs(TRADESKILL, "localizedTextIdName");
    for r in 0..c.row_count {
        let creature = c.u32(r, id);
        if let Some(&row) = portals.get(&c.u32(r, portal)) {
            out.portals.insert(creature, row);
        }
        if let Some(tier) = infos.get(&c.u32(r, harvest)) {
            let name = skills.get(tier).and_then(|s| skill_names.get(s)).copied().unwrap_or(0);
            let required =
                HarvestRequirement { tradeskill: text(name), tier: tiers.get(tier).copied().unwrap_or(0) };
            out.harvests.insert(creature, required);
        }
    }
    out
}

/// `ItemStat.tbl`'s rows: `itemStatTypeEnum00..04` and `itemStatData00..04` by `ID`.
fn item_stats(fs: &FileSystem) -> HashMap<u32, ([u32; 5], [u32; 5])> {
    table(fs, ITEM_STAT)
        .and_then(|t| {
            let [id] = columns(&t, ITEM_STAT, ["ID"])?;
            let types = numbered_columns::<5>(&t, ITEM_STAT, "itemStatTypeEnum")?;
            let data = numbered_columns::<5>(&t, ITEM_STAT, "itemStatData")?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), (types.map(|c| t.u32(r, c)), data.map(|c| t.u32(r, c))))).collect())
        })
        .unwrap_or_default()
}

/// `ItemBudget.tbl`'s rows: `budget00..04` by `ID`.
fn item_budgets(fs: &FileSystem) -> HashMap<u32, [f32; 5]> {
    table(fs, ITEM_BUDGET)
        .and_then(|t| {
            let [id] = columns(&t, ITEM_BUDGET, ["ID"])?;
            let budget = numbered_columns::<5>(&t, ITEM_BUDGET, "budget")?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), budget.map(|c| t.f32(r, c)))).collect())
        })
        .unwrap_or_default()
}

/// The rune items (`Item2.tbl` family 33) with their set from `ItemRuneInstance.tbl` and their element mask from
/// `ItemStat.tbl`, `ItemBudget.tbl` and `UnitProperty2.tbl` (`FUN_14040e460`), `ItemSet.tbl`, `ItemSetBonus.tbl`,
/// `UnitProperty2.tbl` and `ItemSlot.tbl` in table order (`openstar_lua::runecrafting`).
fn rune_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::runecrafting::RuneTables {
    use openstar_lua::runecrafting::{element_mask, ItemSetRow, RuneItem, RuneProperty, SetBonusRow, FAMILY_RUNE};
    let mut out = openstar_lua::runecrafting::RuneTables::default();
    if let Some(t) = table(fs, UNIT_PROPERTY) {
        let cols = [
            "ID",
            "flags",
            "itemCraftingGroupFlagBitMask",
            "localizedTextId",
            "tooltipDisplayOrder",
            "profiencyFlagEnum",
            "equippedSlotFlags",
        ];
        if let Some([id, flags, group, name, order, proficiency, slots]) = columns(&t, UNIT_PROPERTY, cols) {
            out.properties = (0..t.row_count)
                .map(|r| RuneProperty {
                    id: t.u32(r, id),
                    flags: t.u32(r, flags),
                    group_mask: t.u32(r, group),
                    name: text(t.u32(r, name)),
                    tooltip_order: t.u32(r, order),
                    proficiency_flags: t.u32(r, proficiency),
                    slot_flags: t.u32(r, slots),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ITEM_SLOT) {
        if let Some([id, flags]) = columns(&t, ITEM_SLOT, ["ID", "equippedSlotFlags"]) {
            out.slots = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect();
        }
    }
    if let Some(t) = table(fs, ITEM_SET) {
        let names: [String; 12] = std::array::from_fn(|i| format!("itemSetBonusId{i:02}"));
        if let (Some([id, name]), Some(bonuses)) = (
            columns(&t, ITEM_SET, ["ID", "localizedTextId"]),
            columns(&t, ITEM_SET, names.each_ref().map(String::as_str)),
        ) {
            out.item_sets = (0..t.row_count)
                .map(|r| (t.u32(r, id), ItemSetRow { name: text(t.u32(r, name)), bonuses: bonuses.map(|c| t.u32(r, c)) }))
                .collect();
        }
    }
    if let Some(t) = table(fs, ITEM_SET_BONUS) {
        let cols = ["ID", "requiredPower", "unitProperty2Id", "scalar", "offset", "spell4Id"];
        if let Some([id, power, property, scalar, offset, spell]) = columns(&t, ITEM_SET_BONUS, cols) {
            out.set_bonuses = (0..t.row_count)
                .map(|r| {
                    let row = SetBonusRow {
                        required_power: t.u32(r, power),
                        property: t.u32(r, property),
                        scalar: t.f32(r, scalar),
                        offset: t.f32(r, offset),
                        spell: t.u32(r, spell),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    let rune_sets: HashMap<u32, (u32, u32)> = table(fs, ITEM_RUNE_INSTANCE)
        .and_then(|t| {
            let [id, set, power] = columns(&t, ITEM_RUNE_INSTANCE, ["ID", "itemSetId", "itemSetPower"])?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, set), t.u32(r, power)))).collect())
        })
        .unwrap_or_default();
    let (stats, budgets) = (item_stats(fs), item_budgets(fs));
    let property = |id: u32| out.properties.iter().find(|p| p.id == id).map(|p| (p.flags, p.group_mask));
    let mut runes = HashMap::new();
    if let Some(t) = table(fs, ITEM2) {
        let cols = ["ID", "item2FamilyId", "powerLevel", "itemRuneInstanceId", "itemStatId", "itemBudgetId"];
        if let Some([id, family, power, rune, stat, budget]) = columns(&t, ITEM2, cols) {
            for r in (0..t.row_count).filter(|&r| t.u32(r, family) == FAMILY_RUNE) {
                let (set, set_power) = rune_sets.get(&t.u32(r, rune)).copied().unwrap_or_default();
                let (set, set_power) = if set != 0 && set_power != 0 { (set, set_power) } else { (0, 0) };
                let mask =
                    element_mask(stats.get(&t.u32(r, stat)).copied(), budgets.get(&t.u32(r, budget)).copied(), property);
                let item = RuneItem { power_level: t.u32(r, power), set, set_power, element_mask: mask };
                runes.insert(t.u32(r, id), item);
            }
        }
    }
    out.runes = runes;
    out
}

/// `Tradeskill.tbl` with its `TradeskillTier.tbl` and `TradeskillTalentTier.tbl` rows, the `TradeskillBonus.tbl`
/// ids and `TradeskillAchievementReward.tbl` (`FUN_1405bcf90`, `openstar_lua::tradeskill`).
fn tradeskill_defs(fs: &FileSystem, text: &dyn Fn(u32) -> String, out: &mut openstar_lua::tradeskill::TradeskillTables) {
    use openstar_lua::tradeskill::{AdditiveRow, CatalystRow, TalentTierRow, TierRow, TradeskillDef};
    if let Some(t) = table(fs, TRADESKILL_ADDITIVE) {
        let cols = ["ID", "tradeSkillId", "tier", "vectorX", "vectorY", "radius"];
        if let Some([id, skill, tier, x, y, radius]) = columns(&t, TRADESKILL_ADDITIVE, cols) {
            out.additives = (0..t.row_count)
                .map(|r| {
                    let row = AdditiveRow {
                        tradeskill: t.u32(r, skill),
                        tier: t.u32(r, tier),
                        vector: (t.f32(r, x), t.f32(r, y)),
                        radius: t.f32(r, radius),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, TRADESKILL_CATALYST) {
        let kinds = numbered_columns::<5>(&t, TRADESKILL_CATALYST, "tradeskillCatalystEnum");
        let values = numbered_columns::<5>(&t, TRADESKILL_CATALYST, "value");
        if let (Some([id, skill, tier]), Some(kinds), Some(values)) =
            (columns(&t, TRADESKILL_CATALYST, ["ID", "tradeSkillId", "tier"]), kinds, values)
        {
            out.catalysts = (0..t.row_count)
                .map(|r| {
                    let row = CatalystRow {
                        tradeskill: t.u32(r, skill),
                        tier: t.u32(r, tier),
                        kinds: kinds.map(|c| t.u32(r, c)),
                        values: values.map(|c| t.f32(r, c)),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    // TradeskillMaterial.tbl in table order: the supply satchel's materials (`FUN_14059c630`).
    if let Some(t) = table(fs, TRADESKILL_MATERIAL) {
        let cols = ["ID", "item2IdStatRevolution", "tradeskillMaterialCategoryId"];
        if let Some([id, item, category]) = columns(&t, TRADESKILL_MATERIAL, cols) {
            out.materials = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, item))).collect();
            out.material_categories = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, category))).collect();
        }
    }
    if let Some(t) = table(fs, TRADESKILL_MATERIAL_CATEGORY) {
        if let Some([id, name]) = columns(&t, TRADESKILL_MATERIAL_CATEGORY, ["ID", "localizedTextIdName"]) {
            out.material_category_names = (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect();
        }
    }
    if let Some(t) = table(fs, TRADESKILL) {
        let axis: [String; 4] = std::array::from_fn(|i| format!("localizedTextIdAxisName{i:02}"));
        let cols = [
            "ID",
            "localizedTextIdName",
            "localizedTextIdDescription",
            "flags",
            "achievementCategoryId",
            "maxAdditives",
            "tutorialId",
        ];
        if let (Some([id, name, desc, flags, category, additives, tutorial]), Some(axis)) = (
            columns(&t, TRADESKILL, cols),
            columns(&t, TRADESKILL, axis.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let def = TradeskillDef {
                    name: text(t.u32(r, name)),
                    description: text(t.u32(r, desc)),
                    flags: t.u32(r, flags),
                    achievement_category: t.u32(r, category),
                    max_additives: t.u32(r, additives),
                    tutorial: t.u32(r, tutorial),
                    axis_names: axis.map(|c| text(t.u32(r, c))),
                    ..TradeskillDef::default()
                };
                out.tradeskills.insert(t.u32(r, id), def);
            }
        }
    }
    if let Some(t) = table(fs, TRADESKILL_TIER) {
        let cols = [
            "ID", "tradeSkillId", "tier", "requiredXp", "learnXp", "craftXp", "failXp", "maxAdditives", "relearnCost",
            "achievementCategoryId",
        ];
        if let Some([id, skill, tier, required, learn, craft, fail, additives, relearn, category]) =
            columns(&t, TRADESKILL_TIER, cols)
        {
            for r in 0..t.row_count {
                let tier = t.u32(r, tier) as usize;
                let Some(def) = out.tradeskills.get_mut(&t.u32(r, skill)) else { continue };
                if tier == 0 || tier > 10 {
                    continue;
                }
                if def.tiers.len() < tier {
                    def.tiers.resize(tier, TierRow::default());
                }
                def.tiers[tier - 1] = TierRow {
                    id: t.u32(r, id),
                    required_xp: t.u32(r, required),
                    learn_xp: t.u32(r, learn),
                    craft_xp: t.u32(r, craft),
                    fail_xp: t.u32(r, fail),
                    max_additives: t.u32(r, additives),
                    achievement_category: t.u32(r, category),
                    relearn_cost: t.u64(r, relearn),
                };
            }
        }
    }
    if let Some(t) = table(fs, TRADESKILL_TALENT_TIER) {
        let bonus_names: [String; 5] = std::array::from_fn(|i| format!("tradeSkillBonusId{i:02}"));
        if let (Some([id, skill, points, respec]), Some(bonuses)) = (
            columns(&t, TRADESKILL_TALENT_TIER, ["ID", "tradeSkillId", "pointsToUnlock", "respecCost"]),
            columns(&t, TRADESKILL_TALENT_TIER, bonus_names.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let id = t.u32(r, id);
                let row = TalentTierRow {
                    points_to_unlock: t.u32(r, points),
                    respec_cost: t.u32(r, respec),
                    bonuses: bonuses.map(|c| t.u32(r, c)),
                };
                out.talent_tiers.insert(id, row);
                if let Some(def) = out.tradeskills.get_mut(&t.u32(r, skill)) {
                    if def.talent_tiers.len() < 10 {
                        def.talent_tiers.push(id);
                    }
                }
            }
        }
    }
    if let Some(t) = table(fs, TRADESKILL_BONUS) {
        let names = ["ID", "iconPath", "localizedTextIdName", "localizedTextIdTooltip", "achievementId"];
        if let Some([id, icon, name, tooltip, achievement]) = columns(&t, TRADESKILL_BONUS, names) {
            let row = |r| openstar_lua::tradeskill::BonusRow {
                icon: t.str(r, icon),
                name: text(t.u32(r, name)),
                tooltip: text(t.u32(r, tooltip)),
            };
            out.bonuses = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
            for r in (0..t.row_count).filter(|&r| t.u32(r, achievement) != 0) {
                out.bonuses_of_achievement.entry(t.u32(r, achievement)).or_default().push(t.u32(r, id));
            }
        }
    }
    if let Some(t) = table(fs, TRADESKILL_ACHIEVEMENT_REWARD) {
        let names: [String; 8] = std::array::from_fn(|i| format!("tradeSkillSchematicId{i:02}"));
        let own = ["achievementId", "faction2Id", "factionIdAmount", "talentPoints"];
        if let (Some([achievement, faction, faction_amount, talent_points]), Some(schematics)) = (
            columns(&t, TRADESKILL_ACHIEVEMENT_REWARD, own),
            columns(&t, TRADESKILL_ACHIEVEMENT_REWARD, names.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let row = openstar_lua::tradeskill::AchievementRewardRow {
                    faction: t.u32(r, faction),
                    faction_amount: t.u32(r, faction_amount),
                    talent_points: t.u32(r, talent_points),
                    schematics: schematics.map(|c| t.u32(r, c)),
                };
                out.rewards_of_achievement.entry(t.u32(r, achievement)).or_insert(row);
                for c in schematics {
                    let s = t.u32(r, c);
                    if s != 0 {
                        out.achievement_rewards.entry(s).or_insert(t.u32(r, achievement));
                    }
                }
            }
        }
    }
}

/// `Datacube.tbl`, `DatacubeVolume.tbl` and the `WorldZone.tbl` names (`FUN_1404a8d30`, `openstar_lua::datacube`).
fn datacube_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::datacube::DatacubeTables {
    use openstar_lua::datacube::{DatacubeRow, DatacubeTables, VolumeRow, LOCKED_TEXT};
    let mut out = DatacubeTables { locked_text: text(LOCKED_TEXT), ..DatacubeTables::default() };
    if let Some(t) = table(fs, DATACUBE) {
        let cols = [
            "ID", "datacubeTypeEnum", "localizedTextIdTitle", "soundEventId", "worldZoneId", "unlockCount",
            "assetPathImage", "datacubeFactionEnum", "worldLocation2Id", "questDirectionId",
        ];
        let text_names: [String; 6] = std::array::from_fn(|i| format!("localizedTextIdText{i:02}"));
        if let (Some([id, kind, title, sound, zone, unlock, image, faction, location, direction]), Some(texts)) =
            (columns(&t, DATACUBE, cols), columns(&t, DATACUBE, text_names.each_ref().map(String::as_str)))
        {
            for r in 0..t.row_count {
                let row = DatacubeRow {
                    kind: t.u32(r, kind),
                    title: text(t.u32(r, title)),
                    text: archive_texts(texts.map(|c| t.u32(r, c)), text),
                    sound: t.u32(r, sound),
                    zone: t.u32(r, zone),
                    unlock_count: t.u32(r, unlock),
                    image: t.str(r, image),
                    faction: t.u32(r, faction),
                    world_location: t.u32(r, location),
                    quest_direction: t.u32(r, direction),
                };
                out.datacubes.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, DATACUBE_VOLUME) {
        let child_names: [String; 16] = std::array::from_fn(|i| format!("datacubeId{i:02}"));
        if let (Some([id, name, image]), Some(children)) = (
            columns(&t, DATACUBE_VOLUME, ["ID", "localizedTextIdName", "assetPath"]),
            columns(&t, DATACUBE_VOLUME, child_names.each_ref().map(String::as_str)),
        ) {
            for r in 0..t.row_count {
                let children =
                    children.iter().map(|&c| t.u32(r, c)).filter(|c| out.datacubes.contains_key(c)).collect();
                let row = VolumeRow { name: text(t.u32(r, name)), image: t.str(r, image), children };
                out.volumes.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, WORLD_ZONE) {
        if let Some([id, name]) = columns(&t, WORLD_ZONE, ["ID", "localizedTextIdName"]) {
            out.zones = (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect();
        }
    }
    out
}

/// `RewardTrack.tbl`'s types and milestone costs (the templates `FUN_1404d25c0` keeps) and `RewardTrackRewards.tbl`'s
/// ids, which the reward track manager checks entries against (`FUN_1404d16d0`, `FUN_1404d1230`).
/// `PrimalMatrixNode.tbl` and `PrimalMatrixReward.tbl` (`openstar_lua::primal_matrix`).
fn primal_matrix(fs: &FileSystem) -> openstar_lua::primal_matrix::PrimalMatrixTables {
    use openstar_lua::primal_matrix::{MatrixNodeRow, MatrixRewardSlot, PrimalMatrixTables};
    let mut nodes = Vec::new();
    if let Some(t) = table(fs, PRIMAL_MATRIX_NODE) {
        let names = [
            "ID", "positionX", "positionY", "primalMatrixNodeTypeEnum", "flags", "maxAllocations",
            "costRedEssence", "costBlueEssence", "costGreenEssence", "costPurpleEssence",
            "primalMatrixRewardIdWarrior", "primalMatrixRewardIdEngineer", "primalMatrixRewardIdEsper",
            "primalMatrixRewardIdMedic", "primalMatrixRewardIdStalker", "primalMatrixRewardIdSpellslinger",
        ];
        if let Some(c) = columns(&t, PRIMAL_MATRIX_NODE, names) {
            for r in 0..t.row_count {
                nodes.push(MatrixNodeRow {
                    id: t.u32(r, c[0]),
                    position: (t.u32(r, c[1]) as i32, t.u32(r, c[2]) as i32),
                    kind: t.u32(r, c[3]),
                    flags: t.u32(r, c[4]),
                    max_allocations: t.u32(r, c[5]),
                    costs: std::array::from_fn(|i| t.u32(r, c[6 + i])),
                    rewards: std::array::from_fn(|i| t.u32(r, c[10 + i])),
                });
            }
        }
    }
    let mut rewards = HashMap::new();
    if let Some(t) = table(fs, PRIMAL_MATRIX_REWARD) {
        let names: [String; 16] = std::array::from_fn(|i| {
            let base = ["primalMatrixRewardTypeEnum", "objectId", "subObjectId", "value"][i / 4];
            format!("{base}{}", i % 4)
        });
        let names: [&str; 16] = std::array::from_fn(|i| names[i].as_str());
        let (ids, slots) = (columns(&t, PRIMAL_MATRIX_REWARD, ["ID"]), columns(&t, PRIMAL_MATRIX_REWARD, names));
        if let (Some([id]), Some(c)) = (ids, slots) {
            for r in 0..t.row_count {
                let slots = std::array::from_fn(|i| MatrixRewardSlot {
                    kind: t.u32(r, c[i]),
                    object: t.u32(r, c[4 + i]),
                    sub_object: t.u32(r, c[8 + i]),
                    value: t.f32(r, c[12 + i]),
                });
                rewards.insert(t.u32(r, id), slots);
            }
        }
    }
    PrimalMatrixTables::new(nodes, rewards)
}

fn reward_track_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::reward_track::RewardTrackTables {
    let mut out = openstar_lua::reward_track::RewardTrackTables::default();
    if let Some(t) = table(fs, REWARD_TRACK) {
        let names = ["ID", "rewardTrackTypeEnum"];
        let cost_names: [String; 10] = std::array::from_fn(|i| format!("rewardPointCost{i:02}"));
        let cost_names: [&str; 10] = std::array::from_fn(|i| cost_names[i].as_str());
        let (ids, costs) = (columns(&t, REWARD_TRACK, names), columns(&t, REWARD_TRACK, cost_names));
        if let (Some([id, kind]), Some(costs)) = (ids, costs) {
            for r in 0..t.row_count {
                let raw: Vec<u32> = costs.iter().map(|&c| t.u32(r, c)).collect();
                out.add_track(t.u32(r, id), t.u32(r, kind), &raw);
            }
        }
        let names = [
            "ID", "localizedTextId", "localizedTextIdSummary", "assetPathImage", "assetPathButtonImage",
            "rewardTrackIdParent", "flags", "prerequisiteId",
        ];
        if let Some([id, name, summary, image, button, parent, flags, preq]) = columns(&t, REWARD_TRACK, names) {
            let prerequisites = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, preq)));
            out.prerequisites = prerequisites.filter(|&(_, preq)| preq != 0).collect();
            let rows: Vec<_> = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, parent), t.u32(r, flags))).collect();
            for r in 0..t.row_count {
                let texts = openstar_lua::reward_track::RewardTrackTexts {
                    name: text(t.u32(r, name)),
                    summary: text(t.u32(r, summary)),
                    image: t.str(r, image),
                    button_image: t.str(r, button),
                };
                out.texts.insert(t.u32(r, id), texts);
            }
            out.link_parents(&rows);
        }
    }
    if let Some(t) = table(fs, REWARD_TRACK_REWARDS) {
        let names = ["ID", "rewardTrackId", "flags", "currencyTypeId", "currencyAmount"];
        let choice_names = [
            "rewardTrackRewardTypeEnum00", "rewardTrackRewardTypeEnum01", "rewardTrackRewardTypeEnum02",
            "rewardChoiceId00", "rewardChoiceId01", "rewardChoiceId02",
            "rewardChoiceCount00", "rewardChoiceCount01", "rewardChoiceCount02",
        ];
        let (ids, choices) = (columns(&t, REWARD_TRACK_REWARDS, names), columns(&t, REWARD_TRACK_REWARDS, choice_names));
        if let (Some([id, track, flags, currency, amount]), Some(c)) = (ids, choices) {
            for r in 0..t.row_count {
                let row = openstar_lua::reward_track::RewardRow {
                    id: t.u32(r, id),
                    track: t.u32(r, track),
                    flags: t.u32(r, flags),
                    currency_type: t.u32(r, currency),
                    currency_amount: t.u32(r, amount),
                    choices: Vec::new(),
                };
                let raw: Vec<(u32, u32, u32)> =
                    (0..3).map(|i| (t.u32(r, c[i]), t.u32(r, c[3 + i]), t.u32(r, c[6 + i]))).collect();
                out.add_reward(row, &raw);
            }
        }
    }
    out
}

/// The reward rotation tables and the content index `FUN_140635b60` builds: the `WorldZone.tbl`, `World.tbl`,
/// `MatchTypeRewardRotationContent.tbl` and `PublicEvent.tbl` rows naming each `RewardRotationContent.tbl` id, in
/// table order.
fn reward_rotation_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> openstar_lua::reward_rotation::RewardRotationTables {
    use openstar_lua::reward_rotation::{EssenceRow, ItemRow, ModifierRow, RewardRotationTables};
    let mut out = RewardRotationTables::default();
    if let Some(t) = table(fs, REWARD_ROTATION_CONTENT) {
        if let Some([id, kind]) = columns(&t, REWARD_ROTATION_CONTENT, ["ID", "contentTypeEnum"]) {
            out.contents = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
        }
    }
    let limits = ["minPlayerLevel", "worldDifficultyFlags"];
    if let Some(t) = table(fs, REWARD_ROTATION_ITEM) {
        let names = ["ID", "rewardItemTypeEnum", "rewardItemObject", "count", "iconPath", limits[0], limits[1]];
        if let Some([id, kind, object, count, icon, level, flags]) = columns(&t, REWARD_ROTATION_ITEM, names) {
            for r in 0..t.row_count {
                let row = ItemRow {
                    kind: t.u32(r, kind),
                    object: t.u32(r, object),
                    count: t.u32(r, count),
                    icon: t.str(r, icon),
                    min_level: t.u32(r, level),
                    difficulty_flags: t.u32(r, flags),
                };
                out.items.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, REWARD_ROTATION_ESSENCE) {
        let names = ["ID", "accountCurrencyTypeId", limits[0], limits[1]];
        if let Some([id, currency, level, flags]) = columns(&t, REWARD_ROTATION_ESSENCE, names) {
            for r in 0..t.row_count {
                let row = EssenceRow {
                    currency: t.u32(r, currency),
                    min_level: t.u32(r, level),
                    difficulty_flags: t.u32(r, flags),
                };
                out.essences.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, REWARD_ROTATION_MODIFIER) {
        let names = ["ID", "rewardPropertyId", "rewardPropertyData", "value", limits[0], limits[1]];
        if let Some([id, property, data, value, level, flags]) = columns(&t, REWARD_ROTATION_MODIFIER, names) {
            for r in 0..t.row_count {
                let row = ModifierRow {
                    property: t.u32(r, property),
                    data: t.u32(r, data),
                    value: t.f32(r, value),
                    min_level: t.u32(r, level),
                    difficulty_flags: t.u32(r, flags),
                };
                out.modifiers.insert(t.u32(r, id), row);
            }
        }
    }
    let links = &mut out.links;
    for (path, list) in [(WORLD_ZONE, 0), (WORLD, 1)] {
        let Some(t) = table(fs, path) else { continue };
        let Some([id, content, name]) = columns(&t, path, ["ID", "rewardRotationContentId", "localizedTextIdName"])
        else {
            continue;
        };
        for r in (0..t.row_count).filter(|&r| t.u32(r, content) != 0) {
            let l = links.entry(t.u32(r, content)).or_default();
            let entry = (t.u32(r, id), text(t.u32(r, name)));
            if list == 0 { l.zones.push(entry) } else { l.worlds.push(entry) }
        }
    }
    if let Some(t) = table(fs, MATCH_TYPE_REWARD_ROTATION_CONTENT) {
        let names = ["matchTypeEnum", "rewardRotationContentIdRandomNormal", "rewardRotationContentIdRandomVeteran"];
        if let Some([kind, normal, veteran]) = columns(&t, MATCH_TYPE_REWARD_ROTATION_CONTENT, names) {
            for r in 0..t.row_count {
                if t.u32(r, normal) != 0 {
                    links.entry(t.u32(r, normal)).or_default().normal_match_types.push(t.u32(r, kind));
                }
                if t.u32(r, veteran) != 0 {
                    links.entry(t.u32(r, veteran)).or_default().veteran_match_types.push(t.u32(r, kind));
                }
            }
        }
    }
    if let Some(t) = table(fs, PUBLIC_EVENT) {
        if let Some([id, content]) = columns(&t, PUBLIC_EVENT, ["ID", "rewardRotationContentId"]) {
            for r in (0..t.row_count).filter(|&r| t.u32(r, content) != 0) {
                links.entry(t.u32(r, content)).or_default().public_events.push(t.u32(r, id));
            }
        }
    }
    out
}

/// The challenge definitions `FUN_14048cb50` builds from `Challenge.tbl` and `ChallengeTier.tbl`: rows whose
/// first tier is not a `ChallengeTier.tbl` row are left out, and the tier counts stop at the first missing tier.
fn challenge_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::challenge::ChallengeTables {
    use openstar_lua::challenge::{ChallengeDef, ChallengeTables};
    let mut out = ChallengeTables::default();
    let tiers: HashMap<u32, u32> = table(fs, CHALLENGE_TIER)
        .and_then(|t| {
            let [id, count] = columns(&t, CHALLENGE_TIER, ["ID", "count"])?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, count))).collect())
        })
        .unwrap_or_default();
    let Some(t) = table(fs, CHALLENGE) else { return out };
    let Some([id, kind, target, reward_group, flags, completion, tier0, tier1, tier2, name, restriction, zone, location, area, progress, trigger, start, indicator, qd_active, qd_inactive, reward_track]) = columns(
        &t,
        CHALLENGE,
        [
            "ID",
            "challengeTypeEnum",
            "target",
            "targetGroupIdRewardPane",
            "challengeFlags",
            "completionCount",
            "challengeTierId00",
            "challengeTierId01",
            "challengeTierId02",
            "localizedTextIdName",
            "worldZoneIdRestriction",
            "worldZoneId",
            "localizedTextIdLocation",
            "localizedTextIdAreaRestriction",
            "localizedTextIdProgress",
            "triggerVolume2IdRestriction",
            "worldLocation2IdStartLocation",
            "worldLocation2IdIndicator",
            "questDirectionIdActive",
            "questDirectionIdInactive",
            "rewardTrackId",
        ],
    ) else {
        return out;
    };
    for r in 0..t.row_count {
        let tier_counts: Vec<u32> =
            [tier0, tier1, tier2].iter().map_while(|&c| tiers.get(&t.u32(r, c)).copied()).collect();
        if tier_counts.is_empty() {
            continue;
        }
        let def = ChallengeDef {
            kind: t.u32(r, kind),
            target: t.u32(r, target),
            reward_group: t.u32(r, reward_group),
            flags: t.u32(r, flags),
            reward_track: t.u32(r, reward_track),
            completion_total: t.u32(r, completion) as i32,
            restriction_zone: t.u32(r, restriction),
            trigger_volume: t.u32(r, trigger),
            start_location: t.u32(r, start),
            indicator: t.u32(r, indicator),
            quest_directions: [t.u32(r, qd_active), t.u32(r, qd_inactive)],
            zone: t.u32(r, zone),
            tier_counts,
            name: text(t.u32(r, name)),
            description: text(t.u32(r, progress)),
            area_restriction: text(t.u32(r, area)),
            location_name: text(t.u32(r, location)),
        };
        out.defs.insert(t.u32(r, id), def);
    }
    out
}

/// `ChatChannel.tbl` in row order with the texts the channel constructor (`FUN_140401690`) reads.
fn chat_channel_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Vec<openstar_lua::chat::ChatChannelRow> {
    let Some(t) = table(fs, CHAT_CHANNEL) else { return Vec::new() };
    let Some([id, flags, name, command, abbreviation, alt0, alt1, universal0, universal1]) = columns(
        &t,
        CHAT_CHANNEL,
        [
            "ID",
            "flags",
            "localizedTextIdName",
            "localizedTextIdCommand",
            "localizedTextIdAbbreviation",
            "localizedTextIdAlternate00",
            "localizedTextIdAlternate01",
            "universalCommand00",
            "universalCommand01",
        ],
    ) else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| openstar_lua::chat::ChatChannelRow {
            id: t.u32(r, id),
            flags: t.u32(r, flags),
            name: text(t.u32(r, name)),
            command: text(t.u32(r, command)),
            abbreviation: text(t.u32(r, abbreviation)),
            alternates: [text(t.u32(r, alt0)), text(t.u32(r, alt1))],
            universal: [t.str(r, universal0), t.str(r, universal1)],
        })
        .collect()
}

/// `Tutorial.tbl` with its `TutorialPage.tbl` rows in `page` order, of which the tutorial manager takes its own
/// (`openstar_lua::Units::with_tutorials`).
fn tutorial_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> BTreeMap<u32, openstar_lua::tutorial::Tutorial> {
    let Some(t) = table(fs, TUTORIAL) else { return BTreeMap::new() };
    let names = [
        "ID", "flags", "tutorialCategoryEnum", "localizedTextIdContextualPopup", "tutorialAnchorId", "requiredLevel",
        "prerequisiteId",
    ];
    let Some([id, flags, category, popup, anchor, min_level, prerequisite]) = columns(&t, TUTORIAL, names) else {
        return BTreeMap::new();
    };
    let opt = |id: u32| (id != 0).then(|| text(id));
    let mut out: BTreeMap<u32, openstar_lua::tutorial::Tutorial> = (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::tutorial::Tutorial {
                flags: t.u32(r, flags),
                category: t.u32(r, category),
                popup: opt(t.u32(r, popup)),
                anchor: t.u32(r, anchor),
                min_level: t.u32(r, min_level),
                prerequisite: t.u32(r, prerequisite),
                pages: Vec::new(),
            };
            (t.u32(r, id), row)
        })
        .collect();
    let Some(p) = table(fs, TUTORIAL_PAGE) else { return out };
    let names = [
        "tutorialId", "page", "tutorialLayoutId", "localizedTextIdTitle", "localizedTextIdBody00",
        "localizedTextIdBody01", "localizedTextIdBody02", "sprite00", "sprite01", "sprite02", "soundEventId",
    ];
    let Some([tutorial, page, layout, title, b0, b1, b2, s0, s1, s2, sound]) = columns(&p, TUTORIAL_PAGE, names) else {
        return out;
    };
    for r in 0..p.row_count {
        let Some(row) = out.get_mut(&p.u32(r, tutorial)) else { continue };
        row.pages.push(openstar_lua::tutorial::TutorialPage {
            page: p.u32(r, page),
            layout: p.u32(r, layout),
            title: opt(p.u32(r, title)),
            bodies: [opt(p.u32(r, b0)), opt(p.u32(r, b1)), opt(p.u32(r, b2))],
            sprites: [p.str(r, s0), p.str(r, s1), p.str(r, s2)],
            sound: p.u32(r, sound),
        });
    }
    for row in out.values_mut() {
        row.pages.sort_by_key(|pg| pg.page);
    }
    out
}

fn tutorial_layouts(fs: &FileSystem) -> Vec<openstar_lua::tutorial::TutorialLayout> {
    let Some(t) = table(fs, TUTORIAL_LAYOUT) else { return Vec::new() };
    let Some([id, form, flags]) = columns(&t, TUTORIAL_LAYOUT, ["ID", "form", "flags"]) else { return Vec::new() };
    (0..t.row_count)
        .map(|r| openstar_lua::tutorial::TutorialLayout { id: t.u32(r, id), form: t.str(r, form), flags: t.u32(r, flags) })
        .collect()
}

/// `TutorialAnchor.tbl` by `ID` (`FUN_140246d00` looks a row up); the offsets are `UInt` columns the client reads
/// as signed.
fn tutorial_anchors(fs: &FileSystem) -> HashMap<u32, openstar_lua::tutorial::TutorialAnchor> {
    let Some(t) = table(fs, TUTORIAL_ANCHOR) else { return HashMap::new() };
    let names = ["ID", "tutorialAnchorOrientationEnum", "hOffset", "vOffset", "flags"];
    let Some([id, orientation, h, v, flags]) = columns(&t, TUTORIAL_ANCHOR, names) else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| {
            let anchor = openstar_lua::tutorial::TutorialAnchor {
                orientation: t.u32(r, orientation),
                h_offset: t.u32(r, h) as i32,
                v_offset: t.u32(r, v) as i32,
                flags: t.u32(r, flags),
            };
            (t.u32(r, id), anchor)
        })
        .collect()
}

/// `DailyLoginReward.tbl` in row order (`FUN_1403e0840` walks it so).
fn daily_login_rewards(fs: &FileSystem) -> Vec<openstar_lua::daily_login::DailyLoginRewardRow> {
    let Some(t) = table(fs, DAILY_LOGIN_REWARD) else { return Vec::new() };
    let Some([day, kind, object, tier]) = columns(
        &t,
        DAILY_LOGIN_REWARD,
        ["loginDay", "dailyLoginRewardTypeEnum", "rewardObjectValue", "dailyLoginRewardTierEnum"],
    ) else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| openstar_lua::daily_login::DailyLoginRewardRow {
            login_day: t.u32(r, day),
            reward_type: t.u32(r, kind),
            reward_object: t.u32(r, object),
            tier: t.u32(r, tier),
        })
        .collect()
}

/// The level-up unlocks by id: `LevelUpUnlock.tbl`, with the type's header (`LevelUpUnlockType.localizedTextId`) and
/// the description as text, then the class abilities of `SpellLevel.tbl` whose spell is known (`FUN_1404af8c0`).
fn level_up_unlock_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
    spells: &SpellCasts,
) -> HashMap<u32, openstar_lua::level_up::LevelUpUnlockRow> {
    let (Some(t), Some(types)) = (table(fs, LEVEL_UP_UNLOCK), table(fs, LEVEL_UP_UNLOCK_TYPE)) else { return HashMap::new() };
    let Some([tid, tname]) = columns(&types, LEVEL_UP_UNLOCK_TYPE, ["ID", "localizedTextId"]) else { return HashMap::new() };
    let headers: HashMap<u32, String> = (0..types.row_count).map(|r| (types.u32(r, tid), text(types.u32(r, tname)))).collect();
    let Some([id, system, level, kind, desc, icon, prereq, value]) = columns(
        &t,
        LEVEL_UP_UNLOCK,
        [
            "ID",
            "levelUpUnlockSystemEnum",
            "level",
            "levelUpUnlockTypeId",
            "localizedTextIdDescription",
            "displayIcon",
            "prerequisiteId",
            "levelUpUnlockValue",
        ],
    ) else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::level_up::LevelUpUnlockRow {
                id: t.u32(r, id),
                system: t.u32(r, system),
                level: t.u32(r, level),
                type_id: t.u32(r, kind),
                header: headers.get(&t.u32(r, kind)).cloned().unwrap_or_default(),
                description: text(t.u32(r, desc)),
                icon: t.str(r, icon),
                prerequisite: t.u32(r, prereq),
                value: t.u32(r, value),
                ..Default::default()
            };
            (row.id, row)
        })
        .chain(class_ability_unlocks(fs, text, spells, &headers))
        .collect()
}

/// The unlocks the client builds from `SpellLevel.tbl` (`FUN_1404b38e0`).
fn class_ability_unlocks(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
    spells: &SpellCasts,
    headers: &HashMap<u32, String>,
) -> Vec<(u32, openstar_lua::level_up::LevelUpUnlockRow)> {
    use openstar_lua::level_up::{SpellUnlock, CLASS_ABILITY_TYPE};
    let Some(t) = table(fs, SPELL_LEVEL) else { return Vec::new() };
    let names = ["ID", "classId", "characterLevel", "prerequisiteId", "spell4Id"];
    let Some([id, class, level, prereq, spell]) = columns(&t, SPELL_LEVEL, names) else { return Vec::new() };
    let header = headers.get(&CLASS_ABILITY_TYPE).map_or("", String::as_str);
    (0..t.row_count)
        .filter_map(|r| {
            let spell4 = t.u32(r, spell);
            let info = spells.get(spell4)?;
            let unlock = SpellUnlock {
                id: t.u32(r, id),
                class: t.u32(r, class),
                level: t.u32(r, level),
                prerequisite: t.u32(r, prereq),
                spell4,
                name: text(info.name_text_id),
                icon: spells.icon(spell4).to_string(),
            };
            unlock.unlock(header).map(|row| (row.id, row))
        })
        .collect()
}

/// `LevelUpUnlockType.tbl` in row order: (`ID`, `localizedTextId` as text), for `GameLib.GetLevelUpUnlockTypes`.
fn level_up_unlock_type_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> Option<Vec<(u32, String)>> {
    let t = table(fs, LEVEL_UP_UNLOCK_TYPE)?;
    let [id, name] = columns(&t, LEVEL_UP_UNLOCK_TYPE, ["ID", "localizedTextId"])?;
    Some((0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect())
}

/// `Creature2.localizedTextIdName` by `ID`, as text (what `FUN_14045b030` names a creature).
fn creature_name_texts(t: &Tbl, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some([id, name]) = columns(t, CREATURE2, ["ID", "localizedTextIdName"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// `Creature2.factionId` by `ID`.
fn creature_faction_ids(t: &Tbl) -> HashMap<u32, u32> {
    let Some([id, faction]) = columns(t, CREATURE2, ["ID", "factionId"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, faction))).collect()
}

/// Each creature's affiliation title, as text: `Creature2.creature2AffiliationId` to
/// `Creature2Affiliation.localizedTextIdTitle` (`Unit:GetAffiliationName`); creatures without one are left out.
fn creature_affiliation_texts(fs: &FileSystem, c: &Tbl, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(a) = table(fs, CREATURE2_AFFILIATION) else { return HashMap::new() };
    let (Some([aid, title]), Some([id, affiliation])) = (
        columns(&a, CREATURE2_AFFILIATION, ["ID", "localizedTextIdTitle"]),
        columns(c, CREATURE2, ["ID", "creature2AffiliationId"]),
    ) else {
        return HashMap::new();
    };
    let titles: HashMap<u32, u32> = (0..a.row_count).map(|r| (a.u32(r, aid), a.u32(r, title))).collect();
    (0..c.row_count)
        .filter_map(|r| {
            let t = *titles.get(&c.u32(r, affiliation)).filter(|&&t| t != 0)?;
            Some((c.u32(r, id), text(t)))
        })
        .filter(|(_, s)| !s.is_empty())
        .collect()
}

/// `CommunicatorMessages.tbl` with its texts, and each quest's givers and receivers from `Creature2.tbl`
/// `questIdGiven00..24` / `questIdReceive00..24` (`openstar_lua::communicator`).
fn communicator_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
    creature2: Option<&Tbl>,
) -> openstar_lua::communicator::CommunicatorData {
    use openstar_lua::communicator::{CommRow, CommunicatorData};
    let mut givers: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut receivers: HashMap<u32, Vec<u32>> = HashMap::new();
    if let Some(c) = creature2 {
        let given: Option<[usize; 25]> = numbered_columns(c, CREATURE2, "questIdGiven");
        let received: Option<[usize; 25]> = numbered_columns(c, CREATURE2, "questIdReceive");
        if let (Some([id]), Some(given), Some(received)) = (columns(c, CREATURE2, ["ID"]), given, received) {
            for r in 0..c.row_count {
                let creature = c.u32(r, id);
                for (cols, out) in [(&given, &mut givers), (&received, &mut receivers)] {
                    for &col in cols {
                        let quest = c.u32(r, col);
                        if quest != 0 {
                            out.entry(quest).or_default().push(creature);
                        }
                    }
                }
            }
        }
    }
    let Some(t) = table(fs, COMMUNICATOR_MESSAGES) else { return CommunicatorData::new([], givers, receivers) };
    let Some(c) = columns(
        &t,
        COMMUNICATOR_MESSAGES,
        [
            "ID",
            "localizedTextIdMessage",
            "delay",
            "flags",
            "creatureId",
            "worldId",
            "worldZoneId",
            "minLevel",
            "maxLevel",
            "quest00",
            "quest01",
            "quest02",
            "state00",
            "state01",
            "state02",
            "factionId",
            "raceId",
            "classId",
            "factionIdReputation",
            "reputationMin",
            "reputationMax",
            "questIdDelivered",
            "prerequisiteId",
            "displayDuration",
            "communicatorMessagesIdNext",
            "communicatorPortraitPlacementEnum",
            "communicatorOverlayEnum",
            "communicatorBackgroundEnum",
        ],
    ) else {
        return CommunicatorData::new([], givers, receivers);
    };
    let rows = (0..t.row_count).map(|r| {
        let v = |i: usize| t.u32(r, c[i]);
        CommRow {
            id: v(0),
            text: text(v(1)),
            text_id: v(1),
            delay: v(2),
            flags: v(3),
            creature: v(4),
            world: v(5),
            zone: v(6),
            min_level: v(7),
            max_level: v(8),
            quests: [v(9), v(10), v(11)],
            states: [v(12), v(13), v(14)],
            faction: v(15),
            race: v(16),
            class: v(17),
            reputation_faction: v(18),
            reputation_min: v(19),
            reputation_max: v(20),
            quest_delivered: v(21),
            prerequisite: v(22),
            display_duration: v(23),
            next: v(24),
            portrait: v(25),
            overlay: v(26),
            background: v(27),
        }
    });
    CommunicatorData::new(rows, givers, receivers)
}

/// The dialog's static data (`openstar_lua::dialog`) without its text lookup: the `Quest2.tbl` text columns,
/// `Quest2RandomTextLineJoin.tbl`, `RandomTextLine.tbl`, the `Creature2.tbl` greetings and the
/// `LocalizedText.tbl` VO ids (`soundEventId`), each by column name.
fn dialog_tables(fs: &FileSystem, creature2: Option<&Tbl>) -> openstar_lua::dialog::DialogData {
    use openstar_lua::dialog::{CreatureDialogText, DialogData, QuestDialogText};
    let mut data = DialogData::default();
    if let Some(t) = table(fs, QUEST2) {
        let cols = [
            "ID",
            "localizedTextIdTitle",
            "localizedTextIdAcceptResponse",
            "localizedTextIdCompleteResponse",
            "localizedTextIdGiverIncompleteResponse",
            "localizedTextIdReceiverIncompleteResponse",
        ];
        // FUN_14077ca60's columns by questVOTextType (7 has none).
        let vo_names = [
            "localizedTextIdGiverTextUnknown",
            "localizedTextIdGiverSayAccepted",
            "localizedTextIdGiverTextAccepted",
            "localizedTextIdGiverSayDecline",
            "localizedTextIdReceiverTextAccepted",
            "localizedTextIdReceiverTextAchieved",
            "localizedTextIdReceiverSayCompleted",
        ];
        let says: Option<[usize; 5]> = numbered_columns(&t, QUEST2, "localizedTextIdMoreInfoSay");
        let infos: Option<[usize; 5]> = numbered_columns(&t, QUEST2, "localizedTextIdMoreInfoText");
        let (c, vo) = (columns(&t, QUEST2, cols), columns(&t, QUEST2, vo_names));
        if let (Some(c), Some(vo), Some(says), Some(infos)) = (c, vo, says, infos) {
            for r in 0..t.row_count {
                let mut vo_texts = [0; 13];
                for (k, &col) in vo.iter().enumerate() {
                    vo_texts[k] = t.u32(r, col);
                }
                for (i, &col) in infos.iter().enumerate() {
                    vo_texts[8 + i] = t.u32(r, col);
                }
                let q = QuestDialogText {
                    title: t.u32(r, c[1]),
                    accept_response: t.u32(r, c[2]),
                    complete_response: t.u32(r, c[3]),
                    giver_incomplete_response: t.u32(r, c[4]),
                    receiver_incomplete_response: t.u32(r, c[5]),
                    more_info_say: says.map(|col| t.u32(r, col)),
                    vo_texts,
                };
                data.quests.insert(t.u32(r, c[0]), q);
            }
        }
    }
    let join_path = "ClientData://DB/Quest2RandomTextLineJoin.tbl";
    if let Some(t) = table(fs, join_path) {
        if let Some([quest, kind, line]) = columns(&t, join_path, ["quest2Id", "questVOTextType", "randomTextLineId"]) {
            for r in 0..t.row_count {
                data.random_lines.entry((t.u32(r, quest), t.u32(r, kind))).or_default().push(t.u32(r, line));
            }
        }
    }
    let line_path = "ClientData://DB/RandomTextLine.tbl";
    if let Some(t) = table(fs, line_path) {
        if let Some([id, text]) = columns(&t, line_path, ["ID", "localizedTextId"]) {
            data.line_texts = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, text))).collect();
        }
    }
    if let Some(c) = creature2 {
        let cols = [
            "ID",
            "localizedTextIdDefaultGreeting",
            "randomTextLineIdIntro",
            "localizedTextIdReturnGreeting",
            "randomTextLineIdCompleted",
            "localizedTextIdCompletedGreeting",
        ];
        let hellos: Option<[usize; 10]> = numbered_columns(c, CREATURE2, "randomTextLineIdHello");
        let returns: Option<[usize; 10]> = numbered_columns(c, CREATURE2, "randomTextLineIdReturn");
        let goodbyes: Option<[usize; 10]> = numbered_columns(c, CREATURE2, "randomTextLineIdGoodbye");
        if let (Some([id, greeting, intro, back, line, completed]), Some(returns), Some(goodbyes), Some(hellos)) =
            (columns(c, CREATURE2, cols), returns, goodbyes, hellos)
        {
            for r in 0..c.row_count {
                let row = CreatureDialogText {
                    default_greeting: c.u32(r, greeting),
                    intro_line: c.u32(r, intro),
                    return_greeting: c.u32(r, back),
                    return_lines: returns.map(|col| c.u32(r, col)),
                    completed_line: c.u32(r, line),
                    completed_greeting: c.u32(r, completed),
                    goodbye_lines: goodbyes.map(|col| c.u32(r, col)),
                    hello_lines: hellos.map(|col| c.u32(r, col)),
                };
                if row != CreatureDialogText::default() {
                    data.creatures.insert(c.u32(r, id), row);
                }
            }
        }
    }
    let text_path = "ClientData://DB/LocalizedText.tbl";
    if let Some(t) = table(fs, text_path) {
        if let Some([id, sound]) = columns(&t, text_path, ["ID", "soundEventId"]) {
            data.vo = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, sound))).filter(|&(_, s)| s != 0).collect();
        }
    }
    data
}

/// `PathLevel.tbl` per `pathTypeEnum`: `(pathXP, pathLevel)` in table order (`FUN_140491d60` searches them).
fn path_levels(fs: &FileSystem) -> openstar_lua::path::PathLevels {
    let mut levels = openstar_lua::path::PathLevels::new();
    let Some(t) = table(fs, PATH_LEVEL) else { return levels };
    let Some([path, level, xp]) = columns(&t, PATH_LEVEL, ["pathTypeEnum", "pathLevel", "pathXP"]) else { return levels };
    for r in 0..t.row_count {
        levels.entry(t.u32(r, path)).or_default().push((t.u32(r, xp), t.u32(r, level)));
    }
    levels
}

/// `PathScientistScanBotProfile.tbl` by `ID` (`openstar_lua::path`).
fn scanbot_profiles(fs: &FileSystem) -> openstar_lua::path::ScanBotProfiles {
    use openstar_lua::path::ScanBotProfileRow;
    let Some(t) = table(fs, SCANBOT_PROFILE) else { return Default::default() };
    let numbers = [
        "ID", "scanTimeMS", "processingTimeMS", "socketCount", "localizedTextId", "minCooldownTimeMs", "maxCooldownTimeMs",
    ];
    let factors = ["scanAOERange", "maxSeekDistance", "speedMultiplier", "thoroughnessMultiplier", "healthMultiplier"];
    let (Some([id, scan, processing, sockets, name, min, max]), Some([aoe, seek, speed, thoroughness, health])) =
        (columns(&t, SCANBOT_PROFILE, numbers), columns(&t, SCANBOT_PROFILE, factors))
    else {
        return Default::default();
    };
    (0..t.row_count)
        .map(|r| {
            let row = ScanBotProfileRow {
                name_text: t.u32(r, name),
                aoe_range: t.f32(r, aoe),
                max_seek: t.f32(r, seek),
                speed: t.f32(r, speed),
                thoroughness: t.f32(r, thoroughness),
                health: t.f32(r, health),
                cooldowns_ms: [t.u32(r, min), t.u32(r, max)],
                scan_time_ms: t.u32(r, scan),
                processing_time_ms: t.u32(r, processing),
                socket_count: t.u32(r, sockets),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `PathReward.tbl` in table order, each level reward with its `PathLevel.tbl` row's `(pathTypeEnum, pathLevel)`
/// (`openstar_lua::path`).
fn path_rewards(fs: &FileSystem) -> openstar_lua::path::PathRewards {
    use openstar_lua::path::PathRewardRow;
    let path = "ClientData://DB/PathReward.tbl";
    let Some(t) = table(fs, path) else { return Vec::new() };
    let cols = ["ID", "pathRewardTypeEnum", "objectId", "spell4Id", "item2Id", "quest2Id", "characterTitleId",
        "prerequisiteId", "count", "pathScientistScanBotProfileId"];
    let Some([id, kind, object, spell, item, quest, title, prereq, count, profile]) = columns(&t, path, cols) else {
        return Vec::new();
    };
    let mut levels = HashMap::new();
    if let Some(l) = table(fs, PATH_LEVEL) {
        if let Some([lid, lpath, llevel]) = columns(&l, PATH_LEVEL, ["ID", "pathTypeEnum", "pathLevel"]) {
            levels = (0..l.row_count).map(|r| (l.u32(r, lid), (l.u32(r, lpath), l.u32(r, llevel)))).collect();
        }
    }
    (0..t.row_count)
        .map(|r| {
            let reward_type = t.u32(r, kind);
            let object_id = t.u32(r, object);
            PathRewardRow {
                id: t.u32(r, id),
                reward_type,
                object_id,
                spell: t.u32(r, spell),
                item: t.u32(r, item),
                quest: t.u32(r, quest),
                title: t.u32(r, title),
                prerequisite: t.u32(r, prereq),
                count: t.u32(r, count),
                scanbot_profile: t.u32(r, profile),
                level: levels.get(&object_id).copied(),
            }
        })
        .collect()
}

/// `PetFlair.tbl` by `ID` (`openstar_lua::collectibles`).
fn pet_flair_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::PetFlairs {
    use openstar_lua::{PetFlairRow, PetFlairs};
    let Some(t) = table(fs, PET_FLAIR) else { return Default::default() };
    let Some([id, bit0, bit1, kind, spell, tooltip, display0, display1, prereq]) = columns(
        &t,
        PET_FLAIR,
        [
            "ID",
            "unlockBitIndex00",
            "unlockBitIndex01",
            "type",
            "spell4Id",
            "localizedTextIdTooltip",
            "itemDisplayId00",
            "itemDisplayId01",
            "prerequisiteId",
        ],
    ) else {
        return Default::default();
    };
    let rows = (0..t.row_count)
        .map(|r| {
            let row = PetFlairRow {
                unlock_bits: [t.u32(r, bit0), t.u32(r, bit1)],
                kind: t.u32(r, kind),
                spell4_id: t.u32(r, spell),
                tooltip: text(t.u32(r, tooltip)),
                item_displays: [t.u32(r, display0), t.u32(r, display1)],
                prerequisite: t.u32(r, prereq),
            };
            (t.u32(r, id), row)
        })
        .collect();
    PetFlairs::new(rows)
}

/// `PathEpisode.tbl` and `PathMission.tbl`, the static path data (`openstar_lua::path_episode`).
fn path_tables(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
    voices: &HashMap<u32, u32>,
) -> openstar_lua::path_episode::PathData {
    use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow};
    let mut data = PathData::default();
    if let Some(t) = table(fs, PATH_EPISODE) {
        let cols = ["ID", "localizedTextIdName", "localizedTextIdSummary", "worldId", "worldZoneId", "pathTypeEnum"];
        if let Some([id, name, summary, world, zone, path]) = columns(&t, PATH_EPISODE, cols) {
            for r in 0..t.row_count {
                let row = PathEpisodeRow {
                    name: text(t.u32(r, name)),
                    summary: text(t.u32(r, summary)),
                    world: t.u32(r, world),
                    world_zone: t.u32(r, zone),
                    path_type: t.u32(r, path),
                };
                data.episodes.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, PATH_MISSION) {
        let cols = [
            "ID",
            "pathMissionTypeEnum",
            "pathMissionDisplayTypeEnum",
            "objectId",
            "localizedTextIdName",
            "localizedTextIdSummary",
            "pathEpisodeId",
            "pathMissionFlags",
            "pathMissionFactionEnum",
            "prerequisiteId",
            "localizedTextIdUnlock",
        ];
        let places = ["worldLocation2Id00", "worldLocation2Id01", "worldLocation2Id02", "worldLocation2Id03", "questDirectionId"];
        let places = columns(&t, PATH_MISSION, places);
        let path_type = columns(&t, PATH_MISSION, ["pathTypeEnum"]);
        let call = columns(&t, PATH_MISSION, ["localizedTextIdCommunicator", "creature2IdContactOverride"]);
        if let Some([id, kind, display, object, name, summary, episode, flags, faction, prereq, unlock]) =
            columns(&t, PATH_MISSION, cols)
        {
            for r in 0..t.row_count {
                let [l0, l1, l2, l3, qd] = places.map_or([0; 5], |c| c.map(|c| t.u32(r, c)));
                let [completed, contact] = call.map_or([0; 2], |c| c.map(|c| t.u32(r, c)));
                let row = PathMissionRow {
                    path_type: path_type.map_or(0, |[c]| t.u32(r, c)),
                    mission_type: t.u32(r, kind),
                    display_type: t.u32(r, display),
                    object_id: t.u32(r, object),
                    name: text(t.u32(r, name)),
                    summary: text(t.u32(r, summary)),
                    unlock: text(t.u32(r, unlock)),
                    completed: text(completed),
                    voices: [t.u32(r, unlock), completed].map(|id| voices.get(&id).copied().unwrap_or(0)),
                    contact,
                    episode: t.u32(r, episode),
                    flags: t.u32(r, flags),
                    faction: t.u32(r, faction),
                    prerequisite: t.u32(r, prereq),
                    world_locations: [l0, l1, l2, l3],
                    quest_direction: qd,
                };
                data.missions.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, PATH_SOLDIER_ACTIVATE) {
        if let Some([id, mode]) = columns(&t, PATH_SOLDIER_ACTIVATE, ["ID", "soldierActivateModeEnum"]) {
            data.soldier_activate = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, mode))).collect();
        }
    }
    if let Some(t) = table(fs, PATH_SCIENTIST_CREATURE_INFO) {
        if let Some([id, count, kind]) =
            columns(&t, PATH_SCIENTIST_CREATURE_INFO, ["ID", "checklistCount", "scientistCreatureTypeEnum"])
        {
            data.scientist_creature_checklist = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, count))).collect();
            data.scientist_creature_type = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
        }
    }
    if let Some(t) = table(fs, PATH_SCIENTIST_DATACUBE_DISCOVERY) {
        if let Some([id, zone]) = columns(&t, PATH_SCIENTIST_DATACUBE_DISCOVERY, ["ID", "worldZoneId"]) {
            data.datacube_discovery_zone = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, zone))).collect();
        }
    }
    let soldier_event = "ClientData://DB/PathSoldierEvent.tbl";
    if let Some(t) = table(fs, soldier_event) {
        let names = ["ID", "pathSoldierEventType", "maxTimeBetweenWaves", "maxEventTime", "towerDefenseBuildTimeMS",
            "initialSpawnTime"];
        if let Some([id, kind, between, event, build, spawn]) = columns(&t, soldier_event, names) {
            data.soldier_events = (0..t.row_count)
                .map(|r| {
                    let row = openstar_lua::soldier_event::SoldierEventRow {
                        kind: t.u32(r, kind),
                        max_time_between_waves: t.u32(r, between),
                        max_event_time: t.u32(r, event),
                        tower_defense_build_time: t.u32(r, build),
                        initial_spawn_time: t.u32(r, spawn),
                        waves: Vec::new(),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    // `FUN_140616f80`: each wave row joins its event's wave map, keyed by `waveIndex` (`FUN_140617640`).
    let soldier_wave = "ClientData://DB/PathSoldierEventWave.tbl";
    if let Some(t) = table(fs, soldier_wave) {
        if let Some([event, index]) = columns(&t, soldier_wave, ["pathSoldierEventId", "waveIndex"]) {
            for r in 0..t.row_count {
                if let Some(e) = data.soldier_events.get_mut(&t.u32(r, event)) {
                    e.waves.push(t.u32(r, index));
                }
            }
            for e in data.soldier_events.values_mut() {
                e.waves.sort_unstable();
                e.waves.dedup();
            }
        }
    }
    if let Some(t) = table(fs, PATH_EXPLORER_ACTIVATE) {
        if let Some([id]) = columns(&t, PATH_EXPLORER_ACTIVATE, ["ID"]) {
            data.explorer_activate = (0..t.row_count).map(|r| t.u32(r, id)).collect();
        }
    }
    // `FUN_14056d330`'s count from each objective table, by mission type.
    enum Needed {
        Column(&'static str),
        Texts(&'static str, usize),
        NonZero(&'static str, usize),
    }
    for (types, file, needed) in [
        (&[4][..], "PathSoldierAssassinate", Needed::Column("count")),
        (&[5, 6], "PathSoldierActivate", Needed::Column("count")),
        (&[7], "PathSoldierSWAT", Needed::Column("count")),
        (&[0x11], "PathExplorerActivate", Needed::Column("count")),
        (&[0x12], "PathExplorerPowerMap", Needed::Column("collectQuantity")),
        // PROVISIONAL: through the settler hub manager (`FUN_140432960`), taken to hold every row.
        (&[0x13], "PathSettlerHub", Needed::Column("missionCount")),
        (&[0x15], "PathSettlerInfrastructure", Needed::Column("missionCount")),
        (&[0x14], "PathScientistFieldStudy", Needed::Texts("localizedTextIdChecklist", 8)),
        (&[0x17], "PathScientistSpecimenSurvey", Needed::Texts("localizedTextIdObjective", 10)),
        (&[0x19], "PathSettlerMayor", Needed::Texts("localizedTextId", 8)),
        (&[0x1a], "PathSettlerSheriff", Needed::NonZero("quest2IdSheriff", 8)),
    ] {
        let path = format!("ClientData://DB/{file}.tbl");
        let Some(t) = table(fs, &path) else { continue };
        let Some([id]) = columns(&t, &path, ["ID"]) else { continue };
        let numbered = |prefix: &str, n: usize| -> Option<Vec<usize>> {
            (0..n).map(|i| columns(&t, &path, [format!("{prefix}{i:02}").as_str()]).map(|[c]| c)).collect()
        };
        let cols = match needed {
            Needed::Column(name) => columns(&t, &path, [name]).map(|[c]| vec![c]),
            Needed::Texts(prefix, n) | Needed::NonZero(prefix, n) => numbered(prefix, n),
        };
        let Some(cols) = cols else { continue };
        for r in 0..t.row_count {
            let n = match needed {
                Needed::Column(_) => t.u32(r, cols[0]),
                Needed::Texts(..) => cols.iter().filter(|&&c| t.u32(r, c) != 0 && !text(t.u32(r, c)).is_empty()).count() as u32,
                Needed::NonZero(..) => cols.iter().filter(|&&c| t.u32(r, c) != 0).count() as u32,
            };
            for &ty in types {
                data.needed.insert((ty, t.u32(r, id)), n);
            }
        }
    }
    settler_boards(fs, text, &mut data);
    path_locations(fs, &mut data);
    explorer_areas(fs, text, &mut data);
    settler_tables(fs, text, &mut data);
    explorer_tables(fs, text, &mut data);
    data.scientist = scientist_tables(fs, text);
    data.tower_defenses = tower_defense_rows(fs, text);
    data
}

/// What the Explorer's scavenger hunts, power maps and doors read (`openstar_lua::path_explorer`).
fn explorer_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String, data: &mut openstar_lua::path_episode::PathData) {
    use openstar_lua::path_explorer::{ExplorerDoorRow, PowerMapRow, ScavengerClueRow, ScavengerHuntRow};
    let path = "ClientData://DB/PathExplorerScavengerClue.tbl";
    if let Some(t) = table(fs, path) {
        let cols = ["ID", "localizedTextIdClue", "explorerScavengerClueTypeEnum", "activeRadius", "worldLocation2IdMiniMap"];
        if let Some([id, clue, kind, radius, location]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let row = ScavengerClueRow {
                    text: text(t.u32(r, clue)),
                    kind: t.u32(r, kind),
                    radius: t.f32(r, radius),
                    location: t.u32(r, location),
                };
                data.scavenger_clues.insert(t.u32(r, id), row);
            }
        }
    }
    let path = "ClientData://DB/PathExplorerScavengerHunt.tbl";
    if let Some(t) = table(fs, path) {
        let cols = ["ID", "creature2IdStart", "localizedTextIdStart", "spell4IdRelic", "assetPathSprite"];
        let clues = numbered_columns::<7>(&t, path, "pathExplorerScavengerClueId");
        if let (Some([id, creature, start, relic, sprite]), Some(clues)) = (columns(&t, path, cols), clues) {
            for r in 0..t.row_count {
                let row = ScavengerHuntRow {
                    start_creature: t.u32(r, creature),
                    clues: clues.map(|c| t.u32(r, c)).into_iter().filter(|c| data.scavenger_clues.contains_key(c)).collect(),
                    start_text: text(t.u32(r, start)),
                    relic_spell: t.u32(r, relic),
                    sprite: t.str(r, sprite),
                };
                data.scavenger_hunts.insert(t.u32(r, id), row);
            }
        }
    }
    let path = "ClientData://DB/PathExplorerPowerMap.tbl";
    if let Some(t) = table(fs, path) {
        let cols = ["ID", "distanceThreshold", "collectQuantity", "victoryPauseMS", "localizedTextIdInfo"];
        if let Some([id, distance, needed, pause, info]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let row = PowerMapRow {
                    distance: t.u32(r, distance),
                    needed: t.u32(r, needed),
                    pause_ms: t.u32(r, pause),
                    info: text(t.u32(r, info)),
                };
                data.power_maps.insert(t.u32(r, id), row);
            }
        }
    }
    let path = "ClientData://DB/PathExplorerDoor.tbl";
    if let Some(t) = table(fs, path) {
        if let Some([id, inside]) = columns(&t, path, ["ID", "worldZoneIdInsideMicro"]) {
            let door = |r| ExplorerDoorRow { inside_zone: t.u32(r, inside), entrances: Vec::new() };
            data.explorer_doors = (0..t.row_count).map(|r| (t.u32(r, id), door(r))).collect();
        }
    }
    let path = "ClientData://DB/PathExplorerDoorEntrance.tbl";
    if let Some(t) = table(fs, path) {
        if let Some([door, location]) = columns(&t, path, ["pathExplorerDoorId", "worldLocation2IdSurfaceRevealed"]) {
            for r in 0..t.row_count {
                if let Some(d) = data.explorer_doors.get_mut(&t.u32(r, door)) {
                    d.entrances.push(t.u32(r, location));
                }
            }
        }
    }
}

/// What the Scientist's missions read (`openstar_lua::path_scientist`).
fn scientist_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::path_scientist::ScientistData {
    use openstar_lua::path_scientist::{ExperimentRow, PatternRow, ScientistData};
    let mut data = ScientistData::default();
    if let Some(t) = table(fs, PATH_SCIENTIST_CREATURE_INFO) {
        if let Some([id, icon]) = columns(&t, PATH_SCIENTIST_CREATURE_INFO, ["ID", "displayIcon"]) {
            data.icons = (0..t.row_count).map(|r| (t.u32(r, id), t.str(r, icon))).collect();
        }
    }
    let path = "ClientData://DB/PathScientistFieldStudy.tbl";
    if let Some(t) = table(fs, path) {
        let slots = numbered_columns::<8>(&t, path, "localizedTextIdChecklist").zip(numbered_columns::<8>(&t, path, "behaviorType"));
        if let (Some([id]), Some((names, behaviors))) = (columns(&t, path, ["ID"]), slots) {
            let study = |r| names.iter().zip(behaviors).map(|(&n, b)| (text(t.u32(r, n)), t.u32(r, b))).collect();
            data.field_studies = (0..t.row_count).map(|r| (t.u32(r, id), study(r))).collect();
        }
    }
    let path = "ClientData://DB/PathScientistSpecimenSurvey.tbl";
    if let Some(t) = table(fs, path) {
        let names = numbered_columns::<10>(&t, path, "localizedTextIdObjective");
        if let (Some([id]), Some(names)) = (columns(&t, path, ["ID"]), names) {
            let survey = |r| names.iter().map(|&n| text(t.u32(r, n))).collect();
            data.surveys = (0..t.row_count).map(|r| (t.u32(r, id), survey(r))).collect();
        }
    }
    let path = "ClientData://DB/PathScientistExperimentation.tbl";
    if let Some(t) = table(fs, path) {
        if let Some([id, attempts]) = columns(&t, path, ["ID", "numAttempts"]) {
            let row = |r| ExperimentRow { attempts: t.u32(r, attempts), patterns: Vec::new() };
            data.experiments = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    let path = "ClientData://DB/PathScientistExperimentationPattern.tbl";
    if let Some(t) = table(fs, path) {
        let cols =
            ["ID", "localizedTextIdName", "localizedTextIdDescription", "pathScientistExperimentationId", "iconAssetPath"];
        if let Some([id, name, description, experiment, icon]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let row = PatternRow {
                    name: text(t.u32(r, name)),
                    description: text(t.u32(r, description)),
                    icon: t.str(r, icon),
                };
                data.patterns.insert(t.u32(r, id), row);
                if let Some(e) = data.experiments.get_mut(&t.u32(r, experiment)) {
                    e.patterns.push(t.u32(r, id));
                }
            }
        }
    }
    data
}

/// `PathSoldierTowerDefense.tbl` by ID: what a tower defense's events let build (`openstar_lua::soldier_event`).
fn tower_defense_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> BTreeMap<u32, openstar_lua::soldier_event::TowerDefenseRow> {
    let path = "ClientData://DB/PathSoldierTowerDefense.tbl";
    let Some(t) = table(fs, path) else { return BTreeMap::new() };
    let cols = [
        "ID", "pathSoldierEventId", "buildCost", "localizedTextIdName", "worldLocation2IdDisplay",
        "soldierTowerDefenseImprovementType",
    ];
    let Some([id, event, cost, name, location, kind]) = columns(&t, path, cols) else { return BTreeMap::new() };
    let row = |r| openstar_lua::soldier_event::TowerDefenseRow {
        event: t.u32(r, event),
        cost: t.u32(r, cost),
        name: text(t.u32(r, name)),
        location: t.u32(r, location),
        kind: t.u32(r, kind),
    };
    (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect()
}

/// `PathSettlerMayor.tbl` and `PathSettlerSheriff.tbl`: their missions' slots and the title they give.
fn settler_boards(fs: &FileSystem, text: &dyn Fn(u32) -> String, data: &mut openstar_lua::path_episode::PathData) {
    use openstar_lua::path_episode::SettlerBoardRow;
    for (kind, path, texts, quests) in [
        (0x19, "ClientData://DB/PathSettlerMayor.tbl", "localizedTextId", None),
        (0x1a, "ClientData://DB/PathSettlerSheriff.tbl", "localizedTextIdDescription", Some("quest2IdSheriff")),
    ] {
        let Some(t) = table(fs, path) else { continue };
        let Some([id, title]) = columns(&t, path, ["ID", "characterTitleIdReward"]) else { continue };
        let Some(texts) = numbered_columns::<8>(&t, path, texts) else { continue };
        let quests = quests.and_then(|q| numbered_columns::<8>(&t, path, q));
        for r in 0..t.row_count {
            let row = SettlerBoardRow {
                texts: texts.map(|c| text(t.u32(r, c))),
                quests: quests.map_or([0; 8], |q| q.map(|c| t.u32(r, c))),
                title: t.u32(r, title),
            };
            data.settler_boards.insert((kind, t.u32(r, id)), row);
        }
    }
}

/// `PathSettlerHub.tbl`, `PathSettlerInfrastructure.tbl` and `PathSettlerImprovementGroup.tbl`: the settler hub
/// manager's hubs, infrastructures and depots (`DAT_140c65960`, `FUN_1404931c0`; `openstar_lua::settler_hub`).
fn settler_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String, data: &mut openstar_lua::path_episode::PathData) {
    use openstar_lua::settler_hub::{SettlerHubRow, SettlerImprovementGroupRow, SettlerImprovementRow, SettlerInfrastructureRow};
    let path = "ClientData://DB/PathSettlerHub.tbl";
    if let Some(t) = table(fs, path) {
        let cols = [
            "ID",
            "maxAvenueEconomy",
            "maxAvenueSecurity",
            "maxAvenueQualityOfLife",
            "localizedTextIdEconomy",
            "localizedTextIdSecurity",
            "localizedTextIdQualityOfLife",
            "worldZoneId",
            "flags",
            "item2IdResource00",
            "item2IdResource01",
            "item2IdResource02",
        ];
        let reward = columns(&t, path, ["localizedTextIdRewardNotify"]);
        let places: [Option<[usize; 4]>; 3] =
            std::array::from_fn(|i| numbered_columns::<4>(&t, path, &format!("worldLocation2IdMapResource{i:02}Loc")));
        if let Some([id, m0, m1, m2, t0, t1, t2, zone, flags, r0, r1, r2]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let row = SettlerHubRow {
                    max_avenue: [t.u32(r, m0), t.u32(r, m1), t.u32(r, m2)],
                    improvement: [text(t.u32(r, t0)), text(t.u32(r, t1)), text(t.u32(r, t2))],
                    world_zone: t.u32(r, zone),
                    flags: t.u32(r, flags),
                    resources: [t.u32(r, r0), t.u32(r, r1), t.u32(r, r2)],
                    resource_locations: places.map(|p| p.map_or([0; 4], |p| p.map(|c| t.u32(r, c)))),
                    reward_text: reward.map_or_else(String::new, |[c]| text(t.u32(r, c))),
                };
                data.settler_hubs.insert(t.u32(r, id), row);
            }
        }
    }
    // The hub a scout or infrastructure mission belongs to (the static path data's multimap, `0x1404911c0`).
    for (mission_type, path, column) in [
        (0x1b, "ClientData://DB/PathExplorerArea.tbl", "pathSettlerHubId"),
        (0x15, "ClientData://DB/PathSettlerInfrastructure.tbl", "pathSettlerHubId00"),
    ] {
        let Some(t) = table(fs, path) else { continue };
        let Some([id, hub]) = columns(&t, path, ["ID", column]) else { continue };
        data.settler_mission_hubs.extend((0..t.row_count).map(|r| ((mission_type, t.u32(r, id)), t.u32(r, hub))));
    }
    let path = "ClientData://DB/PathSettlerInfrastructure.tbl";
    if let Some(t) = table(fs, path) {
        let cols = [
            "ID",
            "pathSettlerHubId00",
            "pathSettlerHubId01",
            "localizedTextIdObjective",
            "worldZoneId",
            "count",
            "maxTime",
            "creature2IdDepot",
        ];
        if let Some([id, h0, h1, objective, zone, count, max_time, depot]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                // Only rows with a count and a depot get an object.
                if t.u32(r, count) == 0 || t.u32(r, depot) == 0 {
                    continue;
                }
                data.settler_infrastructures.push(SettlerInfrastructureRow {
                    id: t.u32(r, id),
                    hubs: [t.u32(r, h0), t.u32(r, h1)],
                    objective: text(t.u32(r, objective)),
                    world_zone: t.u32(r, zone),
                    count: t.u32(r, count),
                    max_time: t.u32(r, max_time),
                    depot: t.u32(r, depot),
                });
            }
        }
    }
    let path = "ClientData://DB/PathSettlerImprovement.tbl";
    if let Some(t) = table(fs, path) {
        let costs = numbered_columns::<3>(&t, path, "countResource");
        let recontribution = numbered_columns::<3>(&t, path, "countRecontributionResource");
        if let (Some([id, spell]), Some(costs), Some(again)) = (columns(&t, path, ["ID", "spell4IdDisplay"]), costs, recontribution) {
            let row = |r| SettlerImprovementRow {
                cost: costs.map(|c| t.u32(r, c)),
                recontribution: again.map(|c| t.u32(r, c)),
                spell: t.u32(r, spell),
            };
            data.settler_improvements = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    let path = "ClientData://DB/PathSettlerImprovementGroup.tbl";
    if let Some(t) = table(fs, path) {
        let cols = [
            "ID", "pathSettlerHubId", "pathSettlerImprovementGroupFlags", "creature2IdDepot", "localizedTextIdName",
            "settlerAvenueTypeEnum",
        ];
        let built = [
            "contributionValue", "perTierBonusContributionValue", "durationPerBundleMs",
            "pathSettlerImprovementGroupIdOutpostRequired", "worldLocation2IdDisplayPoint",
        ];
        let built = columns(&t, path, built);
        let tiers = numbered_columns::<4>(&t, path, "pathSettlerImprovementIdTier");
        if let Some([id, hub, flags, depot, name, avenue]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let [contribution, tier_bonus, duration_ms, outpost, location] = built.map_or([0; 5], |c| c.map(|c| t.u32(r, c)));
                let tiers = tiers.into_iter().flatten().map(|c| t.u32(r, c));
                let row = SettlerImprovementGroupRow {
                    hub: t.u32(r, hub),
                    name: text(t.u32(r, name)),
                    avenue: t.u32(r, avenue),
                    depot: t.u32(r, depot),
                    contribution,
                    tier_bonus,
                    duration_ms,
                    outpost,
                    tiers: tiers.filter(|i| data.settler_improvements.contains_key(i)).collect(),
                    location,
                };
                data.settler_groups.insert(t.u32(r, id), row);
                let depot = t.u32(r, depot);
                if depot != 0 && t.u32(r, flags) & 1 == 0 {
                    data.settler_depots.entry(depot).or_insert(t.u32(r, hub));
                }
            }
        }
    }
}

/// `PathExplorerArea.tbl` and `PathExplorerNode.tbl`: the explorer node manager's areas (`DAT_140c65978 + 0x10`),
/// each with its nodes in `ID` order (`openstar_lua::path_episode::PathData::explorer_areas`).
fn explorer_areas(fs: &FileSystem, text: &dyn Fn(u32) -> String, data: &mut openstar_lua::path_episode::PathData) {
    use openstar_lua::path_episode::ExplorerNodeRow;
    let area_path = "ClientData://DB/PathExplorerArea.tbl";
    let node_path = "ClientData://DB/PathExplorerNode.tbl";
    let Some(areas) = table(fs, area_path) else { return };
    let Some([area_id]) = columns(&areas, area_path, ["ID"]) else { return };
    let mut by_area: HashMap<u32, Vec<ExplorerNodeRow>> =
        (0..areas.row_count).map(|r| (areas.u32(r, area_id), Vec::new())).collect();
    if let Some(t) = table(fs, node_path) {
        let cols = [
            "ID",
            "pathExplorerAreaId",
            "worldLocation2Id",
            "questDirectionId",
            "localizedTextIdSettlerButton",
            "spline2Id",
        ];
        if let Some([id, area, location, direction, button, spline]) = columns(&t, node_path, cols) {
            for r in 0..t.row_count {
                let Some(nodes) = by_area.get_mut(&t.u32(r, area)) else { continue };
                let button = t.u32(r, button);
                nodes.push(ExplorerNodeRow {
                    id: t.u32(r, id),
                    world_location: t.u32(r, location),
                    spline: t.u32(r, spline),
                    quest_direction: t.u32(r, direction),
                    settler_button: (button != 0).then(|| text(button)),
                });
            }
        }
    }
    for nodes in by_area.values_mut() {
        nodes.sort_by_key(|n| n.id);
    }
    data.explorer_areas = by_area;
}

/// `WorldLocation2.tbl` and the objective tables' per-slot locations, which `PathMission:GetDistance`
/// (`FUN_14067c090` -> `FUN_14056c320`) reads.
fn path_locations(fs: &FileSystem, data: &mut openstar_lua::path_episode::PathData) {
    use openstar_lua::path_episode::WorldLocation;
    let path = "ClientData://DB/WorldLocation2.tbl";
    if let Some(t) = table(fs, path) {
        let cols = [
            "ID", "radius", "maxVerticalDistance", "position0", "position1", "position2", "worldId", "worldZoneId", "phases",
        ];
        if let Some([id, radius, vertical, x, y, z, world, zone, phases]) = columns(&t, path, cols) {
            for r in 0..t.row_count {
                let row = WorldLocation {
                    radius: t.f32(r, radius),
                    max_vertical: t.f32(r, vertical),
                    position: [t.f32(r, x), t.f32(r, y), t.f32(r, z)],
                    world: t.u32(r, world),
                    zone: t.u32(r, zone),
                    phases: t.u32(r, phases),
                };
                data.world_locations.insert(t.u32(r, id), row);
            }
        }
    }
    // (mission type, table, location column prefix, quest direction column prefix, slots)
    for (ty, file, locations, directions, n) in [
        (0x14, "PathScientistFieldStudy", "worldLocation2IdIndicator", None, 8),
        (0x17, "PathScientistSpecimenSurvey", "worldLocation2Id", Some("questDirectionId"), 10),
        (0x19, "PathSettlerMayor", "worldLocation2Id", Some("questDirectionId"), 8),
    ] {
        let path = format!("ClientData://DB/{file}.tbl");
        let Some(t) = table(fs, &path) else { continue };
        let Some([id]) = columns(&t, &path, ["ID"]) else { continue };
        let numbered = |prefix: &str| -> Option<Vec<usize>> {
            (0..n).map(|i| columns(&t, &path, [format!("{prefix}{i:02}").as_str()]).map(|[c]| c)).collect()
        };
        let Some(locs) = numbered(locations) else { continue };
        let dirs = match directions {
            Some(prefix) => match numbered(prefix) {
                Some(d) => Some(d),
                None => continue,
            },
            None => None,
        };
        for r in 0..t.row_count {
            let slots = (0..n)
                .map(|i| (t.u32(r, locs[i]), dirs.as_ref().map_or(0, |d| t.u32(r, d[i]))))
                .collect();
            data.slot_locations.insert((ty, t.u32(r, id)), slots);
        }
    }
}

/// `Quest2.tbl`, `QuestObjective.tbl`, `Episode.tbl` and `EpisodeQuest.tbl`, the quest log's static data
/// (`openstar_lua::quest_log`).
fn quest_tables(fs: &FileSystem) -> openstar_lua::quest_log::QuestData {
    use openstar_lua::quest_log::{
        EpisodeQuestRow, LevelDifferentialRow, QuestData, QuestDifficultyRow, QuestGates, ReputationGate, QuestObjectiveRow,
        QuestRewardRow, QuestRow,
    };
    let mut data = QuestData::default();
    if let Some(t) = table(fs, QUEST2) {
        let cols = [
            "ID",
            "flags",
            "objective0",
            "objective01",
            "objective02",
            "objective03",
            "objective04",
            "objective05",
            "questCategoryId",
            "questRepeatPeriodEnum",
            "conLevel",
            "type",
            "preq_level",
            "quest2SubTypeId",
            "reward_cashOverride",
            "quest2DifficultyId",
            "reward_xpOverride",
            "questShareEnum",
        ];
        if let Some(
            [id, flags, o0, o1, o2, o3, o4, o5, category, repeat, con_level, kind, min_level, sub_type, cash, difficulty, xp, share],
        ) = columns(&t, QUEST2, cols)
        {
            let gates = [
                "preq_flags",
                "preq_quest0",
                "preq_quest01",
                "preq_quest02",
                "preq_race",
                "questPlayerFactionEnum",
                "preq_class",
                "prerequisiteId",
                "subMissionPathType",
            ];
            let gates = columns(&t, QUEST2, gates);
            let exclusions = ["questIdExclusionPreq0", "questIdExclusionPreq1", "questIdExclusionPreq2"];
            let exclusions = columns(&t, QUEST2, exclusions);
            let reputations: [Option<[usize; 3]>; 3] = ["0", "01", "02"].map(|n| {
                let names = ["factionIdPreq", "factionLevelPreq", "factionLevelCompPreq"].map(|c| format!("{c}{n}"));
                let [a, b, c] = names.each_ref().map(|c| t.column_index(c));
                Some([a?, b?, c?])
            });
            let rewards: [Option<[usize; 2]>; 2] = ["00", "01"].map(|n| {
                let names = ["faction2IdRewardReputation", "rewardReputationOverride"].map(|c| format!("{c}{n}"));
                let [a, b] = names.each_ref().map(|c| t.column_index(c));
                Some([a?, b?])
            });
            let item = t.column_index("preq_item");
            let periodic = columns(&t, QUEST2, ["periodicQuestGroupId", "periodicQuestWeight"]);
            let suggested = columns(&t, QUEST2, ["questContentFinderTypeEnum", "groupSize"]);
            let turn_in = columns(&t, QUEST2, ["maxTimeAllowedMS", "WorldLocation2IdReceiver", "questDirectionIdCompletion"]);
            let alt_directions: [Option<usize>; 3] =
                std::array::from_fn(|i| t.column_index(&format!("questDirectionIdAltReceiver{i:02}")));
            for r in 0..t.row_count {
                let row = QuestRow {
                    flags: t.u32(r, flags),
                    objectives: [o0, o1, o2, o3, o4, o5].map(|c| t.u32(r, c)),
                    category: t.u32(r, category),
                    repeat_period: t.u32(r, repeat),
                    con_level: t.u32(r, con_level),
                    kind: t.u32(r, kind),
                    min_level: t.u32(r, min_level),
                    sub_type: t.u32(r, sub_type),
                    cash_override: t.u32(r, cash),
                    difficulty: t.u32(r, difficulty),
                    xp_override: t.u32(r, xp),
                    reputation: rewards.map(|c| c.map_or((0, 0), |[faction, over]| (t.u32(r, faction), t.u32(r, over)))),
                    share: t.u32(r, share),
                    gates: gates.map_or_else(QuestGates::default, |c| {
                        let [flags, q0, q1, q2, race, faction, class, prerequisite, path] = c.map(|c| t.u32(r, c));
                        QuestGates {
                            flags,
                            quests: [q0, q1, q2],
                            race,
                            faction,
                            class,
                            prerequisite,
                            path,
                            item: item.map_or(0, |c| t.u32(r, c)),
                            reputations: reputations.map(|c| {
                                c.map_or_else(ReputationGate::default, |[faction, level, at_most]| ReputationGate {
                                    faction: t.u32(r, faction),
                                    level: t.u32(r, level),
                                    at_most: t.u32(r, at_most) != 0,
                                })
                            }),
                            exclusions: exclusions.map_or([0; 3], |c| c.map(|c| t.u32(r, c))),
                        }
                    }),
                    periodic_group: periodic.map_or(0, |[c, _]| t.u32(r, c)),
                    periodic_weight: periodic.map_or(0, |[_, c]| t.u32(r, c)),
                    content_finder_type: suggested.map_or(0, |[c, _]| t.u32(r, c)),
                    group_size: suggested.map_or(0, |[_, c]| t.u32(r, c)),
                    max_time: turn_in.map_or(0, |[c, _, _]| t.u32(r, c)),
                    receiver_location: turn_in.map_or(0, |[_, c, _]| t.u32(r, c)),
                    completion_direction: turn_in.map_or(0, |[_, _, c]| t.u32(r, c)),
                    alt_directions: alt_directions.map(|c| c.map_or(0, |c| t.u32(r, c))),
                    alt_receivers: std::array::from_fn(|i| {
                        let col = |name: &str| t.column_index(&format!("{name}{i:02}")).map_or(0, |c| t.u32(r, c));
                        (col("worldLocation2IdAltReceiver"), col("prerequisiteIdAltReceiver"))
                    }),
                    virtual_items: std::array::from_fn(|i| {
                        let col = |name: &str| t.column_index(&format!("{name}{i:02}")).map_or(0, |c| t.u32(r, c));
                        (col("virtualItemIdPushed"), col("virtualItemPushedCount"), col("virtualItemPushedObjectiveFlagsEnum"))
                    }),
                };
                data.quests.insert(t.u32(r, id), row);
            }
        }
    }
    // FUN_1405a7c90's last pass: each row's quest columns in order, up to the first 0.
    if let Some(t) = table(fs, ITEM_IMBUEMENT) {
        let cols: Vec<Option<usize>> = (0..15).map(|i| t.column_index(&format!("quest2Id{i:02}"))).collect();
        for r in 0..t.row_count {
            for c in &cols {
                let quest = c.map_or(0, |c| t.u32(r, c));
                if quest == 0 {
                    break;
                }
                data.imbuement_quests.insert(quest);
            }
        }
    }
    if let Some(t) = table(fs, QUEST2_REWARD) {
        let cols = ["ID", "quest2Id", "quest2RewardTypeId", "objectId", "objectAmount", "flags"];
        if let Some([id, quest, kind, object, amount, flags]) = columns(&t, QUEST2_REWARD, cols) {
            for r in 0..t.row_count {
                data.rewards.entry(t.u32(r, quest)).or_default().push(QuestRewardRow {
                    id: t.u32(r, id),
                    kind: t.u32(r, kind),
                    object: t.u32(r, object),
                    amount: t.u32(r, amount),
                    flags: t.u32(r, flags),
                });
            }
        }
    }
    if let Some(t) = table(fs, XP_PER_LEVEL) {
        if let Some([id, xp]) = columns(&t, XP_PER_LEVEL, ["ID", "baseQuestXpPerLevel"]) {
            data.quest_xp_per_level = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, xp))).collect();
        }
        if let Some([id, rep]) = columns(&t, XP_PER_LEVEL, ["ID", "baseRepRewardPerLevel"]) {
            data.quest_rep_per_level = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, rep))).collect();
        }
    }
    if let Some(t) = table(fs, LEVEL_DIFFERENTIAL) {
        let cols = ["ID", "levelDifferentialValue", "questXpMultiplier"];
        if let Some([id, value, xp]) = columns(&t, LEVEL_DIFFERENTIAL, cols) {
            data.level_differentials = (0..t.row_count)
                .map(|r| LevelDifferentialRow { id: t.u32(r, id), value: t.u32(r, value) as i32, quest_xp: t.f32(r, xp) })
                .collect();
        }
    }
    if let Some(t) = table(fs, QUEST2_DIFFICULTY) {
        let cols = ["ID", "xpMultiplier", "cashRewardMultiplier", "repRewardMultiplier"];
        if let Some([id, xp, cash, rep]) = columns(&t, QUEST2_DIFFICULTY, cols) {
            data.difficulties = (0..t.row_count)
                .map(|r| (t.u32(r, id), QuestDifficultyRow { xp: t.f32(r, xp), cash: t.f32(r, cash), rep: t.f32(r, rep) }))
                .collect();
        }
    }
    if let Some(t) = table(fs, QUEST_OBJECTIVE) {
        let indicators = ["00", "01", "02", "03"].map(|n| t.column_index(&format!("worldLocationsIdIndicator{n}")));
        let ways = columns(&t, QUEST_OBJECTIVE, ["maxTimeAllowedMS", "targetGroupIdRewardPane", "questDirectionId"]);
        if let Some([id, kind, flags, object, count]) = columns(&t, QUEST_OBJECTIVE, ["ID", "type", "flags", "data", "count"]) {
            for r in 0..t.row_count {
                let row = QuestObjectiveRow {
                    kind: t.u32(r, kind),
                    flags: t.u32(r, flags),
                    data: t.u32(r, object),
                    count: t.u32(r, count),
                    locations: indicators.map(|c| c.map_or(0, |c| t.u32(r, c))),
                    max_time: ways.map_or(0, |[c, _, _]| t.u32(r, c)),
                    marked_group: ways.map_or(0, |[_, c, _]| t.u32(r, c)),
                    direction: ways.map_or(0, |[_, _, c]| t.u32(r, c)),
                };
                data.objectives.insert(t.u32(r, id), row);
            }
        }
    }
    if let Some(t) = table(fs, TARGET_GROUP) {
        let cols = ["ID", "type", "data0", "data1", "data2", "data3", "data4", "data5", "data6"];
        if let Some([id, kind, data0, data1, data2, data3, data4, data5, data6]) = columns(&t, TARGET_GROUP, cols) {
            for r in 0..t.row_count {
                let list = [data0, data1, data2, data3, data4, data5, data6].map(|c| t.u32(r, c));
                data.target_groups.insert(t.u32(r, id), openstar_lua::quest_target::TargetGroupRow { kind: t.u32(r, kind), data: list });
            }
        }
    }
    data.periodic = periodic_tables(fs);
    if let Some(t) = table(fs, EPISODE) {
        if let Some([id, flags, exile, dominion, zone]) =
            columns(&t, EPISODE, ["ID", "flags", "questHubIdExile", "questHubIdDominion", "worldZoneId"])
        {
            data.episode_zones = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, zone))).collect();
            data.episodes = (0..t.row_count).map(|r| t.u32(r, id)).collect();
            data.episode_flags = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect();
            data.episode_hubs = (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, exile), t.u32(r, dominion)))).collect();
        }
    }
    if let Some(t) = table(fs, EPISODE_QUEST) {
        if let Some([episode, quest, order, flags]) =
            columns(&t, EPISODE_QUEST, ["episodeId", "questId", "orderIdx", "flags"])
        {
            data.episode_quests = (0..t.row_count)
                .map(|r| EpisodeQuestRow {
                    episode: t.u32(r, episode),
                    quest: t.u32(r, quest),
                    order: t.u32(r, order),
                    flags: t.u32(r, flags),
                })
                .collect();
        }
    }
    data
}

fn periodic_tables(fs: &FileSystem) -> openstar_lua::periodic::PeriodicData {
    use openstar_lua::periodic::{PeriodicData, PeriodicGroupRow, PeriodicSetRow};
    let mut data = PeriodicData::default();
    if let Some(t) = table(fs, PERIODIC_QUEST_GROUP) {
        let cols = [
            "ID",
            "periodicQuestSetId",
            "periodicQuestsOffered",
            "maxPeriodicQuestsAllowed",
            "weight",
            "contractTypeEnum",
            "contractQualityEnum",
        ];
        if let Some([id, set, offered, max, weight, kind, quality]) = columns(&t, PERIODIC_QUEST_GROUP, cols) {
            data.groups = (0..t.row_count)
                .map(|r| PeriodicGroupRow {
                    id: t.u32(r, id),
                    set: t.u32(r, set),
                    offered: t.u32(r, offered),
                    max_allowed: t.u32(r, max),
                    weight: t.u32(r, weight),
                    contract_type: t.u32(r, kind),
                    quality: t.u32(r, quality),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, PERIODIC_QUEST_SET) {
        let cols = ["ID", "periodicQuestSetCategoryId", "periodicGroupsOffered", "weight"];
        if let Some([id, category, offered, weight]) = columns(&t, PERIODIC_QUEST_SET, cols) {
            data.sets = (0..t.row_count)
                .map(|r| {
                    let set =
                        PeriodicSetRow { category: t.u32(r, category), offered: t.u32(r, offered), weight: t.u32(r, weight) };
                    (t.u32(r, id), set)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, PERIODIC_QUEST_SET_CATEGORY) {
        if let Some([id, offered]) = columns(&t, PERIODIC_QUEST_SET_CATEGORY, ["ID", "periodicSetsOffered"]) {
            data.categories = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, offered))).collect();
        }
    }
    data
}

/// `UnitProperty2.tbl`'s `flags`, `localizedTextId` as text and `tooltipDisplayOrder` by `ID`, for
/// `Unit:GetUnitProperty` (`openstar_lua::unit_property`).
fn unit_property_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> HashMap<u32, openstar_lua::unit_property::PropertyRow> {
    let Some(t) = table(fs, UNIT_PROPERTY) else { return HashMap::new() };
    let Some([id, enum_name, flags, name, order]) =
        columns(&t, UNIT_PROPERTY, ["ID", "enumName", "flags", "localizedTextId", "tooltipDisplayOrder"])
    else {
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::unit_property::PropertyRow {
                enum_name: t.str(r, enum_name),
                flags: t.u32(r, flags),
                name: text(t.u32(r, name)),
                tooltip_order: t.u32(r, order),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `Creature2DisplayInfo.tbl`: `(raceId, sex)` by `ID`.
fn display_people_rows(fs: &FileSystem) -> HashMap<u32, (u32, u32)> {
    let Some(t) = table(fs, DISPLAY_INFO) else { return HashMap::new() };
    let Some([id, race, sex]) = columns(&t, DISPLAY_INFO, ["ID", "raceId", "sex"]) else { return HashMap::new() };
    (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, race), t.u32(r, sex)))).collect()
}

/// `QuestCategory.tbl`: `localizedTextIdTitle` as text and `questCategoryTypeEnum` by `ID`
/// (`openstar_lua::quest_log`).
fn quest_category_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> BTreeMap<u32, openstar_lua::quest_log::QuestCategoryRow> {
    let Some(t) = table(fs, QUEST_CATEGORY) else { return BTreeMap::new() };
    let Some([id, title, kind]) = columns(&t, QUEST_CATEGORY, ["ID", "localizedTextIdTitle", "questCategoryTypeEnum"])
    else {
        return BTreeMap::new();
    };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::quest_log::QuestCategoryRow { title: text(t.u32(r, title)), kind: t.u32(r, kind) };
            (t.u32(r, id), row)
        })
        .collect()
}

/// The texts a table's `column` names, by `ID`, without the empty ones.
fn text_column(fs: &FileSystem, path: &str, column: &str, text: &dyn Fn(u32) -> String) -> HashMap<u32, String> {
    let Some(t) = table(fs, path) else { return HashMap::new() };
    let Some([id, column]) = columns(&t, path, ["ID", column]) else { return HashMap::new() };
    (0..t.row_count)
        .filter(|&r| t.u32(r, column) != 0)
        .map(|r| (t.u32(r, id), text(t.u32(r, column))))
        .filter(|(_, s)| !s.is_empty())
        .collect()
}

/// `Quest2.tbl`: `localizedTextIdTitle` and `localizedTextIdText` as text by `ID` (`openstar_lua::quest`).
fn quest_text_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, openstar_lua::quest_log::QuestText> {
    let Some(t) = table(fs, QUEST2) else { return HashMap::new() };
    let cols = [
        "ID",
        "localizedTextIdTitle",
        "localizedTextIdText",
        "localizedTextIdCompletedSummary",
        "localizedTextIdCompletionOverride",
        "localizedTextIdCompletedObjectiveShort",
    ];
    let Some([id, title, summary, completed_summary, override_, objective_short]) = columns(&t, QUEST2, cols) else {
        return HashMap::new();
    };
    let says = ["00", "01", "02", "03", "04"].map(|n| t.column_index(&format!("localizedTextIdMoreInfoSay{n}")));
    let infos = ["00", "01", "02", "03", "04"].map(|n| t.column_index(&format!("localizedTextIdMoreInfoText{n}")));
    let opt = |r: usize, c: Option<usize>| c.map(|c| text(t.u32(r, c))).unwrap_or_default();
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::quest_log::QuestText {
                title: text(t.u32(r, title)),
                summary: text(t.u32(r, summary)),
                completed_summary: text(t.u32(r, completed_summary)),
                completion_override: text(t.u32(r, override_)),
                completed_objective_short: text(t.u32(r, objective_short)),
                more_info: std::array::from_fn(|i| (opt(r, says[i]), opt(r, infos[i]))),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `Faction2.tbl`: `flags`, `localizedTextIdName` (as text), `orderIndex` and `archiveArticleId` by `ID`, for the
/// quests' reputation rewards and the reputations.
fn reward_faction_rows(
    fs: &FileSystem,
    text: &dyn Fn(u32) -> String,
) -> HashMap<u32, openstar_lua::quest_log::RewardFaction> {
    let Some(t) = table(fs, FACTION2) else { return HashMap::new() };
    let cols = ["ID", "flags", "localizedTextIdName", "orderIndex", "archiveArticleId"];
    let Some([id, flags, name, order, article]) = columns(&t, FACTION2, cols) else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::quest_log::RewardFaction {
                flags: t.u32(r, flags),
                name: text(t.u32(r, name)),
                name_id: t.u32(r, name),
                order: t.u32(r, order),
                archive_article: t.u32(r, article),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `Episode.tbl`: `localizedTextIdName`, `localizedTextIdBriefing` and `localizedTextIdEndSummary` as text by `ID`.
fn episode_text_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, openstar_lua::quest_log::EpisodeText> {
    let Some(t) = table(fs, EPISODE) else { return HashMap::new() };
    let cols = ["ID", "localizedTextIdName", "localizedTextIdBriefing", "localizedTextIdEndSummary"];
    let Some([id, name, briefing, end_summary]) = columns(&t, EPISODE, cols) else { return HashMap::new() };
    (0..t.row_count)
        .map(|r| {
            let row = openstar_lua::quest_log::EpisodeText {
                name: text(t.u32(r, name)),
                briefing: text(t.u32(r, briefing)),
                end_summary: text(t.u32(r, end_summary)),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// `CCStates.tbl` `localizedTextIdName` by `ID`, as text.
fn cc_state_names(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> CcStateNames {
    let Some(t) = table(fs, CC_STATES) else { return CcStateNames::new() };
    let (Some(id), Some(name)) = (t.column_index("ID"), t.column_index("localizedTextIdName")) else {
        log::warn!("{CC_STATES}: no ID / localizedTextIdName column");
        return CcStateNames::new();
    };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// `CCStates.tbl` `flags` by `ID`.
fn cc_flags(fs: &FileSystem) -> CcFlags {
    let Some(t) = table(fs, CC_STATES) else { return CcFlags::default() };
    CcFlags::from_tbl(&t).unwrap_or_else(|e| {
        log::warn!("{CC_STATES}: {e}");
        CcFlags::default()
    })
}

/// `Vital.tbl` `localizedTextIdDisplayText` by `ID`, as text (`Unit.GetVitalTable`, `FUN_140660680`).
fn vital_names(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> BTreeMap<u32, String> {
    let Some(t) = table(fs, VITAL) else { return BTreeMap::new() };
    let (Some(id), Some(name)) = (t.column_index("ID"), t.column_index("localizedTextIdDisplayText")) else {
        log::warn!("{VITAL}: no ID / localizedTextIdDisplayText column");
        return BTreeMap::new();
    };
    (0..t.row_count).map(|r| (t.u32(r, id), text(t.u32(r, name)))).collect()
}

/// `Spell4CastResult.tbl` by `ID`: `combatMessageTypeEnum` and `localizedTextIdDisplayText` as text.
fn cast_result_rows(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> HashMap<u32, CastResultRow> {
    let Some(t) = table(fs, SPELL4_CAST_RESULT) else { return HashMap::new() };
    let col = |name: &str| t.column_index(name);
    let (Some(id), Some(kind), Some(display)) = (col("ID"), col("combatMessageTypeEnum"), col("localizedTextIdDisplayText"))
    else {
        log::warn!("{SPELL4_CAST_RESULT}: no ID / combatMessageTypeEnum / localizedTextIdDisplayText column");
        return HashMap::new();
    };
    (0..t.row_count)
        .map(|r| (t.u32(r, id), CastResultRow { message_type: t.u32(r, kind), text: text(t.u32(r, display)) }))
        .collect()
}

/// A currency table's rows by `ID`: `localizedTextId`, `iconName` and, where the table has it, `capAmount`.
fn currency_rows(t: &Tbl, path: &str) -> HashMap<u32, CurrencyRow> {
    let col = |name: &str| t.column_index(name);
    let (Some(id), Some(text), Some(icon)) = (col("ID"), col("localizedTextId"), col("iconName")) else {
        log::warn!("{path}: no ID / localizedTextId / iconName column");
        return Default::default();
    };
    let cap = col("capAmount");
    (0..t.row_count)
        .map(|r| {
            let cap = cap.map_or(0, |c| match t.columns[c].ty {
                ColType::U64 => t.u64(r, c),
                _ => u64::from(t.u32(r, c)),
            });
            (t.u32(r, id), CurrencyRow { text_id: t.u32(r, text), icon: t.str(r, icon), cap })
        })
        .collect()
}

/// What the `Money` class reads of the game data: `CurrencyType.tbl`, `AccountCurrencyType.tbl` and the strings
/// they and the denominations name (`en-US.bin`). Empty without data.
pub fn currencies(fs: Option<&FileSystem>) -> CurrencyData {
    let Some(fs) = fs else { return CurrencyData::default() };
    let mut data = CurrencyData::default();
    if let Some(t) = table(fs, CURRENCY_TYPE) {
        data.currencies = currency_rows(&t, CURRENCY_TYPE);
    }
    if let Some(t) = table(fs, ACCOUNT_CURRENCY_TYPE) {
        data.account_currencies = currency_rows(&t, ACCOUNT_CURRENCY_TYPE);
    }
    match language(fs) {
        Ok(lang) => {
            for id in data.text_ids() {
                if let Some(s) = lang.get(id) {
                    data.texts.insert(id, s);
                }
            }
        }
        Err(e) => log::warn!("{LANGUAGE}: {e}"),
    }
    data
}

/// The content finder's tables (`openstar_lua::content_finder`): `MatchingGameMap.tbl` and `MatchingGameType.tbl`
/// with their names and descriptions as text, the `World.tbl` rows the maps name, `VeteranTier.tbl`,
/// `MatchingRandomReward.tbl`, and the random entries' fixed texts.
fn content_finder_tables(fs: &FileSystem, text: &dyn Fn(u32) -> String) -> openstar_lua::content_finder::ContentFinderData {
    use openstar_lua::content_finder::*;
    let mut data = ContentFinderData::default();
    if let Some(t) = table(fs, MATCHING_GAME_MAP) {
        if let Some([id, flags, name, desc, gt, world, ilvl, category, prereq]) = columns(
            &t,
            MATCHING_GAME_MAP,
            [
                "ID",
                "matchingGameMapEnumFlags",
                "localizedTextIdName",
                "localizedTextIdDescription",
                "matchingGameTypeId",
                "worldId",
                "recommendedItemLevel",
                "achievementCategoryId",
                "prerequisiteId",
            ],
        ) {
            data.maps = (0..t.row_count)
                .map(|r| MatchingGameMapRow {
                    id: t.u32(r, id),
                    flags: t.u32(r, flags),
                    name: text(t.u32(r, name)),
                    description: text(t.u32(r, desc)),
                    game_type_id: t.u32(r, gt),
                    world_id: t.u32(r, world),
                    recommended_item_level: t.u32(r, ilvl),
                    achievement_category: t.u32(r, category),
                    prerequisite_id: t.u32(r, prereq),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, MATCHING_GAME_TYPE) {
        if let Some([id, name, desc, kind, flags, team, min, max, preparation, time, rules, data_1]) = columns(
            &t,
            MATCHING_GAME_TYPE,
            [
                "ID",
                "localizedTextIdName",
                "localizedTextIdDescription",
                "matchTypeEnum",
                "matchingGameTypeEnumFlags",
                "teamSize",
                "minLevel",
                "maxLevel",
                "preparationTimeMS",
                "matchTimeMS",
                "matchingRulesEnum",
                "matchingRulesData01",
            ],
        ) {
            data.types = (0..t.row_count)
                .map(|r| {
                    let row = MatchingGameTypeRow {
                        id: t.u32(r, id),
                        name: text(t.u32(r, name)),
                        description: text(t.u32(r, desc)),
                        match_type: t.u32(r, kind),
                        flags: t.u32(r, flags),
                        team_size: t.u32(r, team),
                        min_level: t.u32(r, min),
                        max_level: t.u32(r, max),
                        preparation_ms: t.u32(r, preparation),
                        match_ms: t.u32(r, time),
                        rules: t.u32(r, rules),
                        rules_data_1: t.u32(r, data_1),
                    };
                    (row.id, row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, MATCHING_RANDOM_REWARD) {
        if let Some([kind, item, count, currency, amount, xp, item_s, count_s, currency_s, amount_s, xp_s, difficulty]) =
            columns(
                &t,
                MATCHING_RANDOM_REWARD,
                [
                    "matchTypeEnum",
                    "item2Id",
                    "itemCount",
                    "currencyTypeId",
                    "currencyValue",
                    "xpEarned",
                    "item2IdLevelScale",
                    "itemCountLevelScale",
                    "currencyTypeIdLevelScale",
                    "currencyValueLevelScale",
                    "xpEarnedLevelScale",
                    "worldDifficultyEnum",
                ],
            )
        {
            data.random_rewards = (0..t.row_count)
                .map(|r| MatchingRandomRewardRow {
                    match_type: t.u32(r, kind),
                    item: t.u32(r, item),
                    count: t.u32(r, count),
                    currency: t.u32(r, currency),
                    amount: t.u32(r, amount),
                    xp: t.u32(r, xp),
                    item_scaled: t.u32(r, item_s),
                    count_scaled: t.u32(r, count_s),
                    currency_scaled: t.u32(r, currency_s),
                    amount_scaled: t.u32(r, amount_s),
                    xp_scaled: t.u32(r, xp_s),
                    difficulty: t.u32(r, difficulty),
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, WORLD) {
        if let Some([id, scaling, rrc, offset, max, flags, name, menace]) = columns(
            &t,
            WORLD,
            [
                "ID",
                "veteranTierScalingType",
                "rewardRotationContentId",
                "primeLevelOffset",
                "primeLevelMax",
                "flags",
                "localizedTextIdName",
                "heroismMenaceLevel",
            ],
        ) {
            // Every world: `GameLib.GetPrimeLevelAchieved` caps by any world's row, not only the matching maps'.
            data.worlds = (0..t.row_count)
                .map(|r| {
                    let row = MatchWorldRow {
                        veteran_tier_scaling_type: t.u32(r, scaling),
                        reward_rotation_content_id: t.u32(r, rrc),
                        prime_level_offset: t.u32(r, offset),
                        prime_level_max: t.u32(r, max),
                        flags: t.u32(r, flags),
                        name_text: t.u32(r, name),
                        heroism_menace_level: t.u32(r, menace),
                    };
                    // `GameLib.GetPrimeLevelsAchieved` names the flag-0x40 worlds.
                    if row.flags & 0x40 != 0 {
                        data.texts.insert(row.name_text, text(row.name_text));
                    }
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, VETERAN_TIER) {
        if let Some([prime, scaling, menace]) =
            columns(&t, VETERAN_TIER, ["primeLevel", "veteranTierScalingType", "unitPropertyOverrideMenace"])
        {
            data.veteran_tiers = (0..t.row_count)
                .map(|r| VeteranTierRow {
                    prime_level: t.u32(r, prime),
                    scaling_type: t.u32(r, scaling),
                    menace: t.u32(r, menace),
                })
                .collect();
        }
    }
    for &(_, desc, name) in RANDOM_ENTRY_TEXTS.iter().chain(RANDOM_VETERAN_TEXTS) {
        data.texts.insert(desc, text(desc));
        data.texts.insert(name, text(name));
    }
    log::info!(
        "content finder: {} matching maps, {} game types, {} worlds, {} veteran tiers",
        data.maps.len(),
        data.types.len(),
        data.worlds.len(),
        data.veteran_tiers.len()
    );
    data
}

/// The columns of `t` by name, or `None` (with a warning) if one is missing.
pub(crate) fn columns<const N: usize>(t: &Tbl, path: &str, names: [&str; N]) -> Option<[usize; N]> {
    let mut out = [0; N];
    for (o, name) in out.iter_mut().zip(names) {
        match t.column_index(name) {
            Some(c) => *o = c,
            None => {
                log::warn!("{path}: no {name} column");
                return None;
            }
        }
    }
    Some(out)
}

/// An `Item2Type`, `Item2Category` or `Item2Family` table's rows by `ID`.
fn kind_rows(fs: &FileSystem, path: &str) -> HashMap<u32, ItemKindRow> {
    let Some(t) = table(fs, path) else { return HashMap::new() };
    let Some([id, text, flags]) = columns(&t, path, ["ID", "localizedTextId", "flags"]) else {
        return HashMap::new();
    };
    let slot = t.column_index("itemSlotId");
    let proficiency = t.column_index("itemProficiencyId");
    let multiplier = t.column_index("vendorMultiplier");
    // Item2Type's `Item2CategoryId`, Item2Category's `item2FamilyId`.
    let parent = t.column_index("Item2CategoryId").or_else(|| t.column_index("item2FamilyId"));
    let armor = t.column_index("armorModifier");
    (0..t.row_count)
        .map(|r| {
            let row = ItemKindRow {
                text_id: t.u32(r, text),
                flags: t.u32(r, flags),
                item_slot: slot.map_or(0, |c| t.u32(r, c)),
                proficiency: proficiency.map_or(0, |c| t.u32(r, c)),
                vendor_multiplier: multiplier.map_or(1.0, |c| t.f32(r, c)),
                parent: parent.map_or(0, |c| t.u32(r, c)),
                armor_modifier: armor.map_or(0.0, |c| t.f32(r, c)),
            };
            (t.u32(r, id), row)
        })
        .collect()
}

/// An `ItemDisplaySourceEntry.tbl` row: the display and icon of the items of its source and type in a level range.
struct DisplaySource {
    min_level: u32,
    max_level: u32,
    display: u32,
    icon: String,
}

/// `ItemDisplaySourceEntry.tbl` by `(itemSourceId, item2TypeId)`, in table order.
fn item_display_sources(fs: &FileSystem) -> HashMap<(u32, u32), Vec<DisplaySource>> {
    let mut out: HashMap<(u32, u32), Vec<DisplaySource>> = HashMap::new();
    let Some(t) = table(fs, ITEM_DISPLAY_SOURCE) else { return out };
    let names = ["itemSourceId", "item2TypeId", "itemMinLevel", "itemMaxLevel", "itemDisplayId", "icon"];
    let Some([source, kind, min, max, display, icon]) = columns(&t, ITEM_DISPLAY_SOURCE, names) else { return out };
    for r in 0..t.row_count {
        let entry = DisplaySource {
            min_level: t.u32(r, min),
            max_level: t.u32(r, max),
            display: t.u32(r, display),
            icon: t.str(r, icon),
        };
        out.entry((t.u32(r, source), t.u32(r, kind))).or_default().push(entry);
    }
    out
}

/// `Item2.tbl`'s rows.
fn item2_rows(fs: &FileSystem) -> Vec<Item2Row> {
    let Some(t) = table(fs, ITEM2) else { return Vec::new() };
    let names = [
        "ID",
        "itemQualityId",
        "item2FamilyId",
        "item2CategoryId",
        "item2TypeId",
        "powerLevel",
        "requiredLevel",
        "equippedSlotFlags",
        "maxStackCount",
        "maxCharges",
        "flags",
        "bindFlags",
        "localizedTextIdName",
        "buttonIcon",
        "quest2IdActivation",
        "classRequired",
        "raceRequired",
        "faction2IdRequired",
        "prerequisiteId",
        "requiredItemLevel",
        "itemDisplayId",
        "itemRuneInstanceId",
        "itemSpecialId00",
        "expirationTimeMinutes",
        "currencyTypeId0SellToVendor",
        "currencyTypeId1SellToVendor",
        "currencyAmount0SellToVendor",
        "currencyAmount1SellToVendor",
        "tradeskillAdditiveId",
        "tradeskillCatalystId",
        "housingDecorInfoId",
        "itemStatId",
        "itemBudgetId",
        "supportPowerPercentage",
        "localizedTextIdTooltip",
        "currencyTypeId0",
        "currencyTypeId1",
        "currencyAmount0",
        "currencyAmount1",
        "itemSourceId",
        "itemColorSetId",
        "buyFromVendorStackCount",
        "housingWarplotBossTokenId",
    ];
    let Some(c) = columns(&t, ITEM2, names) else { return Vec::new() };
    let sources = item_display_sources(fs);
    // `FUN_140444130`: the first `ItemDisplaySourceEntry` row of the item's `itemSourceId` (not 0) and type whose
    // level range holds its `powerLevel`; none with `flags` 0x4000. It gives the display of a row without an
    // `itemDisplayId` (`FUN_1404445d0`) and the icon of one without a `buttonIcon` (`FUN_140444f60`).
    let source_entry = |r| {
        let source = t.u32(r, c[39]);
        if source == 0 || t.u32(r, c[10]) & 0x4000 != 0 {
            return None;
        }
        let level = t.u32(r, c[5]);
        let entries = sources.get(&(source, t.u32(r, c[4])))?;
        entries.iter().find(|e| (e.min_level..=e.max_level).contains(&level))
    };
    (0..t.row_count)
        .map(|r| Item2Row {
            id: t.u32(r, c[0]),
            quality: t.u32(r, c[1]),
            family: t.u32(r, c[2]),
            category: t.u32(r, c[3]),
            item_type: t.u32(r, c[4]),
            power_level: t.u32(r, c[5]),
            required_level: t.u32(r, c[6]),
            equipped_slot_flags: t.u32(r, c[7]),
            max_stack: t.u32(r, c[8]),
            max_charges: t.u32(r, c[9]),
            flags: t.u32(r, c[10]),
            bind_flags: t.u32(r, c[11]),
            name_text: t.u32(r, c[12]),
            icon: Some(t.str(r, c[13]))
                .filter(|icon| !icon.is_empty())
                .unwrap_or_else(|| source_entry(r).map_or_else(String::new, |e| e.icon.clone())),
            quest_activation: t.u32(r, c[14]),
            class_required: t.u32(r, c[15]),
            race_required: t.u32(r, c[16]),
            faction_required: t.u32(r, c[17]),
            prerequisite: t.u32(r, c[18]),
            required_item_level: t.u32(r, c[19]),
            item_display: match t.u32(r, c[20]) {
                0 => source_entry(r).map_or(0, |e| e.display),
                display => display,
            },
            color_set: t.u32(r, c[40]),
            rune_instance: t.u32(r, c[21]),
            special: t.u32(r, c[22]),
            expiration_minutes: t.u32(r, c[23]),
            sell_currency: [t.u32(r, c[24]), t.u32(r, c[25])],
            sell_amount: [t.u32(r, c[26]), t.u32(r, c[27])],
            tradeskill_additive: t.u32(r, c[28]),
            tradeskill_catalyst: t.u32(r, c[29]),
            housing_decor: t.u32(r, c[30]),
            warplot_boss_token: t.u32(r, c[42]),
            stat: t.u32(r, c[31]),
            budget: t.u32(r, c[32]),
            support_power: t.f32(r, c[33]),
            tooltip_text: t.u32(r, c[34]),
            buy_currency: [t.u32(r, c[35]), t.u32(r, c[36])],
            buy_amount: [t.u32(r, c[37]), t.u32(r, c[38])],
            buy_stack: t.u32(r, c[41]),
        })
        .collect()
}

/// What the `Item` class reads of the game data: `Item2.tbl` with its type, category, family, slot and
/// proficiency tables, `UnitProperty2.tbl`'s names, the durability bonus from `GameFormula.tbl` and the strings
/// they name (`en-US.bin`). Empty without data.
pub fn items(fs: Option<&FileSystem>) -> ItemData {
    let Some(fs) = fs else { return ItemData::default() };
    let slot_table = table(fs, ITEM_SLOT);
    let slots = slot_table
        .as_ref()
        .and_then(|t| {
            let [id, flags] = columns(t, ITEM_SLOT, ["ID", "equippedSlotFlags"])?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, flags))).collect())
        })
        .unwrap_or_default();
    // The weights FUN_1403a7c50 averages the equipped item levels with.
    let slot_weights = slot_table
        .as_ref()
        .and_then(|t| {
            let [id, armor, level, min] =
                columns(t, ITEM_SLOT, ["ID", "armorModifier", "itemLevelModifier", "minLevel"])?;
            let weight = |r| openstar_lua::openstar_rules::creature::ItemSlotWeight {
                armor: t.f32(r, armor),
                item_level: t.f32(r, level),
                min_level: t.u32(r, min),
            };
            Some((0..t.row_count).map(|r| (t.u32(r, id), weight(r))).collect())
        })
        .unwrap_or_default();
    let mut data = ItemData::from_rows(
        &item2_rows(fs),
        kind_rows(fs, ITEM2_TYPE),
        kind_rows(fs, ITEM2_CATEGORY),
        kind_rows(fs, ITEM2_FAMILY),
        slots,
    );
    if let Some(t) = table(fs, UNIT_PROPERTY) {
        if let Some([id, text]) = columns(&t, UNIT_PROPERTY, ["ID", "localizedTextId"]) {
            data.properties = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, text))).collect();
        }
        let cols = ["ID", "valuePerPoint", "flags", "equippedSlotFlags"];
        if let Some([id, value, flags, slots]) = columns(&t, UNIT_PROPERTY, cols) {
            let row = |r| openstar_lua::openstar_rules::item::StatProperty {
                value_per_point: t.f32(r, value),
                flags: t.u32(r, flags),
                slot_flags: t.u32(r, slots),
            };
            data.stat_properties = (0..t.row_count).map(|r| (t.u32(r, id), row(r))).collect();
        }
    }
    data.slot_weights = slot_weights;
    if let Some(t) = table(fs, ITEM_PROFICIENCY) {
        if let Some([id, mask, text]) = columns(&t, ITEM_PROFICIENCY, ["ID", "bitMask", "localizedTextIdString"]) {
            data.proficiencies = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, mask))).collect();
            data.proficiency_texts = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, text))).collect();
        }
    }
    data.stats = item_stats(fs);
    data.budgets = item_budgets(fs);
    if let Some(t) = table(fs, FACTION2) {
        if let Some([id, text]) = columns(&t, FACTION2, ["ID", "localizedTextIdName"]) {
            data.faction_texts = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, text))).collect();
        }
    }
    if let Some(t) = table(fs, SALVAGE) {
        if let Some([kind, level]) = columns(&t, SALVAGE, ["item2TypeId", "level"]) {
            for r in 0..t.row_count {
                data.salvage.entry(t.u32(r, kind)).or_default().push(t.u32(r, level));
            }
        }
    }
    if let Some(t) = table(fs, SALVAGE_EXCEPTION) {
        if let Some([item, flags]) = columns(&t, SALVAGE_EXCEPTION, ["item2Id", "flags"]) {
            data.salvage_exceptions = (0..t.row_count).map(|r| (t.u32(r, item), t.u32(r, flags))).collect();
        }
    }
    if let Some(t) = table(fs, VIRTUAL_ITEM) {
        let cols = ["ID", "buttonIcon", "item2TypeId", "localizedTextIdName", "localizedTextIdFlavor"];
        if let Some([id, icon, kind, name, flavor]) = columns(&t, VIRTUAL_ITEM, cols) {
            data.virtual_items = (0..t.row_count)
                .map(|r| {
                    let row = openstar_lua::item::VirtualItemRow {
                        icon: t.str(r, icon),
                        item_type: t.u32(r, kind),
                        name_text: t.u32(r, name),
                        flavor_text: t.u32(r, flavor),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    // The rune slot counts and runecrafting costs (`FUN_14040efb0`, `FUN_140513cc0`, `openstar_lua::runecrafting`).
    if let Some(t) = table(fs, ITEM_QUALITY) {
        let cols = ["ID", "runeCostMultiplier", "defaultRunes", "maxRunes"];
        if let Some([id, cost, default, max]) = columns(&t, ITEM_QUALITY, cols) {
            data.qualities = (0..t.row_count)
                .map(|r| {
                    let row = openstar_lua::item::QualityRow {
                        rune_cost_multiplier: t.f32(r, cost),
                        default_runes: t.u32(r, default),
                        max_runes: t.u32(r, max),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ITEM_RUNE_INSTANCE) {
        let types = numbered_columns::<8>(&t, ITEM_RUNE_INSTANCE, "definedSocketType");
        if let Some([id, count, max]) = columns(&t, ITEM_RUNE_INSTANCE, ["ID", "definedSocketCount", "socketCountMax"]) {
            data.rune_instances = (0..t.row_count)
                .map(|r| {
                    let row = openstar_lua::item::RuneInstanceRow {
                        defined_socket_count: t.u32(r, count),
                        socket_count_max: t.u32(r, max),
                        defined_socket_types: types.map_or([0; 8], |cols| cols.map(|c| t.u32(r, c))),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    if let Some(t) = table(fs, ITEM_SPECIAL) {
        let cols = ["ID", "spell4IdOnEquip", "spell4IdOnActivate", "prerequisiteIdGeneric00"];
        if let Some([id, equip, activate, prerequisite]) = columns(&t, ITEM_SPECIAL, cols) {
            data.specials = (0..t.row_count)
                .map(|r| {
                    let row = openstar_lua::item::ItemSpecialRow {
                        spell_on_activate: t.u32(r, activate),
                        spell_on_equip: t.u32(r, equip),
                        prerequisite: t.u32(r, prerequisite),
                    };
                    (t.u32(r, id), row)
                })
                .collect();
        }
    }
    data.durability_bonus = table(fs, GAME_FORMULA)
        .and_then(|t| Formulas::from_tbl(&t).ok())
        .map_or(0, |f| f.int(openstar_lua::item::DURABILITY_FORMULA, 1, 0) as i32);
    match language(fs) {
        Ok(lang) => {
            for id in data.text_ids() {
                if let Some(s) = lang.get(id) {
                    data.texts.insert(id, s);
                }
            }
        }
        Err(e) => log::warn!("{LANGUAGE}: {e}"),
    }
    log::info!("item data: {} items, {} strings", data.items.len(), data.texts.len());
    data
}

pub(crate) fn language(fs: &FileSystem) -> Result<openstar_vfs::ltex::LanguageFile, String> {
    let bytes = fs.read(LANGUAGE).map_err(|e| e.to_string())?;
    openstar_vfs::ltex::LanguageFile::parse(&bytes).map_err(|e| e.to_string())
}

/// The rows some Lua libraries name constants after (`openstar_lua::catalog::ROW_CONSTANTS`), kept as each
/// registration function keeps them. Empty without data.
pub fn lib_rows(fs: Option<&FileSystem>) -> openstar_lua::catalog::LibRows {
    let mut rows = openstar_lua::catalog::LibRows::default();
    let Some(fs) = fs else { return rows };
    // (table, name column, the column a row needs non-zero to be kept, whether an empty name is kept).
    let specs: [(&'static str, &str, Option<&str>, bool); 4] = [
        // FUN_14072fae0: every row.
        ("ChatChannel", "enumName", None, true),
        // FUN_14075b350: rows with a `luaName`.
        ("GuildPerk", "luaName", None, false),
        // FUN_1404f25a0: every row.
        ("StoreLink", "enumName", None, true),
        // FUN_140121730: rows with a name and a `soundEventId`.
        ("SoundUIContext", "luaVariableName", Some("soundEventId"), false),
    ];
    for (name, name_col, need, keep_empty) in specs {
        let path = format!("ClientData://DB/{name}.tbl");
        let Some(t) = table(fs, &path) else { continue };
        let Some([id, text]) = columns(&t, &path, ["ID", name_col]) else { continue };
        let need = need.and_then(|c| columns(&t, &path, [c])).map(|[c]| c);
        let kept = (0..t.row_count)
            .filter(|&r| need.is_none_or(|c| t.u32(r, c) != 0))
            .map(|r| (t.u32(r, id), t.str(r, text)))
            .filter(|(_, s)| keep_empty || !s.is_empty())
            .collect();
        rows.tables.insert(name, kept);
    }
    rows
}
