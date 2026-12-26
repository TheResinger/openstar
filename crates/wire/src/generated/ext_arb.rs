// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::testutil::{Arb, Gen};
use super::ext_messages::*;
use super::ext_structs::*;
#[allow(unused_imports)]
use super::structs::*;

impl Arb for PveRatingEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_season = g.uint(8) as u8;
        let f_matching_map_id = g.uint(32) as u32;
        let f_is_solo = g.uint(32) as u32;
        let f_prime_level = g.uint(32) as u32;
        let f_rewarded_tier = g.uint(32) as u32;
        let f_completion_time_ms = g.uint(32) as u32;
        Self { season: f_season, matching_map_id: f_matching_map_id, is_solo: f_is_solo, prime_level: f_prime_level, rewarded_tier: f_rewarded_tier, completion_time_ms: f_completion_time_ms }
    }
}

impl Arb for PvpRatingEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_season = g.uint(8) as u8;
        let f_rating_type = g.uint(3) as u8;
        let f_rating = g.uint(32) as u32;
        let f_wins = g.uint(32) as u32;
        let f_losses = g.uint(32) as u32;
        let f_draws = g.uint(32) as u32;
        Self { season: f_season, rating_type: f_rating_type, rating: f_rating, wins: f_wins, losses: f_losses, draws: f_draws }
    }
}

impl Arb for CommodityOrderRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_order_id = g.uint(64);
        let f_item_id = g.uint(18) as u32;
        let f_count = g.uint(32) as u32;
        let f_price_per_unit = g.uint(64);
        let f_reserve_price_per_unit = g.uint(64);
        let f_is_buy = g.bool();
        let f_force_immediate = g.bool();
        let f_list_time_filetime = g.uint(64);
        let f_expiration_filetime = g.uint(64);
        Self { order_id: f_order_id, item_id: f_item_id, count: f_count, price_per_unit: f_price_per_unit, reserve_price_per_unit: f_reserve_price_per_unit, is_buy: f_is_buy, force_immediate: f_force_immediate, list_time_filetime: f_list_time_filetime, expiration_filetime: f_expiration_filetime }
    }
}

impl Arb for GuildIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_guild_id = g.uint(64);
        Self { realm_id: f_realm_id, guild_id: f_guild_id }
    }
}

impl Arb for VisualEffectInstance {
    fn arb(g: &mut Gen) -> Self {
        let f_instance_id = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_visual_effect_id = g.uint(17) as u32;
        let f_visual_effect_id_2 = g.uint(17) as u32;
        let f_spell4_visual_id = g.uint(17) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        let f_position = Vector3::arb(g);
        Self { instance_id: f_instance_id, unit_id: f_unit_id, visual_effect_id: f_visual_effect_id, visual_effect_id_2: f_visual_effect_id_2, spell4_visual_id: f_spell4_visual_id, unknown_14: f_unknown_14, position: f_position }
    }
}

impl Arb for AccountFriendCharacter {
    fn arb(g: &mut Gen) -> Self {
        let f_character_name = g.wstring();
        let f_identity = ItemCharacterIdentity::arb(g);
        let f_class_id = g.uint(14) as u16;
        let f_race_id = g.uint(14) as u16;
        let f_path_id = g.uint(32) as u32;
        let f_level = g.uint(32) as u32;
        let f_world_zone_id = g.uint(15) as u16;
        let f_faction_id = g.uint(14) as u16;
        Self { character_name: f_character_name, identity: f_identity, class_id: f_class_id, race_id: f_race_id, path_id: f_path_id, level: f_level, world_zone_id: f_world_zone_id, faction_id: f_faction_id }
    }
}

impl Arb for AccountFriendInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64);
        let f_invite_type = g.uint(2) as u8;
        let f_display_name = g.wstring();
        let f_note = g.wstring();
        let f_days_until_expired = g.f32();
        let f_flags = g.uint(32) as u32;
        Self { invite_uuid: f_invite_uuid, invite_type: f_invite_type, display_name: f_display_name, note: f_note, days_until_expired: f_days_until_expired, flags: f_flags }
    }
}

impl Arb for AccountFriendEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_friend_uuid = g.uint(64);
        let f_public_note = g.wstring();
        let f_last_online_days = g.f32();
        let f_private_note = g.wstring();
        let f_display_name = g.wstring();
        let f_presence_state = g.uint(3) as u8;
        let n_character_count = g.len(32);
        let f_characters = (0..n_character_count).map(|_| AccountFriendCharacter::arb(g)).collect();
        Self { account_key: f_account_key, friend_uuid: f_friend_uuid, public_note: f_public_note, last_online_days: f_last_online_days, private_note: f_private_note, display_name: f_display_name, presence_state: f_presence_state, characters: f_characters }
    }
}

impl Arb for AccountFriendLocationEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_friend_uuid = g.uint(64);
        let f_character = ItemCharacterIdentity::arb(g);
        let f_world_zone_id = g.uint(15) as u16;
        Self { friend_uuid: f_friend_uuid, character: f_character, world_zone_id: f_world_zone_id }
    }
}

impl Arb for GuildStandardPartGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_part_id = g.uint(14) as u16;
        let f_dye_ramp_1 = g.uint(14) as u16;
        let f_dye_ramp_2 = g.uint(14) as u16;
        let f_dye_ramp_3 = g.uint(14) as u16;
        Self { part_id: f_part_id, dye_ramp_1: f_dye_ramp_1, dye_ramp_2: f_dye_ramp_2, dye_ramp_3: f_dye_ramp_3 }
    }
}

impl Arb for GuildStandard {
    fn arb(g: &mut Gen) -> Self {
        let f_background_icon = GuildStandardPartGroup::arb(g);
        let f_foreground_icon = GuildStandardPartGroup::arb(g);
        let f_scan_lines = GuildStandardPartGroup::arb(g);
        Self { background_icon: f_background_icon, foreground_icon: f_foreground_icon, scan_lines: f_scan_lines }
    }
}

impl Arb for GuildCharterData {
    fn arb(g: &mut Gen) -> Self {
        let f_guild_type = g.uint(4) as u8;
        let f_name = g.wstring();
        let f_master_rank_name = g.wstring();
        let f_council_rank_name = g.wstring();
        let f_member_rank_name = g.wstring();
        let f_standard = GuildStandard::arb(g);
        let f_use_alternate_cost = g.bool();
        Self { guild_type: f_guild_type, name: f_name, master_rank_name: f_master_rank_name, council_rank_name: f_council_rank_name, member_rank_name: f_member_rank_name, standard: f_standard, use_alternate_cost: f_use_alternate_cost }
    }
}

impl Arb for GuildEventLogEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(64);
        let f_event_type = g.uint(17) as u32;
        let f_args_raw = g.byte_array::<32>();
        let f_elapsed_days = g.f32();
        Self { event_id: f_event_id, event_type: f_event_type, args_raw: f_args_raw, elapsed_days: f_elapsed_days }
    }
}

impl Arb for GuildRankData {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_permissions = g.uint(32) as u32;
        let f_bank_tab_permissions = g.uint(64);
        let f_bank_money_limit = g.uint(64);
        let f_bank_repair_limit = g.uint(64);
        Self { name: f_name, permissions: f_permissions, bank_tab_permissions: f_bank_tab_permissions, bank_money_limit: f_bank_money_limit, bank_repair_limit: f_bank_repair_limit }
    }
}

impl Arb for GuildPerkRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_perk_id = g.uint(14) as u16;
        let f_remaining_days = g.f32();
        Self { perk_id: f_perk_id, remaining_days: f_remaining_days }
    }
}

impl Arb for GuildPvpStats {
    fn arb(g: &mut Gen) -> Self {
        let f_wins = g.uint(32) as u32;
        let f_losses = g.uint(32) as u32;
        let f_draws = g.uint(32) as u32;
        let f_rating = g.uint(32) as u32;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        Self { wins: f_wins, losses: f_losses, draws: f_draws, rating: f_rating, unknown_10: f_unknown_10, unknown_14: f_unknown_14 }
    }
}

impl Arb for GuildInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_guild_id = g.uint(64);
        let f_name = g.wstring();
        let f_flags = g.uint(32) as u32;
        let f_guild_type = g.uint(4) as u8;
        let f_ranks = core::array::from_fn(|_| GuildRankData::arb(g));
        let f_standard = GuildStandard::arb(g);
        let f_member_count = g.uint(32) as u32;
        let f_online_member_count = g.uint(32) as u32;
        let f_influence = g.uint(32) as u32;
        let f_bonus_influence_remaining = g.uint(32) as u32;
        let f_bank_money = g.uint(64);
        let f_war_coins = g.uint(32) as u32;
        let f_bank_tab_count = g.uint(32) as u32;
        let f_bank_tab_names = core::array::from_fn(|_| g.wstring());
        let f_unlocked_perks_bitmap = g.byte_array::<16>();
        let n_active_perk_count = g.len(32);
        let f_active_perks = (0..n_active_perk_count).map(|_| GuildPerkRecord::arb(g)).collect();
        let f_message_of_the_day = g.wstring();
        let f_info_message = g.wstring();
        let f_queue_state = g.uint(3) as u8;
        let f_pvp_stats = GuildPvpStats::arb(g);
        let f_creation_offset_days = g.f32();
        Self { guild_id: f_guild_id, name: f_name, flags: f_flags, guild_type: f_guild_type, ranks: f_ranks, standard: f_standard, member_count: f_member_count, online_member_count: f_online_member_count, influence: f_influence, bonus_influence_remaining: f_bonus_influence_remaining, bank_money: f_bank_money, war_coins: f_war_coins, bank_tab_count: f_bank_tab_count, bank_tab_names: f_bank_tab_names, unlocked_perks_bitmap: f_unlocked_perks_bitmap, active_perks: f_active_perks, message_of_the_day: f_message_of_the_day, info_message: f_info_message, queue_state: f_queue_state, pvp_stats: f_pvp_stats, creation_offset_days: f_creation_offset_days }
    }
}

