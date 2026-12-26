// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::testutil::{roundtrip, roundtrip_value, Arb};
use super::ext_messages::*;
use super::ext_structs::*;

#[test]
fn roundtrip_struct_pve_rating_entry() {
    roundtrip_value(PveRatingEntry::arb, None, |_: &PveRatingEntry| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_rating_entry() {
    roundtrip_value(PvpRatingEntry::arb, None, |_: &PvpRatingEntry| 0, 0);
}

#[test]
fn roundtrip_struct_commodity_order_record() {
    roundtrip_value(CommodityOrderRecord::arb, None, |_: &CommodityOrderRecord| 0, 0);
}

#[test]
fn roundtrip_struct_guild_identity() {
    roundtrip_value(GuildIdentity::arb, None, |_: &GuildIdentity| 0, 0);
}

#[test]
fn roundtrip_struct_visual_effect_instance() {
    roundtrip_value(VisualEffectInstance::arb, None, |_: &VisualEffectInstance| 0, 0);
}

#[test]
fn roundtrip_struct_account_friend_character() {
    roundtrip_value(AccountFriendCharacter::arb, None, |_: &AccountFriendCharacter| 0, 0);
}

#[test]
fn roundtrip_struct_account_friend_invite() {
    roundtrip_value(AccountFriendInvite::arb, None, |_: &AccountFriendInvite| 0, 0);
}

#[test]
fn roundtrip_struct_account_friend_entry() {
    roundtrip_value(AccountFriendEntry::arb, None, |_: &AccountFriendEntry| 0, 0);
}

#[test]
fn roundtrip_struct_account_friend_location_entry() {
    roundtrip_value(AccountFriendLocationEntry::arb, None, |_: &AccountFriendLocationEntry| 0, 0);
}

#[test]
fn roundtrip_struct_guild_standard_part_group() {
    roundtrip_value(GuildStandardPartGroup::arb, None, |_: &GuildStandardPartGroup| 0, 0);
}

#[test]
fn roundtrip_struct_guild_standard() {
    roundtrip_value(GuildStandard::arb, None, |_: &GuildStandard| 0, 0);
}

#[test]
fn roundtrip_struct_guild_charter_data() {
    roundtrip_value(GuildCharterData::arb, None, |_: &GuildCharterData| 0, 0);
}

#[test]
fn roundtrip_struct_guild_event_log_entry() {
    roundtrip_value(GuildEventLogEntry::arb, None, |_: &GuildEventLogEntry| 0, 0);
}

#[test]
fn roundtrip_struct_guild_rank_data() {
    roundtrip_value(GuildRankData::arb, None, |_: &GuildRankData| 0, 0);
}

#[test]
fn roundtrip_struct_guild_perk_record() {
    roundtrip_value(GuildPerkRecord::arb, None, |_: &GuildPerkRecord| 0, 0);
}

#[test]
fn roundtrip_struct_guild_pvp_stats() {
    roundtrip_value(GuildPvpStats::arb, None, |_: &GuildPvpStats| 0, 0);
}

#[test]
fn roundtrip_struct_guild_info() {
    roundtrip_value(GuildInfo::arb, None, |_: &GuildInfo| 0, 0);
}

#[test]
fn roundtrip_struct_guild_member_entry() {
    roundtrip_value(GuildMemberEntry::arb, None, |_: &GuildMemberEntry| 0, 0);
}

#[test]
fn roundtrip_struct_guild_bank_withdraw_limits() {
    roundtrip_value(GuildBankWithdrawLimits::arb, None, |_: &GuildBankWithdrawLimits| 0, 0);
}

#[test]
fn roundtrip_struct_guild_id_entry() {
    roundtrip_value(GuildIdEntry::arb, None, |_: &GuildIdEntry| 0, 0);
}

#[test]
fn roundtrip_struct_item_auction_record() {
    roundtrip_value(ItemAuctionRecord::arb, None, |_: &ItemAuctionRecord| 0, 0);
}

#[test]
fn roundtrip_struct_key_binding_entry() {
    roundtrip_value(KeyBindingEntry::arb, None, |_: &KeyBindingEntry| 0, 0);
}

#[test]
fn roundtrip_struct_leaderboard_team_member() {
    roundtrip_value(LeaderboardTeamMember::arb, None, |_: &LeaderboardTeamMember| 0, 0);
}

#[test]
fn roundtrip_struct_pve_leaderboard_entry() {
    roundtrip_value(PveLeaderboardEntry::arb, None, |_: &PveLeaderboardEntry| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_leaderboard_entry() {
    roundtrip_value(PvpLeaderboardEntry::arb, None, |_: &PvpLeaderboardEntry| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_kill_player() {
    roundtrip_value(PvpKillPlayer::arb, None, |_: &PvpKillPlayer| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_kill_creature() {
    roundtrip_value(PvpKillCreature::arb, None, |_: &PvpKillCreature| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_kill_environment() {
    roundtrip_value(PvpKillEnvironment::arb, None, |_: &PvpKillEnvironment| 0, 0);
}

#[test]
fn roundtrip_struct_pvp_kill_participant() {
    roundtrip_value(PvpKillParticipant::arb, None, |_: &PvpKillParticipant| 0, 0);
}

#[test]
fn roundtrip_struct_match_queue_debug_entry() {
    roundtrip_value(MatchQueueDebugEntry::arb, None, |_: &MatchQueueDebugEntry| 0, 0);
}

#[test]
fn roundtrip_struct_raid_lockout_entry() {
    roundtrip_value(RaidLockoutEntry::arb, None, |_: &RaidLockoutEntry| 0, 0);
}

#[test]
fn roundtrip_struct_generic_map_node_entry() {
    roundtrip_value(GenericMapNodeEntry::arb, None, |_: &GenericMapNodeEntry| 0, 0);
}

#[test]
fn roundtrip_struct_reward_rotation_grant() {
    roundtrip_value(RewardRotationGrant::arb, None, |_: &RewardRotationGrant| 0, 0);
}

#[test]
fn roundtrip_struct_reward_rotation_entry() {
    roundtrip_value(RewardRotationEntry::arb, None, |_: &RewardRotationEntry| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_property_value() {
    roundtrip_value(AuctionFilterPropertyValue::arb, None, |_: &AuctionFilterPropertyValue| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_u32_range() {
    roundtrip_value(AuctionFilterU32Range::arb, None, |_: &AuctionFilterU32Range| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_quality_range() {
    roundtrip_value(AuctionFilterQualityRange::arb, None, |_: &AuctionFilterQualityRange| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_rune_slot() {
    roundtrip_value(AuctionFilterRuneSlot::arb, None, |_: &AuctionFilterRuneSlot| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_buyout_max() {
    roundtrip_value(AuctionFilterBuyoutMax::arb, None, |_: &AuctionFilterBuyoutMax| 0, 0);
}

#[test]
fn roundtrip_struct_auction_filter_equippable_by() {
    roundtrip_value(AuctionFilterEquippableBy::arb, None, |_: &AuctionFilterEquippableBy| 0, 0);
}

#[test]
fn roundtrip_struct_auction_search_filter() {
    roundtrip_value(AuctionSearchFilter::arb, None, |_: &AuctionSearchFilter| 0, 0);
}

#[test]
fn roundtrip_struct_quaternion() {
    roundtrip_value(Quaternion::arb, None, |_: &Quaternion| 0, 0);
}

#[test]
fn roundtrip_struct_spline_node_info() {
    roundtrip_value(SplineNodeInfo::arb, None, |_: &SplineNodeInfo| 0, 0);
}

#[test]
fn roundtrip_struct_public_event_unit_ref() {
    roundtrip_value(PublicEventUnitRef::arb, None, |_: &PublicEventUnitRef| 0, 0);
}

#[test]
fn roundtrip_struct_stat_experience_entry() {
    roundtrip_value(StatExperienceEntry::arb, None, |_: &StatExperienceEntry| 0, 0);
}

#[test]
fn roundtrip_struct_war_party_boss_token_entry() {
    roundtrip_value(WarPartyBossTokenEntry::arb, None, |_: &WarPartyBossTokenEntry| 0, 0);
}

#[test]
fn roundtrip_struct_war_party_team_match_result() {
    roundtrip_value(WarPartyTeamMatchResult::arb, None, |_: &WarPartyTeamMatchResult| 0, 0);
}

#[test]
fn roundtrip_struct_warplot_plug_state_entry() {
    roundtrip_value(WarplotPlugStateEntry::arb, None, |_: &WarplotPlugStateEntry| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_level_range() {
    roundtrip_value(WhoFilterLevelRange::arb, None, |_: &WhoFilterLevelRange| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_id14() {
    roundtrip_value(WhoFilterId14::arb, None, |_: &WhoFilterId14| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_path() {
    roundtrip_value(WhoFilterPath::arb, None, |_: &WhoFilterPath| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_zone() {
    roundtrip_value(WhoFilterZone::arb, None, |_: &WhoFilterZone| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_string() {
    roundtrip_value(WhoFilterString::arb, None, |_: &WhoFilterString| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter_free_text() {
    roundtrip_value(WhoFilterFreeText::arb, None, |_: &WhoFilterFreeText| 0, 0);
}

#[test]
fn roundtrip_struct_who_filter() {
    roundtrip_value(WhoFilter::arb, None, |_: &WhoFilter| 0, 0);
}

#[test]
fn roundtrip_struct_who_response_entry() {
    roundtrip_value(WhoResponseEntry::arb, None, |_: &WhoResponseEntry| 0, 0);
}

#[test]
fn roundtrip_struct_account_entitlement() {
    roundtrip_value(AccountEntitlement::arb, None, |_: &AccountEntitlement| 0, 0);
}

#[test]
fn roundtrip_struct_account_item_cooldown() {
    roundtrip_value(AccountItemCooldown::arb, None, |_: &AccountItemCooldown| 0, 0);
}

#[test]
fn roundtrip_0070_movement_send_interval_update() {
    roundtrip::<MovementSendIntervalUpdate>();
}

#[test]
fn roundtrip_0093_cancel_commodity_order() {
    roundtrip::<CancelCommodityOrder>();
}

#[test]
fn roundtrip_0094_cancel_item_auction() {
    roundtrip::<CancelItemAuction>();
}

#[test]
fn roundtrip_00a9_challenge_shared_prompt() {
    roundtrip::<ChallengeSharedPrompt>();
}

#[test]
fn roundtrip_00aa_challenge_share_timed_out() {
    roundtrip::<ChallengeShareTimedOut>();
}

#[test]
fn roundtrip_00b5_loot_master_assign() {
    roundtrip::<LootMasterAssign>();
}

#[test]
fn roundtrip_00ca_item_charges() {
    roundtrip::<ItemCharges>();
}

#[test]
fn roundtrip_00d3_hide_instance_game_mode_dialog() {
    roundtrip::<HideInstanceGameModeDialog>();
}

#[test]
fn roundtrip_00ee_elder_points_limit_reached() {
    roundtrip::<ElderPointsLimitReached>();
}

#[test]
fn roundtrip_0100_countdown_timer() {
    roundtrip::<CountdownTimer>();
}

#[test]
fn roundtrip_0102_galactic_archive_reset() {
    roundtrip::<GalacticArchiveReset>();
}

#[test]
fn roundtrip_0103_galactic_archive_unlock_request() {
    roundtrip::<GalacticArchiveUnlockRequest>();
}

#[test]
fn roundtrip_0104_galactic_archive_article_update() {
    roundtrip::<GalacticArchiveArticleUpdate>();
}

#[test]
fn roundtrip_0105_galactic_archive_set_viewed() {
    roundtrip::<GalacticArchiveSetViewed>();
}

#[test]
fn roundtrip_010c_show_guild_holomark() {
    roundtrip::<ShowGuildHolomark>();
}

#[test]
fn roundtrip_012b_set_player_preference_option() {
    roundtrip::<SetPlayerPreferenceOption>();
}

#[test]
fn roundtrip_012c_quest_objective_location_update() {
    roundtrip::<QuestObjectiveLocationUpdate>();
}

#[test]
fn roundtrip_0130_public_event_live_stats_update() {
    roundtrip::<PublicEventLiveStatsUpdate>();
}

#[test]
fn roundtrip_0131_public_event_location_update() {
    roundtrip::<PublicEventLocationUpdate>();
}

#[test]
fn roundtrip_0133_public_event_objective_secondary_update() {
    roundtrip::<PublicEventObjectiveSecondaryUpdate>();
}

#[test]
fn roundtrip_0138_public_event_objective_region_update() {
    roundtrip::<PublicEventObjectiveRegionUpdate>();
}

#[test]
fn roundtrip_013a_public_event_team_change() {
    roundtrip::<PublicEventTeamChange>();
}

#[test]
fn roundtrip_013c_pve_rating_update() {
    roundtrip::<PveRatingUpdate>();
}

#[test]
fn roundtrip_013d_pvp_flag_cooldown_clear() {
    roundtrip::<PvpFlagCooldownClear>();
}

#[test]
fn roundtrip_013e_pvp_flag_cooldown_set() {
    roundtrip::<PvpFlagCooldownSet>();
}

#[test]
fn roundtrip_0140_pvp_rating_snapshot() {
    roundtrip::<PvpRatingSnapshot>();
}

#[test]
fn roundtrip_0141_rapid_transport_request() {
    roundtrip::<RapidTransportRequest>();
}

#[test]
fn roundtrip_0144_commit_character_customization() {
    roundtrip::<CommitCharacterCustomization>();
}

#[test]
fn roundtrip_014d_repair_item_completed() {
    roundtrip::<RepairItemCompleted>();
}

#[test]
fn roundtrip_0153_reset_single_instance() {
    roundtrip::<ResetSingleInstance>();
}

#[test]
fn roundtrip_0158_show_instance_restricted_dialog() {
    roundtrip::<ShowInstanceRestrictedDialog>();
}

#[test]
fn roundtrip_016f_set_class_innate_ability_index() {
    roundtrip::<SetClassInnateAbilityIndex>();
}

#[test]
fn roundtrip_0171_player_phase_masks() {
    roundtrip::<PlayerPhaseMasks>();
}

#[test]
fn roundtrip_0172_quest_world_state_update() {
    roundtrip::<QuestWorldStateUpdate>();
}

#[test]
fn roundtrip_0173_toggle_pvp_flags() {
    roundtrip::<TogglePvpFlags>();
}

#[test]
fn roundtrip_0178_play_alert_sound() {
    roundtrip::<PlayAlertSound>();
}

#[test]
fn roundtrip_017a_activate_toggled_spell() {
    roundtrip::<ActivateToggledSpell>();
}

#[test]
fn roundtrip_017e_sprint() {
    roundtrip::<Sprint>();
}

#[test]
fn roundtrip_0183_unit_tagged_by_me() {
    roundtrip::<UnitTaggedByMe>();
}

#[test]
fn roundtrip_01a4_elder_points_gained() {
    roundtrip::<ElderPointsGained>();
}

#[test]
fn roundtrip_01ae_vanity_pet_unlocked() {
    roundtrip::<VanityPetUnlocked>();
}

#[test]
fn roundtrip_01b2_player_prime_levels() {
    roundtrip::<PlayerPrimeLevels>();
}

#[test]
fn roundtrip_01ba_chat_channel_join_request() {
    roundtrip::<ChatChannelJoinRequest>();
}

#[test]
fn roundtrip_01bd_chat_channel_kick() {
    roundtrip::<ChatChannelKick>();
}

#[test]
fn roundtrip_01be_chat_channel_leave() {
    roundtrip::<ChatChannelLeave>();
}

#[test]
fn roundtrip_01cd_chat_channel_set_moderator() {
    roundtrip::<ChatChannelSetModerator>();
}

#[test]
fn roundtrip_01ce_chat_channel_set_mute() {
    roundtrip::<ChatChannelSetMute>();
}

#[test]
fn roundtrip_01cf_chat_channel_pass_owner() {
    roundtrip::<ChatChannelPassOwner>();
}

#[test]
fn roundtrip_01d0_chat_channel_set_password() {
    roundtrip::<ChatChannelSetPassword>();
}

#[test]
fn roundtrip_01d2_chat_channel_request_members() {
    roundtrip::<ChatChannelRequestMembers>();
}

#[test]
fn roundtrip_023b_pet_flair_cleared() {
    roundtrip::<PetFlairCleared>();
}

#[test]
fn roundtrip_023c_client_event_telemetry() {
    roundtrip::<ClientEventTelemetry>();
}

#[test]
fn roundtrip_023d_client_diagnostic_report() {
    roundtrip::<ClientDiagnosticReport>();
}

#[test]
fn roundtrip_023e_client_render_profiler_stats() {
    roundtrip::<ClientRenderProfilerStats>();
}

#[test]
fn roundtrip_023f_network_bandwidth_stats() {
    roundtrip::<NetworkBandwidthStats>();
}

#[test]
fn roundtrip_0240_client_frame_performance_stats() {
    roundtrip::<ClientFramePerformanceStats>();
}

#[test]
fn roundtrip_0248_set_client_option_flags() {
    roundtrip::<SetClientOptionFlags>();
}

#[test]
fn roundtrip_0249_set_combat_log_disable_flags() {
    roundtrip::<SetCombatLogDisableFlags>();
}

#[test]
fn roundtrip_024a_commodity_order_filled_partial() {
    roundtrip::<CommodityOrderFilledPartial>();
}

#[test]
fn roundtrip_024b_commodity_order_removed() {
    roundtrip::<CommodityOrderRemoved>();
}

#[test]
fn roundtrip_024c_commodity_info_results() {
    roundtrip::<CommodityInfoResults>();
}

#[test]
fn roundtrip_024d_community_rename_result() {
    roundtrip::<CommunityRenameResult>();
}

#[test]
fn roundtrip_0252_contract_good_quality_changed() {
    roundtrip::<ContractGoodQualityChanged>();
}

#[test]
fn roundtrip_0258_costume_item_unlock_batch_result() {
    roundtrip::<CostumeItemUnlockBatchResult>();
}

#[test]
fn roundtrip_0261_unit_visual_effects() {
    roundtrip::<UnitVisualEffects>();
}

#[test]
fn roundtrip_0263_unit_visual_effect() {
    roundtrip::<UnitVisualEffect>();
}

#[test]
fn roundtrip_0264_unit_visual_group() {
    roundtrip::<UnitVisualGroup>();
}

#[test]
fn roundtrip_0267_cancel_c_r_e_d_d_order() {
    roundtrip::<CancelCREDDOrder>();
}

#[test]
fn roundtrip_0269_request_c_r_e_d_d_exchange_info() {
    roundtrip::<RequestCREDDExchangeInfo>();
}

#[test]
fn roundtrip_033e_customer_survey_request() {
    roundtrip::<CustomerSurveyRequest>();
}

#[test]
fn roundtrip_033f_customer_survey_send_result() {
    roundtrip::<CustomerSurveySendResult>();
}

#[test]
fn roundtrip_0397_friendship_account_add_by_email() {
    roundtrip::<FriendshipAccountAddByEmail>();
}

#[test]
fn roundtrip_0398_friendship_account_add_by_upgrade() {
    roundtrip::<FriendshipAccountAddByUpgrade>();
}

#[test]
fn roundtrip_0399_friendship_account_character_online_update() {
    roundtrip::<FriendshipAccountCharacterOnlineUpdate>();
}

#[test]
fn roundtrip_039a_friendship_account_character_offline() {
    roundtrip::<FriendshipAccountCharacterOffline>();
}

#[test]
fn roundtrip_039b_friendship_set_public_display_name() {
    roundtrip::<FriendshipSetPublicDisplayName>();
}

#[test]
fn roundtrip_039c_friendship_account_display_name_update() {
    roundtrip::<FriendshipAccountDisplayNameUpdate>();
}

#[test]
fn roundtrip_039d_friendship_account_set_private_data() {
    roundtrip::<FriendshipAccountSetPrivateData>();
}

#[test]
fn roundtrip_039e_friendship_set_ignore_stranger_invites() {
    roundtrip::<FriendshipSetIgnoreStrangerInvites>();
}

#[test]
fn roundtrip_039f_friendship_account_invites_snapshot() {
    roundtrip::<FriendshipAccountInvitesSnapshot>();
}

#[test]
fn roundtrip_03a0_friendship_account_invite_removed() {
    roundtrip::<FriendshipAccountInviteRemoved>();
}

#[test]
fn roundtrip_03a1_friendship_account_invite_respond() {
    roundtrip::<FriendshipAccountInviteRespond>();
}

#[test]
fn roundtrip_03a2_friendship_account_invite_mark_seen() {
    roundtrip::<FriendshipAccountInviteMarkSeen>();
}

#[test]
fn roundtrip_03a3_friendship_account_friends_snapshot() {
    roundtrip::<FriendshipAccountFriendsSnapshot>();
}

#[test]
fn roundtrip_03a4_friendship_account_location_update() {
    roundtrip::<FriendshipAccountLocationUpdate>();
}

#[test]
fn roundtrip_03a5_friendship_account_personal_flags_update() {
    roundtrip::<FriendshipAccountPersonalFlagsUpdate>();
}

#[test]
fn roundtrip_03a6_friendship_account_personal_status_snapshot() {
    roundtrip::<FriendshipAccountPersonalStatusSnapshot>();
}

#[test]
fn roundtrip_03a7_friendship_set_account_presence_state() {
    roundtrip::<FriendshipSetAccountPresenceState>();
}

#[test]
fn roundtrip_03aa_friendship_account_presence_update() {
    roundtrip::<FriendshipAccountPresenceUpdate>();
}

#[test]
fn roundtrip_03ac_friendship_set_public_note() {
    roundtrip::<FriendshipSetPublicNote>();
}

#[test]
fn roundtrip_03ad_friendship_account_public_note_update() {
    roundtrip::<FriendshipAccountPublicNoteUpdate>();
}

#[test]
fn roundtrip_03ae_friendship_account_private_note_update() {
    roundtrip::<FriendshipAccountPrivateNoteUpdate>();
}

#[test]
fn roundtrip_03af_friendship_account_remove() {
    roundtrip::<FriendshipAccountRemove>();
}

#[test]
fn roundtrip_03b0_friendship_account_removed() {
    roundtrip::<FriendshipAccountRemoved>();
}

#[test]
fn roundtrip_03b1_friendship_account_last_online_update() {
    roundtrip::<FriendshipAccountLastOnlineUpdate>();
}

#[test]
fn roundtrip_03b2_friendship_account_character_level_update() {
    roundtrip::<FriendshipAccountCharacterLevelUpdate>();
}

#[test]
fn roundtrip_03b7_friendship_set_auto_response_messages() {
    roundtrip::<FriendshipSetAutoResponseMessages>();
}

#[test]
fn roundtrip_03bf_friendship_get_locations_request() {
    roundtrip::<FriendshipGetLocationsRequest>();
}

#[test]
fn roundtrip_03c0_friendship_locations_response() {
    roundtrip::<FriendshipLocationsResponse>();
}

#[test]
fn roundtrip_03c6_friendship_character_level_update() {
    roundtrip::<FriendshipCharacterLevelUpdate>();
}

#[test]
fn roundtrip_03c7_friendship_set_note_by_identity() {
    roundtrip::<FriendshipSetNoteByIdentity>();
}

#[test]
fn roundtrip_03c8_friendship_set_note_by_name() {
    roundtrip::<FriendshipSetNoteByName>();
}

#[test]
fn roundtrip_03c9_friendship_note_updated() {
    roundtrip::<FriendshipNoteUpdated>();
}

#[test]
fn roundtrip_03cb_friendship_type_updated() {
    roundtrip::<FriendshipTypeUpdated>();
}

#[test]
fn roundtrip_03e0_server_console_command() {
    roundtrip::<ServerConsoleCommand>();
}

#[test]
fn roundtrip_03e6_request_commodity_info() {
    roundtrip::<RequestCommodityInfo>();
}

#[test]
fn roundtrip_03e7_request_c_r_e_d_d_history() {
    roundtrip::<RequestCREDDHistory>();
}

#[test]
fn roundtrip_03ec_request_owned_commodity_orders() {
    roundtrip::<RequestOwnedCommodityOrders>();
}

#[test]
fn roundtrip_03ed_request_owned_item_auctions() {
    roundtrip::<RequestOwnedItemAuctions>();
}

#[test]
fn roundtrip_03f1_gift_pending_item_group_to_account() {
    roundtrip::<GiftPendingItemGroupToAccount>();
}

#[test]
fn roundtrip_03f2_gift_pending_item_group_to_character() {
    roundtrip::<GiftPendingItemGroupToCharacter>();
}

#[test]
fn roundtrip_0400_confirm_partial_unlock_request() {
    roundtrip::<ConfirmPartialUnlockRequest>();
}

#[test]
fn roundtrip_0411_group_goto_instance() {
    roundtrip::<GroupGotoInstance>();
}

#[test]
fn roundtrip_0414_group_instance_difficulty_changed() {
    roundtrip::<GroupInstanceDifficultyChanged>();
}

#[test]
fn roundtrip_0422_group_join_request() {
    roundtrip::<GroupJoinRequest>();
}

#[test]
fn roundtrip_0424_group_join_requested() {
    roundtrip::<GroupJoinRequested>();
}

#[test]
fn roundtrip_042a_group_leader_phase_changed() {
    roundtrip::<GroupLeaderPhaseChanged>();
}

#[test]
fn roundtrip_0436_group_member_match_penalties() {
    roundtrip::<GroupMemberMatchPenalties>();
}

#[test]
fn roundtrip_0439_group_mentor_area_dialog_closed() {
    roundtrip::<GroupMentorAreaDialogClosed>();
}

#[test]
fn roundtrip_043b_group_cancel_mentoring() {
    roundtrip::<GroupCancelMentoring>();
}

#[test]
fn roundtrip_043e_group_accept_mentoring() {
    roundtrip::<GroupAcceptMentoring>();
}

#[test]
fn roundtrip_044f_group_referral() {
    roundtrip::<GroupReferral>();
}

#[test]
fn roundtrip_0453_group_request_response() {
    roundtrip::<GroupRequestResponse>();
}

#[test]
fn roundtrip_0456_group_request_result() {
    roundtrip::<GroupRequestResult>();
}

#[test]
fn roundtrip_045c_group_set_member_order() {
    roundtrip::<GroupSetMemberOrder>();
}

#[test]
fn roundtrip_0462_group_max_size_changed() {
    roundtrip::<GroupMaxSizeChanged>();
}

#[test]
fn roundtrip_0463_group_swap_member_order() {
    roundtrip::<GroupSwapMemberOrder>();
}

#[test]
fn roundtrip_0468_group_member_prime_levels() {
    roundtrip::<GroupMemberPrimeLevels>();
}

#[test]
fn roundtrip_046f_guild_bank_item_added() {
    roundtrip::<GuildBankItemAdded>();
}

#[test]
fn roundtrip_0470_guild_bank_item_removed() {
    roundtrip::<GuildBankItemRemoved>();
}

#[test]
fn roundtrip_0471_guild_bank_move_item() {
    roundtrip::<GuildBankMoveItem>();
}

#[test]
fn roundtrip_0473_guild_bank_transfer_item() {
    roundtrip::<GuildBankTransferItem>();
}

#[test]
fn roundtrip_0476_guild_bank_item_stack_update() {
    roundtrip::<GuildBankItemStackUpdate>();
}

#[test]
fn roundtrip_0477_guild_bank_open_tab() {
    roundtrip::<GuildBankOpenTab>();
}

#[test]
fn roundtrip_0478_guild_bank_tab_count_update() {
    roundtrip::<GuildBankTabCountUpdate>();
}

#[test]
fn roundtrip_0479_guild_bank_tab_names_update() {
    roundtrip::<GuildBankTabNamesUpdate>();
}

#[test]
fn roundtrip_047a_guild_bank_tab_snapshot() {
    roundtrip::<GuildBankTabSnapshot>();
}

#[test]
fn roundtrip_0480_guild_classification_update() {
    roundtrip::<GuildClassificationUpdate>();
}

#[test]
fn roundtrip_0481_guild_create() {
    roundtrip::<GuildCreate>();
}

#[test]
fn roundtrip_0487_guild_event_log_added() {
    roundtrip::<GuildEventLogAdded>();
}

#[test]
fn roundtrip_0489_guild_event_log_list() {
    roundtrip::<GuildEventLogList>();
}

#[test]
fn roundtrip_048a_guild_event_log_removed() {
    roundtrip::<GuildEventLogRemoved>();
}

#[test]
fn roundtrip_048b_guild_flags_update() {
    roundtrip::<GuildFlagsUpdate>();
}

#[test]
fn roundtrip_048d_guild_currency_and_influence_update() {
    roundtrip::<GuildCurrencyAndInfluenceUpdate>();
}

#[test]
fn roundtrip_048f_guild_info_message_update() {
    roundtrip::<GuildInfoMessageUpdate>();
}

#[test]
fn roundtrip_0490_guild_invite_respond() {
    roundtrip::<GuildInviteRespond>();
}

#[test]
fn roundtrip_0491_guild_invite_notify() {
    roundtrip::<GuildInviteNotify>();
}

#[test]
fn roundtrip_0493_guild_joined() {
    roundtrip::<GuildJoined>();
}

#[test]
fn roundtrip_0495_guild_left() {
    roundtrip::<GuildLeft>();
}

#[test]
fn roundtrip_0497_guild_snapshot() {
    roundtrip::<GuildSnapshot>();
}

#[test]
fn roundtrip_049f_guild_recruitment_availability_update() {
    roundtrip::<GuildRecruitmentAvailabilityUpdate>();
}

#[test]
fn roundtrip_04a0_guild_roster_batch() {
    roundtrip::<GuildRosterBatch>();
}

#[test]
fn roundtrip_04a1_guild_bank_withdraw_update() {
    roundtrip::<GuildBankWithdrawUpdate>();
}

#[test]
fn roundtrip_04a2_guild_member_removed() {
    roundtrip::<GuildMemberRemoved>();
}

#[test]
fn roundtrip_04a3_guild_member_updated() {
    roundtrip::<GuildMemberUpdated>();
}

#[test]
fn roundtrip_04a5_guild_message_of_the_day_update() {
    roundtrip::<GuildMessageOfTheDayUpdate>();
}

#[test]
fn roundtrip_04a6_guild_modify_standard() {
    roundtrip::<GuildModifyStandard>();
}

#[test]
fn roundtrip_04a8_guild_bank_transfer_money() {
    roundtrip::<GuildBankTransferMoney>();
}

#[test]
fn roundtrip_04ac_guild_nameplate_change() {
    roundtrip::<GuildNameplateChange>();
}

#[test]
fn roundtrip_04ae_unit_guild_nameplate_changed() {
    roundtrip::<UnitGuildNameplateChanged>();
}

#[test]
fn roundtrip_04af_guild_renamed() {
    roundtrip::<GuildRenamed>();
}

#[test]
fn roundtrip_04b1_guild_operation() {
    roundtrip::<GuildOperation>();
}

#[test]
fn roundtrip_04b2_guild_activate_perk() {
    roundtrip::<GuildActivatePerk>();
}

#[test]
fn roundtrip_04b3_guild_rename_bank_tab() {
    roundtrip::<GuildRenameBankTab>();
}

#[test]
fn roundtrip_04b6_guild_perk_activated() {
    roundtrip::<GuildPerkActivated>();
}

#[test]
fn roundtrip_04ba_guild_perk_deactivated() {
    roundtrip::<GuildPerkDeactivated>();
}

#[test]
fn roundtrip_04bd_guild_perk_unlocked() {
    roundtrip::<GuildPerkUnlocked>();
}

#[test]
fn roundtrip_04c1_guild_pvp_stats_update() {
    roundtrip::<GuildPvpStatsUpdate>();
}

#[test]
fn roundtrip_04c3_guild_queue_state_changed() {
    roundtrip::<GuildQueueStateChanged>();
}

#[test]
fn roundtrip_04c5_guild_ranks_update() {
    roundtrip::<GuildRanksUpdate>();
}

#[test]
fn roundtrip_04c9_guild_result() {
    roundtrip::<GuildResult>();
}

#[test]
fn roundtrip_04ca_guild_bank_result() {
    roundtrip::<GuildBankResult>();
}

#[test]
fn roundtrip_04cf_guild_set_standard() {
    roundtrip::<GuildSetStandard>();
}

#[test]
fn roundtrip_04d0_guild_standard_changed() {
    roundtrip::<GuildStandardChanged>();
}

#[test]
fn roundtrip_04d4_unit_guild_memberships_update() {
    roundtrip::<UnitGuildMembershipsUpdate>();
}

#[test]
fn roundtrip_0546_i_c_comm_join_channel_request() {
    roundtrip::<ICCommJoinChannelRequest>();
}

#[test]
fn roundtrip_0547_i_c_comm_join_result() {
    roundtrip::<ICCommJoinResult>();
}

#[test]
fn roundtrip_0548_i_c_comm_channel_joined() {
    roundtrip::<ICCommChannelJoined>();
}

#[test]
fn roundtrip_0549_i_c_comm_leave_channel() {
    roundtrip::<ICCommLeaveChannel>();
}

#[test]
fn roundtrip_054a_i_c_comm_channel_left() {
    roundtrip::<ICCommChannelLeft>();
}

#[test]
fn roundtrip_054b_i_c_comm_send_message() {
    roundtrip::<ICCommSendMessage>();
}

#[test]
fn roundtrip_054c_i_c_comm_send_message_result() {
    roundtrip::<ICCommSendMessageResult>();
}

#[test]
fn roundtrip_054d_i_c_comm_throttled_notify() {
    roundtrip::<ICCommThrottledNotify>();
}

#[test]
fn roundtrip_054e_i_c_comm_channel_message() {
    roundtrip::<ICCommChannelMessage>();
}

#[test]
fn roundtrip_0555_instance_set_busy() {
    roundtrip::<InstanceSetBusy>();
}

#[test]
fn roundtrip_055e_place_item_auction_bid() {
    roundtrip::<PlaceItemAuctionBid>();
}

#[test]
fn roundtrip_055f_item_auction_bid_posted() {
    roundtrip::<ItemAuctionBidPosted>();
}

#[test]
fn roundtrip_0560_item_auction_bid_result() {
    roundtrip::<ItemAuctionBidResult>();
}

#[test]
fn roundtrip_0561_item_auction_expired() {
    roundtrip::<ItemAuctionExpired>();
}

#[test]
fn roundtrip_0562_item_auction_outbid() {
    roundtrip::<ItemAuctionOutbid>();
}

#[test]
fn roundtrip_0563_item_auction_search_results() {
    roundtrip::<ItemAuctionSearchResults>();
}

#[test]
fn roundtrip_0564_item_auction_won() {
    roundtrip::<ItemAuctionWon>();
}

#[test]
fn roundtrip_0565_item_auction_cancel_result() {
    roundtrip::<ItemAuctionCancelResult>();
}

#[test]
fn roundtrip_0566_mail_item_deprecation_alert() {
    roundtrip::<MailItemDeprecationAlert>();
}

#[test]
fn roundtrip_056f_key_binding_set_data() {
    roundtrip::<KeyBindingSetData>();
}

#[test]
fn roundtrip_0571_set_current_input_key_set() {
    roundtrip::<SetCurrentInputKeySet>();
}

#[test]
fn roundtrip_0579_pve_leaderboard_data() {
    roundtrip::<PveLeaderboardData>();
}

#[test]
fn roundtrip_057a_pvp_leaderboard_data() {
    roundtrip::<PvpLeaderboardData>();
}

#[test]
fn roundtrip_059f_eldan_forge_request() {
    roundtrip::<EldanForgeRequest>();
}

#[test]
fn roundtrip_05b0_matching_rated_pvp_state() {
    roundtrip::<MatchingRatedPvpState>();
}

#[test]
fn roundtrip_05b8_matching_eligibility_update() {
    roundtrip::<MatchingEligibilityUpdate>();
}

#[test]
fn roundtrip_05d1_match_vote_kick_initiate() {
    roundtrip::<MatchVoteKickInitiate>();
}

#[test]
fn roundtrip_05d3_match_vote_surrender_initiate() {
    roundtrip::<MatchVoteSurrenderInitiate>();
}

#[test]
fn roundtrip_05d9_matching_penalty_update() {
    roundtrip::<MatchingPenaltyUpdate>();
}

#[test]
fn roundtrip_05e5_pvp_deathmatch_pool_update() {
    roundtrip::<PvpDeathmatchPoolUpdate>();
}

#[test]
fn roundtrip_05e6_matching_pvp_inactivity_alert() {
    roundtrip::<MatchingPvpInactivityAlert>();
}

#[test]
fn roundtrip_05e7_pvp_kill_notification() {
    roundtrip::<PvpKillNotification>();
}

#[test]
fn roundtrip_05e8_pvp_match_state_init() {
    roundtrip::<PvpMatchStateInit>();
}

#[test]
fn roundtrip_05e9_pvp_match_finished() {
    roundtrip::<PvpMatchFinished>();
}

#[test]
fn roundtrip_05ea_pvp_match_state_update() {
    roundtrip::<PvpMatchStateUpdate>();
}

#[test]
fn roundtrip_05ed_pvp_rating_update() {
    roundtrip::<PvpRatingUpdate>();
}

#[test]
fn roundtrip_05ee_pvp_match_team_info() {
    roundtrip::<PvpMatchTeamInfo>();
}

#[test]
fn roundtrip_0600_match_role_check_member_notice() {
    roundtrip::<MatchRoleCheckMemberNotice>();
}

#[test]
fn roundtrip_060a_match_queue_debug_dump() {
    roundtrip::<MatchQueueDebugDump>();
}

#[test]
fn roundtrip_060d_match_vote_kick_canceled() {
    roundtrip::<MatchVoteKickCanceled>();
}

#[test]
fn roundtrip_0612_match_vote_kick_failed() {
    roundtrip::<MatchVoteKickFailed>();
}

#[test]
fn roundtrip_0614_match_vote_kick_begin() {
    roundtrip::<MatchVoteKickBegin>();
}

#[test]
fn roundtrip_0616_match_vote_kick_result() {
    roundtrip::<MatchVoteKickResult>();
}

#[test]
fn roundtrip_0617_match_cast_vote_kick() {
    roundtrip::<MatchCastVoteKick>();
}

#[test]
fn roundtrip_061a_match_vote_kick_succeeded() {
    roundtrip::<MatchVoteKickSucceeded>();
}

#[test]
fn roundtrip_061f_match_vote_surrender_end() {
    roundtrip::<MatchVoteSurrenderEnd>();
}

#[test]
fn roundtrip_0621_match_vote_surrender_begin() {
    roundtrip::<MatchVoteSurrenderBegin>();
}

#[test]
fn roundtrip_0623_match_vote_surrender_result() {
    roundtrip::<MatchVoteSurrenderResult>();
}

#[test]
fn roundtrip_0624_match_cast_vote_surrender() {
    roundtrip::<MatchCastVoteSurrender>();
}

#[test]
fn roundtrip_0628_matching_average_wait_time_update() {
    roundtrip::<MatchingAverageWaitTimeUpdate>();
}

#[test]
fn roundtrip_064c_owned_commodity_orders() {
    roundtrip::<OwnedCommodityOrders>();
}

#[test]
fn roundtrip_064d_owned_item_auctions() {
    roundtrip::<OwnedItemAuctions>();
}

#[test]
fn roundtrip_068b_pet_customization_failed() {
    roundtrip::<PetCustomizationFailed>();
}

#[test]
fn roundtrip_06c5_report_player_spam_or_abuse() {
    roundtrip::<ReportPlayerSpamOrAbuse>();
}

#[test]
fn roundtrip_06d1_submit_support_ticket() {
    roundtrip::<SubmitSupportTicket>();
}

#[test]
fn roundtrip_06da_post_commodity_order() {
    roundtrip::<PostCommodityOrder>();
}

#[test]
fn roundtrip_06db_post_commodity_order_result() {
    roundtrip::<PostCommodityOrderResult>();
}

#[test]
fn roundtrip_06dc_post_item_auction() {
    roundtrip::<PostItemAuction>();
}

#[test]
fn roundtrip_06dd_post_item_auction_result() {
    roundtrip::<PostItemAuctionResult>();
}

#[test]
fn roundtrip_06df_primal_matrix_state_update() {
    roundtrip::<PrimalMatrixStateUpdate>();
}

#[test]
fn roundtrip_06e8_initiate_p_t_r_character_copy_in_world() {
    roundtrip::<InitiatePTRCharacterCopyInWorld>();
}

#[test]
fn roundtrip_06f5_public_event_bomb_dropped() {
    roundtrip::<PublicEventBombDropped>();
}

#[test]
fn roundtrip_06f6_public_event_bomb_status() {
    roundtrip::<PublicEventBombStatus>();
}

#[test]
fn roundtrip_06f9_public_event_objective_start_notify() {
    roundtrip::<PublicEventObjectiveStartNotify>();
}

#[test]
fn roundtrip_06fa_public_event_request_scoreboard() {
    roundtrip::<PublicEventRequestScoreboard>();
}

#[test]
fn roundtrip_0700_active_public_event_state() {
    roundtrip::<ActivePublicEventState>();
}

#[test]
fn roundtrip_0719_raid_info_request() {
    roundtrip::<RaidInfoRequest>();
}

#[test]
fn roundtrip_071a_raid_info_response() {
    roundtrip::<RaidInfoResponse>();
}

#[test]
fn roundtrip_0737_generic_map_node_state() {
    roundtrip::<GenericMapNodeState>();
}

#[test]
fn roundtrip_0754_generic_map_node_select() {
    roundtrip::<GenericMapNodeSelect>();
}

#[test]
fn roundtrip_0758_generic_map_show() {
    roundtrip::<GenericMapShow>();
}

#[test]
fn roundtrip_0759_story_panel_dialog_hide() {
    roundtrip::<StoryPanelDialogHide>();
}

#[test]
fn roundtrip_075f_realm_first_achievement_announce() {
    roundtrip::<RealmFirstAchievementAnnounce>();
}

#[test]
fn roundtrip_0763_realm_messages() {
    roundtrip::<RealmMessages>();
}

#[test]
fn roundtrip_0770_redeem_c_r_e_d_d() {
    roundtrip::<RedeemCREDD>();
}

#[test]
fn roundtrip_077e_visual_effects_end() {
    roundtrip::<VisualEffectsEnd>();
}

#[test]
fn roundtrip_0784_visual_effect_end() {
    roundtrip::<VisualEffectEnd>();
}

#[test]
fn roundtrip_0785_unit_visual_effects_end() {
    roundtrip::<UnitVisualEffectsEnd>();
}

#[test]
fn roundtrip_0788_rename_community() {
    roundtrip::<RenameCommunity>();
}

#[test]
fn roundtrip_0799_pvp_leaderboard_request() {
    roundtrip::<PvpLeaderboardRequest>();
}

#[test]
fn roundtrip_079a_pve_leaderboard_request() {
    roundtrip::<PveLeaderboardRequest>();
}

#[test]
fn roundtrip_07a5_player_level_up_broadcast_request() {
    roundtrip::<PlayerLevelUpBroadcastRequest>();
}

#[test]
fn roundtrip_07c6_return_pending_gift() {
    roundtrip::<ReturnPendingGift>();
}

#[test]
fn roundtrip_07c7_reward_rotation_grant_remove() {
    roundtrip::<RewardRotationGrantRemove>();
}

#[test]
fn roundtrip_07c8_reward_rotation_grants_snapshot() {
    roundtrip::<RewardRotationGrantsSnapshot>();
}

#[test]
fn roundtrip_07c9_reward_rotation_grant_update() {
    roundtrip::<RewardRotationGrantUpdate>();
}

#[test]
fn roundtrip_07ca_reward_rotations_update() {
    roundtrip::<RewardRotationsUpdate>();
}

#[test]
fn roundtrip_07cb_reward_rotation_grant_add() {
    roundtrip::<RewardRotationGrantAdd>();
}

#[test]
fn roundtrip_07cc_request_reward_rotation_update() {
    roundtrip::<RequestRewardRotationUpdate>();
}

#[test]
fn roundtrip_07dc_request_item_auctions() {
    roundtrip::<RequestItemAuctions>();
}

#[test]
fn roundtrip_07e5_destination_arrow_update() {
    roundtrip::<DestinationArrowUpdate>();
}

#[test]
fn roundtrip_0805_spell_interaction_result() {
    roundtrip::<SpellInteractionResult>();
}

#[test]
fn roundtrip_081a_spline_create() {
    roundtrip::<SplineCreate>();
}

#[test]
fn roundtrip_081b_spline_clone_offset() {
    roundtrip::<SplineCloneOffset>();
}

#[test]
fn roundtrip_081c_spline_destroy() {
    roundtrip::<SplineDestroy>();
}

#[test]
fn roundtrip_081d_spline_keep_alive_query() {
    roundtrip::<SplineKeepAliveQuery>();
}

#[test]
fn roundtrip_0823_steam_auth_session_ticket() {
    roundtrip::<SteamAuthSessionTicket>();
}

#[test]
fn roundtrip_0825_storefront_complete_order_virtual_currency_package() {
    roundtrip::<StorefrontCompleteOrderVirtualCurrencyPackage>();
}

#[test]
fn roundtrip_082c_storefront_purchase_virtual_currency_package() {
    roundtrip::<StorefrontPurchaseVirtualCurrencyPackage>();
}

#[test]
fn roundtrip_082f_summon_vanity_pet() {
    roundtrip::<SummonVanityPet>();
}

#[test]
fn roundtrip_0833_submit_suggestion() {
    roundtrip::<SubmitSuggestion>();
}

#[test]
fn roundtrip_083c_world_session_reset_trigger() {
    roundtrip::<WorldSessionResetTrigger>();
}

#[test]
fn roundtrip_0848_map_tracked_unit_disable() {
    roundtrip::<MapTrackedUnitDisable>();
}

#[test]
fn roundtrip_0849_map_tracked_unit_update() {
    roundtrip::<MapTrackedUnitUpdate>();
}

#[test]
fn roundtrip_0881_unit_tether_anchor() {
    roundtrip::<UnitTetherAnchor>();
}

#[test]
fn roundtrip_0885_player_modifier_remove() {
    roundtrip::<PlayerModifierRemove>();
}

#[test]
fn roundtrip_088a_unit_mini_map_marker_changed() {
    roundtrip::<UnitMiniMapMarkerChanged>();
}

#[test]
fn roundtrip_089f_loot_item_lootable() {
    roundtrip::<LootItemLootable>();
}

#[test]
fn roundtrip_08ac_unit_visibility() {
    roundtrip::<UnitVisibility>();
}

#[test]
fn roundtrip_08bb_public_event_unit_snapshot() {
    roundtrip::<PublicEventUnitSnapshot>();
}

#[test]
fn roundtrip_08bc_public_event_unit_delta() {
    roundtrip::<PublicEventUnitDelta>();
}

#[test]
fn roundtrip_08bd_unit_pvp_flags_update() {
    roundtrip::<UnitPvpFlagsUpdate>();
}

#[test]
fn roundtrip_08cf_unit_link_target_update() {
    roundtrip::<UnitLinkTargetUpdate>();
}

#[test]
fn roundtrip_08d7_player_modifier_set() {
    roundtrip::<PlayerModifierSet>();
}

#[test]
fn roundtrip_0918_character_entitlement_update() {
    roundtrip::<CharacterEntitlementUpdate>();
}

#[test]
fn roundtrip_091b_unit_experience_gain_list() {
    roundtrip::<UnitExperienceGainList>();
}

#[test]
fn roundtrip_0931_unit_id_list_update() {
    roundtrip::<UnitIdListUpdate>();
}

#[test]
fn roundtrip_0936_unit_group_changed() {
    roundtrip::<UnitGroupChanged>();
}

#[test]
fn roundtrip_093b_unit_auxiliary_value_update() {
    roundtrip::<UnitAuxiliaryValueUpdate>();
}

#[test]
fn roundtrip_093e_unit_tagger_update() {
    roundtrip::<UnitTaggerUpdate>();
}

#[test]
fn roundtrip_093f_unit_health_ceiling() {
    roundtrip::<UnitHealthCeiling>();
}

#[test]
fn roundtrip_0940_unit_health_floor() {
    roundtrip::<UnitHealthFloor>();
}

#[test]
fn roundtrip_094f_spell_cast_with_service_token() {
    roundtrip::<SpellCastWithServiceToken>();
}

#[test]
fn roundtrip_0951_war_party_boss_tokens_update() {
    roundtrip::<WarPartyBossTokensUpdate>();
}

#[test]
fn roundtrip_0954_war_party_match_results() {
    roundtrip::<WarPartyMatchResults>();
}

#[test]
fn roundtrip_0956_war_party_list_boss_tokens_request() {
    roundtrip::<WarPartyListBossTokensRequest>();
}

#[test]
fn roundtrip_0958_warplot_battle_state_update() {
    roundtrip::<WarplotBattleStateUpdate>();
}

#[test]
fn roundtrip_0959_who_request() {
    roundtrip::<WhoRequest>();
}

#[test]
fn roundtrip_095a_who_response() {
    roundtrip::<WhoResponse>();
}

#[test]
fn roundtrip_0965_zone_map_update_hex_group() {
    roundtrip::<ZoneMapUpdateHexGroup>();
}

#[test]
fn roundtrip_0968_account_entitlements() {
    roundtrip::<AccountEntitlements>();
}

#[test]
fn roundtrip_0969_account_item_cooldowns() {
    roundtrip::<AccountItemCooldowns>();
}

#[test]
fn roundtrip_096f_account_weekly_omnibits() {
    roundtrip::<AccountWeeklyOmnibits>();
}

#[test]
fn roundtrip_0971_account_privilege_restriction_update() {
    roundtrip::<AccountPrivilegeRestrictionUpdate>();
}

#[test]
fn roundtrip_0972_account_support_ticket_result() {
    roundtrip::<AccountSupportTicketResult>();
}

#[test]
fn roundtrip_0974_account_item_cooldown_update() {
    roundtrip::<AccountItemCooldownUpdate>();
}

#[test]
fn roundtrip_097e_account_pending_item_remove() {
    roundtrip::<AccountPendingItemRemove>();
}

#[test]
fn roundtrip_0980_account_wallet_update() {
    roundtrip::<AccountWalletUpdate>();
}

#[test]
fn roundtrip_0981_character_generic_unlock_list() {
    roundtrip::<CharacterGenericUnlockList>();
}

#[test]
fn roundtrip_0982_character_generic_unlock_added() {
    roundtrip::<CharacterGenericUnlockAdded>();
}

#[test]
fn roundtrip_0983_account_generic_unlock_added() {
    roundtrip::<AccountGenericUnlockAdded>();
}

#[test]
fn roundtrip_0984_account_generic_unlock_snapshot() {
    roundtrip::<AccountGenericUnlockSnapshot>();
}

#[test]
fn roundtrip_0985_generic_unlock_result() {
    roundtrip::<GenericUnlockResult>();
}

#[test]
fn roundtrip_098a_store_error() {
    roundtrip::<StoreError>();
}

#[test]
fn roundtrip_0990_store_complete_order_virtual_currency_package_result() {
    roundtrip::<StoreCompleteOrderVirtualCurrencyPackageResult>();
}

#[test]
fn roundtrip_0991_store_purchase_virtual_currency_package_result() {
    roundtrip::<StorePurchaseVirtualCurrencyPackageResult>();
}
