// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::testutil::{Arb, Gen};
use super::ext_messages::*;
#[allow(unused_imports)]
use super::structs::*;

impl Arb for MovementSendIntervalUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_interval_ms = g.uint(32) as u32;
        Self { interval_ms: f_interval_ms }
    }
}

impl Arb for CancelCommodityOrder {
    fn arb(g: &mut Gen) -> Self {
        let f_order_id = g.uint(64);
        let f_item_id = g.uint(18) as u32;
        let f_is_buy = g.bool();
        Self { order_id: f_order_id, item_id: f_item_id, is_buy: f_is_buy }
    }
}

impl Arb for CancelItemAuction {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_auction_id = g.uint(64);
        Self { item_id: f_item_id, auction_id: f_auction_id }
    }
}

impl Arb for ChallengeSharedPrompt {
    fn arb(g: &mut Gen) -> Self {
        let f_challenge_id = g.uint(14) as u16;
        let f_sharer_unit_id = g.uint(32) as u32;
        Self { challenge_id: f_challenge_id, sharer_unit_id: f_sharer_unit_id }
    }
}

impl Arb for ChallengeShareTimedOut {
    fn arb(g: &mut Gen) -> Self {
        let f_challenge_id = g.uint(14) as u16;
        Self { challenge_id: f_challenge_id }
    }
}

impl Arb for ItemCharges {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64);
        let f_charges = g.uint(32) as u32;
        Self { item_guid: f_item_guid, charges: f_charges }
    }
}

impl Arb for HideInstanceGameModeDialog {
    fn arb(g: &mut Gen) -> Self {
        let f_portal_unit_id = g.uint(32) as u32;
        Self { portal_unit_id: f_portal_unit_id }
    }
}

impl Arb for CountdownTimer {
    fn arb(g: &mut Gen) -> Self {
        let f_active = g.bool();
        let f_reason_or_value = g.uint(8) as u8;
        Self { active: f_active, reason_or_value: f_reason_or_value }
    }
}

impl Arb for GalacticArchiveReset {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for GalacticArchiveUnlockRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_article_id = g.uint(14) as u16;
        Self { article_id: f_article_id }
    }
}

impl Arb for GalacticArchiveArticleUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_article_id = g.uint(14) as u16;
        let f_unlock_mask = g.uint(32) as u32;
        let f_viewed_mask = g.uint(32) as u32;
        Self { article_id: f_article_id, unlock_mask: f_unlock_mask, viewed_mask: f_viewed_mask }
    }
}

impl Arb for GalacticArchiveSetViewed {
    fn arb(g: &mut Gen) -> Self {
        let f_article_id = g.uint(14) as u16;
        Self { article_id: f_article_id }
    }
}

impl Arb for ShowGuildHolomark {
    fn arb(g: &mut Gen) -> Self {
        let f_visible_left = g.bool();
        let f_visible_right = g.bool();
        let f_visible_back = g.bool();
        let f_display_near = g.bool();
        Self { visible_left: f_visible_left, visible_right: f_visible_right, visible_back: f_visible_back, display_near: f_display_near }
    }
}

impl Arb for SetPlayerPreferenceOption {
    fn arb(g: &mut Gen) -> Self {
        let f_option_type = g.uint(32) as u32;
        let f_value = g.uint(32) as u32;
        Self { option_type: f_option_type, value: f_value }
    }
}

impl Arb for QuestObjectiveLocationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_objective_index = g.uint(32) as u32;
        let f_world_location_id = g.uint(17) as u32;
        Self { quest_id: f_quest_id, objective_index: f_objective_index, world_location_id: f_world_location_id }
    }
}

impl Arb for PublicEventLiveStatsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let n_team_count = g.len(32);
        let f_teams = (0..n_team_count).map(|_| PublicEventTeamStats::arb(g)).collect();
        let n_participant_count = g.len(32);
        let f_participants = (0..n_participant_count).map(|_| PublicEventParticipantStats::arb(g)).collect();
        Self { public_event_id: f_public_event_id, teams: f_teams, participants: f_participants }
    }
}

