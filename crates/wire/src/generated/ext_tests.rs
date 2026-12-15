// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::testutil::roundtrip;
use super::ext_messages::*;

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
fn roundtrip_00ca_item_charges() {
    roundtrip::<ItemCharges>();
}

#[test]
fn roundtrip_00d3_hide_instance_game_mode_dialog() {
    roundtrip::<HideInstanceGameModeDialog>();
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
fn roundtrip_013a_public_event_team_change() {
    roundtrip::<PublicEventTeamChange>();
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
fn roundtrip_0141_rapid_transport_request() {
    roundtrip::<RapidTransportRequest>();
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
fn roundtrip_023b_pet_flair_cleared() {
    roundtrip::<PetFlairCleared>();
}

#[test]
fn roundtrip_023c_client_event_telemetry() {
    roundtrip::<ClientEventTelemetry>();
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
fn roundtrip_0252_contract_good_quality_changed() {
    roundtrip::<ContractGoodQualityChanged>();
}

#[test]
fn roundtrip_0258_costume_item_unlock_batch_result() {
    roundtrip::<CostumeItemUnlockBatchResult>();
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
fn roundtrip_03a0_friendship_account_invite_removed() {
    roundtrip::<FriendshipAccountInviteRemoved>();
}

#[test]
fn roundtrip_03a5_friendship_account_personal_flags_update() {
    roundtrip::<FriendshipAccountPersonalFlagsUpdate>();
}

#[test]
fn roundtrip_03aa_friendship_account_presence_update() {
    roundtrip::<FriendshipAccountPresenceUpdate>();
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
fn roundtrip_03cb_friendship_type_updated() {
    roundtrip::<FriendshipTypeUpdated>();
}

#[test]
fn roundtrip_03e6_request_commodity_info() {
    roundtrip::<RequestCommodityInfo>();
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
fn roundtrip_0411_group_goto_instance() {
    roundtrip::<GroupGotoInstance>();
}

#[test]
fn roundtrip_0414_group_instance_difficulty_changed() {
    roundtrip::<GroupInstanceDifficultyChanged>();
}

#[test]
fn roundtrip_042a_group_leader_phase_changed() {
    roundtrip::<GroupLeaderPhaseChanged>();
}

#[test]
fn roundtrip_0462_group_max_size_changed() {
    roundtrip::<GroupMaxSizeChanged>();
}

#[test]
fn roundtrip_0490_guild_invite_respond() {
    roundtrip::<GuildInviteRespond>();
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
fn roundtrip_054c_i_c_comm_send_message_result() {
    roundtrip::<ICCommSendMessageResult>();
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
fn roundtrip_0566_mail_item_deprecation_alert() {
    roundtrip::<MailItemDeprecationAlert>();
}

#[test]
fn roundtrip_0571_set_current_input_key_set() {
    roundtrip::<SetCurrentInputKeySet>();
}

#[test]
fn roundtrip_05b8_matching_eligibility_update() {
    roundtrip::<MatchingEligibilityUpdate>();
}

#[test]
fn roundtrip_05d3_match_vote_surrender_initiate() {
    roundtrip::<MatchVoteSurrenderInitiate>();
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
fn roundtrip_060d_match_vote_kick_canceled() {
    roundtrip::<MatchVoteKickCanceled>();
}

#[test]
fn roundtrip_0612_match_vote_kick_failed() {
    roundtrip::<MatchVoteKickFailed>();
}

#[test]
fn roundtrip_0616_match_vote_kick_result() {
    roundtrip::<MatchVoteKickResult>();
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
fn roundtrip_068b_pet_customization_failed() {
    roundtrip::<PetCustomizationFailed>();
}

#[test]
fn roundtrip_06dc_post_item_auction() {
    roundtrip::<PostItemAuction>();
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
fn roundtrip_0737_generic_map_node_state() {
    roundtrip::<GenericMapNodeState>();
}

#[test]
fn roundtrip_0754_generic_map_node_select() {
    roundtrip::<GenericMapNodeSelect>();
}

#[test]
fn roundtrip_0759_story_panel_dialog_hide() {
    roundtrip::<StoryPanelDialogHide>();
}

#[test]
fn roundtrip_07a5_player_level_up_broadcast_request() {
    roundtrip::<PlayerLevelUpBroadcastRequest>();
}

#[test]
fn roundtrip_07cc_request_reward_rotation_update() {
    roundtrip::<RequestRewardRotationUpdate>();
}

#[test]
fn roundtrip_07e5_destination_arrow_update() {
    roundtrip::<DestinationArrowUpdate>();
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
fn roundtrip_082f_summon_vanity_pet() {
    roundtrip::<SummonVanityPet>();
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
fn roundtrip_0885_player_modifier_remove() {
    roundtrip::<PlayerModifierRemove>();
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
fn roundtrip_0965_zone_map_update_hex_group() {
    roundtrip::<ZoneMapUpdateHexGroup>();
}

#[test]
fn roundtrip_0972_account_support_ticket_result() {
    roundtrip::<AccountSupportTicketResult>();
}