impl Arb for GuildMemberEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_identity = ItemCharacterIdentity::arb(g);
        let f_rank_index = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_gender = g.uint(2) as u8;
        let f_class_id = g.uint(32) as u32;
        let f_path_id = g.uint(32) as u32;
        let f_level = g.uint(32) as u32;
        let f_last_online_days = g.f32();
        let f_pvp_wins = g.uint(32) as u32;
        let f_pvp_losses = g.uint(32) as u32;
        let f_pvp_draws = g.uint(32) as u32;
        let f_note = g.wstring();
        let f_member_flags = g.uint(32) as u32;
        let f_community_reserved_plot_index = g.uint(32) as u32;
        Self { identity: f_identity, rank_index: f_rank_index, name: f_name, gender: f_gender, class_id: f_class_id, path_id: f_path_id, level: f_level, last_online_days: f_last_online_days, pvp_wins: f_pvp_wins, pvp_losses: f_pvp_losses, pvp_draws: f_pvp_draws, note: f_note, member_flags: f_member_flags, community_reserved_plot_index: f_community_reserved_plot_index }
    }
}

impl Arb for GuildBankWithdrawLimits {
    fn arb(g: &mut Gen) -> Self {
        let f_money_withdrawn_today = g.uint(64);
        let f_tab_items_withdrawn_today = core::array::from_fn(|_| g.uint(32) as u32);
        let f_repair_money_used_today = g.uint(64);
        Self { money_withdrawn_today: f_money_withdrawn_today, tab_items_withdrawn_today: f_tab_items_withdrawn_today, repair_money_used_today: f_repair_money_used_today }
    }
}

impl Arb for GuildIdEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_guild_id = g.uint(64);
        Self { guild_id: f_guild_id }
    }
}

impl Arb for ItemAuctionRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_auction_id = g.uint(64);
        let f_owner_character_id = g.uint(64);
        let f_min_bid = g.uint(64);
        let f_buyout_price = g.uint(64);
        let f_current_bid = g.uint(64);
        let f_top_bidder_character_id = g.uint(64);
        let f_time_remaining_sec = g.uint(64);
        let f_item_id = g.uint(18) as u32;
        let f_stack_count = g.uint(32) as u32;
        let f_schematic_id = g.uint(18) as u32;
        let n_microchip_count = g.len(3);
        let f_microchips = (0..n_microchip_count).map(|_| g.uint(32) as u32).collect();
        let f_random_stat_data = g.uint(64);
        let f_rune_socket_types = g.uint(32) as u32;
        let f_dye_data = g.uint(64);
        let f_unknown_68 = g.uint(32) as u32;
        Self { auction_id: f_auction_id, owner_character_id: f_owner_character_id, min_bid: f_min_bid, buyout_price: f_buyout_price, current_bid: f_current_bid, top_bidder_character_id: f_top_bidder_character_id, time_remaining_sec: f_time_remaining_sec, item_id: f_item_id, stack_count: f_stack_count, schematic_id: f_schematic_id, microchips: f_microchips, random_stat_data: f_random_stat_data, rune_socket_types: f_rune_socket_types, dye_data: f_dye_data, unknown_68: f_unknown_68 }
    }
}

impl Arb for KeyBindingEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_action_id = g.uint(14) as u16;
        let f_slot0_device = g.uint(32) as u32;
        let f_slot1_device = g.uint(32) as u32;
        let f_slot2_device = g.uint(32) as u32;
        let f_slot0_code = g.uint(32) as u32;
        let f_slot1_code = g.uint(32) as u32;
        let f_slot2_code = g.uint(32) as u32;
        let f_slot0_modifiers = g.uint(32) as u32;
        let f_slot1_modifiers = g.uint(32) as u32;
        let f_slot2_modifiers = g.uint(32) as u32;
        let f_reserved_28 = g.uint(32) as u32;
        let f_reserved_2c = g.uint(32) as u32;
        let f_reserved_30 = g.uint(32) as u32;
        Self { action_id: f_action_id, slot0_device: f_slot0_device, slot1_device: f_slot1_device, slot2_device: f_slot2_device, slot0_code: f_slot0_code, slot1_code: f_slot1_code, slot2_code: f_slot2_code, slot0_modifiers: f_slot0_modifiers, slot1_modifiers: f_slot1_modifiers, slot2_modifiers: f_slot2_modifiers, reserved_28: f_reserved_28, reserved_2c: f_reserved_2c, reserved_30: f_reserved_30 }
    }
}

impl Arb for LeaderboardTeamMember {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_class_id = g.uint(5) as u8;
        Self { name: f_name, class_id: f_class_id }
    }
}

impl Arb for PveLeaderboardEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64);
        let f_class_id = g.uint(5) as u8;
        let f_matching_map_id = g.uint(32) as u32;
        let f_prime_level = g.uint(32) as u32;
        let f_rewarded_tier = g.uint(32) as u32;
        let f_completion_time_ms = g.uint(32) as u32;
        let f_rank = g.uint(32) as u32;
        let f_last_rank = g.uint(32) as u32;
        let f_name = g.wstring();
        let n_team_member_count = g.len(32);
        let f_team_members = (0..n_team_member_count).map(|_| LeaderboardTeamMember::arb(g)).collect();
        Self { character_id: f_character_id, class_id: f_class_id, matching_map_id: f_matching_map_id, prime_level: f_prime_level, rewarded_tier: f_rewarded_tier, completion_time_ms: f_completion_time_ms, rank: f_rank, last_rank: f_last_rank, name: f_name, team_members: f_team_members }
    }
}

impl Arb for PvpLeaderboardEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64);
        let f_class_id = g.uint(5) as u8;
        let f_rating = g.uint(32) as u32;
        let f_rank = g.uint(32) as u32;
        let f_last_rank = g.uint(32) as u32;
        let f_name = g.wstring();
        let n_team_member_count = g.len(32);
        let f_team_members = (0..n_team_member_count).map(|_| LeaderboardTeamMember::arb(g)).collect();
        Self { character_id: f_character_id, class_id: f_class_id, rating: f_rating, rank: f_rank, last_rank: f_last_rank, name: f_name, team_members: f_team_members }
    }
}

impl Arb for PvpKillPlayer {
    fn arb(g: &mut Gen) -> Self {
        let f_character = ItemCharacterIdentity::arb(g);
        let f_class_id = g.uint(5) as u8;
        Self { character: f_character, class_id: f_class_id }
    }
}

impl Arb for PvpKillCreature {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_creature_id = g.uint(18) as u32;
        Self { unit_id: f_unit_id, creature_id: f_creature_id }
    }
}

impl Arb for PvpKillEnvironment {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.bool();
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for PvpKillParticipantBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(3) {
            0 => Self::Player(PvpKillPlayer::arb(g)),
            1 => Self::Creature(PvpKillCreature::arb(g)),
            _ => Self::Environment(PvpKillEnvironment::arb(g)),
        }
    }
}

impl Arb for PvpKillParticipant {
    fn arb(g: &mut Gen) -> Self {
        let f_body = PvpKillParticipantBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for MatchQueueDebugEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_character = ItemCharacterIdentity::arb(g);
        let f_name = g.wstring();
        let f_faction_id = g.uint(14) as u16;
        let f_race_id = g.uint(14) as u16;
        let f_class_id = g.uint(14) as u16;
        let f_gender = g.uint(2) as u8;
        let f_level = g.uint(32) as u32;
        let f_path_id = g.uint(3) as u8;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_34 = g.bool();
        let f_unknown_38 = g.uint(32) as u32;
        let f_unknown_3c = g.uint(32) as u32;
        let f_unknown_40 = core::array::from_fn(|_| GroupMemberShortStat::arb(g));
        let n_prime_count = g.len(32);
        let f_prime_levels = (0..n_prime_count).map(|_| GroupPrimeLevel::arb(g)).collect();
        Self { character: f_character, name: f_name, faction_id: f_faction_id, race_id: f_race_id, class_id: f_class_id, gender: f_gender, level: f_level, path_id: f_path_id, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38, unknown_3c: f_unknown_3c, unknown_40: f_unknown_40, prime_levels: f_prime_levels }
    }
}

impl Arb for RaidLockoutEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_saved_instance_id = g.uint(64);
        let f_world_id = g.uint(15) as u16;
        let f_expire_filetime = g.uint(64);
        let f_days_from_now = g.f32();
        let f_prime_level = g.uint(32) as u32;
        Self { saved_instance_id: f_saved_instance_id, world_id: f_world_id, expire_filetime: f_expire_filetime, days_from_now: f_days_from_now, prime_level: f_prime_level }
    }
}

impl Arb for GenericMapNodeEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_node_id = g.uint(14) as u16;
        let f_enabled = g.bool();
        Self { node_id: f_node_id, enabled: f_enabled }
    }
}

impl Arb for RewardRotationGrant {
    fn arb(g: &mut Gen) -> Self {
        let f_content_type = g.uint(3) as u8;
        let f_content_id = g.uint(32) as u32;
        let f_reward_id = g.uint(32) as u32;
        let f_reward_kind = g.uint(8) as u8;
        let f_granted_flags = g.uint(32) as u32;
        Self { content_type: f_content_type, content_id: f_content_id, reward_id: f_reward_id, reward_kind: f_reward_kind, granted_flags: f_granted_flags }
    }
}

impl Arb for RewardRotationEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_entry_id = g.uint(32) as u32;
        let f_content_id = g.uint(14) as u16;
        let f_days_remaining = g.f32();
        let f_reward_kind = g.uint(8) as u8;
        let f_reward_id = g.uint(32) as u32;
        Self { entry_id: f_entry_id, content_id: f_content_id, days_remaining: f_days_remaining, reward_kind: f_reward_kind, reward_id: f_reward_id }
    }
}

impl Arb for AuctionFilterPropertyValue {
    fn arb(g: &mut Gen) -> Self {
        let f_property_id = g.uint(8) as u8;
        let f_value = g.f32();
        Self { property_id: f_property_id, value: f_value }
    }
}

impl Arb for AuctionFilterU32Range {
    fn arb(g: &mut Gen) -> Self {
        let f_min_val = g.uint(32) as u32;
        let f_max_val = g.uint(32) as u32;
        Self { min_val: f_min_val, max_val: f_max_val }
    }
}

impl Arb for AuctionFilterQualityRange {
    fn arb(g: &mut Gen) -> Self {
        let f_min_quality = g.uint(4) as u8;
        let f_max_quality = g.uint(4) as u8;
        Self { min_quality: f_min_quality, max_quality: f_max_quality }
    }
}