impl Arb for PublicEventLocationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_target_id = g.uint(32) as u32;
        let f_op = g.uint(3) as u8;
        let f_world_location_id = g.uint(17) as u32;
        Self { target_id: f_target_id, op: f_op, world_location_id: f_world_location_id }
    }
}

impl Arb for PublicEventObjectiveSecondaryUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(15) as u16;
        let f_notification_mode = g.uint(32) as u32;
        Self { objective_id: f_objective_id, notification_mode: f_notification_mode }
    }
}

impl Arb for PublicEventTeamChange {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_team_id = g.uint(14) as u16;
        Self { public_event_id: f_public_event_id, team_id: f_team_id }
    }
}

impl Arb for PvpFlagCooldownClear {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for PvpFlagCooldownSet {
    fn arb(g: &mut Gen) -> Self {
        let f_cooldown_ms = g.uint(32) as u32;
        Self { cooldown_ms: f_cooldown_ms }
    }
}

impl Arb for RapidTransportRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_taxi_node_id = g.uint(14) as u16;
        let f_client_cast_id = g.uint(32) as u32;
        Self { taxi_node_id: f_taxi_node_id, client_cast_id: f_client_cast_id }
    }
}

impl Arb for RepairItemCompleted {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for ResetSingleInstance {
    fn arb(g: &mut Gen) -> Self {
        let f_portal_unit_id = g.uint(32) as u32;
        Self { portal_unit_id: f_portal_unit_id }
    }
}

impl Arb for ShowInstanceRestrictedDialog {
    fn arb(g: &mut Gen) -> Self {
        let f_portal_unit_id = g.uint(32) as u32;
        Self { portal_unit_id: f_portal_unit_id }
    }
}

impl Arb for SetClassInnateAbilityIndex {
    fn arb(g: &mut Gen) -> Self {
        let f_innate_index = g.uint(8) as u8;
        Self { innate_index: f_innate_index }
    }
}

impl Arb for PlayerPhaseMasks {
    fn arb(g: &mut Gen) -> Self {
        let f_player_phase_mask = g.uint(32) as u32;
        let f_visible_phase_mask = g.uint(32) as u32;
        Self { player_phase_mask: f_player_phase_mask, visible_phase_mask: f_visible_phase_mask }
    }
}

impl Arb for QuestWorldStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_occupied_plane_mask = g.uint(8) as u8;
        let f_visible_plane_mask = g.uint(8) as u8;
        Self { occupied_plane_mask: f_occupied_plane_mask, visible_plane_mask: f_visible_plane_mask }
    }
}

impl Arb for TogglePvpFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_enable_pvp = g.bool();
        Self { enable_pvp: f_enable_pvp }
    }
}

impl Arb for PlayAlertSound {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for ActivateToggledSpell {
    fn arb(g: &mut Gen) -> Self {
        let f_spell_or_slot_id = g.uint(18) as u32;
        let f_activate = g.bool();
        Self { spell_or_slot_id: f_spell_or_slot_id, activate: f_activate }
    }
}

impl Arb for UnitTaggedByMe {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_tagged_by_me = g.bool();
        Self { unit_id: f_unit_id, tagged_by_me: f_tagged_by_me }
    }
}

impl Arb for ElderPointsGained {
    fn arb(g: &mut Gen) -> Self {
        let f_total_ep_gained = g.uint(32) as u32;
        let f_current_elder_points = g.uint(32) as u32;
        let f_periodic_elder_points = g.uint(32) as u32;
        let f_rested_ep_gained = g.uint(32) as u32;
        let f_bonus_ep_gained = g.uint(32) as u32;
        Self { total_ep_gained: f_total_ep_gained, current_elder_points: f_current_elder_points, periodic_elder_points: f_periodic_elder_points, rested_ep_gained: f_rested_ep_gained, bonus_ep_gained: f_bonus_ep_gained }
    }
}

impl Arb for VanityPetUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        Self { spell4_id: f_spell4_id }
    }
}

