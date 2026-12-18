// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::testutil::{Arb, roundtrip, roundtrip_codec, roundtrip_value};
use super::messages::*;
use super::structs::*;

#[test]
fn roundtrip_0000_ping() {
    roundtrip::<Ping>();
}

#[test]
fn roundtrip_0001_pong() {
    roundtrip::<Pong>();
}

#[test]
fn roundtrip_0002_no_op() {
    roundtrip::<NoOp>();
}

#[test]
fn roundtrip_0003_server_hello() {
    roundtrip::<ServerHello>();
}

#[test]
fn roundtrip_0036_max_character_level_achieved() {
    roundtrip::<MaxCharacterLevelAchieved>();
}

#[test]
fn roundtrip_0061_world_entered() {
    roundtrip::<WorldEntered>();
}

#[test]
fn roundtrip_0068_pet_spawned() {
    roundtrip::<PetSpawned>();
}

#[test]
fn roundtrip_0073_action_bar_pet_command() {
    roundtrip::<ActionBarPetCommand>();
}

#[test]
fn roundtrip_0076_inbound_pregame_envelope() {
    roundtrip::<InboundPregameEnvelope>();
}

#[test]
fn roundtrip_007e_item_traders() {
    roundtrip::<ItemTraders>();
}

#[test]
fn roundtrip_0092_logout_update() {
    roundtrip::<LogoutUpdate>();
}

#[test]
fn roundtrip_0096_cast_indexed_action() {
    roundtrip::<CastIndexedAction>();
}

#[test]
fn roundtrip_0097_activate_target() {
    roundtrip::<ActivateTarget>();
}

#[test]
fn roundtrip_0098_activate_unit() {
    roundtrip::<ActivateUnit>();
}

#[test]
fn roundtrip_0099_cast_table_spell() {
    roundtrip::<CastTableSpell>();
}

#[test]
fn roundtrip_009a_cast_ability_slot() {
    roundtrip::<CastAbilitySlot>();
}

#[test]
fn roundtrip_009b_cast_ability_slot_at_position() {
    roundtrip::<CastAbilitySlotAtPosition>();
}

#[test]
fn roundtrip_009d_cast_spell() {
    roundtrip::<CastSpell>();
}

#[test]
fn roundtrip_00ad_world_entry_prepare() {
    roundtrip::<WorldEntryPrepare>();
}

#[test]
fn roundtrip_00ae_achievement_list() {
    roundtrip::<AchievementList>();
}

#[test]
fn roundtrip_00af_achievement_update() {
    roundtrip::<AchievementUpdate>();
}

#[test]
fn roundtrip_00b0_item_created_floater() {
    roundtrip::<ItemCreatedFloater>();
}

#[test]
fn roundtrip_00b1_request_action_set_changes() {
    roundtrip::<RequestActionSetChanges>();
}

#[test]
fn roundtrip_00b2_action_set_cache_clear() {
    roundtrip::<ActionSetCacheClear>();
}

#[test]
fn roundtrip_00b3_activate_unit_no_spell() {
    roundtrip::<ActivateUnitNoSpell>();
}

#[test]
fn roundtrip_00b6_bank_quick_move_request() {
    roundtrip::<BankQuickMoveRequest>();
}

#[test]
fn roundtrip_00b8_friendship_set_lock() {
    roundtrip::<FriendshipSetLock>();
}

#[test]
fn roundtrip_00ba_buyback_item_added() {
    roundtrip::<BuybackItemAdded>();
}

#[test]
fn roundtrip_00bb_vendor_buyback() {
    roundtrip::<VendorBuyback>();
}

#[test]
fn roundtrip_00bc_buyback_item_list() {
    roundtrip::<BuybackItemList>();
}

#[test]
fn roundtrip_00bd_buyback_item_removed() {
    roundtrip::<BuybackItemRemoved>();
}

#[test]
fn roundtrip_00be_vendor_buy() {
    roundtrip::<VendorBuy>();
}

#[test]
fn roundtrip_00bf_logout_request() {
    roundtrip::<LogoutRequest>();
}

#[test]
fn roundtrip_00c0_logout_confirm() {
    roundtrip::<LogoutConfirm>();
}

#[test]
fn roundtrip_00c1_duel_cancel_warning() {
    roundtrip::<DuelCancelWarning>();
}

#[test]
fn roundtrip_00c3_stun_breakout_input() {
    roundtrip::<StunBreakoutInput>();
}

#[test]
fn roundtrip_00c4_stun_breakout_direction() {
    roundtrip::<StunBreakoutDirection>();
}

#[test]
fn roundtrip_00c5_challenge_action_request() {
    roundtrip::<ChallengeActionRequest>();
}

#[test]
fn roundtrip_00c6_challenge_event_notify() {
    roundtrip::<ChallengeEventNotify>();
}

#[test]
fn roundtrip_00c7_challenge_state_list() {
    roundtrip::<ChallengeStateList>();
}

#[test]
fn roundtrip_00c9_set_residence_privacy() {
    roundtrip::<SetResidencePrivacy>();
}

#[test]
fn roundtrip_00d2_close_instance_settings() {
    roundtrip::<CloseInstanceSettings>();
}

#[test]
fn roundtrip_00d5_client_option_flags() {
    roundtrip::<ClientOptionFlags>();
}

#[test]
fn roundtrip_00d6_public_event_end() {
    roundtrip::<PublicEventEnd>();
}

#[test]
fn roundtrip_00d7_convert_resource() {
    roundtrip::<ConvertResource>();
}

#[test]
fn roundtrip_00d8_costume_update() {
    roundtrip::<CostumeUpdate>();
}

#[test]
fn roundtrip_00d9_costume_list() {
    roundtrip::<CostumeList>();
}

#[test]
fn roundtrip_00dc_character_create_result() {
    roundtrip::<CharacterCreateResult>();
}

#[test]
fn roundtrip_00dd_loot_currency_notice() {
    roundtrip::<LootCurrencyNotice>();
}

#[test]
fn roundtrip_00de_dash() {
    roundtrip::<Dash>();
}

#[test]
fn roundtrip_00e0_zone_completion_snapshot() {
    roundtrip::<ZoneCompletionSnapshot>();
}

#[test]
fn roundtrip_00e1_zone_completion_update() {
    roundtrip::<ZoneCompletionUpdate>();
}

#[test]
fn roundtrip_00e2_zone_completion_journal_update() {
    roundtrip::<ZoneCompletionJournalUpdate>();
}

#[test]
fn roundtrip_00e3_held_key_report() {
    roundtrip::<HeldKeyReport>();
}

#[test]
fn roundtrip_00e4_target_player_resurrect_cast() {
    roundtrip::<TargetPlayerResurrectCast>();
}

#[test]
fn roundtrip_00e6_character_delete_result() {
    roundtrip::<CharacterDeleteResult>();
}

#[test]
fn roundtrip_00e7_character_disabled() {
    roundtrip::<CharacterDisabled>();
}

#[test]
fn roundtrip_00e8_duel_accept() {
    roundtrip::<DuelAccept>();
}

#[test]
fn roundtrip_00e9_duel_decline() {
    roundtrip::<DuelDecline>();
}

#[test]
fn roundtrip_00ea_duel_forfeit() {
    roundtrip::<DuelForfeit>();
}

#[test]
fn roundtrip_00eb_duel_error_notify() {
    roundtrip::<DuelErrorNotify>();
}

#[test]
fn roundtrip_00ec_duel_initiate() {
    roundtrip::<DuelInitiate>();
}

#[test]
fn roundtrip_00f0_scan_bot_dismiss() {
    roundtrip::<ScanBotDismiss>();
}

#[test]
fn roundtrip_00f1_world_settings() {
    roundtrip::<WorldSettings>();
}

#[test]
fn roundtrip_00f2_world_loaded() {
    roundtrip::<WorldLoaded>();
}

#[test]
fn roundtrip_00f3_path_node_activate() {
    roundtrip::<PathNodeActivate>();
}

#[test]
fn roundtrip_00f4_power_map_collected() {
    roundtrip::<PowerMapCollected>();
}

#[test]
fn roundtrip_00f5_power_map_started() {
    roundtrip::<PowerMapStarted>();
}

#[test]
fn roundtrip_00f6_power_map_entered() {
    roundtrip::<PowerMapEntered>();
}

#[test]
fn roundtrip_00f7_power_map_exited() {
    roundtrip::<PowerMapExited>();
}

#[test]
fn roundtrip_00f8_power_map_failed() {
    roundtrip::<PowerMapFailed>();
}

#[test]
fn roundtrip_00f9_power_map_start_request() {
    roundtrip::<PowerMapStartRequest>();
}

#[test]
fn roundtrip_00fa_power_map_waiting() {
    roundtrip::<PowerMapWaiting>();
}

#[test]
fn roundtrip_00fb_fall_report() {
    roundtrip::<FallReport>();
}

#[test]
fn roundtrip_00fc_below_world_report() {
    roundtrip::<BelowWorldReport>();
}

#[test]
fn roundtrip_00fe_character_flags_update() {
    roundtrip::<CharacterFlagsUpdate>();
}

#[test]
fn roundtrip_00ff_taxi_travel() {
    roundtrip::<TaxiTravel>();
}

#[test]
fn roundtrip_0106_generic_error() {
    roundtrip::<GenericError>();
}

#[test]
fn roundtrip_0109_hazard_notify() {
    roundtrip::<HazardNotify>();
}

#[test]
fn roundtrip_010a_hazard_state_update() {
    roundtrip::<HazardStateUpdate>();
}

#[test]
fn roundtrip_010b_hazard_region_markers_update() {
    roundtrip::<HazardRegionMarkersUpdate>();
}

#[test]
fn roundtrip_010e_housing_identifiers() {
    roundtrip::<HousingIdentifiers>();
}

#[test]
fn roundtrip_0110_generic_error_for_unit() {
    roundtrip::<GenericErrorForUnit>();
}

#[test]
fn roundtrip_0111_item_add() {
    roundtrip::<ItemAdd>();
}

#[test]
fn roundtrip_0112_public_event_join() {
    roundtrip::<PublicEventJoin>();
}

#[test]
fn roundtrip_0113_public_event_leave() {
    roundtrip::<PublicEventLeave>();
}

#[test]
fn roundtrip_0114_duel_left_area() {
    roundtrip::<DuelLeftArea>();
}

#[test]
fn roundtrip_0116_create_option_list() {
    roundtrip::<CreateOptionList>();
}

#[test]
fn roundtrip_0117_character_list() {
    roundtrip::<CharacterList>();
}

#[test]
fn roundtrip_011c_loot_bind_check() {
    roundtrip::<LootBindCheck>();
}

#[test]
fn roundtrip_011e_mail_delete() {
    roundtrip::<MailDelete>();
}

#[test]
fn roundtrip_0122_mail_mark_read() {
    roundtrip::<MailMarkRead>();
}

#[test]
fn roundtrip_0123_mail_pay_cod() {
    roundtrip::<MailPayCod>();
}

#[test]
fn roundtrip_0124_mail_return() {
    roundtrip::<MailReturn>();
}

#[test]
fn roundtrip_0125_mail_take_all() {
    roundtrip::<MailTakeAll>();
}

#[test]
fn roundtrip_0126_mail_take_attachment() {
    roundtrip::<MailTakeAttachment>();
}

#[test]
fn roundtrip_0127_mail_take_money() {
    roundtrip::<MailTakeMoney>();
}

#[test]
fn roundtrip_0129_mount_unlocked() {
    roundtrip::<MountUnlocked>();
}

#[test]
fn roundtrip_012a_item_to_supply_satchel() {
    roundtrip::<ItemToSupplySatchel>();
}

#[test]
fn roundtrip_012e_pet_customization_snapshot() {
    roundtrip::<PetCustomizationSnapshot>();
}

#[test]
fn roundtrip_012f_pet_customization_update() {
    roundtrip::<PetCustomizationUpdate>();
}

#[test]
fn roundtrip_0132_public_event_objective_snapshot() {
    roundtrip::<PublicEventObjectiveSnapshot>();
}

#[test]
fn roundtrip_0134_public_event_objective_state_update() {
    roundtrip::<PublicEventObjectiveStateUpdate>();
}

#[test]
fn roundtrip_0135_public_event_aux_value_update() {
    roundtrip::<PublicEventAuxValueUpdate>();
}

#[test]
fn roundtrip_0136_public_event_timer_update() {
    roundtrip::<PublicEventTimerUpdate>();
}

#[test]
fn roundtrip_0137_public_event_self_stats_update() {
    roundtrip::<PublicEventSelfStatsUpdate>();
}

