// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::half::F16;
use crate::testutil::{Arb, Gen};
use super::messages::*;
use super::structs::*;

impl Arb for PublicEventObjectiveExtra {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(4) {
            0 => Self::Byte(PublicEventObjectiveByte::arb(g)),
            1 => Self::OwningTeamId(CommandU32::arb(g)),
            2 => Self::U32B(CommandU32::arb(g)),
            _ => Self::VirtualDepotItems(PublicEventObjectiveCustomStats::arb(g)),
        }
    }
}

impl Arb for StoreOfferItemTarget {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(3) {
            0 => Self::GameItem(StoreOfferItemGameItem::arb(g)),
            1 => Self::Subscription(StoreOfferItemSubscription::arb(g)),
            _ => Self::Unknown2(StoreOfferItemInt::arb(g)),
        }
    }
}

impl Arb for EntityCommandBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(30) {
            0 => Self::SetTime(CommandU32::arb(g)),
            1 => Self::SetPlatform(CommandU32::arb(g)),
            2 => Self::SetPosition(CommandVector::arb(g)),
            3 => Self::SetPositionKeys(CommandVectorKeys::arb(g)),
            4 => Self::SetPositionPath(CommandPositionPath::arb(g)),
            5 => Self::SetPosition5(CommandPosition5::arb(g)),
            6 => Self::SetPosition6(CommandPosition6::arb(g)),
            7 => Self::SetPosition7(CommandPosition7::arb(g)),
            8 => Self::SetVelocity(CommandHalfVector::arb(g)),
            9 => Self::SetVelocityKeys(CommandHalfVectorKeys::arb(g)),
            10 => Self::SetVelocityDefaults(CommandFlag::arb(g)),
            11 => Self::SetMove(CommandHalfVector::arb(g)),
            12 => Self::SetMoveKeys(CommandHalfVectorKeys::arb(g)),
            13 => Self::SetMoveDefaults(CommandFlag::arb(g)),
            14 => Self::SetRotation(CommandVector::arb(g)),
            15 => Self::SetRotationKeys(CommandVectorKeys::arb(g)),
            16 => Self::SetRotation16(CommandRotation16::arb(g)),
            17 => Self::SetRotation17(CommandRotation17::arb(g)),
            18 => Self::SetRotationUnit(CommandRotationUnit::arb(g)),
            19 => Self::SetRotation19(CommandVector::arb(g)),
            20 => Self::SetRotation20(CommandRotation20::arb(g)),
            21 => Self::SetRotationDefaults(CommandFlag::arb(g)),
            22 => Self::SetScale(CommandHalf::arb(g)),
            23 => Self::SetScaleKeys(CommandHalfKeys::arb(g)),
            24 => Self::SetState(CommandU32::arb(g)),
            25 => Self::SetStateKeys(CommandU32Keys::arb(g)),
            26 => Self::SetStateDefault(CommandFlag::arb(g)),
            27 => Self::SetMode(CommandU32::arb(g)),
            28 => Self::SetModeKeys(CommandU32Keys::arb(g)),
            _ => Self::SetModeDefault(CommandFlag::arb(g)),
        }
    }
}

impl Arb for SpellEffectBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(2) {
            0 => Self::None(SpellEffectFlag::arb(g)),
            _ => Self::Damage(DamageDescription::arb(g)),
        }
    }
}

impl Arb for LuaEventValue {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(6) {
            0 => Self::Int(LuaEventInt::arb(g)),
            1 => Self::String(LuaEventString::arb(g)),
            2 => Self::Unit(LuaEventUnit::arb(g)),
            3 => Self::Bool(LuaEventBool::arb(g)),
            4 => Self::Object(LuaEventObject::arb(g)),
            _ => Self::Quest(LuaEventQuest::arb(g)),
        }
    }
}

impl Arb for ChatFormatBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(12) {
            0 => Self::Unknown0(ChatFormatFlag::arb(g)),
            1 => Self::Alien(ChatFormatU32::arb(g)),
            2 => Self::RolePlay(ChatFormatFlag::arb(g)),
            3 => Self::Unknown3(ChatFormatFlag::arb(g)),
            4 => Self::ItemId(ChatFormatItemId::arb(g)),
            5 => Self::QuestId(ChatFormatQuestId::arb(g)),
            6 => Self::ArchiveArticle(ChatFormatArticleId::arb(g)),
            7 => Self::Profanity(ChatFormatU32::arb(g)),
            8 => Self::ItemFull(ChatFormatItem::arb(g)),
            9 => Self::ItemGuid(ChatFormatItemGuid::arb(g)),
            10 => Self::NavPoint(ChatFormatNavPoint::arb(g)),
            _ => Self::Unknown11(ChatFormatU32::arb(g)),
        }
    }
}

impl Arb for LocalizedArgBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(6) {
            0 => Self::Creature(LocalizedArgCreature::arb(g)),
            1 => Self::String(LocalizedArgString::arb(g)),
            2 => Self::TextId(LocalizedArgTextId::arb(g)),
            3 => Self::Character(LocalizedArgCharacter::arb(g)),
            4 => Self::Unit(LocalizedArgUnit::arb(g)),
            _ => Self::LocalPlayer(LocalizedArgPlayer::arb(g)),
        }
    }
}

impl Arb for AsciiStringBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(2) {
            0 => Self::Short(AsciiStringShort::arb(g)),
            _ => Self::Long(AsciiStringLong::arb(g)),
        }
    }
}

impl Arb for RegisterUnitEntries88Body {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(3) {
            0 => Self::Tag0(RegisterUnitEntries88Tag0::arb(g)),
            1 => Self::Tag1(RegisterUnitEntries88Tag1::arb(g)),
            _ => Self::Tag2(RegisterUnitEntries88Tag2::arb(g)),
        }
    }
}

impl Arb for RegisterUnitRecord94890Body {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(1) {
            _ => Self::Bit(RegisterUnitBit::arb(g)),
        }
    }
}

impl Arb for CombatLogBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(36) {
            0 => Self::Absorption(CombatLogAmount::arb(g)),
            1 => Self::CCState(CombatLogCCState::arb(g)),
            2 => Self::CCStateBreak(CombatLogCCStateBreak::arb(g)),
            3 => Self::Damage(CombatLogDamage::arb(g)),
            4 => Self::DamageShields(CombatLogDamage::arb(g)),
            5 => Self::Reflect(CombatLogReflect::arb(g)),
            6 => Self::MultiHit(CombatLogDamage::arb(g)),
            7 => Self::MultiHitShields(CombatLogDamage::arb(g)),
            8 => Self::FallingDamage(CombatLogFallingDamage::arb(g)),
            9 => Self::LifeSteal(CombatLogLifeSteal::arb(g)),
            10 => Self::DelayDeath(CombatLogSpellHeader::arb(g)),
            11 => Self::Dispel(CombatLogDispel::arb(g)),
            12 => Self::Heal(CombatLogHeal::arb(g)),
            13 => Self::MultiHeal(CombatLogHeal::arb(g)),
            14 => Self::ModifyInterruptArmor(CombatLogAmount::arb(g)),
            15 => Self::Transference(CombatLogTransference::arb(g)),
            16 => Self::VitalModifier(CombatLogVitalModifier::arb(g)),
            17 => Self::Deflect(CombatLogFlag::arb(g)),
            18 => Self::Immunity(CombatLogSpellHeader::arb(g)),
            19 => Self::Interrupted(CombatLogInterrupted::arb(g)),
            20 => Self::KillStreak(CombatLogKillStreak::arb(g)),
            21 => Self::KillPvp(CombatLogSpellHeader::arb(g)),
            22 => Self::Death(CombatLogUnit::arb(g)),
            23 => Self::Resurrect(CombatLogUnit::arb(g)),
            24 => Self::Stealth(CombatLogStealth::arb(g)),
            25 => Self::Mount(CombatLogFlag::arb(g)),
            26 => Self::Pet(CombatLogPet::arb(g)),
            27 => Self::Experience(CombatLogExperience::arb(g)),
            28 => Self::Modifying(CombatLogModifying::arb(g)),
            29 => Self::DurabilityLoss(CombatLogDurabilityLoss::arb(g)),
            30 => Self::ItemDestroyed(CombatLogItem::arb(g)),
            31 => Self::ActionSetChanged(CombatLogUnit::arb(g)),
            32 => Self::BuildSwitch(CombatLogBuildSwitch::arb(g)),
            33 => Self::Datacube(CombatLogDatacube::arb(g)),
            34 => Self::Unused34(CombatLogUnit::arb(g)),
            _ => Self::HealingAbsorption(CombatLogAmount::arb(g)),
        }
    }
}

impl Arb for RegisterUnitKindBody {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(22) {
            0 => Self::NonPlayer(RegisterUnitCreature::arb(g)),
            1 => Self::Chest(RegisterUnitRecordOnly::arb(g)),
            2 => Self::Destructible(RegisterUnitRecordOnly::arb(g)),
            3 => Self::Vehicle(RegisterUnitVehicle::arb(g)),
            4 => Self::Door(RegisterUnitRecordOnly::arb(g)),
            5 => Self::Harvest(RegisterUnitRecordOnly::arb(g)),
            6 => Self::Corpse(RegisterUnitRecordOnly::arb(g)),
            7 => Self::Mount(RegisterUnitMount::arb(g)),
            8 => Self::Collectible(RegisterUnitCreature::arb(g)),
            9 => Self::Taxi(RegisterUnitVehicle::arb(g)),
            10 => Self::Simple(RegisterUnitCreature::arb(g)),
            11 => Self::Platform(RegisterUnitCreature::arb(g)),
            12 => Self::Mailbox(RegisterUnitRecordOnly::arb(g)),
            13 => Self::Turret(RegisterUnitCreature::arb(g)),
            14 => Self::InstancePortal(RegisterUnitPortal::arb(g)),
            15 => Self::Plug(RegisterUnitPlug::arb(g)),
            16 => Self::PinataLoot(RegisterUnitPinataLoot::arb(g)),
            17 => Self::BindPoint(RegisterUnitRecordOnly::arb(g)),
            18 => Self::PlayerCandidate(RegisterUnitKind20::arb(g)),
            19 => Self::ScanBot(RegisterUnitScanBot::arb(g)),
            20 => Self::DestructibleDoor(RegisterUnitRecordOnly::arb(g)),
            _ => Self::SimpleCollidable(RegisterUnitCreature::arb(g)),
        }
    }
}

impl Arb for RegisterUnitVariantE8 {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(2) {
            0 => Self::Bit(RegisterUnitBit::arb(g)),
            _ => Self::Tag1(RegisterUnitVariantE8Tag1::arb(g)),
        }
    }
}

impl Arb for RegisterUnitVariantF0 {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(2) {
            0 => Self::Bit(RegisterUnitBit::arb(g)),
            _ => Self::Tag1(RegisterUnitVariantF0Tag1::arb(g)),
        }
    }
}

impl Arb for RegisterUnitVariant108 {
    fn arb(g: &mut Gen) -> Self {
        match g.pick(2) {
            0 => Self::Bit(RegisterUnitBit::arb(g)),
            _ => Self::Tag1(RegisterUnitVariant108Tag1::arb(g)),
        }
    }
}

impl Arb for ChallengeEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_challenge_id = g.uint(14) as u16;
        let f_challenge_type = g.uint(4) as u8;
        let f_target_or_item_id = g.uint(32) as u32;
        let f_reserved_0c = g.uint(32) as u32;
        let f_reserved_10 = g.uint(32) as u32;
        let f_current_count = g.uint(32) as u32;
        let f_total_count = g.uint(32) as u32;
        let f_progress_or_checklist_bits = g.uint(32) as u32;
        let f_current_tier = g.uint(32) as u32;
        let f_display_tier = g.uint(32) as u32;
        let f_completion_count = g.uint(32) as u32;
        let f_in_start_area = g.bool();
        let f_is_activated = g.bool();
        let f_is_in_cooldown = g.bool();
        let f_left_area_flag = g.bool();
        let f_active_time_remaining_ms = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        let f_cooldown_remaining_ms = g.uint(32) as u32;
        let f_remaining_charges = g.uint(32) as u32;
        let f_left_area_remaining_ms = g.uint(32) as u32;
        let f_reserved_50 = g.uint(32) as u32;
        let f_tier_goal_counts = core::array::from_fn(|_| g.uint(32) as u32);
        Self { challenge_id: f_challenge_id, challenge_type: f_challenge_type, target_or_item_id: f_target_or_item_id, reserved_0c: f_reserved_0c, reserved_10: f_reserved_10, current_count: f_current_count, total_count: f_total_count, progress_or_checklist_bits: f_progress_or_checklist_bits, current_tier: f_current_tier, display_tier: f_display_tier, completion_count: f_completion_count, in_start_area: f_in_start_area, is_activated: f_is_activated, is_in_cooldown: f_is_in_cooldown, left_area_flag: f_left_area_flag, active_time_remaining_ms: f_active_time_remaining_ms, duration_ms: f_duration_ms, cooldown_remaining_ms: f_cooldown_remaining_ms, remaining_charges: f_remaining_charges, left_area_remaining_ms: f_left_area_remaining_ms, reserved_50: f_reserved_50, tier_goal_counts: f_tier_goal_counts }
    }
}

impl Arb for RewardTrackEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_reward_track_id = g.uint(14) as u16;
        let f_progress_points = g.uint(32) as u32;
        let f_claimed_reward_mask = g.uint(32) as u32;
        let n_reward_count = g.len(32).min(4);
        let f_completion_count = g.uint(32) as u32;
        let f_reward_ids = (0..n_reward_count).map(|_| g.uint(32) as u32).collect();
        let f_is_active = g.bool();
        Self { reward_track_id: f_reward_track_id, progress_points: f_progress_points, claimed_reward_mask: f_claimed_reward_mask, completion_count: f_completion_count, reward_ids: f_reward_ids, is_active: f_is_active }
    }
}

impl Arb for CostumeRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_costume_index = g.int(32) as i32;
        let f_slot_visibility_mask = g.uint(32) as u32;
        let f_costume_scope = g.uint(2) as u8;
        let f_slot_item_ids = core::array::from_fn(|_| g.uint(32) as u32);
        let f_slot_dyes_packed = core::array::from_fn(|_| g.uint(32) as u32);
        Self { costume_index: f_costume_index, slot_visibility_mask: f_slot_visibility_mask, costume_scope: f_costume_scope, slot_item_ids: f_slot_item_ids, slot_dyes_packed: f_slot_dyes_packed }
    }
}

impl Arb for CostumeSlotEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_dyes = core::array::from_fn(|_| g.uint(32) as u32);
        Self { item_id: f_item_id, dyes: f_dyes }
    }
}

impl Arb for CharacterIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_character_id = g.uint(64) as u64;
        Self { realm_id: f_realm_id, character_id: f_character_id }
    }
}

impl Arb for GroupMemberShortStat {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(16) as u16;
        let f_kind = g.uint(8) as u8;
        Self { value: f_value, kind: f_kind }
    }
}

impl Arb for GroupMemberLocation {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_world_id = g.uint(15) as u16;
        let f_unknown_80 = g.uint(32) as u32;
        let f_unknown_88 = g.uint(32) as u32;
        Self { realm_id: f_realm_id, world_id: f_world_id, unknown_80: f_unknown_80, unknown_88: f_unknown_88 }
    }
}

impl Arb for GroupPrimeLevel {
    fn arb(g: &mut Gen) -> Self {
        let f_world_id = g.uint(15) as u16;
        let f_level = g.uint(16) as u16;
        Self { world_id: f_world_id, level: f_level }
    }
}

impl Arb for GroupMemberInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_faction_id = g.uint(14) as u16;
        let f_race_id = g.uint(14) as u16;
        let f_class_id = g.uint(14) as u16;
        let f_name_variant = g.uint(2) as u8;
        let f_level = g.uint(7) as u8;
        let f_effective_level = g.uint(7) as u8;
        let f_path = g.uint(3) as u8;
        let f_unknown_20 = g.uint(17) as u32;
        let f_unknown_24 = g.uint(16) as u16;
        let f_unknown_26 = core::array::from_fn(|_| GroupMemberShortStat::arb(g));
        let f_mentor = CharacterIdentity::arb(g);
        let f_unknown_50 = g.uint(32) as u32;
        let f_stats = core::array::from_fn(|_| g.uint(16) as u16);
        let f_location = GroupMemberLocation::arb(g);
        let f_in_group_instance = g.bool();
        let f_unknown_94 = g.uint(32) as u32;
        let f_unknown_98 = g.uint(32) as u32;
        let n_prime_count = g.len(32);
        let f_prime_levels = (0..n_prime_count).map(|_| GroupPrimeLevel::arb(g)).collect();
        Self { name: f_name, faction_id: f_faction_id, race_id: f_race_id, class_id: f_class_id, name_variant: f_name_variant, level: f_level, effective_level: f_effective_level, path: f_path, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_26: f_unknown_26, mentor: f_mentor, unknown_50: f_unknown_50, stats: f_stats, location: f_location, in_group_instance: f_in_group_instance, unknown_94: f_unknown_94, unknown_98: f_unknown_98, prime_levels: f_prime_levels }
    }
}

impl Arb for GroupMember {
    fn arb(g: &mut Gen) -> Self {
        let f_identity = CharacterIdentity::arb(g);
        let f_flags = g.uint(32) as u32;
        let f_info = GroupMemberInfo::arb(g);
        let f_order = g.uint(32) as u32;
        Self { identity: f_identity, flags: f_flags, info: f_info, order: f_order }
    }
}

impl Arb for GroupMark {
    fn arb(g: &mut Gen) -> Self {
        let f_marker_id = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        Self { marker_id: f_marker_id, unit_id: f_unit_id }
    }
}

impl Arb for GroupInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_flags = g.uint(32) as u32;
        let n_member_count = g.len(32);
        let f_max_size = g.uint(32) as u32;
        let f_loot_rule = g.uint(3) as u8;
        let f_threshold_rule = g.uint(3) as u8;
        let f_threshold_quality = g.uint(4) as u8;
        let f_harvest_rule = g.uint(2) as u8;
        let f_members = (0..n_member_count).map(|_| GroupMember::arb(g)).collect();
        let f_leader = CharacterIdentity::arb(g);
        let f_unknown_40 = g.uint(14) as u16;
        let n_mark_count = g.len(32);
        let f_marks = (0..n_mark_count).map(|_| GroupMark::arb(g)).collect();
        Self { group_id: f_group_id, flags: f_flags, max_size: f_max_size, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule, members: f_members, leader: f_leader, unknown_40: f_unknown_40, marks: f_marks }
    }
}

impl Arb for LootRollEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_roller = CharacterIdentity::arb(g);
        let f_roll = g.uint(32) as u32;
        Self { roller: f_roller, roll: f_roll }
    }
}

impl Arb for GroupWorldPosition {
    fn arb(g: &mut Gen) -> Self {
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        Self { x: f_x, y: f_y, z: f_z }
    }
}

impl Arb for HazardStateEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_hazard_id = g.uint(14) as u16;
        let f_hazard_type = g.uint(3) as u8;
        let f_meter_value = g.f32();
        let f_meter_max = g.f32();
        let f_source_id = g.uint(32) as u32;
        let f_spell_or_tooltip_id = g.uint(18) as u32;
        let f_minimap_unit_id = g.uint(32) as u32;
        let f_aux_value = g.uint(32) as u32;
        let f_has_minimap_unit = g.bool();
        let f_count_down = g.bool();
        let f_in_hazard = g.bool();
        let f_flag_2c = g.bool();
        let f_flag_30 = g.bool();
        Self { hazard_id: f_hazard_id, hazard_type: f_hazard_type, meter_value: f_meter_value, meter_max: f_meter_max, source_id: f_source_id, spell_or_tooltip_id: f_spell_or_tooltip_id, minimap_unit_id: f_minimap_unit_id, aux_value: f_aux_value, has_minimap_unit: f_has_minimap_unit, count_down: f_count_down, in_hazard: f_in_hazard, flag_2c: f_flag_2c, flag_30: f_flag_30 }
    }
}

impl Arb for HazardMarkerPoint {
    fn arb(g: &mut Gen) -> Self {
        let f_scale = g.f32();
        let f_offset = g.f32();
        let f_flag = g.bool();
        Self { scale: f_scale, offset: f_offset, flag: f_flag }
    }
}

impl Arb for HousingIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_id = g.uint(64) as u64;
        Self { realm_id: f_realm_id, id: f_id }
    }
}

impl Arb for DecorEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_decor_id = g.uint(64) as u64;
        let f_decor_type = g.uint(32) as u32;
        let f_type_data = g.uint(32) as u32;
        let f_hook_sector = g.uint(32) as u32;
        let f_hook_index = g.uint(32) as u32;
        let f_plot_index = g.uint(32) as u32;
        let f_scale = g.f32();
        let f_position = core::array::from_fn(|_| g.f32());
        let f_rotation = core::array::from_fn(|_| g.f32());
        let f_info_id = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_parent_decor_id = g.uint(64) as u64;
        let f_color = g.uint(14) as u16;
        Self { residence: f_residence, decor_id: f_decor_id, decor_type: f_decor_type, type_data: f_type_data, hook_sector: f_hook_sector, hook_index: f_hook_index, plot_index: f_plot_index, scale: f_scale, position: f_position, rotation: f_rotation, info_id: f_info_id, unit_id: f_unit_id, parent_decor_id: f_parent_decor_id, color: f_color }
    }
}

impl Arb for HousingResidenceRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_unknown_10 = g.uint(64) as u64;
        let f_owner_character_id = g.uint(64) as u64;
        let f_guild_id = g.uint(64) as u64;
        let f_residence_type = g.uint(14) as u16;
        let f_unknown_2c = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_property_info_id = g.uint(32) as u32;
        let f_residence_info_id = g.uint(32) as u32;
        let f_exterior_wallpaper = g.uint(32) as u32;
        let f_entryway = g.uint(32) as u32;
        let f_roof = g.uint(32) as u32;
        let f_door = g.uint(32) as u32;
        let f_sky = g.uint(32) as u32;
        let f_music = g.uint(32) as u32;
        let f_ground = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        let f_harvest_split = g.uint(32) as u32;
        let f_garden_split = g.uint(32) as u32;
        let f_raw_68 = g.byte_array::<64>();
        let f_remove = g.bool();
        Self { residence: f_residence, unknown_10: f_unknown_10, owner_character_id: f_owner_character_id, guild_id: f_guild_id, residence_type: f_residence_type, unknown_2c: f_unknown_2c, name: f_name, property_info_id: f_property_info_id, residence_info_id: f_residence_info_id, exterior_wallpaper: f_exterior_wallpaper, entryway: f_entryway, roof: f_roof, door: f_door, sky: f_sky, music: f_music, ground: f_ground, flags: f_flags, harvest_split: f_harvest_split, garden_split: f_garden_split, raw_68: f_raw_68, remove: f_remove }
    }
}

impl Arb for HousingPlotRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_plug_item_id = g.uint(32) as u32;
        let f_plug_facing = g.uint(32) as u32;
        let f_plot_info_id = g.uint(32) as u32;
        let f_raw_10 = g.byte_array::<20>();
        let f_contribution_totals = core::array::from_fn(|_| g.uint(32) as u32);
        let f_charges_remaining = g.int(32) as i32;
        let f_upkeep_days = g.f32();
        let f_state = g.uint(3) as u8;
        let f_build_stage = g.uint(32) as u32;
        let f_build_progress = g.f32();
        let f_build_days = g.f32();
        Self { unknown_0: f_unknown_0, plug_item_id: f_plug_item_id, plug_facing: f_plug_facing, plot_info_id: f_plot_info_id, raw_10: f_raw_10, contribution_totals: f_contribution_totals, charges_remaining: f_charges_remaining, upkeep_days: f_upkeep_days, state: f_state, build_stage: f_build_stage, build_progress: f_build_progress, build_days: f_build_days }
    }
}

impl Arb for HousingNeighborEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_id_0 = g.uint(64) as u64;
        let f_unknown_8 = g.uint(64) as u64;
        let f_character = CharacterIdentity::arb(g);
        let f_permission = g.uint(32) as u32;
        Self { id_0: f_id_0, unknown_8: f_unknown_8, character: f_character, permission: f_permission }
    }
}

impl Arb for HousingNeighborhoodRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let f_unknown_8 = g.uint(14) as u16;
        let f_unknown_c = g.uint(14) as u16;
        let f_unknown_10 = g.uint(64) as u64;
        let f_name = g.wstring();
        let f_unknown_20 = core::array::from_fn(|_| g.uint(32) as u32);
        Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, name: f_name, unknown_20: f_unknown_20 }
    }
}

impl Arb for HousingPlacedResidence {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_player_name = g.wstring();
        let f_property_index = g.uint(32) as u32;
        Self { residence: f_residence, player_name: f_player_name, property_index: f_property_index }
    }
}

impl Arb for HousingSearchRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_ident = HousingIdentity::arb(g);
        let f_name = g.wstring();
        let f_owner_name = g.wstring();
        Self { ident: f_ident, name: f_name, owner_name: f_owner_name }
    }
}

impl Arb for HousingPlugCatalogEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let f_plug_item_id = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0, plug_item_id: f_plug_item_id, unknown_c: f_unknown_c, unknown_10: f_unknown_10 }
    }
}

impl Arb for RegisterUnitPlug {
    fn arb(g: &mut Gen) -> Self {
        let f_socket_id = g.uint(14) as u16;
        let f_world_id = g.uint(15) as u16;
        let f_param = g.uint(6) as u8;
        Self { socket_id: f_socket_id, world_id: f_world_id, param: f_param }
    }
}

impl Arb for HousingPlugCostBlock {
    fn arb(g: &mut Gen) -> Self {
        let f_words = core::array::from_fn(|_| g.uint(32) as u32);
        Self { words: f_words }
    }
}

impl Arb for ZoneCompletionEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_entry_id = g.uint(14) as u16;
        let f_checklist_bitmask = g.uint(32) as u32;
        Self { entry_id: f_entry_id, checklist_bitmask: f_checklist_bitmask }
    }
}

impl Arb for MailAttachment {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_stack_count = g.uint(32) as u32;
        let f_unknown_8 = g.uint(32) as u32;
        let f_unknown_10 = g.uint(64) as u64;
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_20 = g.uint(64) as u64;
        let f_unknown_28 = g.uint(18) as u32;
        let f_values_2c = core::array::from_fn(|_| g.uint(32) as u32);
        let f_values_40 = core::array::from_fn(|_| g.uint(32) as u32);
        Self { item_id: f_item_id, stack_count: f_stack_count, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, values_2c: f_values_2c, values_40: f_values_40 }
    }
}

impl Arb for MailEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        let f_sender_type = g.uint(32) as u32;
        let f_body_template = g.uint(14) as u16;
        let f_subject = g.wstring();
        let f_body = g.wstring();
        let f_subject_text_id = g.uint(21) as u32;
        let f_body_text_id = g.uint(21) as u32;
        let f_sender_creature_id = g.uint(18) as u32;
        let f_gift_currency_type = g.uint(4) as u8;
        let f_gift_amount = g.uint(64) as u64;
        let f_cod_amount = g.uint(64) as u64;
        let f_expiry_days = g.f32();
        let f_flags = g.uint(32) as u32;
        let f_sender = ChatCharacterIdentity::arb(g);
        let n_attachment_count = g.len(32);
        let f_attachments = (0..n_attachment_count).map(|_| MailAttachment::arb(g)).collect();
        Self { mail_id: f_mail_id, sender_type: f_sender_type, body_template: f_body_template, subject: f_subject, body: f_body, subject_text_id: f_subject_text_id, body_text_id: f_body_text_id, sender_creature_id: f_sender_creature_id, gift_currency_type: f_gift_currency_type, gift_amount: f_gift_amount, cod_amount: f_cod_amount, expiry_days: f_expiry_days, flags: f_flags, sender: f_sender, attachments: f_attachments }
    }
}

impl Arb for PetCustomizationRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_type = g.uint(2) as u8;
        let f_pet_id = g.uint(32) as u32;
        let f_custom_name = g.wstring();
        let f_flair_slot_ids = core::array::from_fn(|_| g.uint(32) as u32);
        Self { pet_type: f_pet_type, pet_id: f_pet_id, custom_name: f_custom_name, flair_slot_ids: f_flair_slot_ids }
    }
}

impl Arb for PathMissionRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_mission_id = g.uint(15) as u16;
        let f_complete = g.bool();
        let f_progress = g.uint(32) as u32;
        let f_state = g.uint(32) as u32;
        Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state }
    }
}

impl Arb for PathMissionUnlockRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_mission_id = g.uint(15) as u16;
        let f_complete = g.bool();
        let f_progress = g.uint(32) as u32;
        let f_state = g.uint(32) as u32;
        let f_reason = g.uint(3) as u8;
        let f_group = g.uint(32) as u32;
        Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state, reason: f_reason, group: f_group }
    }
}

impl Arb for SettlerGroupRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(14) as u16;
        let f_current_tier = g.uint(32) as u32;
        let f_remaining_ms = g.uint(32) as u32;
        let f_unknown_70 = g.uint(32) as u32;
        Self { group_id: f_group_id, current_tier: f_current_tier, remaining_ms: f_remaining_ms, unknown_70: f_unknown_70 }
    }
}

impl Arb for SettlerTierName {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_tier = g.uint(32) as u32;
        Self { name: f_name, tier: f_tier }
    }
}

impl Arb for HoldoutUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_kind = g.uint(32) as u32;
        Self { unit_id: f_unit_id, kind: f_kind }
    }
}

impl Arb for PublicEventObjectiveByte {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(8) as u8;
        Self { value: f_value }
    }
}

impl Arb for PublicEventCustomStatPair {
    fn arb(g: &mut Gen) -> Self {
        let f_virtual_item_id = g.uint(14) as u16;
        let f_count = g.uint(32) as u32;
        Self { virtual_item_id: f_virtual_item_id, count: f_count }
    }
}

impl Arb for PublicEventObjectiveCustomStats {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(4);
        let f_entries = (0..n_count).map(|_| PublicEventCustomStatPair::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for PublicEventObjectiveState {
    fn arb(g: &mut Gen) -> Self {
        let f_status = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        let f_required_count = g.uint(32) as u32;
        let f_progress_ratio = g.f32();
        let f_extra_state = g.uint(32) as u32;
        let f_extra = PublicEventObjectiveExtra::arb(g);
        Self { status: f_status, count: f_count, required_count: f_required_count, progress_ratio: f_progress_ratio, extra_state: f_extra_state, extra: f_extra }
    }
}

impl Arb for PublicEventRegionPair {
    fn arb(g: &mut Gen) -> Self {
        let f_world_zone_id = g.uint(14) as u16;
        let f_hex_group_id = g.uint(17) as u32;
        Self { world_zone_id: f_world_zone_id, hex_group_id: f_hex_group_id }
    }
}

impl Arb for PublicEventObjectiveEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(15) as u16;
        let f_state = PublicEventObjectiveState::arb(g);
        let f_is_busy = g.bool();
        let f_elapsed_time_ms = g.uint(32) as u32;
        let f_notification_mode = g.uint(32) as u32;
        let n_location_count = g.len(32).min(4);
        let f_location_ids = (0..n_location_count).map(|_| g.uint(32) as u32).collect();
        let n_region_count = g.len(32).min(4);
        let f_regions = (0..n_region_count).map(|_| PublicEventRegionPair::arb(g)).collect();
        Self { objective_id: f_objective_id, state: f_state, is_busy: f_is_busy, elapsed_time_ms: f_elapsed_time_ms, notification_mode: f_notification_mode, location_ids: f_location_ids, regions: f_regions }
    }
}

impl Arb for PublicEventStatSet {
    fn arb(g: &mut Gen) -> Self {
        let f_stat_bitmask = g.uint(32) as u32;
        let n_value_count = g.len(5);
        let f_values = (0..n_value_count).map(|_| g.uint(32) as u32).collect();
        Self { stat_bitmask: f_stat_bitmask, values: f_values }
    }
}

impl Arb for PublicEventTeamStats {
    fn arb(g: &mut Gen) -> Self {
        let f_team_id = g.uint(14) as u16;
        let f_stats = PublicEventStatSet::arb(g);
        Self { team_id: f_team_id, stats: f_stats }
    }
}

impl Arb for PublicEventParticipantStats {
    fn arb(g: &mut Gen) -> Self {
        let f_team_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        let f_identity = CharacterIdentity::arb(g);
        let f_class_id = g.uint(32) as u32;
        let f_path_or_faction_id = g.uint(32) as u32;
        let f_stats = PublicEventStatSet::arb(g);
        Self { team_id: f_team_id, unit_id: f_unit_id, identity: f_identity, class_id: f_class_id, path_or_faction_id: f_path_or_faction_id, stats: f_stats }
    }
}