impl Arb for PetFlairCleared {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for ClientEventTelemetry {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_00 = g.uint(64);
        let f_unknown_08 = g.uint(64);
        let f_unknown_10 = g.int(32) as i32;
        let f_pos_x = g.f32();
        let f_pos_y = g.f32();
        let f_pos_z = g.f32();
        let f_unknown_20 = g.uint(32) as u32;
        Self { unknown_00: f_unknown_00, unknown_08: f_unknown_08, unknown_10: f_unknown_10, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, unknown_20: f_unknown_20 }
    }
}

impl Arb for NetworkBandwidthStats {
    fn arb(g: &mut Gen) -> Self {
        let f_latency_ms = g.uint(32) as u32;
        let f_bytes_sent_per_min = g.uint(32) as u32;
        let f_bytes_recv_per_min = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        Self { latency_ms: f_latency_ms, bytes_sent_per_min: f_bytes_sent_per_min, bytes_recv_per_min: f_bytes_recv_per_min, flags: f_flags }
    }
}

impl Arb for ClientFramePerformanceStats {
    fn arb(g: &mut Gen) -> Self {
        let f_window_avg_metric = g.uint(32) as u32;
        let f_window_peak_metric = g.uint(32) as u32;
        let f_pos_x = g.f32();
        let f_pos_y = g.f32();
        let f_pos_z = g.f32();
        let f_facing_yaw = g.f32();
        let f_session_avg_metric = g.uint(32) as u32;
        Self { window_avg_metric: f_window_avg_metric, window_peak_metric: f_window_peak_metric, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, facing_yaw: f_facing_yaw, session_avg_metric: f_session_avg_metric }
    }
}

impl Arb for SetClientOptionFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_option_flags = g.uint(32) as u32;
        Self { option_flags: f_option_flags }
    }
}

impl Arb for SetCombatLogDisableFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_combat_log_disable_flags = g.uint(32) as u32;
        Self { combat_log_disable_flags: f_combat_log_disable_flags }
    }
}

impl Arb for ContractGoodQualityChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_none_contract_id = g.uint(32) as u32;
        let f_pvp_contract_id = g.uint(32) as u32;
        let f_pve_contract_id = g.uint(32) as u32;
        Self { none_contract_id: f_none_contract_id, pvp_contract_id: f_pvp_contract_id, pve_contract_id: f_pve_contract_id }
    }
}

impl Arb for CostumeItemUnlockBatchResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_item_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { result: f_result, item_ids: f_item_ids }
    }
}

impl Arb for RequestCREDDExchangeInfo {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for CustomerSurveyRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_survey_type = g.uint(14) as u16;
        let f_survey_id = g.uint(32) as u32;
        Self { survey_type: f_survey_type, survey_id: f_survey_id }
    }
}

impl Arb for FriendshipAccountInviteRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_reason_or_unused = g.uint(32) as u32;
        let f_invite_uuid = g.uint(64);
        Self { reason_or_unused: f_reason_or_unused, invite_uuid: f_invite_uuid }
    }
}

impl Arb for FriendshipAccountPersonalFlagsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_flags = g.uint(32) as u32;
        Self { flags: f_flags }
    }
}

impl Arb for FriendshipAccountPresenceUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_presence_state = g.uint(3) as u8;
        Self { account_key: f_account_key, presence_state: f_presence_state }
    }
}

impl Arb for FriendshipAccountRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_friend_uuid = g.uint(64);
        Self { friend_uuid: f_friend_uuid }
    }
}

impl Arb for FriendshipAccountLastOnlineUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_last_online_days = g.f32();
        Self { account_key: f_account_key, last_online_days: f_last_online_days }
    }
}

impl Arb for FriendshipTypeUpdated {
    fn arb(g: &mut Gen) -> Self {
        let f_friendship_uuid = g.uint(64);
        let f_friendship_type = g.uint(4) as u8;
        Self { friendship_uuid: f_friendship_uuid, friendship_type: f_friendship_type }
    }
}

impl Arb for RequestCommodityInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        Self { item_id: f_item_id }
    }
}

impl Arb for RequestOwnedCommodityOrders {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for RequestOwnedItemAuctions {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for GroupGotoInstance {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        Self { group_id: f_group_id }
    }
}

impl Arb for GroupInstanceDifficultyChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_unknown_08 = g.uint(32) as u32;
        let f_difficulty = g.uint(2) as u8;
        Self { group_id: f_group_id, unknown_08: f_unknown_08, difficulty: f_difficulty }
    }
}