#[test]
fn roundtrip_013b_public_event_single_stat_update() {
    roundtrip::<PublicEventSingleStatUpdate>();
}

#[test]
fn roundtrip_0142_realm_transfer() {
    roundtrip::<RealmTransfer>();
}

#[test]
fn roundtrip_0148_item_remove() {
    roundtrip::<ItemRemove>();
}

#[test]
fn roundtrip_0149_item_delete_request() {
    roundtrip::<ItemDeleteRequest>();
}

#[test]
fn roundtrip_014a_ability_item_remove() {
    roundtrip::<AbilityItemRemove>();
}

#[test]
fn roundtrip_014b_character_rename_result() {
    roundtrip::<CharacterRenameResult>();
}

#[test]
fn roundtrip_014c_vendor_repair() {
    roundtrip::<VendorRepair>();
}

#[test]
fn roundtrip_014e_corpse_loot_interact_request() {
    roundtrip::<CorpseLootInteractRequest>();
}

#[test]
fn roundtrip_014f_loot_request() {
    roundtrip::<LootRequest>();
}

#[test]
fn roundtrip_0151_respec_amps() {
    roundtrip::<RespecAmps>();
}

#[test]
fn roundtrip_0152_amp_respec_result() {
    roundtrip::<AmpRespecResult>();
}

#[test]
fn roundtrip_0154_instance_reset_error() {
    roundtrip::<InstanceResetError>();
}

#[test]
fn roundtrip_0155_instance_reset_single_result() {
    roundtrip::<InstanceResetSingleResult>();
}

#[test]
fn roundtrip_015a_resurrect_request() {
    roundtrip::<ResurrectRequest>();
}

#[test]
fn roundtrip_015b_caster_resurrected_player() {
    roundtrip::<CasterResurrectedPlayer>();
}

#[test]
fn roundtrip_015c_knockdown_break() {
    roundtrip::<KnockdownBreak>();
}

#[test]
fn roundtrip_015d_loot_roll_choice() {
    roundtrip::<LootRollChoice>();
}

#[test]
fn roundtrip_015e_item_salvage_request() {
    roundtrip::<ItemSalvageRequest>();
}

#[test]
fn roundtrip_015f_scan_bot_action() {
    roundtrip::<ScanBotAction>();
}

#[test]
fn roundtrip_0162_character_select_fail() {
    roundtrip::<CharacterSelectFail>();
}

#[test]
fn roundtrip_0163_select_instance_settings() {
    roundtrip::<SelectInstanceSettings>();
}

#[test]
fn roundtrip_0164_instance_settings_dialog() {
    roundtrip::<InstanceSettingsDialog>();
}

#[test]
fn roundtrip_0166_vendor_sell() {
    roundtrip::<VendorSell>();
}

#[test]
fn roundtrip_0167_vendor_sell_junk() {
    roundtrip::<VendorSellJunk>();
}

#[test]
fn roundtrip_0168_mail_send() {
    roundtrip::<MailSend>();
}

#[test]
fn roundtrip_0169_ability_points() {
    roundtrip::<AbilityPoints>();
}

#[test]
fn roundtrip_016a_action_bar_shortcut_set() {
    roundtrip::<ActionBarShortcutSet>();
}

#[test]
fn roundtrip_016b_action_bar_shortcut_dynamic() {
    roundtrip::<ActionBarShortcutDynamic>();
}

#[test]
fn roundtrip_016c_action_bar_shortcut_bar() {
    roundtrip::<ActionBarShortcutBar>();
}

#[test]
fn roundtrip_016d_bind_point_set() {
    roundtrip::<BindPointSet>();
}

#[test]
fn roundtrip_0170_set_ignore_duel_requests() {
    roundtrip::<SetIgnoreDuelRequests>();
}

#[test]
fn roundtrip_0174_set_spec() {
    roundtrip::<SetSpec>();
}

#[test]
fn roundtrip_0175_spec_changed() {
    roundtrip::<SpecChanged>();
}

#[test]
fn roundtrip_0176_context_spell_shortcut() {
    roundtrip::<ContextSpellShortcut>();
}

#[test]
fn roundtrip_0177_set_weapon_sheathed() {
    roundtrip::<SetWeaponSheathed>();
}

#[test]
fn roundtrip_0179_tutorial_popup() {
    roundtrip::<TutorialPopup>();
}

#[test]
fn roundtrip_017b_ability_update() {
    roundtrip::<AbilityUpdate>();
}

#[test]
fn roundtrip_017d_item_split_request() {
    roundtrip::<ItemSplitRequest>();
}

#[test]
fn roundtrip_017f_item_stack_count() {
    roundtrip::<ItemStackCount>();
}

#[test]
fn roundtrip_0180_scan_bot_summon() {
    roundtrip::<ScanBotSummon>();
}

#[test]
fn roundtrip_0182_item_move_request() {
    roundtrip::<ItemMoveRequest>();
}

#[test]
fn roundtrip_0184_item_from_supply_satchel() {
    roundtrip::<ItemFromSupplySatchel>();
}

#[test]
fn roundtrip_0185_target_unit_changed() {
    roundtrip::<TargetUnitChanged>();
}

#[test]
fn roundtrip_0186_taxi_node_unlocked() {
    roundtrip::<TaxiNodeUnlocked>();
}

#[test]
fn roundtrip_0187_taxi_nodes_cleared() {
    roundtrip::<TaxiNodesCleared>();
}

#[test]
fn roundtrip_0188_taxi_node_list() {
    roundtrip::<TaxiNodeList>();
}

#[test]
fn roundtrip_0189_unit_title_update() {
    roundtrip::<UnitTitleUpdate>();
}

#[test]
fn roundtrip_018a_character_title_change() {
    roundtrip::<CharacterTitleChange>();
}

#[test]
fn roundtrip_018b_character_title_list() {
    roundtrip::<CharacterTitleList>();
}

#[test]
fn roundtrip_018c_p2_p_trade_accept_invite() {
    roundtrip::<P2PTradeAcceptInvite>();
}

#[test]
fn roundtrip_018d_p2_p_trade_add_item() {
    roundtrip::<P2PTradeAddItem>();
}

#[test]
fn roundtrip_018e_p2_p_trade_item_added() {
    roundtrip::<P2PTradeItemAdded>();
}

#[test]
fn roundtrip_018f_p2_p_trade_cancel() {
    roundtrip::<P2PTradeCancel>();
}

#[test]
fn roundtrip_0190_p2_p_trade_commit_toggle() {
    roundtrip::<P2PTradeCommitToggle>();
}

#[test]
fn roundtrip_0191_p2_p_trade_decline_invite() {
    roundtrip::<P2PTradeDeclineInvite>();
}

#[test]
fn roundtrip_0192_p2_p_trade_initiate() {
    roundtrip::<P2PTradeInitiate>();
}

#[test]
fn roundtrip_0193_p2_p_trade_invite() {
    roundtrip::<P2PTradeInvite>();
}

#[test]
fn roundtrip_0194_p2_p_trade_remove_item() {
    roundtrip::<P2PTradeRemoveItem>();
}

#[test]
fn roundtrip_0195_p2_p_trade_item_removed() {
    roundtrip::<P2PTradeItemRemoved>();
}

#[test]
fn roundtrip_0196_p2_p_trade_result() {
    roundtrip::<P2PTradeResult>();
}

#[test]
fn roundtrip_0197_p2_p_trade_set_money() {
    roundtrip::<P2PTradeSetMoney>();
}

#[test]
fn roundtrip_0198_p2_p_trade_money_change() {
    roundtrip::<P2PTradeMoneyChange>();
}

#[test]
fn roundtrip_0199_supply_satchel_count() {
    roundtrip::<SupplySatchelCount>();
}

#[test]
fn roundtrip_019b_assign_local_player() {
    roundtrip::<AssignLocalPlayer>();
}

#[test]
fn roundtrip_019d_action_set() {
    roundtrip::<ActionSet>();
}

#[test]
fn roundtrip_019f_stance_changed() {
    roundtrip::<StanceChanged>();
}

#[test]
fn roundtrip_01a0_ability_book() {
    roundtrip::<AbilityBook>();
}

#[test]
fn roundtrip_01a1_amp_power_update() {
    roundtrip::<AmpPowerUpdate>();
}

#[test]
fn roundtrip_01a2_commit_amp_spec() {
    roundtrip::<CommitAmpSpec>();
}

#[test]
fn roundtrip_01a3_amp_list() {
    roundtrip::<AmpList>();
}

#[test]
fn roundtrip_01a5_reputation_change() {
    roundtrip::<ReputationChange>();
}

#[test]
fn roundtrip_01a7_item_durability() {
    roundtrip::<ItemDurability>();
}

#[test]
fn roundtrip_01aa_path_xp() {
    roundtrip::<PathXp>();
}

#[test]
fn roundtrip_01ab_resurrect_options() {
    roundtrip::<ResurrectOptions>();
}

#[test]
fn roundtrip_01ac_experience_gained() {
    roundtrip::<ExperienceGained>();
}

#[test]
fn roundtrip_01ad_loot_vacuum_request() {
    roundtrip::<LootVacuumRequest>();
}

#[test]
fn roundtrip_01af_dismount_request() {
    roundtrip::<DismountRequest>();
}

#[test]
fn roundtrip_01b0_vehicle_board_request() {
    roundtrip::<VehicleBoardRequest>();
}

#[test]
fn roundtrip_01b3_player_control_state() {
    roundtrip::<PlayerControlState>();
}

#[test]
fn roundtrip_01b4_map_zone_explore_bitmap() {
    roundtrip::<MapZoneExploreBitmap>();
}

#[test]
fn roundtrip_01b5_chat_channel_action() {
    roundtrip::<ChatChannelAction>();
}

#[test]
fn roundtrip_01b7_chat_channel_member_flags() {
    roundtrip::<ChatChannelMemberFlags>();
}

#[test]
fn roundtrip_01bb_chat_channel_join_result() {
    roundtrip::<ChatChannelJoinResult>();
}

#[test]
fn roundtrip_01bc_chat_channel_joined() {
    roundtrip::<ChatChannelJoined>();
}

#[test]
fn roundtrip_01bf_chat_channel_left() {
    roundtrip::<ChatChannelLeft>();
}

#[test]
fn roundtrip_01c0_chat_channel_member_list() {
    roundtrip::<ChatChannelMemberList>();
}

#[test]
fn roundtrip_01c2_chat_message_accepted() {
    roundtrip::<ChatMessageAccepted>();
}

#[test]
fn roundtrip_01c3_chat_send() {
    roundtrip::<ChatSend>();
}

#[test]
fn roundtrip_01c6_chat_system_text_id() {
    roundtrip::<ChatSystemTextId>();
}

#[test]
fn roundtrip_01c8_chat_message() {
    roundtrip::<ChatMessage>();
}

#[test]
fn roundtrip_01ca_chat_system_text() {
    roundtrip::<ChatSystemText>();
}

#[test]
fn roundtrip_01d3_chat_result() {
    roundtrip::<ChatResult>();
}

#[test]
fn roundtrip_01d4_chat_whisper_send() {
    roundtrip::<ChatWhisperSend>();
}

#[test]
fn roundtrip_01d9_chat_whisper_failed() {
    roundtrip::<ChatWhisperFailed>();
}

#[test]
fn roundtrip_01da_chat_zone_changed() {
    roundtrip::<ChatZoneChanged>();
}

#[test]
fn roundtrip_0210_cinematic_start() {
    roundtrip::<CinematicStart>();
}

#[test]
fn roundtrip_0211_cinematic_actor_attach() {
    roundtrip::<CinematicActorAttach>();
}

#[test]
fn roundtrip_0212_cinematic_audio_listener() {
    roundtrip::<CinematicAudioListener>();
}

#[test]
fn roundtrip_0213_cinematic_camera_attach() {
    roundtrip::<CinematicCameraAttach>();
}

#[test]
fn roundtrip_0214_cinematic_camera_vector() {
    roundtrip::<CinematicCameraVector>();
}

#[test]
fn roundtrip_0215_cinematic_camera_spline() {
    roundtrip::<CinematicCameraSpline>();
}

#[test]
fn roundtrip_0216_cinematic_camera_transition() {
    roundtrip::<CinematicCameraTransition>();
}

#[test]
fn roundtrip_0217_cinematic_camera_unit() {
    roundtrip::<CinematicCameraUnit>();
}

#[test]
fn roundtrip_0218_cinematic_camera() {
    roundtrip::<CinematicCamera>();
}