impl Arb for AuctionFilterRuneSlot {
    fn arb(g: &mut Gen) -> Self {
        let f_microchip_type = g.uint(5) as u8;
        let f_min_slots = g.uint(32) as u32;
        Self { microchip_type: f_microchip_type, min_slots: f_min_slots }
    }
}

impl Arb for AuctionFilterBuyoutMax {
    fn arb(g: &mut Gen) -> Self {
        let f_max_buyout = g.uint(64);
        Self { max_buyout: f_max_buyout }
    }
}

impl Arb for AuctionFilterEquippableBy {
    fn arb(g: &mut Gen) -> Self {
        let f_race_id = g.uint(14) as u16;
        let f_class_id = g.uint(14) as u16;
        let f_faction_id = g.uint(14) as u16;
        let f_max_level = g.uint(32) as u32;
        Self { race_id: f_race_id, class_id: f_class_id, faction_id: f_faction_id, max_level: f_max_level }
    }
}

impl Arb for AuctionSearchFilterBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(7) {
            0 => Self::PropertyMin(AuctionFilterPropertyValue::arb(g)),
            1 => Self::PropertyMax(AuctionFilterPropertyValue::arb(g)),
            2 => Self::Level(AuctionFilterU32Range::arb(g)),
            3 => Self::Quality(AuctionFilterQualityRange::arb(g)),
            4 => Self::RuneSlot(AuctionFilterRuneSlot::arb(g)),
            5 => Self::BuyoutMax(AuctionFilterBuyoutMax::arb(g)),
            _ => Self::EquippableBy(AuctionFilterEquippableBy::arb(g)),
        }
    }
}

impl Arb for AuctionSearchFilter {
    fn arb(g: &mut Gen) -> Self {
        let f_body = AuctionSearchFilterBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for Quaternion {
    fn arb(g: &mut Gen) -> Self {
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_w = g.f32();
        Self { x: f_x, y: f_y, z: f_z, w: f_w }
    }
}

impl Arb for SplineNodeInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_frame_time = g.f32();
        let f_position = Vector3::arb(g);
        let f_facing = Quaternion::arb(g);
        let f_fovy = g.f32();
        let f_event_id = g.uint(32) as u32;
        Self { frame_time: f_frame_time, position: f_position, facing: f_facing, fovy: f_fovy, event_id: f_event_id }
    }
}

impl Arb for PublicEventUnitRef {
    fn arb(g: &mut Gen) -> Self {
        let f_target_id = g.uint(32) as u32;
        let f_ref_type = g.uint(3) as u8;
        Self { target_id: f_target_id, ref_type: f_ref_type }
    }
}

impl Arb for StatExperienceEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_kind = g.uint(3) as u8;
        let f_target_id = g.uint(18) as u32;
        let f_sub_id = g.uint(32) as u32;
        let f_amount = g.f32();
        Self { kind: f_kind, target_id: f_target_id, sub_id: f_sub_id, amount: f_amount }
    }
}

impl Arb for WarPartyBossTokenEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_count = g.uint(32) as u32;
        Self { item_id: f_item_id, count: f_count }
    }
}

impl Arb for WarPartyTeamMatchResult {
    fn arb(g: &mut Gen) -> Self {
        let f_rating = g.uint(32) as u32;
        let f_repair_cost = g.uint(32) as u32;
        let f_destroyed_plugs = g.uint(32) as u32;
        let f_war_coins_earned = g.uint(32) as u32;
        Self { rating: f_rating, repair_cost: f_repair_cost, destroyed_plugs: f_destroyed_plugs, war_coins_earned: f_war_coins_earned }
    }
}

impl Arb for WarplotPlugStateEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_plug_index = g.uint(8) as u8;
        let f_current_health = g.uint(32) as u32;
        let f_max_health = g.uint(32) as u32;
        let f_upgrade_tier = g.uint(2) as u8;
        Self { plug_index: f_plug_index, current_health: f_current_health, max_health: f_max_health, upgrade_tier: f_upgrade_tier }
    }
}

impl Arb for WhoFilterLevelRange {
    fn arb(g: &mut Gen) -> Self {
        let f_min_level = g.uint(32) as u32;
        let f_max_level_exclusive = g.uint(32) as u32;
        Self { min_level: f_min_level, max_level_exclusive: f_max_level_exclusive }
    }
}

impl Arb for WhoFilterId14 {
    fn arb(g: &mut Gen) -> Self {
        let f_id = g.uint(14) as u16;
        Self { id: f_id }
    }
}

impl Arb for WhoFilterPath {
    fn arb(g: &mut Gen) -> Self {
        let f_path_id = g.uint(3) as u8;
        Self { path_id: f_path_id }
    }
}

impl Arb for WhoFilterZone {
    fn arb(g: &mut Gen) -> Self {
        let f_world_zone_id = g.uint(15) as u16;
        Self { world_zone_id: f_world_zone_id }
    }
}

impl Arb for WhoFilterString {
    fn arb(g: &mut Gen) -> Self {
        let f_pattern = g.wstring();
        Self { pattern: f_pattern }
    }
}

impl Arb for WhoFilterFreeText {
    fn arb(g: &mut Gen) -> Self {
        let f_text = g.wstring();
        let f_race_id = g.uint(14) as u16;
        let f_path_id = g.uint(3) as u8;
        let f_class_id = g.uint(14) as u16;
        let f_world_zone_id = g.uint(15) as u16;
        let f_world_zone_alt_id = g.uint(14) as u16;
        Self { text: f_text, race_id: f_race_id, path_id: f_path_id, class_id: f_class_id, world_zone_id: f_world_zone_id, world_zone_alt_id: f_world_zone_alt_id }
    }
}

impl Arb for WhoFilterBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(9) {
            0 => Self::Level(WhoFilterLevelRange::arb(g)),
            1 => Self::Race(WhoFilterId14::arb(g)),
            2 => Self::Path(WhoFilterPath::arb(g)),
            3 => Self::Class(WhoFilterId14::arb(g)),
            4 => Self::Zone(WhoFilterZone::arb(g)),
            5 => Self::Guild(WhoFilterString::arb(g)),
            6 => Self::Player(WhoFilterString::arb(g)),
            7 => Self::FreeText(WhoFilterFreeText::arb(g)),
            _ => Self::Faction(WhoFilterId14::arb(g)),
        }
    }
}

impl Arb for WhoFilter {
    fn arb(g: &mut Gen) -> Self {
        let f_body = WhoFilterBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for WhoResponseEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_guild_or_unused_08 = g.wstring();
        let f_level = g.uint(32) as u32;
        let f_race_id = g.uint(5) as u8;
        let f_class_id = g.uint(5) as u8;
        let f_gender = g.uint(2) as u8;
        let f_faction_id = g.uint(14) as u16;
        let f_path_id = g.uint(3) as u8;
        let f_world_zone_id = g.uint(15) as u16;
        Self { name: f_name, guild_or_unused_08: f_guild_or_unused_08, level: f_level, race_id: f_race_id, class_id: f_class_id, gender: f_gender, faction_id: f_faction_id, path_id: f_path_id, world_zone_id: f_world_zone_id }
    }
}

impl Arb for AccountEntitlement {
    fn arb(g: &mut Gen) -> Self {
        let f_entitlement_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        Self { entitlement_id: f_entitlement_id, count: f_count }
    }
}

impl Arb for AccountItemCooldown {
    fn arb(g: &mut Gen) -> Self {
        let f_cooldown_group_id = g.uint(32) as u32;
        let f_remaining_seconds = g.uint(32) as u32;
        Self { cooldown_group_id: f_cooldown_group_id, remaining_seconds: f_remaining_seconds }
    }
}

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

impl Arb for LootMasterAssign {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_unit_id = g.uint(32) as u32;
        let f_loot_id = g.uint(32) as u32;
        let f_target = ItemCharacterIdentity::arb(g);
        Self { owner_unit_id: f_owner_unit_id, loot_id: f_loot_id, target: f_target }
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

impl Arb for ElderPointsLimitReached {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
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
        let f_hide_left = g.bool();
        let f_hide_right = g.bool();
        let f_hide_back = g.bool();
        let f_display_near = g.bool();
        Self { hide_left: f_hide_left, hide_right: f_hide_right, hide_back: f_hide_back, display_near: f_display_near }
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

impl Arb for PublicEventObjectiveRegionUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(32) as u32;
        let f_op = g.uint(3) as u8;
        let f_region = PublicEventRegionPair::arb(g);
        Self { objective_id: f_objective_id, op: f_op, region: f_region }
    }
}

impl Arb for PublicEventTeamChange {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_team_id = g.uint(14) as u16;
        Self { public_event_id: f_public_event_id, team_id: f_team_id }
    }
}

impl Arb for PveRatingUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| PveRatingEntry::arb(g)).collect();
        Self { entries: f_entries }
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

impl Arb for PvpRatingSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| PvpRatingEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for RapidTransportRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_taxi_node_id = g.uint(14) as u16;
        let f_client_cast_id = g.uint(32) as u32;
        Self { taxi_node_id: f_taxi_node_id, client_cast_id: f_client_cast_id }
    }
}

impl Arb for CommitCharacterCustomization {
    fn arb(g: &mut Gen) -> Self {
        let f_race_id = g.uint(5) as u8;
        let f_gender = g.uint(2) as u8;
        let n_slider_count = g.len(32);
        let f_custom_labels = (0..n_slider_count).map(|_| g.uint(32) as u32).collect();
        let f_custom_values = (0..n_slider_count).map(|_| g.uint(32) as u32).collect();
        let n_bone_count = g.len(32);
        let f_bones = (0..n_bone_count).map(|_| g.f32()).collect();
        let f_use_service_tokens = g.bool();
        Self { race_id: f_race_id, gender: f_gender, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones, use_service_tokens: f_use_service_tokens }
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

impl Arb for Sprint {
    fn arb(g: &mut Gen) -> Self {
        let f_sprinting = g.bool();
        Self { sprinting: f_sprinting }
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

impl Arb for PlayerPrimeLevels {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| GroupPrimeLevel::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for ChatChannelJoinRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_type = g.uint(14) as u16;
        let f_channel_name = g.wstring();
        let f_password = g.wstring();
        let f_options = g.uint(32) as u32;
        Self { channel_type: f_channel_type, channel_name: f_channel_name, password: f_password, options: f_options }
    }
}

impl Arb for ChatChannelKick {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_target_name = g.wstring();
        Self { channel: f_channel, target_name: f_target_name }
    }
}

impl Arb for ChatChannelLeave {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        Self { channel: f_channel }
    }
}

impl Arb for ChatChannelSetModerator {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_target_name = g.wstring();
        let f_moderator = g.bool();
        Self { channel: f_channel, target_name: f_target_name, moderator: f_moderator }
    }
}