impl Arb for GroupLeaderPhaseChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_phase_a = g.uint(32) as u32;
        let f_phase_b = g.uint(32) as u32;
        let f_is_in_other_phase = g.bool();
        Self { phase_a: f_phase_a, phase_b: f_phase_b, is_in_other_phase: f_is_in_other_phase }
    }
}

impl Arb for GroupMaxSizeChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_unknown_8 = g.uint(32) as u32;
        let f_max_size = g.uint(32) as u32;
        Self { group_id: f_group_id, unknown_8: f_unknown_8, max_size: f_max_size }
    }
}

impl Arb for GuildInviteRespond {
    fn arb(g: &mut Gen) -> Self {
        let f_accepted = g.bool();
        Self { accepted: f_accepted }
    }
}

impl Arb for ICCommLeaveChannel {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        Self { channel_id: f_channel_id }
    }
}

impl Arb for ICCommChannelLeft {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        Self { channel_id: f_channel_id }
    }
}

impl Arb for ICCommSendMessageResult {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        let f_message_id = g.uint(32) as u32;
        let f_message_result = g.uint(4) as u8;
        Self { channel_id: f_channel_id, message_id: f_message_id, message_result: f_message_result }
    }
}

impl Arb for InstanceSetBusy {
    fn arb(g: &mut Gen) -> Self {
        let f_is_busy = g.bool();
        Self { is_busy: f_is_busy }
    }
}

impl Arb for PlaceItemAuctionBid {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_auction_id = g.uint(64);
        let f_bid_amount = g.uint(64);
        Self { item_id: f_item_id, auction_id: f_auction_id, bid_amount: f_bid_amount }
    }
}

impl Arb for MailItemDeprecationAlert {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_mail_ids = (0..n_count).map(|_| g.uint(64)).collect();
        Self { mail_ids: f_mail_ids }
    }
}

impl Arb for SetCurrentInputKeySet {
    fn arb(g: &mut Gen) -> Self {
        let f_key_set = g.uint(32) as u32;
        Self { key_set: f_key_set }
    }
}

impl Arb for MatchingEligibilityUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_eligibility_flags = g.uint(32) as u32;
        Self { eligibility_flags: f_eligibility_flags }
    }
}

impl Arb for MatchVoteSurrenderInitiate {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for PvpDeathmatchPoolUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_team1_lives_remaining = g.uint(32) as u32;
        let f_team2_lives_remaining = g.uint(32) as u32;
        Self { team1_lives_remaining: f_team1_lives_remaining, team2_lives_remaining: f_team2_lives_remaining }
    }
}

impl Arb for MatchingPvpInactivityAlert {
    fn arb(g: &mut Gen) -> Self {
        let f_remaining_time_ms = g.uint(32) as u32;
        Self { remaining_time_ms: f_remaining_time_ms }
    }
}

impl Arb for PvpMatchStateInit {
    fn arb(g: &mut Gen) -> Self {
        let f_my_team = g.uint(2) as u8;
        let f_state = g.uint(3) as u8;
        let f_elapsed_ms = g.uint(32) as u32;
        Self { my_team: f_my_team, state: f_state, elapsed_ms: f_elapsed_ms }
    }
}

impl Arb for PvpMatchFinished {
    fn arb(g: &mut Gen) -> Self {
        let f_winner = g.uint(2) as u8;
        let f_end_reason = g.uint(3) as u8;
        let f_team1_rating_delta = g.int(32) as i32;
        let f_team2_rating_delta = g.int(32) as i32;
        Self { winner: f_winner, end_reason: f_end_reason, team1_rating_delta: f_team1_rating_delta, team2_rating_delta: f_team2_rating_delta }
    }
}

impl Arb for PvpMatchStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_state = g.uint(3) as u8;
        let f_elapsed_ms = g.uint(32) as u32;
        Self { state: f_state, elapsed_ms: f_elapsed_ms }
    }
}