#[test]
fn roundtrip_0219_cinematic_world_input() {
    roundtrip::<CinematicWorldInput>();
}

#[test]
fn roundtrip_021a_cinematic_full_screen_effect() {
    roundtrip::<CinematicFullScreenEffect>();
}

#[test]
fn roundtrip_021b_cinematic_client_missile() {
    roundtrip::<CinematicClientMissile>();
}

#[test]
fn roundtrip_021c_cinematic_visual_effect() {
    roundtrip::<CinematicVisualEffect>();
}

#[test]
fn roundtrip_021d_cinematic_actor_destroy() {
    roundtrip::<CinematicActorDestroy>();
}

#[test]
fn roundtrip_021e_cinematic_actor_detach() {
    roundtrip::<CinematicActorDetach>();
}

#[test]
fn roundtrip_021f_cinematic_exit_release() {
    roundtrip::<CinematicExitRelease>();
}

#[test]
fn roundtrip_0220_cinematic_actor_visibility() {
    roundtrip::<CinematicActorVisibility>();
}

#[test]
fn roundtrip_0221_cinematic_game_camera_angles() {
    roundtrip::<CinematicGameCameraAngles>();
}

#[test]
fn roundtrip_0222_cinematic_hold() {
    roundtrip::<CinematicHold>();
}

#[test]
fn roundtrip_0223_cinematic_full_screen_effect_end() {
    roundtrip::<CinematicFullScreenEffectEnd>();
}

#[test]
fn roundtrip_0224_cinematic_client_missile_end() {
    roundtrip::<CinematicClientMissileEnd>();
}

#[test]
fn roundtrip_0225_cinematic_visual_effect_end() {
    roundtrip::<CinematicVisualEffectEnd>();
}

#[test]
fn roundtrip_0226_cinematic_timeline_offset() {
    roundtrip::<CinematicTimelineOffset>();
}

#[test]
fn roundtrip_0227_cinematic_scene() {
    roundtrip::<CinematicScene>();
}

#[test]
fn roundtrip_0228_cinematic_actor() {
    roundtrip::<CinematicActor>();
}

#[test]
fn roundtrip_0229_cinematic_story_panel_hide() {
    roundtrip::<CinematicStoryPanelHide>();
}

#[test]
fn roundtrip_022a_cinematic_text() {
    roundtrip::<CinematicText>();
}

#[test]
fn roundtrip_022b_cinematic_ambient_effects() {
    roundtrip::<CinematicAmbientEffects>();
}

#[test]
fn roundtrip_022c_cinematic_immediate_angles() {
    roundtrip::<CinematicImmediateAngles>();
}

#[test]
fn roundtrip_022d_cinematic_end_now() {
    roundtrip::<CinematicEndNow>();
}

#[test]
fn roundtrip_022e_cinematic_letterbox() {
    roundtrip::<CinematicLetterbox>();
}

#[test]
fn roundtrip_022f_cinematic_actor_spline() {
    roundtrip::<CinematicActorSpline>();
}

#[test]
fn roundtrip_0230_cinematic_actor_angle() {
    roundtrip::<CinematicActorAngle>();
}

#[test]
fn roundtrip_0231_cinematic_actor_mode() {
    roundtrip::<CinematicActorMode>();
}

#[test]
fn roundtrip_0232_cinematic_begin() {
    roundtrip::<CinematicBegin>();
}

#[test]
fn roundtrip_0233_claim_pending_item_group() {
    roundtrip::<ClaimPendingItemGroup>();
}

#[test]
fn roundtrip_0237_interaction_close() {
    roundtrip::<InteractionClose>();
}

#[test]
fn roundtrip_0241_pregame_keep_alive() {
    roundtrip::<PregameKeepAlive>();
}

#[test]
fn roundtrip_0244_encrypted_envelope() {
    roundtrip::<EncryptedEnvelope>();
}

#[test]
fn roundtrip_0247_combat_log() {
    roundtrip::<CombatLog>();
}

#[test]
fn roundtrip_0255_costume_save_request() {
    roundtrip::<CostumeSaveRequest>();
}

#[test]
fn roundtrip_0256_set_active_costume_index() {
    roundtrip::<SetActiveCostumeIndex>();
}

#[test]
fn roundtrip_0257_costume_save_result() {
    roundtrip::<CostumeSaveResult>();
}

#[test]
fn roundtrip_0259_costume_item_unlock_single_result() {
    roundtrip::<CostumeItemUnlockSingleResult>();
}

#[test]
fn roundtrip_025a_costume_unlocked_items_snapshot() {
    roundtrip::<CostumeUnlockedItemsSnapshot>();
}

#[test]
fn roundtrip_025b_character_create() {
    roundtrip::<CharacterCreate>();
}

#[test]
fn roundtrip_025c_plain_envelope() {
    roundtrip::<PlainEnvelope>();
}

#[test]
fn roundtrip_025e_character_initialize() {
    roundtrip::<CharacterInitialize>();
}

#[test]
fn roundtrip_0262_register_world_unit() {
    roundtrip::<RegisterWorldUnit>();
}

#[test]
fn roundtrip_033d_account_status() {
    roundtrip::<AccountStatus>();
}

#[test]
fn roundtrip_0352_character_delete() {
    roundtrip::<CharacterDelete>();
}

#[test]
fn roundtrip_0355_unit_destroy() {
    roundtrip::<UnitDestroy>();
}

#[test]
fn roundtrip_0356_dialog_opened() {
    roundtrip::<DialogOpened>();
}

#[test]
fn roundtrip_0357_dialog_start() {
    roundtrip::<DialogStart>();
}

#[test]
fn roundtrip_0358_dialog_end() {
    roundtrip::<DialogEnd>();
}

#[test]
fn roundtrip_0359_server_lua_event() {
    roundtrip::<ServerLuaEvent>();
}

#[test]
fn roundtrip_035a_quest_abandon() {
    roundtrip::<QuestAbandon>();
}

#[test]
fn roundtrip_035b_quest_accept() {
    roundtrip::<QuestAccept>();
}

#[test]
fn roundtrip_035c_quest_state() {
    roundtrip::<QuestState>();
}

#[test]
fn roundtrip_035d_quest_complete() {
    roundtrip::<QuestComplete>();
}

#[test]
fn roundtrip_035e_quest_ignore() {
    roundtrip::<QuestIgnore>();
}

#[test]
fn roundtrip_035f_quest_init() {
    roundtrip::<QuestInit>();
}

#[test]
fn roundtrip_0360_quest_mentioned() {
    roundtrip::<QuestMentioned>();
}

#[test]
fn roundtrip_0361_quest_objective_progress() {
    roundtrip::<QuestObjectiveProgress>();
}

#[test]
fn roundtrip_0362_quest_periodic_reset() {
    roundtrip::<QuestPeriodicReset>();
}

#[test]
fn roundtrip_0363_quest_share_offer() {
    roundtrip::<QuestShareOffer>();
}

#[test]
fn roundtrip_0364_quest_track() {
    roundtrip::<QuestTrack>();
}

#[test]
fn roundtrip_0365_quest_retry() {
    roundtrip::<QuestRetry>();
}

#[test]
fn roundtrip_036a_enter_world_handoff() {
    roundtrip::<EnterWorldHandoff>();
}

#[test]
fn roundtrip_037e_emote() {
    roundtrip::<Emote>();
}

#[test]
fn roundtrip_037f_unit_emote() {
    roundtrip::<UnitEmote>();
}

#[test]
fn roundtrip_038b_costume_forget_unlocked_item() {
    roundtrip::<CostumeForgetUnlockedItem>();
}

#[test]
fn roundtrip_038c_world_envelope() {
    roundtrip::<WorldEnvelope>();
}

#[test]
fn roundtrip_03b3_friendship_add_by_identity() {
    roundtrip::<FriendshipAddByIdentity>();
}

#[test]
fn roundtrip_03b4_friendship_add_by_name() {
    roundtrip::<FriendshipAddByName>();
}

#[test]
fn roundtrip_03b5_friendship_added() {
    roundtrip::<FriendshipAdded>();
}

#[test]
fn roundtrip_03ba_friendship_invites_snapshot() {
    roundtrip::<FriendshipInvitesSnapshot>();
}

#[test]
fn roundtrip_03bb_friendship_invite_removed() {
    roundtrip::<FriendshipInviteRemoved>();
}

#[test]
fn roundtrip_03bc_friendship_invite_respond() {
    roundtrip::<FriendshipInviteRespond>();
}

#[test]
fn roundtrip_03bd_friendship_invites_mark_seen() {
    roundtrip::<FriendshipInvitesMarkSeen>();
}

#[test]
fn roundtrip_03be_friendship_snapshot() {
    roundtrip::<FriendshipSnapshot>();
}

#[test]
fn roundtrip_03c1_friendship_remove_by_identity() {
    roundtrip::<FriendshipRemoveByIdentity>();
}

#[test]
fn roundtrip_03c2_friendship_remove_by_name() {
    roundtrip::<FriendshipRemoveByName>();
}

#[test]
fn roundtrip_03c3_friendship_removed() {
    roundtrip::<FriendshipRemoved>();
}

#[test]
fn roundtrip_03c4_friendship_result() {
    roundtrip::<FriendshipResult>();
}

#[test]
fn roundtrip_03ca_friendship_online_status_update() {
    roundtrip::<FriendshipOnlineStatusUpdate>();
}

#[test]
fn roundtrip_03cd_fortunes_flip_card_request() {
    roundtrip::<FortunesFlipCardRequest>();
}

#[test]
fn roundtrip_03cf_fortunes_card_flip_update() {
    roundtrip::<FortunesCardFlipUpdate>();
}

#[test]
fn roundtrip_03d0_fortunes_error_or_status() {
    roundtrip::<FortunesErrorOrStatus>();
}

#[test]
fn roundtrip_03d1_fortunes_session_and_draw_result() {
    roundtrip::<FortunesSessionAndDrawResult>();
}

#[test]
fn roundtrip_03d2_fortunes_loot_pool_snapshot() {
    roundtrip::<FortunesLootPoolSnapshot>();
}

#[test]
fn roundtrip_03d3_fortunes_open_session_request() {
    roundtrip::<FortunesOpenSessionRequest>();
}

#[test]
fn roundtrip_03d4_fortunes_spend_coin_request() {
    roundtrip::<FortunesSpendCoinRequest>();
}

#[test]
fn roundtrip_03db_realm_redirect() {
    roundtrip::<RealmRedirect>();
}

#[test]
fn roundtrip_03dc_inbound_world_envelope() {
    roundtrip::<InboundWorldEnvelope>();
}

#[test]
fn roundtrip_03e1_realm_broadcast() {
    roundtrip::<RealmBroadcast>();
}

#[test]
fn roundtrip_03ef_login_blob() {
    roundtrip::<LoginBlob>();
}

#[test]
fn roundtrip_0405_group_member_added() {
    roundtrip::<GroupMemberAdded>();
}

#[test]
fn roundtrip_0406_group_set_flags() {
    roundtrip::<GroupSetFlags>();
}

#[test]
fn roundtrip_0408_group_set_member_flags() {
    roundtrip::<GroupSetMemberFlags>();
}

#[test]
fn roundtrip_0410_group_flags_changed() {
    roundtrip::<GroupFlagsChanged>();
}

#[test]
fn roundtrip_0412_group_set_instance_difficulty() {
    roundtrip::<GroupSetInstanceDifficulty>();
}

#[test]
fn roundtrip_0416_group_invite() {
    roundtrip::<GroupInvite>();
}

#[test]
fn roundtrip_041a_group_invite_response() {
    roundtrip::<GroupInviteResponse>();
}

#[test]
fn roundtrip_041d_group_invite_result() {
    roundtrip::<GroupInviteResult>();
}

#[test]
fn roundtrip_041f_group_invited() {
    roundtrip::<GroupInvited>();
}

#[test]
fn roundtrip_0427_group_joined() {
    roundtrip::<GroupJoined>();
}

#[test]
fn roundtrip_0428_group_kick() {
    roundtrip::<GroupKick>();
}

#[test]
fn roundtrip_042b_group_leave() {
    roundtrip::<GroupLeave>();
}

#[test]
fn roundtrip_042d_group_left() {
    roundtrip::<GroupLeft>();
}

#[test]
fn roundtrip_042e_group_set_loot_rules() {
    roundtrip::<GroupSetLootRules>();
}

#[test]
fn roundtrip_042f_group_loot_rules_changed() {
    roundtrip::<GroupLootRulesChanged>();
}

#[test]
fn roundtrip_0432_group_set_target_marker() {
    roundtrip::<GroupSetTargetMarker>();
}