impl Arb for ChatChannelSetMute {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_target_name = g.wstring();
        let f_mute = g.bool();
        Self { channel: f_channel, target_name: f_target_name, mute: f_mute }
    }
}

impl Arb for ChatChannelPassOwner {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_target_name = g.wstring();
        Self { channel: f_channel, target_name: f_target_name }
    }
}

impl Arb for ChatChannelSetPassword {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_password = g.wstring();
        Self { channel: f_channel, password: f_password }
    }
}

impl Arb for ChatChannelRequestMembers {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        Self { channel: f_channel }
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

impl Arb for ClientDiagnosticReport {
    fn arb(g: &mut Gen) -> Self {
        let f_category = g.uint(6) as u8;
        let f_subcategory = g.uint(10) as u16;
        let f_value_08 = g.uint(64);
        let f_value_10 = g.uint(64);
        let f_value_18 = g.uint(64);
        let f_value_20 = g.uint(64);
        let f_value_28 = g.uint(64);
        let f_value_30 = g.uint(64);
        let f_message = g.wstring();
        Self { category: f_category, subcategory: f_subcategory, value_08: f_value_08, value_10: f_value_10, value_18: f_value_18, value_20: f_value_20, value_28: f_value_28, value_30: f_value_30, message: f_message }
    }
}

impl Arb for ClientRenderProfilerStats {
    fn arb(g: &mut Gen) -> Self {
        let f_metrics = core::array::from_fn(|_| g.f32());
        Self { metrics: f_metrics }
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

impl Arb for CommodityOrderFilledPartial {
    fn arb(g: &mut Gen) -> Self {
        let f_order = CommodityOrderRecord::arb(g);
        let f_filled_count = g.uint(32) as u32;
        Self { order: f_order, filled_count: f_filled_count }
    }
}

impl Arb for CommodityOrderRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_order = CommodityOrderRecord::arb(g);
        let f_event_type = g.uint(32) as u32;
        Self { order: f_order, event_type: f_event_type }
    }
}

impl Arb for CommodityInfoResults {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_buy_order_count = g.uint(32) as u32;
        let f_top_buy_prices_raw = g.byte_array::<24>();
        let f_sell_order_count = g.uint(32) as u32;
        let f_top_sell_prices_raw = g.byte_array::<24>();
        let n_order_count = g.len(32);
        let f_orders = (0..n_order_count).map(|_| CommodityOrderRecord::arb(g)).collect();
        Self { item_id: f_item_id, buy_order_count: f_buy_order_count, top_buy_prices_raw: f_top_buy_prices_raw, sell_order_count: f_sell_order_count, top_sell_prices_raw: f_top_sell_prices_raw, orders: f_orders }
    }
}

impl Arb for CommunityRenameResult {
    fn arb(g: &mut Gen) -> Self {
        let f_community = GuildIdentity::arb(g);
        let f_result_code = g.uint(7) as u8;
        Self { community: f_community, result_code: f_result_code }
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

impl Arb for UnitVisualEffects {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_effects = (0..n_count).map(|_| VisualEffectInstance::arb(g)).collect();
        Self { effects: f_effects }
    }
}

impl Arb for UnitVisualEffect {
    fn arb(g: &mut Gen) -> Self {
        let f_effect = VisualEffectInstance::arb(g);
        Self { effect: f_effect }
    }
}

impl Arb for UnitVisualGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_spell4_visual_group_id = g.uint(16) as u16;
        let f_unknown_08 = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_instance_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { unit_id: f_unit_id, spell4_visual_group_id: f_spell4_visual_group_id, unknown_08: f_unknown_08, instance_ids: f_instance_ids }
    }
}

impl Arb for CancelCREDDOrder {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(14) as u16;
        let f_unknown_8 = g.uint(64);
        let f_order_id = g.uint(64);
        Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, order_id: f_order_id }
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
        let f_survey_id = g.uint(14) as u16;
        let f_object_id = g.uint(32) as u32;
        Self { survey_id: f_survey_id, object_id: f_object_id }
    }
}

impl Arb for CustomerSurveySendResult {
    fn arb(g: &mut Gen) -> Self {
        let f_survey_type = g.uint(14) as u16;
        let f_survey_id = g.uint(32) as u32;
        let f_ratings = g.byte_array::<4>();
        let f_comment = g.wstring();
        Self { survey_type: f_survey_type, survey_id: f_survey_id, ratings: f_ratings, comment: f_comment }
    }
}

impl Arb for FriendshipAccountAddByEmail {
    fn arb(g: &mut Gen) -> Self {
        let f_email = g.wstring();
        let f_note = g.wstring();
        Self { email: f_email, note: f_note }
    }
}

impl Arb for FriendshipAccountAddByUpgrade {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        let f_note = g.wstring();
        Self { target: f_target, note: f_note }
    }
}

impl Arb for FriendshipAccountCharacterOnlineUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_presence_state = g.uint(3) as u8;
        let n_character_count = g.len(32);
        let f_characters = (0..n_character_count).map(|_| AccountFriendCharacter::arb(g)).collect();
        Self { account_key: f_account_key, presence_state: f_presence_state, characters: f_characters }
    }
}

impl Arb for FriendshipAccountCharacterOffline {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_character = ItemCharacterIdentity::arb(g);
        Self { account_key: f_account_key, character: f_character }
    }
}

impl Arb for FriendshipSetPublicDisplayName {
    fn arb(g: &mut Gen) -> Self {
        let f_display_name = g.wstring();
        Self { display_name: f_display_name }
    }
}

impl Arb for FriendshipAccountDisplayNameUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_display_name = g.wstring();
        Self { account_key: f_account_key, display_name: f_display_name }
    }
}

impl Arb for FriendshipAccountSetPrivateData {
    fn arb(g: &mut Gen) -> Self {
        let f_friend_uuid = g.uint(64);
        let f_data_type = g.uint(32) as u32;
        let f_private_note = g.wstring();
        Self { friend_uuid: f_friend_uuid, data_type: f_data_type, private_note: f_private_note }
    }
}

impl Arb for FriendshipSetIgnoreStrangerInvites {
    fn arb(g: &mut Gen) -> Self {
        let f_ignore_strangers = g.bool();
        Self { ignore_strangers: f_ignore_strangers }
    }
}

impl Arb for FriendshipAccountInvitesSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_invites = (0..n_count).map(|_| AccountFriendInvite::arb(g)).collect();
        Self { unknown_0: f_unknown_0, invites: f_invites }
    }
}

impl Arb for FriendshipAccountInviteRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_reason_or_unused = g.uint(32) as u32;
        let f_invite_uuid = g.uint(64);
        Self { reason_or_unused: f_reason_or_unused, invite_uuid: f_invite_uuid }
    }
}

impl Arb for FriendshipAccountInviteRespond {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64);
        let f_accept = g.bool();
        Self { invite_uuid: f_invite_uuid, accept: f_accept }
    }
}

impl Arb for FriendshipAccountInviteMarkSeen {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64);
        Self { invite_uuid: f_invite_uuid }
    }
}

impl Arb for FriendshipAccountFriendsSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_friends = (0..n_count).map(|_| AccountFriendEntry::arb(g)).collect();
        Self { friends: f_friends }
    }
}

impl Arb for FriendshipAccountLocationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(16);
        let f_locations = (0..n_count).map(|_| AccountFriendLocationEntry::arb(g)).collect();
        Self { locations: f_locations }
    }
}

impl Arb for FriendshipAccountPersonalFlagsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_flags = g.uint(32) as u32;
        Self { flags: f_flags }
    }
}

impl Arb for FriendshipAccountPersonalStatusSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_public_note = g.wstring();
        let f_display_name = g.wstring();
        let f_presence_state = g.uint(3) as u8;
        let f_ignore_stranger_invites = g.bool();
        Self { public_note: f_public_note, display_name: f_display_name, presence_state: f_presence_state, ignore_stranger_invites: f_ignore_stranger_invites }
    }
}

impl Arb for FriendshipSetAccountPresenceState {
    fn arb(g: &mut Gen) -> Self {
        let f_presence_state = g.uint(3) as u8;
        Self { presence_state: f_presence_state }
    }
}

impl Arb for FriendshipAccountPresenceUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_presence_state = g.uint(3) as u8;
        Self { account_key: f_account_key, presence_state: f_presence_state }
    }
}

impl Arb for FriendshipSetPublicNote {
    fn arb(g: &mut Gen) -> Self {
        let f_public_note = g.wstring();
        Self { public_note: f_public_note }
    }
}

impl Arb for FriendshipAccountPublicNoteUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_public_note = g.wstring();
        Self { account_key: f_account_key, public_note: f_public_note }
    }
}

impl Arb for FriendshipAccountPrivateNoteUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_friend_uuid = g.uint(64);
        let f_private_note = g.wstring();
        Self { friend_uuid: f_friend_uuid, private_note: f_private_note }
    }
}

impl Arb for FriendshipAccountRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_friend_uuid = g.uint(64);
        Self { friend_uuid: f_friend_uuid }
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

impl Arb for FriendshipAccountCharacterLevelUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_account_key = g.uint(32) as u32;
        let f_character = ItemCharacterIdentity::arb(g);
        let f_level = g.uint(8) as u8;
        Self { account_key: f_account_key, character: f_character, level: f_level }
    }
}

impl Arb for FriendshipSetAutoResponseMessages {
    fn arb(g: &mut Gen) -> Self {
        let f_away_message = g.wstring();
        let f_busy_message = g.wstring();
        Self { away_message: f_away_message, busy_message: f_busy_message }
    }
}

impl Arb for FriendshipGetLocationsRequest {
    fn arb(g: &mut Gen) -> Self {
        let n_character_count = g.len(8);
        let f_characters = (0..n_character_count).map(|_| ItemCharacterIdentity::arb(g)).collect();
        let n_account_count = g.len(8);
        let f_account_friend_uuids = (0..n_account_count).map(|_| g.uint(64)).collect();
        Self { characters: f_characters, account_friend_uuids: f_account_friend_uuids }
    }
}