impl Arb for PublicEventObjectiveOutcome {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(15) as u16;
        let f_status = g.uint(32) as u32;
        Self { objective_id: f_objective_id, status: f_status }
    }
}

impl Arb for PublicEventVoteTally {
    fn arb(g: &mut Gen) -> Self {
        let f_choice_index = g.uint(32) as u32;
        let f_vote_count = g.uint(32) as u32;
        Self { choice_index: f_choice_index, vote_count: f_vote_count }
    }
}

impl Arb for RewardPropertyModifier {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_type = g.uint(4) as u8;
        let f_owner_id = g.uint(32) as u32;
        let f_value_type = g.uint(2) as u8;
        let f_value = g.uint(32) as u32;
        Self { owner_type: f_owner_type, owner_id: f_owner_id, value_type: f_value_type, value: f_value }
    }
}

impl Arb for RewardPropertyEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_property_id = g.uint(6) as u8;
        let f_object_id = g.uint(32) as u32;
        let f_value_type = g.uint(2) as u8;
        let f_value = g.uint(32) as u32;
        let n_modifier_count = g.len(8);
        let f_modifiers = (0..n_modifier_count).map(|_| RewardPropertyModifier::arb(g)).collect();
        Self { property_id: f_property_id, object_id: f_object_id, value_type: f_value_type, value: f_value, modifiers: f_modifiers }
    }
}

impl Arb for StoreCategoryEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_description = g.wstring();
        let f_category_id = g.uint(32) as u32;
        let f_parent_id = g.uint(32) as u32;
        let f_priority = g.uint(32) as u32;
        let f_displayable = g.bool();
        Self { name: f_name, description: f_description, category_id: f_category_id, parent_id: f_parent_id, priority: f_priority, displayable: f_displayable }
    }
}

impl Arb for StoreVirtualCurrencyPackage {
    fn arb(g: &mut Gen) -> Self {
        let f_package_id = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_currency_amount = g.uint(32) as u32;
        let f_real_price = g.f32();
        let f_bonus_or_flags = g.uint(32) as u32;
        Self { package_id: f_package_id, name: f_name, currency_amount: f_currency_amount, real_price: f_real_price, bonus_or_flags: f_bonus_or_flags }
    }
}

impl Arb for StoreOfferDiscount {
    fn arb(g: &mut Gen) -> Self {
        let f_currency_type = g.uint(5) as u8;
        let f_discounted_price = g.f32();
        let f_discount_type = g.uint(2) as u8;
        let f_discount_amount = g.f32();
        let f_start_filetime = g.uint(64) as u64;
        let f_end_filetime = g.uint(64) as u64;
        Self { currency_type: f_currency_type, discounted_price: f_discounted_price, discount_type: f_discount_type, discount_amount: f_discount_amount, start_filetime: f_start_filetime, end_filetime: f_end_filetime }
    }
}

impl Arb for StoreOfferItemGameItem {
    fn arb(g: &mut Gen) -> Self {
        let f_account_item_id = g.uint(15) as u16;
        Self { account_item_id: f_account_item_id }
    }
}

impl Arb for StoreOfferItemSubscription {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_type = g.uint(32) as u32;
        let f_duration = g.uint(32) as u32;
        Self { unit_type: f_unit_type, duration: f_duration }
    }
}

impl Arb for StoreOfferItemInt {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(32) as u32;
        Self { value: f_value }
    }
}

impl Arb for StoreOfferItem {
    fn arb(g: &mut Gen) -> Self {
        let f_target = StoreOfferItemTarget::arb(g);
        let f_count = g.uint(32) as u32;
        Self { target: f_target, count: f_count }
    }
}

impl Arb for StoreOffer {
    fn arb(g: &mut Gen) -> Self {
        let f_offer_id = g.uint(32) as u32;
        let f_variant_name = g.wstring();
        let f_variant_description = g.wstring();
        let f_base_price_premium = g.f32();
        let f_base_price_alternative = g.f32();
        let f_purchase_result_display_type = g.uint(32) as u32;
        let f_expiration_filetime = g.uint(64) as u64;
        let f_required_tier = g.uint(8) as u8;
        let n_discount_count = g.len(32).min(2);
        let f_discounts = (0..n_discount_count).map(|_| StoreOfferDiscount::arb(g)).collect();
        let n_item_count = g.len(32).min(2);
        let f_items = (0..n_item_count).map(|_| StoreOfferItem::arb(g)).collect();
        Self { offer_id: f_offer_id, variant_name: f_variant_name, variant_description: f_variant_description, base_price_premium: f_base_price_premium, base_price_alternative: f_base_price_alternative, purchase_result_display_type: f_purchase_result_display_type, expiration_filetime: f_expiration_filetime, required_tier: f_required_tier, discounts: f_discounts, items: f_items }
    }
}

impl Arb for StoreOfferGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_offer_group_id = g.uint(32) as u32;
        let f_display_flags = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_description = g.wstring();
        let f_display_info_override = g.uint(14) as u16;
        let n_offer_count = g.len(32).min(2);
        let f_offers = (0..n_offer_count).map(|_| StoreOffer::arb(g)).collect();
        let n_category_count = g.len(32);
        let f_category_ids = (0..n_category_count).map(|_| g.uint(32) as u32).collect();
        let f_category_priorities = (0..n_category_count).map(|_| g.uint(32) as u32).collect();
        Self { offer_group_id: f_offer_group_id, display_flags: f_display_flags, name: f_name, description: f_description, display_info_override: f_display_info_override, offers: f_offers, category_ids: f_category_ids, category_priorities: f_category_priorities }
    }
}

impl Arb for StorePurchaseOfferCore {
    fn arb(g: &mut Gen) -> Self {
        let f_offer_id = g.uint(32) as u32;
        let f_currency_type = g.uint(5) as u8;
        let f_unit_price = g.f32();
        let f_language_id = g.uint(14) as u16;
        let f_category_id = g.uint(32) as u32;
        let f_buyer = ItemCharacterIdentity::arb(g);
        let f_quantity = g.uint(32) as u32;
        Self { offer_id: f_offer_id, currency_type: f_currency_type, unit_price: f_unit_price, language_id: f_language_id, category_id: f_category_id, buyer: f_buyer, quantity: f_quantity }
    }
}

impl Arb for StoreHistoryEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_purchase_id = g.uint(64) as u64;
        let f_purchase_filetime = g.uint(64) as u64;
        let f_account_currency = g.uint(5) as u8;
        let f_real_currency = g.uint(3) as u8;
        let f_price = g.f32();
        let f_name = g.wstring();
        let f_refunded = g.bool();
        let f_refunded_filetime = g.uint(64) as u64;
        let f_quantity = g.uint(32) as u32;
        Self { purchase_id: f_purchase_id, purchase_filetime: f_purchase_filetime, account_currency: f_account_currency, real_currency: f_real_currency, price: f_price, name: f_name, refunded: f_refunded, refunded_filetime: f_refunded_filetime, quantity: f_quantity }
    }
}

impl Arb for AccountCurrencyEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_currency_type = g.uint(5) as u8;
        let f_amount = g.uint(64) as u64;
        Self { currency_type: f_currency_type, amount: f_amount }
    }
}

impl Arb for AccountItemRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_guid = g.uint(64) as u64;
        let f_account_item_id = g.uint(32) as u32;
        let f_unknown_0c = g.uint(5) as u8;
        let f_unknown_10 = g.bool();
        let f_identity = ItemCharacterIdentity::arb(g);
        Self { guid: f_guid, account_item_id: f_account_item_id, unknown_0c: f_unknown_0c, unknown_10: f_unknown_10, identity: f_identity }
    }
}

impl Arb for AccountPendingItemRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_guid = g.uint(64) as u64;
        let f_account_item_id = g.uint(32) as u32;
        let f_created_filetime = g.uint(64) as u64;
        let f_group_id = g.wstring();
        let f_can_return_flag = g.uint(32) as u32;
        let f_gifter = ItemCharacterIdentity::arb(g);
        let f_unknown_38 = g.uint(64) as u64;
        let f_purchase_currency_type = g.uint(5) as u8;
        let f_gift_return_deadline_filetime = g.uint(64) as u64;
        let f_recipient = ItemCharacterIdentity::arb(g);
        Self { guid: f_guid, account_item_id: f_account_item_id, created_filetime: f_created_filetime, group_id: f_group_id, can_return_flag: f_can_return_flag, gifter: f_gifter, unknown_38: f_unknown_38, purchase_currency_type: f_purchase_currency_type, gift_return_deadline_filetime: f_gift_return_deadline_filetime, recipient: f_recipient }
    }
}

impl Arb for FortunesCurrencyReward {
    fn arb(g: &mut Gen) -> Self {
        let f_account_currency_type = g.uint(5) as u8;
        let f_amount = g.uint(32) as u32;
        Self { account_currency_type: f_account_currency_type, amount: f_amount }
    }
}

impl Arb for CharacterTitleEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_title_id = g.uint(14) as u16;
        let f_flag_04 = g.bool();
        let f_revoked = g.bool();
        let f_lifetime_remaining_ms = g.uint(32) as u32;
        Self { title_id: f_title_id, flag_04: f_flag_04, revoked: f_revoked, lifetime_remaining_ms: f_lifetime_remaining_ms }
    }
}

impl Arb for TradeskillRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_tradeskill_id = g.uint(32) as u32;
        let f_xp = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        let f_word3 = g.uint(32) as u32;
        let f_talent_points = g.uint(32) as u32;
        let f_talent_ids = core::array::from_fn(|_| g.uint(32) as u32);
        Self { tradeskill_id: f_tradeskill_id, xp: f_xp, flags: f_flags, word3: f_word3, talent_points: f_talent_points, talent_ids: f_talent_ids }
    }
}

impl Arb for SchematicCoordinate {
    fn arb(g: &mut Gen) -> Self {
        let f_schematic_id = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        Self { schematic_id: f_schematic_id, x: f_x, y: f_y }
    }
}

impl Arb for TradeskillBonusEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_slot = g.uint(32) as u32;
        let f_filter1 = g.uint(32) as u32;
        let f_filter2 = g.uint(32) as u32;
        let f_filter3 = g.uint(32) as u32;
        let f_value = g.f32();
        let f_int_value = g.uint(32) as u32;
        Self { slot: f_slot, filter1: f_filter1, filter2: f_filter2, filter3: f_filter3, value: f_value, int_value: f_int_value }
    }
}

impl Arb for AchievementRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_achievement_id = g.uint(15) as u16;
        let f_value_a = g.uint(32) as u32;
        let f_value_b = g.uint(32) as u32;
        let f_value_c = g.uint(64) as u64;
        Self { achievement_id: f_achievement_id, value_a: f_value_a, value_b: f_value_b, value_c: f_value_c }
    }
}

impl Arb for CharacterInitializeItem {
    fn arb(g: &mut Gen) -> Self {
        let f_record = ItemRecord::arb(g);
        let f_reason = g.uint(6) as u8;
        Self { record: f_record, reason: f_reason }
    }
}

impl Arb for IdPairList {
    fn arb(g: &mut Gen) -> Self {
        let f_id = g.uint(14) as u16;
        let n_count = g.len(16);
        let f_pairs = (0..n_count).map(|_| IdValue32::arb(g)).collect();
        Self { id: f_id, pairs: f_pairs }
    }
}

impl Arb for IdValue32 {
    fn arb(g: &mut Gen) -> Self {
        let f_id = g.uint(14) as u16;
        let f_value = g.uint(32) as u32;
        Self { id: f_id, value: f_value }
    }
}

impl Arb for InitRecordC8 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(18) as u32;
        let f_value_2 = g.uint(5) as u8;
        let f_value_3 = g.uint(5) as u8;
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3 }
    }
}

impl Arb for ActionSetTierRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_base_id = g.uint(18) as u32;
        let f_tier = g.uint(8) as u8;
        Self { spell4_base_id: f_spell4_base_id, tier: f_tier }
    }
}

impl Arb for Guid16 {
    fn arb(g: &mut Gen) -> Self {
        let f_data1 = g.uint(32) as u32;
        let f_data2 = g.uint(16) as u16;
        let f_data3 = g.uint(16) as u16;
        let f_data4 = g.byte_array::<8>();
        Self { data1: f_data1, data2: f_data2, data3: f_data3, data4: f_data4 }
    }
}

impl Arb for HostPort {
    fn arb(g: &mut Gen) -> Self {
        let f_ip = g.uint(32) as u32;
        let f_port = g.uint(16) as u16;
        Self { ip: f_ip, port: f_port }
    }
}

impl Arb for RealmEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        let f_unknown_18 = g.uint(2) as u8;
        let f_unknown_1c = g.uint(3) as u8;
        let f_unknown_20 = g.uint(3) as u8;
        let f_unknown_24 = g.uint(32) as u32;
        let f_unknown_28 = g.byte_array::<16>();
        let f_note = RealmNote::arb(g);
        let f_unknown_50 = g.uint(16) as u16;
        let f_unknown_52 = g.uint(16) as u16;
        let f_unknown_54 = g.uint(16) as u16;
        let f_unknown_56 = g.uint(16) as u16;
        Self { realm_id: f_realm_id, name: f_name, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, note: f_note, unknown_50: f_unknown_50, unknown_52: f_unknown_52, unknown_54: f_unknown_54, unknown_56: f_unknown_56 }
    }
}

impl Arb for RealmNote {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(14) as u16;
        let f_unknown_4 = g.uint(32) as u32;
        let f_text = g.wstring();
        let f_unknown_10 = g.uint(64) as u64;
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, text: f_text, unknown_10: f_unknown_10 }
    }
}

impl Arb for RealmMessageGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let n_count = g.len(8);
        let f_messages = (0..n_count).map(|_| g.wstring()).collect();
        Self { unknown_0: f_unknown_0, messages: f_messages }
    }
}

impl Arb for CharacterEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        let f_name = g.wstring();
        let f_unknown_10 = g.uint(2) as u8;
        let f_unknown_14 = g.uint(5) as u8;
        let f_unknown_18 = g.uint(5) as u8;
        let f_unknown_1c = g.uint(32) as u32;
        let f_unknown_20 = g.uint(32) as u32;
        let n_count_a = g.len(32);
        let f_visuals_a = (0..n_count_a).map(|_| Visual16::arb(g)).collect();
        let n_count_b = g.len(32);
        let f_visuals_b = (0..n_count_b).map(|_| Visual16::arb(g)).collect();
        let f_unknown_40 = g.uint(15) as u16;
        let f_unknown_44 = g.uint(15) as u16;
        let f_unknown_48 = g.uint(14) as u16;
        let f_unknown_4c = core::array::from_fn(|_| g.f32());
        let f_unknown_60 = g.uint(3) as u8;
        let f_unknown_64 = g.bool();
        let f_unknown_68 = g.bool();
        let f_unknown_6c = g.uint(32) as u32;
        let n_custom_count = g.len(4);
        let f_custom_labels = (0..n_custom_count).map(|_| g.uint(32) as u32).collect();
        let f_custom_values = (0..n_custom_count).map(|_| g.uint(32) as u32).collect();
        let n_bone_count = g.len(32);
        let f_bones = (0..n_bone_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_98 = g.uint(32) as u32;
        Self { character_id: f_character_id, name: f_name, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, visuals_a: f_visuals_a, visuals_b: f_visuals_b, unknown_40: f_unknown_40, unknown_44: f_unknown_44, unknown_48: f_unknown_48, unknown_4c: f_unknown_4c, unknown_60: f_unknown_60, unknown_64: f_unknown_64, unknown_68: f_unknown_68, unknown_6c: f_unknown_6c, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones, unknown_98: f_unknown_98 }
    }
}

impl Arb for Visual16 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(7) as u8;
        let f_unknown_4 = g.uint(15) as u16;
        let f_unknown_8 = g.uint(14) as u16;
        let f_unknown_c = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c }
    }
}

impl Arb for CreateOption64 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_1c = g.uint(14) as u16;
        let f_unknown_20 = g.uint(14) as u16;
        let f_unknown_24 = g.uint(2) as u8;
        let f_unknown_28 = g.uint(14) as u16;
        let f_unknown_2c = g.uint(3) as u8;
        let f_unknown_30 = g.uint(15) as u16;
        let f_unknown_34 = g.uint(15) as u16;
        let f_unknown_38 = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, name: f_name, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38 }
    }
}

impl Arb for HardwareA {
    fn arb(g: &mut Gen) -> Self {
        let f_text_0 = g.wstring();
        let f_text_8 = g.wstring();
        let f_text_10 = g.wstring();
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_1c = g.uint(32) as u32;
        let f_unknown_20 = g.uint(32) as u32;
        let f_unknown_24 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(32) as u32;
        Self { text_0: f_text_0, text_8: f_text_8, text_10: f_text_10, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28 }
    }
}

impl Arb for HardwareB {
    fn arb(g: &mut Gen) -> Self {
        let f_text_0 = g.wstring();
        let f_unknown_8 = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        let f_unknown_18 = g.uint(32) as u32;
        Self { text_0: f_text_0, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 }
    }
}

impl Arb for HardwareC {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        let f_unknown_8 = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c }
    }
}

impl Arb for Vector3 {
    fn arb(g: &mut Gen) -> Self {
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        Self { x: f_x, y: f_y, z: f_z }
    }
}

impl Arb for HalfVector3 {
    fn arb(g: &mut Gen) -> Self {
        let f_x = F16(g.uint(16) as u16);
        let f_y = F16(g.uint(16) as u16);
        let f_z = F16(g.uint(16) as u16);
        Self { x: f_x, y: f_y, z: f_z }
    }
}

impl Arb for Half {
    fn arb(g: &mut Gen) -> Self {
        let f_value = F16(g.uint(16) as u16);
        Self { value: f_value }
    }
}

impl Arb for LogoutInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        let f_unknown_8 = g.byte_array::<120>();
        let f_unknown_80 = g.byte_array::<152>();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_80: f_unknown_80 }
    }
}

impl Arb for DestroyEventInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_removed_unit_id = g.uint(32) as u32;
        let f_cause_type = g.uint(32) as u32;
        let f_cause_id = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.bool();
        let f_unknown_14 = g.bool();
        let f_unknown_18 = g.bool();
        let f_unknown_1c = g.bool();
        let f_unknown_20 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_34 = g.uint(32) as u32;
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| DestroyEventEntry::arb(g)).collect();
        Self { removed_unit_id: f_removed_unit_id, cause_type: f_cause_type, cause_id: f_cause_id, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, entries: f_entries }
    }
}

impl Arb for DestroyEventEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(14) as u16;
        let f_unknown_8 = g.uint(64) as u64;
        Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8 }
    }
}

impl Arb for EntityCommand {
    fn arb(g: &mut Gen) -> Self {
        let f_body = EntityCommandBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for CommandU32 {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(32) as u32;
        Self { value: f_value }
    }
}

impl Arb for CommandFlag {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.bool();
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for CommandVector {
    fn arb(g: &mut Gen) -> Self {
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_blend = g.bool();
        Self { x: f_x, y: f_y, z: f_z, blend: f_blend }
    }
}

impl Arb for CommandVectorKeys {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(10);
        let f_times = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_values = (0..n_count).map(|_| Vector3::arb(g)).collect();
        let f_unknown_18 = g.uint(2) as u8;
        let f_unknown_1c = g.uint(32) as u32;
        let f_blend = g.bool();
        Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend }
    }
}

impl Arb for CommandPositionPath {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(10);
        let f_points = (0..n_count).map(|_| Vector3::arb(g)).collect();
        let f_unknown_10 = g.uint(16) as u16;
        let f_unknown_14 = g.uint(2) as u8;
        let f_unknown_18 = g.uint(4) as u8;
        let f_unknown_1c = g.uint(32) as u32;
        let f_blend = g.bool();
        Self { points: f_points, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend }
    }
}

impl Arb for CommandPosition5 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.f32();
        let f_unknown_8 = g.f32();
        let f_unknown_c = HalfVector3::arb(g);
        let f_unknown_14 = g.uint(4) as u8;
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_1c = g.bool();
        let f_unknown_20 = g.bool();
        let f_unknown_24 = g.bool();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24 }
    }
}

impl Arb for CommandPosition6 {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(10);
        let f_values = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_10 = g.uint(16) as u16;
        let f_unknown_14 = g.f32();
        let f_unknown_18 = g.f32();
        let f_unknown_1c = g.f32();
        let f_unknown_20 = HalfVector3::arb(g);
        let f_unknown_28 = g.uint(4) as u8;
        let f_unknown_2c = g.uint(32) as u32;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_34 = g.bool();
        let f_unknown_38 = g.bool();
        Self { values: f_values, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38 }
    }
}

impl Arb for CommandPosition7 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.f32();
        let f_unknown_4 = g.f32();
        let f_unknown_8 = g.f32();
        let f_unknown_c = Vector3::arb(g);
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_1c = g.f32();
        let f_unknown_20 = g.uint(32) as u32;
        let f_unknown_24 = g.bool();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24 }
    }
}

impl Arb for CommandHalfVector {
    fn arb(g: &mut Gen) -> Self {
        let f_value = HalfVector3::arb(g);
        let f_blend = g.bool();
        Self { value: f_value, blend: f_blend }
    }
}

impl Arb for CommandHalfVectorKeys {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(10);
        let f_times = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_values = (0..n_count).map(|_| HalfVector3::arb(g)).collect();
        let f_unknown_18 = g.uint(2) as u8;
        let f_unknown_1c = g.uint(32) as u32;
        let f_blend = g.bool();
        Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend }
    }
}

impl Arb for CommandRotation16 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.uint(16) as u16;
        let f_unknown_8 = g.f32();
        let f_unknown_c = g.uint(4) as u8;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.bool();
        let f_unknown_18 = g.bool();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 }
    }
}

impl Arb for CommandRotation17 {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(10);
        let f_values = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_10 = g.uint(16) as u16;
        let f_unknown_14 = g.f32();
        let f_unknown_18 = g.f32();
        let f_unknown_1c = g.f32();
        let f_unknown_20 = g.uint(4) as u8;
        let f_unknown_24 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(32) as u32;
        let f_unknown_2c = g.bool();
        Self { values: f_values, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c }
    }
}

impl Arb for CommandRotationUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_blend = g.bool();
        Self { unknown_0: f_unknown_0, blend: f_blend }
    }
}

impl Arb for CommandRotation20 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.f32();
        let f_unknown_4 = g.f32();
        let f_unknown_8 = g.f32();
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(16) as u16;
        let f_unknown_14 = g.uint(32) as u32;
        let f_unknown_18 = g.bool();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18 }
    }
}

impl Arb for CommandHalf {
    fn arb(g: &mut Gen) -> Self {
        let f_value = F16(g.uint(16) as u16);
        let f_blend = g.bool();
        Self { value: f_value, blend: f_blend }
    }
}

impl Arb for CommandHalfKeys {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(8);
        let f_times = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_values = (0..n_count).map(|_| Half::arb(g)).collect();
        let f_unknown_18 = g.uint(2) as u8;
        let f_unknown_1c = g.uint(32) as u32;
        let f_blend = g.bool();
        Self { times: f_times, values: f_values, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, blend: f_blend }
    }
}

impl Arb for CommandU32Keys {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(8);
        let f_times = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_values = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_18 = g.uint(32) as u32;
        Self { times: f_times, values: f_values, unknown_18: f_unknown_18 }
    }
}

impl Arb for SpellTargetInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.uint(8) as u8;
        let f_flags = g.uint(8) as u8;
        let f_stack_count = g.uint(16) as u16;
        let f_hit_kind = g.uint(4) as u8;
        let n_effect_count = g.len(8);
        let f_effects = (0..n_effect_count).map(|_| SpellEffectInfo::arb(g)).collect();
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4, flags: f_flags, stack_count: f_stack_count, hit_kind: f_hit_kind, effects: f_effects }
    }
}

impl Arb for SpellEffectInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_effect_id = g.uint(19) as u32;
        let f_effect_instance_id = g.uint(32) as u32;
        let f_delay_ms = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        let f_body = SpellEffectBody::arb(g);
        Self { spell4_effect_id: f_spell4_effect_id, effect_instance_id: f_effect_instance_id, delay_ms: f_delay_ms, duration_ms: f_duration_ms, body: f_body }
    }
}

impl Arb for SpellEffectFlag {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.bool();
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for DamageDescription {
    fn arb(g: &mut Gen) -> Self {
        let f_raw_damage = g.uint(32) as u32;
        let f_raw_scaled_damage = g.uint(32) as u32;
        let f_absorbed_amount = g.uint(32) as u32;
        let f_shield_absorbed_amount = g.uint(32) as u32;
        let f_adjusted_damage = g.uint(32) as u32;
        let f_overkill_amount = g.uint(32) as u32;
        let f_glance_amount = g.uint(32) as u32;
        let f_killed_target = g.bool();
        let f_combat_result = g.uint(4) as u8;
        let f_damage_type = g.uint(3) as u8;
        let n_component_count = g.len(8);
        let f_components = (0..n_component_count).map(|_| DamageComponent::arb(g)).collect();
        Self { raw_damage: f_raw_damage, raw_scaled_damage: f_raw_scaled_damage, absorbed_amount: f_absorbed_amount, shield_absorbed_amount: f_shield_absorbed_amount, adjusted_damage: f_adjusted_damage, overkill_amount: f_overkill_amount, glance_amount: f_glance_amount, killed_target: f_killed_target, combat_result: f_combat_result, damage_type: f_damage_type, components: f_components }
    }
}

impl Arb for DamageComponent {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        let f_unknown_8 = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_1c = g.uint(3) as u8;
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c }
    }
}

impl Arb for SpellPositionA {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_flags = g.uint(8) as u8;
        let f_position = Vector3::arb(g);
        let f_yaw = g.f32();
        let f_unknown_18 = g.uint(32) as u32;
        Self { unit_id: f_unit_id, flags: f_flags, position: f_position, yaw: f_yaw, unknown_18: f_unknown_18 }
    }
}

impl Arb for SpellPositionB {
    fn arb(g: &mut Gen) -> Self {
        let f_key = g.uint(16) as u16;
        let f_unit_id = g.uint(32) as u32;
        let f_flags = g.uint(8) as u8;
        let f_position = Vector3::arb(g);
        let f_yaw = g.f32();
        let f_unknown_1c = g.uint(32) as u32;
        Self { key: f_key, unit_id: f_unit_id, flags: f_flags, position: f_position, yaw: f_yaw, unknown_1c: f_unknown_1c }
    }
}

impl Arb for SpellMissileInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.f32();
        let f_unknown_4 = g.f32();
        let f_unknown_8 = g.f32();
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = Vector3::arb(g);
        let f_unknown_20 = g.bool();
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_20: f_unknown_20 }
    }
}

impl Arb for SpellTargetResult {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_result = g.uint(4) as u8;
        let f_unknown_8 = g.uint(32) as u32;
        Self { unit_id: f_unit_id, result: f_result, unknown_8: f_unknown_8 }
    }
}

impl Arb for SpellTargetValue {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_value = g.uint(32) as u32;
        Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id, value: f_value }
    }
}

impl Arb for AbilityBookEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_base_id = g.uint(18) as u32;
        let f_tier = g.uint(4) as u8;
        let f_spec_index = g.uint(3) as u8;
        Self { spell4_base_id: f_spell4_base_id, tier: f_tier, spec_index: f_spec_index }
    }
}

impl Arb for ActionSetEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_shortcut_type = g.uint(4) as u8;
        let f_location = ItemLocation::arb(g);
        let f_object_id = g.uint(32) as u32;
        Self { shortcut_type: f_shortcut_type, location: f_location, object_id: f_object_id }
    }
}

impl Arb for ItemLocation {
    fn arb(g: &mut Gen) -> Self {
        let f_location = g.uint(9) as u16;
        let f_slot = g.uint(32) as u32;
        Self { location: f_location, slot: f_slot }
    }
}

impl Arb for UnitPropertyValue {
    fn arb(g: &mut Gen) -> Self {
        let f_property = g.uint(8) as u8;
        let f_base_value = g.f32();
        let f_value = g.f32();
        Self { property: f_property, base_value: f_base_value, value: f_value }
    }
}

impl Arb for CombatLogSpellHeader {
    fn arb(g: &mut Gen) -> Self {
        let f_caster_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_spell_id = g.uint(18) as u32;
        let f_combat_result = g.uint(4) as u8;
        Self { caster_unit_id: f_caster_unit_id, target_unit_id: f_target_unit_id, spell_id: f_spell_id, combat_result: f_combat_result }
    }
}

impl Arb for CombatLogAmount {
    fn arb(g: &mut Gen) -> Self {
        let f_amount = g.uint(32) as u32;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { amount: f_amount, header: f_header }
    }
}

impl Arb for CombatLogCCState {
    fn arb(g: &mut Gen) -> Self {
        let f_cc_state = g.uint(5) as u8;
        let f_removed = g.bool();
        let f_interrupt_armor_hit = g.uint(32) as u32;
        let f_cc_result = g.uint(4) as u8;
        let f_diminishing_returns_id = g.uint(14) as u16;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { cc_state: f_cc_state, removed: f_removed, interrupt_armor_hit: f_interrupt_armor_hit, cc_result: f_cc_result, diminishing_returns_id: f_diminishing_returns_id, header: f_header }
    }
}

impl Arb for CombatLogCCStateBreak {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_cc_state = g.uint(5) as u8;
        Self { unit_id: f_unit_id, cc_state: f_cc_state }
    }
}

impl Arb for CombatLogDamage {
    fn arb(g: &mut Gen) -> Self {
        let f_damage = g.uint(32) as u32;
        let f_raw_damage = g.uint(32) as u32;
        let f_shield = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        let f_overkill = g.uint(32) as u32;
        let f_glance = g.uint(32) as u32;
        let f_target_vulnerable = g.bool();
        let f_target_killed = g.bool();
        let f_periodic = g.bool();
        let f_damage_type = g.uint(3) as u8;
        let f_effect_type = g.uint(8) as u8;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { damage: f_damage, raw_damage: f_raw_damage, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_vulnerable: f_target_vulnerable, target_killed: f_target_killed, periodic: f_periodic, damage_type: f_damage_type, effect_type: f_effect_type, header: f_header }
    }
}

impl Arb for CombatLogReflect {
    fn arb(g: &mut Gen) -> Self {
        let f_damage = g.uint(32) as u32;
        let f_raw_damage = g.uint(32) as u32;
        let f_shield = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        let f_overkill = g.uint(32) as u32;
        let f_glance = g.uint(32) as u32;
        let f_target_killed = g.bool();
        let f_unknown_1c = g.bool();
        let f_damage_type = g.uint(3) as u8;
        let f_effect_type = g.uint(8) as u8;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { damage: f_damage, raw_damage: f_raw_damage, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_killed: f_target_killed, unknown_1c: f_unknown_1c, damage_type: f_damage_type, effect_type: f_effect_type, header: f_header }
    }
}

impl Arb for CombatLogFallingDamage {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_damage = g.uint(32) as u32;
        Self { unit_id: f_unit_id, damage: f_damage }
    }
}

impl Arb for CombatLogLifeSteal {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_health_stolen = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        Self { unit_id: f_unit_id, health_stolen: f_health_stolen, absorption: f_absorption }
    }
}

impl Arb for CombatLogDispel {
    fn arb(g: &mut Gen) -> Self {
        let f_removes_single_instance = g.bool();
        let f_instances_removed = g.uint(32) as u32;
        let f_removed_spell_id = g.uint(18) as u32;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { removes_single_instance: f_removes_single_instance, instances_removed: f_instances_removed, removed_spell_id: f_removed_spell_id, header: f_header }
    }
}

impl Arb for CombatLogHeal {
    fn arb(g: &mut Gen) -> Self {
        let f_heal = g.uint(32) as u32;
        let f_overheal = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        let f_effect_type = g.uint(8) as u8;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { heal: f_heal, overheal: f_overheal, absorption: f_absorption, effect_type: f_effect_type, header: f_header }
    }
}

impl Arb for CombatLogTransference {
    fn arb(g: &mut Gen) -> Self {
        let f_damage = g.uint(32) as u32;
        let f_damage_type = g.uint(3) as u8;
        let f_shield = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        let f_overkill = g.uint(32) as u32;
        let f_glance = g.uint(32) as u32;
        let f_target_vulnerable = g.bool();
        let n_heal_count = g.len(32);
        let f_heals = (0..n_heal_count).map(|_| CombatLogTransferenceHeal::arb(g)).collect();
        let f_header = CombatLogSpellHeader::arb(g);
        Self { damage: f_damage, damage_type: f_damage_type, shield: f_shield, absorption: f_absorption, overkill: f_overkill, glance: f_glance, target_vulnerable: f_target_vulnerable, heals: f_heals, header: f_header }
    }
}