#[test]
fn roundtrip_0437_group_member_flags_changed() {
    roundtrip::<GroupMemberFlagsChanged>();
}

#[test]
fn roundtrip_0443_group_action_result() {
    roundtrip::<GroupActionResult>();
}

#[test]
fn roundtrip_0446_group_promote() {
    roundtrip::<GroupPromote>();
}

#[test]
fn roundtrip_0447_group_leader_changed() {
    roundtrip::<GroupLeaderChanged>();
}

#[test]
fn roundtrip_044a_group_ready_check_start() {
    roundtrip::<GroupReadyCheckStart>();
}

#[test]
fn roundtrip_044c_group_ready_check_started() {
    roundtrip::<GroupReadyCheckStarted>();
}

#[test]
fn roundtrip_0450_group_member_removed() {
    roundtrip::<GroupMemberRemoved>();
}

#[test]
fn roundtrip_045b_group_target_marker_set() {
    roundtrip::<GroupTargetMarkerSet>();
}

#[test]
fn roundtrip_045e_quest_share_response() {
    roundtrip::<QuestShareResponse>();
}

#[test]
fn roundtrip_045f_quest_share() {
    roundtrip::<QuestShare>();
}

#[test]
fn roundtrip_0461_quest_share_result() {
    roundtrip::<QuestShareResult>();
}

#[test]
fn roundtrip_0466_group_member_stats() {
    roundtrip::<GroupMemberStats>();
}

#[test]
fn roundtrip_0467_group_member_place() {
    roundtrip::<GroupMemberPlace>();
}

#[test]
fn roundtrip_0469_group_member_positions() {
    roundtrip::<GroupMemberPositions>();
}

#[test]
fn roundtrip_04db_ability_button() {
    roundtrip::<AbilityButton>();
}

#[test]
fn roundtrip_04dd_housing_placed_residences() {
    roundtrip::<HousingPlacedResidences>();
}

#[test]
fn roundtrip_04de_housing_decor_records() {
    roundtrip::<HousingDecorRecords>();
}

#[test]
fn roundtrip_04df_housing_residence_records() {
    roundtrip::<HousingResidenceRecords>();
}

#[test]
fn roundtrip_04e1_housing_plot_records() {
    roundtrip::<HousingPlotRecords>();
}

#[test]
fn roundtrip_04e6_housing_decor_prop_transform() {
    roundtrip::<HousingDecorPropTransform>();
}

#[test]
fn roundtrip_04e7_deposit_decor_item() {
    roundtrip::<DepositDecorItem>();
}

#[test]
fn roundtrip_04ea_request_community_remove_residence() {
    roundtrip::<RequestCommunityRemoveResidence>();
}

#[test]
fn roundtrip_04ec_crate_all_decor() {
    roundtrip::<CrateAllDecor>();
}

#[test]
fn roundtrip_04ed_housing_unsent04_e_d() {
    roundtrip::<HousingUnsent04ED>();
}

#[test]
fn roundtrip_04f5_donate_decor_to_community() {
    roundtrip::<DonateDecorToCommunity>();
}

#[test]
fn roundtrip_04fe_housing_harvest_items_sent() {
    roundtrip::<HousingHarvestItemsSent>();
}

#[test]
fn roundtrip_0501_housing_neighborhood_name() {
    roundtrip::<HousingNeighborhoodName>();
}

#[test]
fn roundtrip_0504_housing_unsent0504() {
    roundtrip::<HousingUnsent0504>();
}

#[test]
fn roundtrip_0506_housing_neighborhood_records() {
    roundtrip::<HousingNeighborhoodRecords>();
}

#[test]
fn roundtrip_0507_housing_neighbor_records() {
    roundtrip::<HousingNeighborRecords>();
}

#[test]
fn roundtrip_0508_housing_plug_catalog() {
    roundtrip::<HousingPlugCatalog>();
}

#[test]
fn roundtrip_050a_modify_residence_decor() {
    roundtrip::<ModifyResidenceDecor>();
}

#[test]
fn roundtrip_050b_update_housing_decor() {
    roundtrip::<UpdateHousingDecor>();
}

#[test]
fn roundtrip_050d_update_interior_wallpaper() {
    roundtrip::<UpdateInteriorWallpaper>();
}

#[test]
fn roundtrip_050e_set_residence_options() {
    roundtrip::<SetResidenceOptions>();
}

#[test]
fn roundtrip_0510_update_housing_plug() {
    roundtrip::<UpdateHousingPlug>();
}

#[test]
fn roundtrip_0512_invite_housing_neighbor() {
    roundtrip::<InviteHousingNeighbor>();
}

#[test]
fn roundtrip_0513_answer_neighbor_invite() {
    roundtrip::<AnswerNeighborInvite>();
}

#[test]
fn roundtrip_0514_housing_neighbor_invite() {
    roundtrip::<HousingNeighborInvite>();
}

#[test]
fn roundtrip_0515_evict_housing_neighbor() {
    roundtrip::<EvictHousingNeighbor>();
}

#[test]
fn roundtrip_0516_housing_neighbor_entry0516() {
    roundtrip::<HousingNeighborEntry0516>();
}

#[test]
fn roundtrip_0518_set_neighbor_permission() {
    roundtrip::<SetNeighborPermission>();
}

#[test]
fn roundtrip_0519_housing_neighbor_update() {
    roundtrip::<HousingNeighborUpdate>();
}

#[test]
fn roundtrip_051f_housing_plot_decor_crated() {
    roundtrip::<HousingPlotDecorCrated>();
}

#[test]
fn roundtrip_0522_housing_unsent0522() {
    roundtrip::<HousingUnsent0522>();
}

#[test]
fn roundtrip_0523_housing_unsent0523() {
    roundtrip::<HousingUnsent0523>();
}

#[test]
fn roundtrip_0525_request_plug_catalog() {
    roundtrip::<RequestPlugCatalog>();
}

#[test]
fn roundtrip_0526_housing_community_search_records() {
    roundtrip::<HousingCommunitySearchRecords>();
}

#[test]
fn roundtrip_0527_housing_residence_search_records() {
    roundtrip::<HousingResidenceSearchRecords>();
}

#[test]
fn roundtrip_0529_rename_residence() {
    roundtrip::<RenameResidence>();
}

#[test]
fn roundtrip_052a_request_housing_placed_residences() {
    roundtrip::<RequestHousingPlacedResidences>();
}

#[test]
fn roundtrip_052b_request_community_placement() {
    roundtrip::<RequestCommunityPlacement>();
}

#[test]
fn roundtrip_052c_request_random_community_list() {
    roundtrip::<RequestRandomCommunityList>();
}

#[test]
fn roundtrip_052d_request_random_residence_list() {
    roundtrip::<RequestRandomResidenceList>();
}

#[test]
fn roundtrip_052e_request_return_home() {
    roundtrip::<RequestReturnHome>();
}

#[test]
fn roundtrip_052f_housing_unnamed052_f() {
    roundtrip::<HousingUnnamed052F>();
}

#[test]
fn roundtrip_0531_visit_housing_residence() {
    roundtrip::<VisitHousingResidence>();
}

#[test]
fn roundtrip_0533_housing_residence_privilege() {
    roundtrip::<HousingResidencePrivilege>();
}

#[test]
fn roundtrip_0536_housing_result() {
    roundtrip::<HousingResult>();
}

#[test]
fn roundtrip_0538_set_community_privacy() {
    roundtrip::<SetCommunityPrivacy>();
}

#[test]
fn roundtrip_053a_bind_housing_decor_unit() {
    roundtrip::<BindHousingDecorUnit>();
}

#[test]
fn roundtrip_053b_housing_plot_presentation_update() {
    roundtrip::<HousingPlotPresentationUpdate>();
}

#[test]
fn roundtrip_053c_set_residence_edit_mode() {
    roundtrip::<SetResidenceEditMode>();
}

#[test]
fn roundtrip_0552_inspect_unit_request() {
    roundtrip::<InspectUnitRequest>();
}

#[test]
fn roundtrip_0553_inspect_unit_response() {
    roundtrip::<InspectUnitResponse>();
}

#[test]
fn roundtrip_0567_item_flags() {
    roundtrip::<ItemFlags>();
}

#[test]
fn roundtrip_0568_item_swap() {
    roundtrip::<ItemSwap>();
}

#[test]
fn roundtrip_0569_item_move() {
    roundtrip::<ItemMove>();
}

#[test]
fn roundtrip_056a_item_operation_error() {
    roundtrip::<ItemOperationError>();
}

#[test]
fn roundtrip_056b_item_instance_data() {
    roundtrip::<ItemInstanceData>();
}

#[test]
fn roundtrip_056c_item_multipliers() {
    roundtrip::<ItemMultipliers>();
}

#[test]
fn roundtrip_056d_item_slot_values() {
    roundtrip::<ItemSlotValues>();
}

#[test]
fn roundtrip_056f_input_key_set() {
    roundtrip_codec::<InputKeySet>();
}

#[test]
fn roundtrip_0570_input_key_set_request() {
    roundtrip::<InputKeySetRequest>();
}

#[test]
fn roundtrip_057c_leave_pending_removal_instance() {
    roundtrip::<LeavePendingRemovalInstance>();
}

#[test]
fn roundtrip_058f_session_auth() {
    roundtrip::<SessionAuth>();
}

#[test]
fn roundtrip_0591_login_flag() {
    roundtrip::<LoginFlag>();
}

#[test]
fn roundtrip_0592_login_request() {
    roundtrip::<LoginRequest>();
}

#[test]
fn roundtrip_0594_leave_world() {
    roundtrip::<LeaveWorld>();
}

#[test]
fn roundtrip_0597_character_info_request() {
    roundtrip::<CharacterInfoRequest>();
}

#[test]
fn roundtrip_0598_character_name_reply() {
    roundtrip::<CharacterNameReply>();
}

#[test]
fn roundtrip_0599_character_info_reply() {
    roundtrip::<CharacterInfoReply>();
}

#[test]
fn roundtrip_05a2_mail_action_result() {
    roundtrip::<MailActionResult>();
}

#[test]
fn roundtrip_05a3_mail_list() {
    roundtrip::<MailList>();
}

#[test]
fn roundtrip_05a7_mail_removed() {
    roundtrip::<MailRemoved>();
}

#[test]
fn roundtrip_05a8_mail_attachment_taken() {
    roundtrip::<MailAttachmentTaken>();
}

#[test]
fn roundtrip_05b2_matching_role_check_response() {
    roundtrip::<MatchingRoleCheckResponse>();
}

#[test]
fn roundtrip_05b4_leave_all_queues() {
    roundtrip::<LeaveAllQueues>();
}

#[test]
fn roundtrip_05b5_leave_queue() {
    roundtrip::<LeaveQueue>();
}

#[test]
fn roundtrip_05b6_leave_queue_as_group() {
    roundtrip::<LeaveQueueAsGroup>();
}

#[test]
fn roundtrip_05bc_match_ready_cancel() {
    roundtrip::<MatchReadyCancel>();
}

#[test]
fn roundtrip_05be_match_finished() {
    roundtrip::<MatchFinished>();
}

#[test]
fn roundtrip_05bf_match_entered() {
    roundtrip::<MatchEntered>();
}

#[test]
fn roundtrip_05c0_match_exited() {
    roundtrip::<MatchExited>();
}

#[test]
fn roundtrip_05c4_match_ready_in_progress() {
    roundtrip::<MatchReadyInProgress>();
}

#[test]
fn roundtrip_05c6_match_joined() {
    roundtrip::<MatchJoined>();
}

#[test]
fn roundtrip_05c8_match_ready_response() {
    roundtrip::<MatchReadyResponse>();
}

#[test]
fn roundtrip_05ca_match_ready() {
    roundtrip::<MatchReady>();
}

#[test]
fn roundtrip_05cc_pending_member_update() {
    roundtrip::<PendingMemberUpdate>();
}

#[test]
fn roundtrip_05d5_look_for_match_replacements() {
    roundtrip::<LookForMatchReplacements>();
}

#[test]
fn roundtrip_05da_leave_game() {
    roundtrip::<LeaveGame>();
}

#[test]
fn roundtrip_05dc_match_left() {
    roundtrip::<MatchLeft>();
}

#[test]
fn roundtrip_05df_queue_joined() {
    roundtrip::<QueueJoined>();
}

#[test]
fn roundtrip_05e1_queue_result() {
    roundtrip::<QueueResult>();
}

#[test]
fn roundtrip_05e3_queue_state() {
    roundtrip::<QueueState>();
}