impl Arb for FriendshipLocationsResponse {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(8);
        let f_friendship_uuids = (0..n_count).map(|_| g.uint(64)).collect();
        let f_world_zone_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { friendship_uuids: f_friendship_uuids, world_zone_ids: f_world_zone_ids }
    }
}

impl Arb for FriendshipCharacterLevelUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_character = ItemCharacterIdentity::arb(g);
        let f_level = g.uint(32) as u32;
        Self { character: f_character, level: f_level }
    }
}

impl Arb for FriendshipSetNoteByIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        let f_note = g.wstring();
        Self { target: f_target, note: f_note }
    }
}

impl Arb for FriendshipSetNoteByName {
    fn arb(g: &mut Gen) -> Self {
        let f_character_name = g.wstring();
        let f_realm_name = g.wstring();
        let f_note = g.wstring();
        Self { character_name: f_character_name, realm_name: f_realm_name, note: f_note }
    }
}

impl Arb for FriendshipNoteUpdated {
    fn arb(g: &mut Gen) -> Self {
        let f_friendship_uuid = g.uint(64);
        let f_note = g.wstring();
        Self { friendship_uuid: f_friendship_uuid, note: f_note }
    }
}

impl Arb for FriendshipTypeUpdated {
    fn arb(g: &mut Gen) -> Self {
        let f_friendship_uuid = g.uint(64);
        let f_friendship_type = g.uint(4) as u8;
        Self { friendship_uuid: f_friendship_uuid, friendship_type: f_friendship_type }
    }
}

impl Arb for ServerConsoleCommand {
    fn arb(g: &mut Gen) -> Self {
        let f_command = g.wstring();
        Self { command: f_command }
    }
}

impl Arb for RequestCommodityInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        Self { item_id: f_item_id }
    }
}

impl Arb for RequestCREDDHistory {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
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

impl Arb for GiftPendingItemGroupToAccount {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.wstring();
        let f_friend_account_id = g.uint(64);
        let f_reserved_zero = g.uint(32) as u32;
        let f_sender = ItemCharacterIdentity::arb(g);
        Self { group_id: f_group_id, friend_account_id: f_friend_account_id, reserved_zero: f_reserved_zero, sender: f_sender }
    }
}

impl Arb for GiftPendingItemGroupToCharacter {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.wstring();
        let f_friend_character = ItemCharacterIdentity::arb(g);
        Self { group_id: f_group_id, friend_character: f_friend_character }
    }
}

impl Arb for ConfirmPartialUnlockRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_item_location = ItemLocation::arb(g);
        Self { item_location: f_item_location }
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

impl Arb for GroupJoinRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_realm = g.wstring();
        Self { name: f_name, realm: f_realm }
    }
}

impl Arb for GroupJoinRequested {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_requester = GroupMember::arb(g);
        Self { group_id: f_group_id, requester: f_requester }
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

impl Arb for GroupMemberMatchPenalties {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_unknown_08 = g.uint(32) as u32;
        let f_member = ItemCharacterIdentity::arb(g);
        let f_penalties_ms = core::array::from_fn(|_| g.uint(32) as u32);
        Self { group_id: f_group_id, unknown_08: f_unknown_08, member: f_member, penalties_ms: f_penalties_ms }
    }
}

impl Arb for GroupMentorAreaDialogClosed {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_self_identity = ItemCharacterIdentity::arb(g);
        Self { group_id: f_group_id, self_identity: f_self_identity }
    }
}

impl Arb for GroupCancelMentoring {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        Self { group_id: f_group_id }
    }
}

impl Arb for GroupAcceptMentoring {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_target = ItemCharacterIdentity::arb(g);
        Self { group_id: f_group_id, target: f_target }
    }
}

impl Arb for GroupReferral {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_referrer = ItemCharacterIdentity::arb(g);
        let f_name = g.wstring();
        Self { group_id: f_group_id, referrer: f_referrer, name: f_name }
    }
}

impl Arb for GroupRequestResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_accept = g.bool();
        let f_name = g.wstring();
        let f_is_join_request = g.bool();
        Self { group_id: f_group_id, accept: f_accept, name: f_name, is_join_request: f_is_join_request }
    }
}

impl Arb for GroupRequestResult {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_name = g.wstring();
        let f_result = g.uint(5) as u8;
        let f_is_join = g.bool();
        Self { group_id: f_group_id, name: f_name, result: f_result, is_join: f_is_join }
    }
}

impl Arb for GroupSetMemberOrder {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_target = ItemCharacterIdentity::arb(g);
        let f_order = g.uint(32) as u32;
        Self { group_id: f_group_id, target: f_target, order: f_order }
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

impl Arb for GroupSwapMemberOrder {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_first = ItemCharacterIdentity::arb(g);
        let f_second = ItemCharacterIdentity::arb(g);
        Self { group_id: f_group_id, first: f_first, second: f_second }
    }
}

impl Arb for GroupMemberPrimeLevels {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64);
        let f_member = ItemCharacterIdentity::arb(g);
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| GroupPrimeLevel::arb(g)).collect();
        Self { group_id: f_group_id, member: f_member, entries: f_entries }
    }
}

impl Arb for GuildBankItemAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_item = ItemRecord::arb(g);
        Self { guild: f_guild, item: f_item }
    }
}

impl Arb for GuildBankItemRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_item_guid = g.uint(64);
        Self { guild: f_guild, item_guid: f_item_guid }
    }
}

impl Arb for GuildBankMoveItem {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_source_item_guid = g.uint(64);
        let f_dest_item_guid = g.uint(64);
        let f_source_location = ItemLocation::arb(g);
        let f_dest_location = ItemLocation::arb(g);
        let f_stack_count = g.uint(32) as u32;
        Self { guild: f_guild, source_item_guid: f_source_item_guid, dest_item_guid: f_dest_item_guid, source_location: f_source_location, dest_location: f_dest_location, stack_count: f_stack_count }
    }
}

impl Arb for GuildBankTransferItem {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_bank_item_guid = g.uint(64);
        let f_inventory_item_guid = g.uint(64);
        let f_bank_item_id = g.uint(18) as u32;
        let f_dest_location = ItemLocation::arb(g);
        let f_source_location = ItemLocation::arb(g);
        let f_auto_place = g.bool();
        let f_stack_count = g.uint(32) as u32;
        Self { guild: f_guild, bank_item_guid: f_bank_item_guid, inventory_item_guid: f_inventory_item_guid, bank_item_id: f_bank_item_id, dest_location: f_dest_location, source_location: f_source_location, auto_place: f_auto_place, stack_count: f_stack_count }
    }
}

impl Arb for GuildBankItemStackUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_item_guid = g.uint(64);
        let f_stack_count = g.uint(32) as u32;
        Self { guild: f_guild, item_guid: f_item_guid, stack_count: f_stack_count }
    }
}

impl Arb for GuildBankOpenTab {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_tab_location = g.uint(9) as u16;
        Self { guild: f_guild, tab_location: f_tab_location }
    }
}

impl Arb for GuildBankTabCountUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_tab_count = g.uint(32) as u32;
        Self { guild: f_guild, tab_count: f_tab_count }
    }
}

impl Arb for GuildBankTabNamesUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_tab_names = core::array::from_fn(|_| g.wstring());
        Self { guild: f_guild, tab_names: f_tab_names }
    }
}

impl Arb for GuildBankTabSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_tab_location = g.uint(9) as u16;
        let n_item_count = g.len(32);
        let f_items = (0..n_item_count).map(|_| ItemRecord::arb(g)).collect();
        Self { guild: f_guild, tab_location: f_tab_location, items: f_items }
    }
}

impl Arb for GuildClassificationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_classification = g.uint(3) as u8;
        Self { guild: f_guild, classification: f_classification }
    }
}

impl Arb for GuildCreate {
    fn arb(g: &mut Gen) -> Self {
        let f_registrar_unit_id = g.uint(32) as u32;
        let f_charter = GuildCharterData::arb(g);
        Self { registrar_unit_id: f_registrar_unit_id, charter: f_charter }
    }
}

impl Arb for GuildEventLogAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_entry = GuildEventLogEntry::arb(g);
        Self { guild: f_guild, entry: f_entry }
    }
}

impl Arb for GuildEventLogList {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_is_bank_log = g.bool();
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| GuildEventLogEntry::arb(g)).collect();
        Self { guild: f_guild, is_bank_log: f_is_bank_log, entries: f_entries }
    }
}

impl Arb for GuildEventLogRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_event_id = g.uint(64);
        Self { guild: f_guild, event_id: f_event_id }
    }
}

impl Arb for GuildFlagsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_flags = g.uint(32) as u32;
        Self { guild: f_guild, flags: f_flags }
    }
}

impl Arb for GuildCurrencyAndInfluenceUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_influence = g.uint(32) as u32;
        let f_bonus_influence_remaining = g.uint(32) as u32;
        let f_bank_money = g.uint(64);
        let f_war_coins = g.uint(32) as u32;
        Self { guild: f_guild, influence: f_influence, bonus_influence_remaining: f_bonus_influence_remaining, bank_money: f_bank_money, war_coins: f_war_coins }
    }
}

impl Arb for GuildInfoMessageUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_info_message = g.wstring();
        Self { guild: f_guild, info_message: f_info_message }
    }
}

impl Arb for GuildInviteRespond {
    fn arb(g: &mut Gen) -> Self {
        let f_accepted = g.bool();
        Self { accepted: f_accepted }
    }
}

impl Arb for GuildInviteNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_inviter_name = g.wstring();
        let f_guild_name = g.wstring();
        let f_guild_flags = g.uint(32) as u32;
        let f_guild_type = g.uint(4) as u8;
        let f_guild_id = g.uint(64);
        Self { inviter_name: f_inviter_name, guild_name: f_guild_name, guild_flags: f_guild_flags, guild_type: f_guild_type, guild_id: f_guild_id }
    }
}

impl Arb for GuildJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_info = GuildInfo::arb(g);
        let f_self_member = GuildMemberEntry::arb(g);
        let f_withdraw_limits = GuildBankWithdrawLimits::arb(g);
        let f_is_nameplate = g.bool();
        Self { info: f_info, self_member: f_self_member, withdraw_limits: f_withdraw_limits, is_nameplate: f_is_nameplate }
    }
}