impl Arb for CombatLogTransferenceHeal {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_heal = g.uint(32) as u32;
        let f_vital = g.uint(5) as u8;
        let f_overheal = g.uint(32) as u32;
        let f_absorption = g.uint(32) as u32;
        Self { unit_id: f_unit_id, heal: f_heal, vital: f_vital, overheal: f_overheal, absorption: f_absorption }
    }
}

impl Arb for CombatLogVitalModifier {
    fn arb(g: &mut Gen) -> Self {
        let f_amount = g.f32();
        let f_vital = g.uint(5) as u8;
        let f_show_combat_log = g.bool();
        let f_header = CombatLogSpellHeader::arb(g);
        Self { amount: f_amount, vital: f_vital, show_combat_log: f_show_combat_log, header: f_header }
    }
}

impl Arb for CombatLogFlag {
    fn arb(g: &mut Gen) -> Self {
        let f_flag = g.bool();
        let f_header = CombatLogSpellHeader::arb(g);
        Self { flag: f_flag, header: f_header }
    }
}

impl Arb for CombatLogInterrupted {
    fn arb(g: &mut Gen) -> Self {
        let f_interrupting_spell_id = g.uint(18) as u32;
        let f_cast_result = g.uint(9) as u16;
        let f_header = CombatLogSpellHeader::arb(g);
        Self { interrupting_spell_id: f_interrupting_spell_id, cast_result: f_cast_result, header: f_header }
    }
}

impl Arb for CombatLogKillStreak {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_stat_type = g.uint(5) as u8;
        let f_streak = g.uint(32) as u32;
        Self { unit_id: f_unit_id, stat_type: f_stat_type, streak: f_streak }
    }
}

impl Arb for CombatLogUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for CombatLogStealth {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_exiting = g.bool();
        Self { unit_id: f_unit_id, exiting: f_exiting }
    }
}

impl Arb for CombatLogPet {
    fn arb(g: &mut Gen) -> Self {
        let f_dismissed = g.bool();
        let f_killed = g.bool();
        let f_header = CombatLogSpellHeader::arb(g);
        Self { dismissed: f_dismissed, killed: f_killed, header: f_header }
    }
}

impl Arb for CombatLogExperience {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_xp = g.uint(32) as u32;
        let f_rest_xp = g.uint(32) as u32;
        let f_elder_points = g.uint(32) as u32;
        let f_rest_elder_points = g.uint(32) as u32;
        Self { unit_id: f_unit_id, xp: f_xp, rest_xp: f_rest_xp, elder_points: f_elder_points, rest_elder_points: f_rest_elder_points }
    }
}

impl Arb for CombatLogModifying {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_host_item_id = g.uint(18) as u32;
        let f_added_item_id = g.uint(32) as u32;
        let f_removed_item_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id, host_item_id: f_host_item_id, added_item_id: f_added_item_id, removed_item_id: f_removed_item_id }
    }
}

impl Arb for CombatLogDurabilityLoss {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_amount = g.f32();
        Self { unit_id: f_unit_id, amount: f_amount }
    }
}

impl Arb for CombatLogItem {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_item_id = g.uint(18) as u32;
        Self { unit_id: f_unit_id, item_id: f_item_id }
    }
}

impl Arb for CombatLogBuildSwitch {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_spec_index = g.uint(3) as u8;
        Self { unit_id: f_unit_id, spec_index: f_spec_index }
    }
}

impl Arb for CombatLogDatacube {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_datacube_type = g.uint(3) as u8;
        let f_has_pieces = g.bool();
        Self { unit_id: f_unit_id, datacube_type: f_datacube_type, has_pieces: f_has_pieces }
    }
}

impl Arb for QuestInitCompleted {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_counts_for_period = g.bool();
        Self { quest_id: f_quest_id, counts_for_period: f_counts_for_period }
    }
}

impl Arb for QuestInitInactive {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_state = g.uint(4) as u8;
        Self { quest_id: f_quest_id, state: f_state }
    }
}

impl Arb for QuestInitActive {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_state = g.uint(4) as u8;
        let f_dynamic_objective_id = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        let n_objective_count = g.len(32);
        let f_objective_counts = (0..n_objective_count).map(|_| g.uint(32) as u32).collect();
        let f_time_remaining_ms = g.uint(32) as u32;
        let f_objective_time_remaining_ms = (0..n_objective_count).map(|_| g.uint(32) as u32).collect();
        Self { quest_id: f_quest_id, state: f_state, dynamic_objective_id: f_dynamic_objective_id, flags: f_flags, objective_counts: f_objective_counts, time_remaining_ms: f_time_remaining_ms, objective_time_remaining_ms: f_objective_time_remaining_ms }
    }
}

impl Arb for LuaEventParam {
    fn arb(g: &mut Gen) -> Self {
        let f_value = LuaEventValue::arb(g);
        Self { value: f_value }
    }
}

impl Arb for LuaEventInt {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(32) as u32;
        Self { value: f_value }
    }
}

impl Arb for LuaEventString {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.wstring();
        Self { value: f_value }
    }
}

impl Arb for LuaEventUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for LuaEventBool {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.bool();
        Self { value: f_value }
    }
}

impl Arb for LuaEventObject {
    fn arb(g: &mut Gen) -> Self {
        let f_object_id = g.uint(18) as u32;
        Self { object_id: f_object_id }
    }
}

impl Arb for LuaEventQuest {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        Self { quest_id: f_quest_id }
    }
}

impl Arb for VendorCategory {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(32) as u32;
        let f_name_text_id = g.uint(32) as u32;
        Self { group_id: f_group_id, name_text_id: f_name_text_id }
    }
}

impl Arb for VendorItem {
    fn arb(g: &mut Gen) -> Self {
        let f_index = g.uint(32) as u32;
        let f_item_type = g.uint(4) as u8;
        let f_item_id = g.uint(32) as u32;
        let f_currency_price_type = g.uint(32) as u32;
        let f_stock_count = g.uint(32) as u32;
        let f_prerequisite_id = g.uint(17) as u32;
        let f_currency_price_amount = g.uint(32) as u32;
        let f_group_id = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        let f_costs = core::array::from_fn(|_| VendorItemCost::arb(g));
        Self { index: f_index, item_type: f_item_type, item_id: f_item_id, currency_price_type: f_currency_price_type, stock_count: f_stock_count, prerequisite_id: f_prerequisite_id, currency_price_amount: f_currency_price_amount, group_id: f_group_id, flags: f_flags, unknown_28: f_unknown_28, unknown_30: f_unknown_30, costs: f_costs }
    }
}

impl Arb for VendorItemCost {
    fn arb(g: &mut Gen) -> Self {
        let f_kind = g.uint(3) as u8;
        let f_amount = g.uint(32) as u32;
        let f_id = g.uint(32) as u32;
        Self { kind: f_kind, amount: f_amount, id: f_id }
    }
}

impl Arb for VendorBuybackItem {
    fn arb(g: &mut Gen) -> Self {
        let f_buyback_id = g.uint(32) as u32;
        let f_item_id = g.uint(18) as u32;
        let f_quantity = g.uint(32) as u32;
        let f_unknown_10 = g.uint(64) as u64;
        let f_unknown_18 = g.uint(32) as u32;
        let f_unknown_20 = g.uint(64) as u64;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(18) as u32;
        let f_unknown_34 = core::array::from_fn(|_| g.uint(32) as u32);
        let f_unknown_48 = core::array::from_fn(|_| g.uint(32) as u32);
        let f_price1_amount = g.uint(64) as u64;
        let f_price2_amount = g.uint(64) as u64;
        let f_price1_currency_type = g.uint(4) as u8;
        let f_price2_currency_type = g.uint(4) as u8;
        let f_unknown_80 = g.uint(32) as u32;
        Self { buyback_id: f_buyback_id, item_id: f_item_id, quantity: f_quantity, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_48: f_unknown_48, price1_amount: f_price1_amount, price2_amount: f_price2_amount, price1_currency_type: f_price1_currency_type, price2_currency_type: f_price2_currency_type, unknown_80: f_unknown_80 }
    }
}

impl Arb for ItemRecord {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_unknown_8 = g.uint(64) as u64;
        let f_item_id = g.uint(18) as u32;
        let f_location = ItemLocation::arb(g);
        let f_stack_count = g.uint(32) as u32;
        let f_charges = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_38 = g.uint(64) as u64;
        let f_durability = g.f32();
        let f_unknown_44 = g.uint(32) as u32;
        let f_flags = g.uint(8) as u8;
        let f_return_time_ms = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        let f_trade_window_ms = g.uint(32) as u32;
        let f_return_costs = core::array::from_fn(|_| ItemCost::arb(g));
        let f_unknown_70 = g.uint(18) as u32;
        let n_multiplier_count = g.len(3);
        let f_multipliers = (0..n_multiplier_count).map(|_| g.f32()).collect();
        let n_unknown_80_count = g.len(4);
        let f_unknown_88 = (0..n_unknown_80_count).map(|_| g.uint(32) as u32).collect();
        let n_trader_count = g.len(6);
        let f_traders = (0..n_trader_count).map(|_| ItemCharacterIdentity::arb(g)).collect();
        let f_unknown_a0 = g.uint(32) as u32;
        Self { item_guid: f_item_guid, unknown_8: f_unknown_8, item_id: f_item_id, location: f_location, stack_count: f_stack_count, charges: f_charges, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_38: f_unknown_38, durability: f_durability, unknown_44: f_unknown_44, flags: f_flags, return_time_ms: f_return_time_ms, duration_ms: f_duration_ms, trade_window_ms: f_trade_window_ms, return_costs: f_return_costs, unknown_70: f_unknown_70, multipliers: f_multipliers, unknown_88: f_unknown_88, traders: f_traders, unknown_a0: f_unknown_a0 }
    }
}

impl Arb for ItemCost {
    fn arb(g: &mut Gen) -> Self {
        let f_kind = g.uint(3) as u8;
        let f_amount = g.uint(32) as u32;
        let f_id = g.uint(32) as u32;
        Self { kind: f_kind, amount: f_amount, id: f_id }
    }
}

impl Arb for ItemCharacterIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_character_id = g.uint(64) as u64;
        Self { realm_id: f_realm_id, character_id: f_character_id }
    }
}

impl Arb for ItemPlacement {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_inventory_id = g.uint(64) as u64;
        Self { item_guid: f_item_guid, inventory_id: f_inventory_id }
    }
}

impl Arb for LootItem {
    fn arb(g: &mut Gen) -> Self {
        let f_loot_id = g.uint(32) as u32;
        let f_type = g.uint(32) as u32;
        let f_static_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        let f_can_loot = g.bool();
        let f_unknown_14 = g.bool();
        let f_unknown_18 = g.bool();
        let f_explicit_only = g.bool();
        let f_time_left_ms = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_34 = g.uint(32) as u32;
        let n_eligible_count = g.len(32);
        let f_eligible = (0..n_eligible_count).map(|_| ItemCharacterIdentity::arb(g)).collect();
        Self { loot_id: f_loot_id, r#type: f_type, static_id: f_static_id, count: f_count, can_loot: f_can_loot, unknown_14: f_unknown_14, unknown_18: f_unknown_18, explicit_only: f_explicit_only, time_left_ms: f_time_left_ms, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, eligible: f_eligible }
    }
}

impl Arb for ChatChannelId {
    fn arb(g: &mut Gen) -> Self {
        let f_type = g.uint(14) as u16;
        let f_id = g.uint(64) as u64;
        Self { r#type: f_type, id: f_id }
    }
}

impl Arb for ChatCharacterIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(14) as u16;
        let f_character_id = g.uint(64) as u64;
        Self { realm_id: f_realm_id, character_id: f_character_id }
    }
}

impl Arb for ChatText {
    fn arb(g: &mut Gen) -> Self {
        let f_text = g.wstring();
        let n_format_count = g.len(5);
        let f_formats = (0..n_format_count).map(|_| ChatFormat::arb(g)).collect();
        let f_cross_faction = g.bool();
        let f_message_id = g.uint(16) as u16;
        Self { text: f_text, formats: f_formats, cross_faction: f_cross_faction, message_id: f_message_id }
    }
}

impl Arb for ChatTextOut {
    fn arb(g: &mut Gen) -> Self {
        let f_text = g.wstring();
        let n_format_count = g.len(5);
        let f_formats = (0..n_format_count).map(|_| ChatFormat::arb(g)).collect();
        let f_message_id = g.uint(16) as u16;
        Self { text: f_text, formats: f_formats, message_id: f_message_id }
    }
}

impl Arb for ChatFormat {
    fn arb(g: &mut Gen) -> Self {
        let f_start = g.uint(16) as u16;
        let f_end = g.uint(16) as u16;
        let f_body = ChatFormatBody::arb(g);
        Self { start: f_start, end: f_end, body: f_body }
    }
}

impl Arb for ChatFormatFlag {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.bool();
        Self { value: f_value }
    }
}

impl Arb for ChatFormatU32 {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(32) as u32;
        Self { value: f_value }
    }
}

impl Arb for ChatFormatItemId {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        Self { item_id: f_item_id }
    }
}

impl Arb for ChatFormatQuestId {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        Self { quest_id: f_quest_id }
    }
}

impl Arb for ChatFormatArticleId {
    fn arb(g: &mut Gen) -> Self {
        let f_article_id = g.uint(14) as u16;
        Self { article_id: f_article_id }
    }
}

impl Arb for ChatFormatItemGuid {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        Self { item_guid: f_item_guid }
    }
}

impl Arb for ChatFormatNavPoint {
    fn arb(g: &mut Gen) -> Self {
        let f_map_zone_id = g.uint(14) as u16;
        let f_x = g.f32();
        let f_z = g.f32();
        Self { map_zone_id: f_map_zone_id, x: f_x, z: f_z }
    }
}

impl Arb for ChatFormatItem {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_item_id = g.uint(18) as u32;
        let f_unknown_10 = g.uint(64) as u64;
        let f_unknown_18 = g.uint(64) as u64;
        let f_unknown_20 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        let f_unknown_34 = g.uint(32) as u32;
        let f_unknown_38 = g.uint(8) as u8;
        let f_unknown_3c = g.uint(18) as u32;
        let n_count_40 = g.len(3);
        let f_values_48 = (0..n_count_40).map(|_| g.uint(32) as u32).collect();
        let n_count_50 = g.len(4);
        let f_values_58 = (0..n_count_50).map(|_| g.uint(32) as u32).collect();
        Self { item_guid: f_item_guid, item_id: f_item_id, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_28: f_unknown_28, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38, unknown_3c: f_unknown_3c, values_48: f_values_48, values_58: f_values_58 }
    }
}

impl Arb for LocalizedMessage {
    fn arb(g: &mut Gen) -> Self {
        let f_text_id = g.uint(32) as u32;
        let f_text_line_id = g.uint(32) as u32;
        let n_arg_count = g.len(8);
        let f_args = (0..n_arg_count).map(|_| LocalizedArg::arb(g)).collect();
        Self { text_id: f_text_id, text_line_id: f_text_line_id, args: f_args }
    }
}

impl Arb for LocalizedArg {
    fn arb(g: &mut Gen) -> Self {
        let f_body = LocalizedArgBody::arb(g);
        let f_unknown_38 = g.uint(32) as u32;
        let f_name = AsciiString::arb(g);
        Self { body: f_body, unknown_38: f_unknown_38, name: f_name }
    }
}

impl Arb for LocalizedArgCreature {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_id = g.uint(18) as u32;
        Self { creature_id: f_creature_id }
    }
}

impl Arb for LocalizedArgString {
    fn arb(g: &mut Gen) -> Self {
        let f_text = g.wstring();
        Self { text: f_text }
    }
}

impl Arb for LocalizedArgTextId {
    fn arb(g: &mut Gen) -> Self {
        let f_text_id = g.uint(21) as u32;
        Self { text_id: f_text_id }
    }
}

impl Arb for LocalizedArgCharacter {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_level = g.uint(32) as u32;
        let f_gender = g.uint(2) as u8;
        let f_race = g.uint(5) as u8;
        let f_class = g.uint(5) as u8;
        let f_faction = g.uint(14) as u16;
        let f_path = g.uint(3) as u8;
        let f_title_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, name: f_name, level: f_level, gender: f_gender, race: f_race, class: f_class, faction: f_faction, path: f_path, title_id: f_title_id }
    }
}

impl Arb for LocalizedArgUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_creature_id = g.uint(18) as u32;
        Self { unit_id: f_unit_id, creature_id: f_creature_id }
    }
}

impl Arb for LocalizedArgPlayer {
    fn arb(g: &mut Gen) -> Self {
        let f_unused = g.uint(32) as u32;
        Self { unused: f_unused }
    }
}

impl Arb for AsciiString {
    fn arb(g: &mut Gen) -> Self {
        let f_body = AsciiStringBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for AsciiStringShort {
    fn arb(g: &mut Gen) -> Self {
        let n_length = g.len(7);
        let f_chars = g.bytes(n_length);
        Self { chars: f_chars }
    }
}

impl Arb for AsciiStringLong {
    fn arb(g: &mut Gen) -> Self {
        let n_length = g.len(15);
        let f_chars = g.bytes(n_length);
        Self { chars: f_chars }
    }
}

impl Arb for RegisterUnitKind20 {
    fn arb(g: &mut Gen) -> Self {
        let f_character_key_08 = g.uint(64) as u64;
        let f_unknown_10 = g.uint(14) as u16;
        let f_name_18 = g.wstring();
        let f_race = g.uint(5) as u8;
        let f_class = g.uint(5) as u8;
        let f_sex = g.uint(2) as u8;
        let f_unknown_30 = g.uint(64) as u64;
        let n_count_38 = g.len(8);
        let f_words_40 = (0..n_count_38).map(|_| g.uint(32) as u32).collect();
        let f_string_48 = g.wstring();
        let f_unknown_50 = g.uint(4) as u8;
        let n_count_54 = g.len(5);
        let f_words_58 = (0..n_count_54).map(|_| g.uint(64) as u64).collect();
        let n_count_60 = g.len(6);
        let f_words_68 = (0..n_count_60).map(|_| g.uint(32) as u32).collect();
        let f_unknown_70 = g.uint(3) as u8;
        let f_unknown_74 = g.uint(8) as u8;
        let f_unknown_78 = g.uint(14) as u16;
        Self { character_key_08: f_character_key_08, unknown_10: f_unknown_10, name_18: f_name_18, race: f_race, class: f_class, sex: f_sex, unknown_30: f_unknown_30, words_40: f_words_40, string_48: f_string_48, unknown_50: f_unknown_50, words_58: f_words_58, words_68: f_words_68, unknown_70: f_unknown_70, unknown_74: f_unknown_74, unknown_78: f_unknown_78 }
    }
}

impl Arb for RegisterUnitCreature {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_quest_objective_index = g.int(8) as i8;
        Self { creature_record_id: f_creature_record_id, quest_objective_index: f_quest_objective_index }
    }
}

impl Arb for RegisterUnitPinataLoot {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_static_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        let f_loot_item_type = g.uint(4) as u8;
        Self { creature_record_id: f_creature_record_id, static_id: f_static_id, count: f_count, loot_item_type: f_loot_item_type }
    }
}

impl Arb for RegisterUnitRecordOnly {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        Self { creature_record_id: f_creature_record_id }
    }
}

impl Arb for VehiclePassenger {
    fn arb(g: &mut Gen) -> Self {
        let f_seat_type = g.uint(2) as u8;
        let f_seat_index = g.uint(3) as u8;
        let f_unit_id = g.uint(32) as u32;
        Self { seat_type: f_seat_type, seat_index: f_seat_index, unit_id: f_unit_id }
    }
}

impl Arb for RegisterUnitVehicle {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_unit_vehicle_id = g.uint(14) as u16;
        let n_passenger_count = g.len(3);
        let f_passengers = (0..n_passenger_count).map(|_| VehiclePassenger::arb(g)).collect();
        Self { creature_record_id: f_creature_record_id, unit_vehicle_id: f_unit_vehicle_id, passengers: f_passengers }
    }
}

impl Arb for RegisterUnitMount {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_unit_vehicle_id = g.uint(14) as u16;
        let f_owner_unit_id = g.uint(32) as u32;
        let n_passenger_count = g.len(3);
        let f_passengers = (0..n_passenger_count).map(|_| VehiclePassenger::arb(g)).collect();
        Self { creature_record_id: f_creature_record_id, unit_vehicle_id: f_unit_vehicle_id, owner_unit_id: f_owner_unit_id, passengers: f_passengers }
    }
}

impl Arb for RegisterUnitScanBot {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_owner_unit_id = g.uint(32) as u32;
        let f_profile_id = g.uint(15) as u16;
        let f_name = g.wstring();
        Self { creature_record_id: f_creature_record_id, owner_unit_id: f_owner_unit_id, profile_id: f_profile_id, name: f_name }
    }
}

impl Arb for RegisterUnitPortal {
    fn arb(g: &mut Gen) -> Self {
        let f_creature_record_id = g.uint(18) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        Self { creature_record_id: f_creature_record_id, unknown_4: f_unknown_4 }
    }
}

impl Arb for RegisterUnitEntries88Tag0 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        Self { value_0: f_value_0 }
    }
}

impl Arb for RegisterUnitEntries88Tag1 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        Self { value_0: f_value_0 }
    }
}

impl Arb for RegisterUnitEntries88Tag2 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(32) as u32;
        Self { value_0: f_value_0, value_1: f_value_1 }
    }
}

impl Arb for RegisterUnitEntries88 {
    fn arb(g: &mut Gen) -> Self {
        let f_stat = g.uint(5) as u8;
        let f_body = RegisterUnitEntries88Body::arb(g);
        Self { stat: f_stat, body: f_body }
    }
}

impl Arb for RegisterUnitEntriesA8 {
    fn arb(g: &mut Gen) -> Self {
        let f_property = g.uint(8) as u8;
        let f_base = g.f32();
        let f_value = g.f32();
        Self { property: f_property, base: f_base, value: f_value }
    }
}

impl Arb for RegisterUnitEntriesB8 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(7) as u8;
        let f_value_1 = g.uint(15) as u16;
        let f_value_2 = g.uint(14) as u16;
        let f_value_3 = g.uint(32) as u32;
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3 }
    }
}

impl Arb for RegisterUnitBit {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.uint(1) as u8;
        Self { value: f_value }
    }
}

impl Arb for RegisterUnitRecord94890 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(19) as u32;
        let f_value_1 = g.uint(32) as u32;
        let f_value_2 = g.uint(32) as u32;
        let f_value_3 = g.uint(32) as u32;
        let f_body_4 = RegisterUnitRecord94890Body::arb(g);
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, body_4: f_body_4 }
    }
}

impl Arb for RegisterUnitRecord94aa0 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(8) as u8;
        let f_value_2 = g.uint(8) as u8;
        let f_value_3 = g.uint(16) as u16;
        let f_value_4 = g.uint(4) as u8;
        let n_count_5 = g.len(8);
        let f_records_5 = (0..n_count_5).map(|_| RegisterUnitRecord94890::arb(g)).collect();
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, records_5: f_records_5 }
    }
}

impl Arb for RegisterUnitRecord94970 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(8) as u8;
        let f_value_2 = core::array::from_fn(|_| g.uint(32) as u32);
        let f_value_3 = g.uint(32) as u32;
        let f_value_4 = g.uint(32) as u32;
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4 }
    }
}

impl Arb for RegisterUnitRecord94a00 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(16) as u16;
        let f_value_1 = g.uint(32) as u32;
        let f_value_2 = g.uint(8) as u8;
        let f_value_3 = core::array::from_fn(|_| g.uint(32) as u32);
        let f_value_4 = g.uint(32) as u32;
        let f_value_5 = g.uint(32) as u32;
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, value_5: f_value_5 }
    }
}

impl Arb for RegisterUnitEntriesC8 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(32) as u32;
        let f_value_2 = g.uint(32) as u32;
        let f_value_3 = g.uint(18) as u32;
        let f_value_4 = g.uint(1) as u8;
        let n_count_5 = g.len(32);
        let f_records_5 = (0..n_count_5).map(|_| RegisterUnitRecord94aa0::arb(g)).collect();
        let n_count_7 = g.len(8);
        let f_records_7 = (0..n_count_7).map(|_| RegisterUnitRecord94970::arb(g)).collect();
        let n_count_9 = g.len(8);
        let f_records_9 = (0..n_count_9).map(|_| RegisterUnitRecord94a00::arb(g)).collect();
        Self { value_0: f_value_0, value_1: f_value_1, value_2: f_value_2, value_3: f_value_3, value_4: f_value_4, records_5: f_records_5, records_7: f_records_7, records_9: f_records_9 }
    }
}

impl Arb for RegisterUnitVariantE8Tag1 {
    fn arb(g: &mut Gen) -> Self {
        let f_vendor_prerequisite = g.uint(17) as u32;
        Self { vendor_prerequisite: f_vendor_prerequisite }
    }
}

impl Arb for RegisterUnitVariantF0Tag1 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(64) as u64;
        let f_value_1 = g.uint(14) as u16;
        Self { value_0: f_value_0, value_1: f_value_1 }
    }
}

impl Arb for RegisterUnitVariant108Tag1 {
    fn arb(g: &mut Gen) -> Self {
        let f_value_0 = g.uint(32) as u32;
        let f_value_1 = g.uint(18) as u32;
        Self { value_0: f_value_0, value_1: f_value_1 }
    }
}

impl Arb for RealmTransferDestination {
    fn arb(g: &mut Gen) -> Self {
        let f_realm = RealmEntry::arb(g);
        let f_is_free = g.bool();
        Self { realm: f_realm, is_free: f_is_free }
    }
}

impl Arb for CharacterFriendEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_friendship_uuid = g.uint(64) as u64;
        let f_character = ItemCharacterIdentity::arb(g);
        let f_note = g.wstring();
        let f_friendship_type = g.uint(4) as u8;
        Self { friendship_uuid: f_friendship_uuid, character: f_character, note: f_note, friendship_type: f_friendship_type }
    }
}

impl Arb for CharacterFriendInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64) as u64;
        let f_inviter = ItemCharacterIdentity::arb(g);
        let f_seen_state = g.uint(3) as u8;
        let f_days_until_expired = g.f32();
        let f_note = g.wstring();
        let f_character_name = g.wstring();
        let f_class_id = g.uint(14) as u16;
        let f_path_id = g.uint(3) as u8;
        let f_level = g.uint(8) as u8;
        Self { invite_uuid: f_invite_uuid, inviter: f_inviter, seen_state: f_seen_state, days_until_expired: f_days_until_expired, note: f_note, character_name: f_character_name, class_id: f_class_id, path_id: f_path_id, level: f_level }
    }
}

impl Arb for Ping {
    fn arb(g: &mut Gen) -> Self {
        let f_index = g.uint(8) as u8;
        Self { index: f_index }
    }
}

impl Arb for Pong {
    fn arb(g: &mut Gen) -> Self {
        let f_index = g.uint(8) as u8;
        Self { index: f_index }
    }
}

impl Arb for NoOp {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ServerHello {
    fn arb(g: &mut Gen) -> Self {
        let f_build = g.uint(32) as u32;
        let f_realm_id = g.uint(32) as u32;
        let f_unknown_8 = g.uint(32) as u32;
        let f_unknown_c = g.uint(32) as u32;
        let f_unknown_10 = g.uint(64) as u64;
        let f_unknown_18 = g.uint(16) as u16;
        let f_unknown_1c = g.uint(5) as u8;
        let f_message_table_hash = g.uint(32) as u32;
        let f_unknown_24 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(64) as u64;
        let f_unknown_30 = g.uint(32) as u32;
        Self { build: f_build, realm_id: f_realm_id, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, message_table_hash: f_message_table_hash, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_30: f_unknown_30 }
    }
}

impl Arb for MaxCharacterLevelAchieved {
    fn arb(g: &mut Gen) -> Self {
        let f_level = g.uint(32) as u32;
        Self { level: f_level }
    }
}

impl Arb for WorldEntered {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for PetSpawned {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_unit_id = g.uint(32) as u32;
        let f_pet_spell_or_object_id = g.uint(18) as u32;
        let f_valid_stances_mask = g.uint(5) as u8;
        let f_stance_mask = g.uint(5) as u8;
        Self { pet_unit_id: f_pet_unit_id, pet_spell_or_object_id: f_pet_spell_or_object_id, valid_stances_mask: f_valid_stances_mask, stance_mask: f_stance_mask }
    }
}

impl Arb for ActionBarPetCommand {
    fn arb(g: &mut Gen) -> Self {
        let f_bar_index = g.uint(32) as u32;
        let f_slot_index = g.uint(32) as u32;
        Self { bar_index: f_bar_index, slot_index: f_slot_index }
    }
}

impl Arb for InboundPregameEnvelope {
    fn arb(g: &mut Gen) -> Self {
        let f_frame = g.frame();
        Self { frame: f_frame }
    }
}

impl Arb for ItemTraders {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let n_trader_count = g.len(32);
        let f_traders = (0..n_trader_count).map(|_| ItemCharacterIdentity::arb(g)).collect();
        let f_trade_window_ms = g.uint(32) as u32;
        Self { item_guid: f_item_guid, traders: f_traders, trade_window_ms: f_trade_window_ms }
    }
}

impl Arb for LogoutUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_time_remaining_ms = g.uint(32) as u32;
        let f_cancel = g.bool();
        let f_info = LogoutInfo::arb(g);
        Self { time_remaining_ms: f_time_remaining_ms, cancel: f_cancel, info: f_info }
    }
}

impl Arb for CastIndexedAction {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_slot_index = g.uint(4) as u8;
        let f_bar_group = g.uint(4) as u8;
        let f_target_unit_id = g.uint(32) as u32;
        let f_position = Vector3::arb(g);
        Self { client_cast_id: f_client_cast_id, slot_index: f_slot_index, bar_group: f_bar_group, target_unit_id: f_target_unit_id, position: f_position }
    }
}

impl Arb for ActivateTarget {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { client_cast_id: f_client_cast_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for ActivateUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { client_cast_id: f_client_cast_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for CastTableSpell {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_proximity = g.uint(2) as u8;
        let f_clue_id = g.uint(14) as u16;
        Self { client_cast_id: f_client_cast_id, proximity: f_proximity, clue_id: f_clue_id }
    }
}

impl Arb for CastAbilitySlot {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_slot = g.uint(16) as u16;
        let f_target_unit_id = g.uint(32) as u32;
        let f_unknown_c = g.bool();
        Self { client_cast_id: f_client_cast_id, slot: f_slot, target_unit_id: f_target_unit_id, unknown_c: f_unknown_c }
    }
}

impl Arb for CastAbilitySlotAtPosition {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_slot = g.uint(16) as u16;
        let f_position = Vector3::arb(g);
        Self { client_cast_id: f_client_cast_id, slot: f_slot, position: f_position }
    }
}

impl Arb for CastSpell {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_spell_id = g.uint(18) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_position = Vector3::arb(g);
        Self { client_cast_id: f_client_cast_id, spell_id: f_spell_id, target_unit_id: f_target_unit_id, position: f_position }
    }
}

impl Arb for WorldEntryPrepare {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(15) as u16;
        let f_unknown_4 = core::array::from_fn(|_| g.f32());
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4 }
    }
}

impl Arb for AchievementList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_achievements = (0..n_count).map(|_| AchievementRecord::arb(g)).collect();
        Self { achievements: f_achievements }
    }
}

impl Arb for AchievementUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_flag = g.bool();
        let n_count = g.len(32);
        let f_achievements = (0..n_count).map(|_| AchievementRecord::arb(g)).collect();
        Self { flag: f_flag, achievements: f_achievements }
    }
}

impl Arb for ItemCreatedFloater {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        Self { item_id: f_item_id }
    }
}

impl Arb for RequestActionSetChanges {
    fn arb(g: &mut Gen) -> Self {
        let n_slot_count = g.len(4);
        let f_slot_ids = (0..n_slot_count).map(|_| g.uint(32) as u32).collect();
        let f_spec_index = g.uint(3) as u8;
        let n_tier_count = g.len(5);
        let f_tiers = (0..n_tier_count).map(|_| ActionSetTierRequest::arb(g)).collect();
        let n_amp_count = g.len(7);
        let f_amp_ids = (0..n_amp_count).map(|_| g.uint(16) as u16).collect();
        Self { slot_ids: f_slot_ids, spec_index: f_spec_index, tiers: f_tiers, amp_ids: f_amp_ids }
    }
}