#[test]
fn roundtrip_05ef_queue_for_match() {
    roundtrip::<QueueForMatch>();
}

#[test]
fn roundtrip_05f1_role_check_started() {
    roundtrip::<RoleCheckStarted>();
}

#[test]
fn roundtrip_05f2_match_looking_for_replacements() {
    roundtrip::<MatchLookingForReplacements>();
}

#[test]
fn roundtrip_05f3_queue_party_for_match() {
    roundtrip::<QueuePartyForMatch>();
}

#[test]
fn roundtrip_05f8_queue_random_match() {
    roundtrip::<QueueRandomMatch>();
}

#[test]
fn roundtrip_05f9_queue_random_party_match() {
    roundtrip::<QueueRandomPartyMatch>();
}

#[test]
fn roundtrip_0602_stop_looking_for_match_replacements() {
    roundtrip::<StopLookingForMatchReplacements>();
}

#[test]
fn roundtrip_0604_match_stopped_looking_for_replacements() {
    roundtrip::<MatchStoppedLookingForReplacements>();
}

#[test]
fn roundtrip_0606_transfer_into_match() {
    roundtrip::<TransferIntoMatch>();
}

#[test]
fn roundtrip_0634_movement_control_mode() {
    roundtrip::<MovementControlMode>();
}

#[test]
fn roundtrip_0635_control_ack() {
    roundtrip::<ControlAck>();
}

#[test]
fn roundtrip_0636_set_controlled_unit() {
    roundtrip::<SetControlledUnit>();
}

#[test]
fn roundtrip_0637_client_unit_commands() {
    roundtrip::<ClientUnitCommands>();
}

#[test]
fn roundtrip_0638_unit_commands() {
    roundtrip::<UnitCommands>();
}

#[test]
fn roundtrip_0639_control_revoked() {
    roundtrip::<ControlRevoked>();
}

#[test]
fn roundtrip_063a_zone_changed() {
    roundtrip::<ZoneChanged>();
}

#[test]
fn roundtrip_063b_client_option_value() {
    roundtrip::<ClientOptionValue>();
}

#[test]
fn roundtrip_063d_login_failure() {
    roundtrip::<LoginFailure>();
}

#[test]
fn roundtrip_0640_disabled_gameplay_systems() {
    roundtrip::<DisabledGameplaySystems>();
}

#[test]
fn roundtrip_0642_prerequisite_failure() {
    roundtrip::<PrerequisiteFailure>();
}

#[test]
fn roundtrip_0667_experimentation_open() {
    roundtrip::<ExperimentationOpen>();
}

#[test]
fn roundtrip_0669_scan_bot_state() {
    roundtrip::<ScanBotState>();
}

#[test]
fn roundtrip_066a_experimentation_solved() {
    roundtrip::<ExperimentationSolved>();
}

#[test]
fn roundtrip_066c_settler_build_result() {
    roundtrip::<SettlerBuildResult>();
}

#[test]
fn roundtrip_066d_settler_depot_open() {
    roundtrip::<SettlerDepotOpen>();
}

#[test]
fn roundtrip_066e_settler_hub_status() {
    roundtrip::<SettlerHubStatus>();
}

#[test]
fn roundtrip_066f_settler_hub_reward() {
    roundtrip::<SettlerHubReward>();
}

#[test]
fn roundtrip_0670_settler_build_tier() {
    roundtrip::<SettlerBuildTier>();
}

#[test]
fn roundtrip_0671_settler_group_status() {
    roundtrip::<SettlerGroupStatus>();
}

#[test]
fn roundtrip_0672_settler_improvement_used() {
    roundtrip::<SettlerImprovementUsed>();
}

#[test]
fn roundtrip_0673_settler_infrastructure_complete() {
    roundtrip::<SettlerInfrastructureComplete>();
}

#[test]
fn roundtrip_0674_settler_infrastructure_update() {
    roundtrip::<SettlerInfrastructureUpdate>();
}

#[test]
fn roundtrip_0675_settler_infrastructure_started() {
    roundtrip::<SettlerInfrastructureStarted>();
}

#[test]
fn roundtrip_0676_soldier_build_open() {
    roundtrip::<SoldierBuildOpen>();
}

#[test]
fn roundtrip_0677_soldier_orders_text() {
    roundtrip::<SoldierOrdersText>();
}

#[test]
fn roundtrip_0678_soldier_holdout_unit_add() {
    roundtrip::<SoldierHoldoutUnitAdd>();
}

#[test]
fn roundtrip_0679_soldier_holdout_next_wave() {
    roundtrip::<SoldierHoldoutNextWave>();
}

#[test]
fn roundtrip_067a_soldier_holdout_unit_remove() {
    roundtrip::<SoldierHoldoutUnitRemove>();
}

#[test]
fn roundtrip_067b_soldier_holdout_status() {
    roundtrip::<SoldierHoldoutStatus>();
}

#[test]
fn roundtrip_067c_soldier_holdout_end() {
    roundtrip::<SoldierHoldoutEnd>();
}

#[test]
fn roundtrip_067d_soldier_build_request() {
    roundtrip::<SoldierBuildRequest>();
}

#[test]
fn roundtrip_067e_soldier_whack_a_mole_burrows() {
    roundtrip::<SoldierWhackAMoleBurrows>();
}

#[test]
fn roundtrip_067f_soldier_holdout_death() {
    roundtrip::<SoldierHoldoutDeath>();
}

#[test]
fn roundtrip_0680_soldier_build_credits() {
    roundtrip::<SoldierBuildCredits>();
}

#[test]
fn roundtrip_0681_soldier_tower_built() {
    roundtrip::<SoldierTowerBuilt>();
}

#[test]
fn roundtrip_0687_cancel_pending_world_removal0687() {
    roundtrip::<CancelPendingWorldRemoval0687>();
}

#[test]
fn roundtrip_0688_cancel_pending_world_removal0688() {
    roundtrip::<CancelPendingWorldRemoval0688>();
}

#[test]
fn roundtrip_0689_pending_world_removal_warning() {
    roundtrip::<PendingWorldRemovalWarning>();
}

#[test]
fn roundtrip_068a_action_bar_unit_pet_command() {
    roundtrip::<ActionBarUnitPetCommand>();
}

#[test]
fn roundtrip_068c_scan_bot_name() {
    roundtrip::<ScanBotName>();
}

#[test]
fn roundtrip_068d_pet_flair_unlocked() {
    roundtrip::<PetFlairUnlocked>();
}

#[test]
fn roundtrip_068e_pet_set_stance() {
    roundtrip::<PetSetStance>();
}

#[test]
fn roundtrip_068f_pet_stance_changed() {
    roundtrip::<PetStanceChanged>();
}

#[test]
fn roundtrip_0693_played_time_request() {
    roundtrip::<PlayedTimeRequest>();
}

#[test]
fn roundtrip_0694_played_time_response() {
    roundtrip::<PlayedTimeResponse>();
}

#[test]
fn roundtrip_06b2_path_change_request() {
    roundtrip::<PathChangeRequest>();
}

#[test]
fn roundtrip_06b3_path_change_result() {
    roundtrip::<PathChangeResult>();
}

#[test]
fn roundtrip_06b4_path_refresh() {
    roundtrip::<PathRefresh>();
}

#[test]
fn roundtrip_06b5_path_episode_snapshot() {
    roundtrip::<PathEpisodeSnapshot>();
}

#[test]
fn roundtrip_06b6_scavenger_clue_unit_remove() {
    roundtrip::<ScavengerClueUnitRemove>();
}

#[test]
fn roundtrip_06b7_scavenger_clue_remove() {
    roundtrip::<ScavengerClueRemove>();
}

#[test]
fn roundtrip_06b8_scavenger_clue_location() {
    roundtrip::<ScavengerClueLocation>();
}

#[test]
fn roundtrip_06b9_scavenger_clue_units() {
    roundtrip::<ScavengerClueUnits>();
}

#[test]
fn roundtrip_06ba_path_missions_unlocked() {
    roundtrip::<PathMissionsUnlocked>();
}

#[test]
fn roundtrip_06bb_path_mission_update() {
    roundtrip::<PathMissionUpdate>();
}

#[test]
fn roundtrip_06bc_path_initialization() {
    roundtrip::<PathInitialization>();
}

#[test]
fn roundtrip_06bd_path_unlock_request() {
    roundtrip::<PathUnlockRequest>();
}

#[test]
fn roundtrip_06be_path_unlock_result() {
    roundtrip::<PathUnlockResult>();
}

#[test]
fn roundtrip_06bf_path_set_current_episode() {
    roundtrip::<PathSetCurrentEpisode>();
}

#[test]
fn roundtrip_06e7_p_t_r_character_copy() {
    roundtrip::<PTRCharacterCopy>();
}

#[test]
fn roundtrip_06ea_p_t_r_character_copy_queued() {
    roundtrip::<PTRCharacterCopyQueued>();
}

#[test]
fn roundtrip_06ee_public_event_cast_vote() {
    roundtrip::<PublicEventCastVote>();
}

#[test]
fn roundtrip_06f1_public_event_vote_start() {
    roundtrip::<PublicEventVoteStart>();
}

#[test]
fn roundtrip_06fd_public_event_vote_end() {
    roundtrip::<PublicEventVoteEnd>();
}

#[test]
fn roundtrip_06fe_public_event_vote_sync() {
    roundtrip::<PublicEventVoteSync>();
}

#[test]
fn roundtrip_06ff_public_event_vote_tallied() {
    roundtrip::<PublicEventVoteTallied>();
}

#[test]
fn roundtrip_0715_queue_finished() {
    roundtrip::<QueueFinished>();
}

#[test]
fn roundtrip_0717_queue_status() {
    roundtrip::<QueueStatus>();
}

#[test]
fn roundtrip_071b_random_roll_request() {
    roundtrip::<RandomRollRequest>();
}

#[test]
fn roundtrip_071c_random_roll_result() {
    roundtrip::<RandomRollResult>();
}

#[test]
fn roundtrip_071d_cinematic_camera_vector_report() {
    roundtrip::<CinematicCameraVectorReport>();
}

#[test]
fn roundtrip_071e_cinematic_camera_spline_report() {
    roundtrip::<CinematicCameraSplineReport>();
}

#[test]
fn roundtrip_071f_cinematic_camera_unit_report() {
    roundtrip::<CinematicCameraUnitReport>();
}

#[test]
fn roundtrip_0720_cinematic_state() {
    roundtrip::<CinematicState>();
}

#[test]
fn roundtrip_0721_cinematic_white_out_finished() {
    roundtrip::<CinematicWhiteOutFinished>();
}

#[test]
fn roundtrip_0738_localized_floater() {
    roundtrip::<LocalizedFloater>();
}

#[test]
fn roundtrip_073a_communicator_text() {
    roundtrip::<CommunicatorText>();
}

#[test]
fn roundtrip_0753_unit_say() {
    roundtrip::<UnitSay>();
}

#[test]
fn roundtrip_0755_unit_dialog_blocked() {
    roundtrip::<UnitDialogBlocked>();
}

#[test]
fn roundtrip_0757_communicator_message() {
    roundtrip::<CommunicatorMessage>();
}

#[test]
fn roundtrip_075a_story_panel_by_id() {
    roundtrip::<StoryPanelById>();
}

#[test]
fn roundtrip_075b_story_panel_text() {
    roundtrip::<StoryPanelText>();
}

#[test]
fn roundtrip_075c_unit_yell() {
    roundtrip::<UnitYell>();
}

#[test]
fn roundtrip_0761_realm_list() {
    roundtrip::<RealmList>();
}

#[test]
fn roundtrip_0765_realm_transfer_result() {
    roundtrip::<RealmTransferResult>();
}

#[test]
fn roundtrip_077f_pet_despawned() {
    roundtrip::<PetDespawned>();
}

#[test]
fn roundtrip_0786_character_rename() {
    roundtrip::<CharacterRename>();
}

#[test]
fn roundtrip_078e_set_character_title() {
    roundtrip::<SetCharacterTitle>();
}

#[test]
fn roundtrip_078f_claim_daily_login_rewards() {
    roundtrip::<ClaimDailyLoginRewards>();
}

#[test]
fn roundtrip_0793_open_fortunes_world_notify() {
    roundtrip::<OpenFortunesWorldNotify>();
}

#[test]
fn roundtrip_079e_claim_premium_lockbox_key() {
    roundtrip::<ClaimPremiumLockboxKey>();
}

#[test]
fn roundtrip_07a1_realm_join_redirect() {
    roundtrip::<RealmJoinRedirect>();
}