impl Arb for GuildLeft {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        Self { guild: f_guild }
    }
}

impl Arb for GuildSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_guild_count = g.len(32);
        let f_nameplate_index = g.uint(32) as u32;
        let f_guilds = (0..n_guild_count).map(|_| GuildInfo::arb(g)).collect();
        let f_self_members = (0..n_guild_count).map(|_| GuildMemberEntry::arb(g)).collect();
        let f_withdraw_limits = (0..n_guild_count).map(|_| GuildBankWithdrawLimits::arb(g)).collect();
        Self { nameplate_index: f_nameplate_index, guilds: f_guilds, self_members: f_self_members, withdraw_limits: f_withdraw_limits }
    }
}

impl Arb for GuildRecruitmentAvailabilityUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_member = ItemCharacterIdentity::arb(g);
        let f_member_flags = g.uint(32) as u32;
        Self { guild: f_guild, member: f_member, member_flags: f_member_flags }
    }
}

impl Arb for GuildRosterBatch {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let n_member_count = g.len(32);
        let f_members = (0..n_member_count).map(|_| GuildMemberEntry::arb(g)).collect();
        let f_is_final_batch = g.bool();
        Self { guild: f_guild, members: f_members, is_final_batch: f_is_final_batch }
    }
}

impl Arb for GuildBankWithdrawUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_withdraw_limits = GuildBankWithdrawLimits::arb(g);
        Self { guild: f_guild, withdraw_limits: f_withdraw_limits }
    }
}

impl Arb for GuildMemberRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_member = ItemCharacterIdentity::arb(g);
        let f_member_count = g.uint(16) as u16;
        let f_online_member_count = g.uint(16) as u16;
        Self { guild: f_guild, member: f_member, member_count: f_member_count, online_member_count: f_online_member_count }
    }
}

impl Arb for GuildMemberUpdated {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_member = GuildMemberEntry::arb(g);
        let f_member_count = g.uint(16) as u16;
        let f_online_member_count = g.uint(16) as u16;
        Self { guild: f_guild, member: f_member, member_count: f_member_count, online_member_count: f_online_member_count }
    }
}

impl Arb for GuildMessageOfTheDayUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_message_of_the_day = g.wstring();
        Self { guild: f_guild, message_of_the_day: f_message_of_the_day }
    }
}

impl Arb for GuildModifyStandard {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_standard = GuildStandard::arb(g);
        Self { guild: f_guild, standard: f_standard }
    }
}

impl Arb for GuildBankTransferMoney {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_money_delta = g.uint(64);
        Self { guild: f_guild, money_delta: f_money_delta }
    }
}

impl Arb for GuildNameplateChange {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        Self { guild: f_guild }
    }
}

impl Arb for UnitGuildNameplateChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_guild_name = g.wstring();
        let f_guild_type = g.uint(4) as u8;
        Self { unit_id: f_unit_id, guild_name: f_guild_name, guild_type: f_guild_type }
    }
}

impl Arb for GuildRenamed {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_new_name = g.wstring();
        Self { guild: f_guild, new_name: f_new_name }
    }
}

impl Arb for GuildOperation {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_arg_u32 = g.uint(32) as u32;
        let f_arg_u64 = g.uint(64);
        let f_arg_str = g.wstring();
        let f_op = g.uint(6) as u8;
        Self { guild: f_guild, arg_u32: f_arg_u32, arg_u64: f_arg_u64, arg_str: f_arg_str, op: f_op }
    }
}

impl Arb for GuildActivatePerk {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_reserved_10 = g.uint(32) as u32;
        let f_perk_id = g.uint(64);
        let f_reserved_20 = g.wstring();
        let f_operation = g.uint(6) as u8;
        Self { guild: f_guild, reserved_10: f_reserved_10, perk_id: f_perk_id, reserved_20: f_reserved_20, operation: f_operation }
    }
}

impl Arb for GuildRenameBankTab {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_reserved_10 = g.uint(32) as u32;
        let f_tab_location = g.uint(64);
        let f_new_name = g.wstring();
        let f_operation = g.uint(6) as u8;
        Self { guild: f_guild, reserved_10: f_reserved_10, tab_location: f_tab_location, new_name: f_new_name, operation: f_operation }
    }
}

impl Arb for GuildPerkActivated {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_perk_id = g.uint(14) as u16;
        let f_remaining_days = g.f32();
        Self { guild: f_guild, perk_id: f_perk_id, remaining_days: f_remaining_days }
    }
}

impl Arb for GuildPerkDeactivated {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_perk_id = g.uint(14) as u16;
        Self { guild: f_guild, perk_id: f_perk_id }
    }
}

impl Arb for GuildPerkUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_perk_id = g.uint(14) as u16;
        Self { guild: f_guild, perk_id: f_perk_id }
    }
}

impl Arb for GuildPvpStatsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_wins = g.uint(32) as u32;
        let f_losses = g.uint(32) as u32;
        let f_draws = g.uint(32) as u32;
        let f_rating = g.uint(32) as u32;
        Self { guild: f_guild, wins: f_wins, losses: f_losses, draws: f_draws, rating: f_rating }
    }
}

impl Arb for GuildQueueStateChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_queue_state = g.uint(3) as u8;
        Self { guild: f_guild, queue_state: f_queue_state }
    }
}

impl Arb for GuildRanksUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_ranks = core::array::from_fn(|_| GuildRankData::arb(g));
        Self { guild: f_guild, ranks: f_ranks }
    }
}

impl Arb for GuildResult {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_rank_or_arg = g.uint(32) as u32;
        let f_target_name = g.wstring();
        let f_result_code = g.uint(8) as u8;
        Self { guild: f_guild, rank_or_arg: f_rank_or_arg, target_name: f_target_name, result_code: f_result_code }
    }
}

impl Arb for GuildBankResult {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_rank_or_arg = g.uint(32) as u32;
        let f_target_name = g.wstring();
        let f_result_code = g.uint(8) as u8;
        Self { guild: f_guild, rank_or_arg: f_rank_or_arg, target_name: f_target_name, result_code: f_result_code }
    }
}

impl Arb for GuildSetStandard {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_standard = GuildStandard::arb(g);
        Self { guild: f_guild, standard: f_standard }
    }
}

impl Arb for GuildStandardChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let f_standard = GuildStandard::arb(g);
        Self { guild: f_guild, standard: f_standard }
    }
}

impl Arb for UnitGuildMembershipsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_count = g.len(8);
        let f_guilds = (0..n_count).map(|_| GuildIdEntry::arb(g)).collect();
        Self { unit_id: f_unit_id, guilds: f_guilds }
    }
}

impl Arb for ICCommJoinChannelRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_type = g.uint(3) as u8;
        let f_guild_id = g.uint(64);
        let f_channel_name = g.wstring();
        Self { channel_type: f_channel_type, guild_id: f_guild_id, channel_name: f_channel_name }
    }
}

impl Arb for ICCommJoinResult {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_type = g.uint(3) as u8;
        let f_join_result = g.uint(4) as u8;
        let f_channel_name = g.wstring();
        Self { channel_type: f_channel_type, join_result: f_join_result, channel_name: f_channel_name }
    }
}

impl Arb for ICCommChannelJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_type = g.uint(3) as u8;
        let f_channel_id = g.uint(64);
        let f_channel_name = g.wstring();
        Self { channel_type: f_channel_type, channel_id: f_channel_id, channel_name: f_channel_name }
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

impl Arb for ICCommSendMessage {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        let f_message_id = g.uint(32) as u32;
        let f_message_text = AsciiString::arb(g);
        let f_recipient_name = g.wstring();
        Self { channel_id: f_channel_id, message_id: f_message_id, message_text: f_message_text, recipient_name: f_recipient_name }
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

impl Arb for ICCommThrottledNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        let f_throttle_or_message_id = g.uint(32) as u32;
        let f_sender_name = g.wstring();
        Self { channel_id: f_channel_id, throttle_or_message_id: f_throttle_or_message_id, sender_name: f_sender_name }
    }
}

impl Arb for ICCommChannelMessage {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_id = g.uint(64);
        let f_message_text = AsciiString::arb(g);
        let f_sender_name = g.wstring();
        Self { channel_id: f_channel_id, message_text: f_message_text, sender_name: f_sender_name }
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

impl Arb for ItemAuctionBidPosted {
    fn arb(g: &mut Gen) -> Self {
        let f_auction = ItemAuctionRecord::arb(g);
        Self { auction: f_auction }
    }
}

impl Arb for ItemAuctionBidResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(8) as u8;
        let f_auction = ItemAuctionRecord::arb(g);
        Self { result_code: f_result_code, auction: f_auction }
    }
}

impl Arb for ItemAuctionExpired {
    fn arb(g: &mut Gen) -> Self {
        let f_auction = ItemAuctionRecord::arb(g);
        Self { auction: f_auction }
    }
}

impl Arb for ItemAuctionOutbid {
    fn arb(g: &mut Gen) -> Self {
        let f_auction = ItemAuctionRecord::arb(g);
        Self { auction: f_auction }
    }
}

impl Arb for ItemAuctionSearchResults {
    fn arb(g: &mut Gen) -> Self {
        let f_total_results = g.uint(32) as u32;
        let f_page = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_auctions = (0..n_count).map(|_| ItemAuctionRecord::arb(g)).collect();
        Self { total_results: f_total_results, page: f_page, auctions: f_auctions }
    }
}

impl Arb for ItemAuctionWon {
    fn arb(g: &mut Gen) -> Self {
        let f_auction = ItemAuctionRecord::arb(g);
        Self { auction: f_auction }
    }
}

impl Arb for ItemAuctionCancelResult {
    fn arb(g: &mut Gen) -> Self {
        let f_auction = ItemAuctionRecord::arb(g);
        let f_result_code = g.uint(8) as u8;
        Self { auction: f_auction, result_code: f_result_code }
    }
}

impl Arb for MailItemDeprecationAlert {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_mail_ids = (0..n_count).map(|_| g.uint(64)).collect();
        Self { mail_ids: f_mail_ids }
    }
}

impl Arb for KeyBindingSetData {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| KeyBindingEntry::arb(g)).collect();
        let f_key_set_owner_id = g.uint(64);
        Self { entries: f_entries, key_set_owner_id: f_key_set_owner_id }
    }
}