impl Arb for ActionSetCacheClear {
    fn arb(g: &mut Gen) -> Self {
        let f_log_change = g.bool();
        Self { log_change: f_log_change }
    }
}

impl Arb for ActivateUnitNoSpell {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for BankQuickMoveRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_to_bank = g.bool();
        Self { item_guid: f_item_guid, to_bank: f_to_bank }
    }
}

impl Arb for FriendshipSetLock {
    fn arb(g: &mut Gen) -> Self {
        let f_locked = g.bool();
        Self { locked: f_locked }
    }
}

impl Arb for BuybackItemAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_item = VendorBuybackItem::arb(g);
        Self { item: f_item }
    }
}

impl Arb for VendorBuyback {
    fn arb(g: &mut Gen) -> Self {
        let f_buyback_id = g.uint(32) as u32;
        Self { buyback_id: f_buyback_id }
    }
}

impl Arb for BuybackItemList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_items = (0..n_count).map(|_| VendorBuybackItem::arb(g)).collect();
        Self { items: f_items }
    }
}

impl Arb for BuybackItemRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_buyback_id = g.uint(32) as u32;
        Self { buyback_id: f_buyback_id }
    }
}

impl Arb for VendorBuy {
    fn arb(g: &mut Gen) -> Self {
        let f_item_index = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        Self { item_index: f_item_index, count: f_count }
    }
}

impl Arb for LogoutRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_start = g.bool();
        Self { start: f_start }
    }
}

impl Arb for LogoutConfirm {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DuelCancelWarning {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for StunBreakoutInput {
    fn arb(g: &mut Gen) -> Self {
        let f_released_mask = g.uint(8) as u8;
        let f_held_mask = g.uint(8) as u8;
        Self { released_mask: f_released_mask, held_mask: f_held_mask }
    }
}

impl Arb for StunBreakoutDirection {
    fn arb(g: &mut Gen) -> Self {
        let f_required_mask = g.uint(8) as u8;
        Self { required_mask: f_required_mask }
    }
}

impl Arb for ChallengeActionRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_challenge_id = g.uint(14) as u16;
        let f_action = g.uint(5) as u8;
        let f_aux_param = g.uint(32) as u32;
        Self { challenge_id: f_challenge_id, action: f_action, aux_param: f_aux_param }
    }
}

impl Arb for ChallengeEventNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_challenge_id = g.uint(14) as u16;
        let f_event_type = g.uint(5) as u8;
        let f_value = g.uint(32) as u32;
        Self { challenge_id: f_challenge_id, event_type: f_event_type, value: f_value }
    }
}

impl Arb for ChallengeStateList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(4);
        let f_entries = (0..n_count).map(|_| ChallengeEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for SetResidencePrivacy {
    fn arb(g: &mut Gen) -> Self {
        let f_privacy_level = g.uint(32) as u32;
        Self { privacy_level: f_privacy_level }
    }
}

impl Arb for CloseInstanceSettings {
    fn arb(g: &mut Gen) -> Self {
        let f_portal_unit_id = g.uint(32) as u32;
        Self { portal_unit_id: f_portal_unit_id }
    }
}

impl Arb for ClientOptionFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(4) as u8;
        let f_unknown_4 = g.bool();
        let f_unknown_8 = g.uint(14) as u16;
        Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8 }
    }
}

impl Arb for PublicEventEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_result = g.uint(32) as u32;
        let f_elapsed_time_ms = g.uint(32) as u32;
        let f_self_stats = PublicEventStatSet::arb(g);
        let n_team_count = g.len(32).min(2);
        let f_teams = (0..n_team_count).map(|_| PublicEventTeamStats::arb(g)).collect();
        let n_participant_count = g.len(32).min(2);
        let f_participants = (0..n_participant_count).map(|_| PublicEventParticipantStats::arb(g)).collect();
        let n_objective_count = g.len(32).min(4);
        let f_objectives = (0..n_objective_count).map(|_| PublicEventObjectiveOutcome::arb(g)).collect();
        let f_reward_tier = g.uint(32) as u32;
        let f_reward_type = g.uint(32) as u32;
        let f_reward_thresholds = core::array::from_fn(|_| g.uint(32) as u32);
        Self { public_event_id: f_public_event_id, result: f_result, elapsed_time_ms: f_elapsed_time_ms, self_stats: f_self_stats, teams: f_teams, participants: f_participants, objectives: f_objectives, reward_tier: f_reward_tier, reward_type: f_reward_type, reward_thresholds: f_reward_thresholds }
    }
}

impl Arb for ConvertResource {
    fn arb(g: &mut Gen) -> Self {
        let f_conversion_id = g.uint(14) as u16;
        let f_count = g.uint(32) as u32;
        let f_item_guid = g.uint(64) as u64;
        Self { conversion_id: f_conversion_id, count: f_count, item_guid: f_item_guid }
    }
}

impl Arb for CostumeUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_costume = CostumeRecord::arb(g);
        Self { costume: f_costume }
    }
}

impl Arb for CostumeList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(17);
        let f_costumes = (0..n_count).map(|_| CostumeRecord::arb(g)).collect();
        Self { costumes: f_costumes }
    }
}

impl Arb for CharacterCreateResult {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_result = g.uint(6) as u8;
        Self { character_id: f_character_id, unknown_8: f_unknown_8, result: f_result }
    }
}

impl Arb for LootCurrencyNotice {
    fn arb(g: &mut Gen) -> Self {
        let f_currency_type = g.uint(4) as u8;
        let f_amount = g.uint(64) as u64;
        let f_signature_bonus = g.uint(64) as u64;
        Self { currency_type: f_currency_type, amount: f_amount, signature_bonus: f_signature_bonus }
    }
}

impl Arb for Dash {
    fn arb(g: &mut Gen) -> Self {
        let f_direction = g.uint(3) as u8;
        Self { direction: f_direction }
    }
}

impl Arb for ZoneCompletionSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_datacube_entry_count = g.len(32);
        let f_datacube_entries = (0..n_datacube_entry_count).map(|_| ZoneCompletionEntry::arb(g)).collect();
        let n_volume_entry_count = g.len(32);
        let f_volume_entries = (0..n_volume_entry_count).map(|_| ZoneCompletionEntry::arb(g)).collect();
        Self { datacube_entries: f_datacube_entries, volume_entries: f_volume_entries }
    }
}

impl Arb for ZoneCompletionUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_datacube_id = g.uint(14) as u16;
        let f_progress_bitmask = g.uint(32) as u32;
        Self { datacube_id: f_datacube_id, progress_bitmask: f_progress_bitmask }
    }
}

impl Arb for ZoneCompletionJournalUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_volume_id = g.uint(14) as u16;
        let f_progress_bitmask = g.uint(32) as u32;
        Self { volume_id: f_volume_id, progress_bitmask: f_progress_bitmask }
    }
}

impl Arb for HeldKeyReport {
    fn arb(g: &mut Gen) -> Self {
        let f_held = g.bool();
        Self { held: f_held }
    }
}

impl Arb for TargetPlayerResurrectCast {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CharacterDeleteResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(6) as u8;
        let f_value = g.uint(32) as u32;
        Self { result: f_result, value: f_value }
    }
}

impl Arb for CharacterDisabled {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        let f_disabled = g.bool();
        Self { character_id: f_character_id, disabled: f_disabled }
    }
}

impl Arb for DuelAccept {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DuelDecline {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DuelForfeit {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DuelErrorNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_error_code = g.uint(5) as u8;
        Self { error_code: f_error_code }
    }
}

impl Arb for DuelInitiate {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ScanBotDismiss {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for WorldSettings {
    fn arb(g: &mut Gen) -> Self {
        let f_difficulty = g.uint(2) as u8;
        let f_prime_level = g.uint(32) as u32;
        let f_flags = g.uint(8) as u8;
        let f_movement_send_interval_ms = g.uint(32) as u32;
        Self { difficulty: f_difficulty, prime_level: f_prime_level, flags: f_flags, movement_send_interval_ms: f_movement_send_interval_ms }
    }
}

impl Arb for WorldLoaded {
    fn arb(g: &mut Gen) -> Self {
        let f_zone_id = g.uint(15) as u16;
        Self { zone_id: f_zone_id }
    }
}

impl Arb for PathNodeActivate {
    fn arb(g: &mut Gen) -> Self {
        let f_mission_id = g.uint(15) as u16;
        let f_node_index = g.uint(32) as u32;
        Self { mission_id: f_mission_id, node_index: f_node_index }
    }
}

impl Arb for PowerMapCollected {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for PowerMapStarted {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        Self { power_map_id: f_power_map_id, unit_id: f_unit_id }
    }
}

impl Arb for PowerMapEntered {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for PowerMapExited {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for PowerMapFailed {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for PowerMapStartRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for PowerMapWaiting {
    fn arb(g: &mut Gen) -> Self {
        let f_power_map_id = g.uint(14) as u16;
        Self { power_map_id: f_power_map_id }
    }
}

impl Arb for FallReport {
    fn arb(g: &mut Gen) -> Self {
        let f_value = g.f32();
        Self { value: f_value }
    }
}

impl Arb for BelowWorldReport {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.bool();
        let f_position = Vector3::arb(g);
        Self { unknown_0: f_unknown_0, position: f_position }
    }
}

impl Arb for CharacterFlagsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_character_flags = g.uint(32) as u32;
        Self { character_flags: f_character_flags }
    }
}

impl Arb for TaxiTravel {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_taxi_route_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { taxi_route_ids: f_taxi_route_ids }
    }
}

impl Arb for GenericError {
    fn arb(g: &mut Gen) -> Self {
        let f_error = g.uint(8) as u8;
        Self { error: f_error }
    }
}

impl Arb for HazardNotify {
    fn arb(g: &mut Gen) -> Self {
        let f_hazard_id = g.uint(14) as u16;
        let f_action = g.uint(3) as u8;
        Self { hazard_id: f_hazard_id, action: f_action }
    }
}

impl Arb for HazardStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(4);
        let f_entries = (0..n_count).map(|_| HazardStateEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for HazardRegionMarkersUpdate {
    fn arb(g: &mut Gen) -> Self {
        let n_primary_count = g.len(32).min(4);
        let f_primary_points = (0..n_primary_count).map(|_| HazardMarkerPoint::arb(g)).collect();
        let n_secondary_count = g.len(32).min(4);
        let f_secondary_points = (0..n_secondary_count).map(|_| HazardMarkerPoint::arb(g)).collect();
        Self { primary_points: f_primary_points, secondary_points: f_secondary_points }
    }
}

impl Arb for HousingIdentifiers {
    fn arb(g: &mut Gen) -> Self {
        let f_owned_residence_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(64) as u64;
        let f_flags = g.uint(32) as u32;
        Self { owned_residence_id: f_owned_residence_id, unknown_8: f_unknown_8, flags: f_flags }
    }
}

impl Arb for GenericErrorForUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.uint(18) as u32;
        let f_unknown_8 = g.uint(32) as u32;
        let f_error = g.uint(8) as u8;
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4, unknown_8: f_unknown_8, error: f_error }
    }
}

impl Arb for ItemAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_item = ItemRecord::arb(g);
        let f_reason = g.uint(6) as u8;
        Self { item: f_item, reason: f_reason }
    }
}

impl Arb for PublicEventJoin {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_joined_team_id = g.uint(14) as u16;
        let f_elapsed_time_ms = g.uint(32) as u32;
        let f_timer_paused = g.bool();
        let n_objective_count = g.len(32).min(3);
        let f_objectives = (0..n_objective_count).map(|_| PublicEventObjectiveEntry::arb(g)).collect();
        let n_location_count = g.len(32).min(4);
        let f_location_ids = (0..n_location_count).map(|_| g.uint(32) as u32).collect();
        let f_reward_type = g.uint(32) as u32;
        let f_reward_thresholds = core::array::from_fn(|_| g.uint(32) as u32);
        let f_world_zone_id = g.uint(14) as u16;
        Self { public_event_id: f_public_event_id, joined_team_id: f_joined_team_id, elapsed_time_ms: f_elapsed_time_ms, timer_paused: f_timer_paused, objectives: f_objectives, location_ids: f_location_ids, reward_type: f_reward_type, reward_thresholds: f_reward_thresholds, world_zone_id: f_world_zone_id }
    }
}

impl Arb for PublicEventLeave {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_reason = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, reason: f_reason }
    }
}

impl Arb for DuelLeftArea {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CreateOptionList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| CreateOption64::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for CharacterList {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let n_character_count = g.len(32);
        let f_characters = (0..n_character_count).map(|_| CharacterEntry::arb(g)).collect();
        let n_count_b = g.len(32);
        let f_list_b = (0..n_count_b).map(|_| g.uint(32) as u32).collect();
        let n_count_c = g.len(32);
        let f_list_c = (0..n_count_c).map(|_| g.uint(32) as u32).collect();
        let f_realm_id = g.uint(14) as u16;
        let f_unknown_40 = g.uint(14) as u16;
        let f_last_character_id = g.uint(64) as u64;
        let f_unknown_50 = g.uint(32) as u32;
        let f_unknown_54 = g.uint(32) as u32;
        let f_unknown_58 = g.uint(32) as u32;
        let f_unknown_5c = g.uint(32) as u32;
        let f_unknown_60 = g.uint(14) as u16;
        let f_unknown_64 = g.bool();
        Self { unknown_0: f_unknown_0, characters: f_characters, list_b: f_list_b, list_c: f_list_c, realm_id: f_realm_id, unknown_40: f_unknown_40, last_character_id: f_last_character_id, unknown_50: f_unknown_50, unknown_54: f_unknown_54, unknown_58: f_unknown_58, unknown_5c: f_unknown_5c, unknown_60: f_unknown_60, unknown_64: f_unknown_64 }
    }
}

impl Arb for LootBindCheck {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_loot_id = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0, loot_id: f_loot_id }
    }
}

impl Arb for MailDelete {
    fn arb(g: &mut Gen) -> Self {
        let n_mail_count = g.len(32);
        let f_mail_ids = (0..n_mail_count).map(|_| g.uint(64) as u64).collect();
        Self { mail_ids: f_mail_ids }
    }
}

impl Arb for MailMarkRead {
    fn arb(g: &mut Gen) -> Self {
        let n_mail_count = g.len(32);
        let f_mail_ids = (0..n_mail_count).map(|_| g.uint(64) as u64).collect();
        Self { mail_ids: f_mail_ids }
    }
}

impl Arb for MailPayCod {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        let f_mailbox_unit_id = g.uint(32) as u32;
        Self { mail_id: f_mail_id, mailbox_unit_id: f_mailbox_unit_id }
    }
}

impl Arb for MailReturn {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        Self { mail_id: f_mail_id }
    }
}

impl Arb for MailTakeAll {
    fn arb(g: &mut Gen) -> Self {
        let n_mail_count = g.len(32);
        let f_mail_ids = (0..n_mail_count).map(|_| g.uint(64) as u64).collect();
        let f_mailbox_unit_id = g.uint(32) as u32;
        Self { mail_ids: f_mail_ids, mailbox_unit_id: f_mailbox_unit_id }
    }
}

impl Arb for MailTakeAttachment {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        let f_attachment_index = g.uint(32) as u32;
        let f_mailbox_unit_id = g.uint(32) as u32;
        Self { mail_id: f_mail_id, attachment_index: f_attachment_index, mailbox_unit_id: f_mailbox_unit_id }
    }
}

impl Arb for MailTakeMoney {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        let f_mailbox_unit_id = g.uint(32) as u32;
        Self { mail_id: f_mail_id, mailbox_unit_id: f_mailbox_unit_id }
    }
}

impl Arb for MountUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_spell_id = g.uint(18) as u32;
        Self { spell_id: f_spell_id }
    }
}

impl Arb for ItemToSupplySatchel {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_count = g.uint(32) as u32;
        Self { item_guid: f_item_guid, count: f_count }
    }
}

impl Arb for PetCustomizationSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_unlocked_flair_bitmap = g.byte_array::<64>();
        let n_customization_count = g.len(32).min(4);
        let f_customizations = (0..n_customization_count).map(|_| PetCustomizationRecord::arb(g)).collect();
        Self { unlocked_flair_bitmap: f_unlocked_flair_bitmap, customizations: f_customizations }
    }
}

impl Arb for PetCustomizationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_customization = PetCustomizationRecord::arb(g);
        Self { customization: f_customization }
    }
}

impl Arb for PublicEventObjectiveSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_objective = PublicEventObjectiveEntry::arb(g);
        Self { objective: f_objective }
    }
}

impl Arb for PublicEventObjectiveStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_objective_id = g.uint(15) as u16;
        let f_state = PublicEventObjectiveState::arb(g);
        Self { objective_id: f_objective_id, state: f_state }
    }
}

impl Arb for PublicEventAuxValueUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_joined_team_participant_count = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, joined_team_participant_count: f_joined_team_participant_count }
    }
}

impl Arb for PublicEventTimerUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_timer_paused = g.bool();
        let f_elapsed_time_ms = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, timer_paused: f_timer_paused, elapsed_time_ms: f_elapsed_time_ms }
    }
}

impl Arb for PublicEventSelfStatsUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_stats = PublicEventStatSet::arb(g);
        Self { public_event_id: f_public_event_id, stats: f_stats }
    }
}

impl Arb for PublicEventSingleStatUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_stat_enum = g.uint(32) as u32;
        let f_value = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, stat_enum: f_stat_enum, value: f_value }
    }
}

impl Arb for RealmTransfer {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        let f_realm_id = g.uint(14) as u16;
        let f_flag = g.bool();
        Self { character_id: f_character_id, realm_id: f_realm_id, flag: f_flag }
    }
}

impl Arb for ItemRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_reason = g.uint(6) as u8;
        Self { item_guid: f_item_guid, reason: f_reason }
    }
}

impl Arb for ItemDeleteRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_location = g.uint(9) as u16;
        let f_slot = g.uint(32) as u32;
        Self { location: f_location, slot: f_slot }
    }
}

impl Arb for AbilityItemRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_location = g.uint(9) as u16;
        let f_slot = g.uint(32) as u32;
        Self { location: f_location, slot: f_slot }
    }
}

impl Arb for CharacterRenameResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(6) as u8;
        let f_character_id = g.uint(64) as u64;
        let f_new_name = g.wstring();
        Self { result: f_result, character_id: f_character_id, new_name: f_new_name }
    }
}

impl Arb for VendorRepair {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_guild_id = g.uint(64) as u64;
        let f_available_funds = g.uint(64) as u64;
        Self { item_guid: f_item_guid, guild_id: f_guild_id, available_funds: f_available_funds }
    }
}

impl Arb for CorpseLootInteractRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_flag = g.bool();
        Self { unit_id: f_unit_id, flag: f_flag }
    }
}

impl Arb for LootRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_unit_id = g.uint(32) as u32;
        let f_loot_unit_id = g.uint(32) as u32;
        let f_confirmed = g.bool();
        Self { owner_unit_id: f_owner_unit_id, loot_unit_id: f_loot_unit_id, confirmed: f_confirmed }
    }
}

impl Arb for RespecAmps {
    fn arb(g: &mut Gen) -> Self {
        let f_spec_index = g.uint(3) as u8;
        let f_respec_type = g.uint(3) as u8;
        let f_id = g.uint(32) as u32;
        Self { spec_index: f_spec_index, respec_type: f_respec_type, id: f_id }
    }
}

impl Arb for AmpRespecResult {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(7);
        let f_spec_indexes = (0..n_count).map(|_| g.uint(8) as u8).collect();
        let f_results = (0..n_count).map(|_| g.uint(8) as u8).collect();
        Self { spec_indexes: f_spec_indexes, results: f_results }
    }
}

impl Arb for InstanceResetError {
    fn arb(g: &mut Gen) -> Self {
        let f_error_or_portal_id = g.uint(32) as u32;
        Self { error_or_portal_id: f_error_or_portal_id }
    }
}

impl Arb for InstanceResetSingleResult {
    fn arb(g: &mut Gen) -> Self {
        let f_instance_or_world_id = g.uint(15) as u16;
        let f_succeeded = g.bool();
        Self { instance_or_world_id: f_instance_or_world_id, succeeded: f_succeeded }
    }
}

impl Arb for ResurrectRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_rez_type = g.uint(7) as u8;
        let f_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, rez_type: f_rez_type, value: f_value }
    }
}

impl Arb for CasterResurrectedPlayer {
    fn arb(g: &mut Gen) -> Self {
        let f_caster_unit_id = g.uint(32) as u32;
        let f_world_or_spell_id = g.uint(18) as u32;
        let f_unknown_08 = g.uint(32) as u32;
        let f_unknown_0c = g.f32();
        let f_unknown_10 = g.f32();
        let f_unknown_14 = g.f32();
        let f_unknown_18 = g.f32();
        let f_unknown_1c = g.f32();
        let f_unknown_20 = g.bool();
        Self { caster_unit_id: f_caster_unit_id, world_or_spell_id: f_world_or_spell_id, unknown_08: f_unknown_08, unknown_0c: f_unknown_0c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20 }
    }
}

impl Arb for KnockdownBreak {
    fn arb(g: &mut Gen) -> Self {
        let f_direction = g.uint(3) as u8;
        Self { direction: f_direction }
    }
}

impl Arb for LootRollChoice {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_unit_id = g.uint(32) as u32;
        let f_loot_id = g.uint(32) as u32;
        let f_choice = g.uint(2) as u8;
        Self { owner_unit_id: f_owner_unit_id, loot_id: f_loot_id, choice: f_choice }
    }
}

impl Arb for ItemSalvageRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_location = ItemLocation::arb(g);
        let f_item_guid = g.uint(64) as u64;
        Self { location: f_location, item_guid: f_item_guid }
    }
}

impl Arb for ScanBotAction {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CharacterSelectFail {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(3) as u8;
        Self { result: f_result }
    }
}

impl Arb for SelectInstanceSettings {
    fn arb(g: &mut Gen) -> Self {
        let f_portal_unit_id = g.uint(32) as u32;
        let f_difficulty = g.uint(2) as u8;
        let f_prime_level = g.uint(8) as u8;
        let f_rally = g.uint(11) as u16;
        Self { portal_unit_id: f_portal_unit_id, difficulty: f_difficulty, prime_level: f_prime_level, rally: f_rally }
    }
}

impl Arb for InstanceSettingsDialog {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_difficulty_flags = g.uint(2) as u8;
        let f_instance_flags = g.uint(11) as u16;
        let f_unknown_c = g.uint(2) as u8;
        let f_unknown_10 = g.uint(8) as u8;
        let f_unknown_11 = g.uint(8) as u8;
        let f_unknown_12 = g.uint(8) as u8;
        let f_existing_scaling = g.bool();
        let f_unknown_18 = g.uint(8) as u8;
        let f_is_raid = g.bool();
        let f_prime_allowed = g.bool();
        Self { unit_id: f_unit_id, difficulty_flags: f_difficulty_flags, instance_flags: f_instance_flags, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_11: f_unknown_11, unknown_12: f_unknown_12, existing_scaling: f_existing_scaling, unknown_18: f_unknown_18, is_raid: f_is_raid, prime_allowed: f_prime_allowed }
    }
}

impl Arb for VendorSell {
    fn arb(g: &mut Gen) -> Self {
        let f_item_location = ItemLocation::arb(g);
        let f_count = g.uint(32) as u32;
        Self { item_location: f_item_location, count: f_count }
    }
}

impl Arb for VendorSellJunk {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MailSend {
    fn arb(g: &mut Gen) -> Self {
        let f_recipient_name = g.wstring();
        let f_recipient_realm = g.wstring();
        let f_subject = g.wstring();
        let f_body = g.wstring();
        let f_gift_amount = g.uint(64) as u64;
        let f_cod_amount = g.uint(64) as u64;
        let f_delivery_speed = g.uint(2) as u8;
        let f_mailbox_unit_id = g.uint(32) as u32;
        let f_attachment_item_ids = core::array::from_fn(|_| g.uint(64) as u64);
        Self { recipient_name: f_recipient_name, recipient_realm: f_recipient_realm, subject: f_subject, body: f_body, gift_amount: f_gift_amount, cod_amount: f_cod_amount, delivery_speed: f_delivery_speed, mailbox_unit_id: f_mailbox_unit_id, attachment_item_ids: f_attachment_item_ids }
    }
}

impl Arb for AbilityPoints {
    fn arb(g: &mut Gen) -> Self {
        let f_available_points = g.uint(32) as u32;
        let f_total_points = g.uint(32) as u32;
        Self { available_points: f_available_points, total_points: f_total_points }
    }
}

impl Arb for ActionBarShortcutSet {
    fn arb(g: &mut Gen) -> Self {
        let f_slot = g.uint(6) as u8;
        let f_shortcut_type = g.uint(4) as u8;
        let f_object_id = g.uint(32) as u32;
        let f_action_set_index = g.uint(3) as u8;
        Self { slot: f_slot, shortcut_type: f_shortcut_type, object_id: f_object_id, action_set_index: f_action_set_index }
    }
}

impl Arb for ActionBarShortcutDynamic {
    fn arb(g: &mut Gen) -> Self {
        let f_bar_index = g.uint(4) as u8;
        let f_unit_id = g.uint(32) as u32;
        let n_count = g.len(4);
        let f_object_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_shortcut_types = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { bar_index: f_bar_index, unit_id: f_unit_id, object_ids: f_object_ids, shortcut_types: f_shortcut_types }
    }
}

impl Arb for ActionBarShortcutBar {
    fn arb(g: &mut Gen) -> Self {
        let f_bar_index = g.uint(4) as u8;
        let f_shortcut_set_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        Self { bar_index: f_bar_index, shortcut_set_id: f_shortcut_set_id, unit_id: f_unit_id }
    }
}

impl Arb for BindPointSet {
    fn arb(g: &mut Gen) -> Self {
        let f_bind_point_id = g.uint(16) as u16;
        Self { bind_point_id: f_bind_point_id }
    }
}

impl Arb for SetIgnoreDuelRequests {
    fn arb(g: &mut Gen) -> Self {
        let f_ignore_duels = g.bool();
        Self { ignore_duels: f_ignore_duels }
    }
}

impl Arb for SetSpec {
    fn arb(g: &mut Gen) -> Self {
        let f_spec_index = g.uint(3) as u8;
        Self { spec_index: f_spec_index }
    }
}

impl Arb for SpecChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_spec_index = g.uint(3) as u8;
        let f_result = g.uint(32) as u32;
        Self { spec_index: f_spec_index, result: f_result }
    }
}

impl Arb for ContextSpellShortcut {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        let f_owner_type = g.uint(3) as u8;
        let f_owner_id = g.uint(32) as u32;
        let f_add = g.bool();
        Self { spell4_id: f_spell4_id, owner_type: f_owner_type, owner_id: f_owner_id, add: f_add }
    }
}

impl Arb for SetWeaponSheathed {
    fn arb(g: &mut Gen) -> Self {
        let f_sheathed = g.bool();
        Self { sheathed: f_sheathed }
    }
}

impl Arb for TutorialPopup {
    fn arb(g: &mut Gen) -> Self {
        let f_tutorial_page_id = g.uint(32) as u32;
        Self { tutorial_page_id: f_tutorial_page_id }
    }
}

impl Arb for AbilityUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_base_id = g.uint(18) as u32;
        let f_tier = g.uint(4) as u8;
        let f_spec_index = g.uint(3) as u8;
        let f_known = g.bool();
        Self { spell4_base_id: f_spell4_base_id, tier: f_tier, spec_index: f_spec_index, known: f_known }
    }
}

impl Arb for ItemSplitRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_destination = ItemLocation::arb(g);
        let f_count = g.uint(32) as u32;
        Self { item_guid: f_item_guid, destination: f_destination, count: f_count }
    }
}

impl Arb for ItemStackCount {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_stack_count = g.uint(32) as u32;
        let f_reason = g.uint(6) as u8;
        Self { item_guid: f_item_guid, stack_count: f_stack_count, reason: f_reason }
    }
}

impl Arb for ScanBotSummon {
    fn arb(g: &mut Gen) -> Self {
        let f_profile_id = g.uint(32) as u32;
        let f_flag = g.bool();
        Self { profile_id: f_profile_id, flag: f_flag }
    }
}

impl Arb for ItemMoveRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_source = ItemLocation::arb(g);
        let f_destination = ItemLocation::arb(g);
        Self { source: f_source, destination: f_destination }
    }
}

impl Arb for ItemFromSupplySatchel {
    fn arb(g: &mut Gen) -> Self {
        let f_material_id = g.uint(14) as u16;
        let f_count = g.uint(32) as u32;
        let f_destination = ItemLocation::arb(g);
        Self { material_id: f_material_id, count: f_count, destination: f_destination }
    }
}

impl Arb for TargetUnitChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_target_unit_id = g.uint(32) as u32;
        Self { target_unit_id: f_target_unit_id }
    }
}

impl Arb for TaxiNodeUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_taxi_node_id = g.uint(14) as u16;
        Self { taxi_node_id: f_taxi_node_id }
    }
}

impl Arb for TaxiNodesCleared {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for TaxiNodeList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_taxi_node_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { taxi_node_ids: f_taxi_node_ids }
    }
}

impl Arb for UnitTitleUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_title_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, title_id: f_title_id }
    }
}

impl Arb for CharacterTitleChange {
    fn arb(g: &mut Gen) -> Self {
        let f_title_id = g.uint(14) as u16;
        let f_alt_alert_text = g.bool();
        let f_revoked = g.bool();
        Self { title_id: f_title_id, alt_alert_text: f_alt_alert_text, revoked: f_revoked }
    }
}

impl Arb for CharacterTitleList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_titles = (0..n_count).map(|_| CharacterTitleEntry::arb(g)).collect();
        Self { titles: f_titles }
    }
}

impl Arb for P2PTradeAcceptInvite {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for P2PTradeAddItem {
    fn arb(g: &mut Gen) -> Self {
        let f_item_unique_id = g.uint(64) as u64;
        Self { item_unique_id: f_item_unique_id }
    }
}

impl Arb for P2PTradeItemAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_trade_slot_id = g.uint(32) as u32;
        let f_owner_unit_id = g.uint(32) as u32;
        let f_item_id = g.uint(18) as u32;
        let f_item_unique_id = g.uint(64) as u64;
        let f_quantity = g.uint(32) as u32;
        let f_packed_dye_or_charges = g.uint(64) as u64;
        let f_packed_rune_slots = g.uint(32) as u32;
        let f_packed_random_props = g.uint(64) as u64;
        let f_special_or_imbue_id = g.uint(18) as u32;
        let f_rune_item_ids = core::array::from_fn(|_| g.uint(32) as u32);
        Self { trade_slot_id: f_trade_slot_id, owner_unit_id: f_owner_unit_id, item_id: f_item_id, item_unique_id: f_item_unique_id, quantity: f_quantity, packed_dye_or_charges: f_packed_dye_or_charges, packed_rune_slots: f_packed_rune_slots, packed_random_props: f_packed_random_props, special_or_imbue_id: f_special_or_imbue_id, rune_item_ids: f_rune_item_ids }
    }
}

impl Arb for P2PTradeCancel {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for P2PTradeCommitToggle {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for P2PTradeDeclineInvite {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for P2PTradeInitiate {
    fn arb(g: &mut Gen) -> Self {
        let f_target_unit_id = g.uint(32) as u32;
        Self { target_unit_id: f_target_unit_id }
    }
}

impl Arb for P2PTradeInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_initiator_unit_id = g.uint(32) as u32;
        Self { initiator_unit_id: f_initiator_unit_id }
    }
}

impl Arb for P2PTradeRemoveItem {
    fn arb(g: &mut Gen) -> Self {
        let f_item_unique_id = g.uint(64) as u64;
        Self { item_unique_id: f_item_unique_id }
    }
}

impl Arb for P2PTradeItemRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_item_unique_id = g.uint(64) as u64;
        Self { item_unique_id: f_item_unique_id }
    }
}

impl Arb for P2PTradeResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result_code = g.uint(5) as u8;
        let f_cancel_trade = g.bool();
        Self { result_code: f_result_code, cancel_trade: f_cancel_trade }
    }
}

impl Arb for P2PTradeSetMoney {
    fn arb(g: &mut Gen) -> Self {
        let f_amount_copper = g.uint(64) as u64;
        Self { amount_copper: f_amount_copper }
    }
}

impl Arb for P2PTradeMoneyChange {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_amount = g.uint(64) as u64;
        Self { unit_id: f_unit_id, amount: f_amount }
    }
}

impl Arb for SupplySatchelCount {
    fn arb(g: &mut Gen) -> Self {
        let f_material_id = g.uint(14) as u16;
        let f_count = g.uint(16) as u16;
        Self { material_id: f_material_id, count: f_count }
    }
}