impl Arb for PvpRatingUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_rating = g.uint(32) as u32;
        let f_wins = g.uint(32) as u32;
        let f_losses = g.uint(32) as u32;
        let f_draws = g.uint(32) as u32;
        let f_rating_type = g.uint(3) as u8;
        Self { rating: f_rating, wins: f_wins, losses: f_losses, draws: f_draws, rating_type: f_rating_type }
    }
}

impl Arb for MatchVoteKickCanceled {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchVoteKickFailed {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchVoteKickResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(6) as u8;
        let f_cooldown_ms = g.uint(32) as u32;
        Self { result_code: f_result_code, cooldown_ms: f_cooldown_ms }
    }
}

impl Arb for MatchVoteKickSucceeded {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchVoteSurrenderEnd {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchVoteSurrenderBegin {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchVoteSurrenderResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(6) as u8;
        let f_cooldown_ms = g.uint(32) as u32;
        Self { result_code: f_result_code, cooldown_ms: f_cooldown_ms }
    }
}

impl Arb for MatchCastVoteSurrender {
    fn arb(g: &mut Gen) -> Self {
        let f_vote_yes = g.bool();
        Self { vote_yes: f_vote_yes }
    }
}

impl Arb for MatchingAverageWaitTimeUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let f_wait_time_ms = g.uint(32) as u32;
        Self { match_type: f_match_type, wait_time_ms: f_wait_time_ms }
    }
}

impl Arb for PetCustomizationFailed {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(4) as u8;
        let f_pet_type = g.uint(2) as u8;
        let f_pet_id = g.uint(32) as u32;
        let f_flair_slot_index = g.uint(16) as u16;
        let f_flair_id = g.uint(14) as u16;
        Self { result: f_result, pet_type: f_pet_type, pet_id: f_pet_id, flair_slot_index: f_flair_slot_index, flair_id: f_flair_id }
    }
}

impl Arb for PostItemAuction {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64);
        let f_min_bid = g.uint(64);
        let f_buyout_price = g.uint(64);
        Self { item_guid: f_item_guid, min_bid: f_min_bid, buyout_price: f_buyout_price }
    }
}

impl Arb for PublicEventBombDropped {
    fn arb(g: &mut Gen) -> Self {
        let f_bomb_or_unit_id = g.uint(32) as u32;
        let f_flag = g.bool();
        Self { bomb_or_unit_id: f_bomb_or_unit_id, flag: f_flag }
    }
}

impl Arb for PublicEventBombStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_carrier_unit_id = g.uint(32) as u32;
        let f_status = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, carrier_unit_id: f_carrier_unit_id, status: f_status }
    }
}

impl Arb for PublicEventObjectiveStartNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(15) as u16;
        Self { objective_id: f_objective_id }
    }
}

impl Arb for PublicEventRequestScoreboard {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_enable = g.bool();
        Self { public_event_id: f_public_event_id, enable: f_enable }
    }
}

impl Arb for ActivePublicEventState {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(32) as u32;
        let f_active = g.bool();
        Self { public_event_id: f_public_event_id, active: f_active }
    }
}

impl Arb for GenericMapNodeState {
    fn arb(g: &mut Gen) -> Self {
        let f_node_id = g.uint(14) as u16;
        let f_enabled = g.bool();
        Self { node_id: f_node_id, enabled: f_enabled }
    }
}

impl Arb for GenericMapNodeSelect {
    fn arb(g: &mut Gen) -> Self {
        let f_node_id = g.uint(14) as u16;
        Self { node_id: f_node_id }
    }
}

impl Arb for StoryPanelDialogHide {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for PlayerLevelUpBroadcastRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_level = g.uint(32) as u32;
        Self { level: f_level }
    }
}

impl Arb for RequestRewardRotationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_content_type = g.uint(32) as u32;
        Self { content_type: f_content_type }
    }
}

impl Arb for DestinationArrowUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_pos_x = g.f32();
        let f_pos_y = g.f32();
        let f_pos_z = g.f32();
        let f_distance_param = g.f32();
        Self { pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, distance_param: f_distance_param }
    }
}