impl Arb for SetCurrentInputKeySet {
    fn arb(g: &mut Gen) -> Self {
        let f_key_set = g.uint(32) as u32;
        Self { key_set: f_key_set }
    }
}

impl Arb for PveLeaderboardData {
    fn arb(g: &mut Gen) -> Self {
        let f_leaderboard_type = g.uint(4) as u8;
        let f_matching_map_id = g.uint(32) as u32;
        let f_prime_level = g.uint(32) as u32;
        let f_generated_filetime = g.uint(64);
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| PveLeaderboardEntry::arb(g)).collect();
        Self { leaderboard_type: f_leaderboard_type, matching_map_id: f_matching_map_id, prime_level: f_prime_level, generated_filetime: f_generated_filetime, entries: f_entries }
    }
}

impl Arb for PvpLeaderboardData {
    fn arb(g: &mut Gen) -> Self {
        let f_leaderboard_type = g.uint(4) as u8;
        let f_generated_filetime = g.uint(64);
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| PvpLeaderboardEntry::arb(g)).collect();
        Self { leaderboard_type: f_leaderboard_type, generated_filetime: f_generated_filetime, entries: f_entries }
    }
}

impl Arb for EldanForgeRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_locations = core::array::from_fn(|_| ItemLocation::arb(g));
        Self { locations: f_locations }
    }
}

impl Arb for MatchingRatedPvpState {
    fn arb(g: &mut Gen) -> Self {
        let f_enabled = g.bool();
        Self { enabled: f_enabled }
    }
}

impl Arb for MatchingEligibilityUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_eligibility_flags = g.uint(32) as u32;
        Self { eligibility_flags: f_eligibility_flags }
    }
}

impl Arb for MatchVoteKickInitiate {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        Self { target: f_target }
    }
}

impl Arb for MatchVoteSurrenderInitiate {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for MatchingPenaltyUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_penalty_durations_ms = core::array::from_fn(|_| g.uint(32) as u32);
        Self { penalty_durations_ms: f_penalty_durations_ms }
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

impl Arb for PvpKillNotification {
    fn arb(g: &mut Gen) -> Self {
        let f_killer = PvpKillParticipant::arb(g);
        let f_victim = PvpKillParticipant::arb(g);
        let f_victim_team = g.uint(2) as u8;
        let f_death_reason = g.uint(3) as u8;
        Self { killer: f_killer, victim: f_victim, victim_team: f_victim_team, death_reason: f_death_reason }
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

impl Arb for PvpMatchTeamInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_team_names = core::array::from_fn(|_| g.wstring());
        let f_team_ratings = core::array::from_fn(|_| g.uint(32) as u32);
        Self { team_names: f_team_names, team_ratings: f_team_ratings }
    }
}

impl Arb for MatchRoleCheckMemberNotice {
    fn arb(g: &mut Gen) -> Self {
        let f_member = ItemCharacterIdentity::arb(g);
        let f_role_mask = g.uint(32) as u32;
        Self { member: f_member, role_mask: f_role_mask }
    }
}

impl Arb for MatchQueueDebugDump {
    fn arb(g: &mut Gen) -> Self {
        let f_map_id = g.uint(32) as u32;
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| MatchQueueDebugEntry::arb(g)).collect();
        Self { map_id: f_map_id, entries: f_entries }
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

impl Arb for MatchVoteKickBegin {
    fn arb(g: &mut Gen) -> Self {
        let f_initiator = ItemCharacterIdentity::arb(g);
        let f_target = ItemCharacterIdentity::arb(g);
        Self { initiator: f_initiator, target: f_target }
    }
}

impl Arb for MatchVoteKickResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(6) as u8;
        let f_cooldown_ms = g.uint(32) as u32;
        Self { result_code: f_result_code, cooldown_ms: f_cooldown_ms }
    }
}

impl Arb for MatchCastVoteKick {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        let f_vote_yes = g.bool();
        Self { target: f_target, vote_yes: f_vote_yes }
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

impl Arb for OwnedCommodityOrders {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_orders = (0..n_count).map(|_| CommodityOrderRecord::arb(g)).collect();
        Self { orders: f_orders }
    }
}

impl Arb for OwnedItemAuctions {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_auctions = (0..n_count).map(|_| ItemAuctionRecord::arb(g)).collect();
        Self { auctions: f_auctions }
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

impl Arb for ReportPlayerSpamOrAbuse {
    fn arb(g: &mut Gen) -> Self {
        let f_reported_player = ItemCharacterIdentity::arb(g);
        let f_report_reason = g.uint(3) as u8;
        let f_report_source = g.uint(4) as u8;
        let f_comment = g.wstring();
        let f_context_id = g.uint(64);
        let f_context_timestamp_or_value = g.f32();
        let f_permanent_ignore = g.bool();
        Self { reported_player: f_reported_player, report_reason: f_report_reason, report_source: f_report_source, comment: f_comment, context_id: f_context_id, context_timestamp_or_value: f_context_timestamp_or_value, permanent_ignore: f_permanent_ignore }
    }
}

impl Arb for SubmitSupportTicket {
    fn arb(g: &mut Gen) -> Self {
        let f_category_id = g.uint(16) as u16;
        let f_subcategory_id = g.uint(16) as u16;
        let f_pos_x = g.f32();
        let f_pos_y = g.f32();
        let f_pos_z = g.f32();
        let f_subject = g.wstring();
        let f_body = g.wstring();
        let f_language_id = g.int(32) as i32;
        Self { category_id: f_category_id, subcategory_id: f_subcategory_id, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, subject: f_subject, body: f_body, language_id: f_language_id }
    }
}

impl Arb for PostCommodityOrder {
    fn arb(g: &mut Gen) -> Self {
        let f_order = CommodityOrderRecord::arb(g);
        Self { order: f_order }
    }
}

impl Arb for PostCommodityOrderResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(8) as u8;
        let f_order = CommodityOrderRecord::arb(g);
        let f_actual_cost = g.uint(64);
        Self { result_code: f_result_code, order: f_order, actual_cost: f_actual_cost }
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

impl Arb for PostItemAuctionResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(8) as u8;
        let f_auction = ItemAuctionRecord::arb(g);
        Self { result_code: f_result_code, auction: f_auction }
    }
}

impl Arb for PrimalMatrixStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_node_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_allocations = (0..n_count).map(|_| g.uint(8) as u8).collect();
        let f_bonus_amp_power = g.uint(32) as u32;
        Self { node_ids: f_node_ids, allocations: f_allocations, bonus_amp_power: f_bonus_amp_power }
    }
}

impl Arb for InitiatePTRCharacterCopyInWorld {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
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

impl Arb for RaidInfoRequest {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for RaidInfoResponse {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_lockouts = (0..n_count).map(|_| RaidLockoutEntry::arb(g)).collect();
        Self { lockouts: f_lockouts }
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

impl Arb for GenericMapShow {
    fn arb(g: &mut Gen) -> Self {
        let f_generic_map_id = g.uint(14) as u16;
        let n_count = g.len(32);
        let f_nodes = (0..n_count).map(|_| GenericMapNodeEntry::arb(g)).collect();
        Self { generic_map_id: f_generic_map_id, nodes: f_nodes }
    }
}

impl Arb for StoryPanelDialogHide {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for RealmFirstAchievementAnnounce {
    fn arb(g: &mut Gen) -> Self {
        let f_achievement_id = g.uint(15) as u16;
        let f_is_guild = g.bool();
        let f_achiever_name = g.wstring();
        Self { achievement_id: f_achievement_id, is_guild: f_is_guild, achiever_name: f_achiever_name }
    }
}

impl Arb for RealmMessages {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_messages = (0..n_count).map(|_| RealmMessageGroup::arb(g)).collect();
        Self { messages: f_messages }
    }
}

impl Arb for RedeemCREDD {
    fn arb(g: &mut Gen) -> Self {
        let _ = g;
        Self {  }
    }
}

impl Arb for VisualEffectsEnd {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_instance_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { instance_ids: f_instance_ids }
    }
}

impl Arb for VisualEffectEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_instance_id = g.uint(32) as u32;
        Self { instance_id: f_instance_id }
    }
}

impl Arb for UnitVisualEffectsEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for RenameCommunity {
    fn arb(g: &mut Gen) -> Self {
        let f_community = GuildIdentity::arb(g);
        let f_name = g.wstring();
        let f_use_alternate_cost = g.bool();
        Self { community: f_community, name: f_name, use_alternate_cost: f_use_alternate_cost }
    }
}

impl Arb for PvpLeaderboardRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_leaderboard_type = g.uint(4) as u8;
        Self { leaderboard_type: f_leaderboard_type }
    }
}

impl Arb for PveLeaderboardRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_leaderboard_type = g.uint(4) as u8;
        let f_matching_map_id = g.uint(32) as u32;
        let f_prime_level = g.uint(32) as u32;
        Self { leaderboard_type: f_leaderboard_type, matching_map_id: f_matching_map_id, prime_level: f_prime_level }
    }
}

impl Arb for PlayerLevelUpBroadcastRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_level = g.uint(32) as u32;
        Self { level: f_level }
    }
}

impl Arb for ReturnPendingGift {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.wstring();
        Self { group_id: f_group_id }
    }
}

impl Arb for RewardRotationGrantRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_grant = RewardRotationGrant::arb(g);
        Self { grant: f_grant }
    }
}

impl Arb for RewardRotationGrantsSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_grants = (0..n_count).map(|_| RewardRotationGrant::arb(g)).collect();
        Self { grants: f_grants }
    }
}

impl Arb for RewardRotationGrantUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_grant = RewardRotationGrant::arb(g);
        Self { grant: f_grant }
    }
}

impl Arb for RewardRotationsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| RewardRotationEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for RewardRotationGrantAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_grant = RewardRotationGrant::arb(g);
        Self { grant: f_grant }
    }
}

impl Arb for RequestRewardRotationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_content_type = g.uint(32) as u32;
        Self { content_type: f_content_type }
    }
}