impl Arb for AssignLocalPlayer {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4 }
    }
}

impl Arb for ActionSet {
    fn arb(g: &mut Gen) -> Self {
        let f_action_set_index = g.uint(3) as u8;
        let f_set_flags = g.uint(2) as u8;
        let f_result = g.uint(6) as u8;
        let n_entry_count = g.len(6);
        let f_entries = (0..n_entry_count).map(|_| ActionSetEntry::arb(g)).collect();
        Self { action_set_index: f_action_set_index, set_flags: f_set_flags, result: f_result, entries: f_entries }
    }
}

impl Arb for StanceChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_stance_index = g.uint(2) as u8;
        Self { stance_index: f_stance_index }
    }
}

impl Arb for AbilityBook {
    fn arb(g: &mut Gen) -> Self {
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| AbilityBookEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for AmpPowerUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_power_bonus = g.int(16) as i16;
        Self { power_bonus: f_power_bonus }
    }
}

impl Arb for CommitAmpSpec {
    fn arb(g: &mut Gen) -> Self {
        let n_amp_count = g.len(7);
        let f_amp_ids = (0..n_amp_count).map(|_| g.uint(16) as u16).collect();
        Self { amp_ids: f_amp_ids }
    }
}

impl Arb for AmpList {
    fn arb(g: &mut Gen) -> Self {
        let f_spec_index = g.uint(3) as u8;
        let n_amp_count = g.len(7);
        let f_amp_ids = (0..n_amp_count).map(|_| g.uint(16) as u16).collect();
        Self { spec_index: f_spec_index, amp_ids: f_amp_ids }
    }
}

impl Arb for ReputationChange {
    fn arb(g: &mut Gen) -> Self {
        let f_faction_id = g.uint(14) as u16;
        let f_delta = g.f32();
        Self { faction_id: f_faction_id, delta: f_delta }
    }
}

impl Arb for ItemDurability {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_durability = g.f32();
        Self { item_guid: f_item_guid, durability: f_durability }
    }
}

impl Arb for PathXp {
    fn arb(g: &mut Gen) -> Self {
        let f_xp = g.uint(32) as u32;
        Self { xp: f_xp }
    }
}

impl Arb for ResurrectOptions {
    fn arb(g: &mut Gen) -> Self {
        let f_option_flags = g.uint(8) as u8;
        let f_unknown_4 = g.bool();
        Self { option_flags: f_option_flags, unknown_4: f_unknown_4 }
    }
}

impl Arb for ExperienceGained {
    fn arb(g: &mut Gen) -> Self {
        let f_total_xp = g.uint(32) as u32;
        let f_rested_xp = g.uint(32) as u32;
        let f_bonus_xp = g.uint(32) as u32;
        let f_reason = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        Self { total_xp: f_total_xp, rested_xp: f_rested_xp, bonus_xp: f_bonus_xp, reason: f_reason, unit_id: f_unit_id }
    }
}

impl Arb for LootVacuumRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DismountRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for VehicleBoardRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_vehicle_unit_id = g.uint(32) as u32;
        let f_seat_type = g.uint(2) as u8;
        let f_seat_index = g.uint(3) as u8;
        Self { vehicle_unit_id: f_vehicle_unit_id, seat_type: f_seat_type, seat_index: f_seat_index }
    }
}

impl Arb for PlayerControlState {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        let f_delay_8_ms = g.uint(32) as u32;
        let f_control_flag = g.uint(1) as u8;
        let f_unknown_10 = g.uint(8) as u8;
        let f_unknown_14 = g.uint(1) as u8;
        let f_delay_18_ms = g.uint(32) as u32;
        let f_delay_1c_ms = g.uint(32) as u32;
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4, delay_8_ms: f_delay_8_ms, control_flag: f_control_flag, unknown_10: f_unknown_10, unknown_14: f_unknown_14, delay_18_ms: f_delay_18_ms, delay_1c_ms: f_delay_1c_ms }
    }
}

impl Arb for MapZoneExploreBitmap {
    fn arb(g: &mut Gen) -> Self {
        let f_map_zone_id = g.uint(32) as u32;
        let n_byte_count = g.len(32);
        let f_explored_hex_bitmap = g.bytes(n_byte_count);
        Self { map_zone_id: f_map_zone_id, explored_hex_bitmap: f_explored_hex_bitmap }
    }
}

impl Arb for ChatChannelAction {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_actor_name = g.wstring();
        let f_target_name = g.wstring();
        let f_action = g.uint(4) as u8;
        Self { channel: f_channel, actor_name: f_actor_name, target_name: f_target_name, action: f_action }
    }
}

impl Arb for ChatChannelMemberFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_member_flags = g.uint(32) as u32;
        Self { channel: f_channel, member_flags: f_member_flags }
    }
}

impl Arb for ChatChannelJoinResult {
    fn arb(g: &mut Gen) -> Self {
        let f_channel_type = g.uint(14) as u16;
        let f_name = g.wstring();
        let f_result = g.uint(5) as u8;
        Self { channel_type: f_channel_type, name: f_name, result: f_result }
    }
}

impl Arb for ChatChannelJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_name = g.wstring();
        let f_unknown_18 = g.uint(32) as u32;
        let f_member_flags = g.uint(32) as u32;
        let f_unknown_20 = g.uint(32) as u32;
        Self { channel: f_channel, name: f_name, unknown_18: f_unknown_18, member_flags: f_member_flags, unknown_20: f_unknown_20 }
    }
}

impl Arb for ChatChannelLeft {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_reason = g.uint(2) as u8;
        Self { channel: f_channel, reason: f_reason }
    }
}

impl Arb for ChatChannelMemberList {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let n_member_count = g.len(32);
        let f_member_names = (0..n_member_count).map(|_| g.wstring()).collect();
        let f_member_flags = (0..n_member_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_28 = g.bool();
        Self { channel: f_channel, member_names: f_member_names, member_flags: f_member_flags, unknown_28: f_unknown_28 }
    }
}

impl Arb for ChatMessageAccepted {
    fn arb(g: &mut Gen) -> Self {
        let f_message_id = g.uint(16) as u16;
        let f_is_gm = g.bool();
        let n_item_count = g.len(5);
        let f_items = (0..n_item_count).map(|_| ChatFormatItem::arb(g)).collect();
        let f_sender_name = g.wstring();
        let f_sender_realm = g.wstring();
        let f_unit_id = g.uint(32) as u32;
        let f_premium_tier = g.uint(8) as u8;
        Self { message_id: f_message_id, is_gm: f_is_gm, items: f_items, sender_name: f_sender_name, sender_realm: f_sender_realm, unit_id: f_unit_id, premium_tier: f_premium_tier }
    }
}

impl Arb for ChatSend {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_text = ChatTextOut::arb(g);
        Self { channel: f_channel, text: f_text }
    }
}

impl Arb for ChatSystemTextId {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_sender_text_id = g.uint(21) as u32;
        let f_text_id = g.uint(21) as u32;
        Self { channel: f_channel, sender_text_id: f_sender_text_id, text_id: f_text_id }
    }
}

impl Arb for ChatMessage {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_is_gm = g.bool();
        let f_is_self = g.bool();
        let f_is_auto_response = g.bool();
        let f_sender = ChatCharacterIdentity::arb(g);
        let f_sender_name = g.wstring();
        let f_sender_realm = g.wstring();
        let f_presence_state = g.uint(3) as u8;
        let f_text = ChatText::arb(g);
        let f_unit_id = g.uint(32) as u32;
        let f_premium_tier = g.uint(8) as u8;
        Self { channel: f_channel, is_gm: f_is_gm, is_self: f_is_self, is_auto_response: f_is_auto_response, sender: f_sender, sender_name: f_sender_name, sender_realm: f_sender_realm, presence_state: f_presence_state, text: f_text, unit_id: f_unit_id, premium_tier: f_premium_tier }
    }
}

impl Arb for ChatSystemText {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_sender_text_id = g.uint(21) as u32;
        let f_text = g.wstring();
        Self { channel: f_channel, sender_text_id: f_sender_text_id, text: f_text }
    }
}

impl Arb for ChatResult {
    fn arb(g: &mut Gen) -> Self {
        let f_channel = ChatChannelId::arb(g);
        let f_result = g.uint(5) as u8;
        let f_message_id = g.uint(16) as u16;
        Self { channel: f_channel, result: f_result, message_id: f_message_id }
    }
}

impl Arb for ChatWhisperSend {
    fn arb(g: &mut Gen) -> Self {
        let f_target_name = g.wstring();
        let f_target_realm = g.wstring();
        let f_text = ChatTextOut::arb(g);
        let f_is_account_whisper = g.bool();
        Self { target_name: f_target_name, target_realm: f_target_realm, text: f_text, is_account_whisper: f_is_account_whisper }
    }
}

impl Arb for ChatWhisperFailed {
    fn arb(g: &mut Gen) -> Self {
        let f_target_name = g.wstring();
        let f_is_account_whisper = g.bool();
        let f_message_id = g.uint(16) as u16;
        Self { target_name: f_target_name, is_account_whisper: f_is_account_whisper, message_id: f_message_id }
    }
}

impl Arb for ChatZoneChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_zone_id = g.uint(15) as u16;
        Self { zone_id: f_zone_id }
    }
}

impl Arb for CinematicStart {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CinematicActorAttach {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_actor_unit_id = g.uint(32) as u32;
        let f_parent_unit_id = g.uint(32) as u32;
        let f_attachment_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id, parent_unit_id: f_parent_unit_id, attachment_id: f_attachment_id }
    }
}

impl Arb for CinematicAudioListener {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        Self { delay_ms: f_delay_ms, x: f_x, y: f_y, z: f_z }
    }
}

impl Arb for CinematicCameraAttach {
    fn arb(g: &mut Gen) -> Self {
        let f_attach_mode = g.uint(32) as u32;
        let f_attachment_id = g.uint(32) as u32;
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_use_orientation = g.bool();
        Self { attach_mode: f_attach_mode, attachment_id: f_attachment_id, delay_ms: f_delay_ms, unit_id: f_unit_id, use_orientation: f_use_orientation }
    }
}

impl Arb for CinematicCameraVector {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_velocity_x = g.f32();
        let f_velocity_y = g.f32();
        let f_velocity_z = g.f32();
        let f_subject_track = g.bool();
        Self { delay_ms: f_delay_ms, x: f_x, y: f_y, z: f_z, velocity_x: f_velocity_x, velocity_y: f_velocity_y, velocity_z: f_velocity_z, subject_track: f_subject_track }
    }
}

impl Arb for CinematicCameraSpline {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_spline2_id = g.uint(32) as u32;
        let f_spline_mode = g.uint(32) as u32;
        let f_speed_scale = g.f32();
        let f_subject_track = g.bool();
        let f_use_spline_orientation = g.bool();
        Self { delay_ms: f_delay_ms, spline2_id: f_spline2_id, spline_mode: f_spline_mode, speed_scale: f_speed_scale, subject_track: f_subject_track, use_spline_orientation: f_use_spline_orientation }
    }
}

impl Arb for CinematicCameraTransition {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_transition_type = g.uint(32) as u32;
        let f_duration_ms = g.uint(16) as u16;
        let f_pre_end_ms = g.uint(16) as u16;
        let f_fade_ms = g.uint(16) as u16;
        Self { delay_ms: f_delay_ms, transition_type: f_transition_type, duration_ms: f_duration_ms, pre_end_ms: f_pre_end_ms, fade_ms: f_fade_ms }
    }
}

impl Arb for CinematicCameraUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_subject_track = g.bool();
        Self { delay_ms: f_delay_ms, unit_id: f_unit_id, subject_track: f_subject_track }
    }
}

impl Arb for CinematicCamera {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        let f_exit_type = g.uint(32) as u32;
        let f_exit_duration_ms = g.uint(16) as u16;
        let f_exit_pre_end_ms = g.uint(16) as u16;
        let f_exit_fade_ms = g.uint(16) as u16;
        Self { delay_ms: f_delay_ms, flags: f_flags, exit_type: f_exit_type, exit_duration_ms: f_exit_duration_ms, exit_pre_end_ms: f_exit_pre_end_ms, exit_fade_ms: f_exit_fade_ms }
    }
}

impl Arb for CinematicWorldInput {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_allow_input = g.bool();
        Self { delay_ms: f_delay_ms, allow_input: f_allow_input }
    }
}

impl Arb for CinematicFullScreenEffect {
    fn arb(g: &mut Gen) -> Self {
        let f_full_screen_effect_id = g.uint(32) as u32;
        let f_delay_ms = g.uint(32) as u32;
        Self { full_screen_effect_id: f_full_screen_effect_id, delay_ms: f_delay_ms }
    }
}

impl Arb for CinematicClientMissile {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_instance_id = g.uint(32) as u32;
        let f_source_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_spell4_client_missile_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, instance_id: f_instance_id, source_unit_id: f_source_unit_id, target_unit_id: f_target_unit_id, spell4_client_missile_id: f_spell4_client_missile_id }
    }
}

impl Arb for CinematicVisualEffect {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_instance_id = g.uint(32) as u32;
        let f_visual_effect_id = g.uint(17) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_remove_on_camera_end = g.bool();
        Self { delay_ms: f_delay_ms, instance_id: f_instance_id, visual_effect_id: f_visual_effect_id, unit_id: f_unit_id, x: f_x, y: f_y, z: f_z, remove_on_camera_end: f_remove_on_camera_end }
    }
}

impl Arb for CinematicActorDestroy {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_actor_unit_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id }
    }
}

impl Arb for CinematicActorDetach {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_actor_unit_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id }
    }
}

impl Arb for CinematicExitRelease {
    fn arb(g: &mut Gen) -> Self {
        let f_reserved = g.uint(8) as u8;
        Self { reserved: f_reserved }
    }
}

impl Arb for CinematicActorVisibility {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_hide = g.bool();
        let f_players_only = g.bool();
        Self { delay_ms: f_delay_ms, unit_id: f_unit_id, hide: f_hide, players_only: f_players_only }
    }
}

impl Arb for CinematicGameCameraAngles {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_yaw_rad = g.f32();
        let f_pitch_rad = g.f32();
        Self { delay_ms: f_delay_ms, yaw_rad: f_yaw_rad, pitch_rad: f_pitch_rad }
    }
}

impl Arb for CinematicHold {
    fn arb(g: &mut Gen) -> Self {
        let f_fade_type = g.uint(32) as u32;
        let f_fade_out_ms = g.uint(16) as u16;
        let f_hold_ms = g.uint(16) as u16;
        let f_fade_in_ms = g.uint(16) as u16;
        Self { fade_type: f_fade_type, fade_out_ms: f_fade_out_ms, hold_ms: f_hold_ms, fade_in_ms: f_fade_in_ms }
    }
}

impl Arb for CinematicFullScreenEffectEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_full_screen_effect_id = g.uint(32) as u32;
        let f_delay_ms = g.uint(32) as u32;
        Self { full_screen_effect_id: f_full_screen_effect_id, delay_ms: f_delay_ms }
    }
}

impl Arb for CinematicClientMissileEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_instance_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, instance_id: f_instance_id }
    }
}

impl Arb for CinematicVisualEffectEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_instance_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, instance_id: f_instance_id }
    }
}

impl Arb for CinematicTimelineOffset {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms }
    }
}

impl Arb for CinematicScene {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_render_enable_mask = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, render_enable_mask: f_render_enable_mask }
    }
}

impl Arb for CinematicActor {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_actor_flags = g.uint(16) as u16;
        let f_height_offset = g.int(16) as i16;
        let f_actor_unit_id = g.uint(32) as u32;
        let f_creature2_id = g.uint(32) as u32;
        let f_actor_mode = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_world_prop_guid = g.uint(64) as u64;
        let f_world_prop_id = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, actor_flags: f_actor_flags, height_offset: f_height_offset, actor_unit_id: f_actor_unit_id, creature2_id: f_creature2_id, actor_mode: f_actor_mode, x: f_x, y: f_y, z: f_z, world_prop_guid: f_world_prop_guid, world_prop_id: f_world_prop_id }
    }
}

impl Arb for CinematicStoryPanelHide {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms }
    }
}

impl Arb for CinematicText {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_text_id = g.uint(21) as u32;
        let f_force = g.bool();
        Self { delay_ms: f_delay_ms, text_id: f_text_id, force: f_force }
    }
}

impl Arb for CinematicAmbientEffects {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_allow_ambient_effects = g.bool();
        Self { delay_ms: f_delay_ms, allow_ambient_effects: f_allow_ambient_effects }
    }
}

impl Arb for CinematicImmediateAngles {
    fn arb(g: &mut Gen) -> Self {
        let f_apply_angles = g.bool();
        let f_yaw_rad = g.f32();
        let f_pitch_rad = g.f32();
        Self { apply_angles: f_apply_angles, yaw_rad: f_yaw_rad, pitch_rad: f_pitch_rad }
    }
}

impl Arb for CinematicEndNow {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CinematicLetterbox {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_on = g.bool();
        let f_animate = g.bool();
        Self { delay_ms: f_delay_ms, on: f_on, animate: f_animate }
    }
}

impl Arb for CinematicActorSpline {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_spline2_id = g.uint(32) as u32;
        let f_speed = g.f32();
        let f_spline_mode = g.uint(32) as u32;
        let f_align_to_tangent = g.bool();
        let f_state_default_flag = g.bool();
        Self { delay_ms: f_delay_ms, unit_id: f_unit_id, spline2_id: f_spline2_id, speed: f_speed, spline_mode: f_spline_mode, align_to_tangent: f_align_to_tangent, state_default_flag: f_state_default_flag }
    }
}

impl Arb for CinematicActorAngle {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_yaw_rad = g.f32();
        Self { delay_ms: f_delay_ms, unit_id: f_unit_id, yaw_rad: f_yaw_rad }
    }
}

impl Arb for CinematicActorMode {
    fn arb(g: &mut Gen) -> Self {
        let f_delay_ms = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_unit_mode = g.uint(32) as u32;
        Self { delay_ms: f_delay_ms, unit_id: f_unit_id, unit_mode: f_unit_mode }
    }
}

impl Arb for CinematicBegin {
    fn arb(g: &mut Gen) -> Self {
        let f_flags = g.uint(16) as u16;
        let f_skip_mode = g.uint(16) as u16;
        let f_duration_ms = g.uint(32) as u32;
        let f_cinematic_id = g.uint(14) as u16;
        Self { flags: f_flags, skip_mode: f_skip_mode, duration_ms: f_duration_ms, cinematic_id: f_cinematic_id }
    }
}

impl Arb for ClaimPendingItemGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.wstring();
        Self { group_id: f_group_id }
    }
}

impl Arb for InteractionClose {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for PregameKeepAlive {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for EncryptedEnvelope {
    fn arb(g: &mut Gen) -> Self {
        let f_frame = g.frame();
        Self { frame: f_frame }
    }
}

impl Arb for CombatLog {
    fn arb(g: &mut Gen) -> Self {
        let f_body = CombatLogBody::arb(g);
        Self { body: f_body }
    }
}

impl Arb for CostumeSaveRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_costume_index = g.int(32) as i32;
        let f_costume_scope = g.uint(2) as u8;
        let f_costume_guid_or_owner = g.uint(64) as u64;
        let f_slots = core::array::from_fn(|_| CostumeSlotEntry::arb(g));
        let f_slot_visibility_mask = g.uint(32) as u32;
        let f_use_service_tokens = g.bool();
        Self { costume_index: f_costume_index, costume_scope: f_costume_scope, costume_guid_or_owner: f_costume_guid_or_owner, slots: f_slots, slot_visibility_mask: f_slot_visibility_mask, use_service_tokens: f_use_service_tokens }
    }
}

impl Arb for SetActiveCostumeIndex {
    fn arb(g: &mut Gen) -> Self {
        let f_costume_index = g.int(32) as i32;
        Self { costume_index: f_costume_index }
    }
}

impl Arb for CostumeSaveResult {
    fn arb(g: &mut Gen) -> Self {
        let f_costume_index = g.int(32) as i32;
        let f_costume_scope = g.uint(2) as u8;
        let f_result = g.uint(4) as u8;
        Self { costume_index: f_costume_index, costume_scope: f_costume_scope, result: f_result }
    }
}

impl Arb for CostumeItemUnlockSingleResult {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        let f_result = g.uint(32) as u32;
        Self { item_id: f_item_id, result: f_result }
    }
}

impl Arb for CostumeUnlockedItemsSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(4096);
        let f_item_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { item_ids: f_item_ids }
    }
}

impl Arb for CharacterCreate {
    fn arb(g: &mut Gen) -> Self {
        let f_creation_id = g.uint(32) as u32;
        let f_name = g.wstring();
        let f_path = g.uint(3) as u8;
        let n_custom_count = g.len(32);
        let f_custom_labels = (0..n_custom_count).map(|_| g.uint(32) as u32).collect();
        let f_custom_values = (0..n_custom_count).map(|_| g.uint(32) as u32).collect();
        let n_bone_count = g.len(32);
        let f_bones = (0..n_bone_count).map(|_| g.uint(32) as u32).collect();
        Self { creation_id: f_creation_id, name: f_name, path: f_path, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones }
    }
}

impl Arb for PlainEnvelope {
    fn arb(g: &mut Gen) -> Self {
        let f_frame = g.frame();
        Self { frame: f_frame }
    }
}

impl Arb for CharacterInitialize {
    fn arb(g: &mut Gen) -> Self {
        let n_item_count = g.len(32);
        let f_items = (0..n_item_count).map(|_| CharacterInitializeItem::arb(g)).collect();
        let f_currency_totals = core::array::from_fn(|_| g.uint(64) as u64);
        let f_unknown_88 = g.uint(64) as u64;
        let f_unknown_90_to_a0 = core::array::from_fn(|_| g.uint(32) as u32);
        let f_unknown_a4 = g.uint(3) as u8;
        let f_unknown_a6 = g.int(16) as i16;
        let f_unknown_a8 = g.uint(32) as u32;
        let f_record_b0 = IdPairList::arb(g);
        let n_record_count_c0 = g.len(32);
        let f_records_c8 = (0..n_record_count_c0).map(|_| InitRecordC8::arb(g)).collect();
        let f_unknown_d0 = g.uint(32) as u32;
        let f_unknown_d4 = g.uint(16) as u16;
        let f_unknown_d8_to_e0 = core::array::from_fn(|_| g.uint(32) as u32);
        let n_word_count_e4 = g.len(6);
        let f_words_e8 = (0..n_word_count_e4).map(|_| g.uint(16) as u16).collect();
        let f_supply_satchel = g.byte_array::<1024>();
        let f_unknown_4f0 = g.uint(32) as u32;
        let f_unknown_4f4 = g.bool();
        let f_unknown_4f8 = g.uint(32) as u32;
        let n_record_count_4fc = g.len(32);
        let f_records_500 = (0..n_record_count_4fc).map(|_| IdValue32::arb(g)).collect();
        Self { items: f_items, currency_totals: f_currency_totals, unknown_88: f_unknown_88, unknown_90_to_a0: f_unknown_90_to_a0, unknown_a4: f_unknown_a4, unknown_a6: f_unknown_a6, unknown_a8: f_unknown_a8, record_b0: f_record_b0, records_c8: f_records_c8, unknown_d0: f_unknown_d0, unknown_d4: f_unknown_d4, unknown_d8_to_e0: f_unknown_d8_to_e0, words_e8: f_words_e8, supply_satchel: f_supply_satchel, unknown_4f0: f_unknown_4f0, unknown_4f4: f_unknown_4f4, unknown_4f8: f_unknown_4f8, records_500: f_records_500 }
    }
}

impl Arb for RegisterWorldUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_kind_body_08 = RegisterUnitKindBody::arb(g);
        let f_unit_flags_80 = g.uint(8) as u8;
        let n_count_81 = g.len(5);
        let f_entries_88 = (0..n_count_81).map(|_| RegisterUnitEntries88::arb(g)).collect();
        let f_unknown_90 = g.uint(32) as u32;
        let n_count_94 = g.len(5);
        let f_entries_98 = (0..n_count_94).map(|_| EntityCommand::arb(g)).collect();
        let n_count_a0 = g.len(8);
        let f_entries_a8 = (0..n_count_a0).map(|_| RegisterUnitEntriesA8::arb(g)).collect();
        let n_count_b0 = g.len(7);
        let f_entries_b8 = (0..n_count_b0).map(|_| RegisterUnitEntriesB8::arb(g)).collect();
        let n_count_c0 = g.len(9);
        let f_entries_c8 = (0..n_count_c0).map(|_| RegisterUnitEntriesC8::arb(g)).collect();
        let f_field_d0 = g.uint(32) as u32;
        let f_field_d4 = g.uint(14) as u16;
        let f_field_d8 = g.uint(14) as u16;
        let f_field_dc = g.uint(32) as u32;
        let f_field_e0 = g.uint(64) as u64;
        let f_variant_e8 = RegisterUnitVariantE8::arb(g);
        let f_variant_f0 = RegisterUnitVariantF0::arb(g);
        let f_variant_108 = RegisterUnitVariant108::arb(g);
        let f_field_114 = g.uint(14) as u16;
        let f_field_118 = g.uint(17) as u32;
        let f_field_11c = g.uint(15) as u16;
        Self { unit_id: f_unit_id, kind_body_08: f_kind_body_08, unit_flags_80: f_unit_flags_80, entries_88: f_entries_88, unknown_90: f_unknown_90, entries_98: f_entries_98, entries_a8: f_entries_a8, entries_b8: f_entries_b8, entries_c8: f_entries_c8, field_d0: f_field_d0, field_d4: f_field_d4, field_d8: f_field_d8, field_dc: f_field_dc, field_e0: f_field_e0, variant_e8: f_variant_e8, variant_f0: f_variant_f0, variant_108: f_variant_108, field_114: f_field_114, field_118: f_field_118, field_11c: f_field_11c }
    }
}

impl Arb for AccountStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_transfer_flags = g.uint(32) as u32;
        let f_subscription_expired = g.bool();
        let f_game_time_hours_remaining = g.f32();
        Self { realm_transfer_flags: f_realm_transfer_flags, subscription_expired: f_subscription_expired, game_time_hours_remaining: f_game_time_hours_remaining }
    }
}

impl Arb for CharacterDelete {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        Self { character_id: f_character_id }
    }
}

impl Arb for UnitDestroy {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.bool();
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4 }
    }
}

impl Arb for DialogOpened {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for DialogStart {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.bool();
        Self { unit_id: f_unit_id, unknown_4: f_unknown_4 }
    }
}

impl Arb for DialogEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for ServerLuaEvent {
    fn arb(g: &mut Gen) -> Self {
        let f_lua_event_id = g.uint(14) as u16;
        let n_param_count = g.len(32);
        let f_params = (0..n_param_count).map(|_| LuaEventParam::arb(g)).collect();
        Self { lua_event_id: f_lua_event_id, params: f_params }
    }
}

impl Arb for QuestAbandon {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        Self { quest_id: f_quest_id }
    }
}

impl Arb for QuestAccept {
    fn arb(g: &mut Gen) -> Self {
        let f_giver_item = ItemLocation::arb(g);
        let f_quest_id = g.uint(15) as u16;
        Self { giver_item: f_giver_item, quest_id: f_quest_id }
    }
}

impl Arb for QuestState {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_state = g.uint(32) as u32;
        let f_dynamic_objective_id = g.uint(32) as u32;
        Self { quest_id: f_quest_id, state: f_state, dynamic_objective_id: f_dynamic_objective_id }
    }
}

impl Arb for QuestComplete {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_reward_id = g.uint(15) as u16;
        let f_by_communicator = g.bool();
        Self { quest_id: f_quest_id, reward_id: f_reward_id, by_communicator: f_by_communicator }
    }
}

impl Arb for QuestIgnore {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_ignore = g.bool();
        Self { quest_id: f_quest_id, ignore: f_ignore }
    }
}

impl Arb for QuestInit {
    fn arb(g: &mut Gen) -> Self {
        let n_completed_count = g.len(32);
        let f_completed = (0..n_completed_count).map(|_| QuestInitCompleted::arb(g)).collect();
        let n_inactive_count = g.len(32);
        let f_inactive = (0..n_inactive_count).map(|_| QuestInitInactive::arb(g)).collect();
        let n_active_count = g.len(32);
        let f_active = (0..n_active_count).map(|_| QuestInitActive::arb(g)).collect();
        let f_periodic_reset_time = g.uint(64) as u64;
        Self { completed: f_completed, inactive: f_inactive, active: f_active, periodic_reset_time: f_periodic_reset_time }
    }
}

impl Arb for QuestMentioned {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_mentioned = g.bool();
        Self { quest_id: f_quest_id, mentioned: f_mentioned }
    }
}

impl Arb for QuestObjectiveProgress {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_objective_index = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        Self { quest_id: f_quest_id, objective_index: f_objective_index, count: f_count }
    }
}

impl Arb for QuestPeriodicReset {
    fn arb(g: &mut Gen) -> Self {
        let f_periodic_reset_time = g.uint(64) as u64;
        let f_periods = g.uint(4) as u8;
        Self { periodic_reset_time: f_periodic_reset_time, periods: f_periods }
    }
}

impl Arb for QuestShareOffer {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_quest_id = g.uint(15) as u16;
        Self { unit_id: f_unit_id, quest_id: f_quest_id }
    }
}

impl Arb for QuestTrack {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_tracked = g.bool();
        Self { quest_id: f_quest_id, tracked: f_tracked }
    }
}

impl Arb for QuestRetry {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        Self { quest_id: f_quest_id }
    }
}

impl Arb for EnterWorldHandoff {
    fn arb(g: &mut Gen) -> Self {
        let f_reason_code = g.uint(5) as u8;
        Self { reason_code: f_reason_code }
    }
}

impl Arb for Emote {
    fn arb(g: &mut Gen) -> Self {
        let f_emote_id = g.uint(14) as u16;
        let f_seed = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_has_target = g.bool();
        let f_unknown_10 = g.bool();
        Self { emote_id: f_emote_id, seed: f_seed, target_unit_id: f_target_unit_id, has_target: f_has_target, unknown_10: f_unknown_10 }
    }
}

impl Arb for UnitEmote {
    fn arb(g: &mut Gen) -> Self {
        let f_emote_id = g.uint(14) as u16;
        let f_seed = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_has_target = g.bool();
        let f_silent = g.bool();
        Self { emote_id: f_emote_id, seed: f_seed, unit_id: f_unit_id, target_unit_id: f_target_unit_id, has_target: f_has_target, silent: f_silent }
    }
}

impl Arb for CostumeForgetUnlockedItem {
    fn arb(g: &mut Gen) -> Self {
        let f_item_id = g.uint(18) as u32;
        Self { item_id: f_item_id }
    }
}

impl Arb for WorldEnvelope {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(5) as u8;
        let f_frame = g.frame();
        Self { unknown_0: f_unknown_0, frame: f_frame }
    }
}

impl Arb for FriendshipAddByIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        let f_friendship_type = g.uint(4) as u8;
        let f_note = g.wstring();
        Self { target: f_target, friendship_type: f_friendship_type, note: f_note }
    }
}

impl Arb for FriendshipAddByName {
    fn arb(g: &mut Gen) -> Self {
        let f_character_name = g.wstring();
        let f_realm_name = g.wstring();
        let f_friendship_type = g.uint(4) as u8;
        let f_note = g.wstring();
        Self { character_name: f_character_name, realm_name: f_realm_name, friendship_type: f_friendship_type, note: f_note }
    }
}

impl Arb for FriendshipAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_entry = CharacterFriendEntry::arb(g);
        Self { entry: f_entry }
    }
}

impl Arb for FriendshipInvitesSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(16);
        let f_invites = (0..n_count).map(|_| CharacterFriendInvite::arb(g)).collect();
        Self { invites: f_invites }
    }
}

impl Arb for FriendshipInviteRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64) as u64;
        Self { invite_uuid: f_invite_uuid }
    }
}

impl Arb for FriendshipInviteRespond {
    fn arb(g: &mut Gen) -> Self {
        let f_invite_uuid = g.uint(64) as u64;
        let f_response = g.uint(3) as u8;
        Self { invite_uuid: f_invite_uuid, response: f_response }
    }
}

impl Arb for FriendshipInvitesMarkSeen {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(8);
        let f_invite_uuids = (0..n_count).map(|_| g.uint(64) as u64).collect();
        Self { invite_uuids: f_invite_uuids }
    }
}