#[test]
fn roundtrip_07a4_realm_list_refresh_request() {
    roundtrip::<RealmListRefreshRequest>();
}

#[test]
fn roundtrip_07b4_reset_instances_slash_request() {
    roundtrip::<ResetInstancesSlashRequest>();
}

#[test]
fn roundtrip_07cd_reward_track_entry_update() {
    roundtrip::<RewardTrackEntryUpdate>();
}

#[test]
fn roundtrip_07ce_claim_reward_track_point() {
    roundtrip::<ClaimRewardTrackPoint>();
}

#[test]
fn roundtrip_07cf_choose_active_reward_track() {
    roundtrip::<ChooseActiveRewardTrack>();
}

#[test]
fn roundtrip_07d3_reward_tracks_snapshot() {
    roundtrip::<RewardTracksSnapshot>();
}

#[test]
fn roundtrip_07d5_reward_track_progress_update() {
    roundtrip::<RewardTrackProgressUpdate>();
}

#[test]
fn roundtrip_07dd_character_select() {
    roundtrip::<CharacterSelect>();
}

#[test]
fn roundtrip_07df_select_realm() {
    roundtrip::<SelectRealm>();
}

#[test]
fn roundtrip_07e0_character_list_request() {
    roundtrip::<CharacterListRequest>();
}

#[test]
fn roundtrip_07ea_set_interaction() {
    roundtrip::<SetInteraction>();
}

#[test]
fn roundtrip_07ed_pet_set_flair_in_slot() {
    roundtrip::<PetSetFlairInSlot>();
}

#[test]
fn roundtrip_07f2_loot_list() {
    roundtrip::<LootList>();
}

#[test]
fn roundtrip_07f4_spell_go() {
    roundtrip::<SpellGo>();
}

#[test]
fn roundtrip_07f5_spell_effect_removed() {
    roundtrip::<SpellEffectRemoved>();
}

#[test]
fn roundtrip_07f6_spell_reflected_damage() {
    roundtrip::<SpellReflectedDamage>();
}

#[test]
fn roundtrip_07f7_player_effect_removed() {
    roundtrip::<PlayerEffectRemoved>();
}

#[test]
fn roundtrip_07f8_spell_effect_damage_list() {
    roundtrip::<SpellEffectDamageList>();
}

#[test]
fn roundtrip_07f9_spell_finish_with_reason() {
    roundtrip::<SpellFinishWithReason>();
}

#[test]
fn roundtrip_07fa_spell_failed() {
    roundtrip::<SpellFailed>();
}

#[test]
fn roundtrip_07fb_spell_target_results() {
    roundtrip::<SpellTargetResults>();
}

#[test]
fn roundtrip_07fc_spell_cast_result() {
    roundtrip::<SpellCastResult>();
}

#[test]
fn roundtrip_07fd_spell_start_own() {
    roundtrip::<SpellStartOwn>();
}

#[test]
fn roundtrip_07fe_spell_finish() {
    roundtrip::<SpellFinish>();
}

#[test]
fn roundtrip_07ff_spell_start() {
    roundtrip::<SpellStart>();
}

#[test]
fn roundtrip_0801_cancel_cast() {
    roundtrip::<CancelCast>();
}

#[test]
fn roundtrip_0802_cancel_buff() {
    roundtrip::<CancelBuff>();
}

#[test]
fn roundtrip_0804_spell_cooldown() {
    roundtrip::<SpellCooldown>();
}

#[test]
fn roundtrip_080e_spell_cooldowns_cleared() {
    roundtrip::<SpellCooldownsCleared>();
}

#[test]
fn roundtrip_080f_spell_target_duration_reset() {
    roundtrip::<SpellTargetDurationReset>();
}

#[test]
fn roundtrip_0810_spell_target_stacks() {
    roundtrip::<SpellTargetStacks>();
}

#[test]
fn roundtrip_0811_spell_targets_removed() {
    roundtrip::<SpellTargetsRemoved>();
}

#[test]
fn roundtrip_0812_spell_effect_duration() {
    roundtrip::<SpellEffectDuration>();
}

#[test]
fn roundtrip_0813_spell_target_stack_removed() {
    roundtrip::<SpellTargetStackRemoved>();
}

#[test]
fn roundtrip_0814_spell_threshold_clear() {
    roundtrip::<SpellThresholdClear>();
}

#[test]
fn roundtrip_0815_spell_threshold_cancel() {
    roundtrip::<SpellThresholdCancel>();
}

#[test]
fn roundtrip_0816_spell_threshold_start() {
    roundtrip::<SpellThresholdStart>();
}

#[test]
fn roundtrip_0817_spell_threshold_update() {
    roundtrip::<SpellThresholdUpdate>();
}

#[test]
fn roundtrip_0818_spell_target_added() {
    roundtrip::<SpellTargetAdded>();
}

#[test]
fn roundtrip_0819_spell_target_effects_expired() {
    roundtrip::<SpellTargetEffectsExpired>();
}

#[test]
fn roundtrip_0828_storefront_gift_offer() {
    roundtrip::<StorefrontGiftOffer>();
}

#[test]
fn roundtrip_082a_storefront_purchase_offer() {
    roundtrip::<StorefrontPurchaseOffer>();
}

#[test]
fn roundtrip_082d_storefront_catalog_request() {
    roundtrip::<StorefrontCatalogRequest>();
}

#[test]
fn roundtrip_082e_storefront_history_request() {
    roundtrip::<StorefrontHistoryRequest>();
}

#[test]
fn roundtrip_0830_report_bug() {
    roundtrip::<ReportBug>();
}

#[test]
fn roundtrip_0831_support_stuck() {
    roundtrip::<SupportStuck>();
}

#[test]
fn roundtrip_0839_take_account_item() {
    roundtrip::<TakeAccountItem>();
}

#[test]
fn roundtrip_083a_taxi_landing() {
    roundtrip::<TaxiLanding>();
}

#[test]
fn roundtrip_0845_server_time_of_day() {
    roundtrip::<ServerTimeOfDay>();
}

#[test]
fn roundtrip_084a_crafting_additive() {
    roundtrip::<CraftingAdditive>();
}

#[test]
fn roundtrip_084c_profession_modifiers() {
    roundtrip::<ProfessionModifiers>();
}

#[test]
fn roundtrip_084d_crafting_abandon() {
    roundtrip::<CraftingAbandon>();
}

#[test]
fn roundtrip_084e_tradeskill_pick_talent() {
    roundtrip::<TradeskillPickTalent>();
}

#[test]
fn roundtrip_084f_crafting_complete_circuit() {
    roundtrip::<CraftingCompleteCircuit>();
}

#[test]
fn roundtrip_0850_crafting_complete() {
    roundtrip::<CraftingComplete>();
}

#[test]
fn roundtrip_0851_crafting_craft_item_catalyst() {
    roundtrip::<CraftingCraftItemCatalyst>();
}

#[test]
fn roundtrip_0852_crafting_craft_item() {
    roundtrip::<CraftingCraftItem>();
}

#[test]
fn roundtrip_0853_crafting_finish() {
    roundtrip::<CraftingFinish>();
}

#[test]
fn roundtrip_0854_crafting_current_craft() {
    roundtrip::<CraftingCurrentCraft>();
}

#[test]
fn roundtrip_0856_professions_load() {
    roundtrip::<ProfessionsLoad>();
}

#[test]
fn roundtrip_0857_tradeskill_learn() {
    roundtrip::<TradeskillLearn>();
}

#[test]
fn roundtrip_0858_tradeskill_reset_talents() {
    roundtrip::<TradeskillResetTalents>();
}

#[test]
fn roundtrip_0859_rune_slot_add() {
    roundtrip::<RuneSlotAdd>();
}

#[test]
fn roundtrip_085a_rune_slot_clear() {
    roundtrip::<RuneSlotClear>();
}

#[test]
fn roundtrip_085b_rune_install() {
    roundtrip::<RuneInstall>();
}

#[test]
fn roundtrip_085c_rune_slot_reroll() {
    roundtrip::<RuneSlotReroll>();
}

#[test]
fn roundtrip_085d_tradeskill_sigil_result() {
    roundtrip::<TradeskillSigilResult>();
}

#[test]
fn roundtrip_085e_schematic_remove_learned() {
    roundtrip::<SchematicRemoveLearned>();
}

#[test]
fn roundtrip_085f_schematic_add_learned() {
    roundtrip::<SchematicAddLearned>();
}

#[test]
fn roundtrip_0860_profession_update() {
    roundtrip::<ProfessionUpdate>();
}

#[test]
fn roundtrip_0861_tradeskill_relearn_cooldown() {
    roundtrip::<TradeskillRelearnCooldown>();
}

#[test]
fn roundtrip_0862_realm_transfer_destinations() {
    roundtrip::<RealmTransferDestinations>();
}

#[test]
fn roundtrip_086f_vehicle_passenger_added() {
    roundtrip::<VehiclePassengerAdded>();
}

#[test]
fn roundtrip_0876_play_unit_voice_sound() {
    roundtrip::<PlayUnitVoiceSound>();
}

#[test]
fn roundtrip_0879_unit_aware() {
    roundtrip::<UnitAware>();
}

#[test]
fn roundtrip_087f_unit_c_c_state_set() {
    roundtrip::<UnitCCStateSet>();
}

#[test]
fn roundtrip_0880_unit_c_c_state_remove() {
    roundtrip::<UnitCCStateRemove>();
}

#[test]
fn roundtrip_0889_unit_display_flags() {
    roundtrip::<UnitDisplayFlags>();
}

#[test]
fn roundtrip_088c_unit_death_state() {
    roundtrip::<UnitDeathState>();
}

#[test]
fn roundtrip_0893_duel_accepted() {
    roundtrip::<DuelAccepted>();
}

#[test]
fn roundtrip_0894_duel_finished() {
    roundtrip::<DuelFinished>();
}

#[test]
fn roundtrip_0895_duel_begin() {
    roundtrip::<DuelBegin>();
}

#[test]
fn roundtrip_0896_duel_request() {
    roundtrip::<DuelRequest>();
}

#[test]
fn roundtrip_0897_unit_evaded() {
    roundtrip::<UnitEvaded>();
}

#[test]
fn roundtrip_089a_unit_combat_state() {
    roundtrip::<UnitCombatState>();
}

#[test]
fn roundtrip_089b_unit_mount_link() {
    roundtrip::<UnitMountLink>();
}

#[test]
fn roundtrip_08a1_loot_owner_cleared() {
    roundtrip::<LootOwnerCleared>();
}

#[test]
fn roundtrip_08a2_loot_roll_choice_notice() {
    roundtrip::<LootRollChoiceNotice>();
}

#[test]
fn roundtrip_08a3_loot_roll_result() {
    roundtrip::<LootRollResult>();
}

#[test]
fn roundtrip_08a5_unit_destroyed_by_event() {
    roundtrip::<UnitDestroyedByEvent>();
}

#[test]
fn roundtrip_08a6_loot_item_notice() {
    roundtrip::<LootItemNotice>();
}

#[test]
fn roundtrip_08b2_unit_scan_creature_info() {
    roundtrip::<UnitScanCreatureInfo>();
}

#[test]
fn roundtrip_08b3_unit_scan_state() {
    roundtrip::<UnitScanState>();
}

#[test]
fn roundtrip_08b4_unit_scan_specimen_survey() {
    roundtrip::<UnitScanSpecimenSurvey>();
}

#[test]
fn roundtrip_08b5_unit_scan_field_study() {
    roundtrip::<UnitScanFieldStudy>();
}

#[test]
fn roundtrip_08b6_unit_settler_improvement_info() {
    roundtrip::<UnitSettlerImprovementInfo>();
}

#[test]
fn roundtrip_08b7_settler_hub_values() {
    roundtrip::<SettlerHubValues>();
}

#[test]
fn roundtrip_08b8_unit_path() {
    roundtrip::<UnitPath>();
}

#[test]
fn roundtrip_08c7_vehicle_passenger_removed() {
    roundtrip::<VehiclePassengerRemoved>();
}

#[test]
fn roundtrip_08f4_unit_indexed_value() {
    roundtrip::<UnitIndexedValue>();
}

#[test]
fn roundtrip_08f5_unit_stealth() {
    roundtrip::<UnitStealth>();
}

#[test]
fn roundtrip_0902_unit_unaware() {
    roundtrip::<UnitUnaware>();
}

#[test]
fn roundtrip_0905_unit_model_update() {
    roundtrip::<UnitModelUpdate>();
}

#[test]
fn roundtrip_0908_unit_target_threat() {
    roundtrip::<UnitTargetThreat>();
}