impl Arb for RequestItemAuctions {
    fn arb(g: &mut Gen) -> Self {
        let f_family_id = g.uint(14) as u16;
        let f_category_id = g.uint(14) as u16;
        let f_type_id = g.uint(14) as u16;
        let n_item_id_count = g.len(32);
        let f_item_ids = (0..n_item_id_count).map(|_| g.uint(32) as u32).collect();
        let n_filter_count = g.len(32);
        let f_filters = (0..n_filter_count).map(|_| AuctionSearchFilter::arb(g)).collect();
        let f_search_flags = g.uint(32) as u32;
        let f_sort_type = g.uint(3) as u8;
        let f_sort_property = g.uint(8) as u8;
        let f_page = g.uint(32) as u32;
        Self { family_id: f_family_id, category_id: f_category_id, type_id: f_type_id, item_ids: f_item_ids, filters: f_filters, search_flags: f_search_flags, sort_type: f_sort_type, sort_property: f_sort_property, page: f_page }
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

impl Arb for SpellInteractionResult {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_interaction_result = g.uint(3) as u8;
        let f_spell4_base_id_plus_one = g.uint(32) as u32;
        Self { casting_id: f_casting_id, interaction_result: f_interaction_result, spell4_base_id_plus_one: f_spell4_base_id_plus_one }
    }
}

impl Arb for SplineCreate {
    fn arb(g: &mut Gen) -> Self {
        let f_spline_id = g.uint(32) as u32;
        let f_world_id = g.uint(15) as u16;
        let f_spline_type = g.uint(2) as u8;
        let n_node_count = g.len(32);
        let f_nodes = (0..n_node_count).map(|_| SplineNodeInfo::arb(g)).collect();
        Self { spline_id: f_spline_id, world_id: f_world_id, spline_type: f_spline_type, nodes: f_nodes }
    }
}

impl Arb for SplineCloneOffset {
    fn arb(g: &mut Gen) -> Self {
        let f_source_spline_id = g.uint(32) as u32;
        let f_new_spline_id = g.uint(32) as u32;
        let f_offset = Vector3::arb(g);
        let n_node_count = g.len(32);
        let f_node_heights = (0..n_node_count).map(|_| g.f32()).collect();
        Self { source_spline_id: f_source_spline_id, new_spline_id: f_new_spline_id, offset: f_offset, node_heights: f_node_heights }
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

impl Arb for SteamAuthSessionTicket {
    fn arb(g: &mut Gen) -> Self {
        let f_app_id = g.uint(32) as u32;
        let n_length = g.len(32);
        let f_ticket_hex = (0..n_length).map(|_| g.uint(8) as u8).collect();
        Self { app_id: f_app_id, ticket_hex: f_ticket_hex }
    }
}

impl Arb for StorefrontCompleteOrderVirtualCurrencyPackage {
    fn arb(g: &mut Gen) -> Self {
        let f_active_tz_offset_minutes = g.int(32) as i32;
        let f_standard_tz_offset_minutes = g.int(32) as i32;
        let f_daylight_tz_offset_minutes = g.int(32) as i32;
        let f_order_token = g.wstring();
        let f_locale_tag = g.wstring();
        Self { active_tz_offset_minutes: f_active_tz_offset_minutes, standard_tz_offset_minutes: f_standard_tz_offset_minutes, daylight_tz_offset_minutes: f_daylight_tz_offset_minutes, order_token: f_order_token, locale_tag: f_locale_tag }
    }
}

impl Arb for StorefrontPurchaseVirtualCurrencyPackage {
    fn arb(g: &mut Gen) -> Self {
        let f_package_id = g.uint(32) as u32;
        let f_real_currency = g.uint(3) as u8;
        let f_real_price = g.f32();
        let f_locale_tag = g.wstring();
        let f_character_id = g.uint(64);
        let f_payment_type = g.uint(32) as u32;
        Self { package_id: f_package_id, real_currency: f_real_currency, real_price: f_real_price, locale_tag: f_locale_tag, character_id: f_character_id, payment_type: f_payment_type }
    }
}

impl Arb for SummonVanityPet {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_spell4_base_id = g.uint(18) as u32;
        Self { pet_spell4_base_id: f_pet_spell4_base_id }
    }
}

impl Arb for SubmitSuggestion {
    fn arb(g: &mut Gen) -> Self {
        let f_suggestion = g.wstring();
        Self { suggestion: f_suggestion }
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

impl Arb for UnitTetherAnchor {
    fn arb(g: &mut Gen) -> Self {
        let f_anchor_unit_id = g.uint(32) as u32;
        Self { anchor_unit_id: f_anchor_unit_id }
    }
}

impl Arb for PlayerModifierRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_key_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, key_id: f_key_id }
    }
}

impl Arb for UnitMiniMapMarkerChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_minimap_marker_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, minimap_marker_id: f_minimap_marker_id }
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

impl Arb for PublicEventUnitSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_refs = (0..n_count).map(|_| PublicEventUnitRef::arb(g)).collect();
        Self { unit_id: f_unit_id, refs: f_refs }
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

impl Arb for UnitExperienceGainList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| StatExperienceEntry::arb(g)).collect();
        Self { entries: f_entries }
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

impl Arb for SpellCastWithServiceToken {
    fn arb(g: &mut Gen) -> Self {
        let f_character = ItemCharacterIdentity::arb(g);
        let f_spell_id = g.uint(18) as u32;
        let f_target_or_context_id = g.uint(32) as u32;
        Self { character: f_character, spell_id: f_spell_id, target_or_context_id: f_target_or_context_id }
    }
}

impl Arb for WarPartyBossTokensUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        let n_count = g.len(32);
        let f_tokens = (0..n_count).map(|_| WarPartyBossTokenEntry::arb(g)).collect();
        Self { guild: f_guild, tokens: f_tokens }
    }
}

impl Arb for WarPartyMatchResults {
    fn arb(g: &mut Gen) -> Self {
        let f_team_results = core::array::from_fn(|_| WarPartyTeamMatchResult::arb(g));
        Self { team_results: f_team_results }
    }
}

impl Arb for WarPartyListBossTokensRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_guild = GuildIdentity::arb(g);
        Self { guild: f_guild }
    }
}

impl Arb for WarplotBattleStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.uint(16) as u16;
        let f_unknown_6 = g.uint(16) as u16;
        let n_plug_count = g.len(8);
        let f_plugs = (0..n_plug_count).map(|_| WarplotPlugStateEntry::arb(g)).collect();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_6: f_unknown_6, plugs: f_plugs }
    }
}

impl Arb for WhoRequest {
    fn arb(g: &mut Gen) -> Self {
        let n_filter_count = g.len(32);
        let f_filters = (0..n_filter_count).map(|_| WhoFilter::arb(g)).collect();
        let n_or_split_count = g.len(32);
        let f_or_split_indices = (0..n_or_split_count).map(|_| g.uint(32) as u32).collect();
        Self { filters: f_filters, or_split_indices: f_or_split_indices }
    }
}

impl Arb for WhoResponse {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_results = (0..n_count).map(|_| WhoResponseEntry::arb(g)).collect();
        let f_result = g.uint(2) as u8;
        Self { results: f_results, result: f_result }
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

impl Arb for AccountEntitlements {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| AccountEntitlement::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for AccountItemCooldowns {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_cooldowns = (0..n_count).map(|_| AccountItemCooldown::arb(g)).collect();
        Self { cooldowns: f_cooldowns }
    }
}

impl Arb for AccountWeeklyOmnibits {
    fn arb(g: &mut Gen) -> Self {
        let f_earned = g.uint(32) as u32;
        Self { earned: f_earned }
    }
}

impl Arb for AccountPrivilegeRestrictionUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_privilege = g.uint(3) as u8;
        let f_days = g.f32();
        Self { privilege: f_privilege, days: f_days }
    }
}

impl Arb for AccountSupportTicketResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.bool();
        Self { success: f_success }
    }
}

impl Arb for AccountItemCooldownUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_cooldown_group_id = g.uint(32) as u32;
        let f_remaining_seconds = g.uint(32) as u32;
        Self { cooldown_group_id: f_cooldown_group_id, remaining_seconds: f_remaining_seconds }
    }
}

impl Arb for AccountPendingItemRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_guid = g.uint(64);
        let f_unknown_claimed_flag = g.uint(1) as u8;
        Self { guid: f_guid, unknown_claimed_flag: f_unknown_claimed_flag }
    }
}

impl Arb for AccountWalletUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_wallet_balance = g.uint(32) as u32;
        Self { wallet_balance: f_wallet_balance }
    }
}

impl Arb for CharacterGenericUnlockList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entry_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { entry_ids: f_entry_ids }
    }
}

impl Arb for CharacterGenericUnlockAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_entry_id = g.uint(14) as u16;
        Self { entry_id: f_entry_id }
    }
}

impl Arb for AccountGenericUnlockAdded {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entry_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { entry_ids: f_entry_ids }
    }
}

impl Arb for AccountGenericUnlockSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entry_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { entry_ids: f_entry_ids }
    }
}

impl Arb for GenericUnlockResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(3) as u8;
        Self { result_code: f_result_code }
    }
}

impl Arb for StoreError {
    fn arb(g: &mut Gen) -> Self {
        let f_error_code = g.uint(5) as u8;
        Self { error_code: f_error_code }
    }
}

impl Arb for StoreCompleteOrderVirtualCurrencyPackageResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.uint(1) as u8;
        let f_error_code = g.uint(5) as u8;
        Self { success: f_success, error_code: f_error_code }
    }
}

impl Arb for StorePurchaseVirtualCurrencyPackageResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.uint(1) as u8;
        let f_error_code = g.uint(5) as u8;
        let f_url_privacy_policy = g.wstring();
        let f_url_terms_of_service = g.wstring();
        let f_url_legal_notice = g.wstring();
        let f_url_privacy_rights = g.wstring();
        let f_url_cookies = g.wstring();
        let f_payment_method_label = g.wstring();
        let f_masked_card_or_account = g.wstring();
        let f_order_token = g.wstring();
        let f_subtotal = g.f32();
        let f_tax = g.f32();
        let f_total = g.f32();
        let f_redirect_url = g.wstring();
        Self { success: f_success, error_code: f_error_code, url_privacy_policy: f_url_privacy_policy, url_terms_of_service: f_url_terms_of_service, url_legal_notice: f_url_legal_notice, url_privacy_rights: f_url_privacy_rights, url_cookies: f_url_cookies, payment_method_label: f_payment_method_label, masked_card_or_account: f_masked_card_or_account, order_token: f_order_token, subtotal: f_subtotal, tax: f_tax, total: f_total, redirect_url: f_redirect_url }
    }
}