impl Arb for FriendshipSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(16);
        let f_entries = (0..n_count).map(|_| CharacterFriendEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for FriendshipRemoveByIdentity {
    fn arb(g: &mut Gen) -> Self {
        let f_target = ItemCharacterIdentity::arb(g);
        let f_friendship_type = g.uint(4) as u8;
        Self { target: f_target, friendship_type: f_friendship_type }
    }
}

impl Arb for FriendshipRemoveByName {
    fn arb(g: &mut Gen) -> Self {
        let f_character_name = g.wstring();
        let f_realm_name = g.wstring();
        let f_friendship_type = g.uint(4) as u8;
        Self { character_name: f_character_name, realm_name: f_realm_name, friendship_type: f_friendship_type }
    }
}

impl Arb for FriendshipRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_friendship_uuid = g.uint(64) as u64;
        Self { friendship_uuid: f_friendship_uuid }
    }
}

impl Arb for FriendshipResult {
    fn arb(g: &mut Gen) -> Self {
        let f_player_name = g.wstring();
        let f_result = g.uint(6) as u8;
        Self { player_name: f_player_name, result: f_result }
    }
}

impl Arb for FriendshipOnlineStatusUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_character = ItemCharacterIdentity::arb(g);
        let f_last_online_days = g.f32();
        Self { character: f_character, last_online_days: f_last_online_days }
    }
}

impl Arb for FortunesFlipCardRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_card_index = g.uint(32) as u32;
        Self { card_index: f_card_index }
    }
}

impl Arb for FortunesCardFlipUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_valid = g.bool();
        let f_status = g.uint(3) as u8;
        let f_card0_flipped = g.bool();
        let f_card1_flipped = g.bool();
        let f_card2_flipped = g.bool();
        Self { valid: f_valid, status: f_status, card0_flipped: f_card0_flipped, card1_flipped: f_card1_flipped, card2_flipped: f_card2_flipped }
    }
}

impl Arb for FortunesErrorOrStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_status = g.uint(3) as u8;
        Self { status: f_status }
    }
}

impl Arb for FortunesSessionAndDrawResult {
    fn arb(g: &mut Gen) -> Self {
        let f_status = g.uint(3) as u8;
        let f_card0_tier = g.uint(2) as u8;
        let f_card1_tier = g.uint(2) as u8;
        let f_card2_tier = g.uint(2) as u8;
        let f_card_account_item_ids = core::array::from_fn(|_| g.uint(32) as u32);
        let f_card0_flipped = g.bool();
        let f_card1_flipped = g.bool();
        let f_card2_flipped = g.bool();
        Self { status: f_status, card0_tier: f_card0_tier, card1_tier: f_card1_tier, card2_tier: f_card2_tier, card_account_item_ids: f_card_account_item_ids, card0_flipped: f_card0_flipped, card1_flipped: f_card1_flipped, card2_flipped: f_card2_flipped }
    }
}

impl Arb for FortunesLootPoolSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_item_count = g.len(32).min(4);
        let f_item_ids = (0..n_item_count).map(|_| g.uint(32) as u32).collect();
        let n_currency_count = g.len(32).min(4);
        let f_currencies = (0..n_currency_count).map(|_| FortunesCurrencyReward::arb(g)).collect();
        let n_item_prob_count = g.len(32).min(4);
        let f_item_probabilities = (0..n_item_prob_count).map(|_| g.f32()).collect();
        let n_currency_prob_count = g.len(32).min(4);
        let f_currency_probabilities = (0..n_currency_prob_count).map(|_| g.f32()).collect();
        Self { item_ids: f_item_ids, currencies: f_currencies, item_probabilities: f_item_probabilities, currency_probabilities: f_currency_probabilities }
    }
}

impl Arb for FortunesOpenSessionRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for FortunesSpendCoinRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RealmRedirect {
    fn arb(g: &mut Gen) -> Self {
        let f_ip = g.uint(32) as u32;
        let f_port = g.uint(16) as u16;
        let f_session = Guid16::arb(g);
        let f_realm_token = g.uint(32) as u32;
        let f_realm_name = g.wstring();
        let f_unknown_28 = g.uint(32) as u32;
        let f_unknown_2c = g.uint(2) as u8;
        let f_unknown_30 = g.uint(21) as u32;
        Self { ip: f_ip, port: f_port, session: f_session, realm_token: f_realm_token, realm_name: f_realm_name, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30 }
    }
}

impl Arb for InboundWorldEnvelope {
    fn arb(g: &mut Gen) -> Self {
        let f_frame = g.frame();
        Self { frame: f_frame }
    }
}

impl Arb for RealmBroadcast {
    fn arb(g: &mut Gen) -> Self {
        let f_tier = g.uint(2) as u8;
        let f_text = g.wstring();
        Self { tier: f_tier, text: f_text }
    }
}

impl Arb for LoginBlob {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let n_length = g.len(32);
        let f_data = g.bytes(n_length);
        Self { unknown_0: f_unknown_0, data: f_data }
    }
}

impl Arb for GroupMemberAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_member = GroupMember::arb(g);
        Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member }
    }
}

impl Arb for GroupSetFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_flags = g.uint(32) as u32;
        Self { group_id: f_group_id, flags: f_flags }
    }
}

impl Arb for GroupSetMemberFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_target = CharacterIdentity::arb(g);
        let f_flags = g.uint(32) as u32;
        let f_changed = g.uint(32) as u32;
        Self { group_id: f_group_id, target: f_target, flags: f_flags, changed: f_changed }
    }
}

impl Arb for GroupFlagsChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_flags = g.uint(32) as u32;
        Self { group_id: f_group_id, unknown_8: f_unknown_8, flags: f_flags }
    }
}

impl Arb for GroupSetInstanceDifficulty {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_difficulty = g.uint(2) as u8;
        Self { group_id: f_group_id, difficulty: f_difficulty }
    }
}

impl Arb for GroupInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_name = g.wstring();
        let f_realm = g.wstring();
        Self { name: f_name, realm: f_realm }
    }
}

impl Arb for GroupInviteResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_accept = g.bool();
        let f_roles = g.uint(32) as u32;
        Self { group_id: f_group_id, accept: f_accept, roles: f_roles }
    }
}

impl Arb for GroupInviteResult {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_name = g.wstring();
        let f_result = g.uint(5) as u8;
        Self { group_id: f_group_id, name: f_name, result: f_result }
    }
}

impl Arb for GroupInvited {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_leader_index = g.uint(32) as u32;
        let f_inviter_index = g.uint(32) as u32;
        let n_member_count = g.len(32);
        let f_members = (0..n_member_count).map(|_| GroupMemberInfo::arb(g)).collect();
        Self { group_id: f_group_id, leader_index: f_leader_index, inviter_index: f_inviter_index, members: f_members }
    }
}

impl Arb for GroupJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_self_identity = CharacterIdentity::arb(g);
        let f_group = GroupInfo::arb(g);
        Self { self_identity: f_self_identity, group: f_group }
    }
}

impl Arb for GroupKick {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_target = CharacterIdentity::arb(g);
        Self { group_id: f_group_id, target: f_target }
    }
}

impl Arb for GroupLeave {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_disband = g.bool();
        Self { group_id: f_group_id, disband: f_disband }
    }
}

impl Arb for GroupLeft {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_reason = g.uint(4) as u8;
        Self { group_id: f_group_id, reason: f_reason }
    }
}

impl Arb for GroupSetLootRules {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_loot_rule = g.uint(3) as u8;
        let f_threshold_rule = g.uint(3) as u8;
        let f_threshold_quality = g.uint(4) as u8;
        let f_harvest_rule = g.uint(2) as u8;
        Self { group_id: f_group_id, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule }
    }
}

impl Arb for GroupLootRulesChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_loot_rule = g.uint(3) as u8;
        let f_threshold_rule = g.uint(3) as u8;
        let f_threshold_quality = g.uint(4) as u8;
        let f_harvest_rule = g.uint(2) as u8;
        Self { group_id: f_group_id, unknown_8: f_unknown_8, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule }
    }
}

impl Arb for GroupSetTargetMarker {
    fn arb(g: &mut Gen) -> Self {
        let f_marker_id = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        Self { marker_id: f_marker_id, unit_id: f_unit_id }
    }
}

impl Arb for GroupMemberFlagsChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_member = CharacterIdentity::arb(g);
        let f_flags = g.uint(32) as u32;
        let f_from_promotion = g.bool();
        Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member, flags: f_flags, from_promotion: f_from_promotion }
    }
}

impl Arb for GroupActionResult {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_member = CharacterIdentity::arb(g);
        let f_result = g.uint(6) as u8;
        Self { group_id: f_group_id, member: f_member, result: f_result }
    }
}

impl Arb for GroupPromote {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_target = CharacterIdentity::arb(g);
        Self { group_id: f_group_id, target: f_target }
    }
}

impl Arb for GroupLeaderChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_leader = CharacterIdentity::arb(g);
        Self { group_id: f_group_id, unknown_8: f_unknown_8, leader: f_leader }
    }
}

impl Arb for GroupReadyCheckStart {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_message = g.wstring();
        Self { group_id: f_group_id, message: f_message }
    }
}

impl Arb for GroupReadyCheckStarted {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_initiator = CharacterIdentity::arb(g);
        let f_message = g.wstring();
        Self { group_id: f_group_id, initiator: f_initiator, message: f_message }
    }
}

impl Arb for GroupMemberRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let f_member = CharacterIdentity::arb(g);
        let f_reason = g.uint(4) as u8;
        Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member, reason: f_reason }
    }
}

impl Arb for GroupTargetMarkerSet {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_marker_id = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        Self { group_id: f_group_id, marker_id: f_marker_id, unit_id: f_unit_id }
    }
}

impl Arb for QuestShareResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_accept = g.bool();
        Self { quest_id: f_quest_id, accept: f_accept }
    }
}

impl Arb for QuestShare {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        Self { quest_id: f_quest_id }
    }
}

impl Arb for QuestShareResult {
    fn arb(g: &mut Gen) -> Self {
        let f_quest_id = g.uint(15) as u16;
        let f_kind = g.uint(3) as u8;
        let f_code = g.uint(32) as u32;
        let f_unit_id = g.uint(32) as u32;
        Self { quest_id: f_quest_id, kind: f_kind, code: f_code, unit_id: f_unit_id }
    }
}

impl Arb for GroupMemberStats {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_member = CharacterIdentity::arb(g);
        let f_level = g.uint(7) as u8;
        let f_effective_level = g.uint(7) as u8;
        let f_unknown_1c = g.uint(17) as u32;
        let f_unknown_20 = F16(g.uint(16) as u16);
        let f_unknown_22 = core::array::from_fn(|_| GroupMemberShortStat::arb(g));
        let f_health = F16(g.uint(16) as u16);
        let f_health_max = F16(g.uint(16) as u16);
        let f_shield = F16(g.uint(16) as u16);
        let f_shield_max = F16(g.uint(16) as u16);
        let f_interrupt_armor = F16(g.uint(16) as u16);
        let f_interrupt_armor_max = F16(g.uint(16) as u16);
        let f_absorption = F16(g.uint(16) as u16);
        let f_absorption_max = F16(g.uint(16) as u16);
        let f_mana = F16(g.uint(16) as u16);
        let f_mana_max = F16(g.uint(16) as u16);
        let f_healing_absorb = F16(g.uint(16) as u16);
        let f_healing_absorb_max = F16(g.uint(16) as u16);
        let f_phases_occupied = g.uint(32) as u32;
        let f_phases_visible = g.uint(32) as u32;
        let f_path = g.uint(3) as u8;
        Self { group_id: f_group_id, member: f_member, level: f_level, effective_level: f_effective_level, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_22: f_unknown_22, health: f_health, health_max: f_health_max, shield: f_shield, shield_max: f_shield_max, interrupt_armor: f_interrupt_armor, interrupt_armor_max: f_interrupt_armor_max, absorption: f_absorption, absorption_max: f_absorption_max, mana: f_mana, mana_max: f_mana_max, healing_absorb: f_healing_absorb, healing_absorb_max: f_healing_absorb_max, phases_occupied: f_phases_occupied, phases_visible: f_phases_visible, path: f_path }
    }
}

impl Arb for GroupMemberPlace {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_member = CharacterIdentity::arb(g);
        let f_location = GroupMemberLocation::arb(g);
        let f_in_group_instance = g.bool();
        Self { group_id: f_group_id, member: f_member, location: f_location, in_group_instance: f_in_group_instance }
    }
}

impl Arb for GroupMemberPositions {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(64) as u64;
        let f_world_id = g.uint(15) as u16;
        let n_count = g.len(32).min(5);
        let f_members = (0..n_count).map(|_| CharacterIdentity::arb(g)).collect();
        let f_positions = (0..n_count).map(|_| GroupWorldPosition::arb(g)).collect();
        let f_zone_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_combat_flags = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { group_id: f_group_id, world_id: f_world_id, members: f_members, positions: f_positions, zone_ids: f_zone_ids, combat_flags: f_combat_flags }
    }
}

impl Arb for AbilityButton {
    fn arb(g: &mut Gen) -> Self {
        let f_ability_index = g.uint(16) as u16;
        let f_target_unit_id = g.uint(32) as u32;
        let f_pressed = g.bool();
        Self { ability_index: f_ability_index, target_unit_id: f_target_unit_id, pressed: f_pressed }
    }
}

impl Arb for HousingPlacedResidences {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| HousingPlacedResidence::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for HousingDecorRecords {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_pending = g.uint(32) as u32;
        let f_entries = (0..n_count).map(|_| DecorEntry::arb(g)).collect();
        Self { pending: f_pending, entries: f_entries }
    }
}

impl Arb for HousingResidenceRecords {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_records = (0..n_count).map(|_| HousingResidenceRecord::arb(g)).collect();
        Self { records: f_records }
    }
}

impl Arb for HousingPlotRecords {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let n_count = g.len(32);
        let f_plots = (0..n_count).map(|_| HousingPlotRecord::arb(g)).collect();
        Self { residence: f_residence, plots: f_plots }
    }
}

impl Arb for HousingDecorPropTransform {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_decor_id = g.uint(64) as u64;
        let f_info_id = g.uint(32) as u32;
        let f_op = g.uint(3) as u8;
        let f_position = core::array::from_fn(|_| g.f32());
        let f_rotation = core::array::from_fn(|_| g.f32());
        Self { residence: f_residence, decor_id: f_decor_id, info_id: f_info_id, op: f_op, position: f_position, rotation: f_rotation }
    }
}

impl Arb for DepositDecorItem {
    fn arb(g: &mut Gen) -> Self {
        let f_item_location = g.uint(64) as u64;
        Self { item_location: f_item_location }
    }
}

impl Arb for RequestCommunityRemoveResidence {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        Self { residence: f_residence }
    }
}

impl Arb for CrateAllDecor {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        Self { residence: f_residence }
    }
}

impl Arb for HousingUnsent04ED {
    fn arb(g: &mut Gen) -> Self {
        let f_kind = g.uint(2) as u8;
        let f_text = g.wstring();
        Self { kind: f_kind, text: f_text }
    }
}

impl Arb for DonateDecorToCommunity {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| DecorEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for HousingHarvestItemsSent {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_item_ids = (0..n_count).map(|_| g.uint(32) as u32).collect();
        let f_counts = (0..n_count).map(|_| g.uint(32) as u32).collect();
        Self { item_ids: f_item_ids, counts: f_counts }
    }
}

impl Arb for HousingNeighborhoodName {
    fn arb(g: &mut Gen) -> Self {
        let f_record = HousingNeighborhoodRecord::arb(g);
        Self { record: f_record }
    }
}

impl Arb for HousingUnsent0504 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let f_ident = HousingIdentity::arb(g);
        Self { unknown_0: f_unknown_0, ident: f_ident }
    }
}

impl Arb for HousingNeighborhoodRecords {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(14) as u16;
        let n_count = g.len(32);
        let f_records = (0..n_count).map(|_| HousingNeighborhoodRecord::arb(g)).collect();
        Self { unknown_0: f_unknown_0, records: f_records }
    }
}

impl Arb for HousingNeighborRecords {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| HousingNeighborEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for HousingPlugCatalog {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| HousingPlugCatalogEntry::arb(g)).collect();
        let f_selector = g.uint(2) as u8;
        Self { entries: f_entries, selector: f_selector }
    }
}

impl Arb for ModifyResidenceDecor {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_exterior_wallpaper = g.uint(32) as u32;
        let f_roof = g.uint(32) as u32;
        let f_entry = g.uint(32) as u32;
        let f_door = g.uint(32) as u32;
        let f_sky = g.uint(32) as u32;
        let f_music = g.uint(32) as u32;
        let f_ground = g.uint(32) as u32;
        let f_unknown_tail = g.uint(3) as u8;
        Self { residence: f_residence, exterior_wallpaper: f_exterior_wallpaper, roof: f_roof, entry: f_entry, door: f_door, sky: f_sky, music: f_music, ground: f_ground, unknown_tail: f_unknown_tail }
    }
}

impl Arb for UpdateHousingDecor {
    fn arb(g: &mut Gen) -> Self {
        let f_mode = g.uint(3) as u8;
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| DecorEntry::arb(g)).collect();
        let f_flags = (0..n_count).map(|_| g.bool()).collect();
        Self { mode: f_mode, entries: f_entries, flags: f_flags }
    }
}

impl Arb for UpdateInteriorWallpaper {
    fn arb(g: &mut Gen) -> Self {
        let f_replaces_existing = core::array::from_fn(|_| g.uint(32) as u32);
        let f_entries = core::array::from_fn(|_| DecorEntry::arb(g));
        Self { replaces_existing: f_replaces_existing, entries: f_entries }
    }
}

impl Arb for SetResidenceOptions {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_flags = g.uint(32) as u32;
        let f_harvest_split = g.uint(3) as u8;
        let f_garden_split = g.uint(3) as u8;
        Self { residence: f_residence, flags: f_flags, harvest_split: f_harvest_split, garden_split: f_garden_split }
    }
}

impl Arb for UpdateHousingPlug {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_plot_info_id = g.uint(32) as u32;
        let f_plug_item_id = g.uint(32) as u32;
        let f_facing = g.uint(32) as u32;
        let f_unknown_1c = g.uint(32) as u32;
        let f_op = g.uint(3) as u8;
        let f_costs = core::array::from_fn(|_| HousingPlugCostBlock::arb(g));
        Self { residence: f_residence, plot_info_id: f_plot_info_id, plug_item_id: f_plug_item_id, facing: f_facing, unknown_1c: f_unknown_1c, op: f_op, costs: f_costs }
    }
}

impl Arb for InviteHousingNeighbor {
    fn arb(g: &mut Gen) -> Self {
        let f_character = CharacterIdentity::arb(g);
        let f_name = g.wstring();
        Self { character: f_character, name: f_name }
    }
}

impl Arb for AnswerNeighborInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_accept = g.bool();
        Self { accept: f_accept }
    }
}

impl Arb for HousingNeighborInvite {
    fn arb(g: &mut Gen) -> Self {
        let f_inviter = CharacterIdentity::arb(g);
        let f_inviter_name = g.wstring();
        Self { inviter: f_inviter, inviter_name: f_inviter_name }
    }
}

impl Arb for EvictHousingNeighbor {
    fn arb(g: &mut Gen) -> Self {
        let f_character = CharacterIdentity::arb(g);
        let f_name = g.wstring();
        Self { character: f_character, name: f_name }
    }
}

impl Arb for HousingNeighborEntry0516 {
    fn arb(g: &mut Gen) -> Self {
        let f_entry = HousingNeighborEntry::arb(g);
        let f_unknown = g.uint(7) as u8;
        Self { entry: f_entry, unknown: f_unknown }
    }
}

impl Arb for SetNeighborPermission {
    fn arb(g: &mut Gen) -> Self {
        let f_character = CharacterIdentity::arb(g);
        let f_name = g.wstring();
        let f_permission = g.uint(32) as u32;
        Self { character: f_character, name: f_name, permission: f_permission }
    }
}

impl Arb for HousingNeighborUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_entry = HousingNeighborEntry::arb(g);
        let f_op = g.uint(3) as u8;
        Self { entry: f_entry, op: f_op }
    }
}

impl Arb for HousingPlotDecorCrated {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_plot_index = g.uint(32) as u32;
        Self { residence: f_residence, plot_index: f_plot_index }
    }
}

impl Arb for HousingUnsent0522 {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(14) as u16;
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for HousingUnsent0523 {
    fn arb(g: &mut Gen) -> Self {
        let f_ident = HousingIdentity::arb(g);
        Self { ident: f_ident }
    }
}

impl Arb for RequestPlugCatalog {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_kind = g.uint(2) as u8;
        Self { residence: f_residence, kind: f_kind }
    }
}

impl Arb for HousingCommunitySearchRecords {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_records = (0..n_count).map(|_| HousingSearchRecord::arb(g)).collect();
        Self { records: f_records }
    }
}

impl Arb for HousingResidenceSearchRecords {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_records = (0..n_count).map(|_| HousingSearchRecord::arb(g)).collect();
        Self { records: f_records }
    }
}

impl Arb for RenameResidence {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_name = g.wstring();
        Self { residence: f_residence, name: f_name }
    }
}

impl Arb for RequestHousingPlacedResidences {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RequestCommunityPlacement {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_plot_index = g.uint(32) as u32;
        Self { residence: f_residence, plot_index: f_plot_index }
    }
}

impl Arb for RequestRandomCommunityList {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RequestRandomResidenceList {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RequestReturnHome {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for HousingUnnamed052F {
    fn arb(g: &mut Gen) -> Self {
        let f_ident = HousingIdentity::arb(g);
        Self { ident: f_ident }
    }
}

impl Arb for VisitHousingResidence {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let f_character = CharacterIdentity::arb(g);
        let f_character_name = g.wstring();
        let f_community = HousingIdentity::arb(g);
        let f_community_name = g.wstring();
        Self { unknown_0: f_unknown_0, character: f_character, character_name: f_character_name, community: f_community, community_name: f_community_name }
    }
}

impl Arb for HousingResidencePrivilege {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_privilege = g.uint(32) as u32;
        Self { residence: f_residence, privilege: f_privilege }
    }
}

impl Arb for HousingResult {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_name = g.wstring();
        let f_result = g.uint(7) as u8;
        Self { residence: f_residence, name: f_name, result: f_result }
    }
}

impl Arb for SetCommunityPrivacy {
    fn arb(g: &mut Gen) -> Self {
        let f_community = HousingIdentity::arb(g);
        let f_private = g.bool();
        Self { community: f_community, private: f_private }
    }
}

impl Arb for BindHousingDecorUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_decor_id = g.uint(64) as u64;
        let f_unit_id = g.uint(32) as u32;
        Self { residence: f_residence, decor_id: f_decor_id, unit_id: f_unit_id }
    }
}

impl Arb for HousingPlotPresentationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_plot_index = g.uint(32) as u32;
        let f_build_stage = g.uint(32) as u32;
        let f_state = g.uint(3) as u8;
        Self { residence: f_residence, plot_index: f_plot_index, build_stage: f_build_stage, state: f_state }
    }
}

impl Arb for SetResidenceEditMode {
    fn arb(g: &mut Gen) -> Self {
        let f_residence = HousingIdentity::arb(g);
        let f_enabled = g.bool();
        Self { residence: f_residence, enabled: f_enabled }
    }
}

impl Arb for InspectUnitRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_target_unit_id = g.uint(32) as u32;
        Self { target_unit_id: f_target_unit_id }
    }
}

impl Arb for InspectUnitResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_item_count = g.len(5);
        let f_items = (0..n_item_count).map(|_| ItemRecord::arb(g)).collect();
        Self { unit_id: f_unit_id, items: f_items }
    }
}

impl Arb for ItemFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_flags = g.uint(8) as u8;
        Self { item_guid: f_item_guid, flags: f_flags }
    }
}

impl Arb for ItemSwap {
    fn arb(g: &mut Gen) -> Self {
        let f_placements = core::array::from_fn(|_| ItemPlacement::arb(g));
        Self { placements: f_placements }
    }
}

impl Arb for ItemMove {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_inventory_id = g.uint(64) as u64;
        Self { item_guid: f_item_guid, inventory_id: f_inventory_id }
    }
}

impl Arb for ItemOperationError {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_error = g.uint(32) as u32;
        Self { item_guid: f_item_guid, error: f_error }
    }
}

impl Arb for ItemInstanceData {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_unknown_8 = g.uint(64) as u64;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_18 = g.uint(64) as u64;
        Self { item_guid: f_item_guid, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18 }
    }
}

impl Arb for ItemMultipliers {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_unknown_8 = g.uint(64) as u64;
        let f_unknown_10 = g.uint(64) as u64;
        let f_unknown_18 = g.uint(18) as u32;
        let n_multiplier_count = g.len(3);
        let f_multipliers = (0..n_multiplier_count).map(|_| g.f32()).collect();
        Self { item_guid: f_item_guid, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18, multipliers: f_multipliers }
    }
}

impl Arb for ItemSlotValues {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_unknown_8 = g.uint(32) as u32;
        let n_value_count = g.len(4);
        let f_values = (0..n_value_count).map(|_| g.uint(32) as u32).collect();
        Self { item_guid: f_item_guid, unknown_8: f_unknown_8, values: f_values }
    }
}

impl Arb for InputKeySet {
    fn arb(g: &mut Gen) -> Self {
        let f_binding_count = g.uint(32) as u32;
        let f_owner_id = g.uint(64) as u64;
        Self { binding_count: f_binding_count, owner_id: f_owner_id }
    }
}

impl Arb for InputKeySetRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_id = g.uint(64) as u64;
        Self { owner_id: f_owner_id }
    }
}

impl Arb for LeavePendingRemovalInstance {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for SessionAuth {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_token = g.uint(32) as u32;
        let f_session_d0 = g.uint(32) as u32;
        let f_session_d1_lo = g.uint(16) as u16;
        let f_session_d1_hi = g.uint(16) as u16;
        let f_session_tail = g.byte_array::<8>();
        let f_zero = g.uint(64) as u64;
        let f_realm_name = g.wstring();
        let f_constant_3 = g.uint(32) as u32;
        Self { realm_token: f_realm_token, session_d0: f_session_d0, session_d1_lo: f_session_d1_lo, session_d1_hi: f_session_d1_hi, session_tail: f_session_tail, zero: f_zero, realm_name: f_realm_name, constant_3: f_constant_3 }
    }
}

impl Arb for LoginFlag {
    fn arb(g: &mut Gen) -> Self {
        let f_flags = g.uint(32) as u32;
        Self { flags: f_flags }
    }
}

impl Arb for LoginRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_build = g.int(32) as i32;
        let f_unknown_8 = g.uint(64) as u64;
        let f_account = g.wstring_fixed(251);
        let f_guid_a = Guid16::arb(g);
        let f_guid_b = Guid16::arb(g);
        let f_unknown_228 = g.uint(32) as u32;
        let f_unknown_22c = g.uint(32) as u32;
        let f_unknown_230 = g.uint(32) as u32;
        let f_unknown_234 = g.uint(32) as u32;
        let f_hardware_a = HardwareA::arb(g);
        let f_hardware_mid = g.uint(32) as u32;
        let f_hardware_b = HardwareB::arb(g);
        let f_hardware_c = HardwareC::arb(g);
        let f_unknown_2a0 = g.uint(32) as u32;
        Self { build: f_build, unknown_8: f_unknown_8, account: f_account, guid_a: f_guid_a, guid_b: f_guid_b, unknown_228: f_unknown_228, unknown_22c: f_unknown_22c, unknown_230: f_unknown_230, unknown_234: f_unknown_234, hardware_a: f_hardware_a, hardware_mid: f_hardware_mid, hardware_b: f_hardware_b, hardware_c: f_hardware_c, unknown_2a0: f_unknown_2a0 }
    }
}

impl Arb for LeaveWorld {
    fn arb(g: &mut Gen) -> Self {
        let f_to_character_select = g.bool();
        let f_reason = g.uint(5) as u8;
        Self { to_character_select: f_to_character_select, reason: f_reason }
    }
}

impl Arb for CharacterInfoRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_kind = g.uint(4) as u8;
        let f_character = ChatCharacterIdentity::arb(g);
        Self { kind: f_kind, character: f_character }
    }
}

impl Arb for CharacterNameReply {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(3) as u8;
        let f_character = ChatCharacterIdentity::arb(g);
        let n_name_length = g.len(16);
        let f_name = (0..n_name_length).map(|_| g.uint(16) as u16).collect();
        let f_faction_id = g.uint(14) as u16;
        Self { result: f_result, character: f_character, name: f_name, faction_id: f_faction_id }
    }
}

impl Arb for CharacterInfoReply {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(3) as u8;
        let f_character = ChatCharacterIdentity::arb(g);
        let n_name_length = g.len(16);
        let f_name = (0..n_name_length).map(|_| g.uint(16) as u16).collect();
        let f_faction_id = g.uint(14) as u16;
        let f_has_class_info = g.bool();
        let f_path_id = g.uint(3) as u8;
        let f_class_id = g.uint(14) as u16;
        let f_level = g.uint(32) as u32;
        let f_is_offline = g.bool();
        let f_last_online_days = g.f32();
        Self { result: f_result, character: f_character, name: f_name, faction_id: f_faction_id, has_class_info: f_has_class_info, path_id: f_path_id, class_id: f_class_id, level: f_level, is_offline: f_is_offline, last_online_days: f_last_online_days }
    }
}

impl Arb for MailActionResult {
    fn arb(g: &mut Gen) -> Self {
        let f_action = g.uint(32) as u32;
        let f_mail_id = g.uint(64) as u64;
        let f_result = g.uint(8) as u8;
        Self { action: f_action, mail_id: f_mail_id, result: f_result }
    }
}

impl Arb for MailList {
    fn arb(g: &mut Gen) -> Self {
        let f_is_new = g.bool();
        let n_mail_count = g.len(32);
        let f_mails = (0..n_mail_count).map(|_| MailEntry::arb(g)).collect();
        Self { is_new: f_is_new, mails: f_mails }
    }
}

impl Arb for MailRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        Self { mail_id: f_mail_id }
    }
}

impl Arb for MailAttachmentTaken {
    fn arb(g: &mut Gen) -> Self {
        let f_mail_id = g.uint(64) as u64;
        let f_result = g.uint(8) as u8;
        let f_attachment_index = g.uint(32) as u32;
        Self { mail_id: f_mail_id, result: f_result, attachment_index: f_attachment_index }
    }
}

impl Arb for MatchingRoleCheckResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_role_check_type = g.uint(5) as u8;
        let f_roles = g.uint(32) as u32;
        let f_accept = g.bool();
        Self { role_check_type: f_role_check_type, roles: f_roles, accept: f_accept }
    }
}

impl Arb for LeaveAllQueues {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for LeaveQueue {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        Self { match_type: f_match_type }
    }
}

impl Arb for LeaveQueueAsGroup {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        Self { match_type: f_match_type }
    }
}

impl Arb for MatchReadyCancel {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MatchFinished {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MatchEntered {
    fn arb(g: &mut Gen) -> Self {
        let f_game_map_id = g.uint(32) as u32;
        Self { game_map_id: f_game_map_id }
    }
}

impl Arb for MatchExited {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MatchReadyInProgress {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let f_allies_pending = g.uint(32) as u32;
        let f_allies_accepted = g.uint(32) as u32;
        Self { match_type: f_match_type, allies_pending: f_allies_pending, allies_accepted: f_allies_accepted }
    }
}

impl Arb for MatchJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_game_map_id = g.uint(14) as u16;
        Self { game_map_id: f_game_map_id }
    }
}

impl Arb for MatchReadyResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_accept = g.bool();
        Self { accept: f_accept }
    }
}

impl Arb for MatchReady {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let f_allies_pending = g.uint(32) as u32;
        let f_enemies_pending = g.uint(32) as u32;
        Self { match_type: f_match_type, allies_pending: f_allies_pending, enemies_pending: f_enemies_pending }
    }
}

impl Arb for PendingMemberUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_is_ally = g.bool();
        Self { is_ally: f_is_ally }
    }
}

impl Arb for LookForMatchReplacements {
    fn arb(g: &mut Gen) -> Self {
        let f_roles = g.uint(32) as u32;
        Self { roles: f_roles }
    }
}