#[test]
fn roundtrip_0909_target_threat_list() {
    roundtrip::<TargetThreatList>();
}

#[test]
fn roundtrip_090a_unit_threat_entry() {
    roundtrip::<UnitThreatEntry>();
}

#[test]
fn roundtrip_090b_vendor_items() {
    roundtrip::<VendorItems>();
}

#[test]
fn roundtrip_090f_costume_unlock_item_from_inventory() {
    roundtrip::<CostumeUnlockItemFromInventory>();
}

#[test]
fn roundtrip_0914_ability_charges() {
    roundtrip::<AbilityCharges>();
}

#[test]
fn roundtrip_0919_player_counter_update() {
    roundtrip::<PlayerCounterUpdate>();
}

#[test]
fn roundtrip_092c_reward_properties() {
    roundtrip::<RewardProperties>();
}

#[test]
fn roundtrip_092f_player_health() {
    roundtrip::<PlayerHealth>();
}

#[test]
fn roundtrip_0933_unit_item_visuals() {
    roundtrip::<UnitItemVisuals>();
}

#[test]
fn roundtrip_0934_unit_affiliation_update() {
    roundtrip::<UnitAffiliationUpdate>();
}

#[test]
fn roundtrip_0935_unit_stat_float() {
    roundtrip::<UnitStatFloat>();
}

#[test]
fn roundtrip_0937_unit_health() {
    roundtrip::<UnitHealth>();
}

#[test]
fn roundtrip_0938_unit_stat_integer() {
    roundtrip::<UnitStatInteger>();
}

#[test]
fn roundtrip_093a_unit_properties() {
    roundtrip::<UnitProperties>();
}

#[test]
fn roundtrip_093c_unit_posture_state_update() {
    roundtrip::<UnitPostureStateUpdate>();
}

#[test]
fn roundtrip_093d_unit_stat_max() {
    roundtrip::<UnitStatMax>();
}

#[test]
fn roundtrip_0943_item_use_request() {
    roundtrip::<ItemUseRequest>();
}

#[test]
fn roundtrip_0966_account_currency_list() {
    roundtrip::<AccountCurrencyList>();
}

#[test]
fn roundtrip_0967_account_currency_update() {
    roundtrip::<AccountCurrencyUpdate>();
}

#[test]
fn roundtrip_096d_account_item_list() {
    roundtrip::<AccountItemList>();
}

#[test]
fn roundtrip_096e_daily_login_reward_state() {
    roundtrip::<DailyLoginRewardState>();
}

#[test]
fn roundtrip_0970_account_operation_results() {
    roundtrip::<AccountOperationResults>();
}

#[test]
fn roundtrip_0973_account_entitlement_update() {
    roundtrip::<AccountEntitlementUpdate>();
}

#[test]
fn roundtrip_0975_account_item_add() {
    roundtrip::<AccountItemAdd>();
}

#[test]
fn roundtrip_0976_account_pending_item_add() {
    roundtrip::<AccountPendingItemAdd>();
}

#[test]
fn roundtrip_0977_account_pending_items_clear() {
    roundtrip::<AccountPendingItemsClear>();
}

#[test]
fn roundtrip_0979_account_pending_items_list() {
    roundtrip::<AccountPendingItemsList>();
}

#[test]
fn roundtrip_097c_account_item_remove() {
    roundtrip::<AccountItemRemove>();
}

#[test]
fn roundtrip_097d_account_pending_item_group_remove() {
    roundtrip::<AccountPendingItemGroupRemove>();
}

#[test]
fn roundtrip_097f_account_tier() {
    roundtrip::<AccountTier>();
}

#[test]
fn roundtrip_0987_store_catalog_ready() {
    roundtrip::<StoreCatalogReady>();
}

#[test]
fn roundtrip_0988_store_catalog_header() {
    roundtrip::<StoreCatalogHeader>();
}

#[test]
fn roundtrip_0989_store_catalog_updated() {
    roundtrip::<StoreCatalogUpdated>();
}

#[test]
fn roundtrip_098b_store_catalog_offers() {
    roundtrip::<StoreCatalogOffers>();
}

#[test]
fn roundtrip_098c_store_purchase_offer_result() {
    roundtrip::<StorePurchaseOfferResult>();
}

#[test]
fn roundtrip_098d_store_gift_offer_result() {
    roundtrip::<StoreGiftOfferResult>();
}

#[test]
fn roundtrip_098e_store_purchase_history() {
    roundtrip::<StorePurchaseHistory>();
}

#[test]
fn variant_public_event_objective_extra_00_byte() {
    roundtrip_value(|g| { let mut v = PublicEventObjectiveState::arb(g); v.extra = PublicEventObjectiveExtra::Byte(PublicEventObjectiveByte::arb(g)); v }, Some((160, 3)), |v: &PublicEventObjectiveState| v.extra.tag() as u64, 0);
}

#[test]
fn variant_public_event_objective_extra_01_owning_team_id() {
    roundtrip_value(|g| { let mut v = PublicEventObjectiveState::arb(g); v.extra = PublicEventObjectiveExtra::OwningTeamId(CommandU32::arb(g)); v }, Some((160, 3)), |v: &PublicEventObjectiveState| v.extra.tag() as u64, 1);
}

#[test]
fn variant_public_event_objective_extra_02_u32_b() {
    roundtrip_value(|g| { let mut v = PublicEventObjectiveState::arb(g); v.extra = PublicEventObjectiveExtra::U32B(CommandU32::arb(g)); v }, Some((160, 3)), |v: &PublicEventObjectiveState| v.extra.tag() as u64, 2);
}

#[test]
fn variant_public_event_objective_extra_03_virtual_depot_items() {
    roundtrip_value(|g| { let mut v = PublicEventObjectiveState::arb(g); v.extra = PublicEventObjectiveExtra::VirtualDepotItems(PublicEventObjectiveCustomStats::arb(g)); v }, Some((160, 3)), |v: &PublicEventObjectiveState| v.extra.tag() as u64, 3);
}

#[test]
fn variant_store_offer_item_target_00_game_item() {
    roundtrip_value(|g| { let mut v = StoreOfferItem::arb(g); v.target = StoreOfferItemTarget::GameItem(StoreOfferItemGameItem::arb(g)); v }, Some((0, 32)), |v: &StoreOfferItem| v.target.tag() as u64, 0);
}

#[test]
fn variant_store_offer_item_target_01_subscription() {
    roundtrip_value(|g| { let mut v = StoreOfferItem::arb(g); v.target = StoreOfferItemTarget::Subscription(StoreOfferItemSubscription::arb(g)); v }, Some((0, 32)), |v: &StoreOfferItem| v.target.tag() as u64, 1);
}

#[test]
fn variant_store_offer_item_target_02_unknown2() {
    roundtrip_value(|g| { let mut v = StoreOfferItem::arb(g); v.target = StoreOfferItemTarget::Unknown2(StoreOfferItemInt::arb(g)); v }, Some((0, 32)), |v: &StoreOfferItem| v.target.tag() as u64, 2);
}

#[test]
fn variant_entity_command_body_00_set_time() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetTime(CommandU32::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 0);
}

#[test]
fn variant_entity_command_body_01_set_platform() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPlatform(CommandU32::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 1);
}

#[test]
fn variant_entity_command_body_02_set_position() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPosition(CommandVector::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 2);
}

#[test]
fn variant_entity_command_body_03_set_position_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPositionKeys(CommandVectorKeys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 3);
}

#[test]
fn variant_entity_command_body_04_set_position_path() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPositionPath(CommandPositionPath::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 4);
}

#[test]
fn variant_entity_command_body_05_set_position5() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPosition5(CommandPosition5::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 5);
}

#[test]
fn variant_entity_command_body_06_set_position6() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPosition6(CommandPosition6::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 6);
}

#[test]
fn variant_entity_command_body_07_set_position7() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetPosition7(CommandPosition7::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 7);
}

#[test]
fn variant_entity_command_body_08_set_velocity() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetVelocity(CommandHalfVector::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 8);
}

#[test]
fn variant_entity_command_body_09_set_velocity_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetVelocityKeys(CommandHalfVectorKeys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 9);
}

#[test]
fn variant_entity_command_body_10_set_velocity_defaults() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetVelocityDefaults(CommandFlag::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 10);
}

#[test]
fn variant_entity_command_body_11_set_move() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetMove(CommandHalfVector::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 11);
}

#[test]
fn variant_entity_command_body_12_set_move_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetMoveKeys(CommandHalfVectorKeys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 12);
}

#[test]
fn variant_entity_command_body_13_set_move_defaults() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetMoveDefaults(CommandFlag::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 13);
}

#[test]
fn variant_entity_command_body_14_set_rotation() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotation(CommandVector::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 14);
}

#[test]
fn variant_entity_command_body_15_set_rotation_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotationKeys(CommandVectorKeys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 15);
}

#[test]
fn variant_entity_command_body_16_set_rotation16() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotation16(CommandRotation16::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 16);
}

#[test]
fn variant_entity_command_body_17_set_rotation17() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotation17(CommandRotation17::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 17);
}

#[test]
fn variant_entity_command_body_18_set_rotation_unit() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotationUnit(CommandRotationUnit::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 18);
}

#[test]
fn variant_entity_command_body_19_set_rotation19() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotation19(CommandVector::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 19);
}

#[test]
fn variant_entity_command_body_20_set_rotation20() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotation20(CommandRotation20::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 20);
}

#[test]
fn variant_entity_command_body_21_set_rotation_defaults() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetRotationDefaults(CommandFlag::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 21);
}

#[test]
fn variant_entity_command_body_22_set_scale() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetScale(CommandHalf::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 22);
}

#[test]
fn variant_entity_command_body_23_set_scale_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetScaleKeys(CommandHalfKeys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 23);
}

#[test]
fn variant_entity_command_body_24_set_state() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetState(CommandU32::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 24);
}

#[test]
fn variant_entity_command_body_25_set_state_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetStateKeys(CommandU32Keys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 25);
}

#[test]
fn variant_entity_command_body_26_set_state_default() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetStateDefault(CommandFlag::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 26);
}

#[test]
fn variant_entity_command_body_27_set_mode() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetMode(CommandU32::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 27);
}

#[test]
fn variant_entity_command_body_28_set_mode_keys() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetModeKeys(CommandU32Keys::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 28);
}

#[test]
fn variant_entity_command_body_29_set_mode_default() {
    roundtrip_value(|g| { let mut v = EntityCommand::arb(g); v.body = EntityCommandBody::SetModeDefault(CommandFlag::arb(g)); v }, Some((0, 5)), |v: &EntityCommand| v.body.tag() as u64, 29);
}

#[test]
fn variant_spell_effect_body_00_none() {
    roundtrip_value(|g| { let mut v = SpellEffectInfo::arb(g); v.body = SpellEffectBody::None(SpellEffectFlag::arb(g)); v }, Some((115, 2)), |v: &SpellEffectInfo| v.body.tag() as u64, 0);
}

#[test]
fn variant_spell_effect_body_01_damage() {
    roundtrip_value(|g| { let mut v = SpellEffectInfo::arb(g); v.body = SpellEffectBody::Damage(DamageDescription::arb(g)); v }, Some((115, 2)), |v: &SpellEffectInfo| v.body.tag() as u64, 1);
}

#[test]
fn variant_lua_event_value_00_int() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::Int(LuaEventInt::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 0);
}

#[test]
fn variant_lua_event_value_01_string() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::String(LuaEventString::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 1);
}

#[test]
fn variant_lua_event_value_02_unit() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::Unit(LuaEventUnit::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 2);
}

#[test]
fn variant_lua_event_value_03_bool() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::Bool(LuaEventBool::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 3);
}

#[test]
fn variant_lua_event_value_04_object() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::Object(LuaEventObject::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 4);
}

#[test]
fn variant_lua_event_value_05_quest() {
    roundtrip_value(|g| { let mut v = LuaEventParam::arb(g); v.value = LuaEventValue::Quest(LuaEventQuest::arb(g)); v }, Some((0, 32)), |v: &LuaEventParam| v.value.tag() as u64, 5);
}

#[test]
fn variant_chat_format_body_00_unknown0() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::Unknown0(ChatFormatFlag::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 0);
}

#[test]
fn variant_chat_format_body_01_alien() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::Alien(ChatFormatU32::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 1);
}

#[test]
fn variant_chat_format_body_02_role_play() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::RolePlay(ChatFormatFlag::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 2);
}

#[test]
fn variant_chat_format_body_03_unknown3() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::Unknown3(ChatFormatFlag::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 3);
}