impl Arb for SplineDestroy {
    fn arb(g: &mut Gen) -> Self {
        let f_spline_id = g.uint(32) as u32;
        Self { spline_id: f_spline_id }
    }
}

impl Arb for SplineKeepAliveQuery {
    fn arb(g: &mut Gen) -> Self {
        let f_spline_id = g.uint(32) as u32;
        Self { spline_id: f_spline_id }
    }
}

impl Arb for SummonVanityPet {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_spell4_base_id = g.uint(18) as u32;
        Self { pet_spell4_base_id: f_pet_spell4_base_id }
    }
}

impl Arb for WorldSessionResetTrigger {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MapTrackedUnitDisable {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for MapTrackedUnitUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_pos_x = g.f32();
        let f_pos_y = g.f32();
        let f_pos_z = g.f32();
        let f_tracking_slot_id = g.uint(15) as u16;
        Self { unit_id: f_unit_id, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, tracking_slot_id: f_tracking_slot_id }
    }
}

impl Arb for PlayerModifierRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_key_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, key_id: f_key_id }
    }
}

impl Arb for LootItemLootable {
    fn arb(g: &mut Gen) -> Self {
        let f_loot_id = g.uint(32) as u32;
        Self { loot_id: f_loot_id }
    }
}

impl Arb for UnitVisibility {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_hidden = g.bool();
        Self { unit_id: f_unit_id, hidden: f_hidden }
    }
}

impl Arb for PublicEventUnitDelta {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_target_id = g.uint(32) as u32;
        let f_op = g.uint(3) as u8;
        Self { unit_id: f_unit_id, target_id: f_target_id, op: f_op }
    }
}

impl Arb for UnitPvpFlagsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_pvp_flags = g.uint(3) as u8;
        Self { unit_id: f_unit_id, pvp_flags: f_pvp_flags }
    }
}

impl Arb for UnitLinkTargetUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_flag = g.bool();
        Self { unit_id: f_unit_id, target_unit_id: f_target_unit_id, flag: f_flag }
    }
}

impl Arb for PlayerModifierSet {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_key_id = g.uint(14) as u16;
        let f_value = g.f32();
        Self { unit_id: f_unit_id, key_id: f_key_id, value: f_value }
    }
}

impl Arb for CharacterEntitlementUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_entitlement_id = g.uint(14) as u16;
        let f_count = g.uint(32) as u32;
        Self { entitlement_id: f_entitlement_id, count: f_count }
    }
}

impl Arb for UnitIdListUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_bones = (0..n_count).map(|_| g.f32()).collect();
        Self { unit_id: f_unit_id, bones: f_bones }
    }
}

impl Arb for UnitGroupChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_group_id = g.uint(64);
        Self { unit_id: f_unit_id, group_id: f_group_id }
    }
}

impl Arb for UnitAuxiliaryValueUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_reward_state_index = g.int(32) as i32;
        Self { unit_id: f_unit_id, reward_state_index: f_reward_state_index }
    }
}

impl Arb for UnitTaggerUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_tagger_unit_id = g.uint(32) as u32;
        let f_tagger_group_id = g.uint(64);
        Self { unit_id: f_unit_id, tagger_unit_id: f_tagger_unit_id, tagger_group_id: f_tagger_group_id }
    }
}

impl Arb for UnitHealthCeiling {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_health_ceiling = g.uint(32) as u32;
        Self { unit_id: f_unit_id, health_ceiling: f_health_ceiling }
    }
}

impl Arb for UnitHealthFloor {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_health_floor = g.uint(32) as u32;
        Self { unit_id: f_unit_id, health_floor: f_health_floor }
    }
}

impl Arb for ZoneMapUpdateHexGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_overlay_id = g.uint(14) as u16;
        let f_hex_group_id = g.uint(21) as u32;
        let f_style_or_color = g.uint(32) as u32;
        let f_active = g.bool();
        Self { overlay_id: f_overlay_id, hex_group_id: f_hex_group_id, style_or_color: f_style_or_color, active: f_active }
    }
}

impl Arb for AccountSupportTicketResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.bool();
        Self { success: f_success }
    }
}