impl Arb for LeaveGame {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MatchLeft {
    fn arb(g: &mut Gen) -> Self {
        let f_unused = g.uint(5) as u8;
        Self { unused: f_unused }
    }
}

impl Arb for QueueJoined {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type_unread = g.uint(5) as u8;
        let n_game_map_count = g.len(32);
        let f_game_map_ids = (0..n_game_map_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_14 = g.uint(14) as u16;
        let f_options = g.uint(32) as u32;
        let f_match_type = g.uint(5) as u8;
        let f_as_group = g.bool();
        let f_queued_ms_ago = g.uint(32) as u32;
        let f_unknown_24 = g.uint(32) as u32;
        let f_unknown_28 = g.uint(32) as u32;
        Self { match_type_unread: f_match_type_unread, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, match_type: f_match_type, as_group: f_as_group, queued_ms_ago: f_queued_ms_ago, unknown_24: f_unknown_24, unknown_28: f_unknown_28 }
    }
}

impl Arb for QueueResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(6) as u8;
        let f_update_code = g.uint(4) as u8;
        Self { result: f_result, update_code: f_update_code }
    }
}

impl Arb for QueueState {
    fn arb(g: &mut Gen) -> Self {
        let f_update_code = g.uint(4) as u8;
        let f_current_match_type = g.uint(5) as u8;
        let f_role_check_type = g.uint(5) as u8;
        let f_queued = core::array::from_fn(|_| g.uint(1) as u8);
        Self { update_code: f_update_code, current_match_type: f_current_match_type, role_check_type: f_role_check_type, queued: f_queued }
    }
}

impl Arb for QueueForMatch {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let n_game_map_count = g.len(32);
        let f_game_map_ids = (0..n_game_map_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_14 = g.uint(14) as u16;
        let f_options = g.uint(32) as u32;
        let f_roles = g.uint(32) as u32;
        let f_unknown_last = g.uint(32) as u32;
        Self { match_type: f_match_type, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, roles: f_roles, unknown_last: f_unknown_last }
    }
}

impl Arb for RoleCheckStarted {
    fn arb(g: &mut Gen) -> Self {
        let f_roles_required = g.bool();
        Self { roles_required: f_roles_required }
    }
}

impl Arb for MatchLookingForReplacements {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for QueuePartyForMatch {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let n_game_map_count = g.len(32);
        let f_game_map_ids = (0..n_game_map_count).map(|_| g.uint(32) as u32).collect();
        let f_unknown_14 = g.uint(14) as u16;
        let f_options = g.uint(32) as u32;
        let f_roles = g.uint(32) as u32;
        let f_unknown_last = g.uint(32) as u32;
        Self { match_type: f_match_type, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, roles: f_roles, unknown_last: f_unknown_last }
    }
}

impl Arb for QueueRandomMatch {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let f_options = g.uint(32) as u32;
        let f_roles = g.uint(32) as u32;
        Self { match_type: f_match_type, options: f_options, roles: f_roles }
    }
}

impl Arb for QueueRandomPartyMatch {
    fn arb(g: &mut Gen) -> Self {
        let f_match_type = g.uint(5) as u8;
        let f_options = g.uint(32) as u32;
        let f_roles = g.uint(32) as u32;
        Self { match_type: f_match_type, options: f_options, roles: f_roles }
    }
}

impl Arb for StopLookingForMatchReplacements {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MatchStoppedLookingForReplacements {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for TransferIntoMatch {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for MovementControlMode {
    fn arb(g: &mut Gen) -> Self {
        let f_mode = g.uint(32) as u32;
        Self { mode: f_mode }
    }
}

impl Arb for ControlAck {
    fn arb(g: &mut Gen) -> Self {
        let f_token = g.uint(32) as u32;
        Self { token: f_token }
    }
}

impl Arb for SetControlledUnit {
    fn arb(g: &mut Gen) -> Self {
        let f_token = g.uint(32) as u32;
        let f_reset_commands = g.bool();
        let f_unit_id = g.uint(32) as u32;
        Self { token: f_token, reset_commands: f_reset_commands, unit_id: f_unit_id }
    }
}

impl Arb for ClientUnitCommands {
    fn arb(g: &mut Gen) -> Self {
        let f_time = g.uint(32) as u32;
        let n_command_count = g.len(32);
        let f_commands = (0..n_command_count).map(|_| EntityCommand::arb(g)).collect();
        Self { time: f_time, commands: f_commands }
    }
}

impl Arb for UnitCommands {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_time = g.uint(32) as u32;
        let f_reset_commands = g.bool();
        let f_server_controlled = g.bool();
        let n_command_count = g.len(5);
        let f_commands = (0..n_command_count).map(|_| EntityCommand::arb(g)).collect();
        Self { unit_id: f_unit_id, time: f_time, reset_commands: f_reset_commands, server_controlled: f_server_controlled, commands: f_commands }
    }
}

impl Arb for ControlRevoked {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ZoneChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_old_zone_id = g.uint(15) as u16;
        let f_new_zone_id = g.uint(15) as u16;
        Self { old_zone_id: f_old_zone_id, new_zone_id: f_new_zone_id }
    }
}

impl Arb for ClientOptionValue {
    fn arb(g: &mut Gen) -> Self {
        let f_option_value = g.uint(32) as u32;
        Self { option_value: f_option_value }
    }
}

impl Arb for LoginFailure {
    fn arb(g: &mut Gen) -> Self {
        let f_code = g.uint(32) as u32;
        let f_detail = g.uint(32) as u32;
        let f_retry_seconds = g.f32();
        Self { code: f_code, detail: f_detail, retry_seconds: f_retry_seconds }
    }
}

impl Arb for DisabledGameplaySystems {
    fn arb(g: &mut Gen) -> Self {
        let f_flags = g.uint(32) as u32;
        Self { flags: f_flags }
    }
}

impl Arb for PrerequisiteFailure {
    fn arb(g: &mut Gen) -> Self {
        let f_prerequisite_id = g.uint(17) as u32;
        let f_prerequisite_type_id = g.uint(9) as u16;
        let f_wrapper_text_id = g.uint(21) as u32;
        Self { prerequisite_id: f_prerequisite_id, prerequisite_type_id: f_prerequisite_type_id, wrapper_text_id: f_wrapper_text_id }
    }
}

impl Arb for ExperimentationOpen {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_pattern = core::array::from_fn(|_| g.uint(32) as u32);
        Self { unit_id: f_unit_id, pattern: f_pattern }
    }
}

impl Arb for ScanBotState {
    fn arb(g: &mut Gen) -> Self {
        let f_deployed = g.uint(32) as u32;
        let f_cooldown_ms = g.uint(32) as u32;
        Self { deployed: f_deployed, cooldown_ms: f_cooldown_ms }
    }
}

impl Arb for ExperimentationSolved {
    fn arb(g: &mut Gen) -> Self {
        let f_pattern = core::array::from_fn(|_| g.uint(32) as u32);
        Self { pattern: f_pattern }
    }
}

impl Arb for SettlerBuildResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(32) as u32;
        let f_has_name = g.uint(15) as u16;
        let f_group_id = g.uint(14) as u16;
        Self { result: f_result, has_name: f_has_name, group_id: f_group_id }
    }
}

impl Arb for SettlerDepotOpen {
    fn arb(g: &mut Gen) -> Self {
        let f_depot_unit_id = g.uint(32) as u32;
        let n_group_count = g.len(32);
        let f_group_ids = (0..n_group_count).map(|_| g.uint(32) as u32).collect();
        Self { depot_unit_id: f_depot_unit_id, group_ids: f_group_ids }
    }
}

impl Arb for SettlerHubStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_hub_id = g.uint(14) as u16;
        let n_group_count = g.len(32);
        let f_groups = (0..n_group_count).map(|_| SettlerGroupRecord::arb(g)).collect();
        Self { hub_id: f_hub_id, groups: f_groups }
    }
}

impl Arb for SettlerHubReward {
    fn arb(g: &mut Gen) -> Self {
        let f_hub_id = g.uint(14) as u16;
        Self { hub_id: f_hub_id }
    }
}

impl Arb for SettlerBuildTier {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(14) as u16;
        let f_tier_index = g.uint(32) as u32;
        Self { group_id: f_group_id, tier_index: f_tier_index }
    }
}

impl Arb for SettlerGroupStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_hub_id = g.uint(14) as u16;
        let f_group = SettlerGroupRecord::arb(g);
        Self { hub_id: f_hub_id, group: f_group }
    }
}

impl Arb for SettlerImprovementUsed {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.uint(14) as u16;
        let f_player_name = g.wstring();
        Self { group_id: f_group_id, player_name: f_player_name }
    }
}

impl Arb for SettlerInfrastructureComplete {
    fn arb(g: &mut Gen) -> Self {
        let f_unused = g.uint(32) as u32;
        Self { unused: f_unused }
    }
}

impl Arb for SettlerInfrastructureUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_infrastructure_id = g.uint(32) as u32;
        let f_state = g.uint(2) as u8;
        let f_percent = g.f32();
        Self { infrastructure_id: f_infrastructure_id, state: f_state, percent: f_percent }
    }
}

impl Arb for SettlerInfrastructureStarted {
    fn arb(g: &mut Gen) -> Self {
        let f_unused = g.uint(32) as u32;
        Self { unused: f_unused }
    }
}

impl Arb for SoldierBuildOpen {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_event_id = g.uint(14) as u16;
        let n_tower_count = g.len(32);
        let f_tower_ids = (0..n_tower_count).map(|_| g.uint(32) as u32).collect();
        Self { unit_id: f_unit_id, event_id: f_event_id, tower_ids: f_tower_ids }
    }
}

impl Arb for SoldierOrdersText {
    fn arb(g: &mut Gen) -> Self {
        let f_mission_id = g.uint(15) as u16;
        let f_unit_id = g.uint(32) as u32;
        Self { mission_id: f_mission_id, unit_id: f_unit_id }
    }
}

impl Arb for SoldierHoldoutUnitAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        let f_kind = g.uint(32) as u32;
        let f_max_health = g.f32();
        Self { event_id: f_event_id, unit_id: f_unit_id, kind: f_kind, max_health: f_max_health }
    }
}

impl Arb for SoldierHoldoutNextWave {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_wave_index = g.uint(32) as u32;
        let f_boss = g.bool();
        Self { event_id: f_event_id, wave_index: f_wave_index, boss: f_boss }
    }
}

impl Arb for SoldierHoldoutUnitRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        let f_kind = g.uint(32) as u32;
        Self { event_id: f_event_id, unit_id: f_unit_id, kind: f_kind }
    }
}

impl Arb for SoldierHoldoutStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let n_unit_count = g.len(32);
        let f_units = (0..n_unit_count).map(|_| HoldoutUnit::arb(g)).collect();
        let f_anchor_unit_id = g.uint(32) as u32;
        let f_boss = g.bool();
        let f_mode = g.uint(32) as u32;
        let f_elapsed_ms = g.uint(32) as u32;
        let f_wave_index = g.uint(32) as u32;
        let f_max_defend_health = g.f32();
        let f_max_aux_health = g.f32();
        let f_total_elapsed_ms = g.uint(32) as u32;
        Self { event_id: f_event_id, units: f_units, anchor_unit_id: f_anchor_unit_id, boss: f_boss, mode: f_mode, elapsed_ms: f_elapsed_ms, wave_index: f_wave_index, max_defend_health: f_max_defend_health, max_aux_health: f_max_aux_health, total_elapsed_ms: f_total_elapsed_ms }
    }
}

impl Arb for SoldierHoldoutEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_result = g.uint(32) as u32;
        Self { event_id: f_event_id, result: f_result }
    }
}

impl Arb for SoldierBuildRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_tower_id = g.uint(14) as u16;
        Self { tower_id: f_tower_id }
    }
}

impl Arb for SoldierWhackAMoleBurrows {
    fn arb(g: &mut Gen) -> Self {
        let f_time_ms = g.uint(32) as u32;
        let n_unit_count = g.len(32);
        let f_unit_ids = (0..n_unit_count).map(|_| g.uint(32) as u32).collect();
        Self { time_ms: f_time_ms, unit_ids: f_unit_ids }
    }
}

impl Arb for SoldierHoldoutDeath {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        Self { event_id: f_event_id }
    }
}

impl Arb for SoldierBuildCredits {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_credits = g.uint(32) as u32;
        Self { event_id: f_event_id, credits: f_credits }
    }
}

impl Arb for SoldierTowerBuilt {
    fn arb(g: &mut Gen) -> Self {
        let f_event_id = g.uint(14) as u16;
        let f_tower_id = g.uint(14) as u16;
        Self { event_id: f_event_id, tower_id: f_tower_id }
    }
}

impl Arb for CancelPendingWorldRemoval0687 {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for CancelPendingWorldRemoval0688 {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for PendingWorldRemovalWarning {
    fn arb(g: &mut Gen) -> Self {
        let f_reason = g.uint(3) as u8;
        Self { reason: f_reason }
    }
}

impl Arb for ActionBarUnitPetCommand {
    fn arb(g: &mut Gen) -> Self {
        let f_bar_index = g.uint(32) as u32;
        let f_slot_index = g.uint(32) as u32;
        Self { bar_index: f_bar_index, slot_index: f_slot_index }
    }
}

impl Arb for ScanBotName {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(2) as u8;
        let f_profile_id = g.uint(32) as u32;
        let f_name = g.wstring();
        Self { unknown_0: f_unknown_0, profile_id: f_profile_id, name: f_name }
    }
}

impl Arb for PetFlairUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_flair_id = g.uint(14) as u16;
        Self { flair_id: f_flair_id }
    }
}

impl Arb for PetSetStance {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_unit_id = g.uint(32) as u32;
        let f_stance_mask = g.uint(5) as u8;
        Self { pet_unit_id: f_pet_unit_id, stance_mask: f_stance_mask }
    }
}

impl Arb for PetStanceChanged {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_unit_id = g.uint(32) as u32;
        let f_stance_mask = g.uint(5) as u8;
        Self { pet_unit_id: f_pet_unit_id, stance_mask: f_stance_mask }
    }
}

impl Arb for PlayedTimeRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for PlayedTimeResponse {
    fn arb(g: &mut Gen) -> Self {
        let f_creation_filetime = g.uint(64) as u64;
        let f_session_seconds = g.uint(32) as u32;
        let f_total_seconds = g.uint(32) as u32;
        let f_level_seconds = g.uint(32) as u32;
        Self { creation_filetime: f_creation_filetime, session_seconds: f_session_seconds, total_seconds: f_total_seconds, level_seconds: f_level_seconds }
    }
}

impl Arb for PathChangeRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_path = g.uint(3) as u8;
        let f_pay_bypass = g.bool();
        Self { path: f_path, pay_bypass: f_pay_bypass }
    }
}

impl Arb for PathChangeResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(8) as u8;
        Self { result: f_result }
    }
}

impl Arb for PathRefresh {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for PathEpisodeSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let f_episode_id = g.uint(14) as u16;
        let n_mission_count = g.len(16);
        let f_missions = (0..n_mission_count).map(|_| PathMissionRecord::arb(g)).collect();
        Self { episode_id: f_episode_id, missions: f_missions }
    }
}

impl Arb for ScavengerClueUnitRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_clue_id = g.uint(14) as u16;
        let f_unit_id = g.uint(32) as u32;
        Self { clue_id: f_clue_id, unit_id: f_unit_id }
    }
}

impl Arb for ScavengerClueRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_clue_id = g.uint(14) as u16;
        Self { clue_id: f_clue_id }
    }
}

impl Arb for ScavengerClueLocation {
    fn arb(g: &mut Gen) -> Self {
        let f_world_location_id = g.uint(17) as u32;
        let f_clue_id = g.uint(14) as u16;
        Self { world_location_id: f_world_location_id, clue_id: f_clue_id }
    }
}

impl Arb for ScavengerClueUnits {
    fn arb(g: &mut Gen) -> Self {
        let f_clue_id = g.uint(14) as u16;
        let n_unit_count = g.len(32);
        let f_unit_ids = (0..n_unit_count).map(|_| g.uint(32) as u32).collect();
        Self { clue_id: f_clue_id, unit_ids: f_unit_ids }
    }
}

impl Arb for PathMissionsUnlocked {
    fn arb(g: &mut Gen) -> Self {
        let n_mission_count = g.len(32);
        let f_missions = (0..n_mission_count).map(|_| PathMissionUnlockRecord::arb(g)).collect();
        Self { missions: f_missions }
    }
}

impl Arb for PathMissionUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_mission_id = g.uint(15) as u16;
        let f_complete = g.bool();
        let f_progress = g.uint(32) as u32;
        let f_state = g.uint(32) as u32;
        Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state }
    }
}

impl Arb for PathInitialization {
    fn arb(g: &mut Gen) -> Self {
        let f_active_path = g.uint(3) as u8;
        let f_path_xp = core::array::from_fn(|_| g.uint(32) as u32);
        let f_unlocked_paths = g.uint(4) as u8;
        let f_last_change_days = g.f32();
        Self { active_path: f_active_path, path_xp: f_path_xp, unlocked_paths: f_unlocked_paths, last_change_days: f_last_change_days }
    }
}

impl Arb for PathUnlockRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_path = g.uint(3) as u8;
        Self { path: f_path }
    }
}

impl Arb for PathUnlockResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(8) as u8;
        let f_unlocked_mask = g.uint(4) as u8;
        Self { result: f_result, unlocked_mask: f_unlocked_mask }
    }
}

impl Arb for PathSetCurrentEpisode {
    fn arb(g: &mut Gen) -> Self {
        let f_zone_id = g.uint(15) as u16;
        let f_episode_id = g.uint(14) as u16;
        Self { zone_id: f_zone_id, episode_id: f_episode_id }
    }
}

impl Arb for PTRCharacterCopy {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        Self { character_id: f_character_id }
    }
}

impl Arb for PTRCharacterCopyQueued {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for PublicEventCastVote {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_vote_id = g.uint(14) as u16;
        let f_vote_context_id = g.uint(14) as u16;
        let f_choice_index = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id, choice_index: f_choice_index }
    }
}

impl Arb for PublicEventVoteStart {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_vote_id = g.uint(14) as u16;
        let f_vote_context_id = g.uint(14) as u16;
        Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id }
    }
}

impl Arb for PublicEventVoteEnd {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_vote_id = g.uint(14) as u16;
        let f_winning_choice = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, vote_id: f_vote_id, winning_choice: f_winning_choice }
    }
}

impl Arb for PublicEventVoteSync {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_vote_id = g.uint(14) as u16;
        let f_vote_context_id = g.uint(14) as u16;
        let n_tally_count = g.len(32).min(5);
        let f_tallies = (0..n_tally_count).map(|_| PublicEventVoteTally::arb(g)).collect();
        let f_can_vote = g.bool();
        let f_elapsed_time_ms = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id, tallies: f_tallies, can_vote: f_can_vote, elapsed_time_ms: f_elapsed_time_ms }
    }
}

impl Arb for PublicEventVoteTallied {
    fn arb(g: &mut Gen) -> Self {
        let f_public_event_id = g.uint(14) as u16;
        let f_vote_id = g.uint(14) as u16;
        let f_choice_index = g.uint(32) as u32;
        Self { public_event_id: f_public_event_id, vote_id: f_vote_id, choice_index: f_choice_index }
    }
}

impl Arb for QueueFinished {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for QueueStatus {
    fn arb(g: &mut Gen) -> Self {
        let f_position_a = g.uint(32) as u32;
        let f_position_b = g.uint(32) as u32;
        let f_flag = g.bool();
        Self { position_a: f_position_a, position_b: f_position_b, flag: f_flag }
    }
}

impl Arb for RandomRollRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_roller = ItemCharacterIdentity::arb(g);
        let f_min_roll = g.uint(32) as u32;
        let f_max_roll = g.uint(32) as u32;
        let f_roll_result = g.uint(32) as u32;
        Self { roller: f_roller, min_roll: f_min_roll, max_roll: f_max_roll, roll_result: f_roll_result }
    }
}

impl Arb for RandomRollResult {
    fn arb(g: &mut Gen) -> Self {
        let f_roller = ItemCharacterIdentity::arb(g);
        let f_min_roll = g.uint(32) as u32;
        let f_max_roll = g.uint(32) as u32;
        let f_roll_result = g.uint(32) as u32;
        Self { roller: f_roller, min_roll: f_min_roll, max_roll: f_max_roll, roll_result: f_roll_result }
    }
}

impl Arb for CinematicCameraVectorReport {
    fn arb(g: &mut Gen) -> Self {
        let f_x = g.f32();
        let f_y = g.f32();
        let f_z = g.f32();
        let f_velocity_x = g.f32();
        let f_velocity_y = g.f32();
        let f_velocity_z = g.f32();
        Self { x: f_x, y: f_y, z: f_z, velocity_x: f_velocity_x, velocity_y: f_velocity_y, velocity_z: f_velocity_z }
    }
}

impl Arb for CinematicCameraSplineReport {
    fn arb(g: &mut Gen) -> Self {
        let f_spline2_id = g.uint(32) as u32;
        let f_spline_mode = g.uint(32) as u32;
        let f_effective_speed = g.f32();
        Self { spline2_id: f_spline2_id, spline_mode: f_spline_mode, effective_speed: f_effective_speed }
    }
}

impl Arb for CinematicCameraUnitReport {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for CinematicState {
    fn arb(g: &mut Gen) -> Self {
        let f_state = g.uint(8) as u8;
        let f_flag = g.bool();
        Self { state: f_state, flag: f_flag }
    }
}

impl Arb for CinematicWhiteOutFinished {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for LocalizedFloater {
    fn arb(g: &mut Gen) -> Self {
        let f_message = LocalizedMessage::arb(g);
        Self { message: f_message }
    }
}

impl Arb for CommunicatorText {
    fn arb(g: &mut Gen) -> Self {
        let f_text = LocalizedMessage::arb(g);
        let f_creature_id = g.uint(18) as u32;
        let f_display_duration = g.uint(32) as u32;
        let f_portrait_placement = g.uint(2) as u8;
        let f_overlay = g.uint(2) as u8;
        let f_background = g.uint(3) as u8;
        Self { text: f_text, creature_id: f_creature_id, display_duration: f_display_duration, portrait_placement: f_portrait_placement, overlay: f_overlay, background: f_background }
    }
}

impl Arb for UnitSay {
    fn arb(g: &mut Gen) -> Self {
        let f_message = LocalizedMessage::arb(g);
        let f_unit_id = g.uint(32) as u32;
        let f_as_emote = g.bool();
        let f_bubble_only = g.bool();
        let f_bubble_seconds = g.f32();
        Self { message: f_message, unit_id: f_unit_id, as_emote: f_as_emote, bubble_only: f_bubble_only, bubble_seconds: f_bubble_seconds }
    }
}

impl Arb for UnitDialogBlocked {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_blocked = g.bool();
        Self { unit_id: f_unit_id, blocked: f_blocked }
    }
}

impl Arb for CommunicatorMessage {
    fn arb(g: &mut Gen) -> Self {
        let f_communicator_message_id = g.uint(15) as u16;
        let f_skip_if_shown = g.bool();
        Self { communicator_message_id: f_communicator_message_id, skip_if_shown: f_skip_if_shown }
    }
}

impl Arb for StoryPanelById {
    fn arb(g: &mut Gen) -> Self {
        let f_message = LocalizedMessage::arb(g);
        Self { message: f_message }
    }
}

impl Arb for StoryPanelText {
    fn arb(g: &mut Gen) -> Self {
        let f_message = LocalizedMessage::arb(g);
        let f_sound_event_id = g.uint(32) as u32;
        let f_window_type = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        let f_style = g.uint(32) as u32;
        Self { message: f_message, sound_event_id: f_sound_event_id, window_type: f_window_type, duration_ms: f_duration_ms, style: f_style }
    }
}

impl Arb for UnitYell {
    fn arb(g: &mut Gen) -> Self {
        let f_message = LocalizedMessage::arb(g);
        let f_unit_id = g.uint(32) as u32;
        let f_creature_id = g.uint(18) as u32;
        let f_bubble_seconds = g.f32();
        Self { message: f_message, unit_id: f_unit_id, creature_id: f_creature_id, bubble_seconds: f_bubble_seconds }
    }
}

impl Arb for RealmList {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(64) as u64;
        let n_realm_count = g.len(32);
        let f_realms = (0..n_realm_count).map(|_| RealmEntry::arb(g)).collect();
        let n_message_count = g.len(32);
        let f_messages = (0..n_message_count).map(|_| RealmMessageGroup::arb(g)).collect();
        Self { unknown_0: f_unknown_0, realms: f_realms, messages: f_messages }
    }
}

impl Arb for RealmTransferResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(6) as u8;
        Self { result: f_result }
    }
}

impl Arb for PetDespawned {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_unit_id = g.uint(32) as u32;
        Self { pet_unit_id: f_pet_unit_id }
    }
}

impl Arb for CharacterRename {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        let f_new_name = g.wstring();
        Self { character_id: f_character_id, new_name: f_new_name }
    }
}

impl Arb for SetCharacterTitle {
    fn arb(g: &mut Gen) -> Self {
        let f_title_id = g.uint(14) as u16;
        Self { title_id: f_title_id }
    }
}

impl Arb for ClaimDailyLoginRewards {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for OpenFortunesWorldNotify {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ClaimPremiumLockboxKey {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RealmJoinRedirect {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.uint(32) as u32;
        let f_session = Guid16::arb(g);
        let f_address = HostPort::arb(g);
        let f_unknown_1c = g.bool();
        let f_realm_name = g.wstring();
        let f_unknown_28 = g.uint(32) as u32;
        let f_unknown_2c = g.uint(2) as u8;
        let f_unknown_30 = g.uint(21) as u32;
        Self { unknown_0: f_unknown_0, session: f_session, address: f_address, unknown_1c: f_unknown_1c, realm_name: f_realm_name, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30 }
    }
}

impl Arb for RealmListRefreshRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ResetInstancesSlashRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for RewardTrackEntryUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_track = RewardTrackEntry::arb(g);
        Self { track: f_track }
    }
}

impl Arb for ClaimRewardTrackPoint {
    fn arb(g: &mut Gen) -> Self {
        let f_reward_id = g.uint(14) as u16;
        let f_choice_index = g.uint(32) as u32;
        Self { reward_id: f_reward_id, choice_index: f_choice_index }
    }
}

impl Arb for ChooseActiveRewardTrack {
    fn arb(g: &mut Gen) -> Self {
        let f_reward_track_id = g.uint(14) as u16;
        Self { reward_track_id: f_reward_track_id }
    }
}

impl Arb for RewardTracksSnapshot {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32).min(4);
        let f_tracks = (0..n_count).map(|_| RewardTrackEntry::arb(g)).collect();
        Self { tracks: f_tracks }
    }
}

impl Arb for RewardTrackProgressUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_reward_track_id = g.uint(14) as u16;
        let f_progress_points = g.uint(32) as u32;
        let f_claimed_reward_mask = g.uint(32) as u32;
        let f_completion_count = g.uint(32) as u32;
        let f_is_active = g.bool();
        Self { reward_track_id: f_reward_track_id, progress_points: f_progress_points, claimed_reward_mask: f_claimed_reward_mask, completion_count: f_completion_count, is_active: f_is_active }
    }
}

impl Arb for CharacterSelect {
    fn arb(g: &mut Gen) -> Self {
        let f_character_id = g.uint(64) as u64;
        Self { character_id: f_character_id }
    }
}

impl Arb for SelectRealm {
    fn arb(g: &mut Gen) -> Self {
        let f_realm_id = g.uint(32) as u32;
        Self { realm_id: f_realm_id }
    }
}

impl Arb for CharacterListRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for SetInteraction {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_interaction_type = g.uint(7) as u8;
        Self { unit_id: f_unit_id, interaction_type: f_interaction_type }
    }
}

impl Arb for PetSetFlairInSlot {
    fn arb(g: &mut Gen) -> Self {
        let f_pet_type = g.uint(2) as u8;
        let f_pet_id = g.uint(32) as u32;
        let f_flair_slot_index = g.uint(16) as u16;
        let f_flair_id = g.uint(14) as u16;
        Self { pet_type: f_pet_type, pet_id: f_pet_id, flair_slot_index: f_flair_slot_index, flair_id: f_flair_id }
    }
}

impl Arb for LootList {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_unit_id = g.uint(32) as u32;
        let f_unknown_4 = g.uint(32) as u32;
        let f_local_ids = g.bool();
        let n_item_count = g.len(32);
        let f_items = (0..n_item_count).map(|_| LootItem::arb(g)).collect();
        Self { owner_unit_id: f_owner_unit_id, unknown_4: f_unknown_4, local_ids: f_local_ids, items: f_items }
    }
}

impl Arb for SpellGo {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_unknown_4 = g.bool();
        let f_position = Vector3::arb(g);
        let n_target_count = g.len(8);
        let f_targets = (0..n_target_count).map(|_| SpellTargetInfo::arb(g)).collect();
        let n_position_a_count = g.len(8);
        let f_positions_a = (0..n_position_a_count).map(|_| SpellPositionA::arb(g)).collect();
        let n_position_b_count = g.len(8);
        let f_positions_b = (0..n_position_b_count).map(|_| SpellPositionB::arb(g)).collect();
        let n_missile_count = g.len(8);
        let f_missiles = (0..n_missile_count).map(|_| SpellMissileInfo::arb(g)).collect();
        let f_phase = g.uint(8) as u8;
        Self { casting_id: f_casting_id, unknown_4: f_unknown_4, position: f_position, targets: f_targets, positions_a: f_positions_a, positions_b: f_positions_b, missiles: f_missiles, phase: f_phase }
    }
}

impl Arb for SpellEffectRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_effect_instance_id = g.uint(32) as u32;
        Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id, effect_instance_id: f_effect_instance_id }
    }
}

impl Arb for SpellReflectedDamage {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_spell4_effect_id = g.uint(19) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_caster_unit_id = g.uint(32) as u32;
        let f_damage = DamageDescription::arb(g);
        Self { casting_id: f_casting_id, spell4_effect_id: f_spell4_effect_id, target_unit_id: f_target_unit_id, caster_unit_id: f_caster_unit_id, damage: f_damage }
    }
}

impl Arb for PlayerEffectRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_effect_id = g.uint(32) as u32;
        let f_casting_id = g.uint(32) as u32;
        let f_effect_instance_id = g.uint(32) as u32;
        Self { spell4_effect_id: f_spell4_effect_id, casting_id: f_casting_id, effect_instance_id: f_effect_instance_id }
    }
}

impl Arb for SpellEffectDamageList {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_spell4_effect_id = g.uint(19) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let n_damage_count = g.len(8);
        let f_damages = (0..n_damage_count).map(|_| DamageDescription::arb(g)).collect();
        Self { casting_id: f_casting_id, spell4_effect_id: f_spell4_effect_id, target_unit_id: f_target_unit_id, damages: f_damages }
    }
}

impl Arb for SpellFinishWithReason {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_reason = g.uint(9) as u16;
        let f_unit_id = g.uint(32) as u32;
        let f_unknown_c = g.bool();
        Self { casting_id: f_casting_id, reason: f_reason, unit_id: f_unit_id, unknown_c: f_unknown_c }
    }
}

impl Arb for SpellFailed {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_reason = g.uint(9) as u16;
        let f_unknown_8 = g.uint(32) as u32;
        Self { casting_id: f_casting_id, reason: f_reason, unknown_8: f_unknown_8 }
    }
}

impl Arb for SpellTargetResults {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| SpellTargetResult::arb(g)).collect();
        Self { casting_id: f_casting_id, entries: f_entries }
    }
}

impl Arb for SpellCastResult {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_spell4_id = g.uint(18) as u32;
        let f_reason = g.uint(9) as u16;
        Self { client_cast_id: f_client_cast_id, spell4_id: f_spell4_id, reason: f_reason }
    }
}

impl Arb for SpellStartOwn {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_casting_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_position = Vector3::arb(g);
        let f_yaw = g.f32();
        let n_position_a_count = g.len(8);
        let f_positions_a = (0..n_position_a_count).map(|_| SpellPositionA::arb(g)).collect();
        let n_position_b_count = g.len(8);
        let f_positions_b = (0..n_position_b_count).map(|_| SpellPositionB::arb(g)).collect();
        Self { client_cast_id: f_client_cast_id, casting_id: f_casting_id, target_unit_id: f_target_unit_id, position: f_position, yaw: f_yaw, positions_a: f_positions_a, positions_b: f_positions_b }
    }
}

impl Arb for SpellFinish {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        Self { casting_id: f_casting_id }
    }
}