#[test]
fn variant_chat_format_body_04_item_id() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::ItemId(ChatFormatItemId::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 4);
}

#[test]
fn variant_chat_format_body_05_quest_id() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::QuestId(ChatFormatQuestId::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 5);
}

#[test]
fn variant_chat_format_body_06_archive_article() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::ArchiveArticle(ChatFormatArticleId::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 6);
}

#[test]
fn variant_chat_format_body_07_profanity() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::Profanity(ChatFormatU32::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 7);
}

#[test]
fn variant_chat_format_body_08_item_full() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::ItemFull(ChatFormatItem::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 8);
}

#[test]
fn variant_chat_format_body_09_item_guid() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::ItemGuid(ChatFormatItemGuid::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 9);
}

#[test]
fn variant_chat_format_body_10_nav_point() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::NavPoint(ChatFormatNavPoint::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 10);
}

#[test]
fn variant_chat_format_body_11_unknown11() {
    roundtrip_value(|g| { let mut v = ChatFormat::arb(g); v.body = ChatFormatBody::Unknown11(ChatFormatU32::arb(g)); v }, Some((0, 4)), |v: &ChatFormat| v.body.tag() as u64, 11);
}

#[test]
fn variant_localized_arg_body_00_creature() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::Creature(LocalizedArgCreature::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 0);
}

#[test]
fn variant_localized_arg_body_01_string() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::String(LocalizedArgString::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 1);
}

#[test]
fn variant_localized_arg_body_02_text_id() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::TextId(LocalizedArgTextId::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 2);
}

#[test]
fn variant_localized_arg_body_03_character() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::Character(LocalizedArgCharacter::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 3);
}

#[test]
fn variant_localized_arg_body_04_unit() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::Unit(LocalizedArgUnit::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 4);
}

#[test]
fn variant_localized_arg_body_05_local_player() {
    roundtrip_value(|g| { let mut v = LocalizedArg::arb(g); v.body = LocalizedArgBody::LocalPlayer(LocalizedArgPlayer::arb(g)); v }, Some((0, 3)), |v: &LocalizedArg| v.body.tag() as u64, 5);
}

#[test]
fn variant_ascii_string_body_00_short() {
    roundtrip_value(|g| { let mut v = AsciiString::arb(g); v.body = AsciiStringBody::Short(AsciiStringShort::arb(g)); v }, Some((0, 1)), |v: &AsciiString| v.body.tag() as u64, 0);
}

#[test]
fn variant_ascii_string_body_01_long() {
    roundtrip_value(|g| { let mut v = AsciiString::arb(g); v.body = AsciiStringBody::Long(AsciiStringLong::arb(g)); v }, Some((0, 1)), |v: &AsciiString| v.body.tag() as u64, 1);
}

#[test]
fn variant_register_unit_entries88_body_00_tag0() {
    roundtrip_value(|g| { let mut v = RegisterUnitEntries88::arb(g); v.body = RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0::arb(g)); v }, Some((5, 2)), |v: &RegisterUnitEntries88| v.body.tag() as u64, 0);
}

#[test]
fn variant_register_unit_entries88_body_01_tag1() {
    roundtrip_value(|g| { let mut v = RegisterUnitEntries88::arb(g); v.body = RegisterUnitEntries88Body::Tag1(RegisterUnitEntries88Tag1::arb(g)); v }, Some((5, 2)), |v: &RegisterUnitEntries88| v.body.tag() as u64, 1);
}

#[test]
fn variant_register_unit_entries88_body_02_tag2() {
    roundtrip_value(|g| { let mut v = RegisterUnitEntries88::arb(g); v.body = RegisterUnitEntries88Body::Tag2(RegisterUnitEntries88Tag2::arb(g)); v }, Some((5, 2)), |v: &RegisterUnitEntries88| v.body.tag() as u64, 2);
}

#[test]
fn variant_register_unit_record94890_body_00_bit() {
    roundtrip_value(|g| { let mut v = RegisterUnitRecord94890::arb(g); v.body_4 = RegisterUnitRecord94890Body::Bit(RegisterUnitBit::arb(g)); v }, Some((115, 2)), |v: &RegisterUnitRecord94890| v.body_4.tag() as u64, 0);
}

#[test]
fn variant_combat_log_body_00_absorption() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Absorption(CombatLogAmount::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 0);
}

#[test]
fn variant_combat_log_body_01_c_c_state() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::CCState(CombatLogCCState::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 1);
}

#[test]
fn variant_combat_log_body_02_c_c_state_break() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::CCStateBreak(CombatLogCCStateBreak::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 2);
}

#[test]
fn variant_combat_log_body_03_damage() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Damage(CombatLogDamage::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 3);
}

#[test]
fn variant_combat_log_body_04_damage_shields() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::DamageShields(CombatLogDamage::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 4);
}

#[test]
fn variant_combat_log_body_05_reflect() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Reflect(CombatLogReflect::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 5);
}

#[test]
fn variant_combat_log_body_06_multi_hit() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::MultiHit(CombatLogDamage::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 6);
}

#[test]
fn variant_combat_log_body_07_multi_hit_shields() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::MultiHitShields(CombatLogDamage::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 7);
}

#[test]
fn variant_combat_log_body_08_falling_damage() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::FallingDamage(CombatLogFallingDamage::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 8);
}

#[test]
fn variant_combat_log_body_09_life_steal() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::LifeSteal(CombatLogLifeSteal::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 9);
}

#[test]
fn variant_combat_log_body_10_delay_death() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::DelayDeath(CombatLogSpellHeader::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 10);
}

#[test]
fn variant_combat_log_body_11_dispel() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Dispel(CombatLogDispel::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 11);
}

#[test]
fn variant_combat_log_body_12_heal() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Heal(CombatLogHeal::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 12);
}

#[test]
fn variant_combat_log_body_13_multi_heal() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::MultiHeal(CombatLogHeal::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 13);
}

#[test]
fn variant_combat_log_body_14_modify_interrupt_armor() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::ModifyInterruptArmor(CombatLogAmount::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 14);
}

#[test]
fn variant_combat_log_body_15_transference() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Transference(CombatLogTransference::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 15);
}

#[test]
fn variant_combat_log_body_16_vital_modifier() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::VitalModifier(CombatLogVitalModifier::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 16);
}

#[test]
fn variant_combat_log_body_17_deflect() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Deflect(CombatLogFlag::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 17);
}

#[test]
fn variant_combat_log_body_18_immunity() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Immunity(CombatLogSpellHeader::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 18);
}

#[test]
fn variant_combat_log_body_19_interrupted() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Interrupted(CombatLogInterrupted::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 19);
}

#[test]
fn variant_combat_log_body_20_kill_streak() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::KillStreak(CombatLogKillStreak::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 20);
}

#[test]
fn variant_combat_log_body_21_kill_pvp() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::KillPvp(CombatLogSpellHeader::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 21);
}

#[test]
fn variant_combat_log_body_22_death() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Death(CombatLogUnit::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 22);
}

#[test]
fn variant_combat_log_body_23_resurrect() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Resurrect(CombatLogUnit::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 23);
}

#[test]
fn variant_combat_log_body_24_stealth() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Stealth(CombatLogStealth::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 24);
}

#[test]
fn variant_combat_log_body_25_mount() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Mount(CombatLogFlag::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 25);
}

#[test]
fn variant_combat_log_body_26_pet() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Pet(CombatLogPet::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 26);
}

#[test]
fn variant_combat_log_body_27_experience() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Experience(CombatLogExperience::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 27);
}

#[test]
fn variant_combat_log_body_28_modifying() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Modifying(CombatLogModifying::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 28);
}

#[test]
fn variant_combat_log_body_29_durability_loss() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::DurabilityLoss(CombatLogDurabilityLoss::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 29);
}

#[test]
fn variant_combat_log_body_30_item_destroyed() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::ItemDestroyed(CombatLogItem::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 30);
}

#[test]
fn variant_combat_log_body_31_action_set_changed() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::ActionSetChanged(CombatLogUnit::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 31);
}

#[test]
fn variant_combat_log_body_32_build_switch() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::BuildSwitch(CombatLogBuildSwitch::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 32);
}

#[test]
fn variant_combat_log_body_33_datacube() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Datacube(CombatLogDatacube::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 33);
}

#[test]
fn variant_combat_log_body_34_unused34() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::Unused34(CombatLogUnit::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 34);
}

#[test]
fn variant_combat_log_body_35_healing_absorption() {
    roundtrip_value(|g| { let mut v = CombatLog::arb(g); v.body = CombatLogBody::HealingAbsorption(CombatLogAmount::arb(g)); v }, Some((0, 6)), |v: &CombatLog| v.body.tag() as u64, 35);
}

#[test]
fn variant_register_unit_kind_body_00_non_player() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 0);
}

#[test]
fn variant_register_unit_kind_body_01_chest() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Chest(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 1);
}

#[test]
fn variant_register_unit_kind_body_02_destructible() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Destructible(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 2);
}

#[test]
fn variant_register_unit_kind_body_03_vehicle() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Vehicle(RegisterUnitVehicle::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 3);
}

#[test]
fn variant_register_unit_kind_body_04_door() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Door(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 4);
}

#[test]
fn variant_register_unit_kind_body_05_harvest() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Harvest(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 5);
}

#[test]
fn variant_register_unit_kind_body_06_corpse() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Corpse(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 6);
}

#[test]
fn variant_register_unit_kind_body_07_mount() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Mount(RegisterUnitMount::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 7);
}

#[test]
fn variant_register_unit_kind_body_08_collectible() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Collectible(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 8);
}

#[test]
fn variant_register_unit_kind_body_09_taxi() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Taxi(RegisterUnitVehicle::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 9);
}

#[test]
fn variant_register_unit_kind_body_10_simple() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Simple(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 10);
}

#[test]
fn variant_register_unit_kind_body_11_platform() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Platform(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 11);
}

#[test]
fn variant_register_unit_kind_body_12_mailbox() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Mailbox(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 12);
}

#[test]
fn variant_register_unit_kind_body_13_turret() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Turret(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 13);
}

#[test]
fn variant_register_unit_kind_body_14_instance_portal() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::InstancePortal(RegisterUnitPortal::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 14);
}

#[test]
fn variant_register_unit_kind_body_15_plug() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::Plug(RegisterUnitPlug::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 15);
}

#[test]
fn variant_register_unit_kind_body_18_pinata_loot() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::PinataLoot(RegisterUnitPinataLoot::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 18);
}

#[test]
fn variant_register_unit_kind_body_19_bind_point() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::BindPoint(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 19);
}

#[test]
fn variant_register_unit_kind_body_20_player_candidate() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 20);
}

#[test]
fn variant_register_unit_kind_body_24_scan_bot() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::ScanBot(RegisterUnitScanBot::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 24);
}

#[test]
fn variant_register_unit_kind_body_30_destructible_door() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::DestructibleDoor(RegisterUnitRecordOnly::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 30);
}

#[test]
fn variant_register_unit_kind_body_32_simple_collidable() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.kind_body_08 = RegisterUnitKindBody::SimpleCollidable(RegisterUnitCreature::arb(g)); v }, Some((32, 6)), |v: &RegisterWorldUnit| v.kind_body_08.tag() as u64, 32);
}

#[test]
fn variant_register_unit_variant_e8_00_bit() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_e8 = RegisterUnitVariantE8::Bit(RegisterUnitBit::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_e8.tag() as u64, 0);
}

#[test]
fn variant_register_unit_variant_e8_01_tag1() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_e8 = RegisterUnitVariantE8::Tag1(RegisterUnitVariantE8Tag1::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_e8.tag() as u64, 1);
}

#[test]
fn variant_register_unit_variant_f0_00_bit() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_f0 = RegisterUnitVariantF0::Bit(RegisterUnitBit::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_f0.tag() as u64, 0);
}

#[test]
fn variant_register_unit_variant_f0_01_tag1() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_f0 = RegisterUnitVariantF0::Tag1(RegisterUnitVariantF0Tag1::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_f0.tag() as u64, 1);
}

#[test]
fn variant_register_unit_variant108_00_bit() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_108 = RegisterUnitVariant108::Bit(RegisterUnitBit::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_108.tag() as u64, 0);
}

#[test]
fn variant_register_unit_variant108_01_tag1() {
    roundtrip_value(|g| { let mut v = RegisterWorldUnit::arb(g); v.variant_108 = RegisterUnitVariant108::Tag1(RegisterUnitVariant108Tag1::arb(g)); v }, None, |v: &RegisterWorldUnit| v.variant_108.tag() as u64, 1);
}