impl Arb for SpellStart {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_spell4_id = g.uint(18) as u32;
        let f_root_spell4_id = g.uint(18) as u32;
        let f_parent_spell4_id = g.uint(18) as u32;
        let f_caster_unit_id = g.uint(32) as u32;
        let f_unknown_14 = g.uint(16) as u16;
        let f_target_unit_id = g.uint(32) as u32;
        let f_position = Vector3::arb(g);
        let f_yaw = g.f32();
        let n_position_a_count = g.len(8);
        let f_positions_a = (0..n_position_a_count).map(|_| SpellPositionA::arb(g)).collect();
        let n_position_b_count = g.len(8);
        let f_positions_b = (0..n_position_b_count).map(|_| SpellPositionB::arb(g)).collect();
        let f_unknown_48 = g.bool();
        let f_use_target_cast_info = g.bool();
        Self { casting_id: f_casting_id, spell4_id: f_spell4_id, root_spell4_id: f_root_spell4_id, parent_spell4_id: f_parent_spell4_id, caster_unit_id: f_caster_unit_id, unknown_14: f_unknown_14, target_unit_id: f_target_unit_id, position: f_position, yaw: f_yaw, positions_a: f_positions_a, positions_b: f_positions_b, unknown_48: f_unknown_48, use_target_cast_info: f_use_target_cast_info }
    }
}

impl Arb for CancelCast {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_reason = g.uint(9) as u16;
        let f_unknown_8 = g.bool();
        Self { casting_id: f_casting_id, reason: f_reason, unknown_8: f_unknown_8 }
    }
}

impl Arb for CancelBuff {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        Self { casting_id: f_casting_id }
    }
}

impl Arb for SpellCooldown {
    fn arb(g: &mut Gen) -> Self {
        let f_type = g.uint(3) as u8;
        let f_spell4_id = g.uint(18) as u32;
        let f_cooldown_id = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        Self { r#type: f_type, spell4_id: f_spell4_id, cooldown_id: f_cooldown_id, duration_ms: f_duration_ms }
    }
}

impl Arb for SpellCooldownsCleared {
    fn arb(g: &mut Gen) -> Self {
        let f_unknown_0 = g.bool();
        Self { unknown_0: f_unknown_0 }
    }
}

impl Arb for SpellTargetDurationReset {
    fn arb(g: &mut Gen) -> Self {
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| SpellTargetValue::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for SpellTargetStacks {
    fn arb(g: &mut Gen) -> Self {
        let n_entry_count = g.len(32);
        let f_entries = (0..n_entry_count).map(|_| SpellTargetValue::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for SpellTargetsRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let n_unit_count = g.len(32);
        let f_unit_ids = (0..n_unit_count).map(|_| g.uint(32) as u32).collect();
        Self { casting_id: f_casting_id, unit_ids: f_unit_ids }
    }
}

impl Arb for SpellEffectDuration {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_effect_instance_id = g.uint(32) as u32;
        let f_duration_ms = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { casting_id: f_casting_id, effect_instance_id: f_effect_instance_id, duration_ms: f_duration_ms, target_unit_id: f_target_unit_id }
    }
}

impl Arb for SpellTargetStackRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for SpellThresholdClear {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        let f_unknown_4 = g.bool();
        Self { spell4_id: f_spell4_id, unknown_4: f_unknown_4 }
    }
}

impl Arb for SpellThresholdCancel {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        Self { spell4_id: f_spell4_id }
    }
}

impl Arb for SpellThresholdStart {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        let f_unknown_4 = g.uint(18) as u32;
        let f_unknown_8 = g.uint(18) as u32;
        let f_unknown_c = g.uint(32) as u32;
        Self { spell4_id: f_spell4_id, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c }
    }
}

impl Arb for SpellThresholdUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_id = g.uint(18) as u32;
        let f_threshold_index = g.uint(8) as u8;
        Self { spell4_id: f_spell4_id, threshold_index: f_threshold_index }
    }
}

impl Arb for SpellTargetAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_casting_id = g.uint(32) as u32;
        let f_target = SpellTargetInfo::arb(g);
        Self { casting_id: f_casting_id, target: f_target }
    }
}

impl Arb for SpellTargetEffectsExpired {
    fn arb(g: &mut Gen) -> Self {
        let f_target_unit_id = g.uint(32) as u32;
        let f_casting_id = g.uint(32) as u32;
        Self { target_unit_id: f_target_unit_id, casting_id: f_casting_id }
    }
}

impl Arb for StorefrontGiftOffer {
    fn arb(g: &mut Gen) -> Self {
        let f_purchase = StorePurchaseOfferCore::arb(g);
        let f_zero = g.uint(32) as u32;
        let f_recipient = ItemCharacterIdentity::arb(g);
        let f_recipient_character_name = g.wstring();
        Self { purchase: f_purchase, zero: f_zero, recipient: f_recipient, recipient_character_name: f_recipient_character_name }
    }
}

impl Arb for StorefrontPurchaseOffer {
    fn arb(g: &mut Gen) -> Self {
        let f_purchase = StorePurchaseOfferCore::arb(g);
        Self { purchase: f_purchase }
    }
}

impl Arb for StorefrontCatalogRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_language_id = g.uint(14) as u16;
        Self { language_id: f_language_id }
    }
}

impl Arb for StorefrontHistoryRequest {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ReportBug {
    fn arb(g: &mut Gen) -> Self {
        let f_category_id = g.uint(16) as u16;
        let f_target_unit_id = g.uint(32) as u32;
        let f_context_id = g.uint(32) as u32;
        let f_description = g.wstring();
        Self { category_id: f_category_id, target_unit_id: f_target_unit_id, context_id: f_context_id, description: f_description }
    }
}

impl Arb for SupportStuck {
    fn arb(g: &mut Gen) -> Self {
        let f_action = g.uint(3) as u8;
        let f_client_cast_id = g.uint(32) as u32;
        Self { action: f_action, client_cast_id: f_client_cast_id }
    }
}

impl Arb for TakeAccountItem {
    fn arb(g: &mut Gen) -> Self {
        let f_guid = g.uint(64) as u64;
        Self { guid: f_guid }
    }
}

impl Arb for TaxiLanding {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for ServerTimeOfDay {
    fn arb(g: &mut Gen) -> Self {
        let f_game_seconds = g.uint(32) as u32;
        let f_unknown_04 = g.uint(32) as u32;
        let f_day_length_seconds = g.uint(32) as u32;
        Self { game_seconds: f_game_seconds, unknown_04: f_unknown_04, day_length_seconds: f_day_length_seconds }
    }
}

impl Arb for CraftingAdditive {
    fn arb(g: &mut Gen) -> Self {
        let f_station_unit_id = g.uint(32) as u32;
        let f_additive_item_id = g.uint(18) as u32;
        let f_catalyst_item_id = g.uint(18) as u32;
        Self { station_unit_id: f_station_unit_id, additive_item_id: f_additive_item_id, catalyst_item_id: f_catalyst_item_id }
    }
}

impl Arb for ProfessionModifiers {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| TradeskillBonusEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for CraftingAbandon {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for TradeskillPickTalent {
    fn arb(g: &mut Gen) -> Self {
        let f_tradeskill_id = g.uint(32) as u32;
        let f_tier_index = g.uint(32) as u32;
        let f_talent_id = g.uint(32) as u32;
        Self { tradeskill_id: f_tradeskill_id, tier_index: f_tier_index, talent_id: f_talent_id }
    }
}

impl Arb for CraftingCompleteCircuit {
    fn arb(g: &mut Gen) -> Self {
        let f_cast_token = g.uint(32) as u32;
        let f_station_unit_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        let f_packed_socket_properties = g.uint(64) as u64;
        let f_power_core_item_id = g.uint(18) as u32;
        let f_ap_sp_split_delta = g.int(32) as i32;
        let n_charge_count = g.len(3);
        let f_charge_deltas = (0..n_charge_count).map(|_| g.uint(32) as u32).collect();
        Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, packed_socket_properties: f_packed_socket_properties, power_core_item_id: f_power_core_item_id, ap_sp_split_delta: f_ap_sp_split_delta, charge_deltas: f_charge_deltas }
    }
}

impl Arb for CraftingComplete {
    fn arb(g: &mut Gen) -> Self {
        let f_cast_token = g.uint(32) as u32;
        let f_station_unit_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id }
    }
}

impl Arb for CraftingCraftItemCatalyst {
    fn arb(g: &mut Gen) -> Self {
        let f_cast_token = g.uint(32) as u32;
        let f_station_unit_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        let f_catalyst_item_id = g.uint(18) as u32;
        Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, count: f_count, catalyst_item_id: f_catalyst_item_id }
    }
}

impl Arb for CraftingCraftItem {
    fn arb(g: &mut Gen) -> Self {
        let f_cast_token = g.uint(32) as u32;
        let f_station_unit_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, count: f_count }
    }
}

impl Arb for CraftingFinish {
    fn arb(g: &mut Gen) -> Self {
        let f_passed = g.bool();
        let f_crafted_schematic_id = g.uint(15) as u16;
        let f_crafted_item_id = g.uint(18) as u32;
        let f_unknown_0c = g.uint(32) as u32;
        let f_hot_cold = g.uint(32) as u32;
        let f_direction = g.uint(4) as u8;
        let f_earned_xp = g.uint(32) as u32;
        let n_returned_count = g.len(32);
        let f_returned_item_ids = (0..n_returned_count).map(|_| g.uint(32) as u32).collect();
        Self { passed: f_passed, crafted_schematic_id: f_crafted_schematic_id, crafted_item_id: f_crafted_item_id, unknown_0c: f_unknown_0c, hot_cold: f_hot_cold, direction: f_direction, earned_xp: f_earned_xp, returned_item_ids: f_returned_item_ids }
    }
}

impl Arb for CraftingCurrentCraft {
    fn arb(g: &mut Gen) -> Self {
        let f_schematic_id = g.uint(15) as u16;
        let f_packed_parameters = g.uint(64) as u64;
        let f_packed_groups = g.uint(32) as u32;
        let f_schematic_count = g.uint(32) as u32;
        let f_additive_count = g.uint(32) as u32;
        let f_additive_list_count = g.uint(32) as u32;
        let f_additive_ids = core::array::from_fn(|_| g.uint(32) as u32);
        let f_catalyst_item_id = g.uint(18) as u32;
        let f_vector_x = g.f32();
        let f_vector_y = g.f32();
        let f_radius_multiplier = g.f32();
        let f_unused_44 = g.f32();
        let f_discovery_multiplier = g.f32();
        Self { schematic_id: f_schematic_id, packed_parameters: f_packed_parameters, packed_groups: f_packed_groups, schematic_count: f_schematic_count, additive_count: f_additive_count, additive_list_count: f_additive_list_count, additive_ids: f_additive_ids, catalyst_item_id: f_catalyst_item_id, vector_x: f_vector_x, vector_y: f_vector_y, radius_multiplier: f_radius_multiplier, unused_44: f_unused_44, discovery_multiplier: f_discovery_multiplier }
    }
}

impl Arb for ProfessionsLoad {
    fn arb(g: &mut Gen) -> Self {
        let n_tradeskill_count = g.len(32);
        let f_tradeskills = (0..n_tradeskill_count).map(|_| TradeskillRecord::arb(g)).collect();
        let n_schematic_count = g.len(32);
        let f_schematic_ids = (0..n_schematic_count).map(|_| g.uint(32) as u32).collect();
        let n_coordinate_count = g.len(32);
        let f_coordinates = (0..n_coordinate_count).map(|_| SchematicCoordinate::arb(g)).collect();
        let n_bitset_word_count = g.len(32);
        let f_crafted_bits = (0..n_bitset_word_count).map(|_| g.uint(32) as u32).collect();
        let f_relearn_cooldown_seconds = g.uint(32) as u32;
        Self { tradeskills: f_tradeskills, schematic_ids: f_schematic_ids, coordinates: f_coordinates, crafted_bits: f_crafted_bits, relearn_cooldown_seconds: f_relearn_cooldown_seconds }
    }
}

impl Arb for TradeskillLearn {
    fn arb(g: &mut Gen) -> Self {
        let f_learn_tradeskill_id = g.uint(32) as u32;
        let f_drop_tradeskill_id = g.uint(32) as u32;
        Self { learn_tradeskill_id: f_learn_tradeskill_id, drop_tradeskill_id: f_drop_tradeskill_id }
    }
}

impl Arb for TradeskillResetTalents {
    fn arb(g: &mut Gen) -> Self {
        let f_tradeskill_id = g.uint(32) as u32;
        Self { tradeskill_id: f_tradeskill_id }
    }
}

impl Arb for RuneSlotAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_flag = g.bool();
        let f_value = g.uint(5) as u8;
        Self { item_guid: f_item_guid, flag: f_flag, value: f_value }
    }
}

impl Arb for RuneSlotClear {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_slot_index = g.uint(32) as u32;
        let f_flag_a = g.bool();
        let f_flag_b = g.bool();
        Self { item_guid: f_item_guid, slot_index: f_slot_index, flag_a: f_flag_a, flag_b: f_flag_b }
    }
}

impl Arb for RuneInstall {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let n_rune_count = g.len(32);
        let f_rune_item_ids = (0..n_rune_count).map(|_| g.uint(32) as u32).collect();
        Self { item_guid: f_item_guid, rune_item_ids: f_rune_item_ids }
    }
}

impl Arb for RuneSlotReroll {
    fn arb(g: &mut Gen) -> Self {
        let f_item_guid = g.uint(64) as u64;
        let f_slot_index = g.uint(32) as u32;
        let f_value = g.uint(5) as u8;
        Self { item_guid: f_item_guid, slot_index: f_slot_index, value: f_value }
    }
}

impl Arb for TradeskillSigilResult {
    fn arb(g: &mut Gen) -> Self {
        let f_result = g.uint(4) as u8;
        Self { result: f_result }
    }
}

impl Arb for SchematicRemoveLearned {
    fn arb(g: &mut Gen) -> Self {
        let f_tradeskill_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        Self { tradeskill_id: f_tradeskill_id, schematic_id: f_schematic_id }
    }
}

impl Arb for SchematicAddLearned {
    fn arb(g: &mut Gen) -> Self {
        let f_tradeskill_id = g.uint(32) as u32;
        let f_schematic_id = g.uint(32) as u32;
        let f_x = g.f32();
        let f_y = g.f32();
        Self { tradeskill_id: f_tradeskill_id, schematic_id: f_schematic_id, x: f_x, y: f_y }
    }
}

impl Arb for ProfessionUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_record = TradeskillRecord::arb(g);
        Self { record: f_record }
    }
}

impl Arb for TradeskillRelearnCooldown {
    fn arb(g: &mut Gen) -> Self {
        let f_seconds = g.uint(32) as u32;
        Self { seconds: f_seconds }
    }
}

impl Arb for RealmTransferDestinations {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_destinations = (0..n_count).map(|_| RealmTransferDestination::arb(g)).collect();
        Self { destinations: f_destinations }
    }
}

impl Arb for VehiclePassengerAdded {
    fn arb(g: &mut Gen) -> Self {
        let f_vehicle_unit_id = g.uint(32) as u32;
        let f_passenger = VehiclePassenger::arb(g);
        Self { vehicle_unit_id: f_vehicle_unit_id, passenger: f_passenger }
    }
}

impl Arb for PlayUnitVoiceSound {
    fn arb(g: &mut Gen) -> Self {
        let f_source_unit_id = g.uint(32) as u32;
        let f_listener_unit_id = g.uint(32) as u32;
        Self { source_unit_id: f_source_unit_id, listener_unit_id: f_listener_unit_id }
    }
}

impl Arb for UnitAware {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_unused_target_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id, unused_target_id: f_unused_target_id }
    }
}

impl Arb for UnitCCStateSet {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_cc_state = g.uint(5) as u8;
        let f_effect_instance_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id, cc_state: f_cc_state, effect_instance_id: f_effect_instance_id }
    }
}

impl Arb for UnitCCStateRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_cc_state = g.uint(5) as u8;
        let f_casting_id = g.uint(32) as u32;
        let f_effect_instance_id = g.uint(32) as u32;
        let f_unknown_10 = g.bool();
        Self { unit_id: f_unit_id, cc_state: f_cc_state, casting_id: f_casting_id, effect_instance_id: f_effect_instance_id, unknown_10: f_unknown_10 }
    }
}

impl Arb for UnitDisplayFlags {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_flags_24 = g.uint(32) as u32;
        let f_flags_28 = g.uint(32) as u32;
        Self { unit_id: f_unit_id, flags_24: f_flags_24, flags_28: f_flags_28 }
    }
}

impl Arb for UnitDeathState {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_dead = g.bool();
        let f_unknown_8 = g.uint(5) as u8;
        let f_unknown_c = g.uint(32) as u32;
        Self { unit_id: f_unit_id, dead: f_dead, unknown_8: f_unknown_8, unknown_c: f_unknown_c }
    }
}

impl Arb for DuelAccepted {
    fn arb(g: &mut Gen) -> Self {
        let f_challenger_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for DuelFinished {
    fn arb(g: &mut Gen) -> Self {
        let f_winner_unit_id = g.uint(32) as u32;
        let f_loser_unit_id = g.uint(32) as u32;
        let f_reason = g.uint(3) as u8;
        Self { winner_unit_id: f_winner_unit_id, loser_unit_id: f_loser_unit_id, reason: f_reason }
    }
}

impl Arb for DuelBegin {
    fn arb(g: &mut Gen) -> Self {
        let f_challenger_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for DuelRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_challenger_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id }
    }
}

impl Arb for UnitEvaded {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_kind = g.uint(32) as u32;
        Self { unit_id: f_unit_id, kind: f_kind }
    }
}

impl Arb for UnitCombatState {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_in_combat = g.bool();
        Self { unit_id: f_unit_id, in_combat: f_in_combat }
    }
}

impl Arb for UnitMountLink {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_vehicle_unit_id = g.uint(32) as u32;
        let f_unknown_8 = g.uint(2) as u8;
        let f_unknown_c = g.uint(3) as u8;
        Self { unit_id: f_unit_id, vehicle_unit_id: f_vehicle_unit_id, unknown_8: f_unknown_8, unknown_c: f_unknown_c }
    }
}

impl Arb for LootOwnerCleared {
    fn arb(g: &mut Gen) -> Self {
        let f_owner_unit_id = g.uint(32) as u32;
        Self { owner_unit_id: f_owner_unit_id }
    }
}

impl Arb for LootRollChoiceNotice {
    fn arb(g: &mut Gen) -> Self {
        let f_loot_id = g.uint(32) as u32;
        let f_roller = CharacterIdentity::arb(g);
        let f_unknown_18 = g.uint(18) as u32;
        let f_choice = g.uint(32) as u32;
        Self { loot_id: f_loot_id, roller: f_roller, unknown_18: f_unknown_18, choice: f_choice }
    }
}

impl Arb for LootRollResult {
    fn arb(g: &mut Gen) -> Self {
        let f_loot_id = g.uint(32) as u32;
        let f_winner = CharacterIdentity::arb(g);
        let f_winner_roll = g.uint(32) as u32;
        let f_unknown_18 = g.uint(18) as u32;
        let n_roll_count = g.len(32);
        let f_rolls = (0..n_roll_count).map(|_| LootRollEntry::arb(g)).collect();
        Self { loot_id: f_loot_id, winner: f_winner, winner_roll: f_winner_roll, unknown_18: f_unknown_18, rolls: f_rolls }
    }
}

impl Arb for UnitDestroyedByEvent {
    fn arb(g: &mut Gen) -> Self {
        let f_fallback_unit_id = g.uint(32) as u32;
        let f_source_unit_id = g.uint(32) as u32;
        let f_info = DestroyEventInfo::arb(g);
        Self { fallback_unit_id: f_fallback_unit_id, source_unit_id: f_source_unit_id, info: f_info }
    }
}

impl Arb for LootItemNotice {
    fn arb(g: &mut Gen) -> Self {
        let f_loot_id = g.uint(32) as u32;
        let f_static_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        let f_looter_unit_id = g.uint(32) as u32;
        let f_type = g.uint(32) as u32;
        let f_unknown_18 = g.uint(64) as u64;
        let f_unknown_20 = g.uint(32) as u32;
        let f_unknown_24 = g.uint(32) as u32;
        Self { loot_id: f_loot_id, static_id: f_static_id, count: f_count, looter_unit_id: f_looter_unit_id, r#type: f_type, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_24: f_unknown_24 }
    }
}

impl Arb for UnitScanCreatureInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_creature_info_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, creature_info_id: f_creature_info_id }
    }
}

impl Arb for UnitScanState {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_scanned_flags = g.uint(32) as u32;
        let f_scannable = g.bool();
        Self { unit_id: f_unit_id, scanned_flags: f_scanned_flags, scannable: f_scannable }
    }
}

impl Arb for UnitScanSpecimenSurvey {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_specimen_survey_id = g.uint(14) as u16;
        let f_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, specimen_survey_id: f_specimen_survey_id, value: f_value }
    }
}

impl Arb for UnitScanFieldStudy {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_field_study_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, field_study_id: f_field_study_id }
    }
}

impl Arb for UnitSettlerImprovementInfo {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_group_id = g.uint(14) as u16;
        let f_remaining_ms = g.uint(32) as u32;
        let n_owner_count = g.len(32);
        let f_owners = (0..n_owner_count).map(|_| g.wstring()).collect();
        let n_tier_count = g.len(32);
        let f_tiers = (0..n_tier_count).map(|_| SettlerTierName::arb(g)).collect();
        Self { unit_id: f_unit_id, group_id: f_group_id, remaining_ms: f_remaining_ms, owners: f_owners, tiers: f_tiers }
    }
}

impl Arb for SettlerHubValues {
    fn arb(g: &mut Gen) -> Self {
        let f_hub_id = g.uint(14) as u16;
        let f_avenue_values = core::array::from_fn(|_| g.uint(32) as u32);
        Self { hub_id: f_hub_id, avenue_values: f_avenue_values }
    }
}

impl Arb for UnitPath {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_path = g.uint(3) as u8;
        Self { unit_id: f_unit_id, path: f_path }
    }
}

impl Arb for VehiclePassengerRemoved {
    fn arb(g: &mut Gen) -> Self {
        let f_vehicle_unit_id = g.uint(32) as u32;
        let f_passenger_unit_id = g.uint(32) as u32;
        Self { vehicle_unit_id: f_vehicle_unit_id, passenger_unit_id: f_passenger_unit_id }
    }
}

impl Arb for UnitIndexedValue {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_index = g.uint(5) as u8;
        let f_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, index: f_index, value: f_value }
    }
}

impl Arb for UnitStealth {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_stealthed = g.bool();
        Self { unit_id: f_unit_id, stealthed: f_stealthed }
    }
}

impl Arb for UnitUnaware {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        Self { unit_id: f_unit_id }
    }
}

impl Arb for UnitModelUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_race_id = g.uint(5) as u8;
        let f_gender = g.uint(2) as u8;
        let f_creature_id = g.uint(18) as u32;
        let f_display_info_id = g.uint(17) as u32;
        let f_outfit_info_id = g.uint(15) as u16;
        let f_unknown_18 = g.uint(32) as u32;
        let f_is_morphed = g.bool();
        let n_visual_count = g.len(32);
        let f_visuals = (0..n_visual_count).map(|_| Visual16::arb(g)).collect();
        Self { unit_id: f_unit_id, race_id: f_race_id, gender: f_gender, creature_id: f_creature_id, display_info_id: f_display_info_id, outfit_info_id: f_outfit_info_id, unknown_18: f_unknown_18, is_morphed: f_is_morphed, visuals: f_visuals }
    }
}

impl Arb for UnitTargetThreat {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_target_unit_id = g.uint(32) as u32;
        let f_aggro_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, target_unit_id: f_target_unit_id, aggro_value: f_aggro_value }
    }
}

impl Arb for TargetThreatList {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_threat_unit_ids = core::array::from_fn(|_| g.uint(32) as u32);
        let f_threat_values = core::array::from_fn(|_| g.uint(32) as u32);
        Self { unit_id: f_unit_id, threat_unit_ids: f_threat_unit_ids, threat_values: f_threat_values }
    }
}

impl Arb for UnitThreatEntry {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_other_unit_id = g.uint(32) as u32;
        let f_aggro_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, other_unit_id: f_other_unit_id, aggro_value: f_aggro_value }
    }
}

impl Arb for VendorItems {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_category_count = g.len(32);
        let f_categories = (0..n_category_count).map(|_| VendorCategory::arb(g)).collect();
        let n_item_count = g.len(32);
        let f_items = (0..n_item_count).map(|_| VendorItem::arb(g)).collect();
        let f_buy_price_multiplier = g.f32();
        let f_sell_price_multiplier = g.f32();
        let f_open_window = g.bool();
        let f_full_list = g.bool();
        let f_cancel_open = g.bool();
        Self { unit_id: f_unit_id, categories: f_categories, items: f_items, buy_price_multiplier: f_buy_price_multiplier, sell_price_multiplier: f_sell_price_multiplier, open_window: f_open_window, full_list: f_full_list, cancel_open: f_cancel_open }
    }
}

impl Arb for CostumeUnlockItemFromInventory {
    fn arb(g: &mut Gen) -> Self {
        let f_item_location = ItemLocation::arb(g);
        Self { item_location: f_item_location }
    }
}

impl Arb for AbilityCharges {
    fn arb(g: &mut Gen) -> Self {
        let f_spell4_base_id = g.uint(18) as u32;
        let f_charges = g.uint(32) as u32;
        Self { spell4_base_id: f_spell4_base_id, charges: f_charges }
    }
}

impl Arb for PlayerCounterUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_type = g.uint(5) as u8;
        let f_value = g.uint(64) as u64;
        let f_unknown_10 = g.uint(32) as u32;
        let f_unknown_14 = g.uint(32) as u32;
        Self { r#type: f_type, value: f_value, unknown_10: f_unknown_10, unknown_14: f_unknown_14 }
    }
}

impl Arb for RewardProperties {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(8);
        let f_entries = (0..n_count).map(|_| RewardPropertyEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for PlayerHealth {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_health = g.uint(32) as u32;
        let f_flags = g.uint(18) as u32;
        Self { unit_id: f_unit_id, health: f_health, flags: f_flags }
    }
}

impl Arb for UnitItemVisuals {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_count = g.len(32);
        let f_visuals = (0..n_count).map(|_| RegisterUnitEntriesB8::arb(g)).collect();
        Self { unit_id: f_unit_id, visuals: f_visuals }
    }
}

impl Arb for UnitAffiliationUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_entry_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, entry_id: f_entry_id }
    }
}

impl Arb for UnitStatFloat {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_stat = g.uint(5) as u8;
        let f_value = g.f32();
        Self { unit_id: f_unit_id, stat: f_stat, value: f_value }
    }
}

impl Arb for UnitHealth {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_health = g.uint(32) as u32;
        let f_dead_at_zero = g.bool();
        Self { unit_id: f_unit_id, health: f_health, dead_at_zero: f_dead_at_zero }
    }
}

impl Arb for UnitStatInteger {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_stat = g.uint(5) as u8;
        let f_value = g.uint(32) as u32;
        Self { unit_id: f_unit_id, stat: f_stat, value: f_value }
    }
}

impl Arb for UnitProperties {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let n_property_count = g.len(8);
        let f_properties = (0..n_property_count).map(|_| UnitPropertyValue::arb(g)).collect();
        Self { unit_id: f_unit_id, properties: f_properties }
    }
}

impl Arb for UnitPostureStateUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_state_enum = g.uint(4) as u8;
        let f_visual_or_emote_id = g.uint(14) as u16;
        Self { unit_id: f_unit_id, state_enum: f_state_enum, visual_or_emote_id: f_visual_or_emote_id }
    }
}

impl Arb for UnitStatMax {
    fn arb(g: &mut Gen) -> Self {
        let f_unit_id = g.uint(32) as u32;
        let f_stat = g.uint(5) as u8;
        let f_base_value = g.f32();
        let f_value = g.f32();
        Self { unit_id: f_unit_id, stat: f_stat, base_value: f_base_value, value: f_value }
    }
}

impl Arb for ItemUseRequest {
    fn arb(g: &mut Gen) -> Self {
        let f_client_cast_id = g.uint(32) as u32;
        let f_item_location = ItemLocation::arb(g);
        let f_target_unit_id = g.uint(32) as u32;
        let f_target_item_location = ItemLocation::arb(g);
        let f_position = Vector3::arb(g);
        Self { client_cast_id: f_client_cast_id, item_location: f_item_location, target_unit_id: f_target_unit_id, target_item_location: f_target_item_location, position: f_position }
    }
}

impl Arb for AccountCurrencyList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| AccountCurrencyEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}

impl Arb for AccountCurrencyUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_currency_type = g.uint(5) as u8;
        let f_total = g.uint(64) as u64;
        let f_base_gain = g.uint(64) as u64;
        let f_bonus_gain = g.uint(64) as u64;
        Self { currency_type: f_currency_type, total: f_total, base_gain: f_base_gain, bonus_gain: f_bonus_gain }
    }
}

impl Arb for AccountItemList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_items = (0..n_count).map(|_| AccountItemRecord::arb(g)).collect();
        Self { items: f_items }
    }
}

impl Arb for DailyLoginRewardState {
    fn arb(g: &mut Gen) -> Self {
        let f_login_days = g.uint(32) as u32;
        let f_unknown_04 = g.uint(32) as u32;
        let f_claimed_days = g.uint(32) as u32;
        let f_unknown_0c = g.uint(32) as u32;
        let f_rollover_ms = g.uint(32) as u32;
        let f_days_until_key = g.f32();
        let f_premium_key_status = g.uint(3) as u8;
        Self { login_days: f_login_days, unknown_04: f_unknown_04, claimed_days: f_claimed_days, unknown_0c: f_unknown_0c, rollover_ms: f_rollover_ms, days_until_key: f_days_until_key, premium_key_status: f_premium_key_status }
    }
}

impl Arb for AccountOperationResults {
    fn arb(g: &mut Gen) -> Self {
        let f_operation_type = g.uint(32) as u32;
        let f_result_code = g.uint(32) as u32;
        Self { operation_type: f_operation_type, result_code: f_result_code }
    }
}

impl Arb for AccountEntitlementUpdate {
    fn arb(g: &mut Gen) -> Self {
        let f_entitlement_id = g.uint(32) as u32;
        let f_count = g.uint(32) as u32;
        Self { entitlement_id: f_entitlement_id, count: f_count }
    }
}

impl Arb for AccountItemAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_item = AccountItemRecord::arb(g);
        Self { item: f_item }
    }
}

impl Arb for AccountPendingItemAdd {
    fn arb(g: &mut Gen) -> Self {
        let f_item = AccountPendingItemRecord::arb(g);
        Self { item: f_item }
    }
}

impl Arb for AccountPendingItemsClear {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for AccountPendingItemsList {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_items = (0..n_count).map(|_| AccountPendingItemRecord::arb(g)).collect();
        Self { items: f_items }
    }
}

impl Arb for AccountItemRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_guid = g.uint(64) as u64;
        Self { guid: f_guid }
    }
}

impl Arb for AccountPendingItemGroupRemove {
    fn arb(g: &mut Gen) -> Self {
        let f_group_id = g.wstring();
        let f_unknown_claimed_flag = g.bool();
        Self { group_id: f_group_id, unknown_claimed_flag: f_unknown_claimed_flag }
    }
}

impl Arb for AccountTier {
    fn arb(g: &mut Gen) -> Self {
        let f_tier = g.uint(5) as u8;
        Self { tier: f_tier }
    }
}

impl Arb for StoreCatalogReady {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for StoreCatalogHeader {
    fn arb(g: &mut Gen) -> Self {
        let n_category_count = g.len(32);
        let f_categories = (0..n_category_count).map(|_| StoreCategoryEntry::arb(g)).collect();
        let f_real_currency = g.uint(3) as u8;
        let n_package_count = g.len(32);
        let f_packages = (0..n_package_count).map(|_| StoreVirtualCurrencyPackage::arb(g)).collect();
        Self { categories: f_categories, real_currency: f_real_currency, packages: f_packages }
    }
}

impl Arb for StoreCatalogUpdated {
    fn arb(_g: &mut Gen) -> Self {
        Self {}
    }
}

impl Arb for StoreCatalogOffers {
    fn arb(g: &mut Gen) -> Self {
        let n_group_count = g.len(32);
        let f_groups = (0..n_group_count).map(|_| StoreOfferGroup::arb(g)).collect();
        Self { groups: f_groups }
    }
}

impl Arb for StorePurchaseOfferResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.bool();
        let f_error_code = g.uint(5) as u8;
        Self { success: f_success, error_code: f_error_code }
    }
}

impl Arb for StoreGiftOfferResult {
    fn arb(g: &mut Gen) -> Self {
        let f_success = g.bool();
        let f_error_code = g.uint(5) as u8;
        Self { success: f_success, error_code: f_error_code }
    }
}

impl Arb for StorePurchaseHistory {
    fn arb(g: &mut Gen) -> Self {
        let n_count = g.len(32);
        let f_entries = (0..n_count).map(|_| StoreHistoryEntry::arb(g)).collect();
        Self { entries: f_entries }
    }
}
